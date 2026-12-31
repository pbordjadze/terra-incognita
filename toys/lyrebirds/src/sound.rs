//! The sound, as Grainger and Cross's machines made it: each bird is an oscillator of one valve (they used
//! Morse-code practice oscillators, "a continuously variable pitch produced by a loudspeaker (in the
//! case)", their pitch knobs turned by tone arms), its pitch and loudness read off a call's two paper
//! graphs as the roll carries them under the arms (`calls.rs`). So every call is a gliding, beatless tone,
//! Free Music: the whipbird's crack a sweep up the dial, the kookaburra's laugh a run of hills. The valve
//! adds its second harmonic and a little of the house current's hum; the small loudspeaker in its case
//! narrows and colours it; the arm has weight, so it lags a hair behind the paper's edge. The roll
//! rustles as it runs, the paper tears when a copy goes wrong, and the count-in is the machine's own
//! test tone.

use crate::calls::{self, Mode};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, rest, settled, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// What the toy tells the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    /// A bird sings call `k`, at `speed` times its length (1 a whole call; the encore's are quicker).
    Sing {
        seat: usize,
        mode: Mode,
        k: usize,
        speed: f32,
    },
    /// The wrong copy: the arm slips off the edge and the paper tears.
    Tear {
        seat: usize,
    },
    /// A button that would not take the call (folded away, or not his turn): a dry rustle.
    Rustle {
        seat: usize,
    },
    /// The count-in's beats and its "go".
    Beat,
    Go,
}

const MAX_CMDS: usize = 32;

#[derive(Default)]
struct Shared {
    cmds: Vec<Cmd>,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Sound {
        Sound(Arc::new(Mutex::new(Shared {
            cmds: Vec::with_capacity(MAX_CMDS),
        })))
    }
}

