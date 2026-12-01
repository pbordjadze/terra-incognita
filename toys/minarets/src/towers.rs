//! The two minarets as the engineers who measured them describe them (Hosseinzadeh & Hosseinzadeh, 15th
//! WCEE, Lisbon 2012: `SOURCES.md`): two near-twin pendulums on a shared roof. Each tower's top is one
//! degree of freedom, a damped oscillator of about 2 Hz with 5% of critical damping; the roof between them
//! (which gives 80% of the towers' sway by its own bending) couples them, so a tower shaken at its
//! resonance sets the other going too. The left tower is about 4% stiffer than the right, as measured, so
//! the far one answers with about a third of the sway, not all of it. Large sways soften the masonry (the
//! towers ring 5 to 10% faster free than forced), which detunes a hard-shaken tower from its twin.
//!
//! Units: metres, seconds, newtons. `x` is a tower top's sideways displacement in the façade's plane.

use std::f64::consts::TAU;

/// The effective mass of one tower at its top (kg): a 5 kN push at the top deflects it about 5 cm (the
/// paper's U-frame model), so k is about 1e5 N/m, and m = k / (2π·2 Hz)².
const MASS: f64 = 633.0;
/// The towers' mean natural frequency, free (Hz).
pub const F0: f64 = 2.1;
/// The left tower's free frequency is about 4% above the right's (tests 3 and 4).
const DETUNE: f64 = 0.04;
/// Detuned far apart, as if one tower were a different height (the switch "Twin towers" off).
const DETUNE_OFF: f64 = 0.3;
/// Damping, a fraction of critical: about 5% from the free-vibration decay.
const ZETA: f64 = 0.05;
/// What's left of it with the brick's damping switched off.
const ZETA_OFF: f64 = 0.004;
/// The roof's coupling, as a fraction of a tower's own stiffness: set so a tower driven at resonance
/// carries about 35% of its sway to the other (test 3).
const COUPLING: f64 = 0.045;
/// The caretaker's push (N): the paper assumes a person's harmonic force of about 50 kg.
const PUSH: f64 = 500.0;
/// Past this sway (m) the masonry softens and rubs: about the largest the tests measured.
const SOFT: f64 = 0.05;
/// The farthest a top leans (m) and the fastest it moves (m/s): the step holds them here, and a save
/// given back is held to the same.
pub const X_MAX: f64 = 0.16;
pub const V_MAX: f64 = 1.5;

/// The rules a switch turns off: the towers alike, the roof joining them, the brick's damping.
pub const RULES: [&str; 3] = ["Twin towers", "Roof joins them", "Brick damps it"];

#[derive(Clone, Copy, Default, Debug)]
pub struct Tower {
    /// top displacement (m) and velocity (m/s)
    pub x: f64,
    pub v: f64,
    /// the last acceleration (m/s²), for the bell
    pub a: f64,
    /// a slow measure of the sway's size (m), for the drawing and the sound
    pub amp: f64,
}

/// The caretaker: up in the left tower's lantern, shaking it in time for the visitors, then resting.
#[derive(Clone, Copy, Debug)]
pub struct Caretaker {
    /// seconds into his routine (a shake, then a rest)
    pub clock: f64,
    /// how hard he's pushing now (0..1) and which way (-1..1), for his drawing
    pub effort: f64,
    pub lean: f64,
    /// stepped back while a finger plays with the towers
    pub away: f64,
}

/// How long he shakes and rests (s).
const SHAKE: f64 = 9.0;
const REST: f64 = 5.0;

impl Caretaker {
    fn shaking(&self) -> bool {
        self.clock.rem_euclid(SHAKE + REST) < SHAKE
    }
}

/// The bell hung in the right tower's lantern: a pendulum on the tower's top, struck by its clapper when
/// it swings far enough.
#[derive(Clone, Copy, Default, Debug)]
pub struct Bell {
    pub angle: f64,
    pub spin: f64,
}
const BELL_LEN: f64 = 0.12;
const BELL_HIT: f64 = 0.16;

/// A sound the towers made in a step: a tower turning at the end of its swing (which, with how far), or
/// the bell's clapper striking (how hard).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Turn { tower: usize, amp: f64 },
    Bell { speed: f64 },
}

pub struct Towers {
    pub t: [Tower; 2],
    pub keeper: Caretaker,
    pub bell: Bell,
    /// the rules: twin towers, roof coupling, brick damping
    pub on: [bool; 3],
    /// a finger's pull on a tower: (tower, where the finger holds its top, m)
    pub hand: Option<(usize, f64)>,
    pub events: Vec<Event>,
}

impl Towers {
    pub fn new() -> Towers {
        Towers {
            t: [Tower::default(); 2],
            keeper: Caretaker {
                clock: 0.0,
                effort: 0.0,
                lean: 0.0,
                away: 0.0,
            },
            bell: Bell::default(),
            on: [true; 3],
            hand: None,
            events: Vec::new(),
        }
    }

    /// Each tower's natural angular frequency (rad/s) as the rules have it, softened by its own sway.
    fn omega(&self, i: usize) -> f64 {
        let d = if self.on[0] { DETUNE } else { DETUNE_OFF };
        let f = F0 * if i == 0 { 1.0 + d / 2.0 } else { 1.0 - d / 2.0 };
        let s = (self.t[i].x / SOFT).powi(2).min(4.0);
        TAU * f * (1.0 - 0.025 * s)
    }

    /// A tap's push on tower `i`: a short shove of momentum `dir` (−1 left, +1 right).
    pub fn shove(&mut self, i: usize, dir: f64) {
        let i = i.min(1);
        // about 2.5 cm of sway a shove: tapping in time with the swing builds it, out of time calms it
        self.t[i].v += dir.clamp(-1.0, 1.0) * 0.35;
        self.keeper.away = 6.0;
    }

