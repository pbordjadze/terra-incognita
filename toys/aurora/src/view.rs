//! Where the sky lands on the screen: the watcher on the shore at Yellowknife, looking magnetic north with
//! the head tipped back, the way an all-sky camera sees, an equidistant fisheye (the angle from the middle of
//! the view is the distance from the middle of the screen). The ground is in kilometres, `x` magnetic east,
//! `y` magnetic north, `z` up, the watcher at the origin; the screen in heights of the screen, `x` from the
//! left (0 .. aspect) and `y` from the top (0 .. 1).

/// The field's dip at Yellowknife (IGRF-14 for Nov 2026: 80.2°, SOURCES.md): a field line climbs 1 km for
/// every `COT_DIP` km it leans south, so the magnetic zenith is 9.8° south of overhead.
pub const DIP_DEG: f32 = 80.2;
/// The Earth's radius (km), for the curve that drops far aurora toward the horizon.
const EARTH_KM: f32 = 6371.0;
/// The horizon on the middle of the screen, down from the top (screen heights).
pub const HORIZON: f32 = 0.78;
/// The magnetic zenith's height on the screen, down from the top: the corona's crown.
const CROWN: f32 = 0.10;

pub fn cot_dip() -> f32 {
    1.0 / DIP_DEG.to_radians().tan()
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// width / height
    pub aspect: f32,
    /// radians of sky a screen height
    per_height: f32,
    /// the elevation of the screen's middle (radians)
    tilt: f32,
}

impl View {
    pub fn new(aspect: f32) -> View {
        // the horizon (elevation 0) at HORIZON and the magnetic zenith (elevation 90° + 9.8°, over the top
        // toward the south) at CROWN, both on the middle line
        let crown = std::f32::consts::FRAC_PI_2 + (90.0 - DIP_DEG).to_radians();
        let per_height = crown / (HORIZON - CROWN);
        View {
            aspect: aspect.clamp(0.2, 5.0),
            per_height,
            tilt: per_height * (HORIZON - 0.5),
        }
    }

    fn axes(&self) -> ([f32; 3], [f32; 3]) {
        let (s, c) = self.tilt.sin_cos();
        ([0.0, c, s], [0.0, -s, c])
    }

    /// A point of the sky (km) on the screen, or None behind the watcher's back.
    pub fn project(&self, p: [f32; 3]) -> Option<[f32; 2]> {
        let d2 = p[0] * p[0] + p[1] * p[1];
        let z = p[2] - d2 / (2.0 * EARTH_KM);
        let n = (d2 + z * z).sqrt().max(1e-3);
        let d = [p[0] / n, p[1] / n, z / n];
        let (ax, up) = self.axes();
        let ca = d[0] * ax[0] + d[1] * ax[1] + d[2] * ax[2];
        let th = ca.clamp(-1.0, 1.0).acos();
        if th > 2.6 {
            return None;
        }
        let a = d[0];
        let b = d[0] * up[0] + d[1] * up[1] + d[2] * up[2];
        let r = (a * a + b * b).sqrt().max(1e-6);
        let k = th / self.per_height;
        Some([self.aspect * 0.5 + a / r * k, 0.5 - b / r * k])
    }

    /// The direction (unit, km frame) a point of the screen looks along.
    pub fn ray(&self, s: [f32; 2]) -> [f32; 3] {
        let a = s[0] - self.aspect * 0.5;
        let b = 0.5 - s[1];
        let k = (a * a + b * b).sqrt();
        let th = k * self.per_height;
        let (ax, up) = self.axes();
        let (ua, ub) = if k > 1e-6 { (a / k, b / k) } else { (0.0, 0.0) };
        let (st, ct) = th.sin_cos();
        let side = [ua, ub * up[1], ub * up[2]];
        [
            ax[0] * ct + side[0] * st,
            ax[1] * ct + side[1] * st,
            ax[2] * ct + side[2] * st,
        ]
    }

    /// Where a point of the screen meets the shell `h` km up (km, x east and y north), the lake's points
    /// first turned up through the horizon as their reflection is. None where it never does (a sight line
    /// at the horizon: it is put far off instead).
    pub fn ground(&self, s: [f32; 2], h: f32) -> [f32; 2] {
        let horizon = self.horizon_at(s[0]);
        let s = if s[1] > horizon {
            [s[0], 2.0 * horizon - s[1]]
        } else {
            s
        };
        let d = self.ray(s);
        let flat = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
        let el = d[2].atan2(flat);
        // the distance along the ground at which a sight line of this elevation is `h` up, on a round Earth
        let r = EARTH_KM;
        let ce = el.cos();
        let along = {
            let a = (r * el.sin()).powi(2) + 2.0 * r * h + h * h;
            -r * el.sin() + a.sqrt()
        };
        let reach = along * ce;
        let reach = reach.min(1200.0);
        [d[0] / flat * reach, d[1] / flat * reach]
    }

    /// The horizon's height on the screen at `x` (the fisheye bends it a little toward the sides).
    pub fn horizon_at(&self, x: f32) -> f32 {
        // the horizon's point at azimuth `f` lands at a screen x that grows with `f`: halve to the one at `x`
        let at = |f: f32| self.flat(f);
        let (mut lo, mut hi) = (-1.5f32, 1.5f32);
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            if at(mid)[0] < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        at(0.5 * (lo + hi))[1]
    }

    /// The horizon's point at azimuth `f` (radians east of magnetic north) on the screen.
    fn flat(&self, f: f32) -> [f32; 2] {
        let (ax, up) = self.axes();
        let d = [f.sin(), f.cos(), 0.0];
        let th = (d[1] * ax[1]).clamp(-1.0, 1.0).acos();
        let a = d[0];
        let b = d[1] * up[1];
        let r = (a * a + b * b).sqrt().max(1e-6);
        let k = th / self.per_height;
        [self.aspect * 0.5 + a / r * k, 0.5 - b / r * k]
    }

    /// The numbers the screen's shader needs to draw the same horizon: (per_height, tilt).
    pub fn lens(&self) -> [f32; 2] {
        [self.per_height, self.tilt]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizon_and_crown_land_where_set() {
        let v = View::new(0.46);
        // a point level with the eye: the Earth's curve lifted back out
        let far = v
            .project([0.0, 1000.0, 1000.0 * 1000.0 / (2.0 * EARTH_KM)])
            .unwrap();
        assert!((far[1] - HORIZON).abs() < 0.02, "{far:?}");
        // straight up a field line from 100 km, far up: the magnetic zenith
        let c = cot_dip();
        let y = -c * 300.0;
        let crown = v
            .project([0.0, y, 300.0 + y * y / (2.0 * EARTH_KM)])
            .unwrap();
        assert!((crown[1] - CROWN).abs() < 0.01, "{crown:?}");
    }

    #[test]
    fn ground_inverts_project() {
        let v = View::new(0.46);
        for p in [[0.0, 300.0], [50.0, 40.0], [-80.0, 600.0]] {
            let s = v.project([p[0], p[1], 110.0]).unwrap();
            let g = v.ground(s, 110.0);
            assert!(
                (g[0] - p[0]).abs() < 3.0 && (g[1] - p[1]).abs() < 6.0,
                "{p:?} -> {g:?}"
            );
        }
    }
}
