//! The environment map: the sky over the salar painted, as Blinn painted the room his teapot reflects, in flat
//! fills a paint program lays down, one shape after another, each edge a hard step from one texel to the next
//! (his room map, ROOM, is nine flat levels: SOURCES.md). It is stored as Blinn and Newell stored theirs, as
//! an intensity map "indexed by the polar coordinate angles" of a ray: azimuth across, the angle down from
//! the zenith down the page. Only the upper half is painted: a flat mirror only ever reflects the sky, and
//! the map's rows all go to it, about as fine as the frame buffer's lines, so each picture element's one
//! lookup lands on one painted texel and the paint's edges come out as the frame's stair-steps.
//!
//! Two skies are painted, one above the other in one picture: the clear afternoon of the wet season and the
//! squall that brings the rain. The shader crossfades between them as it rains.
//!
//! Colour comes as it came at Utah: a black-and-white frame buffer photographed three times through red,
//! green and blue filters onto one frame of film. So each sky is three grey pictures, one a separation, and a
//! texel's red, green and blue are the three paintings at that place.

/// The map's size: `W` across (360 degrees of azimuth), `H` down (90 degrees, zenith to horizon) a sky;
/// the texture holds both skies, `2 * H` tall.
pub const W: usize = 2048;
pub const H: usize = 512;

/// Where the light comes from, as the paper's "traditional light source": the afternoon sun, behind the
/// walker and to the right (degrees of azimuth from the opening view's forward, and of elevation).
pub const SUN_AZ: f32 = 145.0;
pub const SUN_EL: f32 = 24.0;

type Rgb = [f32; 3];

/// One shape of a painting: a spherical cap (a round dab) with a flat fill, optionally cut flat below an
/// elevation (a cumulus' base).
#[derive(Clone, Copy)]
struct Dab {
    az: f32,
    el: f32,
    r: f32,
    base: f32,
    fill: Rgb,
}

/// A mountain on the horizon: a profile over azimuth and a fill.
struct Hill {
    az: f32,
    half_width: f32,
    height: f32,
    fill: Rgb,
    /// streaks of another fill down its flank (Tunupa's ochre and red bands)
    streak: Option<(Rgb, f32)>,
}

fn rng(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed as f32) / (u32::MAX as f32)
}

