//! The sound, as a Films Division short of 1974 carried it: one mono track, read as light off the print (its
//! highs gone soft, the grain's hiss), the score's Indian instruments recorded close. The fight plays it.
//!
//! - A dholak on the roof keeps a keherwa (eight beats, dha ge na ti na ka dhi na) under the fight, louder
//!   and quicker while the lines are crossed; it counts each round in, and plays the winner off.
//! - Each flier's spool (the bamboo charkhi) rattles as line runs off it or back, as fast as the line moves:
//!   the first player's a little higher than the second's, so you hear whose line is running.
//! - Where the lines cross, the glass rasps, and a thin note in the worn line rises as it nears parting.
//! - A line parts with a snap and a twang, and the winner's roof shouts "kai po che" (Gujarati, "it's cut",
//!   the cry of every Uttarayan roof), a few voices together. Other roofs shout it now and then, far off.
//! - The wind over the roofs, while it blows.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{optical::Track, rest, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A count-in beat; `go`: the round is on.
    Beat {
        go: bool,
    },
    /// The lines touched.
    Cross,
    /// A line parted; `near`: the shout is the listener's own roof's (1) or far off (0).
    Snap,
    Shout {
        near: f32,
    },
    /// The match is won: the dholak plays them off.
    Won,
}

const MAX_HITS: usize = 32;

/// What the fight tells the sound, every frame.
#[derive(Default)]
pub struct Ears {
    /// How fast each line runs (points a second).
    pub feed: [Ear; 2],
    /// How fast the lines rub where they cross (points a second; 0 uncrossed).
    pub rub: Ear,
    /// The worse line's wear at the crossing (0..1).
    pub worn: Ear,
    /// The wind (points a second).
    pub wind: Ear,
    /// Whether a round is being fought (the dholak's spirit), 0..1.
    pub heat: Ear,
}

struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone)]
pub struct Sound {
    q: Arc<Mutex<Shared>>,
    pub ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            q: Arc::new(Mutex::new(Shared {
                hits: Vec::with_capacity(MAX_HITS),
            })),
            ears: Arc::new(Ears::default()),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.q.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.q.clone(), self.ears.clone()))
    }
}

/// One drum stroke on the dholak: the left head's boom (its pitch pressed down by the palm), the right
/// head's ring, and the slap.
#[derive(Default, Clone, Copy)]
struct Drum {
    bass: Strike,
    treble: Strike,
    slap: Strike,
    ph: [f32; 3],
    vel: f32,
}

impl Drum {
    fn strike(&mut self, bass: bool, treble: bool, vel: f32) {
        if bass {
            self.bass.start(0.002, 0.42);
        }
        if treble {
            self.treble.start(0.001, 0.16);
            self.slap.start(0.0005, 0.03);
        }
        self.vel = vel;
    }
    fn tick(&mut self, n: f32, sr: f32) -> f32 {
        let mut y = 0.0;
        if self.bass.sounding() {
            let age = self.bass.age();
            let hz = 92.0 + 60.0 * (-age * 18.0).exp();
            self.ph[0] = (self.ph[0] + hz / sr).fract();
            y += (self.ph[0] * TAU).sin() * self.bass.tick(sr) * 0.9;
        }
        if self.treble.sounding() {
            self.ph[1] = (self.ph[1] + 410.0 / sr).fract();
            self.ph[2] = (self.ph[2] + 640.0 / sr).fract();
            let e = self.treble.tick(sr);
            y += ((self.ph[1] * TAU).sin() + 0.45 * (self.ph[2] * TAU).sin()) * e * 0.4;
        }
        if self.slap.sounding() {
            y += n * self.slap.tick(sr) * 0.5;
        }
        y * self.vel
    }
}

/// A voice shouting "kai po che": a buzzing throat through three formants, moved from vowel to vowel.
#[derive(Default, Clone, Copy)]
struct Shouter {
    t: f32,
    on: bool,
    ph: f32,
    f: [Svf; 3],
    pitch: f32,
    gain: f32,
    delay: f32,
    dark: OnePole,
}

/// The shout's sounds in order: until when (s), the formants, how voiced (0 a hiss).
const SHOUT: [(f32, [f32; 3], f32); 7] = [
    (0.03, [1800.0, 2600.0, 3400.0], 0.0),
    (0.15, [800.0, 1250.0, 2550.0], 1.0),
    (0.22, [330.0, 2250.0, 2950.0], 1.0),
    (0.27, [500.0, 900.0, 2500.0], 0.0),
    (0.40, [520.0, 860.0, 2500.0], 1.0),
    (0.47, [2600.0, 3300.0, 4200.0], 0.0),
    (0.85, [480.0, 2050.0, 2650.0], 1.0),
];

