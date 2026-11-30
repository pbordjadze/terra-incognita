//! The crossing heard as the IBM 7090 made music: CTG's own machine. Its drawings were computed on Japan
//! IBM's 7090; no sound of CTG's is known, but on the same machine at IBM France Xenakis's Free Stochastic
//! Music program (1962) drew every note of a mass by chance laws (its start, instrument, pitch, glissando,
//! length, loudness, its "density" in sounds a second on a scale of powers of e), and he heard such masses
//! in crowds; and at Princeton, on a 7090 too, composers computed the sound itself with Mathews' MUSIC
//! programs (`toy_kit::voice::music`). So the crowd is a stochastic cloud played on MUSIC's unit generators
//! (SOURCES.md, The sound):
//!
//! - the crossers going one way are glissandi rising, the other way falling, as many a second as there are
//!   crossers (on Xenakis's e-step scale), sliding as fast as they walk; a crowd jammed face to face turns
//!   from glissandi to pizzicato points;
//! - those waiting at the kerbs are low, sparse points, and the whole crowd a random generator's rumble;
//! - while the walk light is lit, Japan's guidance tones call and answer, piyo and kakkō, every 1.5 s;
//! - a tap is a struck cluster at once; your own walker's every step a wood note, higher the faster.
//!
//! One channel, out of a converter clocked at 10 kHz and 12 bits (our reading, not a measured one).

use std::sync::Arc;
use toy_kit::voice::media::{FloatDac, Hold};
use toy_kit::voice::music::{Once, Osc, Rand, Table};
use toy_kit::voice::{put, soft, Ear, Glide, Noise, OnePole};
use toy_kit::Synth;

use crate::crowd::{Crowd, Stage};
use crate::site::len;

/// What the sound hears of the crossing.
#[derive(Default)]
pub struct Ears {
    /// crossing the red way and the blue, and waiting at the kerbs
    red: Ear,
    blue: Ear,
    wait: Ear,
    /// how freely the crossers walk: their mean speed against their own wish (0 jammed .. 1)
    flow: Ear,
    /// the walk light lit (1) or not
    walk: Ear,
    /// your walker's speed (m/s), its steps and the taps not yet heard
    yours: Ear,
    steps: Ear,
    taps: Ear,
}

/// The simulation's side: hears the crowd each frame.
#[derive(Default, Clone)]
pub struct Sound {
    ears: Arc<Ears>,
    /// your walker's stride phase last frame (None: no walker of yours)
    gait: Option<f32>,
}

impl Sound {
    pub fn hear(&mut self, crowd: &Crowd, walk: bool) {
        let (mut red, mut blue, mut wait, mut flow) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut gait = None;
        for w in crowd.walkers.iter().filter(|w| !w.gone) {
            match w.stage {
                Stage::Wait => wait += 1.0,
                Stage::Cross => {
                    *if w.pen == 0 { &mut red } else { &mut blue } += 1.0;
                    flow += (len(w.v) / w.v0.max(0.1)).min(1.0);
                }
                Stage::Yours => {
                    gait = Some(w.gait);
                    self.ears.yours.set(len(w.v));
                }
                _ => {}
            }
        }
        let e = &self.ears;
        e.red.set(red);
        e.blue.set(blue);
        e.wait.set(wait);
        e.flow.set(if red + blue > 0.0 {
            flow / (red + blue)
        } else {
            1.0
        });
        e.walk.set(if walk { 1.0 } else { 0.0 });
        // a step at each half stride, and one as soon as your walker sets out
        match (self.gait, gait) {
            (None, Some(_)) => e.steps.add(1.0),
            (Some(a), Some(b)) if (a < 0.5) != (b < 0.5) => e.steps.add(1.0),
            _ => {}
        }
        if gait.is_none() {
            e.yours.set(0.0);
        }
        self.gait = gait;
    }
    /// A tap: heard at once.
    pub fn tap(&self) {
        self.ears.taps.add(1.0);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.ears.clone()))
    }
}

/// The instruments, as MUSIC's stored functions: a wave and the envelope it is read under.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Arco,
    Pizz,
    Wood,
    Tone,
}

#[derive(Clone, Copy)]
struct Note {
    kind: Kind,
    once: Once,
    osc: Osc,
    hz: f32,
    /// the glissando: the pitch's factor each sample
    slide: f32,
    amp: f32,
}

impl Default for Note {
    fn default() -> Self {
        Note {
            kind: Kind::Pizz,
            once: Once::default(),
            osc: Osc::default(),
            hz: 0.0,
            slide: 1.0,
            amp: 0.0,
        }
    }
}

