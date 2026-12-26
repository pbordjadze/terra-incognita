//! The sound: what Paik's studio would have put through a television set's little speaker. The set's own voice
//! first: the mains hum at 60 cycles (Korea's and America's) and its buzz, louder as the picture brightens, and
//! the faint whistle of its line scan at 15,734 cycles. Then the Wobbulator's two audio oscillators, which drive
//! its yokes and are heard as they bend the picture: their pitch is the tide's (lower as the sea goes out), and
//! they beat against the hum at the rate the bends crawl across the screen. The sea, through the same speaker.
//! And a prepared piano, as Paik prepared his for the Exposition of Music – Electronic Television (Wuppertal,
//! 1963), each key with its own thing on its strings (a bolt, a rubber wedge, a screw that rattles, felt): each
//! person who sets out on the road strikes a key, in the mode of Jindo Arirang (yukjabaegi-tori: the centre
//! note, the vibrating note a fourth below, the note a fourth above, and the bending pair, a minor third and the
//! half step under it, falling to the centre), on the 9/8 of its semachi rhythm. A finger's people sound at once.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// What the simulation tells the sound each frame.
#[derive(Default)]
pub struct Ears {
    /// the sea's level, -1 (lowest) to 1 (highest)
    pub level: Ear,
    /// how fast it moves (0..1)
    pub flow: Ear,
    /// the yokes' swing (0..1), and their oscillators (Hz)
    pub wobble: Ear,
    pub yoke_h: Ear,
    pub yoke_v: Ear,
    /// how bright the picture is (0..1)
    pub picture: Ear,
    /// the sea along the road's edges (0..1)
    pub surf: Ear,
}

/// Something struck.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// someone set out: how near (0..1) and where across (0..1); `now` for a finger's (not held to the beat)
    SetOut { near: f32, across: f32, now: bool },
    /// a boat took people off the road
    Taken,
}

const MAX_HITS: usize = 48;

#[derive(Clone, Default)]
pub struct Sound {
    pub ears: Arc<Ears>,
    hits: Arc<Mutex<Vec<Hit>>>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.hits.lock() {
            if v.len() < MAX_HITS {
                v.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.ears.clone(), self.hits.clone()))
    }
}

/// The keys the people play: yukjabaegi-tori on A (the centre), over two octaves.
const E3: f32 = 164.81;
const KEYS: [f32; 11] = [
    E3, 220.0, 246.94, 261.63, 293.66, 329.63, 440.0, 493.88, 523.25, 587.33, 659.26,
];
/// Which keys are the vibrating note (E), the upper of the bending pair (C), and the centre (A).
fn is_e(k: usize) -> bool {
    k == 0 || k == 5 || k == 10
}
fn is_c(k: usize) -> bool {
    k == 3 || k == 8
}

/// Semachi: three beats of three; an eighth at about 66 dotted quarters a minute (s).
const EIGHTH: f32 = 0.30;

/// One partial of a piano note: a phasor and its decay.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    k: f32,
}

