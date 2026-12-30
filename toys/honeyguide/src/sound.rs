//! The sound, made live from the hunt. The voices are the hunt's own: each hunter's "brrr-hm" (a voice
//! through its vowel's resonances, the trill a tongue interrupting the breath some 25 times a second, then
//! the hum with the lips closed), each hunter a little higher or lower than the next, so a friend's call is
//! known as theirs; the honeyguide's dry chatter of "tya" notes; the bees' hum, rising when they boil out
//! and sinking under the smoke; the axe in green wood; the bundle's crackle; the cicadas of the miombo by
//! day and the crickets at dusk.
//!
//! Over them, the turns of the hunt are played on an mbira as Zimbabwe and Mozambique play it, with bottle
//! caps on its soundboard buzzing against it, in its calabash: a figure as the bird comes, another as the
//! nest is found, the longest as the comb comes out; a run up as a friend comes, down as one goes.
//!
//! All the room the audio thread needs is made in `Sound::synth`, before it runs; it never waits on a lock.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, settled, soft, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a hunter's call: their voice's pitch (Hz), where (-1..1)
    Call { hz: f32, pan: f32 },
    /// a burst of the bird's chatter
    Chat { pan: f32, notes: u8 },
    /// the axe going in
    Chop { pan: f32 },
    /// an mbira figure: up to eight notes (scale steps; negative ends it), the gap between (s)
    Figure { steps: [i8; 8], gap: f32, vel: f32 },
}

const MAX_HITS: usize = 32;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

/// What the main thread keeps the sound told of, frame by frame.
#[derive(Default)]
pub struct Ears {
    pub bees: Ear,
    pub bees_pan: Ear,
    pub angry: Ear,
    pub fire: Ear,
    pub steps: Ear,
    pub dusk: Ear,
    pub night: Ear,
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
        Box::new(Woods::new(self.shared.clone(), self.ears.clone()))
    }
}

/// The mbira's notes: a heptatonic scale from G (Hz), as its keys run.
const SCALE: [f32; 15] = [
    98.0, 110.0, 123.5, 130.8, 146.8, 164.8, 185.0, 196.0, 220.0, 246.9, 261.6, 293.7, 329.6,
    370.0, 392.0,
];

#[derive(Clone, Copy, Default)]
struct Call {
    on: bool,
    t: f32,
    hz: f32,
    pan: f32,
    ph: f32,
    f1: Svf,
    f2: Svf,
    nasal: OnePole,
}

impl Call {
    /// "brrr" for 0.55 s, a breath, then "hm" for 0.3 s.
    fn tick(&mut self, sr: f32, noise: &mut Noise) -> f32 {
        let t = self.t;
        self.t += 1.0 / sr;
        if t > 1.05 {
            self.on = false;
            return 0.0;
        }
        let brrr = t < 0.55;
        let hm = (0.62..0.95).contains(&t);
        let (hz, env) = if brrr {
            (
                self.hz * (1.04 - 0.06 * t),
                (t / 0.03).min(1.0) * (1.0 - ((t - 0.48) / 0.07).clamp(0.0, 1.0)),
            )
        } else if hm {
            let u = t - 0.62;
            (
                self.hz * (0.92 - 0.14 * u),
                (u / 0.03).min(1.0) * (1.0 - ((u - 0.22) / 0.11).clamp(0.0, 1.0)),
            )
        } else {
            (self.hz, 0.0)
        };
        self.ph = (self.ph + hz / sr).fract();
        // the glottal pulse: a falling saw, a breath of noise in it
        let src = 1.0 - 2.0 * self.ph + 0.08 * noise.white();
        let v = if brrr {
            // the tongue's trill closes the mouth some 25 times a second
            let trill = 0.5 + 0.5 * (TAU * 26.0 * t).sin();
            let a = self.f1.tick(src, 480.0, 4.0, sr).band;
            let b = self.f2.tick(src, 1150.0, 6.0, sr).band;
            (a + 0.55 * b) * (0.25 + 0.75 * trill * trill)
        } else {
            // lips closed: the hum through the nose
            self.nasal.low(src, 380.0, sr) * 1.4
        };
        settled(v * env)
    }
}

#[derive(Clone, Copy, Default)]
struct Chat {
    on: bool,
    t: f32,
    notes: u8,
    pan: f32,
    ph: f32,
    bp: Svf,
}