impl Sound {
    pub fn send(&self, c: Cmd) {
        if let Ok(mut s) = self.0.lock() {
            // a storm of fingers can't queue forever: the audio thread takes them every few ms
            if s.cmds.len() < MAX_CMDS {
                s.cmds.push(c);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        // (the sine table is built here, off the audio thread)
        let _ = voice::sine(0.25);
        Box::new(Voice::new(self.0.clone()))
    }
}

/// One bird's oscillator and the arm riding its graphs.
#[derive(Default, Clone, Copy)]
struct Osc {
    /// The call being read: its mode, number, how far (0..1) and how fast (shares a second).
    call: Option<(Mode, usize, f32, f32)>,
    phase: f32,
    /// The arm's pitch (dial 0..1) and the strength knob, each lagging the paper.
    arm: f32,
    gain: f32,
    /// The arm fallen off the paper after a wrong copy: seconds left of its slide down.
    slip: f32,
    hp: OnePole,
    case: Svf,
    lp: OnePole,
}

impl Osc {
    fn start(&mut self, mode: Mode, k: usize, speed: f32) {
        let secs = calls::call(mode, k).seconds / speed.clamp(0.5, 4.0);
        self.call = Some((mode, k, 0.0, 1.0 / secs));
        self.slip = 0.0;
    }

    fn tick(&mut self, sr: f32, hum: f32) -> f32 {
        let dt = 1.0 / sr;
        let (want_p, want_s) = match self.call {
            Some((mode, k, u, rate)) => {
                let g = calls::graph(mode, k, u);
                let u = u + rate * dt;
                self.call = (u < 1.0).then_some((mode, k, u, rate));
                g
            }
            None if self.slip > 0.0 => {
                self.slip -= dt;
                (self.arm - 0.9 * dt, 0.5 * self.slip.max(0.0))
            }
            None => (self.arm, 0.0),
        };
        // the arm's weight: about 4 ms behind the edge in pitch, 3 ms in strength
        self.arm += (want_p - self.arm) * (1.0 - (-dt / 0.004).exp());
        self.gain += (want_s - self.gain) * (1.0 - (-dt / 0.003).exp());
        self.arm = settled(self.arm.clamp(-0.3, 1.0));
        self.gain = rest(settled(self.gain));
        if self.gain == 0.0 {
            self.phase = 0.0;
            return 0.0;
        }
        let hz = 330.0 * 10f32.powf(self.arm);
        self.phase = (self.phase + hz * dt).fract();
        // one valve: a sine with its second harmonic, a little of the mains in it, driven soft
        let x = voice::sine(self.phase) + 0.2 * voice::sine(2.0 * self.phase + 0.1) + hum * 0.02;
        let x = voice::soft(1.4 * x * self.gain);
        // the small loudspeaker in its case: no bass, a box resonance, a rolled-off top
        let low = self.hp.low(x, 280.0, sr);
        let y = x - low;
        let ring = self.case.tick(y, 1150.0, 0.9, sr).band;
        self.lp.low(y + 0.35 * ring, 4200.0, sr)
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    osc: [Osc; 2],
    /// the test tone: seconds into its pip, its pitch glide (Hz from, to)
    test: (f32, f32, f32),
    tear: [f32; 2],
    rustle: [f32; 2],
    roll: f32,
    noise: Noise,
    pink: Pink,
    tear_f: Svf,
    wind: OnePole,
    hum: f32,
    test_phase: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            osc: [Osc::default(); 2],
            test: (9.0, 440.0, 440.0),
            tear: [9.0; 2],
            rustle: [9.0; 2],
            roll: 0.0,
            noise: Noise::new(0x1E7B),
            pink: Pink::default(),
            tear_f: Svf::default(),
            wind: OnePole::default(),
            hum: 0.0,
            test_phase: 0.0,
        }
    }

    fn take(&mut self) {
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        for c in s.cmds.drain(..) {
            match c {
                Cmd::Sing {
                    seat,
                    mode,
                    k,
                    speed,
                } => self.osc[seat.min(1)].start(mode, k, speed),
                Cmd::Tear { seat } => {
                    let o = &mut self.osc[seat.min(1)];
                    o.call = None;
                    o.slip = 0.6;
                    self.tear[seat.min(1)] = 0.0;
                }
                Cmd::Rustle { seat } => self.rustle[seat.min(1)] = 0.0,
                Cmd::Beat => self.test = (0.0, 440.0, 440.0),
                Cmd::Go => self.test = (0.0, 440.0, 880.0),
            }
        }
    }

    fn test_tone(&mut self, dt: f32) -> f32 {
        let (age, f0, f1) = self.test;
        if age > 0.4 {
            return 0.0;
        }
        self.test.0 += dt;
        let hz = f0 + (f1 - f0) * (age / 0.25).min(1.0);
        self.test_phase = (self.test_phase + hz * dt).fract();
        let env = (age / 0.005).min(1.0) * ((0.3 - age) / 0.05).clamp(0.0, 1.0);
        0.22 * env * voice::sine(self.test_phase)
    }

    /// The paper: a rustle where the roll runs, a tear's rip, a dry rustle for a refused button.
    fn paper(&mut self, dt: f32, sr: f32) -> [f32; 2] {
        let w = self.noise.white();
        let p = self.pink.tick(w);
        let running = self.osc.iter().any(|o| o.call.is_some());
        let target = if running { 1.0 } else { 0.0 };
        self.roll = rest(self.roll + (target - self.roll) * (dt / 0.08).min(1.0));
        // the rip low and papery (it was a bright click): pink noise through a soft band
        let rip = self.tear_f.tick(p, 1300.0, 0.9, sr).band;
        let mut out = [0.0; 2];
        for s in 0..2 {
            let tear = if self.tear[s] < 0.6 {
                let age = self.tear[s];
                self.tear[s] += dt;
                // a tear is a run of small rips, each a crackle of the fibres, swelling in rather than
                // struck, and under it the roll's tug: a soft low thump of the paper going slack
                let grit = if self.noise.uniform() < 0.3 {
                    0.9
                } else {
                    0.45
                };
                let swell = (age / 0.025).min(1.0);
                let thump = (std::f32::consts::TAU * 80.0 * age).sin() * voice::fall(age, 0.07);
                swell * (0.9 * grit * voice::fall(age, 0.2) * rip + 0.16 * thump)
            } else {
                0.0
            };
            let rustle = if self.rustle[s] < 0.15 {
                self.rustle[s] += dt;
                0.12 * voice::fall(self.rustle[s], 0.04) * p
            } else {
                0.0
            };
            out[s] = tear + rustle;
        }
        let roll = 0.018 * self.roll * p;
        [out[0] + roll, out[1] + roll]
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let sr = (rate as f32).max(8000.0);
        if !(sr.is_finite() && sr > 1000.0) || channels == 0 {
            out.iter_mut().for_each(|x| *x = 0.0);
            return;
        }
        let dt = 1.0 / sr;
        for frame in out.chunks_mut(channels) {
            // the house current's hum, 60 Hz in White Plains
            self.hum = (self.hum + 60.0 * dt).fract();
            let hum = voice::sine(self.hum);
            let a = self.osc[0].tick(sr, hum);
            let b = self.osc[1].tick(sr, hum);
            let test = self.test_tone(dt);
            let paper = self.paper(dt, sr);
            // the forest under it all: wind in the mountain ash, very low
            let wind = self.wind.low(self.pink.tick(self.noise.white()), 300.0, sr) * 0.05;
            let (la, ra) = voice::pan(-0.2);
            let (lb, rb) = voice::pan(0.2);
            let l = 0.5 * (a * la + b * lb) + test + paper[0] * 0.8 + paper[1] * 0.4 + wind;
            let r = 0.5 * (a * ra + b * rb) + test + paper[0] * 0.4 + paper[1] * 0.8 + wind;
            voice::put(frame, voice::soft(l * 0.85), voice::soft(r * 0.85));
        }
    }
}
