//! Earthquakes and their waves, as the toy runs them (the shader `lines` in `lines.wgsl` runs the same sums
//! across the screen; this is the CPU's copy for one place: where a finger stands, for its feel and sound).
//!
//! A quake is a fault tearing: from its focus the tear runs both ways along the fault at about 2.8 km/s, and
//! the longer it runs, the bigger the quake (Wells & Coppersmith 1994: magnitude from the length torn). From
//! every part of the tear two waves go out: P, the compression, about 6 km/s through the crust, and S, the
//! shear, about 3.5 km/s, which carries most of the shaking. How hard a place shakes is the median for its
//! magnitude and its distance from the tear (Boore, Stewart, Seyhan & Atkinson 2014, NGA-West2's PGV), times
//! how much more or less than that its ground shook on November 28, 2026, when 26,916 people reported it
//! (Did You Feel It?; `data/la.png`, B over A). A place feels the tear as it was when its waves left, so the
//! shaking grows as a growing quake's waves arrive, and lasts as long as the tear ran.

use serde::Deserialize;

/// The crust's wave speeds, km/s: typical of southern California's upper crust (SOURCES.md).
pub const VP: f64 = 6.0;
pub const VS: f64 = 3.5;
/// How fast a tear runs along its fault, km/s (both ways from the focus, so the length grows twice as fast).
pub const VR: f64 = 2.8;
/// The S wave's main frequency for a magnitude 5 (Hz); bigger quakes roll slower (`freq`).
pub const FS5: f64 = 1.1;
/// The S wave's shaking dies away over this long on rock once the tear has stopped (s); soft ground rings
/// longer (`coda`).
pub const CODA: f64 = 1.6;
/// The drawing's unit of swing, cm/s: the strongest reported on November 28 (a magnitude 5's swing near it
/// is drawn as it was; bigger ones swing past it, eased: `lines.wgsl`).
pub const PGV_TOP: f64 = 7.4;
/// The smallest and the largest a quake may be.
pub const M_MIN: f64 = 3.0;
pub const M_MAX: f64 = 7.5;
/// How far the median shaking the reports gave on November 28 sat above NGA-West2's on rock (the geometric
/// mean over 5–70 km): the basin's typical ground, against which the reports' own ground is measured.
pub const SITE_REF: f64 = 1.32;
/// The phones' alert (ShakeAlert through MyShake): sent for a quake estimated at this magnitude or more, to
/// where the shaking is forecast at intensity III or more (this peak ground velocity, cm/s: Worden 2012).
pub const ALERT_M: f64 = 4.5;
pub const ALERT_PGV: f64 = 0.295;

/// The rules: whether soft ground shakes harder and longer (the reports themselves; off, the median),
/// whether the faster P wave goes ahead of the S, whether the phones' alert goes out, whether a big quake
/// brings aftershocks.
pub const RULES: [&str; 4] = [
    "Soft ground shakes harder and longer than rock",
    "A faster, gentler wave arrives first",
    "Phones get an alert seconds before",
    "A big quake brings aftershocks",
];