impl Chat {
    /// "tya" notes, a dozen a second: each a dry chirp falling and a scrape of noise.
    fn tick(&mut self, sr: f32, noise: &mut Noise) -> f32 {
        let t = self.t;
        self.t += 1.0 / sr;
        let per = 0.085;
        let k = (t / per) as u8;
        if k >= self.notes {
            self.on = false;
            return 0.0;
        }
        let u = t - k as f32 * per;
        let env = (u / 0.004).min(1.0) * fall(u, 0.016);
        let hz = 3300.0 - 9000.0 * u + 120.0 * (k % 2) as f32;
        self.ph = (self.ph + hz / sr).fract();
        let tone = (TAU * self.ph).sin() + 0.35 * (2.0 * TAU * self.ph).sin();
        let scrape = self.bp.tick(noise.white(), 4200.0, 2.0, sr).band;
        settled((0.55 * tone + 1.3 * scrape) * env)
    }
}

#[derive(Clone, Copy, Default)]
struct Chop {
    on: bool,
    t: f32,
    pan: f32,
    body: Svf,
    click: Svf,
}

impl Chop {
    fn tick(&mut self, sr: f32, noise: &mut Noise) -> f32 {
        let t = self.t;
        self.t += 1.0 / sr;
        if t > 0.5 {
            self.on = false;
            return 0.0;
        }
        let n = noise.white();
        let thud = self.body.tick(n * fall(t, 0.02), 170.0, 9.0, sr).band * 3.0;
        let snap = self.click.tick(n, 2400.0, 3.0, sr).band * fall(t, 0.006);
        settled(thud + 0.8 * snap)
    }
}

/// One struck key of the mbira: its fundamental and the bar's inharmonic overtone, and what it sets the
/// bottle caps buzzing with.
#[derive(Clone, Copy, Default)]
struct Key {
    on: bool,
    t: f32,
    hz: f32,
    vel: f32,
    ph: [f32; 3],
}

impl Key {
    fn tick(&mut self, sr: f32) -> (f32, f32) {
        let t = self.t;
        self.t += 1.0 / sr;
        if t > 3.0 {
            self.on = false;
            return (0.0, 0.0);
        }
        let parts = [(1.0, 1.0, 1.4), (2.0, 0.12, 0.5), (5.9, 0.22, 0.07)];
        let mut s = 0.0;
        for (i, (m, a, d)) in parts.iter().enumerate() {
            self.ph[i] = (self.ph[i] + self.hz * m / sr).fract();
            s += a * (TAU * self.ph[i]).sin() * fall(t, *d);
        }
        let attack = (t / 0.002).min(1.0);
        let e = fall(t, 1.4) * self.vel;
        (s * attack * self.vel, e)
    }
}

/// A short room: a calabash's ring and a little air.
struct Room {
    buf: Vec<f32>,
    taps: [usize; 3],
    at: usize,
}

impl Room {
    fn new() -> Room {
        Room {
            buf: vec![0.0; 192_000 / 4],
            taps: [1, 1, 1],
            at: 0,
        }
    }

    fn prepare(&mut self, sr: f32) {
        let n = self.buf.len();
        self.taps = [
            ((0.031 * sr) as usize).clamp(1, n - 1),
            ((0.047 * sr) as usize).clamp(1, n - 1),
            ((0.071 * sr) as usize).clamp(1, n - 1),
        ];
        self.buf.iter_mut().for_each(|x| *x = 0.0);
    }

    fn tick(&mut self, x: f32) -> f32 {
        let n = self.buf.len();
        let mut wet = 0.0;
        for (i, d) in self.taps.iter().enumerate() {
            wet += self.buf[(self.at + n - d) % n] * [0.4, 0.3, 0.22][i];
        }
        self.buf[self.at] = rest(x + wet * 0.55);
        self.at = (self.at + 1) % n;
        wet
    }
}

/// A figure waiting to be played: its steps and when the next is due.
#[derive(Clone, Copy, Default)]
struct Due {
    steps: [i8; 8],
    gap: f32,
    vel: f32,
    next: usize,
    wait: f32,
    on: bool,
}

struct Woods {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    sr: f32,
    noise: Noise,
    calls: [Call; 4],
    chats: [Chat; 2],
    chops: [Chop; 3],
    keys: [Key; 12],
    due: [Due; 4],
    bees: [f32; 5],
    bee_lp: OnePole,
    bee_level: f32,
    buzz: Svf,
    gourd: Svf,
    cicada: Svf,
    cicada_t: f32,
    crickets: f32,
    crackle: Svf,
    steps: Svf,
    room: Room,
    hits: Vec<Hit>,
}

