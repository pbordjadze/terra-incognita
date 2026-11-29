//! The earthquake and its waves, as the toy runs them (the shader `lines` in `scan.wgsl` runs the same sums
//! across the screen; this is the CPU's copy for one place: where a finger stands, for its feel and sound).
//!
//! The M5.0 of November 28, 2026, 9:30 AM PT, 12.8 km under Santa Monica Bay, 5 km southwest of Manhattan
//! Beach, and the day's aftershocks of M3.4 and up (USGS ComCat; `data/quake.json`). From the focus two waves
//! go out at once: P, the compression, about 6 km/s through the crust, and S, the shear, about 3.5 km/s, which
//! carries most of the shaking. How hard each place shook is what the people there reported (Did You Feel
//! It?, 26,916 reports), as peak ground velocity (`data/la.png`, B); with the soft-ground rule off, what was
//! reported at that distance anywhere (A).

use serde::Deserialize;

/// The crust's wave speeds, km/s: typical of southern California's upper crust (SOURCES.md).
pub const VP: f64 = 6.0;
pub const VS: f64 = 3.5;
/// The S wave's main period's frequency, and the P wave's (Hz): felt shaking near a M5.
pub const FS: f64 = 1.1;
pub const FP: f64 = 2.6;
/// The S wave's shaking dies away over this long on rock (s); soft ground rings longer (`coda`).
pub const CODA: f64 = 1.6;
/// The strongest shaking reported, cm/s (the sheet's brightest B): the scale of the drawing's swing.
pub const PGV_TOP: f64 = 7.4;
/// How much smaller a smaller quake shakes, as a power of ten a magnitude (an aftershock drawn on the
/// mainshock's pattern; SOURCES.md).
pub const PER_MAG: f64 = 0.8;

/// The rules: whether soft ground shakes harder and longer (the reports themselves; off, the median at that
/// distance), whether the faster P wave goes ahead of the S, whether the phones' alert goes out.
pub const RULES: [&str; 3] = [
    "Soft ground shakes harder and longer than rock",
    "A faster, gentler wave arrives first",
    "Phones get an alert seconds before",
];

#[derive(Clone, Debug, Deserialize)]
pub struct Shock {
    pub lon: f64,
    pub lat: f64,
    pub depth_km: f64,
    pub mag: f64,
    pub after_s: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Data {
    /// west, south, east, north
    #[serde(rename = "box")]
    pub bbox: [f64; 4],
    pub mainshock: Shock,
    pub aftershocks: Vec<Shock>,
    /// When the ShakeAlert message went out, seconds after the quake began.
    pub alert_s: f64,
    /// Where it said shaking would be felt (MMI 3.5 and up), lon/lat.
    pub alert_polygon: Vec<[f64; 2]>,
}

/// The sheet `la.png` on the CPU: B (reported) and A (distance alone), for the place a finger stands.
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

impl Sheet {
    /// The sheet's channel `c` at (u, v) in 0..1, bilinear.
    pub fn at(&self, u: f64, v: f64, c: usize) -> f64 {
        let x = (u * self.w as f64 - 0.5).clamp(0.0, (self.w - 1) as f64);
        let y = (v * self.h as f64 - 0.5).clamp(0.0, (self.h - 1) as f64);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        let g = |x: usize, y: usize| self.rgba[(y * self.w + x) * 4 + c] as f64 / 255.0;
        let a = g(x0, y0) * (1.0 - fx) + g(x1, y0) * fx;
        let b = g(x0, y1) * (1.0 - fx) + g(x1, y1) * fx;
        a * (1.0 - fy) + b * fy
    }
}

/// Peak ground velocity, cm/s, from the sheet's encoding (log10 cm/s = value * 3 - 1.5).
pub fn pgv(enc: f64) -> f64 {
    10f64.powf(enc * 3.0 - 1.5)
}

/// Kilometres east and north of the mainshock's epicentre, from lon/lat.
pub fn km(d: &Data, lon: f64, lat: f64) -> [f64; 2] {
    let k = 111.32 * d.mainshock.lat.to_radians().cos();
    [
        (lon - d.mainshock.lon) * k,
        (lat - d.mainshock.lat) * 111.32,
    ]
}

/// The sheet's (u, v) for a place `p` km from the epicentre.
pub fn uv(d: &Data, p: [f64; 2]) -> (f64, f64) {
    let [w, s, e, n] = d.bbox;
    let k = 111.32 * d.mainshock.lat.to_radians().cos();
    let lon = d.mainshock.lon + p[0] / k;
    let lat = d.mainshock.lat + p[1] / 111.32;
    ((lon - w) / (e - w), (n - lat) / (n - s))
}

/// One quake running: where its focus is (km from the epicentre, depth), how much smaller than the
/// mainshock it shakes, and when it began (the toy's seconds).
#[derive(Clone, Copy, Debug)]
pub struct Running {
    pub at: [f64; 2],
    pub depth: f64,
    pub scale: f64,
    pub t0: f64,
}

impl Running {
    pub fn new(d: &Data, s: &Shock, t0: f64) -> Running {
        Running {
            at: km(d, s.lon, s.lat),
            depth: s.depth_km,
            scale: 10f64.powf(PER_MAG * (s.mag - d.mainshock.mag)),
            t0,
        }
    }

