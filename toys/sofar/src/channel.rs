//! The deep sound channel: how fast sound goes at each depth off Bermuda, the rays a whale's call follows
//! from near the surface, and how loud it still is at each range.
//!
//! Sound slows as the water cools with depth and speeds up as the pressure grows, so its speed has a
//! least value near a kilometre down (DOSITS). Every ray bends toward slower water, so a ray leaving the
//! whale downward curves back up under the axis and returns to the surface 50 to 60 km on (a convergence
//! zone), again and again: the sound is held. With the cooling switched off the speed only grows with
//! depth and every ray bends up into the surface's bounces; with the pressure off it only falls with
//! depth and every ray dives into the floor, where most of it is lost.
//!
//! The profile is a smooth fit, not a measured cast: the water's temperature falls from 20 °C at the
//! surface toward the deep's 2 °C over an e-fold of 0.8 km, worth 4 m/s a degree, and the pressure adds
//! 17 m/s a kilometre (the adiabatic gradient's size), putting the axis at 1.3 km with 1,491 m/s.

/// The whale's depth as it calls (km): fin whales travel and call near the surface.
pub const SOURCE_KM: f64 = 0.05;
/// The floor the rays meet (km): the abyssal plain round Bermuda.
pub const FLOOR_KM: f64 = 5.2;
/// The field's extent (km): range and depth.
pub const RANGE_KM: f64 = 3000.0;
pub const DEPTH_KM: f64 = 6.0;
/// The field's bins: across (range) and down (depth).
pub const RW: usize = 2048;
pub const RH: usize = 256;
/// The rays traced, from -LAUNCH to +LAUNCH degrees about the horizontal.
const RAYS: usize = 30;
const LAUNCH: f64 = 14.0;
/// The step along the range (km).
const STEP: f64 = 0.5;
/// What a bounce keeps of a ray's power: the surface's, the floor's (at 20 Hz the sea surface loses
/// little; the sediment takes more).
const SURFACE_KEEPS: f64 = 0.88;
const FLOOR_KEEPS: f64 = 0.35;

/// Which of the two effects shape the speed (the toy's first two switches).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Water {
    pub cold: bool,
    pub pressure: bool,
}

impl Water {
    pub const ALL: Water = Water {
        cold: true,
        pressure: true,
    };

    /// The four kinds, as an index (for the fields made ahead).
    pub fn index(self) -> usize {
        self.cold as usize + 2 * self.pressure as usize
    }

    pub fn of(i: usize) -> Water {
        Water {
            cold: i & 1 != 0,
            pressure: i & 2 != 0,
        }
    }

    /// The speed of sound (m/s) at `z` km down.
    pub fn speed(self, z: f64) -> f64 {
        let warm = if self.cold {
            72.0 * (-z / 0.8).exp()
        } else {
            72.0 * (-SOURCE_KM / 0.8).exp()
        };
        let press = if self.pressure { 17.0 * z } else { 0.0 };
        1452.0 + warm + press
    }

    /// The speed's gradient (m/s a km) at `z` km down.
    pub fn gradient(self, z: f64) -> f64 {
        let warm = if self.cold {
            -90.0 * (-z / 0.8).exp()
        } else {
            0.0
        };
        let press = if self.pressure { 17.0 } else { 0.0 };
        warm + press
    }
}

/// The rays of a call from `SOURCE_KM`, laid into bins of range and depth, and the call's level near the
/// surface at each range.
pub struct Field {
    /// RW x RH, the rays' power in each bin as 0..255 for the shader (a soft log scale).
    pub cells: Vec<u8>,
    /// RW: the received level near the surface (dB re 1 µPa) at each range bin, smoothed over a
    /// convergence zone or so, for a call of `SOURCE_DB`.
    pub level: Vec<f32>,
}

/// A fin whale's 20 Hz pulse at the source (dB re 1 µPa at 1 m): Watkins et al. (1987), up to 186.
pub const SOURCE_DB: f64 = 186.0;

