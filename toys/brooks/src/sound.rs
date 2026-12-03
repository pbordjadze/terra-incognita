//! The sound: the falls themselves, and the fish and bears played on the instrument an independent
//! animator's score of the late 1980s and early 1990s was most often made on, a six-operator FM synthesizer
//! (`toy_kit::voice::fm`, the DX7's manner, 1983). Gratz's films are scored, not sounded with the place, so
//! the place's own noise is underneath and the score is played by what happens in it:
//! - the falls: a roar that never stops, two pink noises (one an ear) through a low rumble and a hiss of
//!   spray, swelling as the churn below is worked harder;
//! - each leap: a wet slap of noise as the fish leaves the water and a woody FM pluck (a log-drum patch)
//!   pitched by how high it means to go, on a pentatonic scale, placed where it leaps;
//! - a fish falling back: a splash, a lower pluck;
//! - a fish clearing the lip: a bell, two notes rising a fifth;
//! - a bear's lunge: the clack of its jaws, and, when it gets the fish, a low hollow FM knock under it;
//! - the pool bear ducking: a gulp of low water.

use std::sync::{Arc, Mutex};
use toy_kit::voice::fm::{Env, Fm, OpPatch, Patch, ALG5};
use toy_kit::voice::{pan, put, soft, Ear, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

use crate::falls::Heard;

/// D major's pentatonic over two octaves (Hz).
const SCALE: [f32; 10] = [
    146.8, 164.8, 185.0, 220.0, 246.9, 293.7, 329.6, 370.0, 440.0, 493.9,
];

#[derive(Default)]
struct Shared {
    heard: Mutex<Vec<Heard>>,
    churn: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Shared>);

impl Sound {
    /// What happened this step, and how hard the pool is churning (0..1).
    pub fn tell(&self, heard: &mut Vec<Heard>, churn: f32) {
        self.0.churn.set(churn);
        if heard.is_empty() {
            return;
        }
        if let Ok(mut q) = self.0.heard.lock() {
            q.reserve(24);
            for h in heard.drain(..) {
                if q.len() < 24 {
                    q.push(h);
                }
            }
        }
        heard.clear();
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

fn op(ratio: f32, level: f32, env: Env) -> OpPatch {
    OpPatch {
        ratio,
        fixed: false,
        level,
        env,
    }
}

const OFF: OpPatch = OpPatch {
    ratio: 1.0,
    fixed: false,
    level: 0.0,
    env: Env::new([0.0; 4], [0.01; 4]),
};

/// 0: a log drum (a carrier struck by a 3.5:1 modulator whose index dies in a few hundredths);
/// 1: a bell (1.4:1, a long ring); 2: a hollow knock, low (1:1, the index gone almost at once).
fn patches() -> Vec<Patch> {
    let pluck = Env::new([1.0, 0.0, 0.0, 0.0], [0.002, 0.35, 0.1, 0.1]);
    let snap = Env::new([1.0, 0.0, 0.0, 0.0], [0.001, 0.05, 0.1, 0.1]);
    let ring = Env::new([1.0, 0.3, 0.0, 0.0], [0.002, 0.6, 1.4, 0.4]);
    let fade = Env::new([1.0, 0.2, 0.0, 0.0], [0.001, 0.3, 0.8, 0.2]);
    let knock = Env::new([1.0, 0.0, 0.0, 0.0], [0.001, 0.25, 0.1, 0.1]);
    let quick = Env::new([1.0, 0.0, 0.0, 0.0], [0.001, 0.02, 0.1, 0.1]);
    vec![
        Patch {
            algorithm: ALG5,
            ops: [op(1.0, 0.6, pluck), op(3.5, 2.6, snap), OFF, OFF, OFF, OFF],
            feedback: 0.0,
        },
        Patch {
            algorithm: ALG5,
            ops: [
                op(1.0, 0.45, ring),
                op(1.4, 1.8, fade),
                op(3.0, 0.15, ring),
                op(7.1, 0.8, fade),
                OFF,
                OFF,
            ],
            feedback: 0.0,
        },
        Patch {
            algorithm: ALG5,
            ops: [op(1.0, 0.9, knock), op(1.0, 3.5, quick), OFF, OFF, OFF, OFF],
            feedback: 0.0,
        },
    ]
}

struct Voice {
    shared: Arc<Shared>,
    fm: Fm,
    noise: Noise,
    pink: [Pink; 2],
    rumble: [Svf; 2],
    hiss: [OnePole; 2],
    /// the slaps and splashes: a noise burst through its own band, placed
    burst: [Strike; 4],
    burst_band: [Svf; 4],
    burst_hz: [f32; 4],
    burst_pan: [f32; 4],
    burst_amp: [f32; 4],
    next_burst: usize,
    churn: f32,
    /// the bell's second note, due in samples
    fifth: Option<(u32, f32, f32)>,
    out: [OnePole; 2],
    /// what was heard, taken from the simulation's queue (two buffers swapped, never allocated here)
    inbox: Vec<Heard>,
}

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        Voice {
            shared,
            fm: Fm::new(patches()),
            noise: Noise::new(0x00B4_00C5),
            pink: [Pink::default(), Pink::default()],
            rumble: [Svf::default(), Svf::default()],
            hiss: [OnePole::default(), OnePole::default()],
            burst: Default::default(),
            burst_band: Default::default(),
            burst_hz: [1000.0; 4],
            burst_pan: [0.0; 4],
            burst_amp: [0.0; 4],
            next_burst: 0,
            churn: 0.0,
            fifth: None,
            out: [OnePole::default(), OnePole::default()],
            inbox: Vec::with_capacity(24),
        }
    }

    fn burst(&mut self, hz: f32, decay: f32, amp: f32, p: f32) {
        let i = self.next_burst;
        self.next_burst = (i + 1) % 4;
        self.burst[i].start(0.001, decay);
        self.burst_hz[i] = hz;
        self.burst_pan[i] = p;
        self.burst_amp[i] = amp;
    }

    fn hear(&mut self, h: Heard, sr: f32) {
        match h {
            Heard::Leap(height, p) => {
                self.burst(2400.0, 0.05, 0.9, p);
                let step = 2 + (height.clamp(0.0, 1.0) * 7.0) as usize;
                self.fm.note(0, SCALE[step.min(9)], 0.5, p * 0.8);
            }
            Heard::Splash(_, p) => {
                self.burst(700.0, 0.22, 1.0, p);
                self.fm.note(0, SCALE[0] * 0.5, 0.4, p * 0.8);
            }
            Heard::Clear(p) => {
                self.fm.note(1, SCALE[5] * 2.0, 0.35, p);
                self.fifth = Some(((0.16 * sr) as u32, SCALE[8] * 2.0, p));
            }
            Heard::Snap(p, got) => {
                self.burst(4200.0, 0.025, 1.4, p);
                if got {
                    self.fm.note(2, 73.4, 0.9, p * 0.6);
                }
            }
            Heard::Dunk(p) => {
                self.burst(260.0, 0.35, 1.2, p);
                self.fm.note(2, 55.0, 0.5, p * 0.6);
            }
        }
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if let Ok(mut q) = self.shared.heard.try_lock() {
            std::mem::swap(&mut self.inbox, &mut *q);
        }
        for n in 0..self.inbox.len() {
            let h = self.inbox[n];
            self.hear(h, sr);
        }
        self.inbox.clear();
        let churn = self.shared.churn.get().clamp(0.0, 1.0);
        let frames = out.len() / channels.max(1);
        for fr in 0..frames {
            self.churn += (churn - self.churn) * 0.0004;
            if let Some((n, hz, p)) = self.fifth {
                if n == 0 {
                    self.fm.note(1, hz, 0.3, p);
                    self.fifth = None;
                } else {
                    self.fifth = Some((n - 1, hz, p));
                }
            }
            // the falls: a deep roar and the spray's hiss, each side its own noise
            let mut lr = [0.0f32; 2];
            for (s, v) in lr.iter_mut().enumerate() {
                let w = self.noise.white();
                let p = self.pink[s].tick(w);
                let roar = self.rumble[s].tick(p, 180.0 + 40.0 * s as f32, 0.7, sr).low;
                let spray = w - self.hiss[s].low(w, 2500.0, sr);
                *v = roar * (0.32 + 0.18 * self.churn) + spray * (0.03 + 0.03 * self.churn);
            }
            for i in 0..4 {
                if self.burst[i].sounding() {
                    let e = self.burst[i].tick(sr);
                    let x = self.burst_band[i]
                        .tick(self.noise.white(), self.burst_hz[i], 0.9, sr)
                        .band;
                    let (gl, gr) = pan(self.burst_pan[i]);
                    lr[0] += x * e * self.burst_amp[i] * gl * 0.5;
                    lr[1] += x * e * self.burst_amp[i] * gr * 0.5;
                }
            }
            let (fl, frr) = self.fm.tick(sr);
            let l = self.out[0].low(lr[0] + fl * 0.6, 11000.0, sr);
            let r = self.out[1].low(lr[1] + frr * 0.6, 11000.0, sr);
            let at = fr * channels;
            put(&mut out[at..at + channels], soft(l * 1.2), soft(r * 1.2));
        }
    }
}
