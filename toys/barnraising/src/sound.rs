//! The sound, made live from the raising. The Phasmatrope's own sound was the wheel's ratchet and pawl,
//! clicking a picture in at a time, with an orchestra playing the waltz the pictures kept time to; a barn
//! raising has no instruments, so here everything but the wheel is the work itself:
//!
//! - the wheel's click as each plate comes in;
//! - the master carpenter's call ("Up!"), a voice: a buzz through the mouth's formants, its pitch rising
//!   and falling, with the stop of the "p";
//! - each crew's answering heave, a short "ho" in a voice of its own (the neighbours a few voices together;
//!   each friend's crew its own pitch and vowel), and the pikes' thud in the timber;
//! - the frame's creak as it rises, stick and slip when it racks, a groan and a thump when it slips;
//! - mallets on oak pegs (each peg its own note, each crew's mallet its own wood), the heavy seat of the
//!   tenons, the brace nailed;
//! - hooves on the lane when a buggy comes or goes, the wind in the grass and a meadowlark;
//! - the dinner bell.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, settled, soft, Ear, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// Things struck or said, from the game.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// the wheel brings in a plate
    Click,
    /// the master's call
    Call,
    /// a crew's heave: whose voice (a seat, or the neighbours as 9), where (-1 left .. 1), with the call
    Heave { voice: u8, pan: f32, good: bool },
    /// a mallet on a peg: which peg, whose crew, where
    Peg { i: u8, voice: u8, pan: f32 },
    /// the brace's nail
    Nail { pan: f32 },
    /// the bent binds (it racked)
    Bind { pan: f32 },
    /// it slipped back
    Slip,
    /// it stood: the tenons seat
    Stood,
    /// a timber set down on the floor, or a plate or rafter set on the frame
    Timber { pan: f32 },
    /// the dinner bell, once
    Bell,
    /// a hoof on the lane
    Hoof { pan: f32, vel: f32 },
}

const MOST_HITS: usize = 48;

#[derive(Default)]
pub struct Shared {
    hits: Mutex<Vec<Hit>>,
    /// how fast the bent is rising (degrees a second), for the creak
    pub rising: Ear,
    /// 1 at the held picture (the work's sounds rest), else 0
    pub still: Ear,
    /// the evening (the wind falls, the lark stops)
    pub dusk: Ear,
}

#[derive(Clone)]
pub struct Sound(pub Arc<Shared>);

impl Default for Sound {
    fn default() -> Sound {
        let s = Shared::default();
        if let Ok(mut h) = s.hits.lock() {
            h.reserve(MOST_HITS);
        }
        Sound(Arc::new(s))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.hits.lock() {
            if s.len() < MOST_HITS {
                s.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone(), 48_000.0))
    }
}

/// A person's voice saying one short syllable.
#[derive(Clone, Copy, Default)]
struct Say {
    t: f32,
    on: bool,
    f0: f32,
    rise: f32,
    long: f32,
    formants: [f32; 3],
    gain: f32,
    pan: f32,
    /// the "p" at the end: the voice stops dead
    stop: bool,
    phase: f32,
    lp: OnePole,
    f: [Svf; 3],
}

impl Say {
    fn start(
        &mut self,
        f0: f32,
        rise: f32,
        long: f32,
        formants: [f32; 3],
        [gain, pan]: [f32; 2],
        stop: bool,
    ) {
        *self = Say {
            t: 0.0,
            on: true,
            f0,
            rise,
            long,
            formants,
            gain,
            pan,
            stop,
            ..Say::default()
        };
    }
    fn tick(&mut self, n: &mut Noise, sr: f32) -> (f32, f32) {
        if !self.on {
            return (0.0, 0.0);
        }
        self.t += 1.0 / sr;
        let k = self.t / self.long;
        if k >= 1.0 + if self.stop { 0.0 } else { 0.6 } {
            self.on = false;
            return (0.0, 0.0);
        }
        let env = if k < 0.12 {
            k / 0.12
        } else if k < 1.0 {
            1.0 - 0.25 * (k - 0.12)
        } else {
            0.75 * (1.0 - (k - 1.0) / 0.6)
        };
        let pitch = self.f0 * (1.0 + self.rise * (k * 3.0).min(1.0) - 0.18 * (k - 0.4).max(0.0));
        self.phase = (self.phase + pitch / sr).fract();
        let buzz = self.lp.low(2.0 * self.phase - 1.0, 2400.0, sr) + 0.12 * n.white();
        let mut y = 0.0;
        for (i, fr) in self.formants.iter().enumerate() {
            let q = [0.14, 0.1, 0.09][i];
            let g = [1.0, 0.7, 0.3][i];
            y += g * self.f[i].tick(buzz, *fr, q, sr).band;
        }
        let v = settled(y * env.max(0.0) * self.gain);
        let (l, r) = pan(self.pan);
        (v * l, v * r)
    }
}