impl Woods {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Woods {
        Woods {
            shared,
            ears,
            sr: 48_000.0,
            noise: Noise::new(0x1ee7),
            calls: [Call::default(); 4],
            chats: [Chat::default(); 2],
            chops: [Chop::default(); 3],
            keys: [Key::default(); 12],
            due: [Due::default(); 4],
            bees: [0.0; 5],
            bee_lp: OnePole::default(),
            bee_level: 0.0,
            buzz: Svf::default(),
            gourd: Svf::default(),
            cicada: Svf::default(),
            cicada_t: 0.0,
            crickets: 0.0,
            crackle: Svf::default(),
            steps: Svf::default(),
            room: Room::new(),
            hits: Vec::with_capacity(MAX_HITS),
        }
    }

    fn take(&mut self) {
        if let Ok(mut s) = self.shared.try_lock() {
            std::mem::swap(&mut self.hits, &mut s.hits);
        }
        for i in 0..self.hits.len() {
            let h = self.hits[i];
            self.start(h);
        }
        self.hits.clear();
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Call { hz, pan } => {
                if let Some(v) = free(&mut self.calls, |v| v.on, |v| v.t) {
                    *v = Call {
                        on: true,
                        hz: hz.clamp(60.0, 300.0),
                        pan,
                        ..Call::default()
                    };
                }
            }
            Hit::Chat { pan, notes } => {
                if let Some(v) = free(&mut self.chats, |v| v.on, |v| v.t) {
                    *v = Chat {
                        on: true,
                        notes: notes.clamp(1, 12),
                        pan,
                        ..Chat::default()
                    };
                }
            }
            Hit::Chop { pan } => {
                if let Some(v) = free(&mut self.chops, |v| v.on, |v| v.t) {
                    *v = Chop {
                        on: true,
                        pan,
                        ..Chop::default()
                    };
                }
            }
            Hit::Figure { steps, gap, vel } => {
                if let Some(d) = free(&mut self.due, |d| d.on, |d| d.next as f32) {
                    *d = Due {
                        steps,
                        gap: gap.clamp(0.03, 1.0),
                        vel: vel.clamp(0.0, 1.0),
                        next: 0,
                        wait: 0.0,
                        on: true,
                    };
                }
            }
        }
    }

    fn strike(&mut self, step: i8, vel: f32) {
        let hz = SCALE[(step.max(0) as usize).min(SCALE.len() - 1)];
        if let Some(k) = free(&mut self.keys, |k| k.on, |k| k.t) {
            *k = Key {
                on: true,
                hz,
                vel,
                ..Key::default()
            };
        }
    }

    /// The figures' notes as they fall due.
    fn figures(&mut self, dt: f32) {
        for i in 0..self.due.len() {
            if !self.due[i].on {
                continue;
            }
            self.due[i].wait -= dt;
            if self.due[i].wait > 0.0 {
                continue;
            }
            let d = self.due[i];
            let step = d.steps.get(d.next).copied().unwrap_or(-1);
            if step < 0 {
                self.due[i].on = false;
                continue;
            }
            self.strike(step, d.vel);
            self.due[i].next += 1;
            self.due[i].wait = d.gap;
        }
    }

    fn mbira(&mut self) -> f32 {
        let sr = self.sr;
        let mut s = 0.0;
        let mut drive = 0.0;
        for k in &mut self.keys {
            if k.on {
                let (x, e) = k.tick(sr);
                s += x;
                drive += e;
            }
        }
        // the bottle caps: loose metal against the board, rattling whenever the keys ring hard enough
        let n = self.noise.white();
        let rattle = if s.abs() > 0.12 * drive.max(1e-3) {
            n
        } else {
            0.0
        };
        let buzz = self.buzz.tick(rattle * drive, 3600.0, 1.2, sr).band;
        let body = self.gourd.tick(s, 240.0, 1.5, sr).band;
        s * 0.7 + body * 0.35 + buzz * 0.35
    }

    /// The miombo by day: cicadas in long pulsing bursts; at dusk crickets; the bees at the nest.
    fn woods(&mut self) -> (f32, f32) {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let dusk = self.ears.dusk.get().clamp(0.0, 1.0);
        let night = self.ears.night.get().clamp(0.0, 1.0);
        self.cicada_t += dt;
        let swell = 0.5 + 0.5 * (TAU * self.cicada_t / 7.0).sin();
        let pulse = 0.5 + 0.5 * (TAU * 95.0 * self.cicada_t).sin();
        let n = self.noise.white();
        let cic = self.cicada.tick(n, 5200.0, 8.0, sr).band * pulse * swell * 0.05 * (1.0 - night);
        self.crickets = (self.crickets + 4400.0 * dt).fract();
        let chirp = ((TAU * 3.3 * self.cicada_t).sin() > 0.6) as u8 as f32;
        let crick = (TAU * self.crickets).sin() * chirp * 0.02 * dusk.max(night);
        // the bees: five wings a little apart, their hum swelling with how many are out
        let want = self.ears.bees.get().clamp(0.0, 1.5);
        self.bee_level += (want - self.bee_level) * (1.0 - (-dt / 0.3).exp());
        let angry = self.ears.angry.get().clamp(0.0, 1.0);
        let mut hum = 0.0;
        for (i, ph) in self.bees.iter_mut().enumerate() {
            let hz = 212.0
                + 11.0 * i as f32
                + 70.0 * angry
                + 3.0 * (self.cicada_t * (1.3 + i as f32)).sin();
            *ph = (*ph + hz / sr).fract();
            hum += 1.0 - 2.0 * *ph;
        }
        let hum = self.bee_lp.low(hum, 900.0 + 900.0 * angry, sr) * 0.05 * self.bee_level;
        // the bundle's fire crackling, the hunters' feet in the dry leaves
        let fire = self.ears.fire.get().clamp(0.0, 1.0);
        let pop = if self.noise.uniform() < 0.004 * fire {
            1.0
        } else {
            0.0
        };
        let crack = self
            .crackle
            .tick(pop + 0.04 * n * fire, 1800.0, 2.0, sr)
            .band
            * 0.5;
        let walk = self.ears.steps.get().clamp(0.0, 3.0);
        let crunch = if self.noise.uniform() < 0.0016 * walk {
            1.0
        } else {
            0.0
        };
        let leaves = self
            .steps
            .tick(crunch + 0.02 * n * walk, 3000.0, 1.5, sr)
            .band
            * 0.18;
        let bp = self.ears.bees_pan.get().clamp(-1.0, 1.0);
        let (bl, br) = pan(bp);
        let bed = cic + crick + crack + leaves;
        (bed + hum * bl, bed + hum * br)
    }
}

