//! The bridge and the crowd on it: Strogatz, Abrams, McRobie, Eckhardt and Ott's model of the Millennium
//! Bridge (Nature 438, 43–44, 2005; its Supplementary Information gives the equations and every number
//! used here). The centre span's lateral mode is one damped oscillator,
//!
//!   M X'' + B X' + K X = G Σ φᵢ sin Θᵢ,
//!
//! and each walker's sideways sway a phase oscillator that the deck's motion pulls toward it,
//!
//!   Θᵢ' = Ωᵢ + C Aᵢ sin(Ψᵢ − Θᵢ + α),
//!
//! with M, B, K, G, C, α, Ω₀ and the spread of walking rates as the paper gives them. Its critical crowd,
//! Nc = (4ζ/π) K / (G C P(Ω₀)), is about 150 walkers on the span. What is added (SOURCES.md says so): the
//! mode's shape along the span (the centre span's second lateral mode, which carried the 1 Hz sway, so the
//! two halves of the span swing opposite ways and each walker feels and drives it by φ(s)), the walkers
//! coming and going along the deck, and those who stop and hold the handrail when it sways too hard.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The paper's parameters (SI units).
pub const M: f64 = 1.13e5;
pub const B: f64 = 1.10e4;
pub const K: f64 = 4.73e6;
pub const G: f64 = 30.0;
pub const C: f64 = 16.0;
pub const ALPHA: f64 = FRAC_PI_2;
/// The mean walking (sideways) rate, rad/s (1.03 Hz), and the spread of the crowd's (0.1 Hz).
pub const OMEGA0: f64 = 6.47;
pub const SPREAD: f64 = 0.63;
/// The dampers' damping, as a multiple of the bare deck's B (invented: enough to put the critical crowd
/// out of reach; the paper's formula scales Nc with the damping).
pub const DAMPED: f64 = 27.0;

/// The centre span, m (Wikipedia: 81, 144 and 108 m, north to south).
pub const SPAN: f64 = 144.0;
/// Where walkers come on and go off: the south span behind the eye, and the north bank's steps.
pub const S_NEAR: f64 = -30.0;
pub const S_FAR: f64 = 225.0;
/// Half the deck's width, m (4 m wide).
pub const HALF_WIDTH: f64 = 2.0;

pub const MAX_WALKERS: usize = 760;
/// Walkers coming on each second from both ends when no one adds more (about 300 on the bridge).
pub const INFLOW: f64 = 2.15;

/// The model's time step (s).
pub const H: f64 = 1.0 / 240.0;

/// Local sway (m) at which a walker stops to keep his balance, and at which he goes on.
const STOP_AT: f64 = 0.075;
const GO_AT: f64 = 0.035;

/// The rules a switch turns off (`Toy::switches`).
pub const RULES: [&str; 3] = ["Fall into step", "Steps push sideways", "No dampers yet"];

#[derive(Clone, Copy, Debug)]
pub struct Walker {
    /// Along the bridge from the south pier, m.
    pub s: f64,
    /// Across the deck, m (negative is the west, the left as you look north).
    pub lane: f64,
    /// +1 northward, −1 southward.
    pub dir: f64,
    pub speed: f64,
    /// Own sideways rate (rad/s) and phase now.
    pub omega: f64,
    pub theta: f64,
    /// The phase's rate this moment (rad/s): own rate plus the deck's pull.
    pub rate: f64,
    /// Standing at the rail rather than walking.
    pub held: bool,
    /// A number of his own, for drawing him.
    pub seed: u32,
}

/// Something the sound hears this step: a footfall (whose phase rate gives its pitch, `near` 0..1).
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub rate: f64,
    pub pan: f64,
    pub near: f64,
}

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniform in [0, 1).
    pub fn f(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    pub fn normal(&mut self) -> f64 {
        let u = self.f().max(1e-12);
        let v = self.f();
        (-2.0 * u.ln()).sqrt() * (TAU * v).cos()
    }
}

/// The mode's shape at `s`: the centre span's second lateral mode, normalised so its mean square is one.
pub fn phi(s: f64) -> f64 {
    if (0.0..=SPAN).contains(&s) {
        std::f64::consts::SQRT_2 * (TAU * s / SPAN).sin()
    } else {
        0.0
    }
}

pub struct Crowd {
    pub x: f64,
    pub v: f64,
    pub walkers: Vec<Walker>,
    pub on: [bool; 3],
    /// The crowd's sideways push on the mode now (N), for the harmonograph's pen.
    pub force: f64,
    /// Walkers still to come on from the near end (a finger's), and the inflow's own carry.
    pub queued: f64,
    carry: f64,
    /// The footfalls since the sound last took them.
    pub steps: Vec<Step>,
    /// How many footfalls fell since the sound last took them (steps holds at most a sample of them).
    pub step_count: usize,
    pub rng: Rng,
    acc: f64,
}