/// A field being traced a few rays at a time, then shaded a few rows at a time (each slice of
/// `Toy::warm` a few milliseconds).
pub struct Tracing {
    water: Water,
    power: Vec<f32>,
    top: Vec<f64>,
    next: usize,
    cells: Vec<u8>,
    row: usize,
    hi: f32,
}

/// Rows shaded a slice.
const ROWS: usize = 32;

impl Tracing {
    pub fn new(water: Water) -> Tracing {
        Tracing {
            water,
            power: vec![0f32; RW * RH],
            top: vec![0f64; RW],
            next: 0,
            cells: Vec::new(),
            row: 0,
            hi: 0.0,
        }
    }

    /// Traces up to `n` more rays (or shades some rows); the field once all is done.
    pub fn step(&mut self, n: usize) -> Option<Field> {
        if self.next < RAYS {
            let end = (self.next + n).min(RAYS);
            for k in self.next..end {
                ray(self.water, k, &mut self.power, &mut self.top);
            }
            self.next = end;
            if self.next >= RAYS {
                self.hi = brightest(&self.power);
                self.cells = vec![0u8; RW * RH];
            }
            return None;
        }
        if self.row < RH {
            let end = (self.row + ROWS).min(RH);
            for j in self.row..end {
                shade_row(
                    &self.power,
                    self.hi,
                    j,
                    &mut self.cells[j * RW..(j + 1) * RW],
                );
            }
            self.row = end;
            return None;
        }
        Some(Field {
            cells: std::mem::take(&mut self.cells),
            level: levels(&self.top, RANGE_KM / RW as f64),
        })
    }
}

/// Ray `k` of the fan, laid into the bins.
fn ray(water: Water, k: usize, power: &mut [f32], top: &mut [f64]) {
    let dz = DEPTH_KM / RH as f64;
    let dr = RANGE_KM / RW as f64;
    let a = (-LAUNCH + 2.0 * LAUNCH * k as f64 / (RAYS - 1) as f64).to_radians();
    // each ray stands for its share of the launched power (a fan, cos-weighted)
    let mut amp = a.cos() / RAYS as f64;
    let (mut z, mut th, mut r) = (SOURCE_KM, a, 0.0f64);
    while r < RANGE_KM && amp > 1e-5 {
        let (z_was, r_was) = (z, r);
        let c = water.speed(z);
        th -= water.gradient(z) / c * STEP;
        th = th.clamp(-1.2, 1.2);
        z += th.tan() * STEP;
        if z < 0.0 {
            z = -z;
            th = -th;
            amp *= SURFACE_KEEPS;
        }
        if z > FLOOR_KM {
            z = 2.0 * FLOOR_KM - z;
            th = -th;
            amp *= FLOOR_KEEPS;
        }
        r += STEP;
        // laid along the step, a bin of depth at a time, so a steep ray is a line and not dashes
        let n = (((z - z_was).abs() / dz).ceil() as usize).clamp(1, 64);
        for k in 1..=n {
            let f = k as f64 / n as f64;
            let (rk, zk) = (r_was + (r - r_was) * f, z_was + (z - z_was) * f);
            let i = ((rk / dr) as usize).min(RW - 1);
            let j = ((zk.max(0.0) / dz) as usize).min(RH - 1);
            power[j * RW + i] += (amp / n as f64) as f32;
        }
        if z < 0.3 {
            top[((r / dr) as usize).min(RW - 1)] += amp;
        }
    }
}

impl Field {
    pub fn trace(water: Water) -> Field {
        let mut t = Tracing::new(water);
        loop {
            if let Some(f) = t.step(RAYS) {
                return f;
            }
        }
    }

    /// The level (dB) near the surface at `km` from the caller.
    pub fn level_at(&self, km: f64) -> f64 {
        if !km.is_finite() {
            return 0.0;
        }
        let i = ((km.max(0.0) / RANGE_KM) * RW as f64) as usize;
        self.level.get(i).copied().unwrap_or(0.0) as f64
    }