fn lerp3(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The sky's bands: the paint program has no gradient, so the sky is laid in flat bands, each one level a
/// separation, narrower toward the horizon where the colour changes fastest (lower edges in degrees).
const BANDS: [f32; 15] = [
    72.0, 62.0, 53.0, 45.0, 37.0, 29.0, 23.0, 18.0, 14.0, 10.5, 7.5, 5.0, 3.0, 1.4, 0.0,
];

struct Sky {
    zenith: Rgb,
    horizon: Rgb,
    dabs: Vec<Dab>,
    hills: Vec<Hill>,
}

/// A cumulus heaped from dabs: a row along its flat base, rows above it fewer and smaller; each dab one
/// flat fill chosen as a painter would, lit on the sun's side and high up, shaded low and away.
fn cumulus(dabs: &mut Vec<Dab>, seed: &mut u32, az: f32, dist_km: f32, tower: f32, lit: [Rgb; 4]) {
    let base_km = 1.3;
    let base = (base_km / dist_km).atan().to_degrees();
    let deg = |km: f32| (km / dist_km).atan().to_degrees();
    let width = 1.2 + 2.2 * rng(seed);
    let rows = (2.0 + tower * 4.0) as usize;
    for row in 0..rows {
        let f = row as f32 / rows as f32;
        let n = ((1.0 - f * 0.75) * width * 2.2).max(1.0) as usize + 1;
        let r_km = 0.38 + 0.25 * rng(seed) + f * 0.12;
        let half = width * (1.0 - f * 0.7) * 0.5;
        for i in 0..n {
            let x = if n == 1 {
                0.0
            } else {
                -half + 2.0 * half * i as f32 / (n - 1) as f32
            } + (rng(seed) - 0.5) * 0.3;
            let y = base_km + r_km * 0.8 + f * tower * 2.6 + rng(seed) * 0.2;
            // which side faces the sun: the sun is far round to the right, so the right flank and tops are lit
            let side = x / half.max(0.1);
            let level = f + side * 0.35 + (rng(seed) - 0.5) * 0.25;
            let fill = if level > 0.55 {
                lit[0]
            } else if level > 0.2 {
                lit[1]
            } else if level > -0.15 {
                lit[2]
            } else {
                lit[3]
            };
            dabs.push(Dab {
                az: az + deg(x),
                el: deg(y),
                r: deg(r_km),
                base,
                fill,
            });
        }
    }
}

/// A small cumulus high overhead: a few dabs in a clump, the sun's side lit.
fn puff(dabs: &mut Vec<Dab>, seed: &mut u32, az: f32, el: f32, lit: [Rgb; 4]) {
    let n = 3 + (rng(seed) * 5.0) as usize;
    let size = 1.6 + 2.8 * rng(seed);
    // degrees of azimuth shrink toward the zenith
    let across = 1.0 / el.to_radians().cos().max(0.2);
    for i in 0..n {
        let f = i as f32 / n as f32;
        let x = (f - 0.5) * size * 2.2 + (rng(seed) - 0.5) * size * 0.6;
        let y = (rng(seed) - 0.5) * size * 0.8;
        let fill = if x > size * 0.3 || y > size * 0.2 {
            lit[0]
        } else if rng(seed) > 0.4 {
            lit[1]
        } else {
            lit[2]
        };
        dabs.push(Dab {
            az: az + x * across,
            el: (el + y).min(89.0),
            r: size * (0.5 + 0.4 * rng(seed)),
            base: -1.0,
            fill,
        });
    }
}

fn clear_sky() -> Sky {
    let mut seed = 0x0051_A1A5;
    let mut dabs = Vec::new();
    let lit = [
        [252.0, 249.0, 240.0],
        [222.0, 226.0, 236.0],
        [176.0, 186.0, 210.0],
        [138.0, 148.0, 182.0],
    ];
    // a wet-season afternoon: cumulus all round, small and low far off, a few towers nearer
    for i in 0..22 {
        let az = -180.0 + i as f32 * 16.4 + (rng(&mut seed) - 0.5) * 10.0;
        let dist = 14.0 + 34.0 * rng(&mut seed);
        let tower = if rng(&mut seed) > 0.7 { 1.0 } else { 0.35 };
        cumulus(&mut dabs, &mut seed, az, dist, tower, lit);
    }
    // three near towers that fill the opening view
    // and towers nearer, all round, so every way the walker turns has its clouds in the mirror
    for (az, dist, tower) in [
        (-11.0, 12.0, 1.0),
        (14.0, 17.0, 0.8),
        (-42.0, 13.0, 0.9),
        (48.0, 14.0, 1.0),
        (82.0, 19.0, 0.7),
        (118.0, 13.0, 0.9),
        (175.0, 15.0, 1.0),
        (-150.0, 12.0, 0.8),
        (-100.0, 16.0, 1.0),
        (-70.0, 21.0, 0.6),
    ] {
        cumulus(&mut dabs, &mut seed, az, dist, tower, lit);
    }
    // and fair-weather puffs overhead, which the water at the walker's feet mirrors
    for i in 0..90 {
        let az = -180.0 + i as f32 * 4.0 + (rng(&mut seed) - 0.5) * 6.0;
        let el = 24.0 + 50.0 * rng(&mut seed).powf(1.4);
        puff(&mut dabs, &mut seed, az, el, lit);
    }
    Sky {
        zenith: [22.0, 56.0, 146.0],
        horizon: [200.0, 214.0, 230.0],
        dabs,
        hills: hills(false),
    }
}

fn storm_sky() -> Sky {
    let mut seed = 0x0057_0A11;
    let mut dabs = Vec::new();
    let lit = [
        [178.0, 182.0, 192.0],
        [142.0, 146.0, 160.0],
        [110.0, 114.0, 130.0],
        [82.0, 86.0, 102.0],
    ];
    for i in 0..30 {
        let az = -180.0 + i as f32 * 12.0 + (rng(&mut seed) - 0.5) * 8.0;
        let dist = 4.0 + 18.0 * rng(&mut seed);
        cumulus(&mut dabs, &mut seed, az, dist, 1.0, lit);
    }
    Sky {
        zenith: [74.0, 82.0, 100.0],
        horizon: [158.0, 162.0, 170.0],
        dabs,
        hills: hills(true),
    }
}

/// The salar's rim: Tunupa to the north-east of the view, a low far range all round, Incahuasi to the left.
fn hills(storm: bool) -> Vec<Hill> {
    let k = if storm { 0.7 } else { 1.0 };
    let c = |r: f32, g: f32, b: f32| [r * k, g * k, b * k];
    let mut v = vec![
        Hill {
            az: 9.0,
            half_width: 14.0,
            height: 4.2,
            fill: c(124.0, 116.0, 142.0),
            streak: Some((c(152.0, 128.0, 124.0), 0.62)),
        },
        Hill {
            az: -12.0,
            half_width: 3.0,
            height: 0.9,
            fill: c(84.0, 82.0, 78.0),
            streak: None,
        },
    ];
    let mut seed = 0x0000_7E11;
    for i in 0..14 {
        v.push(Hill {
            az: -180.0 + i as f32 * 26.0 + rng(&mut seed) * 12.0,
            half_width: 10.0 + rng(&mut seed) * 14.0,
            height: 0.4 + rng(&mut seed) * 0.8,
            fill: c(150.0, 150.0, 178.0),
            streak: None,
        });
    }
    // the far range first, so the near hills paint over it
    v.rotate_left(2);
    v
}

/// Angular distance between two directions given in degrees.
#[cfg(test)]
fn apart(az0: f32, el0: f32, az1: f32, el1: f32) -> f32 {
    let (a0, e0, a1, e1) = (
        az0.to_radians(),
        el0.to_radians(),
        az1.to_radians(),
        el1.to_radians(),
    );
    let c = e0.sin() * e1.sin() + e0.cos() * e1.cos() * (a0 - a1).cos();
    c.clamp(-1.0, 1.0).acos().to_degrees()
}

fn wrap(a: f32) -> f32 {
    (a + 540.0).rem_euclid(360.0) - 180.0
}

impl Sky {
    /// One row of the painting (elevation `el` in degrees), `W` texels round from azimuth -180: the band's
    /// fill, then each hill and each dab laid over it in turn, as the paint program would, a span at a time.
    fn row(&self, el: f32, out: &mut [Rgb]) {
        let n = out.len();
        let i = BANDS
            .iter()
            .position(|&b| el >= b)
            .unwrap_or(BANDS.len() - 1);
        let t = i as f32 / (BANDS.len() - 1) as f32;
        out.fill(lerp3(self.zenith, self.horizon, t.powf(1.3)));
        let az_of = |x: usize| (x as f32 + 0.5) / n as f32 * 360.0 - 180.0;
        // the texels whose centres lie within `half` degrees of azimuth `az`, wrapping round
        let span = |az: f32, half: f32| {
            let lo = ((az - half + 180.0) / 360.0 * n as f32 - 0.5).ceil() as i64;
            let hi = ((az + half + 180.0) / 360.0 * n as f32 - 0.5).floor() as i64;
            (lo..=hi.min(lo + n as i64 - 1)).map(move |x| x.rem_euclid(n as i64) as usize)
        };
        // the hills, each a flat fill over the sky
        for h in &self.hills {
            if el >= h.height {
                continue;
            }
            for x in span(h.az, h.half_width) {
                let az = az_of(x);
                let d = wrap(az - h.az).abs();
                let f = d / h.half_width;
                // a volcano's profile: concave flanks rising to a broad, worn summit
                let top = h.height * (1.0 - f.powf(0.6)).max(0.0).powf(1.6).min(0.82) / 0.82;
                if el < top {
                    out[x] = h.fill;
                    if let Some((s, w)) = h.streak {
                        // ochre bands run down the flank in a few broad strokes
                        let k = ((wrap(az - h.az) * 1.7).sin() * 0.5 + 0.5) * (el / top);
                        if k > w {
                            out[x] = s;
                        }
                    }
                }
            }
        }
        // each dab: the azimuths along this row within its radius of its centre
        let (se, ce) = (el.to_radians().sin(), el.to_radians().cos());
        for d in &self.dabs {
            if el < d.base || (el - d.el).abs() >= d.r {
                continue;
            }
            let (s0, c0) = (d.el.to_radians().sin(), d.el.to_radians().cos());
            let c = (d.r.to_radians().cos() - se * s0) / (ce * c0).max(1e-6);
            let half = if c <= -1.0 {
                180.0
            } else {
                c.min(1.0).acos().to_degrees()
            };
            for x in span(d.az, half) {
                out[x] = d.fill;
            }
        }
    }
}

/// The two skies painted into one picture, row by row, so the work can be spread over frames (`Toy::warm`).
pub struct Painting {
    skies: [Sky; 2],
    row: usize,
    /// the three separations, one byte each, and a fourth unused
    pub texels: Vec<u8>,
    pub done: bool,
}

impl Default for Painting {
    fn default() -> Self {
        Painting::new()
    }
}

impl Painting {
    pub fn new() -> Painting {
        Painting {
            skies: [clear_sky(), storm_sky()],
            row: 0,
            texels: vec![255; W * H * 2 * 4],
            done: false,
        }
    }

    /// Paints `rows` more rows; true once every row is painted.
    pub fn work(&mut self, rows: usize) -> bool {
        if self.done {
            return true;
        }
        let end = (self.row + rows).min(H * 2);
        let mut line = vec![[0.0f32; 3]; W];
        for y in self.row..end {
            let (sky, yy) = if y < H { (0, y) } else { (1, y - H) };
            let el = 90.0 - (yy as f32 + 0.5) / H as f32 * 90.0;
            self.skies[sky].row(el, &mut line);
            for (x, c) in line.iter().enumerate() {
                let o = (y * W + x) * 4;
                for k in 0..3 {
                    self.texels[o + k] = c[k].round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        self.row = end;
        self.done = self.row >= H * 2;
        self.done
    }

    /// One row of a separation-averaged sky (0 clear), as brightness 0..1 across azimuth: the stored function
    /// the sound's oscillators read (sound.rs). `el` in degrees.
    pub fn row(&self, sky: usize, el: f32) -> Vec<f32> {
        let y = (((90.0 - el) / 90.0 * H as f32) as usize).min(H - 1) + sky.min(1) * H;
        (0..W)
            .map(|x| {
                let o = (y * W + x) * 4;
                self.texels
                    .get(o..o + 3)
                    .map(|p| (p[0] as f32 + p[1] as f32 + p[2] as f32) / 765.0)
                    .unwrap_or(0.5)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row painted a span at a time lays each dab exactly where its texels' centres lie within its radius.
    #[test]
    fn spans_match_the_dabs() {
        let sky = clear_sky();
        let mut line = vec![[0.0f32; 3]; W];
        for el in [3.3f32, 17.0, 41.0, 66.0, 83.0] {
            sky.row(el, &mut line);
            for (x, got) in line.iter().enumerate() {
                let az = (x as f32 + 0.5) / W as f32 * 360.0 - 180.0;
                let want = sky
                    .dabs
                    .iter()
                    .rev()
                    .find(|d| el >= d.base && apart(az, el, d.az, d.el) < d.r)
                    .map(|d| d.fill);
                if let Some(w) = want {
                    // the boundary itself may fall either side by rounding
                    let edge = sky
                        .dabs
                        .iter()
                        .any(|d| (apart(az, el, d.az, d.el) - d.r).abs() < 0.02);
                    assert!(edge || *got == w, "el {el} az {az}");
                }
            }
        }
    }
}
