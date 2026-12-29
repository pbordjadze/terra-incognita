//! The shot: the North Atlantic laid out flat as a Mercator chart and seen from high over the Gulf of Mexico,
//! looking east-north-east past Cape Hatteras to the horizon, where Europe and Africa lie along the far edge, as
//! McCay's sea runs out to a level horizon line. Places are projected onto the screen (`point`) and back
//! (`place`); the shaders get the same camera (`uniform`).

/// The chart's scale (km a radian of longitude): the Earth's radius.
const R: f64 = 6371.0;

/// The camera: over (lon, lat), this high (km of the chart), facing this bearing, tilted down, its field of view
/// top to bottom (degrees), for a phone held upright; a wider screen sees more to the sides.
const OVER: (f64, f64) = (-95.0, 25.0);
const HIGH: f64 = 1500.0;
const BEARING: f64 = 68.0;
const TILT: f64 = 22.0;
const FOV: f64 = 66.0;

/// A place on the chart (km east, km north on the Mercator plane).
pub fn chart(lon: f64, lat: f64) -> [f64; 2] {
    let lat = lat.clamp(-85.0, 85.0).to_radians();
    [
        R * lon.to_radians(),
        R * (std::f64::consts::FRAC_PI_4 + lat * 0.5).tan().ln(),
    ]
}

/// A chart point back to (lon, lat).
pub fn unchart(p: [f64; 2]) -> (f64, f64) {
    (
        (p[0] / R).to_degrees(),
        (2.0 * (p[1] / R).exp().atan() - std::f64::consts::FRAC_PI_2).to_degrees(),
    )
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    /// the focal length and the screen, in pixels
    pub f: f64,
    pub size: [f64; 2],
    pub ppp: f64,
    /// the stand's camera trucked in on the chart: the point of the unmoved picture it centres, and how near
    /// (1: the whole sea)
    pub focus: [f64; 2],
    pub zoom: f64,
}

impl View {
    pub fn new(width: u32, height: u32, ppp: f64) -> View {
        let c = chart(OVER.0, OVER.1);
        let eye = [c[0], c[1], HIGH];
        let b = BEARING.to_radians();
        let level = [b.sin(), b.cos(), 0.0];
        let t = TILT.to_radians();
        let fwd = norm([level[0] * t.cos(), level[1] * t.cos(), -t.sin()]);
        let right = norm(cross(fwd, [0.0, 0.0, 1.0]));
        let up = cross(right, fwd);
        let (w, h) = (width.max(1) as f64, height.max(1) as f64);
        // the field of view is the height's on a phone held upright, the width's narrower share on a wide one
        let tall = h.max(w * 1.6);
        let f = (tall * 0.5) / (FOV.to_radians() * 0.5).tan();
        View {
            eye,
            fwd,
            right,
            up,
            f,
            size: [w, h],
            focus: [w * 0.5, h * 0.5],
            zoom: 1.0,
            ppp: if ppp.is_finite() && ppp > 0.0 {
                ppp
            } else {
                1.0
            },
        }
    }

    /// Where a chart point is on screen (pixels), if it lies ahead.
    pub fn chart_px(&self, c: [f64; 2]) -> Option<[f64; 2]> {
        let q = sub([c[0], c[1], 0.0], self.eye);
        let z = dot(q, self.fwd);
        if z < 1.0 {
            return None;
        }
        let raw = [
            self.size[0] * 0.5 + self.f * dot(q, self.right) / z,
            self.size[1] * 0.5 - self.f * dot(q, self.up) / z,
        ];
        Some(self.lensed(raw))
    }

    /// Where a point of the unmoved picture is on screen, the camera trucked in as it is.
    pub fn lensed(&self, raw: [f64; 2]) -> [f64; 2] {
        [
            self.size[0] * 0.5 + (raw[0] - self.focus[0]) * self.zoom,
            self.size[1] * 0.5 + (raw[1] - self.focus[1]) * self.zoom,
        ]
    }