/// A struck thing: a few modes ringing down, and a tick of noise.
#[derive(Clone, Copy, Default)]
struct Knock {
    t: f32,
    on: bool,
    hz: [f32; 3],
    decay: [f32; 3],
    amp: [f32; 3],
    ph: [f32; 3],
    tick: f32,
    gain: f32,
    pan: f32,
    bp: Svf,
}

impl Knock {
    fn start(
        &mut self,
        hz: [f32; 3],
        decay: [f32; 3],
        amp: [f32; 3],
        tick: f32,
        gain: f32,
        pan: f32,
    ) {
        *self = Knock {
            on: true,
            hz,
            decay,
            amp,
            tick,
            gain,
            pan,
            ..Knock::default()
        };
    }
    fn tick(&mut self, n: &mut Noise, sr: f32) -> (f32, f32) {
        if !self.on {
            return (0.0, 0.0);
        }
        self.t += 1.0 / sr;
        let mut y = 0.0;
        for i in 0..3 {
            self.ph[i] = (self.ph[i] + self.hz[i] / sr).fract();
            y += self.amp[i]
                * fall(self.t, self.decay[i])
                * (self.ph[i] * std::f32::consts::TAU).sin();
        }
        let hit = fall(self.t, 0.004) * self.tick;
        y += self
            .bp
            .tick(n.white() * hit, self.hz[1] * 1.7, 0.5, sr)
            .band;
        if self.t > self.decay[0] * 9.0 && self.t > 0.03 {
            self.on = false;
        }
        let v = settled(y * self.gain);
        let (l, r) = pan(self.pan);
        (v * l, v * r)
    }
}

/// The frame's creak: stick and slip, a wooden squeal.
#[derive(Clone, Copy, Default)]
struct Creak {
    t: f32,
    long: f32,
    rate: f32,
    hz: f32,
    gain: f32,
    pan: f32,
    ph: f32,
    bp: Svf,
    bp2: Svf,
}

impl Creak {
    fn start(&mut self, long: f32, rate: f32, hz: f32, gain: f32, pan: f32) {
        *self = Creak {
            long,
            rate,
            hz,
            gain,
            pan,
            ..Creak::default()
        };
    }
    fn tick(&mut self, n: &mut Noise, sr: f32) -> (f32, f32) {
        if self.long <= 0.0 || self.t > self.long {
            return (0.0, 0.0);
        }
        self.t += 1.0 / sr;
        let k = self.t / self.long;
        let rate = self.rate * (1.0 - 0.4 * k) * (1.0 + 0.3 * n.white());
        self.ph += rate / sr;
        let pulse = if self.ph >= 1.0 {
            self.ph -= 1.0;
            1.0
        } else {
            0.0
        };
        let env = (k * 10.0).min(1.0) * (1.0 - k);
        let x = pulse * 6.0 + 0.04 * n.white();
        let y = self.bp.tick(x, self.hz * (1.0 - 0.15 * k), 0.06, sr).band
            + 0.5 * self.bp2.tick(x, self.hz * 2.7, 0.1, sr).band;
        let v = settled(y * env * self.gain);
        let (l, r) = pan(self.pan);
        (v * l, v * r)
    }
}

/// The dinner bell: a bronze bell's partials, struck again and again.
#[derive(Clone, Copy, Default)]
struct Bell {
    t: f32,
    on: bool,
    ph: [f32; 7],
}

const BELL: [(f32, f32, f32); 7] = [
    (0.5, 0.5, 2.6),
    (1.0, 1.0, 1.8),
    (1.19, 0.6, 1.3),
    (1.5, 0.45, 1.0),
    (2.0, 0.35, 0.8),
    (2.52, 0.2, 0.5),
    (3.0, 0.15, 0.35),
];

impl Bell {
    fn tick(&mut self, sr: f32) -> f32 {
        if !self.on {
            return 0.0;
        }
        self.t += 1.0 / sr;
        let mut y = 0.0;
        for (i, (r, a, d)) in BELL.iter().enumerate() {
            self.ph[i] = (self.ph[i] + 620.0 * r / sr).fract();
            y += a * fall(self.t, *d) * (self.ph[i] * std::f32::consts::TAU).sin();
        }
        if self.t > 14.0 {
            self.on = false;
        }
        settled(y)
    }
}