impl Partial {
    fn new(hz: f32, amp: f32, tau: f32, sr: f32) -> Partial {
        let w = TAU * hz.min(sr * 0.45) / sr;
        Partial {
            re: 0.0,
            im: amp,
            c: w.cos(),
            s: w.sin(),
            k: (-1.0 / (tau.max(0.01) * sr)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = (self.re * self.c - self.im * self.s) * self.k;
        self.im = rest((self.re * self.s + self.im * self.c) * self.k);
        self.re = rest(re);
        self.im
    }
}

const PARTS: usize = 10;

/// A struck key, with what is on its strings.
#[derive(Clone, Copy, Default)]
struct Note {
    parts: [Partial; PARTS],
    len: usize,
    pan: f32,
    /// a screw's rattle: how loud, left
    rattle: f32,
    age: f32,
    on: bool,
}

/// A strike waiting for its moment (the grace note of the bending pair, the vibrating note's repeats).
#[derive(Clone, Copy, Default)]
struct Due {
    at: f32,
    key: usize,
    vel: f32,
    pan: f32,
}

const NOTES: usize = 14;
const DUE: usize = 16;

struct Voice {
    ears: Arc<Ears>,
    hits: Arc<Mutex<Vec<Hit>>>,
    notes: [Note; NOTES],
    due: [Due; DUE],
    /// people waiting for the next eighth, and where the last of them was
    queued: u32,
    queued_at: (f32, f32),
    /// time (s), the beat's clock, the melody's last key
    t: f32,
    beat: f32,
    last: usize,
    noise: Noise,
    rattle_noise: Noise,
    pink: Pink,
    sea_bp: Svf,
    hum_phase: f32,
    whistle: f32,
    osc: [f32; 2],
    glide: [Glide; 6],
    speaker_hp: OnePole,
    speaker_lp: [OnePole; 2],
    rattle_bp: Svf,
}

impl Voice {
    fn new(ears: Arc<Ears>, hits: Arc<Mutex<Vec<Hit>>>) -> Voice {
        Voice {
            ears,
            hits,
            notes: [Note::default(); NOTES],
            due: [Due::default(); DUE],
            queued: 0,
            queued_at: (0.5, 0.5),
            t: 0.0,
            beat: 0.0,
            last: 1,
            noise: Noise::new(7),
            rattle_noise: Noise::new(91),
            pink: Pink::default(),
            sea_bp: Svf::default(),
            hum_phase: 0.0,
            whistle: 0.0,
            osc: [0.0; 2],
            glide: [Glide::default(); 6],
            speaker_hp: OnePole::default(),
            speaker_lp: [OnePole::default(); 2],
            rattle_bp: Svf::default(),
        }
    }

    /// Takes what the simulation struck since the last block.
    fn take_hits(&mut self, sr: f32) {
        let mut got: [Option<Hit>; MAX_HITS] = [None; MAX_HITS];
        if let Ok(mut v) = self.hits.try_lock() {
            for (slot, h) in got.iter_mut().zip(v.drain(..)) {
                *slot = Some(h);
            }
        }
        for h in got.into_iter().flatten() {
            match h {
                Hit::SetOut { near, across, now } => {
                    if now {
                        self.play(near, across, 0.9, sr);
                    } else {
                        self.queued = (self.queued + 1).min(6);
                        self.queued_at = (near, across);
                    }
                }
                Hit::Taken => {
                    self.strike(0, 0.5, 0.0, sr);
                    self.strike(1, 0.4, 0.0, sr);
                }
            }
        }
    }

    /// The melody's next key for someone `near` (0 far .. 1 near): nearer people low, farther high; a step
    /// or two from the last; the bending pair falling to the centre.
    fn play(&mut self, near: f32, across: f32, vel: f32, sr: f32) {
        let r = self.noise.uniform();
        let centre = ((1.0 - near) * 9.0 + 0.5) as i32;
        let step = if r < 0.3 {
            -1
        } else if r < 0.6 {
            1
        } else if r < 0.8 {
            -2
        } else {
            2
        };
        let mut k = (self.last as i32 + step).clamp(0, KEYS.len() as i32 - 1);
        if (k - centre).abs() > 3 {
            k = centre.clamp(0, KEYS.len() as i32 - 1);
        }
        // after the bending pair, the centre
        if is_c(self.last) && self.last >= 1 {
            k = self.last as i32 - 2;
        }
        let k = k as usize;
        let p = across * 1.6 - 0.8;
        self.strike(k, vel, p, sr);
        if is_c(k) {
            // the half step under it, at once, softer: the bend a piano can't play
            self.schedule(0.09, k - 1, vel * 0.55, p);
        }
        if is_e(k) {
            // the vibrating note, as a piano can: struck again, softly, quickly
            for j in 1..4 {
                self.schedule(0.11 * j as f32, k, vel * 0.35 / j as f32, p);
            }
        }
        self.last = k;
    }

    fn schedule(&mut self, after: f32, key: usize, vel: f32, pan: f32) {
        if let Some(d) = self.due.iter_mut().find(|d| d.at <= 0.0) {
            *d = Due {
                at: self.t + after,
                key,
                vel,
                pan,
            };
        }
    }

    /// Strikes key `k`: its strings and what is on them.
    fn strike(&mut self, k: usize, vel: f32, pan: f32, sr: f32) {
        let f0 = KEYS[k.min(KEYS.len() - 1)];
        // the oldest note gives up its voice
        let slot = (0..NOTES)
            .max_by(|&a, &b| {
                let (na, nb) = (&self.notes[a], &self.notes[b]);
                let ka = if na.on { na.age } else { f32::MAX };
                let kb = if nb.on { nb.age } else { f32::MAX };
                ka.total_cmp(&kb)
            })
            .unwrap_or(0);
        let prep = (k * 7 + 3) % 4;
        let mut n = Note {
            pan,
            on: true,
            ..Note::default()
        };
        let (tau, bright): (f32, f32) = match prep {
            // a rubber wedge: short and dull
            0 => (0.35, 0.5),
            // felt: soft and plain
            1 => (1.6, 0.6),
            // a bolt between the strings: bell partials
            2 => (1.1, 1.0),
            // a loose screw: rattles
            _ => (1.3, 0.85),
        };
        let mut len = 0;
        for h in 1..=7 {
            let hf = h as f32;
            let hz = f0 * hf * (1.0 + 0.0004 * hf * hf).sqrt();
            let a = vel * 0.22 * bright.powf(hf - 1.0) / hf;
            n.parts[len] = Partial::new(hz, a, tau / (1.0 + 0.35 * hf), sr);
            len += 1;
        }
        if prep == 2 {
            for (ratio, a) in [(2.76, 0.09), (5.4, 0.05), (8.93, 0.03)] {
                n.parts[len] = Partial::new(f0 * ratio, vel * a, 0.7, sr);
                len += 1;
            }
        }
        n.len = len;
        n.rattle = if prep == 3 { vel * 0.5 } else { 0.0 };
        self.notes[slot] = n;
    }

    /// The piano, one sample: (left, right).
    fn piano(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let mut rattle = 0.0;
        for n in self.notes.iter_mut().filter(|n| n.on) {
            let mut s = 0.0;
            for p in n.parts[..n.len].iter_mut() {
                s += p.tick();
            }
            if n.rattle > 1e-4 {
                // the screw buzzes against the string while it still swings
                let buzz = (n.age * 38.0 * TAU).sin().max(0.0);
                rattle += n.rattle * buzz * self.rattle_noise.white() * 0.25;
                n.rattle *= 1.0 - 4.0 / sr;
            }
            n.age += 1.0 / sr;
            if n.age > 6.0 {
                n.on = false;
            }
            let (gl, gr) = pan(n.pan);
            l += s * gl;
            r += s * gr;
        }
        let buzz = self.rattle_bp.tick(rattle, 2600.0, 1.5, sr).band;
        (l + buzz, r + buzz)
    }

    /// The set and the studio, one sample (mono, before the speaker).
    fn set(&mut self, sr: f32) -> f32 {
        let e = &self.ears;
        let rate = Glide::rate(0.15, sr);
        let picture = self.glide[0].to(e.picture.get().clamp(0.0, 1.0), rate);
        let wobble = self.glide[1].to(e.wobble.get().clamp(0.0, 1.0), rate);
        let fh = self.glide[2].to(e.yoke_h.get().clamp(30.0, 400.0), rate);
        let fv = self.glide[3].to(e.yoke_v.get().clamp(30.0, 400.0), rate);
        let surf = self.glide[4].to(e.surf.get().clamp(0.0, 1.0), Glide::rate(0.5, sr));
        let flow = self.glide[5].to(e.flow.get().clamp(0.0, 1.0), rate);
        // the hum and its buzz: 60 cycles and its harmonics, rough as a set's power supply
        self.hum_phase = (self.hum_phase + 59.94 / sr).fract();
        let mut hum = 0.0;
        for h in 1..9 {
            hum += (TAU * self.hum_phase * h as f32).sin() / (h as f32).powf(0.8);
        }
        let hum = hum * (0.016 + 0.040 * picture);
        // the yokes' oscillators
        self.osc[0] = (self.osc[0] + fh / sr).fract();
        self.osc[1] = (self.osc[1] + fv / sr).fract();
        let yokes = ((TAU * self.osc[0]).sin() * 0.6 + (TAU * self.osc[1]).sin() * 0.4)
            * (0.025 + 0.11 * wobble);
        // the sea, through the speaker
        let w = self.noise.white();
        let pink = self.pink.tick(w);
        let lap = 0.6 + 0.4 * (self.t * 0.7).sin() * (self.t * 0.23 + 1.0).sin();
        let sea = self.sea_bp.tick(pink, 700.0 + 900.0 * flow, 0.7, sr).band
            * (0.09 + 0.26 * surf * lap + 0.2 * flow);
        settled(hum + yokes + sea)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.max(8000.0) as f32;
        let ch = channels.max(1);
        self.take_hits(sr);
        for frame in out.chunks_mut(ch) {
            self.t += 1.0 / sr;
            // the beat: on each eighth, one of the people waiting plays
            self.beat += 1.0 / sr;
            if self.beat >= EIGHTH {
                self.beat -= EIGHTH;
                if self.queued > 0 {
                    self.queued -= 1;
                    let (near, across) = self.queued_at;
                    self.play(near, across, 0.75, sr);
                }
            }
            for i in 0..DUE {
                let d = self.due[i];
                if d.at > 0.0 && self.t >= d.at {
                    self.due[i].at = 0.0;
                    self.strike(d.key, d.vel, d.pan, sr);
                }
            }
            let (pl, pr) = self.piano(sr);
            let set = self.set(sr);
            // the line whistle, after the speaker's filters (it is the set's transformer, not its speaker)
            self.whistle = (self.whistle + 15_734.0 / sr).fract();
            let whistle = if sr > 33_000.0 {
                (TAU * self.whistle).sin() * 0.002
            } else {
                0.0
            };
            // the speaker: small, so no deep bass, and dull at the top
            let mono = set + 0.5 * (pl + pr) * 0.3;
            let hp = mono - self.speaker_hp.low(mono, 140.0, sr);
            let l = self.speaker_lp[0].low(hp + pl * 0.7, 6500.0, sr);
            let r = self.speaker_lp[1].low(hp + pr * 0.7, 6500.0, sr);
            put(
                frame,
                soft(l * 2.0 + whistle) * 0.9,
                soft(r * 2.0 + whistle) * 0.9,
            );
        }
        if self.t > 10_000.0 {
            // keep the clocks small: what is due is due relative to now
            for d in self.due.iter_mut().filter(|d| d.at > 0.0) {
                d.at -= 9_000.0;
            }
            self.t -= 9_000.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_sounds_finite_and_within_range_under_a_storm_of_people() {
        let s = Sound::default();
        s.ears.picture.set(1.0);
        s.ears.wobble.set(1.0);
        s.ears.yoke_h.set(f32::NAN);
        s.ears.yoke_v.set(180.0);
        s.ears.surf.set(1.0);
        let mut v = s.synth();
        let mut buf = vec![0.0f32; 2048];
        for k in 0..200 {
            for j in 0..40 {
                s.hit(Hit::SetOut {
                    near: (j as f32) / 40.0,
                    across: 0.5,
                    now: k % 2 == 0,
                });
            }
            v.render(&mut buf, 2, 48_000.0);
            assert!(buf.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        }
        assert!(buf.iter().any(|x| x.abs() > 1e-3));
    }
}
