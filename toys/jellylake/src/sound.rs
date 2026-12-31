//! The lake's sound, in the period's own machine: a disc music box of the 1880s (the Symphonion, Leipzig,
//! 1885; SOURCES.md), whose steel comb's teeth are plucked by star wheels turned by a punched disc, each
//! tooth hushed by its damper just before it is plucked again; and the zoopraxiscope's own noise, the
//! hand-cranked disc and shutter ticking past the gate and the limelight's hiss.
//!
//! Each medusa near the glass plucks a tooth as its bell begins a stroke (`Lake::step`'s strokes): the
//! swarm's density is the tune's density, its depth the pitch (higher in the water, higher on the comb),
//! the tooth always one of the chord the disc is playing; a medusa caught by an anemone is a low tooth
//! hushed by its damper with a rattle; one turning at the shade's edge a high tooth. A finger moving the
//! sun runs a scale up or down the comb at once. Nothing is recorded: the teeth are steel cantilevers
//! (partials at 1, 6.27 and 17.55 times the note), the case a wooden box's two resonances.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The comb: D major from A3 up, 29 teeth.
pub const TEETH: usize = 29;
const SCALE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// A tooth's frequency (Hz).
pub fn tooth_hz(i: usize) -> f32 {
    // A3 is the 5th degree of D major: start the comb there
    let degree = i as i32 + 4;
    let octave = degree.div_euclid(7);
    let semis = SCALE[degree.rem_euclid(7) as usize] + 12 * octave;
    // D3 = 146.83 Hz
    146.83 * 2f32.powf(semis as f32 / 12.0)
}

/// The disc's chords, a bar each (D, B minor, G, A), as scale degrees from D.
const CHORDS: [[i32; 3]; 4] = [[0, 2, 4], [5, 0, 2], [3, 5, 0], [4, 6, 1]];

/// The tooth nearest `want` (0..TEETH) that belongs to the chord `bar`.
pub fn chord_tooth(want: f32, bar: usize) -> usize {
    let chord = CHORDS[bar % CHORDS.len()];
    let mut best = (f32::MAX, 0);
    for i in 0..TEETH {
        let degree = (i as i32 + 4).rem_euclid(7);
        if chord.contains(&degree) {
            let d = (i as f32 - want).abs();
            if d < best.0 {
                best = (d, i);
            }
        }
    }
    best.1
}

#[derive(Clone, Copy, Debug)]
pub enum Note {
    /// a tooth plucked: which, how hard, where (-1 left .. 1 right), after how long (s)
    Pluck(usize, f32, f32, f32),
    /// a tooth hushed by its damper, rattling
    Hush(usize, f32),
    /// the shutter's slot past the gate
    Tick,
}

#[derive(Default)]
struct Shared {
    queue: Vec<Note>,
    crank: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn send(&self, notes: &[Note]) {
        if let Ok(mut s) = self.0.lock() {
            let room = 96usize.saturating_sub(s.queue.len());
            s.queue.extend(notes.iter().take(room));
        }
    }
    /// How hard the projector's crank is turning now (flashes a second).
    pub fn crank(&self, rate: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.crank = rate;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            inbox: Vec::with_capacity(96),
            tines: Vec::with_capacity(VOICES),
            waiting: Vec::with_capacity(64),
            clock: 0.0,
            seed: 0x2468_ACE1,
            ticks: Vec::with_capacity(8),
            tick_f: [0.0; 2],
            whirr: [0.0; 2],
            hiss: [0.0; 2],
            case: [[0.0; 2]; 2],
            crank: 12.0,
            gain: 0.0,
        })
    }
}

const VOICES: usize = 40;
/// A steel cantilever's partials: (frequency ratio, loudness, decay as a share of the fundamental's).
const PARTIALS: [(f32, f32, f32); 3] = [(1.0, 1.0, 1.0), (6.267, 0.2, 0.2), (17.55, 0.05, 0.08)];

