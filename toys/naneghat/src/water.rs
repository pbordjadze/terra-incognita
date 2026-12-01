//! The water (SOURCES.md › The water). A stream on the plateau runs to the lip and goes over as lumps of
//! water a few centimetres across. Each lump feels gravity and the air's drag, quadratic in its speed
//! through the air and scaled so that, in still air, it falls at its terminal speed (Atlas et al.'s fit for
//! raindrops). A lump moving fast through the air tears apart once its Weber number passes about 12 (bag
//! breakup), into two of the same volume between them and a little mist, so the falling sheet is shredded
//! into drops and spray. A raindrop falls at 9 m/s at most, so an updraft faster than that carries every
//! drop up; when the gust slackens the big drops fall first and the mist last. What lands on the plateau
//! runs back into the stream. Monsoon rain falls through the whole view and is caught by the same air.

use crate::air::{self, Rng};

/// The most lumps and drops at once (the rest go on as fewer, heavier parcels).
pub const MAX_DROPS: usize = 1800;
pub const MAX_RAIN: usize = 220;
/// Seconds a parcel is followed before it is let go into the cloud (the drawing fades it out first).
pub const LIFE: f32 = 11.0;
/// Lumps bigger than this (m) tear into separate pieces we follow; smaller drops tearing are followed as
/// one parcel standing for twice as many drops of half the volume.
const SPLIT_APART: f32 = 0.011;
/// The view's extent (m) from the lip, beyond which water is gone (into the clouds below, or away).
pub const BELOW: f32 = -46.0;
pub const ABOVE: f32 = 46.0;
pub const LEFT: f32 = -22.0;
pub const RIGHT: f32 = 26.0;
/// The air's density and water's surface tension (SI), and the critical Weber number.
const RHO_AIR: f32 = 1.2;
const SIGMA: f32 = 0.072;
const WE_CRIT: f32 = 12.0;
/// Water's density over air's: how much slower a drop's breakup is than the air's crossing of it.
const DENSITY_RATIO_SQRT: f32 = 28.9;
const G: f32 = 9.81;

/// The rule a switch turns (lib.rs `switches`).
pub const RULE_BREAKUP: usize = 1;

/// Terminal speed (m/s) of a drop of diameter `d` metres. Atlas, Srivastava & Sekhon (1973),
/// 9.65 − 10.3·e^(−0.6·D) for D in mm, from 0.6 to about 6 mm; below, a straight line to zero (near Stokes'
/// law for drizzle and mist); above 6 mm (only with breakup switched off: no real drop is that big) a
/// lump falling as a whole, faster as it grows (drawn, not measured).
pub fn terminal(d: f32) -> f32 {
    let mm = d * 1000.0;
    if mm < 0.6 {
        (mm * 4.1).max(0.05)
    } else if mm <= 6.0 {
        9.65 - 10.3 * (-0.6 * mm).exp()
    } else {
        9.4 * (mm / 6.0).sqrt()
    }
}

#[derive(Clone, Copy)]
pub struct Drop {
    pub p: [f32; 2],
    pub v: [f32; 2],
    /// Diameter, m.
    pub d: f32,
    /// How many such drops this parcel stands for (when the count is full, a split doubles it).
    pub n: f32,
    pub age: f32,
    /// A number of its own, for the stand's hand.
    pub seed: u32,
}

pub struct Water {
    pub drops: Vec<Drop>,
    pub rain: Vec<Drop>,
    /// The stream's flow at the lip, in lumps a second, and the surge a tap adds (decaying).
    pub flow: f32,
    pub surge: f32,
    owed: f32,
    rain_owed: f32,
    pub breakup: bool,
    rng: Rng,
    /// Running counts the sound reads: splits, drops landed on the plateau, rain landed.
    pub splits: u32,
    pub landed: u32,
    pub patter: u32,
    /// Water that went up (crossed above the lip's height going up) and down (fell below the view).
    pub up: f32,
    pub down: f32,
}

impl Water {
    pub fn new(seed: u32) -> Water {
        Water {
            drops: Vec::with_capacity(MAX_DROPS),
            rain: Vec::with_capacity(MAX_RAIN),
            flow: 16.0,
            surge: 0.0,
            owed: 0.0,
            rain_owed: 0.0,
            breakup: true,
            rng: Rng(seed | 1),
            splits: 0,
            landed: 0,
            patter: 0,
            up: 0.0,
            down: 0.0,
        }
    }