impl Shouter {
    fn start(&mut self, pitch: f32, gain: f32, delay: f32) {
        *self = Shouter {
            pitch,
            gain,
            delay,
            on: true,
            ..Default::default()
        };
    }
    fn tick(&mut self, n: f32, sr: f32) -> f32 {
        if !self.on {
            return 0.0;
        }
        self.t += 1.0 / sr;
        let t = self.t - self.delay;
        if t < 0.0 {
            return 0.0;
        }
        let Some(k) = SHOUT.iter().position(|s| t < s.0) else {
            self.on = false;
            self.f = Default::default();
            return 0.0;
        };
        let (end, f, voiced) = SHOUT[k];
        let start = if k == 0 { 0.0 } else { SHOUT[k - 1].0 };
        let u = ((t - start) / (end - start)).clamp(0.0, 1.0);
        // the pitch rises through the shout and falls off the long last vowel
        let hz = self.pitch * (1.0 + 0.25 * (t / 0.5).min(1.0) - 0.3 * ((t - 0.5).max(0.0) / 0.35));
        self.ph = (self.ph + hz / sr).fract();
        let buzz = 1.0 - 2.0 * self.ph;
        let src = if voiced > 0.5 {
            buzz + 0.15 * n
        } else {
            n * 0.9
        };
        let env = (u * 8.0).min(1.0) * if k == 6 { 1.0 - u * u } else { 1.0 };
        let mut y = 0.0;
        for (i, flt) in self.f.iter_mut().enumerate() {
            let g = [1.0, 0.6, 0.3][i];
            y += flt.tick(src, f[i], 0.18, sr).band * g;
        }
        self.dark.low(y * env * self.gain, 3200.0, sr)
    }
}

struct Voice {
    q: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    noise: Noise,
    pink: Pink,
    track: Track,
    drum: Drum,
    lead: Drum,
    /// the keherwa's clock (beats of eight)
    beat: f32,
    step: usize,
    spool: [(f32, Svf, Glide); 2],
    rasp: (Svf, Glide, f32),
    squeal: (f32, Glide),
    wind: (OnePole, Glide),
    shouts: [Shouter; 8],
    twang: (Strike, f32),
    tick: Strike,
    far: f32,
    won: f32,
    heat: Glide,
}

/// The keherwa's eight strokes: (bass, treble, how hard).
const KEHERWA: [(bool, bool, f32); 8] = [
    (true, true, 1.0),
    (true, false, 0.6),
    (false, true, 0.7),
    (false, true, 0.35),
    (false, true, 0.6),
    (false, true, 0.35),
    (true, true, 0.85),
    (false, true, 0.6),
];

impl Voice {
    fn new(q: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        Voice {
            q,
            ears,
            pending: Vec::with_capacity(MAX_HITS),
            noise: Noise::new(0x6b17e),
            pink: Pink::default(),
            track: Track::new(6500.0, 0.006),
            drum: Drum::default(),
            lead: Drum::default(),
            beat: 0.0,
            step: 0,
            spool: [(0.0, Svf::default(), Glide::default()); 2],
            rasp: (Svf::default(), Glide::default(), 0.0),
            squeal: (0.0, Glide::default()),
            wind: (OnePole::default(), Glide::default()),
            shouts: [Shouter::default(); 8],
            twang: (Strike::default(), 0.0),
            tick: Strike::default(),
            far: 4.0,
            won: 0.0,
            heat: Glide::default(),
        }
    }

    fn shout(&mut self, near: f32) {
        // a few voices on a roof, not quite together
        let n = if near > 0.5 { 4 } else { 2 };
        let base = if near > 0.5 { 0 } else { 4 };
        for k in 0..n {
            let pitch = [235.0, 262.0, 205.0, 290.0][k] * (0.97 + 0.06 * self.noise.uniform());
            let gain = if near > 0.5 { 0.30 } else { 0.06 };
            self.shouts[base + k].start(pitch, gain, k as f32 * 0.035 + 0.05);
        }
    }

    fn take(&mut self) {
        if let Ok(mut s) = self.q.try_lock() {
            let room = MAX_HITS - self.pending.len();
            let n = s.hits.len().min(room);
            self.pending.extend(s.hits.drain(..n));
        }
        let mut i = 0;
        while i < self.pending.len() {
            let h = self.pending[i];
            match h {
                Hit::Beat { go } => {
                    self.lead.strike(true, true, if go { 1.0 } else { 0.7 });
                    if go {
                        self.beat = 0.0;
                        self.step = 0;
                    }
                }
                Hit::Cross => self.tick.start(0.0005, 0.04),
                Hit::Snap => {
                    self.twang.0.start(0.001, 0.5);
                    self.twang.1 = 0.0;
                    self.tick.start(0.0003, 0.06);
                }
                Hit::Shout { near } => self.shout(near),
                Hit::Won => self.won = 2.4,
            }
            i += 1;
        }
        self.pending.clear();
    }