struct Tine {
    tooth: usize,
    hz: f32,
    phase: [f32; 3],
    amp: [f32; 3],
    decay: [f32; 3],
    pan: f32,
    /// the pluck's click, and a damper's rattle, still sounding (s left)
    click: f32,
    rattle: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    /// the notes taken from the queue, swapped with it so neither side allocates on the audio thread
    inbox: Vec<Note>,
    tines: Vec<Tine>,
    waiting: Vec<(f64, Note)>,
    clock: f64,
    seed: u32,
    /// ticks still sounding: seconds left
    ticks: Vec<f32>,
    tick_f: [f32; 2],
    whirr: [f32; 2],
    hiss: [f32; 2],
    case: [[f32; 2]; 2],
    crank: f32,
    gain: f32,
}

/// A state-variable filter's band pass.
fn svf(s: &mut [f32; 2], x: f32, f: f32, q: f32) -> f32 {
    let low = s[1] + f * s[0];
    let high = x - low - q * s[0];
    let band = f * high + s[0];
    // (its state comes to rest at zero: a filter fed silence would otherwise ring on in subnormal numbers)
    s[0] = rest(band);
    s[1] = rest(low);
    band
}

impl Voice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn take(&mut self) {
        // never wait on the sim's thread here: a busy lock leaves the notes for the next block
        let crank = match self.shared.try_lock() {
            Ok(mut s) => {
                std::mem::swap(&mut s.queue, &mut self.inbox);
                s.crank
            }
            Err(_) => return,
        };
        if crank > 0.0 {
            self.crank = crank;
        }
        let mut notes = std::mem::take(&mut self.inbox);
        for n in notes.drain(..) {
            let delay = match n {
                Note::Pluck(_, _, _, d) => d as f64,
                _ => 0.0,
            };
            if self.waiting.len() < 64 {
                self.waiting.push((self.clock + delay, n));
            }
        }
        self.inbox = notes;
    }

    fn start(&mut self, n: Note) {
        match n {
            Note::Pluck(tooth, amp, pan, _) => self.pluck(tooth, amp, pan, false),
            Note::Hush(tooth, pan) => self.pluck(tooth, 0.22, pan, true),
            Note::Tick => {
                if self.ticks.len() < 8 {
                    self.ticks.push(0.012);
                }
            }
        }
    }

    fn pluck(&mut self, tooth: usize, amp: f32, pan: f32, hush: bool) {
        let tooth = tooth.min(TEETH - 1);
        let hz = tooth_hz(tooth);
        // the damper: a tooth still ringing is hushed before it sounds again, with a brief buzz
        let mut rattle = 0.0;
        if let Some(i) = self.tines.iter().position(|t| t.tooth == tooth) {
            if self.tines[i].amp[0] > 0.02 {
                rattle = 0.03;
            }
            self.tines.swap_remove(i);
        }
        if self.tines.len() >= VOICES {
            // the quietest tooth gives way
            if let Some((i, _)) = self
                .tines
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.amp[0].total_cmp(&b.1.amp[0]))
            {
                self.tines.swap_remove(i);
            }
        }
        let tau = (1.5 * (220.0 / hz).sqrt()).clamp(0.25, 1.6) * if hush { 0.06 } else { 1.0 };
        let mut t = Tine {
            tooth,
            hz,
            phase: [0.0; 3],
            amp: [0.0; 3],
            decay: [0.0; 3],
            pan,
            click: 0.004,
            rattle: if hush { 0.18 } else { rattle },
        };
        for (k, (_, loud, share)) in PARTIALS.iter().enumerate() {
            t.amp[k] = amp * loud;
            t.decay[k] = tau * share;
        }
        self.tines.push(t);
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let dt = (1.0 / rate) as f32;
        let tau = std::f32::consts::TAU;
        let f_whirr = 2.0 * (std::f32::consts::PI * 180.0 / rate as f32).sin();
        let f_hiss = 2.0 * (std::f32::consts::PI * 5200.0 / rate as f32).sin();
        let f_case = [
            2.0 * (std::f32::consts::PI * 260.0 / rate as f32).sin(),
            2.0 * (std::f32::consts::PI * 1150.0 / rate as f32).sin(),
        ];
        let f_tick = 2.0 * (std::f32::consts::PI * 2300.0 / rate as f32).sin();
        for frame in out.chunks_mut(channels) {
            self.clock += dt as f64;
            self.gain = (self.gain + dt * 0.8).min(1.0);
            let mut i = 0;
            while i < self.waiting.len() {
                if self.waiting[i].0 <= self.clock {
                    let n = self.waiting.swap_remove(i).1;
                    self.start(n);
                } else {
                    i += 1;
                }
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            let noise = self.noise();
            for t in &mut self.tines {
                let mut s = 0.0;
                for k in 0..3 {
                    t.phase[k] = (t.phase[k] + t.hz * PARTIALS[k].0 * dt).fract();
                    s += (tau * t.phase[k]).sin() * t.amp[k];
                    t.amp[k] = rest(t.amp[k] * (1.0 - dt / t.decay[k]));
                }
                if t.click > 0.0 {
                    s += noise * 0.25 * t.amp[0].min(0.6) * (t.click / 0.004);
                    t.click -= dt;
                }
                if t.rattle > 0.0 {
                    // the damper's felt and spring against the steel: the tooth chopped about 40 times a second
                    let chop = if (t.rattle * 40.0).fract() < 0.5 {
                        1.0
                    } else {
                        0.35
                    };
                    s = s * chop + noise * 0.04 * t.rattle / 0.18;
                    t.rattle -= dt;
                }
                let a = (t.pan + 1.0) * 0.25 * std::f32::consts::PI;
                l += s * a.cos();
                r += s * a.sin();
            }
            self.tines.retain(|t| t.amp[0] > 0.0005);
            // the projector: the shutter's ticks, its gears' whirr, the limelight's hiss
            let mut tick = 0.0;
            for k in &mut self.ticks {
                tick += noise * (*k / 0.012);
                *k -= dt;
            }
            self.ticks.retain(|k| *k > 0.0);
            let tick = svf(&mut self.tick_f, tick, f_tick, 0.25) * 0.2;
            let whirr = svf(&mut self.whirr, noise, f_whirr, 0.7) * 0.05 * (self.crank / 12.0);
            let n2 = self.noise();
            let hiss = svf(&mut self.hiss, n2, f_hiss, 1.4) * 0.008;
            let mono = (l + r) * 0.5;
            let body = svf(&mut self.case[0], mono, f_case[0], 0.35) * 0.35
                + svf(&mut self.case[1], mono, f_case[1], 0.3) * 0.18;
            let mech = tick + whirr + hiss;
            let out_l = ((l * 0.8 + body + mech * 0.9) * self.gain).clamp(-1.0, 1.0);
            let out_r = ((r * 0.8 + body + mech * 1.1) * self.gain).clamp(-1.0, 1.0);
            if channels >= 2 {
                frame[0] = out_l;
                frame[1] = out_r;
                for c in frame.iter_mut().skip(2) {
                    *c = 0.0;
                }
            } else {
                frame[0] = (out_l + out_r) * 0.5;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_comb_is_tuned_upward_and_chords_are_found() {
        assert!((tooth_hz(0) - 220.0).abs() < 0.5);
        for i in 1..TEETH {
            assert!(tooth_hz(i) > tooth_hz(i - 1));
        }
        let t = chord_tooth(10.0, 0);
        assert!([0, 2, 4].contains(&((t as i32 + 4).rem_euclid(7))));
    }

    /// A filter rung once and fed silence comes to rest at exactly zero, never ringing on in subnormal
    /// numbers every sample is then slow with (the listening monkey's seed 9 found the case's stuck).
    #[test]
    fn a_filter_fed_silence_comes_to_rest_at_zero() {
        let f = 2.0 * (std::f32::consts::PI * 260.0 / 48_000.0f32).sin();
        let mut s = [0.0f32; 2];
        svf(&mut s, 1.0, f, 0.35);
        for _ in 0..48_000 * 60 {
            svf(&mut s, 0.0, f, 0.35);
        }
        assert!(s.iter().all(|x| !x.is_subnormal()), "{s:?}");
        assert_eq!(s[0], 0.0, "the band rings on: {s:?}");
    }
}
