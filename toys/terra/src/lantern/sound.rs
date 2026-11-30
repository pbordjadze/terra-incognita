//! The lantern's sound, in its hall's voice (SOURCES.md › The lantern › Sound): the limelight's jet
//! hissing steadily while it burns; the slide's rack clicking a tooth at a time as the Earth's disc turns
//! in its toothed brass ring (a tooth every `TOOTH` degrees, so a slow idle turn ticks like a clock and a
//! fling rattles); and the toys' lights answering a touch on a cylinder musical box's steel comb, as "a
//! little music" (Chadwick) went with a lecture. All of it made here from the motion, nothing recorded.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The rack's pitch: degrees of the Earth's turn per tooth.
pub const TOOTH: f64 = 3.0;

#[derive(Default)]
struct Queue {
    plucks: Vec<(f32, f32, f32)>,
    clicks: Vec<f32>,
}

/// The game side: what happened this frame.
#[derive(Clone, Default)]
pub struct Hall {
    q: Arc<Mutex<Queue>>,
    /// The jet's level (f32 bits): full on the Earth, low while a toy is open.
    pub jet: Arc<AtomicU32>,
    /// Degrees turned since the last tooth.
    turned: f64,
}

impl Hall {
    pub fn new() -> Hall {
        let h = Hall::default();
        h.jet.store(1f32.to_bits(), Ordering::Relaxed);
        h
    }

    /// A tine of the comb, plucked.
    pub fn pluck(&self, freq: f32, amp: f32, pan: f32) {
        if let Ok(mut q) = self.q.lock() {
            if q.plucks.len() < 16 {
                q.plucks.push((freq, amp, pan));
            }
        }
    }

    /// The Earth turned `deg` degrees in `dt` seconds: the rack's teeth that passed click.
    pub fn turn(&mut self, deg: f64, dt: f64) -> usize {
        self.turned += deg.abs();
        let speed = deg.abs() / dt.max(1e-3); // degrees a second
        let mut n = 0;
        while self.turned >= TOOTH && n < 6 {
            self.turned -= TOOTH;
            n += 1;
            if let Ok(mut q) = self.q.lock() {
                if q.clicks.len() < 24 {
                    // a slow turn's tooth falls cleanly and louder; a fast one's rattle is lighter each
                    q.clicks.push((0.5 / (1.0 + speed as f32 / 60.0)).max(0.12));
                }
            }
        }
        if self.turned > TOOTH {
            self.turned %= TOOTH;
        }
        n
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(HallSynth {
            q: self.q.clone(),
            jet: self.jet.clone(),
            jet_now: 0.0,
            tines: Vec::new(),
            clicks: Vec::new(),
            seed: 0x2545_f491,
            hp: [0.0; 2],
            bp: [0.0; 2],
            click_gap: 0.0,
        })
    }
}

struct Tine {
    f: f32,
    amp: f32,
    pan: f32,
    t: f32,
    ph: [f32; 3],
}

struct Click {
    amp: f32,
    t: f32,
    s1: f32,
    s2: f32,
    ph: f32,
}

struct HallSynth {
    q: Arc<Mutex<Queue>>,
    jet: Arc<AtomicU32>,
    jet_now: f32,
    tines: Vec<Tine>,
    clicks: Vec<Click>,
    seed: u32,
    hp: [f32; 2],
    bp: [f32; 2],
    /// Seconds until the next queued click may sound (a rattle's teeth spaced, not all at once).
    click_gap: f32,
}