    /// A tap: the stream comes over in a surge for a second or two.
    pub fn pour(&mut self) {
        self.surge = (self.surge + 150.0).min(260.0);
    }

    fn emit(&mut self, dt: f32) {
        self.surge *= (-dt / 1.6).exp();
        self.owed += (self.flow + self.surge) * dt;
        while self.owed >= 1.0 && self.drops.len() < MAX_DROPS {
            self.owed -= 1.0;
            let r = &mut self.rng;
            // over the lip from the channel, the lump's size a few centimetres
            let d = 0.018 + 0.02 * r.f();
            let p = [0.15 + 0.4 * r.f(), 0.05 + 0.35 * r.f()];
            let v = [-1.4 - 0.8 * r.f(), -0.3 * r.f()];
            let seed = r.u();
            self.drops.push(Drop {
                p,
                v,
                d,
                n: 1.0,
                age: 0.0,
                seed,
            });
        }
        self.owed = self.owed.min(4.0);
        // the rain: 1 to 3 mm drops from above the view, all across it
        self.rain_owed += 70.0 * dt;
        while self.rain_owed >= 1.0 && self.rain.len() < MAX_RAIN {
            self.rain_owed -= 1.0;
            let r = &mut self.rng;
            let d = 0.001 + 0.002 * r.f();
            let p = [
                LEFT - 6.0 + (RIGHT - LEFT + 6.0) * r.f(),
                ABOVE - 2.0 * r.f(),
            ];
            let seed = r.u();
            self.rain.push(Drop {
                p,
                v: [3.0, -terminal(d)],
                d,
                n: 1.0,
                age: 0.0,
                seed,
            });
        }
        self.rain_owed = self.rain_owed.min(4.0);
    }

    /// Tearing apart: a drop past the critical Weber number bursts like a bag, after its breakup time,
    /// into two of half the volume (or, crowded, one parcel standing for twice as many), with a puff of mist.
    fn tear(
        &mut self,
        q: &mut Drop,
        born: &mut Vec<Drop>,
        full: bool,
        dt: f32,
        gt: [f32; 2],
        updraft: bool,
    ) {
        let w = air::wind(q.p, gt[0], gt[1], updraft);
        let vr = ((w[0] - q.v[0]).powi(2) + (w[1] - q.v[1]).powi(2)).sqrt();
        let we = RHO_AIR * vr * vr * q.d / SIGMA;
        if we > WE_CRIT && q.d > 0.0004 {
            // the time it takes: ~ d/vr · sqrt(ρw/ρa), a few hundredths of a second for a lump
            let t_b = 1.5 * q.d / vr.max(0.5) * DENSITY_RATIO_SQRT;
            if self.rng.f() < dt / t_b.max(dt) {
                q.d *= 0.7937; // half the volume each
                self.splits += 1;
                let kick = 0.25 * vr.min(12.0);
                if q.d > SPLIT_APART && !full && self.drops.len() + born.len() < MAX_DROPS * 4 / 5 {
                    let mut c = *q;
                    c.v[0] += kick * self.rng.s();
                    c.v[1] += kick * self.rng.s();
                    c.seed = self.rng.u();
                    born.push(c);
                } else {
                    q.n *= 2.0;
                }
                // and a puff of mist off the bag's rim
                if q.d > 0.003
                    && self.rng.f() < 0.35
                    && self.drops.len() + born.len() < MAX_DROPS * 9 / 10
                {
                    let mut m = *q;
                    m.d = 0.00015 + 0.0003 * self.rng.f();
                    m.n = q.n * 40.0;
                    m.seed = self.rng.u();
                    born.push(m);
                }
            }
        }
    }