    /// How far a call is still heard over a noise of `noise` dB (with the detection's margin).
    pub fn reach(&self, noise: f64) -> f64 {
        let dr = RANGE_KM / RW as f64;
        let mut last = 0.0;
        for (i, l) in self.level.iter().enumerate() {
            if *l as f64 > noise {
                last = (i as f64 + 1.0) * dr;
            }
        }
        last
    }
}

/// The brightest bin, past the bins by the source.
fn brightest(power: &[f32]) -> f32 {
    let mut hi = 1e-9f32;
    for j in 0..RH {
        for p in &power[j * RW + 40..(j + 1) * RW] {
            hi = hi.max(*p);
        }
    }
    hi
}

/// Row `j` of the bins' power as the shader's bytes: a little softened along the range (a ray is a
/// thread of light, not the bins it stepped through), on a log scale from a thousandth of the brightest.
fn shade_row(power: &[f32], hi: f32, j: usize, out: &mut [u8]) {
    let row = &power[j * RW..(j + 1) * RW];
    for i in 0..RW {
        let a = row[i.saturating_sub(1)];
        let c = row[(i + 1).min(RW - 1)];
        let p = 0.25 * a + 0.5 * row[i] + 0.25 * c;
        out[i] = if p <= 0.0 {
            0
        } else {
            let v = 1.0 + (p / hi).log10() / 3.0;
            (v.clamp(0.0, 1.0) * 255.0).round() as u8
        };
    }
}

/// The level near the surface from the rays there: cylindrical spreading past the first kilometre (the
/// channel holds the sound in its depth), the rays' share of the power in the top 300 m against an even
/// spread over the duct, smoothed over 120 km so a convergence zone's gaps don't flicker the game.
fn levels(top: &[f64], dr: f64) -> Vec<f32> {
    let n = top.len();
    let half = (60.0 / dr) as usize;
    let mut out = vec![0f32; n];
    // per bin, the share of power a ray leaves near the surface in it, against an even share over 5 km
    let even = 0.3 / FLOOR_KM * (dr / STEP);
    let mut sum: f64 = top[..half.min(n)].iter().sum();
    for i in 0..n {
        if i + half < n {
            sum += top[i + half];
        }
        if i > half {
            sum -= top[i - half - 1];
        }
        let lo = i.saturating_sub(half);
        let hi = (i + half).min(n - 1);
        let mean = sum.max(0.0) / (hi - lo + 1) as f64;
        let r = ((i as f64 + 0.5) * dr).max(1.0);
        let gain = 10.0 * (mean / even + 1e-6).log10();
        // spherical to the first kilometre, cylindrical past it; the duct's depth, 5 km
        let spread = 60.0 + 10.0 * r.log10() + 10.0 * (FLOOR_KM * 1000.0).log10() - 30.0;
        out[i] = (SOURCE_DB - spread + gain) as f32;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_axis_is_near_a_kilometre_down() {
        let w = Water::ALL;
        let (mut best, mut at) = (f64::MAX, 0.0);
        for k in 0..600 {
            let z = k as f64 * 0.01;
            if w.speed(z) < best {
                best = w.speed(z);
                at = z;
            }
        }
        assert!((1.0..1.6).contains(&at), "axis at {at} km");
        assert!((1480.0..1500.0).contains(&best), "{best} m/s");
    }

    #[test]
    fn the_channel_carries_further_than_either_half() {
        let reach: Vec<f64> = (0..4)
            .map(|i| Field::trace(Water::of(i)).reach(86.0))
            .collect();
        let all = reach[Water::ALL.index()];
        println!("reach {reach:?}");
        assert!(all > 800.0, "{all}");
        assert!(reach[1] < all * 0.6 && reach[2] < all * 0.6, "{reach:?}");
    }
}
