//! The background, painted as *Argonauts*' backgrounds were: grey airbrushed through cut paper masks
//! (friskets) onto white board, so every form has one crisp edge, where the mask was cut, and a soft fall of
//! spray away from it, darkest at the edge; then a few lines in grey pen. Each pass here is one frisket cut
//! along a contour of the land (`view.rs`) and one sweep of the airbrush along it: the droplets that land on
//! a spot of board are counted (a Poisson draw of the sweep's density there), and each droplet darkens the
//! board a little, so the spray's grain is the droplets' own. Painted a band of rows at a time, at open
//! (`Toy::warm`), at half the screen's resolution, as the board was painted larger than the frame.

use crate::raster::Sheet;
use crate::view::{self, far_ridge, fore, mid_ridge, near_ridge, shore, sm, View, HORIZON, TOWN};

/// One droplet's darkening of the board, and the board's own white.
const DROP: f32 = 0.034;
const BOARD: f32 = 0.95;
/// The airbrush's paint: a lamp-black wash.
const PAINT: f32 = 0.07;

pub struct Board {
    pub w: usize,
    pub h: usize,
    /// the picture's lens, in board pixels
    view: View,
    /// tones, then pen work over them
    pub sheet: Sheet,
    /// where the land is (cloud shadows fall only there), found as each row is sprayed
    land: Vec<u8>,
    /// rows sprayed so far
    row: usize,
    pub done: bool,
}

