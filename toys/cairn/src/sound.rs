//! The sound: the summit's wind playing an Aeolian harp, the household instrument of the Romantic years, a
//! wooden box of gut strings all tuned to one note and set in an opened window, which the wind sounds in its
//! overtones only, never the note itself, climbing to higher ones as it blows harder (the strings shed
//! eddies, a von Kármán street, faster in a faster wind). Under it the wind's own rush, lower than the harp's
//! overtones, and the stones: each hit the physics reports is a knock of granite on granite (the contact's
//! sharp crack, the block's ringing modes, higher for a smaller stone, and the low thud of its weight); a stone
//! lifted from the ground grates.
//!
//! What the simulation tells it: the wind now (`Ear`s), and the knocks and grates (a short queue).

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, rest, Ear, Glide, Noise, Pink, Svf};
use toy_kit::Synth;

/// A hit to sound: how hard (0..1), the stone's size (m) and where across the picture (-1..1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hit {
    pub vel: f32,
    pub size: f32,
    pub pan: f32,
    /// a grate (a stone dragged up off the ground), not a clack
    pub grate: bool,
    /// a stone set down on its bed with its whole weight: a full knock, the low thud of its mass under a
    /// short crack, heard over the hushed wind (the friend's stone)
    pub down: bool,
}

const QUEUE: usize = 24;

#[derive(Default)]
struct Shared {
    hits: [Hit; QUEUE],
    len: usize,
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    /// the wind on the summit, 0..1 (gentle to a storm), and its gusting
    pub wind: Arc<Ear>,
    /// the wind switched off: 0
    pub on: Arc<Ear>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.len < QUEUE {
                let n = s.len;
                s.hits[n] = h;
                s.len += 1;
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.clone()))
    }
}

/// The harp's strings, all on one note, a little out with each other as gut is: each its own few cents
/// off, unevenly (strings spaced evenly beat together like a clock).
const STRINGS: usize = 10;
const CENTS: [f32; STRINGS] = [-0.8, 0.35, -0.25, 1.0, -1.3, 0.6, 0.05, -0.5, 1.2, -0.7];
/// The overtones the wind can find (2nd to 13th).
const OVERTONES: usize = 12;
const NOTE: f32 = 98.0;

/// A partial: a phasor turned each sample, whose level glides.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    level: Glide,
}

impl Partial {
    fn tune(&mut self, hz: f32, rate: f32) {
        let w = TAU * hz / rate;
        (self.c, self.s) = (w.cos(), w.sin());
        if self.re == 0.0 && self.im == 0.0 {
            self.re = 1.0;
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = self.re * self.c - self.im * self.s;
        let im = self.re * self.s + self.im * self.c;
        // (kept on the unit circle: a phasor turned for hours drifts off it otherwise)
        let k = 1.5 - 0.5 * (re * re + im * im);
        self.re = re * k;
        self.im = im * k;
        self.im
    }
}

/// A knock of granite on granite: the crack of the contact (a millisecond of noise, high and bright), the
/// stone's body thudding low under it, and its ringing modes between.
#[derive(Clone, Copy, Default)]
struct Clack {
    age: f32,
    vel: f32,
    hz: f32,
    size: f32,
    pan: f32,
    grate: bool,
    down: bool,
    modes: [Svf; 3],
    crack: Svf,
    body: Svf,
    /// the set-down's own crack
    snap: Svf,
}

struct Voice {
    sound: Sound,
    rate: f32,
    harp: [[Partial; OVERTONES]; STRINGS],
    /// each string's breath in the wind: its own slow wander
    breath: [f32; STRINGS],
    wander: [Glide; STRINGS],
    wind: Glide,
    rush: Svf,
    pink: Pink,
    noise: Noise,
    clacks: [Clack; 8],
    next: usize,
    n: u32,
}

impl Voice {
    fn new(sound: Sound) -> Voice {
        Voice {
            sound,
            rate: 0.0,
            harp: [[Partial::default(); OVERTONES]; STRINGS],
            breath: [0.0; STRINGS],
            wander: [Glide::default(); STRINGS],
            wind: Glide::default(),
            rush: Svf::default(),
            pink: Pink::default(),
            noise: Noise::new(0xCA12),
            clacks: [Clack::default(); 8],
            next: 0,
            n: 0,
        }
    }

