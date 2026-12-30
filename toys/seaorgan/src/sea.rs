//! The sea that plays the organ. Swells come in across the Zadar Channel and meet the steps along their
//! seventy metres, a ferry's wake now and then sweeping the whole front; where the water rises against a
//! section it pushes the air in that section's five tubes up into the pipes (`organ.rs`), and where it
//! falls back it draws air in. A finger on the water raises a swell under the steps there and holds it
//! up; dragged along, the swell goes with it from section to section.
//!
//! Units: `x` along the front, 0..7, one a section (ten metres); `d` out to sea, 0 at the steps and 1 at
//! the bottom of the picture; the water's level against the steps in drawn levels (one about 35 cm).
//! What is invented: the swells' sizes and how often they come, the ground swell's period and places,
//! the tubes' thresholds and the push of a finger reaching the tubes at once.

use crate::organ::{PER, PIPES, SECTIONS};
use std::f64::consts::TAU;

/// A swell's crest: a line across the sea, `d = d0 + slope (x - xc) - v (t - born)`, felt along the
/// front as a rise and fall of the water as it reaches each place.
#[derive(Clone, Copy, Debug)]
pub struct Swell {
    pub xc: f64,
    /// half its length along the front (sections)
    pub w: f64,
    pub d0: f64,
    pub slope: f64,
    pub v: f64,
    pub amp: f64,
    pub born: f64,
    /// 0 the open sea's, 1 a ferry's wake, 2 a finger's
    pub kind: u8,
}

impl Swell {
    /// Half its length along the front now: a finger's spreads as it runs in.
    pub fn half(&self, t: f64) -> f64 {
        if self.kind == 2 {
            self.w + 1.6 * self.v * (t - self.born).max(0.0)
        } else {
            self.w
        }
    }
    /// How much its crest bows: its middle ahead of its ends, as a crest refracting in to the shore does
    /// (a finger's most, as a ring's arc spreading from where it touched). An open sea's swell is bent
    /// most far out, where it is still swinging round to meet the steps, and straightens as it comes in.
    pub fn bow(&self, t: f64) -> f64 {
        match self.kind {
            2 => 0.022,
            0 => 0.03 + 0.08 * (self.d0 - self.v * (t - self.born)).clamp(0.0, 1.0),
            _ => 0.03,
        }
    }
    /// How much the far parts of its crest lag behind the near (`d += bend · d²` out there): a long crest
    /// swinging round to meet the steps, steep out at sea and nearly along the shore as it arrives, not a
    /// straight ribbon across the water. Where it reaches the steps is unchanged.
    pub fn bend(&self) -> f64 {
        match self.kind {
            0 => 0.5,
            1 => 0.9,
            _ => 0.0,
        }
    }
    /// How far out its crest is at `x` (negative once it has reached the steps there).
    pub fn d(&self, x: f64, t: f64) -> f64 {
        let along = ((x - self.xc) / self.half(t).max(0.1)).min(1.5);
        let line = self.d0 + self.slope * (x - self.xc) - self.v * (t - self.born);
        line + self.bend() * line.max(0.0).powi(2) + self.bow(t) * along * along
    }
    /// How much it lifts the water at the steps at `x`, now.
    fn lift(&self, x: f64, t: f64) -> f64 {
        let tau = -self.d(x, t) / self.v;
        let w = self.half(t);
        let along = ((x - self.xc) / w).abs();
        let reach = if along > 1.0 {
            (-(along - 1.0) * 4.0).exp()
        } else {
            1.0
        };
        // a finger's swell spreads its water along the front as it widens
        let spread = if self.kind == 2 {
            (self.w / w).sqrt()
        } else {
            1.0
        };
        self.amp * reach * spread * bump(tau)
    }
    fn gone(&self, t: f64) -> bool {
        let far = self
            .d(0.0, t)
            .max(self.d(SECTIONS as f64, t))
            .max(self.d(self.xc, t) + self.bow(t) * 2.25);
        far < -6.0 * self.v
    }
}

/// The ground swell: the long, low swell that hardly stops on this coast, rising against each third of
/// the front in turn (a third of its period apart, so one third is always rising), each place wandering
/// slowly along its third, so the organ breathes on through a calm between the swells.
fn ground(x: f64, t: f64) -> f64 {
    let a = TAU * t / 37.0;
    let mut g = 0.0;
    for k in 0..3 {
        let c = 7.0 / 6.0 * (2 * k + 1) as f64
            + 0.8 * (a * (1.0 + 0.3 * k as f64) + 2.0 * k as f64).sin();
        let rise = (TAU * t / 4.8 + TAU * k as f64 / 3.0).sin();
        g += 0.5 * rise * (-((x - c) / 0.9).powi(2)).exp();
    }
    g
}

