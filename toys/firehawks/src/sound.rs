//! The sound, made as a sound stage makes a fire for an animated film, and as the film's own score was
//! laid with it (Normand Roger and Denis L. Chartrand's music for *The Old Man and the Sea*, sound by
//! Marcel Pothier's team, Montreal, 1999): no voices, the world's sounds and a little music together.
//! Here the grass fire is a Foley artist's: crackle as cellophane crumpled near the microphone (sparse
//! sharp pops through a ringing filter, thicker the more burns near the kite), the flames' flutter as a
//! flag shaken (a band of noise beating at about eleven times a second), the roar a low rumble; the wind
//! of flying; the kites' own calls whistled (the whistling kite's long falling whistle and its quick rising
//! notes, the black kite's whinnying trill), panned where the bird is. The music is strings: a grasshopper
//! taken plays a plucked note, and a chain of them climbs the scale, as a score answers a figure's every
//! move. A burnt kite: a thump and the music stops.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, semis, settled, soft, Ear, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a grasshopper taken: the chain's length, and how near the flames (0 in them .. 1 clear)
    Took { chain: u32, near: f32 },
    /// a kite's call: whistling kite or black kite, where (−1 left .. 1 right), how far (0 near .. 1 far)
    Call { whistler: bool, pan: f32, far: f32 },
    /// a burning stick dropped, the grass taking with a whoomph
    Whoomph { pan: f32, far: f32 },
    /// the reader's kite burnt
    Burnt,
    /// a run began (a kite coming in)
    Begin,
}

const MAX_HITS: usize = 48;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

/// What the world tells the sound, continuously.
#[derive(Default)]
pub struct Ears {
    /// how much burns near the kite (0..1), the flames nearest it (0..1 near), the kite's speed (m/s)
    pub burning: Ear,
    pub close: Ear,
    pub speed: Ear,
    /// which way the fire lies across (−1 left .. 1 right)
    pub side: Ear,
    /// whether the reader is flying (1) or the toy's own kite (0): its music is quieter
    pub mine: Ear,
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    pub ears: Arc<Ears>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone(), self.ears.clone()))
    }
}

/// One plucked string (Karplus and Strong's way): a delay line of noise that the string's loss smooths.
struct Pluck {
    line: Vec<f32>,
    len: usize,
    i: usize,
    gain: f32,
    pan: f32,
}

impl Pluck {
    fn new() -> Pluck {
        Pluck {
            line: vec![0.0; 1024],
            len: 1,
            i: 0,
            gain: 0.0,
            pan: 0.0,
        }
    }
    fn strike(&mut self, hz: f32, sr: f32, vel: f32, pan: f32, noise: &mut Noise) {
        self.len = ((sr / hz.max(40.0)) as usize).clamp(2, self.line.len());
        for k in 0..self.len {
            // a soft finger: the noise a little smoothed
            self.line[k] = noise.white() * vel;
        }
        for k in 1..self.len {
            self.line[k] = 0.5 * (self.line[k] + self.line[k - 1]);
        }
        self.i = 0;
        self.gain = 1.0;
        self.pan = pan;
    }
    fn tick(&mut self) -> f32 {
        if self.gain <= 0.0 {
            return 0.0;
        }
        let j = (self.i + 1) % self.len;
        let y = self.line[self.i];
        self.line[self.i] = rest(0.4985 * (y + self.line[j]));
        self.i = j;
        y
    }
}

/// A kite's call: a sine whistled along its contour.
#[derive(Clone, Copy, Default)]
struct Call {
    t: f32,
    on: bool,
    whistler: bool,
    pan: f32,
    gain: f32,
    phase: f32,
}