/// A note to start in so many seconds (the guidance tones' second and third notes).
#[derive(Clone, Copy)]
struct Later {
    at: f32,
    hz: f32,
    dur: f32,
    oct_s: f32,
}

/// Xenakis's density: sounds a second on a scale of powers of e, from 0.05 (Atrées' least) up.
fn density(per_s: f32) -> f32 {
    if per_s < 0.05 {
        return 0.0;
    }
    0.05 * (per_s / 0.05).ln().round().exp()
}

pub struct Voice {
    ears: Arc<Ears>,
    waves: [Table; 4],
    envs: [Table; 4],
    notes: [Note; 40],
    next: usize,
    later: [Option<Later>; 4],
    chance: Noise,
    rumble: Rand,
    lv: [Glide; 5],
    /// seconds since the walk light lit, or below 0 while it is dark
    walk_t: f32,
    hold: Hold,
    out_lp: OnePole,
    dac: FloatDac,
}

impl Voice {
    fn new(ears: Arc<Ears>) -> Voice {
        Voice {
            ears,
            waves: [
                Table::harmonics(&[1.0, 0.5, 0.33, 0.25, 0.2, 0.16, 0.12]),
                Table::harmonics(&[1.0, 0.3, 0.45, 0.1, 0.2]),
                Table::harmonics(&[1.0, 0.0, 0.6, 0.0, 0.4, 0.0, 0.3]),
                Table::harmonics(&[1.0]),
            ],
            envs: [
                Table::segments(&[(0.0, 0.0), (0.2, 1.0), (0.7, 0.8), (1.0, 0.0)]),
                Table::segments(&[(0.0, 0.0), (0.01, 1.0), (0.12, 0.35), (1.0, 0.0)]),
                Table::segments(&[(0.0, 0.0), (0.02, 1.0), (0.25, 0.2), (1.0, 0.0)]),
                Table::segments(&[(0.0, 0.0), (0.08, 1.0), (0.6, 0.6), (1.0, 0.0)]),
            ],
            notes: [Note::default(); 40],
            next: 0,
            later: [None; 4],
            chance: Noise::new(0x7090_1962),
            rumble: Rand::new(0x0CA1_C0B9),
            lv: [Glide::default(); 5],
            walk_t: -1.0,
            hold: Hold::default(),
            out_lp: OnePole::default(),
            dac: FloatDac { bits: 12, steps: 0 },
        }
    }

    /// Starts a note on a free voice (or the one started longest ago).
    fn play(&mut self, kind: Kind, hz: f32, dur: f32, oct_s: f32, amp: f32, sr: f32) {
        let i = (0..self.notes.len())
            .map(|k| (self.next + k) % self.notes.len())
            .find(|&k| !self.notes[k].once.sounding())
            .unwrap_or(self.next);
        self.next = (i + 1) % self.notes.len();
        let n = &mut self.notes[i];
        n.kind = kind;
        n.once.start(dur);
        n.hz = hz;
        n.slide = (oct_s / sr).exp2();
        n.amp = amp;
    }

    /// A pitch spread evenly over the octaves between `lo` and `hi`.
    fn pitch(&mut self, lo: f32, hi: f32) -> f32 {
        lo * (hi / lo).powf(self.chance.uniform())
    }

    /// A length drawn from an exponential law, of mean `mean` seconds, kept within reason.
    fn length(&mut self, mean: f32) -> f32 {
        (-(1.0 - self.chance.uniform()).max(1e-4).ln() * mean).clamp(0.06, 4.0 * mean)
    }

    /// The crowd's cloud: each way's glissandi and the kerbs' points, at their densities, this sample.
    fn cloud(&mut self, red: f32, blue: f32, wait: f32, flow: f32, sr: f32) {
        for (count, up) in [(red, 1.0f32), (blue, -1.0)] {
            if self.chance.uniform() < density(count * 0.03) / sr {
                let hz = self.pitch(196.0, 784.0);
                if self.chance.uniform() < flow * flow {
                    // a glissando, as fast as they walk, a little more or less for each
                    let spread = 0.6 + 0.8 * self.chance.uniform();
                    let dur = self.length(0.5);
                    self.play(Kind::Arco, hz, dur, up * 1.1 * flow * spread, 0.5, sr);
                } else {
                    let dur = self.length(0.2);
                    self.play(Kind::Pizz, hz, dur, 0.0, 0.6, sr);
                }
            }
        }
        if self.chance.uniform() < density(wait * 0.012) / sr {
            let hz = self.pitch(82.0, 220.0);
            let dur = self.length(0.3);
            self.play(Kind::Pizz, hz, dur, 0.0, 0.55, sr);
        }
    }

