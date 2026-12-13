//! The toy's ear: every knock in the ice (a stone's touch, its scrape, a crack's running break, the ridge's
//! shove, the far ice talking to itself) is heard through the ice where you stand, spread by the ice's
//! dispersion (`wave`), and then through the air, slower, as a click or a bang. The camera's own noises
//! join it: the disc's soft tick at each exposure and the dark slide's clack at each change of plate. All of
//! it as off a tinfoil phonograph (`phono`).

use crate::phono::Phono;
use crate::wave::{Arrival, Source, Table};
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// What knocked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// a stone's touch on the ice
    Knock,
    /// a sliding stone's chatter
    Scrape,
    /// a stretch of a running crack
    Crack,
    /// the first break of a crack (heard through the air too, as a bang)
    Break,
    /// a jolt of the ridge
    Push,
    /// the ice straining under you
    Creak,
    /// the ice far off, out of sight
    Far,
}

/// A knock: how far from you it was (m), and how hard.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub x: f32,
    pub amp: f32,
    pub kind: Kind,
}

impl Hit {
    /// A knock at a place on the ice (x, y, z), heard by the camera at its foot.
    pub fn at(p: [f32; 3], amp: f32, kind: Kind) -> Hit {
        Hit {
            x: (p[0] * p[0] + p[2] * p[2]).sqrt().max(1.0),
            amp,
            kind,
        }
    }
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    disperse: bool,
    bare: bool,
    ticks: u32,
    slides: u32,
    throws: u32,
}

/// The toy's side: pass knocks and the camera's noises to the audio thread.
#[derive(Clone)]
pub struct Ears(Arc<Mutex<Shared>>);

impl Ears {
    pub fn new() -> Ears {
        Ears(Arc::new(Mutex::new(Shared {
            hits: Vec::with_capacity(INBOX),
            disperse: true,
            ..Default::default()
        })))
    }

    pub fn hear(&self, hits: &mut Vec<Hit>) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() + hits.len() <= INBOX {
                s.hits.append(hits);
            }
        }
        hits.clear();
    }

    pub fn disperse(&self, on: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.disperse = on;
        }
    }

    /// Leave out the tinfoil (for tuning: `examples/listen.rs`).
    pub fn bare(&self, on: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.bare = on;
        }
    }

    /// The disc's tick (an exposure), the dark slide (a new plate), a throw.
    pub fn tick(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.ticks += 1;
        }
    }
    pub fn slide(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.slides += 1;
        }
    }
    pub fn throw(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.throws += 1;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Ice {
            shared: self.0.clone(),
            table: Table::new(),
            arrivals: Vec::with_capacity(MOST),
            air: Vec::with_capacity(MOST_AIR),
            inbox: Vec::with_capacity(INBOX),
            // built here, not on the audio thread (its delay line is the one allocation)
            phono: Some(Phono::new(48_000.0)),
            bare: false,
            seed: 0x1ce_5eed,
            tick: 0.0,
            slide: 0.0,
            whoosh: 0.0,
            whoosh_f: [0.0; 2],
            gain: 0.0,
        })
    }
}

impl Default for Ears {
    fn default() -> Self {
        Ears::new()
    }
}

/// A sound through the air: when it arrives (s from now), how loud, and how deep (a click or a bang).
struct Air {
    wait: f32,
    amp: f32,
    deep: bool,
    u: f32,
    lp: f32,
    lp2: f32,
}

/// The most arrivals heard at once: the faintest give way.
const MOST: usize = 120;
/// The most sounds through the air at once.
const MOST_AIR: usize = 24;
/// The most knocks waiting for the audio thread; the two buffers are swapped, never freed or grown there.
const INBOX: usize = 512;

struct Ice {
    shared: Arc<Mutex<Shared>>,
    table: Table,
    arrivals: Vec<Arrival>,
    air: Vec<Air>,
    /// the knocks taken from the toy, swapped with its buffer so the audio thread never allocates
    inbox: Vec<Hit>,
    phono: Option<Phono>,
    bare: bool,
    seed: u32,
    tick: f32,
    slide: f32,
    whoosh: f32,
    whoosh_f: [f32; 2],
    gain: f32,
}