    /// Runs the towers on by `dt` seconds, in small steps.
    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        let steps = (dt / 0.002).ceil().max(1.0) as usize;
        let h = dt / steps as f64;
        for _ in 0..steps {
            self.step(h);
        }
    }

    fn step(&mut self, h: f64) {
        let zeta = if self.on[2] { ZETA } else { ZETA_OFF };
        let w0 = TAU * F0;
        let kc = if self.on[1] { COUPLING * w0 * w0 } else { 0.0 };
        let force = self.keeper_force(h);
        let mut acc = [0.0; 2];
        for i in 0..2 {
            let w = self.omega(i);
            let (x, v) = (self.t[i].x, self.t[i].v);
            let other = self.t[1 - i].x;
            // the masonry rubs harder past the sway it was measured at, so nothing runs away
            let rub = 1.0 + 3.0 * ((x.abs() / SOFT) - 1.6).max(0.0).powi(2);
            let mut a = -w * w * x - 2.0 * zeta * rub * w * v - kc * (x - other);
            if i == 0 {
                a += force / MASS;
            }
            if let Some((j, at)) = self.hand {
                if j == i {
                    // a finger holding the top is stronger than any person: the top follows it closely
                    // (critically damped, about 40 ms behind), whatever the roof and the other tower do
                    let wh = 25.0;
                    a = wh * wh * (at - x) - 2.0 * wh * v;
                }
            }
            acc[i] = a;
        }
        for i in 0..2 {
            let before = self.t[i].v;
            self.t[i].a = acc[i];
            self.t[i].v += acc[i] * h;
            self.t[i].x += self.t[i].v * h;
            // keep anything wild finite: a storm of fingers never throws a tower off the roof
            if !self.t[i].x.is_finite() || !self.t[i].v.is_finite() {
                self.t[i] = Tower::default();
            }
            self.t[i].x = self.t[i].x.clamp(-X_MAX, X_MAX);
            self.t[i].v = self.t[i].v.clamp(-V_MAX, V_MAX);
            let amp = self.t[i].x.abs().max(self.t[i].v.abs() / self.omega(i));
            self.t[i].amp += (amp - self.t[i].amp) * (h * 3.0).min(1.0);
            // the end of a swing: the velocity changes sign
            if before * self.t[i].v < 0.0 && self.t[i].x.abs() > 0.004 {
                self.events.push(Event::Turn {
                    tower: i,
                    amp: self.t[i].x.abs(),
                });
            }
        }
        self.ring_bell(h);
    }

    /// The caretaker's push now (N): he feels the tower's sway and pushes with it, as a person does who
    /// wants it to go, so he finds its resonance by himself; a shake, then a rest.
    fn keeper_force(&mut self, h: f64) -> f64 {
        let k = &mut self.keeper;
        k.away = (k.away - h).max(0.0);
        if self.hand.is_some() {
            k.away = k.away.max(3.0);
        }
        if k.away > 0.0 {
            k.effort *= 1.0 - (h * 6.0).min(1.0);
            return 0.0;
        }
        k.clock += h;
        let s = k.clock.rem_euclid(SHAKE + REST);
        let want = if k.shaking() {
            ((s / 0.6).min(1.0)) * ((SHAKE - s) / 0.4).min(1.0)
        } else {
            0.0
        };
        k.effort += (want - k.effort) * (h * 8.0).min(1.0);
        let v = self.t[0].v;
        // a still tower: he starts it with a push; a moving one: he pushes the way it goes
        let dir = if v.abs() < 0.01 {
            (k.clock * TAU * F0).sin()
        } else {
            (v / 0.03).tanh()
        };
        k.lean += (dir * k.effort - k.lean) * (h * 25.0).min(1.0);
        PUSH * k.effort * dir
    }

    fn ring_bell(&mut self, h: f64) {
        let g = 9.81;
        let b = &mut self.bell;
        let a_top = self.t[1].a;
        let acc = -(g / BELL_LEN) * b.angle.sin() - a_top / BELL_LEN * b.angle.cos() - 1.2 * b.spin;
        b.spin += acc * h;
        b.angle += b.spin * h;
        if b.angle.abs() > BELL_HIT {
            // the clapper strikes the bell's lip and bounces
            let speed = b.spin.abs();
            b.angle = BELL_HIT.copysign(b.angle);
            b.spin = -b.spin * 0.45;
            if speed > 0.3 {
                self.events.push(Event::Bell { speed });
            }
        }
        if !b.angle.is_finite() || !b.spin.is_finite() {
            *b = Bell::default();
        }
    }

    /// Whether the caretaker is up there shaking now (for his drawing).
    pub fn keeper_shaking(&self) -> bool {
        self.keeper.away <= 0.0 && self.keeper.effort > 0.05
    }
}

impl Default for Towers {
    fn default() -> Self {
        Towers::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Driven at resonance, the far tower carries about a third of the shaken one's sway (the paper: 35%).
    #[test]
    fn a_third_crosses() {
        let mut t = Towers::new();
        t.run(0.0);
        let mut peak = [0.0f64; 2];
        for n in 0..(8.0 / 0.01) as usize {
            t.run(0.01);
            if n > 400 {
                peak[0] = peak[0].max(t.t[0].x.abs());
                peak[1] = peak[1].max(t.t[1].x.abs());
            }
        }
        let r = peak[1] / peak[0];
        assert!(
            peak[0] > 0.03 && peak[0] < 0.09,
            "shaken top {:.3} m",
            peak[0]
        );
        assert!(r > 0.2 && r < 0.5, "ratio {r:.2}");
    }
}