impl Call {
    /// Its pitch (Hz) and loudness at `t` seconds into it, or None once it's over.
    fn contour(&self) -> Option<(f32, f32)> {
        let t = self.t;
        if self.whistler {
            // a long falling whistle, then four quick rising notes
            if t < 0.7 {
                let u = t / 0.7;
                return Some((2300.0 - 900.0 * u, (u * 8.0).min(1.0) * (1.0 - u * 0.4)));
            }
            let n = ((t - 0.75) / 0.085).floor();
            if (0.0..4.0).contains(&n) {
                let k = (t - 0.75) / 0.085 - n;
                return Some((1300.0 + n * 170.0 + k * 120.0, (1.0 - k) * 0.7));
            }
            None
        } else {
            // the black kite's whinnying trill
            if t < 0.9 {
                let u = t / 0.9;
                let trill = (t * TAU * 14.0).sin() * 160.0;
                return Some((1900.0 - 500.0 * u + trill, (u * 6.0).min(1.0) * (1.0 - u)));
            }
            None
        }
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    sr: f32,
    noise: Noise,
    pink: Pink,
    plucks: Vec<Pluck>,
    next_pluck: usize,
    calls: [Call; 4],
    crackle: [Svf; 3],
    crackle_hz: [f32; 3],
    flutter: Svf,
    roar: OnePole,
    roar2: OnePole,
    wind: Svf,
    snap: Svf,
    snap_env: f32,
    thump_env: f32,
    thump_phase: f32,
    whoomph: f32,
    whoomph_pan: f32,
    whoomph_lp: OnePole,
    t: f32,
    /// the music's level: down after a burn, up again as a kite comes in
    music: f32,
    /// the score's slow line under it all: seconds to its next note, and which
    score_in: f32,
    score_step: usize,
    burning: f32,
    close: f32,
    speed: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        Voice {
            shared,
            ears,
            sr: 48_000.0,
            noise: Noise::new(0xF12E),
            pink: Pink::default(),
            plucks: (0..6).map(|_| Pluck::new()).collect(),
            next_pluck: 0,
            score_in: 1.2,
            score_step: 0,
            calls: [Call::default(); 4],
            crackle: Default::default(),
            crackle_hz: [2600.0, 3900.0, 5200.0],
            flutter: Svf::default(),
            roar: OnePole::default(),
            roar2: OnePole::default(),
            wind: Svf::default(),
            snap: Svf::default(),
            snap_env: 0.0,
            thump_env: 0.0,
            thump_phase: 0.0,
            whoomph: 0.0,
            whoomph_pan: 0.0,
            whoomph_lp: OnePole::default(),
            t: 0.0,
            music: 1.0,
            burning: 0.0,
            close: 0.0,
            speed: 0.0,
        }
    }

    fn take(&mut self) {
        let hits: [Option<Hit>; 8] = {
            let mut out = [None; 8];
            if let Ok(mut s) = self.shared.try_lock() {
                let n = s.hits.len().min(8);
                for (k, h) in s.hits.drain(..n).enumerate() {
                    out[k] = Some(h);
                }
            }
            out
        };
        for h in hits.into_iter().flatten() {
            self.play(h);
        }
    }

    /// The score's slow line, an octave under the takes (both high enough for a phone's speaker): a note every couple of seconds, walking the
    /// same pentatonic scale down and back.
    fn score(&mut self, dt: f32) {
        let sr = self.sr;
        self.score_in -= dt;
        if self.score_in <= 0.0 && self.music > 0.3 {
            const LINE: [f32; 8] = [12.0, 9.0, 7.0, 4.0, 7.0, 2.0, 4.0, 0.0];
            let hz = semis(220.0, LINE[self.score_step % LINE.len()]);
            let k = self.next_pluck;
            self.plucks[k].strike(hz, sr, 0.35, self.noise.white() * 0.3, &mut self.noise);
            self.next_pluck = (k + 1) % self.plucks.len();
            self.score_step += 1;
            self.score_in = 1.8 + 0.6 * (self.score_step % 3) as f32;
        }
    }