/// Each crew's voice: a pitch and a vowel's formants (the neighbours, `NEIGHBOURS`, the last).
fn crew_voice(v: u8) -> (f32, [f32; 3]) {
    match v {
        0 => (118.0, [520.0, 880.0, 2450.0]),
        1 => (138.0, [760.0, 1180.0, 2500.0]),
        2 => (108.0, [430.0, 1750.0, 2550.0]),
        3 => (152.0, [360.0, 780.0, 2300.0]),
        4..=8 => (125.0 + f32::from(v) * 6.0, [600.0, 1000.0, 2400.0]),
        _ => (100.0, [600.0, 950.0, 2400.0]),
    }
}

struct Voice {
    shared: Arc<Shared>,
    sr: f32,
    noise: Noise,
    says: [Say; 10],
    knocks: [Knock; 10],
    creaks: [Creak; 3],
    bell: Bell,
    queue: Vec<Hit>,
    pink: Pink,
    wind: OnePole,
    gust: f32,
    rub: Svf,
    lark_t: f32,
    lark_ph: f32,
    next: usize,
}

impl Voice {
    fn new(shared: Arc<Shared>, sr: f32) -> Voice {
        Voice {
            shared,
            sr,
            noise: Noise::new(0x8A7),
            says: [Say::default(); 10],
            knocks: [Knock::default(); 10],
            creaks: [Creak::default(); 3],
            bell: Bell::default(),
            queue: Vec::with_capacity(MOST_HITS),
            pink: Pink::default(),
            wind: OnePole::default(),
            gust: 0.0,
            rub: Svf::default(),
            lark_t: 3.0,
            lark_ph: 0.0,
            next: 0,
        }
    }

    fn say(&mut self) -> &mut Say {
        let i = (0..self.says.len())
            .find(|&i| !self.says[i].on)
            .unwrap_or(self.next % self.says.len());
        self.next = self.next.wrapping_add(1);
        &mut self.says[i]
    }

    fn knock(&mut self) -> &mut Knock {
        let i = (0..self.knocks.len())
            .find(|&i| !self.knocks[i].on)
            .unwrap_or(self.next % self.knocks.len());
        self.next = self.next.wrapping_add(1);
        &mut self.knocks[i]
    }

    fn play(&mut self, h: Hit) {
        let j = self.noise.uniform();
        match h {
            Hit::Click => self.knock().start(
                [1900.0, 3100.0, 5200.0],
                [0.006, 0.004, 0.003],
                [0.5, 0.3, 0.2],
                0.25,
                0.018,
                0.0,
            ),
            Hit::Call => {
                let f = 132.0 * (1.0 + 0.04 * j);
                self.say()
                    .start(f, 0.22, 0.3, [700.0, 1220.0, 2600.0], [0.85, -0.45], true);
            }
            Hit::Heave { voice, pan, good } => self.heave(voice, pan, good, j),
            Hit::Peg { i, voice, pan } => {
                let base = 420.0
                    * (1.0 + 0.06 * f32::from(i))
                    * if voice >= 9 {
                        0.85
                    } else {
                        1.0 + 0.05 * f32::from(voice % 4)
                    };
                self.knock().start(
                    [base, base * 2.31, base * 4.2],
                    [0.07, 0.03, 0.012],
                    [0.8, 0.45, 0.2],
                    0.9,
                    0.5,
                    pan,
                );
            }
            Hit::Nail { pan } => self.knock().start(
                [1650.0, 2900.0, 4700.0],
                [0.05, 0.03, 0.02],
                [0.4, 0.5, 0.3],
                0.8,
                0.35,
                pan,
            ),
            Hit::Bind { pan } => self.creaks[0].start(0.55, 38.0, 430.0, 0.5, pan),
            Hit::Slip => {
                self.creaks[1].start(1.1, 24.0, 260.0, 0.7, 0.0);
                self.knock().start(
                    [62.0, 140.0, 310.0],
                    [0.25, 0.08, 0.04],
                    [1.0, 0.5, 0.3],
                    0.6,
                    0.6,
                    0.0,
                );
                for k in 0..3 {
                    let f = 96.0 + 14.0 * k as f32;
                    self.say().start(
                        f,
                        -0.1,
                        0.5,
                        [520.0, 850.0, 2400.0],
                        [0.18, -0.4 + 0.4 * k as f32],
                        false,
                    );
                }
            }
            Hit::Stood => self.knock().start(
                [55.0, 118.0, 260.0],
                [0.3, 0.1, 0.05],
                [1.0, 0.45, 0.25],
                0.7,
                0.7,
                0.0,
            ),
            Hit::Timber { pan } => self.knock().start(
                [68.0, 151.0, 335.0],
                [0.22, 0.08, 0.035],
                [0.8, 0.4, 0.2],
                0.45,
                0.55,
                pan,
            ),
            Hit::Bell => {
                self.bell.t = 0.0;
                self.bell.on = true;
            }
            Hit::Hoof { pan, vel } => self.knock().start(
                [520.0, 980.0, 1900.0],
                [0.02, 0.012, 0.006],
                [0.6, 0.4, 0.2],
                0.5,
                0.25 * vel,
                pan,
            ),
        }
    }