    /// Trucks the camera in on `focus` (a point of the unmoved picture) `zoom` times, kept so the picture still
    /// fills the screen.
    pub fn truck(&mut self, focus: [f64; 2], zoom: f64) {
        let z = if zoom.is_finite() {
            zoom.clamp(1.0, 3.0)
        } else {
            1.0
        };
        let (hw, hh) = (self.size[0] * 0.5 / z, self.size[1] * 0.5 / z);
        let f = |v: f64, lo: f64, hi: f64| {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                (lo + hi) * 0.5
            }
        };
        self.focus = [
            f(focus[0], hw, self.size[0] - hw),
            f(focus[1], hh, self.size[1] - hh),
        ];
        self.zoom = z;
    }

    /// Where a place is on screen (pixels).
    pub fn px(&self, lon: f64, lat: f64) -> Option<[f64; 2]> {
        self.chart_px(chart(lon, lat))
    }

    /// The place under a pixel, if it is the sea's or the land's (not the sky's).
    pub fn place(&self, px: [f64; 2]) -> Option<(f64, f64)> {
        let px = [
            self.focus[0] + (px[0] - self.size[0] * 0.5) / self.zoom,
            self.focus[1] + (px[1] - self.size[1] * 0.5) / self.zoom,
        ];
        let d = [
            self.fwd[0] * self.f + self.right[0] * (px[0] - self.size[0] * 0.5)
                - self.up[0] * (px[1] - self.size[1] * 0.5),
            self.fwd[1] * self.f + self.right[1] * (px[0] - self.size[0] * 0.5)
                - self.up[1] * (px[1] - self.size[1] * 0.5),
            self.fwd[2] * self.f + self.right[2] * (px[0] - self.size[0] * 0.5)
                - self.up[2] * (px[1] - self.size[1] * 0.5),
        ];
        if d[2] >= -1e-6 * self.f {
            return None;
        }
        let k = -self.eye[2] / d[2];
        Some(unchart([self.eye[0] + d[0] * k, self.eye[1] + d[1] * k]))
    }

    /// How far off a place is: its depth from the eye (km of the chart), for sizing what stands there.
    pub fn depth(&self, lon: f64, lat: f64) -> f64 {
        let c = chart(lon, lat);
        dot(sub([c[0], c[1], 0.0], self.eye), self.fwd).max(1.0)
    }

    /// Pixels a km of the chart covers at a place (across the view).
    pub fn px_per_km(&self, lon: f64, lat: f64) -> f64 {
        self.f / self.depth(lon, lat)
    }

    /// The horizon's height on screen (pixels from the top).
    pub fn horizon(&self) -> f64 {
        // the level direction's projection: where the plane's far edge vanishes
        let level = norm([self.fwd[0], self.fwd[1], 0.0]);
        let z = dot(level, self.fwd);
        self.size[1] * 0.5 - self.f * dot(level, self.up) / z
    }

    /// The camera for a shader: eye, forward, right, up (each a vec4), then the focal length, the screen and the
    /// horizon.
    pub fn uniform(&self) -> [f32; 20] {
        let mut u = [0.0f32; 20];
        for (k, v) in [self.eye, self.fwd, self.right, self.up].iter().enumerate() {
            u[k * 4] = v[0] as f32;
            u[k * 4 + 1] = v[1] as f32;
            u[k * 4 + 2] = v[2] as f32;
        }
        u[16] = self.f as f32;
        u[17] = self.size[0] as f32;
        u[18] = self.size[1] as f32;
        u[19] = self.horizon() as f32;
        u
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_comes_back_from_the_screen_and_hatteras_lies_in_the_lower_left() {
        let v = View::new(1179, 2556, 3.0);
        let p = v.px(-75.5, 35.25).unwrap();
        assert!(p[0] < 1179.0 * 0.5 && p[1] > 2556.0 * 0.5, "{p:?}");
        let (lon, lat) = v.place(p).unwrap();
        assert!((lon + 75.5).abs() < 1e-6 && (lat - 35.25).abs() < 1e-6);
        let h = v.horizon();
        assert!(h > 0.0 && h < 2556.0 * 0.3, "{h}");
        assert!(v.place([500.0, h - 10.0]).is_none());
        // trucked in, a place still comes back from where it is drawn
        let mut t = v;
        t.truck([400.0, 1500.0], 2.0);
        let q = t.px(-60.0, 38.0).unwrap();
        let (lon, lat) = t.place(q).unwrap();
        assert!((lon + 60.0).abs() < 1e-6 && (lat - 38.0).abs() < 1e-6);
        // Ireland lies under the horizon, on screen
        let ie = v.px(-9.0, 53.0).unwrap();
        assert!(ie[1] > h && ie[1] < 2556.0 * 0.4, "{ie:?}");
    }
}
