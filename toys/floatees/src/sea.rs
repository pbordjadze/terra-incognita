//! The sea a floating toy rides: the month's surface currents (the NOAA Global Drifter Program's climatology,
//! `Globe/ocean/OceanCurrents.png`, tools/ocean/build.py is its layout), the month's wind over it (NCEP/NCAR's
//! monthly means, `data/wind.bin`), and the coast (`data/sea.png`'s R: tools/toys/floatees/build.py), each
//! read bilinearly. A floatee rides high, so it goes with the water and a little with the wind (`LEEWAY`).

/// The share of the wind a floating toy is pushed by, besides the water. Invented: tuned so the 1992 toys
/// first reach the shore by Sitka about ten months after the spill, as they did (SOURCES.md).
pub const LEEWAY: f32 = 0.015;
/// The Earth's radius (m).
pub const R: f32 = 6.371e6;

const CW: usize = 722;
const CH: usize = 362;
const WW: usize = 180;
const WH: usize = 90;
/// The coast grid the toys run ashore on: every other texel of sea.png's.
pub const KW: usize = 1024;
pub const KH: usize = 512;

pub struct Sea {
    /// 12 months of CW x CH cells, (u, v) as the sheet's bytes
    cur: Vec<[u8; 2]>,
    /// 12 months of WW x WH cells, (u, v) in tenths of m/s
    wind: Vec<[i8; 2]>,
    /// KW x KH: the signed distance to the coast in sea.png's units (128 + 4 d, land above 128)
    coast: Vec<u8>,
    /// the sheet's bytes to metres a second
    lut: [f32; 256],
}

/// The current's encoding: 128 + 127 s sqrt(|v| / 2), s its sign.
fn lut() -> [f32; 256] {
    let mut t = [0.0f32; 256];
    for (i, v) in t.iter_mut().enumerate() {
        let s = (i as f32 - 128.0) / 127.0;
        *v = s.signum() * s * s * 2.0;
    }
    t
}

