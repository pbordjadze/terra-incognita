//! Natural radio, as a VLF receiver hears it and a recordist like Stephen P. McGreevy taped it (1991–2000):
//! the Earth's "audio-frequency radio signals ... in the approximately 200 Hz to beyond 10,000 Hz spectrum",
//! "converted directly to sound frequencies" (McGreevy, University of Iowa archive). All of it is the sim's:
//! - **sferics**: every flash in the world a click, nearer ones louder and brighter, far ones dull (the
//!   crackle of ~44 a second);
//! - **tweeks**: a night-side flash's pulse ringing at the waveguide's cutoff, ~1.6–1.9 kHz, the pitch
//!   falling onto it in a few hundredths of a second;
//! - **whistlers**: a falling tone of a second or so, its pitch following the Eckersley law of dispersion
//!   (the time a frequency arrives grows as 1/√f);
//! - **the cavity**: the clicks themselves rung through five resonators at the Schumann modes, pitched up
//!   sixteen times (four octaves) into hearing, at their real Q of about 5, so the hum is the lightning's
//!   noise coloured by the Earth, swelling with the world's rate and with each big flash;
//! - **the tube**: the Vectrex's "very audible buzzing" that "reacted to on-screen graphics" (Wikipedia):
//!   a quiet buzz at the display's refresh rate, lower and rougher as the display list grows.
//!
//! The receiver's band (200 Hz, rolling off toward 10 kHz) and a little hiss close it.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, Noise, OnePole, Svf};
use toy_kit::Synth;

/// The cavity's modes pitched up four octaves.
const PITCH_UP: f32 = 16.0;
const QUEUE: usize = 96;
const CLICKS: usize = 32;
const TWEEKS: usize = 12;
const WHISTLERS: usize = 4;

#[derive(Clone, Copy)]
pub enum Ev {
    Sferic { amp: f32, pan: f32, dull: f32 },
    Tweek { amp: f32, pan: f32, fc: f32 },
    Whistler { amp: f32, pan: f32, d: f32 },
}

struct Bus {
    evs: [Option<Ev>; QUEUE],
    n: usize,
    modes: [f32; 5],
    rate: f32,
    refresh: f32,
    load: f32,
    cavity: bool,
}

impl Default for Bus {
    fn default() -> Self {
        Bus {
            evs: [None; QUEUE],
            n: 0,
            modes: [0.0; 5],
            rate: 1.0,
            refresh: 100.0,
            load: 0.0,
            cavity: true,
        }
    }
}

/// What the sim tells the receiver.
#[derive(Clone, Default)]
pub struct Radio(Arc<Mutex<Bus>>);

impl Radio {
    pub fn send(&self, e: Ev) {
        if let Ok(mut b) = self.0.lock() {
            if b.n < QUEUE {
                let n = b.n;
                b.evs[n] = Some(e);
                b.n += 1;
            }
        }
    }

    /// The cavity's modes now (0 with its rule off) and the world's flash rate against its mean.
    pub fn cavity(&self, modes: [f32; 5], rate: f32) {
        if let Ok(mut b) = self.0.lock() {
            b.modes = modes;
            b.rate = if rate.is_finite() {
                rate.clamp(0.0, 8.0)
            } else {
                1.0
            };
            b.cavity = modes.iter().any(|&m| m > 0.0);
        }
    }