    /// The guidance tones, one every 1.5 s in turn while the walk light is lit: piyo, piyo-piyo (rising
    /// chirps), kakkō, ka-kakkō (two falling notes).
    fn guide(&mut self, walk: bool, sr: f32) {
        if !walk {
            self.walk_t = -1.0;
            return;
        }
        let i = if self.walk_t < 0.0 {
            // just lit: the first call at once
            self.walk_t = 0.0;
            0
        } else {
            let was = (self.walk_t / 1.5) as usize;
            self.walk_t += 1.0 / sr;
            let i = (self.walk_t / 1.5) as usize;
            if i == was {
                return;
            }
            i
        };
        let call = |at, hz, dur, oct_s| Some(Later { at, hz, dur, oct_s });
        let chirp = |at| call(at, 2400.0, 0.09, 4.7);
        self.later = match i % 4 {
            0 => [chirp(0.0), None, None, None],
            1 => [chirp(0.0), chirp(0.14), None, None],
            2 => [
                call(0.0, 1070.0, 0.16, 0.0),
                call(0.2, 860.0, 0.3, 0.0),
                None,
                None,
            ],
            _ => [
                call(0.0, 1070.0, 0.08, 0.0),
                call(0.11, 1070.0, 0.14, 0.0),
                call(0.31, 860.0, 0.3, 0.0),
                None,
            ],
        };
    }

    /// Touches: a tap a struck cluster across the registers; your walker's steps a wood note each.
    fn touches(&mut self, sr: f32) {
        let taps = self.ears.taps.take().min(3.0) as usize;
        for _ in 0..taps {
            for _ in 0..7 {
                let hz = self.pitch(130.0, 1600.0);
                let dur = self.length(0.35);
                self.play(Kind::Pizz, hz, dur, 0.0, 1.3, sr);
            }
        }
        let steps = self.ears.steps.take().min(2.0) as usize;
        let speed = self.ears.yours.get();
        for _ in 0..steps {
            let hz = 520.0 * (speed / 1.7).clamp(0.0, 1.0).mul_add(0.5, 1.0);
            self.play(Kind::Wood, hz, 0.09, 0.0, 1.6, sr);
        }
    }

    /// Every sounding note, summed.
    fn notes(&mut self, sr: f32) -> f32 {
        let mut s = 0.0;
        for n in self.notes.iter_mut().filter(|n| n.once.sounding()) {
            let k = n.kind as usize;
            let env = n.once.tick(&self.envs[k], sr);
            s += n.osc.tick(&self.waves[k], n.hz, env * n.amp, sr);
            n.hz *= n.slide;
        }
        s
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.touches(sr);
        let e = &self.ears;
        let target = [
            e.red.get(),
            e.blue.get(),
            e.wait.get(),
            e.flow.get(),
            e.walk.get(),
        ];
        let walk = target[4] > 0.5;
        let g = Glide::rate(0.3, sr);
        for frame in out.chunks_mut(channels.max(1)) {
            for (l, t) in self.lv.iter_mut().zip(target) {
                l.to(t, g);
            }
            let [red, blue, wait, flow, _] = self.lv.map(|l| l.v);
            self.cloud(red, blue, wait, flow, sr);
            self.guide(walk, sr);
            for k in 0..self.later.len() {
                let Some(l) = self.later[k].as_mut() else {
                    continue;
                };
                l.at -= 1.0 / sr;
                if l.at <= 0.0 {
                    let l = *l;
                    self.later[k] = None;
                    self.play(Kind::Tone, l.hz, l.dur, l.oct_s, 0.8, sr);
                }
            }
            let crowd = ((red + blue + 0.5 * wait) / 900.0).sqrt().min(1.2);
            let rumble = self.rumble.tick(380.0, sr) * crowd * 0.05;
            let s = self.notes(sr) * 0.07 + rumble;
            // the converter: a slower clock, its filter, twelve bits
            let held = self.hold.tick(s, 10_000.0, sr);
            let y = soft(self.dac.tick(self.out_lp.low(held, 4500.0, sr)));
            put(frame, y, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_steps_by_powers_of_e() {
        assert_eq!(density(0.01), 0.0);
        assert!((density(0.05) - 0.05).abs() < 1e-6);
        let a = density(10.0);
        let b = density(12.0);
        assert_eq!(a, b);
        assert!((density(30.0) / density(10.0) - std::f32::consts::E).abs() < 0.01);
    }
}