impl Crowd {
    pub fn new(seed: u64) -> Crowd {
        let mut c = Crowd {
            x: 0.0,
            v: 0.0,
            walkers: Vec::with_capacity(MAX_WALKERS),
            on: [true; 3],
            force: 0.0,
            queued: 0.0,
            carry: 0.0,
            steps: Vec::with_capacity(64),
            step_count: 0,
            rng: Rng::new(seed),
            acc: 0.0,
        };
        c.populate(620, 0.010, 0.0);
        c
    }

    /// Fills the bridge afresh with `n` walkers along its length and the deck swaying by `amp` (m), the
    /// share `locked` of those on the span already near the phase that pumps it.
    pub fn populate(&mut self, n: usize, amp: f64, locked: f64) {
        self.walkers.clear();
        self.x = 0.0;
        self.v = amp * OMEGA0;
        for _ in 0..n.min(MAX_WALKERS) {
            let s = self.rng.range(S_NEAR, S_FAR);
            let dir = if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
            let mut w = self.walker(s, dir);
            // the deck's phase is 0 now (X = 0, moving +): a walker pumping it has sin Θ ∝ φ·velocity
            if phi(s).abs() > 0.3 && self.rng.f() < locked {
                let base = if phi(s) > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
                w.theta = base + self.rng.normal() * 0.6;
            }
            self.walkers.push(w);
        }
    }

    fn walker(&mut self, s: f64, dir: f64) -> Walker {
        let omega = (OMEGA0 + SPREAD * self.rng.normal())
            .clamp(OMEGA0 - 3.0 * SPREAD, OMEGA0 + 3.0 * SPREAD);
        Walker {
            s,
            lane: self.rng.range(-HALF_WIDTH + 0.35, HALF_WIDTH - 0.35),
            dir,
            speed: self.rng.range(1.15, 1.5),
            omega,
            theta: self.rng.range(0.0, TAU),
            rate: omega,
            held: false,
            seed: self.rng.next_u64() as u32,
        }
    }

    /// The deck's sway amplitude (m) at the mode's peak.
    pub fn amplitude(&self) -> f64 {
        (self.x * self.x + (self.v / OMEGA0).powi(2)).sqrt()
    }

    /// The deck's sideways displacement at `s` now (m).
    pub fn deck(&self, s: f64) -> f64 {
        self.x * phi(s)
    }

    /// How many walkers are on the centre span, and how many of them walk.
    pub fn on_span(&self) -> (usize, usize) {
        let on = self.walkers.iter().filter(|w| (0.0..=SPAN).contains(&w.s));
        let (mut all, mut walking) = (0, 0);
        for w in on {
            all += 1;
            walking += usize::from(!w.held);
        }
        (all, walking)
    }

    /// How in step the walking crowd on the span is with the deck: the order parameter |⟨e^{iΘ}φ⟩|, 0..1.
    pub fn order(&self) -> f64 {
        let (mut re, mut im, mut n) = (0.0, 0.0, 0.0);
        for w in self.walkers.iter().filter(|w| !w.held) {
            let p = phi(w.s);
            if p.abs() > 0.3 {
                let sgn = p.signum();
                re += sgn * w.theta.cos();
                im += sgn * w.theta.sin();
                n += 1.0;
            }
        }
        if n < 1.0 {
            0.0
        } else {
            (re * re + im * im).sqrt() / n
        }
    }

    /// Walkers a finger sends on at the near end.
    pub fn add(&mut self, n: f64) {
        self.queued = (self.queued + n).min(MAX_WALKERS as f64);
    }

    /// Runs the model for `dt` seconds; `pen` is given the crowd's push and the deck's sway every step
    /// (the harmonograph's two pendulums).
    pub fn run(&mut self, dt: f64, pen: &mut impl FnMut(f64, f64)) {
        let dt = dt.clamp(0.0, 0.25);
        self.acc = (self.acc + dt).min(0.25);
        // walkers coming on: the day's crowd from both ends, and a finger's at the near end
        self.carry += INFLOW * dt;
        while self.carry >= 1.0 {
            self.carry -= 1.0;
            let north = self.rng.f() < 0.55;
            self.come_on(north);
        }
        let burst = (self.queued * dt * 4.0).max(if self.queued > 0.0 { 8.0 * dt } else { 0.0 });
        let mut take = burst.min(self.queued);
        self.queued -= take;
        while take > 0.0 {
            if take >= 1.0 || self.rng.f() < take {
                self.come_on(true);
            }
            take -= 1.0;
        }
        while self.acc >= H {
            self.acc -= H;
            self.step(H);
            pen(self.x, self.force);
        }
        let (lo, hi) = (S_NEAR - 1.0, S_FAR + 1.0);
        self.walkers.retain(|w| w.s >= lo && w.s <= hi);
    }

