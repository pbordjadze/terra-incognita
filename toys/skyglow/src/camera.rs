//! Where things are on the glass. The eye stands at the lookout on Mount Elden and looks south-southwest
//! (`az0`); the picture is cylindrical, azimuth across in equal degrees and altitude up in equal degrees, so a
//! beam that stands straight up stands straight on the glass and the horizon is a level line. Near the horizon the
//! degrees are drawn taller: below it `below` times (the town lies in a sliver a few degrees deep, and this opens
//! it out), and for the first `LOW_DEG` above it `LOW_STRETCH` times (the far skyline stands a degree or two over it), the way
//! a painter lifts a skyline to be seen (SOURCES.md: drawn, not measured).
//!
//! The same mapping is in the shaders (`WGSL`), fed by `uniform`.

/// The picture's degrees a point across, from the screen's size: at least this many degrees across and up.
const ACROSS_DEG: f32 = 36.0;
const UP_DEG: f32 = 80.0;
/// The band just over the horizon drawn taller, and by how much.
const LOW_DEG: f32 = 6.0;
const LOW_STRETCH: f32 = 2.0;
/// How far down the glass the horizon lies (a share of the height).
const HORIZON: f32 = 0.70;
/// How much taller a degree is drawn below the horizon than above.
const BELOW: f32 = 2.7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// the azimuth at the middle of the glass (degrees east of north)
    pub az0: f32,
    /// points a degree
    pub k: f32,
    /// the glass, points
    pub size: [f32; 2],
    /// the horizon's height on the glass, points from the top
    pub horizon: f32,
    pub below: f32,
}

impl Camera {
    pub fn new(size: [f32; 2], az0: f32) -> Camera {
        let w = size[0].max(1.0);
        let h = size[1].max(1.0);
        let k = (w / ACROSS_DEG).max(h / UP_DEG);
        Camera {
            az0,
            k,
            size: [w, h],
            horizon: h * HORIZON,
            below: BELOW,
        }
    }

    /// A direction (altitude, azimuth, degrees) to the glass (points).
    pub fn to_pt(&self, alt: f32, az: f32) -> [f32; 2] {
        let d = wrap(az - self.az0);
        let up = if alt < 0.0 {
            alt * self.below
        } else if alt < LOW_DEG {
            alt * LOW_STRETCH
        } else {
            LOW_DEG * LOW_STRETCH + alt - LOW_DEG
        };
        [self.size[0] * 0.5 + d * self.k, self.horizon - up * self.k]
    }

    /// The glass (points) back to a direction (altitude, azimuth, degrees).
    pub fn from_pt(&self, p: [f32; 2]) -> (f32, f32) {
        let up = (self.horizon - p[1]) / self.k;
        let alt = if up < 0.0 {
            up / self.below
        } else if up < LOW_DEG * LOW_STRETCH {
            up / LOW_STRETCH
        } else {
            up - LOW_DEG * LOW_STRETCH + LOW_DEG
        };
        (alt, self.az0 + (p[0] - self.size[0] * 0.5) / self.k)
    }

    /// The half-width of the view, degrees of azimuth.
    pub fn half_across(&self) -> f32 {
        self.size[0] * 0.5 / self.k
    }

    /// The highest altitude on the glass.
    pub fn top(&self) -> f32 {
        self.from_pt([0.0, 0.0]).0
    }

    /// The lowest altitude on the glass.
    pub fn bottom(&self) -> f32 {
        -(self.size[1] - self.horizon) / self.k / self.below
    }

    /// The camera for the shaders (`WGSL`'s `Cam`): az0, k, width, height, horizon, below, -, -.
    pub fn uniform(&self) -> [f32; 8] {
        [
            self.az0,
            self.k,
            self.size[0],
            self.size[1],
            self.horizon,
            self.below,
            0.0,
            0.0,
        ]
    }
}

/// A point in metres from the eye (x east, y north, z up; the Earth's curve already in z) as a direction
/// (altitude, azimuth, degrees).
pub fn direction(p: [f32; 3]) -> (f32, f32) {
    let flat = (p[0] * p[0] + p[1] * p[1]).sqrt().max(1e-3);
    (p[2].atan2(flat).to_degrees(), p[0].atan2(p[1]).to_degrees())
}

/// An angle difference folded into -180..180.
pub fn wrap(d: f32) -> f32 {
    (d + 540.0).rem_euclid(360.0) - 180.0
}

/// The same mapping for the shaders: `cam_pt(alt, az)` in points, `cam_dir(pt)` back, with `cam` (a `Cam`) in
/// scope, laid out as `Camera::uniform`.
pub const WGSL: &str = r#"
struct Cam { az0: f32, k: f32, w: f32, h: f32, horizon: f32, below: f32, _a: f32, _b: f32 };
fn wrap180(d: f32) -> f32 { return d - 360.0 * floor((d + 180.0) / 360.0); }
const LOW_DEG = 6.0;
const LOW_STRETCH = 2.0;
fn cam_pt(c: Cam, alt: f32, az: f32) -> vec2<f32> {
  let d = wrap180(az - c.az0);
  var up = alt * c.below;
  if (alt >= 0.0) { up = select(LOW_DEG * LOW_STRETCH + alt - LOW_DEG, alt * LOW_STRETCH, alt < LOW_DEG); }
  return vec2<f32>(c.w * 0.5 + d * c.k, c.horizon - up * c.k);
}
fn cam_dir(c: Cam, p: vec2<f32>) -> vec2<f32> {
  let up = (c.horizon - p.y) / c.k;
  var alt = up / c.below;
  if (up >= 0.0) { alt = select(up - LOW_DEG * LOW_STRETCH + LOW_DEG, up / LOW_STRETCH, up < LOW_DEG * LOW_STRETCH); }
  return vec2<f32>(alt, c.az0 + (p.x - c.w * 0.5) / c.k);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glass_and_the_sky_agree_both_ways() {
        let c = Camera::new([393.0, 852.0], 12.0);
        for &(alt, az) in &[(10.0, 12.0), (-3.0, 5.0), (40.0, 25.0), (0.0, 0.0)] {
            let p = c.to_pt(alt, az);
            let (a, z) = c.from_pt(p);
            assert!(
                (a - alt).abs() < 1e-3 && (z - az).abs() < 1e-3,
                "{alt} {az}"
            );
        }
        assert!(c.top() > 40.0 && c.bottom() < -6.0);
    }

    #[test]
    fn up_is_up_and_north_is_north() {
        let (alt, az) = direction([0.0, 1000.0, 100.0]);
        assert!((az - 0.0).abs() < 1e-3 && (alt - 5.71).abs() < 0.01);
        let (_, east) = direction([1000.0, 0.0, 0.0]);
        assert!((east - 90.0).abs() < 1e-3);
    }
}