impl HallSynth {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

// a cantilevered steel tine's modes: a bar clamped at one end rings at 1, 6.27 and 17.55 times its
// lowest frequency (the comb's partials are inharmonic, which is the music box's sound)
const MODES: [f32; 3] = [1.0, 6.267, 17.55];
const MODE_AMP: [f32; 3] = [1.0, 0.22, 0.05];
const MODE_DECAY: [f32; 3] = [2.6, 0.5, 0.12]; // seconds to fall by 60 dB

impl Synth for HallSynth {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let mut pending: Vec<f32> = Vec::new();
        if let Ok(mut q) = self.q.try_lock() {
            for (f, a, p) in q.plucks.drain(..) {
                if self.tines.len() < 24 {
                    // a music box comb sits two octaves above the bells' register; the pin's tick first
                    self.tines.push(Tine {
                        f: f * 2.0,
                        amp: a,
                        pan: p,
                        t: 0.0,
                        ph: [0.0; 3],
                    });
                }
            }
            pending = std::mem::take(&mut q.clicks);
        }
        let mut pending = pending.into_iter();
        let want_jet = f32::from_bits(self.jet.load(Ordering::Relaxed));
        let frames = out.len() / channels.max(1);
        let tau = std::f32::consts::TAU;
        for i in 0..frames {
            // the clicks, spaced at least 12 ms apart
            self.click_gap -= 1.0 / sr;
            if self.click_gap <= 0.0 {
                if let Some(a) = pending.next() {
                    self.clicks.push(Click {
                        amp: a,
                        t: 0.0,
                        s1: 0.0,
                        s2: 0.0,
                        ph: 0.0,
                    });
                    self.click_gap = 0.012;
                }
            }
            self.jet_now += (want_jet - self.jet_now) * (1.0 / (0.5 * sr));
            // the jet: noise high-passed, then a broad band round 3 kHz; slowly breathing
            let n = self.noise();
            self.hp[0] += 0.12 * (n - self.hp[0]);
            let hi = n - self.hp[0];
            let f = 2.0 * (std::f32::consts::PI * 3200.0 / sr).sin();
            self.bp[1] += f * self.bp[0];
            self.bp[0] += f * (hi - self.bp[1] - 0.9 * self.bp[0]);
            let jet = (self.bp[0] * 0.6 + hi * 0.15) * 0.010 * self.jet_now;
            let mut l = jet;
            let mut r = jet;
            // the comb
            self.tines.retain_mut(|v| {
                let mut s = 0.0;
                for m in 0..3 {
                    let k = 6.9 / MODE_DECAY[m];
                    s += (v.ph[m] * tau).sin() * MODE_AMP[m] * (-k * v.t).exp();
                    v.ph[m] = (v.ph[m] + v.f * MODES[m] / sr).fract();
                }
                // the pin's tick as it lets the tine go: a tenth of a millisecond's bright edge
                let tick = if v.t < 0.002 {
                    (1.0 - v.t / 0.002) * 0.3
                } else {
                    0.0
                };
                let attack = (v.t / 0.0015).min(1.0);
                let x = (s * attack + tick) * v.amp * 0.5;
                l += x * (0.5 - 0.5 * v.pan).sqrt() * 1.4;
                r += x * (0.5 + 0.5 * v.pan).sqrt() * 1.4;
                v.t += 1.0 / sr;
                v.t < MODE_DECAY[0]
            });
            // the rack: a tooth's snap (a brass click ringing at ~2.6 kHz) and the mahogany frame's knock
            let mut cl = 0.0;
            let noise = self.noise();
            for c in &mut self.clicks {
                let env = (-c.t / 0.004).exp();
                let ex = noise * env;
                let fr = 2.0 * (std::f32::consts::PI * 2600.0 / sr).sin();
                c.s2 += fr * c.s1;
                c.s1 += fr * (ex - c.s2 - 0.08 * c.s1);
                let knock = (c.ph * tau).sin() * (-c.t / 0.018).exp();
                c.ph = (c.ph + 190.0 / sr).fract();
                cl += (c.s1 * 0.35 + knock * 0.5) * c.amp;
                c.t += 1.0 / sr;
            }
            self.clicks.retain(|c| c.t < 0.08);
            l += cl * 0.12;
            r += cl * 0.12;
            if channels >= 2 {
                out[i * channels] += l;
                out[i * channels + 1] += r;
            } else {
                out[i * channels] += 0.5 * (l + r);
            }
        }
    }
}