/// A free voice, or the oldest if none is.
fn free<T>(vs: &mut [T], on: impl Fn(&T) -> bool, age: impl Fn(&T) -> f32) -> Option<&mut T> {
    let i = vs.iter().position(|v| !on(v)).or_else(|| {
        vs.iter()
            .enumerate()
            .max_by(|a, b| age(a.1).total_cmp(&age(b.1)))
            .map(|(i, _)| i)
    })?;
    vs.get_mut(i)
}

impl Synth for Woods {
    fn prepare(&mut self, rate: f64) {
        self.sr = (rate as f32).clamp(8_000.0, 192_000.0);
        self.room.prepare(self.sr);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).clamp(8_000.0, 192_000.0);
        if (sr - self.sr).abs() > 1.0 {
            self.prepare(rate);
        }
        self.take();
        let ch = channels.max(1);
        let dt = 1.0 / self.sr;
        for frame in out.chunks_mut(ch) {
            self.figures(dt);
            let mut l = 0.0;
            let mut r = 0.0;
            for i in 0..self.calls.len() {
                if self.calls[i].on {
                    let s = self.calls[i].tick(self.sr, &mut self.noise) * 0.55;
                    let (a, b) = pan(self.calls[i].pan);
                    l += s * a;
                    r += s * b;
                }
            }
            for i in 0..self.chats.len() {
                if self.chats[i].on {
                    let s = self.chats[i].tick(self.sr, &mut self.noise) * 0.32;
                    let (a, b) = pan(self.chats[i].pan);
                    l += s * a;
                    r += s * b;
                }
            }
            for i in 0..self.chops.len() {
                if self.chops[i].on {
                    let s = self.chops[i].tick(self.sr, &mut self.noise) * 0.5;
                    let (a, b) = pan(self.chops[i].pan);
                    l += s * a;
                    r += s * b;
                }
            }
            let m = self.mbira() * 0.4;
            let (wl, wr) = self.woods();
            let dry_l = l + m + wl;
            let dry_r = r + m + wr;
            let wet = self.room.tick(0.5 * (l + r) + m);
            let g = 0.62;
            put(
                frame,
                soft(g * (dry_l + 0.25 * wet)),
                soft(g * (dry_r + 0.25 * wet)),
            );
        }
    }
}