impl Sea {
    /// From OceanCurrents.png's RGBA pixels (2888 x 1086), wind.bin and sea.png's RGBA pixels (2048 x 1024).
    pub fn new(
        currents: &[u8],
        cw: usize,
        wind: &[u8],
        sea: &[u8],
        sw: usize,
    ) -> anyhow::Result<Sea> {
        anyhow::ensure!(
            cw == CW * 4 && currents.len() >= cw * CH * 3 * 4,
            "currents' size"
        );
        anyhow::ensure!(wind.len() == 12 * WW * WH * 2, "wind's size");
        anyhow::ensure!(sw == KW * 2 && sea.len() >= sw * KH * 2 * 4, "sea's size");
        let mut cur = Vec::with_capacity(12 * CW * CH);
        for m in 0..12 {
            let (tx, ty) = (m % 4, m / 4);
            for y in 0..CH {
                let row = (ty * CH + y) * cw + tx * CW;
                for x in 0..CW {
                    let p = &currents[(row + x) * 4..];
                    cur.push([p[0], p[1]]);
                }
            }
        }
        let wind = wind
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| [c[0] as i8, c[1] as i8])
            .collect();
        let mut coast = Vec::with_capacity(KW * KH);
        for y in 0..KH {
            for x in 0..KW {
                coast.push(sea[((2 * y) * sw + 2 * x) * 4]);
            }
        }
        Ok(Sea {
            cur,
            wind,
            coast,
            lut: lut(),
        })
    }

    /// A sea for tests: a current of `u` m/s eastward everywhere, no wind, land north of 80 N.
    pub fn flat(u: f32) -> Sea {
        let b = (128.0 + 127.0 * (u.abs() / 2.0).sqrt() * u.signum()).round() as u8;
        let coast = (0..KW * KH)
            .map(|i| if i / KW < KH / 18 { 200 } else { 40 })
            .collect();
        Sea {
            cur: vec![[b, 128]; 12 * CW * CH],
            wind: vec![[0, 0]; 12 * WW * WH],
            coast,
            lut: lut(),
        }
    }

    /// The current (m/s east, north), months `m0` and `m1` blended by `f`, read bilinearly.
    fn current(&self, m0: usize, m1: usize, f: f32, lon: f32, lat: f32) -> [f32; 2] {
        // the tile's cell x holds lon -180 + (x - 0.5) / 2 (a border cell each side)
        let x = ((lon + 180.0) * 2.0 + 0.5).clamp(0.0, (CW - 1) as f32 - 0.001);
        let y = ((90.0 - lat) * 2.0 + 0.5).clamp(0.0, (CH - 1) as f32 - 0.001);
        let (xi, yi) = (x as usize, y as usize);
        let (fx, fy) = (x - xi as f32, y - yi as f32);
        let w = [
            (1.0 - fx) * (1.0 - fy),
            fx * (1.0 - fy),
            (1.0 - fx) * fy,
            fx * fy,
        ];
        let i = yi * CW + xi;
        let cells = [i, i + 1, i + CW, i + CW + 1];
        let (a, b) = (&self.cur[m0 * CW * CH..], &self.cur[m1 * CW * CH..]);
        let mut out = [0.0f32; 2];
        for (c, w) in cells.iter().zip(w) {
            let (p, q) = (a[*c], b[*c]);
            for k in 0..2 {
                let va = self.lut[p[k] as usize];
                let vb = self.lut[q[k] as usize];
                out[k] += w * (va + (vb - va) * f);
            }
        }
        out
    }

    /// The wind (m/s east, north), months `m0` and `m1` blended by `f`.
    fn wind(&self, m0: usize, m1: usize, f: f32, lon: f32, lat: f32) -> [f32; 2] {
        let x = (lon + 179.0) * 0.5;
        let y = ((89.0 - lat) * 0.5).clamp(0.0, (WH - 1) as f32 - 0.001);
        let x0 = x.floor();
        let (fx, fy) = (x - x0, y - y.floor());
        let xa = (x0 as isize).rem_euclid(WW as isize) as usize;
        let xb = if xa + 1 == WW { 0 } else { xa + 1 };
        let ya = y as usize;
        let yb = (ya + 1).min(WH - 1);
        let w = [
            (1.0 - fx) * (1.0 - fy),
            fx * (1.0 - fy),
            (1.0 - fx) * fy,
            fx * fy,
        ];
        let cells = [ya * WW + xa, ya * WW + xb, yb * WW + xa, yb * WW + xb];
        let (a, b) = (&self.wind[m0 * WW * WH..], &self.wind[m1 * WW * WH..]);
        let mut out = [0.0f32; 2];
        for (c, w) in cells.iter().zip(w) {
            let (p, q) = (a[*c], b[*c]);
            for k in 0..2 {
                let (va, vb) = (p[k] as f32, q[k] as f32);
                out[k] += w * (va + (vb - va) * f);
            }
        }
        out.map(|v| v * 0.1)
    }

    /// How a floating toy moves (m/s east, north) at `month` (0..12, fractional: two months blended),
    /// with or without the wind's push.
    pub fn drift(&self, month: f32, lon: f32, lat: f32, wind: bool) -> [f32; 2] {
        let m = month.rem_euclid(12.0);
        let (m0, f) = (m as usize % 12, m.fract());
        let m1 = (m0 + 1) % 12;
        let mut v = self.current(m0, m1, f, lon, lat);
        if wind {
            let w = self.wind(m0, m1, f, lon, lat);
            v[0] += LEEWAY * w[0];
            v[1] += LEEWAY * w[1];
        }
        v
    }

    /// The signed distance to the coast (km, land positive), nearest cell.
    pub fn shore(&self, lon: f32, lat: f32) -> f32 {
        let x = ((lon + 180.0) / 360.0 * KW as f32) as isize;
        let y = ((90.0 - lat) / 180.0 * KH as f32) as isize;
        let x = x.rem_euclid(KW as isize) as usize;
        let y = y.clamp(0, KH as isize - 1) as usize;
        // sea.png's texel is 360 / 2048 degrees, about 19.5 km
        (self.coast[y * KW + x] as f32 - 128.0) / 4.0 * 19.5
    }

    /// (lon, lat) carried `km` further out to sea, down the coast's distance; itself where that isn't sea.
    pub fn offshore(&self, lon: f32, lat: f32, km: f32) -> (f32, f32) {
        let d = 0.25;
        let c = lat.to_radians().cos().max(0.1);
        let gx = (self.shore(lon + d / c, lat) - self.shore(lon - d / c, lat)) / (2.0 * d * 111.0);
        let gy = (self.shore(lon, lat + d) - self.shore(lon, lat - d)) / (2.0 * d * 111.0);
        let g = (gx * gx + gy * gy).sqrt();
        if g < 1e-3 {
            return (lon, lat);
        }
        let to = (lon - gx / g * km / 111.0 / c, lat - gy / g * km / 111.0);
        if self.is_sea(to.0, to.1) {
            to
        } else {
            (lon, lat)
        }
    }

    pub fn is_sea(&self, lon: f32, lat: f32) -> bool {
        lon.is_finite() && lat.is_finite() && lat.abs() < 84.0 && self.shore(lon, lat) < -4.0
    }
}

/// A step of `days` at `v` (m/s) from (lon, lat), in degrees.
pub fn moved(lon: f32, lat: f32, v: [f32; 2], days: f32) -> (f32, f32) {
    let s = days * 86_400.0 / R;
    let c = lat.to_radians().cos().max(0.05);
    let lon = (lon + (v[0] * s / c).to_degrees() + 180.0).rem_euclid(360.0) - 180.0;
    let lat = (lat + (v[1] * s).to_degrees()).clamp(-85.0, 85.0);
    (lon, lat)
}

/// The distance between two places (km).
pub fn km(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (p1, p2) = (a.1.to_radians(), b.1.to_radians());
    let dl = (b.0 - a.0).to_radians();
    let h = ((p2 - p1) * 0.5).sin().powi(2) + p1.cos() * p2.cos() * (dl * 0.5).sin().powi(2);
    2.0 * R / 1000.0 * h.clamp(0.0, 1.0).sqrt().asin()
}