    /// The display's refresh rate (Hz) and how loaded its list is (0 light .. 1 heavy).
    pub fn tube(&self, refresh: f32, load: f32) {
        if let Ok(mut b) = self.0.lock() {
            b.refresh = if refresh.is_finite() {
                refresh.clamp(10.0, 400.0)
            } else {
                100.0
            };
            b.load = if load.is_finite() {
                load.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Receiver {
            bus: self.0.clone(),
            noise: Noise::new(0x5C7E_0001),
            clicks: [Click::default(); CLICKS],
            tweeks: [Ping::default(); TWEEKS],
            whistlers: [Fall::default(); WHISTLERS],
            res: Default::default(),
            modes: [0.0; 5],
            rate: 1.0,
            refresh: 100.0,
            load: 0.0,
            cavity: true,
            buzz: 0.0,
            buzz_lp: OnePole(0.0),
            hp: [OnePole(0.0), OnePole(0.0)],
            lp: [OnePole(0.0), OnePole(0.0)],
            lp2: [OnePole(0.0), OnePole(0.0)],
            evs: [None; QUEUE],
            bed: OnePole(0.0),
            env: 0.0,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Click {
    amp: f32,
    pan: f32,
    age: f32,
    tone: f32,
    lp: f32,
}

#[derive(Clone, Copy, Default)]
struct Ping {
    amp: f32,
    pan: f32,
    age: f32,
    fc: f32,
    ph: [f32; 2],
}

#[derive(Clone, Copy, Default)]
struct Fall {
    amp: f32,
    pan: f32,
    age: f32,
    d: f32,
    t0: f32,
    ph: f32,
}

/// The loudest the receiver plays (about -4.4 dBFS: room for an encoder's overshoot under -3).
const CEILING: f32 = 0.6;

struct Receiver {
    bus: Arc<Mutex<Bus>>,
    noise: Noise,
    clicks: [Click; CLICKS],
    tweeks: [Ping; TWEEKS],
    whistlers: [Fall; WHISTLERS],
    res: [Svf; 5],
    modes: [f32; 5],
    rate: f32,
    refresh: f32,
    load: f32,
    cavity: bool,
    buzz: f32,
    buzz_lp: OnePole,
    hp: [OnePole; 2],
    lp: [OnePole; 2],
    /// a second pole on the band's top, so the hiss above it falls away faster
    lp2: [OnePole; 2],
    evs: [Option<Ev>; QUEUE],
    bed: OnePole,
    /// the limiter's hold on the loudest recent peak
    env: f32,
}

impl Receiver {
    /// A limiter after the soft top: it takes a peak at once and lets go over a fifth of a second, so
    /// nothing goes past CEILING.
    fn limit(&mut self, o: [f32; 2], dt: f32) -> [f32; 2] {
        let peak = o[0].abs().max(o[1].abs());
        self.env = peak.max(self.env * (-dt / 0.2).exp());
        let g = (CEILING / self.env.max(CEILING)).min(1.0);
        o.map(|x| x * g)
    }

    fn take(&mut self) {
        let n = match self.bus.try_lock() {
            Ok(mut b) => {
                let n = b.n;
                self.evs[..n].copy_from_slice(&b.evs[..n]);
                b.n = 0;
                self.modes = b.modes;
                self.rate = b.rate;
                self.refresh = b.refresh;
                self.load = b.load;
                self.cavity = b.cavity;
                n
            }
            Err(_) => 0,
        };
        for k in 0..n {
            match self.evs[k] {
                Some(Ev::Sferic { amp, pan, dull }) => {
                    if let Some(c) = quietest(&mut self.clicks, |c| c.amp * (-c.age * 900.0).exp())
                    {
                        *c = Click {
                            amp: amp.clamp(0.0, 2.0),
                            pan,
                            age: 0.0,
                            tone: 0.12 + 0.8 * (1.0 - dull.clamp(0.0, 1.0)),
                            lp: 0.0,
                        };
                    }
                }
                Some(Ev::Tweek { amp, pan, fc }) => {
                    if let Some(p) = quietest(&mut self.tweeks, |p| p.amp * (-p.age * 20.0).exp()) {
                        *p = Ping {
                            amp: amp.clamp(0.0, 1.0),
                            pan,
                            age: 0.0,
                            fc: fc.clamp(1000.0, 3000.0),
                            ph: [0.0; 2],
                        };
                    }
                }
                Some(Ev::Whistler { amp, pan, d }) => {
                    if let Some(w) =
                        quietest(
                            &mut self.whistlers,
                            |w| if w.age < 3.0 { w.amp } else { 0.0 },
                        )
                    {
                        let d = d.clamp(20.0, 120.0);
                        *w = Fall {
                            amp: amp.clamp(0.0, 1.0),
                            pan,
                            age: 0.0,
                            d,
                            // it enters hearing at 7.5 kHz
                            t0: d / 7500f32.sqrt(),
                            ph: 0.0,
                        };
                    }
                }
                None => {}
            }
            self.evs[k] = None;
        }
    }
}

/// The voice to take: an idle one, else the quietest.
fn quietest<T>(v: &mut [T], loud: impl Fn(&T) -> f32) -> Option<&mut T> {
    let mut best = 0;
    let mut least = f32::MAX;
    for (i, x) in v.iter().enumerate() {
        let l = loud(x);
        if l < least {
            least = l;
            best = i;
        }
    }
    v.get_mut(best)
}

impl Synth for Receiver {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let sr = rate as f32;
        let dt = 1.0 / sr;
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            let mut drive = 0.0f32;
            // sferics: a burst of a millisecond or so, bright when near
            for c in &mut self.clicks {
                if c.amp <= 0.0 {
                    continue;
                }
                // a near one is a loud pop that rings a few milliseconds; a far one a tick
                let decay = (-c.age / (0.0006 + 0.003 * (c.amp - 0.6).clamp(0.0, 1.2))).exp();
                // (a quarter of a millisecond to rise: a step would splash past the ceiling once encoded)
                let env = decay * (1.0 - (-c.age / 0.00025).exp());
                if env < 1e-4 {
                    c.amp = 0.0;
                    continue;
                }
                let n = self.noise.white();
                c.lp += (n - c.lp) * c.tone;
                let s = c.lp * env * c.amp;
                drive += s;
                let (gl, gr) = voice::pan(c.pan);
                l += s * gl;
                r += s * gr;
                c.age += dt;
            }
            // tweeks: the pitch falling onto the guide's cutoff, and its second mode above
            for p in &mut self.tweeks {
                if p.amp <= 0.0 {
                    continue;
                }
                let a = p.age;
                let env = (-a / 0.045).exp() * (1.0 - (-a / 0.002).exp());
                if a > 0.4 {
                    p.amp = 0.0;
                    continue;
                }
                let f = p.fc * (1.0 + 1.4 * (-a / 0.012).exp());
                p.ph[0] = (p.ph[0] + f * dt).fract();
                p.ph[1] = (p.ph[1] + 2.0 * p.fc * (1.0 + 0.5 * (-a / 0.008).exp()) * dt).fract();
                let s = (voice::sine(p.ph[0]) + 0.3 * voice::sine(p.ph[1]) * (-a / 0.02).exp())
                    * env
                    * p.amp
                    * 0.35;
                let (gl, gr) = voice::pan(p.pan);
                l += s * gl;
                r += s * gr;
                p.age += dt;
            }
            // whistlers: f = (D / t)^2 from 7.5 kHz down to 700 Hz
            for w in &mut self.whistlers {
                if w.amp <= 0.0 {
                    continue;
                }
                let t = w.t0 + w.age;
                let f = (w.d / t).powi(2);
                if f < 700.0 {
                    w.amp = 0.0;
                    continue;
                }
                let env = (w.age / 0.04).min(1.0) * ((f - 700.0) / 600.0).min(1.0);
                w.ph = (w.ph + f * dt).fract();
                let breath = 1.0 + 0.25 * self.noise.white();
                let s = voice::sine(w.ph) * env * w.amp * 0.22 * breath;
                let (gl, gr) = voice::pan(w.pan);
                l += s * gl;
                r += s * gr;
                w.age += dt;
            }
            // the cavity: the world's crackle, the clicks and the bed of far ones, rung at the modes
            let bed = self.bed.low(self.noise.white(), 3000.0, sr) * 0.025 * self.rate.sqrt();
            let input = drive * 0.6 + bed;
            let mut hum = 0.0;
            if self.cavity {
                for k in 0..5 {
                    let f = crate::sky::MODES[k] * PITCH_UP;
                    let o = self.res[k].tick(input, f, crate::sky::Q, sr);
                    hum += o.band * self.modes[k].min(3.0) * 0.9;
                }
            }
            l += hum;
            r += hum;
            // the tube's buzz at its refresh rate
            self.buzz = (self.buzz + self.refresh * dt).fract();
            let saw = self.buzz * 2.0 - 1.0;
            let b =
                self.buzz_lp.low(saw, 380.0 + 900.0 * self.load, sr) * (0.010 + 0.022 * self.load);
            l += b;
            r += b;
            l += self.noise.white() * 0.0025;
            r += self.noise.white() * 0.0025;
            // the receiver's band, and its amplifier's soft top
            let lo = [l, r].map(|x| x);
            let mut o = [0.0f32; 2];
            for ch in 0..2 {
                let low = self.hp[ch].low(lo[ch], 200.0, sr);
                let hi = lo[ch] - low;
                let top = self.lp2[ch].low(self.lp[ch].low(hi, 7_500.0, sr), 7_500.0, sr);
                o[ch] = voice::soft(top * 4.0);
            }
            let o = self.limit(o, dt);
            voice::put(frame, o[0], o[1]);
        }
    }
}