/// The rise and fall of the water at the steps as a crest arrives at `tau` = 0 (s).
fn bump(tau: f64) -> f64 {
    if tau < -0.3 {
        0.0
    } else if tau < 0.4 {
        let u = (tau + 0.3) / 0.7;
        u * u * (3.0 - 2.0 * u)
    } else {
        (-(tau - 0.4) / 1.1).exp()
    }
}

/// A finger on the water: where along the front, how hard (nearer the steps, harder), and the water it
/// holds up there.
#[derive(Clone, Copy, Debug)]
pub struct Push {
    pub id: u64,
    pub x: f64,
    pub d: f64,
    pub strength: f64,
    pub lift: f64,
    pub held: f64,
    pub down: bool,
    /// when it last sent a swell in to the steps (its `held`)
    sent: f64,
    /// seconds since it was let go
    pub gone: f64,
}

/// How fast a finger's swell runs in to the steps (picture heights a second), how often a held finger
/// sends one, and how long one is along the front (sections, each side).
const FINGER_V: f64 = 0.42;
const FINGER_EVERY: f64 = 1.1;
const FINGER_W: f64 = 0.55;

/// The rules, as switches.
pub const RULES: [&str; 3] = ["Swells come in", "Each section a chord", "Ferries pass"];

/// A ferry crossing the bottom of the picture, its wake behind it.
#[derive(Clone, Copy, Debug)]
pub struct Ferry {
    pub born: f64,
    /// +1 left to right
    pub dir: f64,
    pub waked: u32,
}

pub const FERRY_SECS: f64 = 11.0;

pub struct Sea {
    pub swells: Vec<Swell>,
    pub pushes: Vec<Push>,
    pub ferry: Option<Ferry>,
    next_swell: f64,
    next_ferry: f64,
    /// the water at each pipe's tube now and a frame ago, and its smoothed rate of rise (level/s)
    pub level: [f64; PIPES],
    flow: [f64; PIPES],
    /// the share of each pipe's push that is a finger's
    pub mine: [f64; PIPES],
    /// the wind each pipe gets (0..1.6; negative breathing in)
    pub wind: [f64; PIPES],
    /// slaps on each section this frame
    pub slaps: [f64; SECTIONS],
    rising: [bool; SECTIONS],
    pub on: [bool; 3],
    pub t: f64,
    /// the open sea's share, gliding to 0 when its switch is off
    calm: f64,
    seed: u64,
    /// a horn wanted this frame
    pub horn: bool,
}

/// Pipe `p`'s place along the front.
pub fn pipe_x(p: usize) -> f64 {
    (p / PER) as f64 + ((p % PER) as f64 + 0.5) / PER as f64
}

/// How much more a pipe's water must rise each second before it speaks: tubes reach different depths.
fn threshold(p: usize) -> f64 {
    0.16 + 0.05 * ((p * 7 + 3) % 5) as f64
}

