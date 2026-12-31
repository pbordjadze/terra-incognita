//! The sound: the river, the wind in the trees, and the silk as the strings of a valiha, Madagascar's
//! tube zither (strings strung along a bamboo tube; first strips of the bamboo's own skin, now often
//! unwound bicycle brake cable). The bridge line is the longest string: while the wind holds it, it hums
//! (an aeolian string, bowed by the moving air) at a pitch its tension gives, rising as she reels it
//! tight. Every radius she lays is plucked as it is laid, its note from its length, on a pentatonic row as
//! a valiha's strings are tuned in steps; an insect caught plucks the radius it hits. A line lost on the
//! water falls away in a run of small glittering notes; a torn web is strings snapping; a turned page is
//! paper. The evening's ending is a phrase on the valiha: the full web played up its strings when the
//! catch is made, a slow fall of low notes when the sun goes first or the web tears. As the light goes the
//! frogs start along the banks, short whistled calls (made up, not a recording of a species). Nothing is
//! recorded: every sound is made here from the game.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Ear, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a string plucked: its pitch, how hard, where (-1 left .. 1 right), how bright
    Pluck {
        freq: f32,
        vel: f32,
        pan: f32,
        bright: f32,
    },
    /// strings snapping (a torn web)
    Snap { pan: f32 },
    /// a sheet of paper turned
    Rustle,
    /// silk let go on the wind: a breath
    Cast { pan: f32 },
    /// the evening's ending: up the strings (the catch made) or down (the sun first, or a tear)
    Phrase { up: bool, pan: f32 },
}

/// A note waiting its turn in a phrase: seconds to wait, pitch, how hard, where.
#[derive(Clone, Copy, Default)]
struct Later {
    wait: f32,
    freq: f32,
    vel: f32,
    pan: f32,
}

/// A frog's call on the bank: a short whistle sliding up, now and then doubled.
#[derive(Clone, Copy, Default)]
struct Frog {
    left: f32,
    len: f32,
    hz: f32,
    phase: f32,
    pan: f32,
    amp: f32,
}

const MAX_HITS: usize = 48;

