//! The stream under the boat: still, black, a mirror of the ceiling, until something rings it. Each ring (a drip,
//! an oar, a midge leaving the water, the hull as the boat rocks) spreads at the speed of short ripples and
//! tilts the mirror as it passes, so the reflected lights break and wander.
//!
//! The same rings are drawn the way Belson drew moving fringes for Vortex: by an interference projector, two
//! (or more) plates of concentric clear and dark rings laid over one another, whose overlap makes the moiré.
//! Here every ring source is one such plate, centred where it was struck and turning outward as it spreads,
//! and the reflection is seen through all of them at once (`dome.wgsl` multiplies their transmissions;
//! `transmission` below is the same sum for the CPU). Two rings at once (bow and stern) make the fringes.

use crate::cave::V3;

/// How many rings the water carries at once (the uniform's length in dome.wgsl).
pub const RINGS: usize = 12;
/// Short ripples on still water run at about this speed (m/s; capillary-gravity waves of a few cm).
pub const SPEED: f32 = 0.32;
/// A ring's own wavelength, metres.
pub const WAVELENGTH: f32 = 0.09;
/// A ring lasts about this long (s) before the water is still again.
pub const LIFE: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ring {
    /// where it was struck, on the water (x, z)
    pub at: [f32; 2],
    /// when (the toy's seconds)
    pub t0: f32,
    /// how hard, 0..1
    pub amp: f32,
}

#[derive(Default)]
pub struct Water {
    pub rings: Vec<Ring>,
}

impl Water {
    /// Strikes the water at (x, z).
    pub fn strike(&mut self, at: [f32; 2], amp: f32, t: f32) {
        if !(at[0].is_finite() && at[1].is_finite() && amp.is_finite()) {
            return;
        }
        if self.rings.len() >= RINGS {
            // the weakest left goes
            if let Some((i, _)) = self
                .rings
                .iter()
                .enumerate()
                .min_by(|a, b| strength(a.1, t).total_cmp(&strength(b.1, t)))
            {
                self.rings.swap_remove(i);
            }
        }
        self.rings.push(Ring {
            at,
            t0: t,
            amp: amp.clamp(0.0, 1.0),
        });
    }

    pub fn step(&mut self, t: f32) {
        self.rings.retain(|r| t - r.t0 < LIFE && t >= r.t0 - 1.0);
    }

    /// The water's slope at (x, z): how far the mirror is tilted (dh/dx, dh/dz).
    pub fn slope(&self, x: f32, z: f32, t: f32) -> [f32; 2] {
        let mut s = [0.0f32; 2];
        for r in &self.rings {
            let (dx, dz) = (x - r.at[0], z - r.at[1]);
            let d = (dx * dx + dz * dz).sqrt().max(1e-3);
            let (front, e) = envelope(r, d, t);
            if e <= 0.0 {
                continue;
            }
            let k = std::f32::consts::TAU / WAVELENGTH;
            let g = e * (k * (d - front)).cos() * 0.05;
            s[0] += g * dx / d;
            s[1] += g * dz / d;
        }
        s
    }
}

fn strength(r: &Ring, t: f32) -> f32 {
    r.amp * (1.0 - (t - r.t0) / LIFE)
}

/// Where a ring's front is at `t` and how strong it is at distance `d` from its centre: a band behind the front
/// that widens and weakens as it spreads.
pub fn envelope(r: &Ring, d: f32, t: f32) -> (f32, f32) {
    let age = t - r.t0;
    if age <= 0.0 {
        return (0.0, 0.0);
    }
    let front = age * SPEED;
    let width = 0.12 + age * 0.12;
    let behind = front - d;
    if behind < 0.0 || behind > width {
        return (front, 0.0);
    }
    let u = behind / width;
    let e = r.amp * (u * (1.0 - u) * 4.0) * (-age / (LIFE * 0.4)).exp() / (1.0 + d * 3.0);
    (front, e)
}

/// How much of the reflection gets through the interference plates at a point on the water (0..1).
pub fn transmission(rings: &[Ring], p: V3, t: f32) -> f32 {
    let mut tr = 1.0;
    for r in rings {
        let (dx, dz) = (p[0] - r.at[0], p[2] - r.at[1]);
        let d = (dx * dx + dz * dz).sqrt();
        let (front, e) = envelope(r, d, t);
        if e <= 0.0 {
            continue;
        }
        let k = std::f32::consts::TAU / WAVELENGTH;
        let clear = ((k * (d - front)).sin() * 3.0).clamp(-1.0, 1.0) * 0.5 + 0.5;
        tr *= 1.0 - (e * 6.0).min(0.9) * (1.0 - clear);
    }
    tr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_spreads_then_stills() {
        let mut w = Water::default();
        w.strike([0.0, 2.0], 1.0, 0.0);
        let s1 = w.slope(0.3, 2.0, 1.0);
        assert!(s1[0].abs() > 0.0);
        assert_eq!(w.slope(2.0, 2.0, 1.0), [0.0, 0.0]);
        w.step(LIFE + 0.1);
        assert!(w.rings.is_empty());
    }

    #[test]
    fn rings_are_bounded_and_finite() {
        let mut w = Water::default();
        for i in 0..100 {
            w.strike([i as f32, f32::NAN], 1.0, i as f32 * 0.01);
            w.strike([i as f32 * 0.1, 1.0], 1.0, i as f32 * 0.01);
        }
        assert!(w.rings.len() <= RINGS);
        let s = w.slope(0.5, 1.0, 1.0);
        assert!(s[0].is_finite() && s[1].is_finite());
    }
}