impl Sea {
    pub fn new() -> Sea {
        let mut s = Sea {
            swells: Vec::with_capacity(32),
            pushes: Vec::with_capacity(12),
            ferry: None,
            next_swell: 4.5,
            next_ferry: 12.0,
            level: [0.0; PIPES],
            flow: [0.0; PIPES],
            mine: [0.0; PIPES],
            wind: [0.0; PIPES],
            slaps: [0.0; SECTIONS],
            rising: [false; SECTIONS],
            on: [true; 3],
            t: 0.0,
            calm: 1.0,
            seed: 0x5EA0_0261,
            horn: false,
        };
        // it opens as a ferry's wake reaches the steps, rolling along from the north-west end
        for k in 0..4 {
            s.swells.push(Swell {
                xc: 0.0,
                w: 9.0,
                d0: 0.05 + 0.23 * k as f64,
                slope: 0.05,
                v: 0.21,
                amp: 0.62 - 0.08 * k as f64,
                born: 0.0,
                kind: 1,
            });
        }
        // and the open sea's next swells already on their way
        for (d0, xc, amp) in [(0.75, 5.0, 0.5), (1.3, 2.0, 0.6)] {
            s.swells.push(Swell {
                xc,
                w: 3.5,
                d0,
                // (leaning as the wake does, so the opening isn't a hatching of crossed lines)
                slope: 0.03,
                v: 0.19,
                amp,
                born: 0.0,
                kind: 0,
            });
        }
        s
    }

    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The open sea's next swell, and a ferry when one is due.
    fn spawn(&mut self) {
        let t = self.t;
        if self.on[0] && t >= self.next_swell && self.swells.len() < 20 {
            let amp = 0.3 + 0.45 * self.rand();
            let slope = (self.rand() - 0.5) * 0.06;
            let xc = 7.0 * self.rand();
            let w = 2.5 + 4.0 * self.rand();
            let v = 0.24 + 0.08 * self.rand();
            self.swells.push(Swell {
                xc,
                w,
                d0: 1.05 + slope.abs() * 7.0,
                slope,
                v,
                amp,
                born: t,
                kind: 0,
            });
            // a set now and then: swells close together
            self.next_swell = t + if self.rand() < 0.3 {
                1.8
            } else {
                3.0 + 3.5 * self.rand()
            };
        }
        if !self.on[0] {
            self.next_swell = self.next_swell.max(t + 1.0);
        }
        if self.on[2] && self.ferry.is_none() && t >= self.next_ferry {
            let dir = if self.rand() < 0.5 { 1.0 } else { -1.0 };
            self.ferry = Some(Ferry {
                born: t,
                dir,
                waked: 0,
            });
            self.horn = self.rand() < 0.7;
            self.next_ferry = t + 30.0 + 20.0 * self.rand();
        }
        if let Some(mut f) = self.ferry {
            let age = t - f.born;
            // its wake: four crests leaving it as it passes, slanting back from its course
            while f.waked < 4 && age > 2.5 + 1.1 * f.waked as f64 {
                let k = f.waked;
                self.swells.push(Swell {
                    xc: if f.dir > 0.0 { 0.0 } else { 7.0 },
                    w: 9.0,
                    d0: 0.95,
                    slope: 0.05 * f.dir,
                    v: 0.2,
                    amp: 0.6 - 0.07 * k as f64,
                    born: t,
                    kind: 1,
                });
                f.waked += 1;
            }
            self.ferry = (age < FERRY_SECS).then_some(f);
        }
        if !self.on[2] {
            self.ferry = None;
            self.next_ferry = self.next_ferry.max(t + 8.0);
        }
    }

    /// A finger came down at `x` (sections) and `d` (out to sea).
    pub fn press(&mut self, id: u64, x: f64, d: f64) {
        if self.pushes.len() >= 10 {
            self.pushes.remove(0);
        }
        self.pushes.push(Push {
            id,
            x: x.clamp(0.0, SECTIONS as f64),
            d: d.clamp(0.0, 1.0),
            strength: strength(d),
            lift: 0.0,
            held: 0.0,
            down: true,
            sent: 0.0,
            gone: 0.0,
        });
        self.send(x, d, strength(d));
    }

    /// A swell raised where a finger is, running in to the steps: the water the finger pushed, seen
    /// travelling, which plays its flight again as it arrives.
    fn send(&mut self, x: f64, d: f64, k: f64) {
        if d < 0.06 {
            return;
        }
        if self.swells.len() >= 24 {
            self.swells.remove(0);
        }
        self.swells.push(Swell {
            xc: x.clamp(0.0, SECTIONS as f64),
            w: FINGER_W,
            d0: d.clamp(0.0, 1.0),
            slope: 0.0,
            v: FINGER_V,
            amp: 0.55 * k,
            born: self.t,
            kind: 2,
        });
    }

    pub fn drag(&mut self, id: u64, x: f64, d: f64) {
        if let Some(p) = self.pushes.iter_mut().find(|p| p.id == id && p.down) {
            p.x = x.clamp(0.0, SECTIONS as f64);
            p.d = d.clamp(0.0, 1.0);
            p.strength = strength(d);
        }
    }

    pub fn lift(&mut self, id: u64) {
        for p in self.pushes.iter_mut().filter(|p| p.id == id) {
            p.down = false;
        }
    }

    fn run_pushes(&mut self, dt: f64) {
        let mut sends = [(0.0, 0.0, 0.0); 10];
        let mut n = 0;
        for p in &mut self.pushes {
            if p.down {
                p.held += dt;
                if p.held - p.sent >= FINGER_EVERY && n < sends.len() {
                    p.sent = p.held;
                    sends[n] = (p.x, p.d, p.strength * 0.8);
                    n += 1;
                }
                // held, the water keeps rising and rocks in the tubes as a swell held against the steps
                // does: the chord holds on, breathing a little under a second apart
                let rock =
                    0.35 * (std::f64::consts::TAU * 0.85 * p.held).sin() * (p.held / 0.6).min(1.0);
                let want = p.strength * (1.0 + 0.8 * p.held.min(4.0) + rock);
                p.lift += (want - p.lift) * (dt / 0.16).min(1.0);
            } else {
                p.lift *= (-dt / 0.55).exp();
                p.gone += dt;
            }
        }
        // (kept a second after it is let go, for the ripple where it was)
        self.pushes
            .retain(|p| p.down || p.lift > 0.01 || p.gone < 1.0);
        for &(x, d, k) in &sends[..n] {
            self.send(x, d, k);
        }
    }