    fn come_on(&mut self, north: bool) {
        if self.walkers.len() >= MAX_WALKERS {
            return;
        }
        let (s, dir) = if north {
            (S_NEAR + self.rng.range(0.0, 1.5), 1.0)
        } else {
            (S_FAR - self.rng.range(0.0, 1.5), -1.0)
        };
        let w = self.walker(s, dir);
        self.walkers.push(w);
    }

    fn step(&mut self, h: f64) {
        let couple = if self.on[0] { C } else { 0.0 };
        let push = if self.on[1] { G } else { 0.0 };
        let b = if self.on[2] { B } else { B * DAMPED };
        let (x, v) = (self.x, self.v);
        let amp = self.amplitude();
        let mut force = 0.0;
        let mut rng = Rng::new(self.rng.next_u64());
        let few = self.walkers.len() < 120;
        for (i, w) in self.walkers.iter_mut().enumerate() {
            let p = phi(w.s);
            // the deck under him: X sin Ψ with A cos Ψ = X'/Ω₀; the pull C·A·sin(Ψ − Θ + α) with α = π/2
            // is C·(X'/Ω₀·cos Θ + X·sin Θ), each scaled by the mode's shape where he stands
            let local = amp * p.abs();
            if w.held {
                if local < GO_AT && rng.f() < 0.5 * h {
                    w.held = false;
                }
            } else if local > STOP_AT && rng.f() < 3.0 * h {
                w.held = true;
            }
            let pull = couple * p * (v / OMEGA0 * w.theta.cos() + x * w.theta.sin());
            w.rate = w.omega + pull;
            if !w.held {
                let before = (w.theta / PI).floor();
                w.theta += w.rate * h;
                if (w.theta / PI).floor() != before {
                    self.step_count += 1;
                    // a sample of the footfalls for the sound: all of them while few, fewer as they crowd
                    if self.steps.len() < 48 && (i % 3 == 0 || few) {
                        self.steps.push(Step {
                            rate: w.rate,
                            pan: (w.lane / HALF_WIDTH * 0.6).clamp(-1.0, 1.0),
                            near: (1.0 - (w.s - S_NEAR) / (S_FAR - S_NEAR)).clamp(0.0, 1.0),
                        });
                    }
                }
                if w.theta > 64.0 * TAU {
                    w.theta -= 64.0 * TAU;
                }
                w.s += w.dir * w.speed * h;
                force += push * p * w.theta.sin();
            }
        }
        self.force = force;
        let a = (force - b * v - K * x) / M;
        self.v += a * h;
        self.x += self.v * h;
        // a sway past anything the bridge ever did is clamped (a storm of fingers can't blow it up)
        self.x = self.x.clamp(-0.4, 0.4);
        self.v = self.v.clamp(-0.4 * OMEGA0, 0.4 * OMEGA0);
    }
}

/// The model's critical crowd on the span (Nc = (4ζ/π) K / (G C P(Ω₀)), the paper's Supplementary
/// Information): about 150 walkers.
pub fn critical() -> f64 {
    let p0 = 1.0 / (SPREAD * TAU.sqrt());
    let zeta = B / (2.0 * (K * M).sqrt());
    4.0 * zeta / PI * K / (G * C * p0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_crowd_is_about_150() {
        let n = critical();
        assert!((140.0..160.0).contains(&n), "Nc = {n}");
    }

    /// A crowd held on the span: (walkers, seconds) to the sway at the end (m).
    fn sway_after(n: usize, secs: f64, dampers: bool) -> f64 {
        let mut c = Crowd::new(5);
        c.on[2] = !dampers;
        c.walkers.clear();
        c.x = 0.0;
        c.v = 0.005 * OMEGA0;
        for i in 0..n {
            let mut w = c.walker(SPAN * (i as f64 + 0.5) / n as f64, 1.0);
            w.speed = 0.0;
            c.walkers.push(w);
        }
        let mut t = 0.0;
        while t < secs {
            c.carry = 0.0;
            c.run(0.05, &mut |_, _| {});
            t += 0.05;
        }
        c.amplitude()
    }

    #[test]
    fn few_walkers_let_it_settle_and_many_set_it_going() {
        let few = sway_after(80, 120.0, false);
        let many = sway_after(300, 120.0, false);
        let damped = sway_after(300, 120.0, true);
        // out of step, 80 walkers still jostle the deck a few millimetres; it is the growth that stops
        assert!(few < 0.006, "80 walkers: {few}");
        assert!(many > 0.03, "300 walkers: {many}");
        assert!(damped < 0.006, "300 walkers with the dampers: {damped}");
    }
}
