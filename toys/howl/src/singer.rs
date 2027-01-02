//! A wolf of the place, howling by itself: in a chorus it comes in after a moment, howls a few seconds,
//! breathes, and howls again; its howls begin plain and bend more as the chorus goes on (Harrington 1989:
//! "Choruses began with simply-structured howls, which became increasingly modulated").

use crate::voice::Voice;

#[derive(Clone, Debug)]
pub struct Singer {
    seed: u32,
    /// its own note, about which it bends
    base: f32,
    /// the next howl's start and the current one's end (s); none while resting
    start: Option<f64>,
    end: f64,
    /// howls so far in this chorus (each bends more)
    howls: u32,
    /// howls it gives a chorus before it falls quiet
    most: u32,
    phase: f32,
    lone: bool,
    yip: bool,
}

impl Singer {
    pub fn new(seed: u32, base: f32) -> Singer {
        Singer {
            seed: crate::pack::mix(seed),
            base,
            start: None,
            end: 0.0,
            howls: 0,
            most: 3,
            phase: 0.0,
            lone: false,
            yip: false,
        }
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Its first howl at `t`.
    pub fn begin(&mut self, t: f64) {
        self.start = Some(t);
        self.howls = 0;
        self.most = 2 + (self.rand() * 2.5) as u32;
    }

    /// A lone wolf: long, low, plain howls with long breaths between.
    pub fn lone(&mut self) {
        self.lone = true;
        self.base = 0.12 + 0.2 * self.base;
    }

    /// A wolf of the pack across stirring before it answers: short, high yips and whines.
    pub fn yips(&mut self) {
        self.yip = true;
        self.base = 0.55 + 0.35 * self.base;
    }

    /// Moves its own note (keeping off another's, or onto the lead's).
    pub fn nudge(&mut self, d: f32) {
        if d.is_finite() {
            self.base = (self.base + d).clamp(0.0, 1.0);
        }
    }

    /// The chorus is over.
    pub fn rest(&mut self) {
        self.start = None;
        self.howls = 0;
    }

    /// Howls (or not) into `v` at time `t`; `chorus` says the pack is howling; `bends` the second rule.
    pub fn sing(&mut self, v: &mut Voice, t: f64, chorus: bool, bends: bool) {
        if !chorus {
            v.release();
            return;
        }
        if self.start.is_none() {
            let wait = 0.4 + 2.6 * self.rand() as f64;
            self.start = Some(t + wait);
            self.most = 2 + (self.rand() * 2.5) as u32;
        }
        let mut start = self.start.unwrap_or(t);
        if start > t + 2e6 {
            start = t;
            self.start = Some(t);
        }
        if v.on {
            if t >= self.end || t + 30.0 < self.end {
                v.release();
                let breath = if self.yip {
                    0.15 + 0.5 * self.rand() as f64
                } else {
                    (if self.lone { 2.5 } else { 0.7 }) + 2.2 * self.rand() as f64
                };
                self.start = Some(t + breath);
                self.howls += 1;
                let most = if self.yip { self.most + 3 } else { self.most };
                if self.howls >= most || (self.lone && self.howls >= 3) {
                    self.start = Some(t + 1e6);
                }
            } else {
                v.hold(self.note(v, t, bends));
            }
        } else if t >= start {
            let long = if self.yip {
                0.2 + 0.35 * self.rand() as f64
            } else {
                (if self.lone { 4.0 } else { 2.2 }) + 3.5 * self.rand() as f64
            };
            self.end = t + long;
            self.phase = self.rand() * std::f32::consts::TAU;
            if self.yip {
                // (each yip a little higher or lower than the last)
                self.base = (self.base + 0.2 * (self.rand() - 0.5)).clamp(0.45, 0.95);
            } else if !self.lone && self.rand() < 0.5 {
                // a new howl a little off the last, as a wolf moves about its own range
                self.base = (self.base + 0.12 * (self.rand() - 0.5)).clamp(0.08, 0.92);
            }
            v.hold(self.base);
        }
    }

    /// The note now: its own, bent by a slow wave and, later in the chorus, by breaks.
    fn note(&self, v: &Voice, t: f64, bends: bool) -> f32 {
        if !bends {
            return self.base;
        }
        let k = (0.3 + 0.35 * self.howls as f32).min(1.4);
        let s = v.since;
        let wave = 0.025 * k * (s * 2.3 + self.phase).sin() + 0.012 * k * (s * 7.1).sin();
        // a break: the howl steps up and down again
        let br = if !self.lone && self.howls >= 1 && (s * 0.9 + self.phase).sin() > 0.8 {
            0.05 * k
        } else {
            0.0
        };
        let _ = t;
        (self.base + wave + br).clamp(0.0, 1.0)
    }
}