    fn take_hits(&mut self) {
        let Ok(mut s) = self.sound.shared.try_lock() else {
            return;
        };
        for k in 0..s.len {
            let h = s.hits[k];
            let n = self.clacks.len();
            let c = &mut self.clacks[self.next];
            self.next = (self.next + 1) % n;
            *c = Clack {
                age: 0.0,
                vel: h.vel.clamp(0.0, 1.0),
                // a stone's ring, lower the bigger it is: a head-sized block of granite knocks near 500 Hz,
                // a fist-sized one near 1 kHz
                hz: (80.0 / h.size.max(0.03)).clamp(260.0, 2600.0),
                size: h.size.clamp(0.03, 0.3),
                pan: h.pan.clamp(-1.0, 1.0),
                grate: h.grate,
                down: h.down,
                modes: [Svf::default(); 3],
                crack: Svf::default(),
                body: Svf::default(),
                snap: Svf::default(),
            };
        }
        s.len = 0;
    }

    /// Every 64 samples: where each string's overtones sit in this wind.
    fn retune(&mut self) {
        let wind = self.wind.v;
        for (i, string) in self.harp.iter_mut().enumerate() {
            // a string's own share of the gust: the wind never reaches all of them alike
            self.breath[i] = (self.breath[i]
                + 0.002 * (self.noise.white() - 0.004 * self.breath[i]))
                .clamp(-1.0, 1.0);
            let b = self.wander[i].to(self.breath[i], 0.02);
            // (from the fourth overtone up even in a breeze: above the wind's own rush, which sits lower)
            let reach = 3.0 + wind * (9.0 + 2.5 * b);
            for (k, p) in string.iter_mut().enumerate() {
                let n = k as f32 + 2.0;
                let d = (n - reach - 1.0) / 1.3;
                let level = (-d * d).exp() * (0.4 + 0.6 * (b * 0.5 + 0.5)) / n.sqrt();
                // (louder as the wind rises: the harp swells with each gust)
                p.level.to(level * wind * (1.6 - 0.6 * wind), 0.05);
            }
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        for (i, string) in self.harp.iter_mut().enumerate() {
            let out = (CENTS[i] / 1200.0).exp2();
            for (k, p) in string.iter_mut().enumerate() {
                p.tune(NOTE * out * (k as f32 + 2.0), self.rate);
            }
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 || self.rate == 0.0 {
            self.prepare(rate);
        }
        let sr = self.rate;
        self.take_hits();
        let on = self.sound.on.get().clamp(0.0, 1.0);
        let target = self.sound.wind.get().clamp(0.0, 1.0) * on;
        let wrate = Glide::rate(0.4, sr);
        for frame in out.chunks_mut(channels.max(1)) {
            if self.n.is_multiple_of(64) {
                self.retune();
            }
            self.n = self.n.wrapping_add(1);
            let wind = self.wind.to(target, wrate);
            // the harp, its strings spread a little across the window
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for (i, string) in self.harp.iter_mut().enumerate() {
                let mut s = 0.0;
                for p in string.iter_mut() {
                    s += p.tick() * p.level.v;
                }
                let pan = i as f32 / (STRINGS - 1) as f32;
                l += s * (1.0 - 0.5 * pan);
                r += s * (0.5 + 0.5 * pan);
            }
            let harp = 0.5;
            // the wind's rush, brighter as it rises
            let white = self.noise.white();
            let pink = self.pink.tick(white);
            let rush = self.rush.tick(pink, 250.0 + 900.0 * wind, 1.2, sr).band * wind * 0.5;
            l = l * harp + rush;
            r = r * harp + rush * 0.9;
            for c in self.clacks.iter_mut() {
                if c.vel <= 0.0 {
                    continue;
                }
                c.age += 1.0 / sr;
                let (exc, tau) = if c.grate {
                    (
                        white * fall(c.age, 0.05) * (0.6 + 0.4 * self.noise.white()),
                        0.02,
                    )
                } else {
                    // a bigger stone rings longer, and its knock carries more weight
                    (white * fall(c.age, 0.0015), 0.02 + 0.22 * c.size)
                };
                let mut v = 0.0;
                for (m, f) in c.modes.iter_mut().zip([1.0, 1.63, 2.41]) {
                    v += m.tick(exc, c.hz * f, 0.06, sr).band;
                }
                // (the modes ring at about 1/q: a twelfth keeps a hard knock under the harp's own peak)
                let weight = 0.5 + 4.0 * c.size;
                let mut v = v * weight * fall(c.age, tau) * 0.06;
                if !c.grate {
                    // the crack of the contact, and the low thud of the stone's mass behind it (a head-sized
                    // block near 140 Hz, a fist near 300)
                    let crack = c
                        .crack
                        .tick(white * fall(c.age, 0.0005), 3800.0, 1.2, sr)
                        .band;
                    let thud = c
                        .body
                        .tick(
                            white * fall(c.age, 0.003),
                            (22.0 / c.size).clamp(110.0, 320.0),
                            0.3,
                            sr,
                        )
                        .band;
                    // (a stone set down: its crack short and under its weight's thud)
                    let sharp = if c.down { 0.3 } else { 0.9 };
                    v += sharp * crack
                        + thud * (1.2 + 6.0 * c.size) * fall(c.age, 0.025 + 0.12 * c.size);
                    if c.down {
                        v += set_down(c, white, sr);
                    }
                }
                // (a knock heard clearly over the harp and the wind, its crack the loudest of it)
                let v = rest(v * c.vel * 1.3);
                l += v * (0.5 - 0.5 * c.pan);
                r += v * (0.5 + 0.5 * c.pan);
                if c.age > 0.6 {
                    c.vel = 0.0;
                }
            }
            // (the whole near -16 LUFS)
            toy_kit::voice::put(frame, limit(l * 0.76), limit(r * 0.76));
        }
    }
}

/// The weight of a stone set down on its bed: its mass landing low (a thud near 70 Hz for a head-sized
/// block, its pitch dropping as it lands, felt as much as heard, with its octave above to carry it on a
/// phone's small speaker), the block's own knock above it, and the short crack of granite on granite. Pure
/// tones, not filtered noise: their peak is the level they are heard at.
fn set_down(c: &mut Clack, white: f32, sr: f32) -> f32 {
    let t = c.age;
    let f0 = (11.0 / c.size).clamp(55.0, 120.0);
    let drop = 0.6 * 0.02 * (1.0 - fall(t, 0.02));
    let onset = 1.0 - fall(t, 0.002);
    let body = (TAU * f0 * (t + drop)).sin() * onset * fall(t, 0.11);
    let octave = (TAU * 2.0 * f0 * (t + drop)).sin() * onset * fall(t, 0.06);
    let knock = (TAU * 2.3 * f0 * t).sin() * (1.0 - fall(t, 0.001)) * fall(t, 0.03);
    let crack = c.snap.tick(white * fall(t, 0.0012), 2600.0, 0.9, sr).band;
    0.5 * body + 0.2 * octave + 0.1 * knock + 0.4 * crack
}

/// The bus's last guard: untouched below 0.4, then bent so nothing passes 0.5 (-6 dBFS: many stones
/// knocking at once can sum past it, a hard knock's crack would clip on a phone's speaker, and a film's
/// encoding overshoots a peak by a decibel or so).
fn limit(x: f32) -> f32 {
    const KNEE: f32 = 0.4;
    const ROOM: f32 = 0.5 - KNEE;
    let a = x.abs();
    if !a.is_finite() {
        0.0
    } else if a < KNEE {
        x
    } else {
        x.signum() * (KNEE + ROOM * ((a - KNEE) / ROOM).tanh())
    }
}