    fn heave(&mut self, voice: u8, pan: f32, good: bool, j: f32) {
        let (f0, fm) = crew_voice(voice);
        let n = if voice >= 9 { 3 } else { 1 };
        for k in 0..n {
            let d = 1.0 + 0.035 * (k as f32 - 1.0) + 0.02 * j;
            let g = if good { 0.36 } else { 0.22 } / (n as f32).sqrt();
            let p = (pan + 0.15 * (k as f32 - 1.0)).clamp(-1.0, 1.0);
            self.say()
                .start(f0 * d, 0.08, 0.16, [fm[0] * d, fm[1], fm[2]], [g, p], false);
        }
        // the pikes' irons biting into the timber
        self.knock().start(
            [95.0, 210.0, 640.0],
            [0.09, 0.04, 0.015],
            [0.8, 0.4, 0.25],
            0.3,
            0.22,
            pan * 0.7,
        );
    }

    fn bed(&mut self, sr: f32) -> (f32, f32) {
        let still = self.shared.still.get().clamp(0.0, 1.0);
        let dusk = self.shared.dusk.get().clamp(0.0, 1.0);
        // the wind in the grass, in slow gusts
        self.gust += (self.noise.white() * 0.5 - self.gust) * (0.4 / sr);
        let g = 0.5 + self.gust.clamp(-0.5, 0.5);
        let w = self.pink.tick(self.noise.white());
        let wind = self.wind.low(w, 500.0 + 500.0 * g, sr) * 0.12 * g * (1.0 - 0.6 * dusk);
        // the frame's rub as it rises
        let rising = self.shared.rising.get();
        let rising = if rising.is_finite() {
            rising.clamp(0.0, 30.0)
        } else {
            0.0
        };
        let rub = self
            .rub
            .tick(self.noise.white(), 300.0 + 12.0 * rising, 0.3, sr)
            .band
            * (rising / 30.0)
            * 0.5
            * (1.0 - still);
        // a meadowlark now and then, far off: a falling run of slurred whistles
        self.lark_t -= 1.0 / sr;
        let mut lark = 0.0;
        if self.lark_t < 0.0 {
            let k = -self.lark_t;
            if k > 1.3 {
                self.lark_t = 7.0 + 6.0 * self.noise.uniform();
            } else if dusk < 0.7 {
                let note = (k / 0.26).floor();
                let into = (k / 0.26).fract();
                let hz = 3400.0 - 330.0 * note + 600.0 * (1.0 - into) * (note % 2.0);
                self.lark_ph = (self.lark_ph + hz / sr).fract();
                lark = (self.lark_ph * std::f32::consts::TAU).sin()
                    * (into * std::f32::consts::PI).sin()
                    * 0.03;
            }
        }
        let c = wind + rub;
        (c + lark * 0.6, c + lark)
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.sr = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).max(8000.0);
        if let Ok(mut h) = self.shared.hits.try_lock() {
            std::mem::swap(&mut self.queue, &mut h);
        }
        let mut q = std::mem::take(&mut self.queue);
        for hit in q.drain(..) {
            self.play(hit);
        }
        self.queue = q;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = self.bed(sr);
            for s in &mut self.says {
                let (a, b) = s.tick(&mut self.noise, sr);
                l += a;
                r += b;
            }
            for k in &mut self.knocks {
                let (a, b) = k.tick(&mut self.noise, sr);
                l += a;
                r += b;
            }
            for c in &mut self.creaks {
                let (a, b) = c.tick(&mut self.noise, sr);
                l += a;
                r += b;
            }
            let b = self.bell.tick(sr) * 0.22;
            l += b * 0.8;
            r += b;
            put(frame, rest(soft(l * 0.7)), rest(soft(r * 0.7)));
        }
    }
}
