//! The geometry of a light pillar, shared by the falling crystals (`air.rs`, exact, in three dimensions) and
//! the glow of the uncountable rest (`scene.wgsl`, the same law in small angles, integrated along each ray).
//!
//! The world is in metres: x to the right, y up, z out to sea (south, across the Tsugaru Strait), the eye at
//! `(0, H_EYE, 0)` on the cliff at Tachimachi. The camera is a view camera with its lens dropped (a shift, not a
//! tilt), so verticals stay vertical: a screen point `(px, py)` in points looks along `(a, e, 1)` with
//! `a = (px - cx) / f` and `e = (yh - py) / f`, tangents of the azimuth and elevation.
//!
//! A plate crystal is a little mirror. Its face's normal is `(tx, 1, tz)` normalised: `t` is its tilt as two
//! tangents. It sends a lamp's light to the eye when that normal bisects the way to the lamp and the way to the
//! eye (the half vector). For a lamp a distance `D` out at azimuth `aL`, `hl` metres below the eye, and a crystal
//! `s` metres out along the ray `(a, e)`, with `b = (hl + s e) / (D - s)` the angle the crystal sees the lamp
//! below it, the tilt it needs is, to first order (derived here from the mirror law):
//!
//! - `tz = (b - e) / 2` (fore and aft: half the difference of the two angles), and
//! - `tx = D (a - aL) / ((D - s)(e + b))` (sideways: small near the horizon, so the pillar is narrow there).
//!
//! `tests` hold the two forms to each other.

/// The eye's height above the sea (m): the cliff at Tachimachi Cape, Hakodate.
pub const H_EYE: f32 = 30.0;
/// A squid boat's lamps hang this high above the water (m).
pub const Y_LAMP: f32 = 5.0;
/// The top of the layer of falling crystals (m): diamond dust and light snow in a shallow inversion.
pub const Z_TOP: f32 = 900.0;
/// Half the camera's horizontal field on a phone (radians): a long lens, as pillars are photographed.
const FOV_HALF: f32 = 0.165;
/// The horizon sits this far down the screen.
const HORIZON: f32 = 0.80;
/// Ice's refractive index (visible light).
pub const N_ICE: f32 = 1.31;
/// The lens's aperture (m): a 135 mm lens at f/2.8, focused on the boats, so a near crystal is a soft disc.
pub const APERTURE: f32 = 0.048;

/// The camera, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// focal length (points)
    pub f: f32,
    pub cx: f32,
    /// the horizon's row
    pub yh: f32,
    pub w: f32,
    pub h: f32,
}

impl Camera {
    pub fn new(size: [f32; 2]) -> Camera {
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        let f = w.min(h * 0.62) / (2.0 * FOV_HALF.tan());
        Camera {
            f,
            cx: w * 0.5,
            yh: h * HORIZON,
            w,
            h,
        }
    }
    /// The ray through a screen point, as tangents (azimuth, elevation).
    pub fn ray(&self, p: [f32; 2]) -> [f32; 2] {
        [(p[0] - self.cx) / self.f, (self.yh - p[1]) / self.f]
    }
    /// A ray's screen point.
    pub fn point(&self, r: [f32; 2]) -> [f32; 2] {
        [self.cx + r[0] * self.f, self.yh - r[1] * self.f]
    }
    /// A world point's screen point, or None behind the lens.
    pub fn project(&self, p: [f32; 3]) -> Option<[f32; 2]> {
        (p[2] > 0.5).then(|| self.point([p[0] / p[2], (p[1] - H_EYE) / p[2]]))
    }
    /// How far out (m) the sea is under a screen point, if it is sea (the ray dips below the horizon).
    pub fn sea_distance(&self, p: [f32; 2]) -> Option<f32> {
        let e = self.ray(p)[1];
        (e < -1e-3).then(|| (H_EYE / -e).min(30_000.0))
    }
}

pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// The tilt (tangents, x and z) a horizontal-faced mirror at `p` needs to send light from `lamp` to `eye`, and
/// the cosine of the angle of incidence on its face; exact. Either face reflects.
pub fn needed_tilt(p: [f32; 3], lamp: [f32; 3], eye: [f32; 3]) -> ([f32; 2], f32) {
    let l = norm(sub(lamp, p));
    let v = norm(sub(eye, p));
    let mut h = norm([l[0] + v[0], l[1] + v[1], l[2] + v[2]]);
    if h[1] < 0.0 {
        h = [-h[0], -h[1], -h[2]];
    }
    let y = h[1].max(1e-4);
    let cos_i = (l[0] * h[0] + l[1] * h[1] + l[2] * h[2]).abs();
    ([h[0] / y, h[2] / y], cos_i)
}

/// The first-order tilt (`tx`, `tz`) for a crystal `s` metres out along the ray `(a, e)`, a lamp `d` metres out
/// at azimuth `al`, `hl` metres below the eye (the module's law; `scene.wgsl` has its twin).
pub fn tilt_small(a: f32, e: f32, s: f32, d: f32, al: f32, hl: f32) -> [f32; 2] {
    let b = (hl + s * e) / (d - s);
    [d * (a - al) / ((d - s) * (e + b)), (b - e) * 0.5]
}

/// Schlick's approximation to Fresnel's reflectance of a face of index `n` at incidence cosine `c`.
pub fn fresnel(c: f32, n: f32) -> f32 {
    let r0 = ((n - 1.0) / (n + 1.0)).powi(2);
    r0 + (1.0 - r0) * (1.0 - c.clamp(0.0, 1.0)).powi(5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_angles_match_the_exact_mirror() {
        let eye = [0.0, H_EYE, 0.0];
        let (d, al) = (3000.0f32, 0.02f32);
        let lamp = [al * d, Y_LAMP, d];
        for &(a, e, s) in &[
            (0.021f32, 0.03f32, 400.0f32),
            (0.019, 0.08, 900.0),
            (0.025, 0.12, 1200.0),
        ] {
            let p = [a * s, H_EYE + e * s, s];
            let (t, _) = needed_tilt(p, lamp, eye);
            let ts = tilt_small(a, e, s, d, al, H_EYE - Y_LAMP);
            assert!((t[0] - ts[0]).abs() < 0.004, "{t:?} {ts:?}");
            assert!((t[1] - ts[1]).abs() < 0.004, "{t:?} {ts:?}");
        }
    }

    #[test]
    fn a_level_mirror_halfway_up_shows_the_lamp() {
        // a level crystal where the two angles agree sends the lamp straight to the eye
        let (d, hl, e) = (3000.0f32, H_EYE - Y_LAMP, 0.05f32);
        let s = (e * d - hl) / (2.0 * e);
        let t = tilt_small(0.0, e, s, d, 0.0, hl);
        assert!(t[0].abs() < 1e-6 && t[1].abs() < 1e-4, "{t:?}");
    }

    #[test]
    fn the_camera_round_trips() {
        let c = Camera::new([393.0, 852.0]);
        let p = [100.0, 300.0];
        let q = c.point(c.ray(p));
        assert!((p[0] - q[0]).abs() < 1e-3 && (p[1] - q[1]).abs() < 1e-3);
        assert!(c.sea_distance([200.0, c.yh - 5.0]).is_none());
        assert!(c.sea_distance([200.0, c.yh + 40.0]).unwrap() > 100.0);
    }
}