    /// One step of `dt` s in gust strength `g` at time `t`.
    pub fn step(&mut self, dt: f32, g: f32, t: f32, updraft: bool) {
        self.emit(dt);
        let mut born: Vec<Drop> = Vec::new();
        let full = self.drops.len() >= MAX_DROPS * 4 / 5;
        let mut i = 0;
        while i < self.drops.len() {
            let mut q = self.drops[i];
            move_drop(&mut q, dt, g, t, updraft);
            let was_low = self.drops[i].p[1] < 0.5;
            if was_low && q.p[1] >= 0.5 && q.v[1] > 0.0 && q.p[0] < 2.0 {
                self.up += q.n * q.d * q.d * q.d * 1e6;
            }
            if self.breakup {
                self.tear(&mut q, &mut born, full, dt, [g, t], updraft);
            }
            q.age += dt;
            let gone = q.p[1] < BELOW || q.p[1] > ABOVE || q.p[0] < LEFT || q.p[0] > RIGHT;
            if q.p[1] < BELOW {
                self.down += q.n * q.d * q.d * q.d * 1e6;
            }
            let landed = air::solid(q.p) && q.p[0] > 0.6;
            if landed {
                self.landed += 1;
            }
            if gone || landed || q.age > LIFE {
                self.drops.swap_remove(i);
                continue;
            }
            if air::solid(q.p) {
                // on the face: it runs down the rock
                let f = air::face(q.p[1]);
                q.p[0] = f - 0.05;
                q.v[0] = q.v[0].min(0.0) * 0.2;
            }
            self.drops[i] = q;
            i += 1;
        }
        self.drops.extend(born);
        self.rain_step(dt, g, t, updraft);
    }

    fn rain_step(&mut self, dt: f32, g: f32, t: f32, updraft: bool) {
        let mut i = 0;
        while i < self.rain.len() {
            let mut q = self.rain[i];
            move_drop(&mut q, dt, g, t, updraft);
            q.age += dt;
            let hit = air::solid(q.p);
            if hit {
                self.patter += 1;
            }
            let gone = q.p[1] < BELOW || q.p[0] > RIGHT + 4.0 || q.p[1] > ABOVE + 4.0;
            if hit || gone || q.age > 30.0 {
                self.rain.swap_remove(i);
                continue;
            }
            self.rain[i] = q;
            i += 1;
        }
    }

    /// The lumps' and drops' water above the lip's height, in drop-volume units: how much is flying up.
    pub fn aloft(&self) -> f32 {
        self.drops
            .iter()
            .filter(|q| q.p[1] > 0.5)
            .map(|q| q.n * q.d * q.d * q.d * 1e6)
            .sum()
    }
}

/// Gravity and quadratic drag toward the air's velocity, implicit in the drag so a mist drop's short time
/// constant stays stable.
fn move_drop(q: &mut Drop, dt: f32, g: f32, t: f32, updraft: bool) {
    let w = air::wind(q.p, g, t, updraft);
    let vt = terminal(q.d);
    let rel = [w[0] - q.v[0], w[1] - q.v[1]];
    let speed = (rel[0] * rel[0] + rel[1] * rel[1]).sqrt();
    // a = g·|vr|·vr / vt² : at terminal speed in still air drag balances gravity
    let k = G * speed / (vt * vt);
    let denom = 1.0 + dt * k;
    q.v[0] = (q.v[0] + dt * k * w[0]) / denom;
    q.v[1] = (q.v[1] + dt * (k * w[1] - G)) / denom;
    q.p[0] += q.v[0] * dt;
    q.p[1] += q.v[1] * dt;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_speeds() {
        assert!((terminal(0.003) - 8.06).abs() < 0.2);
        assert!(terminal(0.0058) < 9.7);
        assert!(terminal(0.0002) < 1.0);
    }

    fn run(seconds: f32, g: f32, updraft: bool, breakup: bool) -> Water {
        let mut w = Water::new(3);
        w.breakup = breakup;
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        while t < seconds {
            w.step(dt, g, t, updraft);
            t += dt;
        }
        w
    }

    #[test]
    fn the_wind_carries_it_up() {
        let w = run(12.0, 1.0, true, true);
        assert!(w.up > w.down, "up {} down {}", w.up, w.down);
        assert!(w.aloft() > 0.0);
    }

    #[test]
    fn without_the_updraft_it_falls() {
        let w = run(12.0, 1.0, false, true);
        assert!(w.down > w.up * 3.0, "up {} down {}", w.up, w.down);
    }

    #[test]
    fn whole_lumps_are_too_heavy() {
        let on = run(12.0, 1.0, true, true);
        let off = run(12.0, 1.0, true, false);
        assert!(off.down > on.down, "on {} off {}", on.down, off.down);
    }

    #[test]
    fn a_lull_lets_it_fall() {
        let w = run(12.0, 0.2, true, true);
        assert!(w.down > w.up, "up {} down {}", w.up, w.down);
    }
}