    /// Hypocentral distance (km) to a place.
    pub fn r(&self, p: [f64; 2]) -> f64 {
        let (dx, dy) = (p[0] - self.at[0], p[1] - self.at[1]);
        (dx * dx + dy * dy + self.depth * self.depth).sqrt()
    }

    /// Whether its waves have all left the sheet by `t` (the farthest corner ~150 km away, and the coda).
    pub fn gone(&self, t: f64) -> bool {
        t - self.t0 > 150.0 / VS + 12.0
    }
}

/// How long the shaking rings at a place whose reported shaking is `seen` against `alone` at its distance
/// (cm/s): longer where the ground amplified it (the soft rule on), else as on rock.
pub fn coda(seen: f64, alone: f64, soft: bool) -> f64 {
    if soft {
        CODA * (seen / alone).clamp(0.6, 2.5)
    } else {
        CODA
    }
}

/// How much later the S wave arrives on soft ground (s): sediments are slower than rock, so where the
/// ground amplified the shaking it also came a little late (drawn: SOURCES.md).
pub fn delay(seen: f64, alone: f64, soft: bool) -> f64 {
    if soft {
        1.5 * (seen / alone).ln().clamp(0.0, 1.2)
    } else {
        0.0
    }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The S wave's swing at `ts` seconds after it arrives (-1..1 times its envelope).
pub fn s_wave(ts: f64, coda: f64) -> f64 {
    if ts <= 0.0 {
        return 0.0;
    }
    smooth(0.0, 0.3, ts) * (-ts / coda).exp() * (std::f64::consts::TAU * FS * ts).sin()
}

/// The P wave's, a third as strong and quicker.
pub fn p_wave(tp: f64) -> f64 {
    if tp <= 0.0 {
        return 0.0;
    }
    0.35 * smooth(0.0, 0.1, tp) * (-tp / 0.7).exp() * (std::f64::consts::TAU * FP * tp).sin()
}

/// What one place feels of one quake at time `t`: its swing (velocity over the strongest reported, signed),
/// and which waves have reached it.
pub fn felt(sheet: &Sheet, d: &Data, q: &Running, p: [f64; 2], t: f64, on: &[bool; 3]) -> f64 {
    let (u, v) = uv(d, p);
    let seen = pgv(sheet.at(u, v, 2));
    let alone = pgv(sheet.at(u, v, 3));
    let here = if on[0] { seen } else { alone } * q.scale;
    let r = q.r(p);
    let te = t - q.t0;
    let s = s_wave(
        te - r / VS - delay(seen, alone, on[0]),
        coda(seen, alone, on[0]),
    );
    let pw = if on[1] { p_wave(te - r / VP) } else { 0.0 };
    here / PGV_TOP * (s + pw)
}