impl Ice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 8_388_608.0 - 1.0
    }

    fn take(&mut self) {
        let (disperse, ticks, slides, throws) = match self.shared.lock() {
            Ok(mut s) => {
                std::mem::swap(&mut s.hits, &mut self.inbox);
                let r = (s.disperse, s.ticks, s.slides, s.throws);
                s.ticks = 0;
                s.slides = 0;
                s.throws = 0;
                r
            }
            Err(_) => return,
        };
        if ticks > 0 {
            self.tick = 1.0;
        }
        if slides > 0 {
            self.slide = 1.0;
        }
        if throws > 0 {
            self.whoosh = 1.0;
        }
        for i in 0..self.inbox.len() {
            let h = self.inbox[i];
            self.start(h, disperse);
        }
        self.inbox.clear();
    }

    fn start(&mut self, h: Hit, disperse: bool) {
        let (src, amp) = match h.kind {
            Kind::Knock => (Source::Bright, h.amp),
            Kind::Scrape => (Source::Bright, h.amp),
            Kind::Crack | Kind::Break => (Source::Broad, h.amp),
            Kind::Push => (Source::Heavy, h.amp),
            Kind::Creak => (Source::Bright, h.amp * 0.5),
            Kind::Far => (Source::Broad, h.amp),
        };
        let air = match h.kind {
            Kind::Knock => Some((0.5 * h.amp / (1.0 + h.x / 6.0), false)),
            Kind::Break | Kind::Push => Some((0.5 * h.amp / (1.0 + h.x / 150.0), true)),
            _ => None,
        };
        if let Some((a, deep)) = air {
            if self.air.len() < MOST_AIR {
                self.air.push(Air {
                    wait: h.x / 343.0,
                    amp: a,
                    deep,
                    u: 0.0,
                    lp: 0.0,
                    lp2: 0.0,
                });
            }
        }
        let seed = self.seed.wrapping_add(h.x.to_bits());
        let a = Arrival::new(h.x, amp, src, disperse, seed);
        if self.arrivals.len() >= MOST {
            // the faintest gives way
            if let Some((i, _)) = self
                .arrivals
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.weight().total_cmp(&b.1.weight()))
            {
                if self.arrivals[i].weight() < a.weight() {
                    self.arrivals[i] = a;
                }
            }
        } else {
            self.arrivals.push(a);
        }
    }

    /// The air's sounds and the camera's, this sample.
    fn room(&mut self, dt: f32) -> f32 {
        let mut s = 0.0;
        let mut air = std::mem::take(&mut self.air);
        for a in air.iter_mut() {
            if a.wait > 0.0 {
                a.wait -= dt;
                continue;
            }
            a.u += dt;
            let n = self.noise();
            if a.deep {
                // a bang: the break's crack, then its roll, rumbling as it comes back off the ice
                a.lp += (n - a.lp) * 0.03;
                a.lp2 += (a.lp - a.lp2) * 0.03;
                let roll = 0.6 + 0.4 * (a.u * 23.0 + 3.0 * (a.u * 5.0).sin()).sin();
                s += a.amp
                    * (a.lp2 * 9.0 * roll * (-a.u / 0.3).exp() + n * 0.4 * (-a.u / 0.008).exp());
            } else {
                a.lp += (n - a.lp) * 0.5;
                s += a.amp * (n - a.lp) * (-a.u / 0.006).exp();
            }
        }
        air.retain(|a| a.u < 2.0);
        self.air = air;
        // the shutter disc's tick at each exposure, small
        if self.tick > 0.001 {
            let n = self.noise();
            s += n * self.tick * 0.006;
            self.tick *= 0.985;
        }
        // the dark slide: drawn out and pushed home, wood on brass
        if self.slide > 0.0 {
            let u = 1.0 - self.slide;
            let n = self.noise();
            let k = (-((u - 0.0) / 0.006)).exp() + 0.8 * (-((u - 0.09).abs() / 0.008)).exp();
            s += n * k * 0.5;
            self.slide = (self.slide - dt * 4.0).max(0.0);
        }
        // a throw: the arm's swing through the air
        if self.whoosh > 0.0 {
            let u = 1.0 - self.whoosh;
            let n = self.noise();
            let k = 0.05 + 0.3 * u;
            self.whoosh_f[0] += (n - self.whoosh_f[0]) * k;
            self.whoosh_f[1] += (self.whoosh_f[0] - self.whoosh_f[1]) * k;
            s += (self.whoosh_f[0] - self.whoosh_f[1]) * (u * std::f32::consts::PI).sin() * 0.5;
            self.whoosh = (self.whoosh - dt * 3.5).max(0.0);
        }
        s
    }
}

impl Ice {
    /// Built for 48 kHz in `synth()`; rebuilt only if the device runs at another rate.
    fn at_rate(&mut self, rate: f64) {
        if self.phono.as_ref().is_none_or(|p| p.rate() != rate as f32) {
            self.phono = Some(Phono::new(rate as f32));
        }
    }
}

impl Synth for Ice {
    fn prepare(&mut self, rate: f64) {
        self.at_rate(rate);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let bare = self.shared.lock().map(|s| s.bare).unwrap_or(false);
        self.bare = bare;
        // (told first by `prepare`, off the audio thread; here only if the rate moves mid-stream)
        self.at_rate(rate);
        let dt = 1.0 / rate as f32;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            self.gain = (self.gain + dt * 2.0).min(1.0);
            let mut s = 0.0;
            for a in self.arrivals.iter_mut() {
                s += a.next(&self.table, dt);
            }
            s += self.room(dt);
            let y = match self.phono.as_mut().filter(|_| !self.bare) {
                Some(p) => p.run(s),
                None => s,
            };
            let y = (y * 2.4 * self.gain).tanh() * 0.97;
            for c in frame.iter_mut() {
                *c = y;
            }
        }
        self.arrivals.retain(|a| !a.done);
    }
}