/// What the game tells the sound between hits.
#[derive(Default)]
pub struct Ears {
    pub wind: Ear,
    pub hum_f: Ear,
    pub hum: Ear,
    pub hum_pan: Ear,
    pub rain: Ear,
    pub buzz: Ear,
    pub light: Ear,
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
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

/// The valiha's row: a pentatonic on D, three octaves from D3.
pub fn on_row(f: f32) -> f32 {
    const ROW: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
    let semis = 12.0 * (f.max(40.0) / 146.83).log2();
    let oct = (semis / 12.0).floor();
    let within = semis - oct * 12.0;
    let best = ROW
        .iter()
        .chain([12.0].iter())
        .min_by(|a, b| (*a - within).abs().total_cmp(&(*b - within).abs()))
        .copied()
        .unwrap_or(0.0);
    146.83 * 2f32.powf((oct * 12.0 + best).clamp(-12.0, 30.0) / 12.0)
}

#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32) -> Partial {
        let w = TAU * freq.min(rate * 0.45) / rate;
        Partial {
            re: 0.0,
            im: amp,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

const PARTS: usize = 7;
const NOTES: usize = 24;

#[derive(Clone, Copy, Default)]
struct Note {
    parts: [Partial; PARTS],
    pan: f32,
    age: f32,
    on: bool,
}

/// A burst of filtered noise (a snap, a page, a breath).
#[derive(Clone, Copy, Default)]
struct Burst {
    left: f32,
    len: f32,
    hz: f32,
    q: f32,
    amp: f32,
    pan: f32,
    flutter: f32,
    f: Svf,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    taken: Vec<Hit>,
    notes: [Note; NOTES],
    next: usize,
    bursts: [Burst; 6],
    noise: Noise,
    pink: Pink,
    river: OnePole,
    river2: OnePole,
    rumble: OnePole,
    gust: Svf,
    rainf: Svf,
    buzzf: Svf,
    bubble: Svf,
    bubble_hz: f32,
    bubble_left: f32,
    hum_phase: f32,
    hum_f: f32,
    hum_a: f32,
    wind_s: f32,
    t: f32,
    later: [Later; 12],
    frogs: [Frog; 3],
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        Voice {
            shared,
            ears,
            taken: Vec::with_capacity(MAX_HITS),
            notes: [Note::default(); NOTES],
            next: 0,
            bursts: [Burst::default(); 6],
            noise: Noise::new(0x5EED_5111),
            pink: Pink::default(),
            river: OnePole::default(),
            river2: OnePole::default(),
            rumble: OnePole::default(),
            gust: Svf::default(),
            rainf: Svf::default(),
            buzzf: Svf::default(),
            bubble: Svf::default(),
            bubble_hz: 600.0,
            bubble_left: 0.0,
            hum_phase: 0.0,
            hum_f: 200.0,
            hum_a: 0.0,
            wind_s: 0.0,
            t: 0.0,
            later: [Later::default(); 12],
            frogs: [Frog::default(); 3],
        }
    }

    fn pluck(&mut self, freq: f32, vel: f32, pan: f32, bright: f32, rate: f32) {
        let n = &mut self.notes[self.next];
        self.next = (self.next + 1) % NOTES;
        n.on = true;
        n.age = 0.0;
        n.pan = pan.clamp(-1.0, 1.0);
        for (k, p) in n.parts.iter_mut().enumerate() {
            let h = (k + 1) as f32;
            // a metal string a little stiff (its partials stretched), its bamboo tube lifting the
            // partials near its own resonance
            let f = freq * h * (1.0 + 0.0009 * h * h);
            let tube = 1.0 + 0.8 * (-((f - 750.0) / 350.0).powi(2)).exp();
            let amp = vel * tube * (bright + (1.0 - bright) / h) / h.powf(0.7) * 0.16;
            let tau = 2.6 / (1.0 + 0.55 * (h - 1.0)) * (220.0 / freq).sqrt().clamp(0.5, 1.6);
            *p = Partial::new(f, amp, tau, rate);
        }
    }

    fn burst(&mut self, b: Burst) {
        if let Some(slot) = self.bursts.iter_mut().find(|x| x.left <= 0.0) {
            *slot = b;
        }
    }

    fn take(&mut self, rate: f32) {
        if let Ok(mut s) = self.shared.try_lock() {
            std::mem::swap(&mut s.hits, &mut self.taken);
        }
        let mut i = 0;
        while i < self.taken.len() {
            let h = self.taken[i];
            i += 1;
            match h {
                Hit::Pluck {
                    freq,
                    vel,
                    pan,
                    bright,
                } => self.pluck(freq, vel, pan, bright, rate),
                Hit::Snap { pan } => {
                    for k in 0..3 {
                        self.pluck(on_row(520.0 + 180.0 * k as f32), 0.9, pan, 0.9, rate);
                    }
                    self.burst(Burst {
                        left: 0.12,
                        len: 0.12,
                        hz: 3000.0,
                        q: 0.8,
                        amp: 0.5,
                        pan,
                        flutter: 0.0,
                        f: Svf::default(),
                    });
                }
                Hit::Rustle => self.burst(Burst {
                    left: 0.9,
                    len: 0.9,
                    hz: 2400.0,
                    q: 0.6,
                    amp: 0.32,
                    pan: 0.3,
                    flutter: 23.0,
                    f: Svf::default(),
                }),
                Hit::Phrase { up, pan } => self.phrase(up, pan),
                Hit::Cast { pan } => self.burst(Burst {
                    left: 0.7,
                    len: 0.7,
                    hz: 900.0,
                    q: 0.7,
                    amp: 0.22,
                    pan,
                    flutter: 0.0,
                    f: Svf::default(),
                }),
            }
        }
        self.taken.clear();
    }

    fn phrase(&mut self, up: bool, pan: f32) {
        // up: the web's strings from the lowest, quickening, to a high one held; down: three slow low falls
        let notes: &[(f32, f32, f32)] = if up {
            &[
                (0.0, 220.0, 0.6),
                (0.22, 262.0, 0.6),
                (0.42, 330.0, 0.65),
                (0.6, 392.0, 0.7),
                (0.76, 440.0, 0.7),
                (0.9, 523.0, 0.75),
                (1.02, 659.0, 0.8),
                (1.5, 880.0, 0.9),
                (1.52, 440.0, 0.5),
            ]
        } else {
            &[
                (0.0, 330.0, 0.5),
                (0.7, 262.0, 0.45),
                (1.5, 196.0, 0.45),
                (2.4, 147.0, 0.55),
                (2.42, 74.0, 0.35),
            ]
        };
        for &(wait, f, vel) in notes {
            if let Some(slot) = self.later.iter_mut().find(|l| l.freq <= 0.0) {
                *slot = Later {
                    wait,
                    freq: on_row(f),
                    vel,
                    pan: pan * 0.5,
                };
            }
        }
    }

    /// Phrase notes whose turn has come, `secs` on.
    fn due(&mut self, secs: f32, rate: f32) {
        for i in 0..self.later.len() {
            let l = &mut self.later[i];
            if l.freq <= 0.0 {
                continue;
            }
            l.wait -= secs;
            if l.wait <= 0.0 {
                let Later { freq, vel, pan, .. } = *l;
                l.freq = 0.0;
                self.pluck(freq, vel, pan, 0.55, rate);
            }
        }
    }

    /// The frogs: more of them, and nearer, as the light goes.
    fn frogs(&mut self, rate: f32) -> (f32, f32) {
        let dusk = (1.0 - self.ears.light.get().clamp(0.0, 1.0) - 0.25).max(0.0) / 0.75;
        if dusk > 0.0 && self.noise.uniform() < dusk * 1.6 / rate {
            if let Some(f) = self.frogs.iter_mut().find(|f| f.left <= 0.0) {
                let u = self.noise.uniform();
                let len = 0.05 + 0.08 * u;
                *f = Frog {
                    left: len,
                    len,
                    hz: 1900.0 + 1300.0 * self.noise.uniform(),
                    phase: 0.0,
                    pan: self.noise.uniform() * 1.6 - 0.8,
                    amp: 0.035 * (0.4 + 0.6 * dusk),
                };
            }
        }
        let (mut l, mut r) = (0.0, 0.0);
        for f in self.frogs.iter_mut().filter(|f| f.left > 0.0) {
            f.left -= 1.0 / rate;
            let u = 1.0 - f.left / f.len;
            let hz = f.hz * (0.88 + 0.2 * u);
            f.phase = (f.phase + hz / rate).fract();
            let env = (u * 8.0).min(1.0) * (1.0 - u) * (0.6 + 0.4 * (u * 40.0).sin());
            let s = (f.phase * TAU).sin() * env * f.amp;
            let (a, b) = toy_kit::voice::pan(f.pan);
            l += s * a;
            r += s * b;
        }
        (l, r)
    }

    /// The river: pink noise low and steady, with now and then a bubble's little rising note.
    fn river(&mut self, rate: f32) -> f32 {
        let w = self.noise.white();
        let p = self.pink.tick(w);
        let low = self.river.low(p, 420.0, rate);
        let lower = self.river2.low(low, 260.0, rate);
        self.bubble_left -= 1.0 / rate;
        if self.bubble_left <= 0.0 && self.noise.uniform() < 0.0009 {
            self.bubble_left = 0.05 + 0.06 * self.noise.uniform();
            self.bubble_hz = 500.0 + 900.0 * self.noise.uniform();
        }
        let mut b = 0.0;
        if self.bubble_left > 0.0 {
            self.bubble_hz *= 1.0 + 3.0 / rate;
            let o = self.bubble.tick(w, self.bubble_hz, 18.0, rate);
            b = o.band * self.bubble_left * 2.0;
        } else {
            self.bubble.tick(0.0, self.bubble_hz, 18.0, rate);
        }
        // the deepest rumble taken off: a small river's water, not a sea's
        let deep = self.rumble.low(lower, 70.0, rate);
        (lower - deep) * 0.45 + low * 0.14 + b * 0.25
    }

    fn frame(&mut self, rate: f32) -> (f32, f32) {
        self.t += 1.0 / rate;
        let wind = self.ears.wind.get().clamp(0.0, 3.0);
        self.wind_s += (wind - self.wind_s) * (2.0 / rate);
        let river = self.river(rate);
        let w = self.noise.white();
        let g = self
            .gust
            .tick(w, 280.0 + 260.0 * self.wind_s, 0.9, rate)
            .band
            * 0.07
            * self.wind_s.powf(1.3);
        // the bridge line's hum: an aeolian string, its loudness the wind's, its pitch its tension's
        let target_f = self.ears.hum_f.get().clamp(60.0, 1200.0);
        self.hum_f += (target_f - self.hum_f) * (6.0 / rate);
        let target_a = self.ears.hum.get().clamp(0.0, 1.0) * (0.3 + 0.7 * self.wind_s.min(1.5));
        self.hum_a += (target_a - self.hum_a) * (3.0 / rate);
        self.hum_phase =
            (self.hum_phase + self.hum_f * (1.0 + 0.003 * (self.t * 5.3).sin()) / rate).fract();
        let ph = self.hum_phase * TAU;
        let hum = (ph.sin() + 0.45 * (2.0 * ph).sin() + 0.2 * (3.0 * ph).sin())
            * self.hum_a
            * 0.09
            * (0.7 + 0.3 * (self.t * 2.1).sin());
        let rain = self.ears.rain.get().clamp(0.0, 1.0);
        let r = self.rainf.tick(w, 5200.0, 0.5, rate).band * 0.08 * rain;
        let buzz = self.ears.buzz.get().clamp(0.0, 1.0);
        let am = 0.5 + 0.5 * (self.t * TAU * 31.0).sin();
        let bz = self.buzzf.tick(w, 220.0, 3.0, rate).band * buzz * am * 0.35;
        let (fl, fr) = self.frogs(rate);
        let mut l = river * 0.55 + g + r + bz + fl;
        let mut rr = river * 0.55 + g * 0.9 + r * 0.9 + bz + fr;
        let (hl, hr) = toy_kit::voice::pan(self.ears.hum_pan.get().clamp(-1.0, 1.0));
        l += hum * hl;
        rr += hum * hr;
        for n in self.notes.iter_mut().filter(|n| n.on) {
            let mut s = 0.0;
            for p in n.parts.iter_mut() {
                s += p.tick();
            }
            n.age += 1.0 / rate;
            if n.age > 6.0 {
                n.on = false;
            }
            let (a, b) = toy_kit::voice::pan(n.pan);
            l += s * a;
            rr += s * b;
        }
        for b in self.bursts.iter_mut().filter(|b| b.left > 0.0) {
            b.left -= 1.0 / rate;
            let u = 1.0 - b.left / b.len.max(1e-3);
            let env = (u * 12.0).min(1.0) * (1.0 - u).max(0.0).powi(2);
            let fl = if b.flutter > 0.0 {
                0.55 + 0.45 * (u * b.flutter).sin().abs()
            } else {
                1.0
            };
            let s = b.f.tick(w, b.hz * (1.0 - 0.3 * u), b.q, rate).band * env * fl * b.amp;
            let (a, c) = toy_kit::voice::pan(b.pan);
            l += s * a;
            rr += s * c;
        }
        (
            toy_kit::voice::soft(l * 1.6),
            toy_kit::voice::soft(rr * 1.6),
        )
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        self.take(rate);
        let ch = channels.max(1);
        self.due(out.len() as f32 / ch as f32 / rate, rate);
        for frame in out.chunks_mut(ch) {
            let (l, r) = self.frame(rate);
            toy_kit::voice::put(frame, l, r);
        }
    }
}