/// A hash of a board pixel and a pass to a number in 0..1.
fn hash(x: u32, y: u32, k: u32) -> f32 {
    let mut h = x
        .wrapping_mul(0x8da6_b343)
        .wrapping_add(y.wrapping_mul(0xd816_3841))
        .wrapping_add(k.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// How many droplets of a sweep with density `lam` land on one pixel (a Poisson draw), counted in droplets
/// of `DROP`'s darkness. A board pixel is about a millimetre of the board, which takes several of the
/// airbrush's finer droplets, each a third as dark: the count is drawn for those and given back in `DROP`s.
fn droplets(lam: f32, x: u32, y: u32, k: u32) -> f32 {
    const FINE: f32 = 3.0;
    fine(lam * FINE, x, y, k) / FINE
}

fn fine(lam: f32, x: u32, y: u32, k: u32) -> f32 {
    if lam <= 0.0 {
        return 0.0;
    }
    let u1 = hash(x, y, k * 2 + 1).max(1e-6);
    if lam < 10.0 {
        // Knuth's: multiply uniforms until under e^-lam
        let l = (-lam).exp();
        let mut p = 1.0;
        let mut n = 0.0;
        let mut i = 0;
        loop {
            p *= hash(x, y, k * 31 + 7 + i).max(1e-6);
            if p < l || i > 40 {
                return n;
            }
            n += 1.0;
            i += 1;
        }
    }
    let u2 = hash(x, y, k * 2 + 2);
    let g = (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos();
    (lam + lam.sqrt() * g).round().max(0.0)
}

/// Slow, wandering variation (fields, groves): a few sines.
fn wander(a: f64, b: f64) -> f64 {
    ((a * 37.0 + b * 11.0).sin() * (b * 90.0 + a * 5.0).cos() + (a * 83.0 - b * 41.0).sin() * 0.5)
        / 1.5
}

impl Board {
    /// A board for a screen of `px` pixels, `ppp` a point.
    pub fn new(px: [u32; 2], ppp: f64) -> Board {
        let k = 2.0;
        let w = ((px[0] as f64 / k).round() as usize).max(8);
        let h = ((px[1] as f64 / k).round() as usize).max(8);
        let pts = View::of(px[0] as f64 / ppp, px[1] as f64 / ppp);
        // the same lens, in board pixels
        let s = w as f64 / pts.w;
        let view = View {
            w: w as f64,
            h: h as f64,
            cx: pts.cx * s,
            cy: pts.cy * s,
            f: pts.f * s,
        };
        Board {
            w,
            h,
            view,
            sheet: Sheet::new(w, h),
            land: vec![0; w * h],
            row: 0,
            done: false,
        }
    }

    /// Whether every row is sprayed (the pen work may be left).
    pub fn sprayed(&self) -> bool {
        self.row >= self.h
    }

    /// Sprays one band of rows (every pass over them); true when the board is painted, pen work and all.
    pub fn slice(&mut self, rows: usize) -> bool {
        if self.done {
            return true;
        }
        if self.row >= self.h {
            // the pen work, in a slice of its own once every row is sprayed
            self.pen();
            self.done = true;
            return true;
        }
        let end = (self.row + rows).min(self.h);
        for y in self.row..end {
            for x in 0..self.w {
                let tone = self.spray(x, y);
                self.sheet.px[y * self.w + x] = [tone, 1.0];
                let (a, b) = self.view.ab([x as f64 + 0.5, y as f64 + 0.5]);
                self.land[y * self.w + x] = match view::land_at(a, b) {
                    Some(view::Land::Ridge(z)) if z > 5000.0 => 0,
                    Some(_) => 255,
                    None => 0,
                };
            }
        }
        self.row = end;
        false
    }

    /// One pixel's tone after every pass of the airbrush.
    fn spray(&self, x: usize, y: usize) -> f32 {
        let (a, b) = self.view.ab([x as f64 + 0.5, y as f64 + 0.5]);
        let (xu, yu) = (x as u32, y as u32);
        let mut tone = BOARD;
        let mut pass = |k: u32, lam: f64| {
            let n = droplets(lam as f32, xu, yu, k);
            let c = 1.0 - (1.0 - DROP).powf(n);
            tone *= 1.0 - c * (1.0 - PAINT);
        };
        let top = self.view.top_b();
        // the sky: swept along the top edge, the sun's glow masked off with a torn round of paper
        let sun = ((a - 0.30).powi(2) + (b + 0.36).powi(2)).sqrt();
        let glow = 1.0 - 0.75 * (-(sun * sun) / 0.03).exp();
        pass(1, (2.5 + 13.0 * (-(b - top) / 0.22).exp()) * glow);
        // each layer sprayed with the nearer ones masked off, from its own cut edge
        match view::land_at(a, b) {
            None if b > HORIZON => {
                // the sea: darker toward us, the glare under the sun left bare
                let s = shore(a);
                let depth = sm(HORIZON, s, b);
                let glare = (-(a - 0.27).powi(2) / 0.006).exp() * (1.0 - depth).powi(2);
                let swell = 0.5 + 0.5 * (b * 900.0 + (a * 40.0).sin() * 2.0).sin();
                pass(
                    4,
                    (2.0 + 7.0 * depth + 2.0 * swell * depth) * (1.0 - 0.85 * glare),
                );
            }
            None => {}
            Some(view::Land::Ridge(z)) if z > 10000.0 => {
                let f = far_ridge(a);
                pass(2, 3.0 + 8.0 * (-(b - f) / 0.012).exp());
            }
            Some(view::Land::Ridge(z)) if z > 5000.0 => {
                let m = mid_ridge(a);
                pass(3, 6.0 + 12.0 * (-(b - m) / 0.016).exp());
            }
            Some(view::Land::Ridge(_)) => {
                let n = near_ridge(a);
                pass(
                    6,
                    10.0 + 18.0 * (-(b - n) / 0.022).exp() + 3.0 * wander(a, b),
                );
            }
            Some(view::Land::Plain) => {
                // a pale pebble beach left bare, then fields, and the citrus and tea of the lowland in
                // rows of round crowns, each its own small mask sprayed from its top
                let beach = b - shore(a);
                if beach > 0.003 {
                    let fields = wander(a * 1.7, b * 2.3);
                    pass(
                        7,
                        5.0 + 3.0 * fields + 8.0 * (-(beach - 0.003) / 0.010).exp(),
                    );
                    if let Some(from_top) = grove(a, b) {
                        pass(9, 3.0 + 6.0 * (-from_top / 0.28).exp());
                    }
                }
            }
            Some(view::Land::Hill) => {
                let fh = fore(a);
                pass(8, 34.0 + 26.0 * (-(b - fh) / 0.04).exp());
            }
        }
        tone
    }

    /// Pen work over the spray: the edges a pen firms up, the sea's ripples, the lowland's tea rows and
    /// houses, and the hilltop's grass.
    fn pen(&mut self) {
        let v = self.view;
        let pen = 0.30f32;
        let line = |a: f64, b: f64| -> [f32; 2] {
            let p = v.at(a, b);
            [p[0] as f32, p[1] as f32]
        };
        let ha = v.half_a() + 0.02;
        let wpx = (v.w / 600.0) as f32;
        // the near ridge's and the hill's edges, in a fine line
        for (k, (edge, width)) in [(near_ridge as fn(f64) -> f64, 0.8f32), (fore, 1.3)]
            .iter()
            .enumerate()
        {
            let pts: Vec<[f32; 2]> = (0..=200)
                .map(|i| {
                    let a = -ha + 2.0 * ha * i as f64 / 200.0;
                    line(a, edge(a))
                })
                .filter(|p| k == 1 || p[1] < (v.cy + shore(0.0) * v.f) as f32)
                .collect();
            self.sheet.stroke(&pts, width * wpx * 1.4, 0.3, false, pen);
        }
        // the sea's ripples: short pen strokes, closer together far off
        let mut r = 1u32;
        for i in 0..220 {
            r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let u = (r >> 8) as f64 / (1u32 << 24) as f64;
            let a = -ha + 2.0 * ha * hash(i, 3, 9) as f64;
            let s = shore(a);
            let b = HORIZON + (s - HORIZON) * u.powf(1.6);
            if b > near_ridge(a) - 0.002 || b > s - 0.003 {
                continue;
            }
            let len = 0.006 + 0.03 * (b - HORIZON) / (s - HORIZON);
            let pts: Vec<[f32; 2]> = (0..6)
                .map(|k| {
                    let t = k as f64 / 5.0;
                    line(a + len * t, b + 0.0012 * (t * 6.0).sin() * (b / s))
                })
                .collect();
            self.sheet.stroke(&pts, 0.9 * wpx, 0.8, false, 0.42);
        }
        self.lowland(&line, ha, wpx);
        self.framing(&line, ha, wpx);
        self.town(&line, wpx);
    }

    /// Tea rows on the lowland's slopes and villages of white houses with dark roofs.
    fn lowland(&mut self, line: &impl Fn(f64, f64) -> [f32; 2], ha: f64, wpx: f32) {
        // villages: a house a white block with a dark roof
        for i in 0..16u32 {
            let a = -ha + 2.0 * ha * hash(i, 4, 6) as f64;
            let s = shore(a);
            let fh = fore(a);
            let b = s + 0.01 + (fh - s - 0.03) * (hash(i, 5, 6) as f64).powf(1.8);
            if b < near_ridge(a) + 0.005 {
                continue;
            }
            let near = ((b - s) / (fh - s)) as f32;
            let hw = 0.002 + 0.004 * near as f64;
            let hh = hw * 1.1;
            let body = [
                line(a - hw, b),
                line(a + hw, b),
                line(a + hw, b - hh),
                line(a - hw, b - hh),
            ];
            self.sheet.fill(&body, 0.88);
            let roof = [
                line(a - hw * 1.2, b - hh),
                line(a + hw * 1.2, b - hh),
                line(a, b - hh * 1.9),
            ];
            self.sheet.fill(&roof, 0.22);
            self.sheet.stroke(&body, 0.8 * wpx, 0.0, true, 0.3);
        }
    }

    /// The hilltop's grass and the two trees at the sides: swelling trunks, curling branches, blossom.
    fn framing(&mut self, line: &impl Fn(f64, f64) -> [f32; 2], ha: f64, wpx: f32) {
        for i in 0..70u32 {
            let a = -ha + 2.0 * ha * hash(i, 7, 7) as f64;
            let fh = fore(a);
            let b = fh + 0.004 + 0.12 * (hash(i, 8, 7) as f64).powi(2);
            let lean = (hash(i, 9, 7) as f64 - 0.5) * 0.02;
            let tall = 0.012 + 0.02 * hash(i, 10, 7) as f64;
            let pts: Vec<[f32; 2]> = (0..5)
                .map(|k| {
                    let t = k as f64 / 4.0;
                    line(a + lean * t * t, b - tall * t)
                })
                .collect();
            self.sheet.stroke(&pts, 1.6 * wpx, 0.9, false, 0.14);
        }
    }

    /// Batumi: a few pale towers and a lighthouse on the cape, in the faintest pen.
    fn town(&mut self, line: &impl Fn(f64, f64) -> [f32; 2], wpx: f32) {
        for i in 0..18u32 {
            let a = TOWN.0 + 0.03 + (TOWN.1 - TOWN.0 - 0.06) * hash(i, 1, 14) as f64;
            if a > near_ridge(a).max(-1.0) && near_ridge(a) < HORIZON {
                continue;
            }
            let tall = 0.002 + 0.006 * (hash(i, 2, 14) as f64).powi(2);
            let w = 0.0012;
            let b = HORIZON;
            let pts = [
                line(a - w, b),
                line(a + w, b),
                line(a + w, b - tall),
                line(a - w, b - tall),
            ];
            self.sheet.fill(&pts, 0.84);
            self.sheet.stroke(&pts, 0.5 * wpx, 0.0, true, 0.5);
        }
    }

    /// The board as the camera's texture: tone, and where the land is (cloud shadows fall only there).
    pub fn texels(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.w * self.h * 2);
        for (p, &land) in self.sheet.px.iter().zip(&self.land) {
            out.push((p[0].clamp(0.0, 1.0) * 255.0).round() as u8);
            out.push(land);
        }
        out
    }
}

/// Whether a point of the lowland is in a crown of the groves, and how far down the crown (0 its top):
/// orchards in blocks of about 160 m, their trees 22 m apart in rows, each crown 6 m across and 7 m high,
/// seen in true perspective.
fn grove(a: f64, b: f64) -> Option<f64> {
    let z = (view::EYE - 4.0) / b.max(0.02);
    let x = a * z;
    let sp = 22.0;
    let (ci, cj) = ((x / sp).floor() as i64, (z / sp).floor() as i64);
    let mut best: Option<f64> = None;
    for dj in -1..=2 {
        for di in -1..=1 {
            let (i, j) = (ci + di, cj + dj);
            let (bi, bj) = (
                (i as f64 * sp / 160.0).floor() as i64,
                (j as f64 * sp / 160.0).floor() as i64,
            );
            let block = hash(bi as u32, bj as u32, 77);
            if block > 0.28 || hash(i as u32, j as u32, 81) < 0.12 {
                continue;
            }
            let jit = if block < 0.15 { 0.8 } else { 0.3 };
            let tx = (i as f64 + 0.5 + jit * (hash(i as u32, j as u32, 78) as f64 - 0.5)) * sp;
            let tz = (j as f64 + 0.5 + jit * (hash(i as u32, j as u32, 79) as f64 - 0.5)) * sp;
            let r = 4.0 + 2.5 * hash(i as u32, j as u32, 80) as f64;
            // the crown's centre, a crown's height above the ground
            let ca = tx / tz;
            let cb = (view::EYE - 4.0 - 4.0) / tz;
            let ra = r / tz;
            let d = ((a - ca).powi(2) + ((b - cb) * 1.15).powi(2)).sqrt();
            if d < ra {
                let from_top = (b - (cb - ra)) / (2.0 * ra);
                best = Some(best.map_or(from_top, |f: f64| f.min(from_top)));
            }
        }
    }
    best
}

/// The cels painted with the airbrush, not inked: four cumulus clouds (white paint, their flat bases
/// sprayed grey along a straight frisket) and three drawings of warm air's shimmer (pen). Laid out
/// in one sheet: clouds 256 × 128 in two rows of two, the shimmer 64 × 128 under them.
pub const CLOUD: [usize; 2] = [256, 128];
pub const SHIMMER: [usize; 2] = [64, 128];
pub fn cels() -> Sheet {
    let mut s = cels_sheet();
    for i in 0..CEL_STEPS {
        cels_step(&mut s, i);
    }
    s
}

/// The airbrushed cels' steps: each cloud, then the shimmer (one a warming slice).
pub const CEL_STEPS: usize = 5;

/// The cels' sheet, nothing painted on it yet.
pub fn cels_sheet() -> Sheet {
    Sheet::new(2 * CLOUD[0], 2 * CLOUD[1] + SHIMMER[1])
}

/// Paints step `i` of `CEL_STEPS` on the cels' sheet: cloud `i`, or the shimmer.
pub fn cels_step(s: &mut Sheet, i: usize) {
    if i < 4 {
        cloud(s, i as u32);
    } else {
        shimmer(s);
    }
}

fn cloud(s: &mut Sheet, k: u32) {
    let ox = (k % 2) as f32 * CLOUD[0] as f32;
    let oy = (k / 2) as f32 * CLOUD[1] as f32;
    let base = oy + CLOUD[1] as f32 * 0.80;
    // the puffs, each its own cut-paper round: a back row of small ones heaped on top, then a front
    // row along the flat base, the middle ones taller
    let n = 5 + k as usize % 3;
    let mut puffs = Vec::new();
    for i in 0..n + 1 {
        let u = (i as f32 + 0.2 + 0.6 * hash(i as u32, k, 5)) / (n + 1) as f32;
        let r = 14.0 + 16.0 * (std::f32::consts::PI * u).sin() * (0.6 + 0.4 * hash(i as u32, k, 6));
        let cx = ox + 40.0 + u * (CLOUD[0] as f32 - 80.0);
        let lift = 30.0 + 26.0 * (std::f32::consts::PI * u).sin();
        puffs.push([cx, base - lift - r * 0.5, r]);
    }
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let r = 22.0 + 30.0 * (std::f32::consts::PI * u).sin() * (0.6 + 0.4 * hash(i as u32, k, 2));
        let cx = ox + 22.0 + u * (CLOUD[0] as f32 - 44.0) + 8.0 * (hash(i as u32, k, 3) - 0.5);
        let cy = base - r * (0.65 + 0.25 * hash(i as u32, k, 4));
        puffs.push([cx, cy, r]);
    }
    for y in 0..CLOUD[1] {
        for x in 0..CLOUD[0] {
            let px = ox + x as f32 + 0.5;
            let py = oy + y as f32 + 0.5;
            if py > base {
                continue;
            }
            let mut cover: f32 = 0.0;
            let mut lit: f32 = 0.0;
            // the frontmost puff over this point, how near its rim, and whether one lies behind it
            let mut rim = 0.0f32;
            let mut under = false;
            for (j, p) in puffs.iter().enumerate() {
                let d = ((px - p[0]).powi(2) + (py - p[1]).powi(2)).sqrt();
                if d > p[2] * 1.06 + 1.0 {
                    continue;
                }
                // cut by hand: each round a little out of true
                let th = (py - p[1]).atan2(px - p[0]);
                let r = p[2] * (1.0 + 0.05 * (3.0 * th + j as f32 * 1.7).sin());
                let c = (r - d + 0.5).clamp(0.0, 1.0);
                if c > 0.0 {
                    under = cover > 0.5;
                    rim = (-(r - d).max(0.0) / 6.0).exp();
                    lit = 1.0 - (py - (p[1] - p[2])) / (2.0 * p[2]);
                }
                cover = cover.max(c);
            }
            if cover <= 0.0 {
                continue;
            }
            let up = base - py;
            // a frisket's edge on each front puff where it lies over another: a soft grey rim
            let edge = if under { 4.0 * rim } else { 0.0 };
            let n = droplets(
                18.0 * (-up / 26.0).exp() + 5.0 * (1.0 - lit.clamp(0.0, 1.0)) + edge,
                x as u32,
                y as u32,
                40 + k,
            );
            let tone = 0.97 * (1.0 - (1.0 - (1.0 - DROP).powf(n)) * (1.0 - PAINT));
            let i = (oy as usize + y) * s.w + ox as usize + x;
            s.px[i] = [tone, cover * 0.97];
        }
    }
}

fn shimmer(s: &mut Sheet) {
    for k in 0..3usize {
        let ox = k as f32 * SHIMMER[0] as f32;
        let oy = 2.0 * CLOUD[1] as f32;
        for l in 0..3 {
            let x0 = ox + 16.0 + l as f32 * 16.0;
            let pts: Vec<[f32; 2]> = (0..24)
                .map(|q| {
                    let t = q as f32 / 23.0;
                    let ph = t * 9.0 + k as f32 * 2.1 + l as f32 * 1.3;
                    [
                        x0 + 4.0 * ph.sin() * (0.4 + t),
                        oy + SHIMMER[1] as f32 * (0.95 - 0.88 * t),
                    ]
                })
                .collect();
            s.stroke(&pts, 2.2, 0.9, false, 0.25);
        }
    }
}