/// One of the basin's great quakes, as ComCat has it, with its fault's rough strike (degrees east of north).
#[derive(Clone, Debug, Deserialize)]
pub struct Shock {
    pub name: String,
    pub year: u32,
    pub lon: f64,
    pub lat: f64,
    pub depth_km: f64,
    pub mag: f64,
    pub strike: f64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Origin {
    pub lon: f64,
    pub lat: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Data {
    /// west, south, east, north
    #[serde(rename = "box")]
    pub bbox: [f64; 4],
    /// Where the toy measures from: the November 28 epicentre.
    pub origin: Origin,
    pub history: Vec<Shock>,
    /// How long after the quake began the November 28 alert went out (s).
    pub alert_s: f64,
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

    /// How much harder (or softer) than its distance alone a place shook on November 28: its ground.
    pub fn ground(&self, d: &Data, p: [f64; 2]) -> f64 {
        let (u, v) = uv(d, p);
        (pgv(self.at(u, v, 2)) / pgv(self.at(u, v, 3))).clamp(0.3, 4.0)
    }
}

/// Peak ground velocity, cm/s, from the sheet's encoding (log10 cm/s = value * 3 - 1.5).
pub fn pgv(enc: f64) -> f64 {
    10f64.powf(enc * 3.0 - 1.5)
}

/// Kilometres east and north of the origin, from lon/lat.
pub fn km(d: &Data, lon: f64, lat: f64) -> [f64; 2] {
    let k = 111.32 * d.origin.lat.to_radians().cos();
    [(lon - d.origin.lon) * k, (lat - d.origin.lat) * 111.32]
}

/// The sheet's (u, v) for a place `p` km from the origin.
pub fn uv(d: &Data, p: [f64; 2]) -> (f64, f64) {
    let [w, s, e, n] = d.bbox;
    let k = 111.32 * d.origin.lat.to_radians().cos();
    let lon = d.origin.lon + p[0] / k;
    let lat = d.origin.lat + p[1] / 111.32;
    ((lon - w) / (e - w), (n - lat) / (n - s))
}

/// The magnitude of a tear `l` km long (Wells & Coppersmith 1994, subsurface rupture length, all types:
/// M = 4.38 + 1.49 log10 L), and the length for a magnitude (the same line, turned round).
pub fn mag_of_len(l: f64) -> f64 {
    (4.38 + 1.49 * l.max(1e-3).log10()).max(M_MIN)
}
pub fn len_of_mag(m: f64) -> f64 {
    10f64.powf((m - 4.38) / 1.49)
}

/// The median peak ground velocity (cm/s) a magnitude `m` gives at `rjb` km from its tear's surface trace:
/// Boore, Stewart, Seyhan & Atkinson (2014), PGV, style of faulting unspecified, California, Vs30 760 m/s
/// (the coefficients as OpenQuake's `boore_2014.py` holds them), times `SITE_REF`.
pub fn pgv_median(m: f64, rjb: f64) -> f64 {
    let dm = m - 6.2;
    let fe = 5.037
        + if m <= 6.2 {
            1.073 * dm - 0.1536 * dm * dm
        } else {
            0.2252 * dm
        };
    let r = (rjb * rjb + 5.3 * 5.3).sqrt();
    let fp = (-1.243 + 0.1489 * (m - 4.5)) * r.ln() - 0.00344 * (r - 1.0);
    SITE_REF * (fe + fp).exp()
}

/// The S wave's main frequency for a magnitude (Hz): bigger quakes roll slower (drawn: SOURCES.md).
pub fn freq(m: f64) -> f64 {
    (FS5 * 10f64.powf(-0.25 * (m - 5.0))).clamp(0.3, 3.0)
}

/// One quake running: its focus (km from the origin, depth), the way its fault runs (a unit vector east,
/// north), when it began (the toy's seconds) and how long its tear runs (s; infinite while a finger still
/// holds it).
#[derive(Clone, Copy, Debug)]
pub struct Running {
    pub at: [f64; 2],
    pub dir: [f64; 2],
    pub depth: f64,
    pub t0: f64,
    pub dur: f64,
}

impl Running {
    /// A quake of magnitude `m` (its tear runs as long as that takes), along `strike` (degrees east of north).
    pub fn new(at: [f64; 2], depth: f64, m: f64, strike: f64, t0: f64) -> Running {
        let s = strike.to_radians();
        Running {
            at,
            dir: [s.sin(), s.cos()],
            depth,
            t0,
            dur: len_of_mag(m) / VR,
        }
    }

    /// How long the tear has run, `tau` seconds after it began (km).
    pub fn len(&self, tau: f64) -> f64 {
        VR * tau.clamp(0.0, self.dur)
    }

    /// Its magnitude `tau` seconds after it began.
    pub fn mag(&self, tau: f64) -> f64 {
        mag_of_len(self.len(tau)).min(M_MAX)
    }

    /// Its magnitude once it has stopped (or now, while it runs, at the toy's `t`).
    pub fn final_mag(&self, t: f64) -> f64 {
        self.mag(if self.dur.is_finite() {
            self.dur
        } else {
            t - self.t0
        })
    }

    /// Hypocentral distance (km) from the focus to a place.
    pub fn r(&self, p: [f64; 2]) -> f64 {
        let (dx, dy) = (p[0] - self.at[0], p[1] - self.at[1]);
        (dx * dx + dy * dy + self.depth * self.depth).sqrt()
    }

    /// Distance (km) from a place to the tear's trace as it was `tau` seconds in.
    pub fn rjb(&self, p: [f64; 2], tau: f64) -> f64 {
        let half = self.len(tau) * 0.5;
        let (dx, dy) = (p[0] - self.at[0], p[1] - self.at[1]);
        let along = (dx * self.dir[0] + dy * self.dir[1]).clamp(-half, half);
        let (qx, qy) = (dx - along * self.dir[0], dy - along * self.dir[1]);
        (qx * qx + qy * qy).sqrt()
    }

    /// Whether its waves have all died away by `t`: the S front past where its shaking still shows (a tenth
    /// of a mm/s) and the coda run out.
    pub fn gone(&self, t: f64) -> bool {
        if !self.dur.is_finite() {
            return false;
        }
        let m = self.final_mag(t);
        let mut far = 5.0;
        while far < 200.0 && pgv_median(m, far) * 2.5 > 0.1 {
            far += 5.0;
        }
        t - self.t0 > self.dur + far / VS + 6.0 * CODA
    }
}

/// How long the shaking rings once the tear stops, at a place whose ground shook `ground` times its
/// distance's median: longer where the ground amplified it (the soft rule on), else as on rock.
pub fn coda(ground: f64, soft: bool) -> f64 {
    if soft {
        CODA * ground.clamp(0.6, 2.5)
    } else {
        CODA
    }
}

/// How much later the S wave arrives on soft ground (s): sediments are slower than rock, so where the
/// ground amplified the shaking it also came a little late (drawn: SOURCES.md).
pub fn delay(ground: f64, soft: bool) -> f64 {
    if soft {
        1.5 * ground.ln().clamp(0.0, 1.2)
    } else {
        0.0
    }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// One wave's envelope `ts` seconds after its first arrival, for a tear that ran `dur` seconds: it rises,
/// holds while waves from the still-running tear keep coming, then dies over `coda`.
pub fn envelope(ts: f64, rise: f64, dur: f64, coda: f64) -> f64 {
    if ts <= 0.0 {
        return 0.0;
    }
    smooth(0.0, rise, ts)
        * if ts < dur {
            1.0
        } else {
            (-(ts - dur) / coda).exp()
        }
}

/// What one place feels of one quake at time `t`: its swing (velocity over `PGV_TOP`, signed).
pub fn felt(sheet: &Sheet, d: &Data, q: &Running, p: [f64; 2], t: f64, on: &[bool; 4]) -> f64 {
    let ground = if on[0] { sheet.ground(d, p) } else { 1.0 };
    let r = q.r(p);
    let te = t - q.t0;
    let ts = te - r / VS - delay(ground, on[0]);
    let mut w = 0.0;
    if ts > 0.0 {
        let tau = ts.min(q.dur);
        let m = q.mag(tau);
        let a = pgv_median(m, q.rjb(p, tau)) * ground;
        w += a
            * envelope(ts, 0.3, q.dur, coda(ground, on[0]))
            * (std::f64::consts::TAU * freq(m) * ts).sin();
    }
    let tp = te - r / VP;
    if on[1] && tp > 0.0 {
        let tau = tp.min(q.dur);
        let m = q.mag(tau);
        let a = 0.35 * pgv_median(m, q.rjb(p, tau)) * ground;
        w += a * envelope(tp, 0.1, q.dur, 0.7) * (std::f64::consts::TAU * 2.4 * freq(m) * tp).sin();
    }
    w / PGV_TOP
}

/// The strength of one quake at a place, once its S wave has fully come (velocity over `PGV_TOP`).
pub fn strength(sheet: &Sheet, d: &Data, q: &Running, p: [f64; 2], t: f64, soft: bool) -> f64 {
    let ground = if soft { sheet.ground(d, p) } else { 1.0 };
    let tau = (t - q.t0).min(q.dur);
    pgv_median(q.mag(tau), q.rjb(p, tau)) * ground / PGV_TOP
}

/// A small deterministic random source (xorshift), so a plan plays the same aftershocks every time.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u32);

impl Rng {
    /// The next number in 0..1.
    pub fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f64 + 0.5) / (u32::MAX as f64 + 1.0)
    }
}

/// Reasenberg & Jones (1989)'s generic California sequence: the rate of aftershocks of magnitude `m` or more
/// after a mainshock `mm` is 10^(a + b (mm - m)) (t + c)^-p a day, t in days.
const RJ_A: f64 = -1.67;
const RJ_B: f64 = 0.91;
const RJ_P: f64 = 1.08;
const RJ_C: f64 = 0.05;
/// The toy's time for the sequence: a real hour passes in a second, and it runs a day.
pub const HOUR_S: f64 = 1.0;
const DAYS: f64 = 1.0;

/// One aftershock to come: when (the toy's seconds after its mainshock stopped), where, how big.
#[derive(Clone, Copy, Debug)]
pub struct After {
    pub dt: f64,
    pub at: [f64; 2],
    pub depth: f64,
    pub mag: f64,
    pub strike: f64,
}

/// The aftershocks of a quake of magnitude `mm` whose tear ran from `a` to `b` (km), in the order they come:
/// as many as Reasenberg & Jones expect in the first day above a floor (2.5 below the mainshock, and no less
/// than `M_MIN`), each at a time drawn from the Omori decay, a magnitude drawn from Gutenberg–Richter, and a
/// place along the tear.
pub fn aftershocks(mm: f64, a: [f64; 2], b: [f64; 2], strike: f64, rng: &mut Rng) -> Vec<After> {
    let floor = (mm - 2.5).max(M_MIN);
    if mm - floor < 0.6 {
        return Vec::new();
    }
    let q = 1.0 - RJ_P;
    let integral = |t: f64| ((t + RJ_C).powf(q) - RJ_C.powf(q)) / q;
    let total = integral(DAYS);
    let n = (10f64.powf(RJ_A + RJ_B * (mm - floor)) * total).round() as usize;
    let mut out: Vec<After> = (0..n.min(14))
        .map(|_| {
            // the Omori time: the integral turned round
            let u = rng.uniform() * total;
            let days = (u * q + RJ_C.powf(q)).powf(1.0 / q) - RJ_C;
            let mag = (floor - rng.uniform().log10() / RJ_B).min(mm - 0.2);
            let k = rng.uniform();
            let jitter = [(rng.uniform() - 0.5) * 3.0, (rng.uniform() - 0.5) * 3.0];
            After {
                dt: days * 24.0 * HOUR_S,
                at: [
                    a[0] + (b[0] - a[0]) * k + jitter[0],
                    a[1] + (b[1] - a[1]) * k + jitter[1],
                ],
                depth: 5.0 + rng.uniform() * 10.0,
                mag,
                strike: strike + (rng.uniform() - 0.5) * 30.0,
            }
        })
        .collect();
    out.sort_by(|x, y| x.dt.total_cmp(&y.dt));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holding_longer_makes_a_bigger_quake() {
        // about a second, a 5; five, a 6; twenty, a 7
        let m = |s: f64| mag_of_len(VR * s);
        assert!((m(1.0) - 5.0).abs() < 0.15, "{}", m(1.0));
        assert!((m(5.0) - 6.0).abs() < 0.15, "{}", m(5.0));
        assert!((m(20.0) - 7.0).abs() < 0.15, "{}", m(20.0));
    }

    #[test]
    fn the_median_matches_november_28() {
        // the M5.0 near its epicentre: a few cm/s, as reported
        let v = pgv_median(5.01, 3.0);
        assert!((3.0..9.0).contains(&v), "{v}");
        // a M7 shakes far harder and farther
        assert!(pgv_median(7.0, 30.0) > 4.0 * pgv_median(5.0, 30.0));
    }

    #[test]
    fn big_quakes_have_more_aftershocks() {
        let mut r = Rng(7);
        let small = aftershocks(5.0, [0.0; 2], [1.0, 0.0], 0.0, &mut r).len();
        let big = aftershocks(7.0, [0.0; 2], [40.0, 0.0], 0.0, &mut r).len();
        assert!(big > small, "{small} {big}");
        assert!(aftershocks(3.2, [0.0; 2], [0.1, 0.0], 0.0, &mut r).is_empty());
    }
}