    fn dholak(&mut self, n: f32, sr: f32) -> f32 {
        let heat = self
            .heat
            .to(self.ears.heat.get().clamp(0.0, 1.0), Glide::rate(0.5, sr));
        let rub = (self.ears.rub.get() / 300.0).clamp(0.0, 1.0);
        // faster in the won flourish and while the lines are crossed
        let tempo = 3.6 + 1.6 * rub + if self.won > 0.0 { 3.0 } else { 0.0 };
        self.beat += tempo / sr;
        if self.beat >= 1.0 {
            self.beat -= 1.0;
            let (b, t, v) = KEHERWA[self.step % 8];
            self.step += 1;
            let vel = v * (0.35 + 0.4 * heat + 0.3 * rub + if self.won > 0.0 { 0.4 } else { 0.0 });
            self.drum.strike(b, t, vel);
        }
        self.drum.tick(n, sr) + self.lead.tick(n, sr)
    }

    fn line_sounds(&mut self, sr: f32) -> f32 {
        let mut y = 0.0;
        for i in 0..2 {
            let feed = self.ears.feed[i].get().abs();
            let (ph, f, g) = &mut self.spool[i];
            // a click a spoke: line runs off the spool's rim, four spokes a turn
            *ph += feed / 9.0 / sr;
            let click = if *ph >= 1.0 {
                *ph -= 1.0;
                1.0
            } else {
                0.0
            };
            let level = g.to((feed / 260.0).clamp(0.0, 1.0), Glide::rate(0.05, sr));
            let hz = if i == 0 { 1150.0 } else { 760.0 };
            y += f.tick(click, hz, 0.25, sr).band * level * 1.6;
        }
        let rub = self.ears.rub.get();
        let worn = self.ears.worn.get().clamp(0.0, 1.0);
        let level = self
            .rasp
            .1
            .to((rub / 250.0).clamp(0.0, 1.0), Glide::rate(0.03, sr));
        if level > 1e-4 {
            // glass on glass: a gritty crackle, denser the faster they rub
            let n = self.noise.white();
            let grit = if self.noise.uniform() < 0.02 + 0.2 * level {
                n * 3.0
            } else {
                n * 0.3
            };
            y += self.rasp.0.tick(grit, 2900.0, 0.6, sr).band * level * 0.35;
            self.squeal.0 = (self.squeal.0 + (1500.0 + 1700.0 * worn) / sr).fract();
            let s = self.squeal.1.to(level * worn * worn, Glide::rate(0.05, sr));
            y += (self.squeal.0 * TAU).sin() * s * 0.08;
        } else {
            self.rasp.0 = Svf::default();
        }
        y
    }

    fn sample(&mut self, sr: f32) -> f32 {
        let n = self.noise.white();
        let mut y = self.dholak(n, sr) * 0.5 + self.line_sounds(sr);
        // the wind over the roofs
        let wind = self.ears.wind.get();
        let wl = self
            .wind
            .1
            .to((wind / 40.0).clamp(0.0, 1.0), Glide::rate(0.6, sr));
        let pk = self.pink.tick(n);
        y += self.wind.0.low(pk, 380.0, sr) * wl * 0.25;
        if self.tick.sounding() {
            y += n * self.tick.tick(sr) * 0.25;
        }
        if self.twang.0.sounding() {
            let age = self.twang.0.age();
            self.twang.1 = (self.twang.1 + (300.0 + 420.0 * (-age * 9.0).exp()) / sr).fract();
            y += (self.twang.1 * TAU).sin() * self.twang.0.tick(sr) * 0.3;
        }
        for s in &mut self.shouts {
            y += s.tick(n, sr);
        }
        rest(y)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let sr = (rate as f32).max(8000.0);
        let ch = channels.max(1);
        let frames = out.len() / ch;
        for k in 0..frames {
            let y = self.sample(sr);
            let y = self.track.tick(y, sr);
            let y = toy_kit::voice::soft(y * 1.1);
            toy_kit::voice::put(&mut out[k * ch..(k + 1) * ch], y, y);
        }
        let dt = frames as f32 / sr;
        if self.won > 0.0 {
            self.won = (self.won - dt).max(0.0);
        }
        // now and then, another roof cuts a kite somewhere over the city
        self.far -= dt;
        if self.far <= 0.0 {
            self.far = 5.0 + 9.0 * self.noise.uniform();
            self.shout(0.0);
        }
    }
}