    fn play(&mut self, h: Hit) {
        let sr = self.sr;
        match h {
            Hit::Took { chain, near } => {
                // the score's strings: a pentatonic scale climbing with the chain
                const SCALE: [f32; 10] = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 19.0, 21.0];
                let k = (chain.saturating_sub(1) as usize).min(SCALE.len() - 1);
                let hz = semis(440.0, SCALE[k]);
                let vel = 0.5 + 0.4 * (1.0 - near);
                let p = &mut self.plucks[self.next_pluck];
                p.strike(hz, sr, vel, self.noise.white() * 0.4, &mut self.noise);
                self.next_pluck = (self.next_pluck + 1) % self.plucks.len();
                self.snap_env = 1.0;
            }
            Hit::Call { whistler, pan, far } => {
                if let Some(c) = self.calls.iter_mut().find(|c| !c.on) {
                    *c = Call {
                        t: 0.0,
                        on: true,
                        whistler,
                        pan,
                        gain: 0.12 * (1.0 - far * 0.7),
                        phase: 0.0,
                    };
                }
            }
            Hit::Whoomph { pan, far } => {
                self.whoomph = (self.whoomph + 0.8 * (1.0 - far * 0.6)).min(1.2);
                self.whoomph_pan = pan;
            }
            Hit::Burnt => {
                self.thump_env = 1.0;
                self.thump_phase = 0.0;
                self.music = 0.0;
            }
            Hit::Begin => {}
        }
    }

    fn sample(&mut self) -> (f32, f32) {
        let sr = self.sr;
        let dt = 1.0 / sr;
        // wrapped at 100 s, whole cycles of the 11 Hz flutter, so it keeps its precision
        self.t = (self.t + dt) % 100.0;
        let k = 1.0 - (-dt / 0.15).exp();
        self.burning += (settled(self.ears.burning.get()).clamp(0.0, 1.0) - self.burning) * k;
        self.close += (settled(self.ears.close.get()).clamp(0.0, 1.0) - self.close) * k;
        self.speed += (settled(self.ears.speed.get()).clamp(0.0, 40.0) - self.speed) * k;
        self.music = (self.music + dt / 2.5).min(1.0);
        let side = settled(self.ears.side.get()).clamp(-1.0, 1.0);
        let (mut l, mut r) = (0.0, 0.0);
        // the fire: cellophane crackle, a flag's flutter, the roar
        let heat = (self.burning * 0.7 + self.close * 0.6).min(1.0);
        let rate = 6.0 + 260.0 * heat * heat;
        if self.noise.uniform() < rate * dt {
            let i = (self.noise.uniform() * 3.0) as usize % 3;
            self.crackle_hz[i] = 1800.0 + self.noise.uniform() * 5200.0;
            let amp = self.noise.white() * (0.4 + 0.6 * self.noise.uniform());
            let out = self.crackle[i]
                .tick(amp * 6.0, self.crackle_hz[i], 0.12, sr)
                .band;
            let (pl, pr) = pan(side * 0.6 + self.noise.white() * 0.4);
            l += out * pl * 0.2;
            r += out * pr * 0.2;
        }
        let mut cr = 0.0;
        for i in 0..3 {
            cr += self.crackle[i].tick(0.0, self.crackle_hz[i], 0.12, sr).band;
        }
        let (pl, pr) = pan(side * 0.5);
        l += cr * pl * 0.13 * (0.3 + heat);
        r += cr * pr * 0.13 * (0.3 + heat);
        let w = self.noise.white();
        let beat = 0.6 + 0.4 * (self.t * TAU * 11.0).sin();
        let flut = self.flutter.tick(w, 380.0, 0.9, sr).band * beat * heat * 0.25;
        let brown = self.roar2.low(self.roar.low(w, 260.0, sr), 110.0, sr) * 3.0;
        let roar = brown * (0.08 + 0.4 * self.burning);
        l += (flut + roar) * pl;
        r += (flut + roar) * pr;
        // the wind of flying
        let p = self.pink.tick(self.noise.white());
        let wind = self.wind.tick(p, 420.0 + self.speed * 22.0, 1.1, sr).band;
        let gust = 0.07 + self.speed * 0.004;
        l += wind * gust;
        r += wind * gust;
        // the kites' calls
        for c in &mut self.calls {
            if !c.on {
                continue;
            }
            match c.contour() {
                Some((hz, a)) => {
                    c.phase = (c.phase + hz * dt).fract();
                    let s = (c.phase * TAU).sin() * a * c.gain;
                    let (pl, pr) = pan(c.pan);
                    l += s * pl;
                    r += s * pr;
                }
                None => c.on = false,
            }
            c.t += dt;
        }
        self.score(dt);
        // the score's strings
        let mine = 0.45 + 0.55 * settled(self.ears.mine.get()).clamp(0.0, 1.0);
        for p in &mut self.plucks {
            let s = p.tick() * 1.0 * self.music * mine;
            let (pl, pr) = pan(p.pan);
            l += s * pl;
            r += s * pr;
        }
        // a beak's snap on the catch
        if self.snap_env > 0.0 {
            let s = self
                .snap
                .tick(self.noise.white() * self.snap_env, 3100.0, 0.25, sr)
                .band;
            self.snap_env = rest(self.snap_env * (-dt / 0.006).exp());
            l += s * 0.3;
            r += s * 0.3;
        }
        // a burn: a low thump
        if self.thump_env > 0.0 {
            self.thump_phase = (self.thump_phase + (52.0 + 40.0 * self.thump_env) * dt).fract();
            let s = (self.thump_phase * TAU).sin() * self.thump_env * 0.3;
            self.thump_env = rest(self.thump_env * (-dt / 0.35).exp());
            l += s;
            r += s;
        }
        // a stick dropped: the grass taking
        if self.whoomph > 0.0 {
            let s = self.whoomph_lp.low(self.noise.white(), 180.0, sr) * self.whoomph * 1.3;
            self.whoomph = rest(self.whoomph * (-dt / 0.6).exp());
            let (pl, pr) = pan(self.whoomph_pan);
            l += s * pl;
            r += s * pr;
        }
        (soft(l * 3.2), soft(r * 3.2))
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.sr = rate as f32;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.sr = rate as f32;
        }
        self.take();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (l, r) = self.sample();
            put(frame, l, r);
        }
    }
}