    /// The water at the steps at `x`: the sea's, and the fingers'.
    fn water(&self, x: f64) -> (f64, f64) {
        let t = self.t;
        let mut sea: f64 = self.swells.iter().map(|s| s.lift(x, t)).sum::<f64>() + ground(x, t);
        // and the chop: small waves slapping at each flight all the while, out of step with each other
        let s = x.floor().clamp(0.0, 6.0);
        sea += 0.11 * (TAU * 0.52 * t + 1.7 * s + 0.4 * x).sin()
            + 0.07 * (TAU * 0.83 * t + 2.9 * s).sin();
        let mine: f64 = self
            .pushes
            .iter()
            .map(|p| p.lift * (-((x - p.x) / 0.55).powi(2)).exp())
            .sum();
        (sea, mine)
    }

    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(1e-4, 0.1);
        self.t += dt;
        self.horn = false;
        self.spawn();
        let t = self.t;
        self.swells.retain(|s| !s.gone(t));
        self.run_pushes(dt);
        // a finger playing: the open sea's push ducks under it
        let playing = self.pushes.iter().map(|p| p.lift).sum::<f64>().min(1.0);
        let to = if self.on[0] { 1.0 } else { 0.0 };
        self.calm += (to - self.calm) * (dt / 2.5).min(1.0);
        let calm = self.calm;
        let k = (dt / 0.03).min(1.0);
        for p in 0..PIPES {
            let (sea, mine) = self.water(pipe_x(p));
            let now = sea * calm + mine;
            let rise = (now - self.level[p]) / dt;
            self.level[p] = now;
            self.flow[p] += (rise - self.flow[p]) * k;
            self.mine[p] = if now > 1e-3 {
                (mine / now).min(1.0)
            } else {
                0.0
            };
            let q = self.flow[p];
            let q0 = threshold(p);
            // under a finger's swell the open sea's own push on the other pipes ducks
            let duck = self.mine[p] + (1.0 - self.mine[p]) * (1.0 - 0.6 * playing);
            self.wind[p] = if q > q0 {
                1.45 * (1.0 - (-(q - q0) / 1.2).exp()) * duck
            } else if q < -q0 {
                -0.3 * (1.0 - (-(-q - q0) / 1.5).exp())
            } else {
                0.0
            };
            // the ground swell moves the water deep in the tubes, under the short swells' rise and
            // draw: where it is rising, the pipe breathes at least that much, so a calm is never silent
            let x = pipe_x(p);
            let g = (ground(x, t) - ground(x, t - dt)) / dt - 0.1;
            if g > 0.0 {
                let floor = 0.6 * (1.0 - (-g / 0.35).exp()) * calm * (1.0 - 0.5 * playing);
                self.wind[p] = self.wind[p].max(floor);
            }
        }
        for s in 0..SECTIONS {
            let q: f64 = (0..PER).map(|j| self.flow[s * PER + j]).sum::<f64>() / PER as f64;
            let up = q > 0.6;
            self.slaps[s] = if up && !self.rising[s] {
                (q / 3.0).min(1.0)
            } else {
                0.0
            };
            self.rising[s] = up && q > 0.3;
        }
    }

    /// The level against section `s` (its mean).
    pub fn section_level(&self, s: usize) -> f64 {
        (0..PER).map(|j| self.level[s * PER + j]).sum::<f64>() / PER as f64
    }

    /// How much is moving at all (0..1), for the wash.
    pub fn stir(&self) -> f64 {
        let lv: f64 = self.level.iter().map(|l| l.abs()).sum::<f64>() / PIPES as f64;
        (0.25 + lv).min(1.2) * if self.on[0] { 1.0 } else { 0.3 }
    }
}

/// A finger's push by how far out it is: nearest the steps, hardest.
pub fn strength(d: f64) -> f64 {
    1.0 - 0.45 * d.clamp(0.0, 1.0)
}

impl Default for Sea {
    fn default() -> Self {
        Sea::new()
    }
}
