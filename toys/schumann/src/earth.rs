//! The Earth as a vector beam sees it: the coast and the land borders as polylines (`data/coast.bin`, built
//! from the globe's own `Globe/geo.png` by `tools/toys/schumann/coast.py`), a graticule, a coarse land map for
//! where lightning falls, and the orthographic view a beam draws them in.

/// The polylines and the land map, as `coast.py` wrote them.
const COAST: &[u8] = include_bytes!("../data/coast.bin");

/// What a polyline is: it sets the beam's colour and intensity.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Coast,
    Border,
    Graticule,
}

pub struct Line {
    pub kind: Kind,
    /// unit vectors on the sphere
    pub pts: Vec<[f32; 3]>,
}

pub struct Earth {
    pub lines: Vec<Line>,
    /// the share of each 2° cell that is land, 180 across (from -180°) by 90 down (from 90°)
    pub land: Vec<f32>,
}

/// A unit vector from degrees: x toward (0°, 0°), y toward (90°E, 0°), z north.
pub fn unit(lon: f64, lat: f64) -> [f32; 3] {
    let (lo, la) = (lon.to_radians(), lat.to_radians());
    [
        (la.cos() * lo.cos()) as f32,
        (la.cos() * lo.sin()) as f32,
        la.sin() as f32,
    ]
}

/// Degrees (lon, lat) of a unit vector.
pub fn lonlat(p: [f32; 3]) -> (f64, f64) {
    let lon = (p[1] as f64).atan2(p[0] as f64).to_degrees();
    let lat = (p[2] as f64).clamp(-1.0, 1.0).asin().to_degrees();
    (lon, lat)
}

pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

pub fn add(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

impl Earth {
    pub fn load() -> Earth {
        let mut lines = parse(COAST).unwrap_or_default();
        lines.extend(graticule());
        let land = land(COAST);
        Earth { lines, land }
    }

    /// The land share at a place (degrees).
    pub fn land_at(&self, lon: f64, lat: f64) -> f32 {
        let i = (((lon + 180.0) / 2.0).floor() as i64).rem_euclid(180) as usize;
        let j = (((90.0 - lat) / 2.0).floor() as i64).clamp(0, 89) as usize;
        self.land.get(j * 180 + i).copied().unwrap_or(0.0)
    }
}

fn parse(b: &[u8]) -> Option<Vec<Line>> {
    let n = u32::from_le_bytes(b.get(0..4)?.try_into().ok()?) as usize;
    let mut at = 4;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let kind = *b.get(at)?;
        let m = u16::from_le_bytes(b.get(at + 1..at + 3)?.try_into().ok()?) as usize;
        at += 3;
        let mut pts = Vec::with_capacity(m);
        for k in 0..m {
            let o = at + k * 4;
            let lon = i16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?) as f64 / 180.0;
            let lat = i16::from_le_bytes(b.get(o + 2..o + 4)?.try_into().ok()?) as f64 / 180.0;
            pts.push(unit(lon, lat));
        }
        at += m * 4;
        let kind = if kind == 0 { Kind::Coast } else { Kind::Border };
        out.push(Line { kind, pts });
    }
    Some(out)
}

fn land(b: &[u8]) -> Vec<f32> {
    let n = 180 * 90;
    match b.len().checked_sub(n) {
        Some(at) => b[at..].iter().map(|&v| v as f32 / 255.0).collect(),
        None => vec![0.0; n],
    }
}

/// Parallels every 20° to ±60°, meridians every 20° to ±80°, each as a polyline of 4° steps.
fn graticule() -> Vec<Line> {
    let mut out = Vec::new();
    for lat in (-60..=60).step_by(20) {
        let pts = (0..=90)
            .map(|k| unit(-180.0 + k as f64 * 4.0, lat as f64))
            .collect();
        out.push(Line {
            kind: Kind::Graticule,
            pts,
        });
    }
    for lon in (-180..180).step_by(20) {
        let pts = (0..=40)
            .map(|k| unit(lon as f64, -80.0 + k as f64 * 4.0))
            .collect();
        out.push(Line {
            kind: Kind::Graticule,
            pts,
        });
    }
    out
}

/// The orthographic view the beam draws in: the point facing the eye, and the globe's centre and radius on
/// screen (points).
#[derive(Clone, Copy)]
pub struct View {
    pub c: [f32; 2],
    pub r: f32,
    e: [f32; 3],
    n: [f32; 3],
    pub f: [f32; 3],
}

impl View {
    pub fn new(lon0: f64, lat0: f64, c: [f32; 2], r: f32) -> View {
        let f = unit(lon0, lat0);
        let (lo, la) = (lon0.to_radians() as f32, lat0.to_radians() as f32);
        let e = [-lo.sin(), lo.cos(), 0.0];
        let n = [-la.sin() * lo.cos(), -la.sin() * lo.sin(), la.cos()];
        View { c, r, e, n, f }
    }

    /// The screen point (points) of a point in space (Earth radii), and its depth toward the eye.
    pub fn project(&self, p: [f32; 3]) -> ([f32; 2], f32) {
        (
            [
                self.c[0] + self.r * dot(p, self.e),
                self.c[1] - self.r * dot(p, self.n),
            ],
            dot(p, self.f),
        )
    }

    /// Whether a point in space is hidden behind the globe.
    pub fn hidden(&self, p: [f32; 3]) -> bool {
        let (s, d) = self.project(p);
        let (dx, dy) = (s[0] - self.c[0], s[1] - self.c[1]);
        d < 0.0 && dx * dx + dy * dy < self.r * self.r
    }

    /// The place on the globe under a screen point, if it is on the globe.
    pub fn unproject(&self, s: [f64; 2]) -> Option<[f32; 3]> {
        let x = (s[0] as f32 - self.c[0]) / self.r.max(1.0);
        let y = -(s[1] as f32 - self.c[1]) / self.r.max(1.0);
        let d2 = x * x + y * y;
        if d2.is_nan() || d2 > 1.0 {
            return None;
        }
        let z = (1.0 - d2).sqrt();
        Some(norm([
            self.e[0] * x + self.n[0] * y + self.f[0] * z,
            self.e[1] * x + self.n[1] * y + self.f[1] * z,
            self.e[2] * x + self.n[2] * y + self.f[2] * z,
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_loads() {
        let e = Earth::load();
        assert!(e.lines.iter().filter(|l| l.kind == Kind::Coast).count() > 200);
        // the Congo basin is land, the mid-Pacific is not
        assert!(e.land_at(24.0, -2.0) > 0.9);
        assert!(e.land_at(-150.0, 0.0) < 0.1);
    }

    #[test]
    fn project_and_back() {
        let v = View::new(27.7, -2.8, [200.0, 300.0], 150.0);
        let p = unit(30.0, 5.0);
        let (s, d) = v.project(p);
        assert!(d > 0.0);
        let q = v.unproject([s[0] as f64, s[1] as f64]).unwrap();
        assert!(dot(p, q) > 0.9999);
        // the facing point is the centre
        let (c, _) = v.project(unit(27.7, -2.8));
        assert!((c[0] - 200.0).abs() < 1e-3 && (c[1] - 300.0).abs() < 1e-3);
        // north is up
        assert!(v.project(unit(27.7, 20.0)).0[1] < 300.0);
    }
}
