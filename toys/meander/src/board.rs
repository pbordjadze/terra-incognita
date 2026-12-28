//! The storyboard: how deep the sand should lie in every cell of the glass for the picture this
//! drawing wants. Leaf worked "with my storyboard", from a start and an end point and the increments
//! between; here the board is the floodplain as the river leaves it, worked out fresh each drawing, and
//! the hand (`glass`) moves the sand toward it. The board is never shown: only the sand is.
//!
//! In grains: the forest deep enough to stop the lamp, a little thinner where the photograph's
//! forest is paler (old scroll bars, young growth), its real oxbow lakes swept thin, the river cleared
//! to the glass but for a film of grains, a new point bar thin and pale, the lines of an old bend's
//! banks scratched in with a tool.

use crate::sim::dist;
use toy_kit::gpu::textures::Pixels;

/// Grains a unit of the old depth scale (1: the lamp let through as exp(-4.5)).
const G: f32 = 54.0;
/// The channel's film of grains, a new point bar's sand, a clear lake's.
pub const FILM: f32 = 0.3;
/// The thin sand a finger leaves along a cleared edge (the channel's shoulders), grains.
pub const SHOULDER: f32 = 13.0;
const BAR: f32 = 7.0;
const LAKE: f32 = 15.0;
/// A pellet of sand riding the current (a fleck), grains.
pub const PELLET: f32 = 4.0;

/// The glass in the world: cells across and down, metres a cell, and the world point of cell (0, 0)'s
/// corner.
#[derive(Clone, Copy, PartialEq)]
pub struct View {
    pub w: usize,
    pub h: usize,
    pub cell_m: f64,
    pub origin: [f64; 2],
}

impl View {
    pub fn cell(&self, p: [f64; 2]) -> [f64; 2] {
        [
            (p[0] - self.origin[0]) / self.cell_m,
            (p[1] - self.origin[1]) / self.cell_m,
        ]
    }

    pub fn world(&self, x: f64, y: f64) -> [f64; 2] {
        [
            self.origin[0] + x * self.cell_m,
            self.origin[1] + y * self.cell_m,
        ]
    }

    pub fn index(&self, p: [f64; 2]) -> Option<usize> {
        let c = self.cell(p);
        (c[0] >= 0.0 && c[1] >= 0.0 && (c[0] as usize) < self.w && (c[1] as usize) < self.h)
            .then(|| c[1] as usize * self.w + c[0] as usize)
    }
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: usize, y: usize) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xffff) as f32 / 65535.0
}

/// The photograph's ground as depths of sand: the picture lifted a touch out of its haze, then the
/// forest deep, deeper where darker, and the photograph's own lakes (blue over the green) swept thin.
/// `side` metres a side of the sheet, centred on the world's 0.
pub fn ground(view: &View, photo: &Pixels, side: f64) -> Vec<f32> {
    let (pw, ph) = (photo.width as i64, photo.height as i64);
    let px = |x: i64, y: i64| -> [f32; 3] {
        let (x, y) = (x.clamp(0, pw - 1), y.clamp(0, ph - 1));
        let i = ((y * pw + x) * photo.channels as i64) as usize;
        [
            photo.data[i] as f32 / 255.0,
            photo.data[i + 1] as f32 / 255.0,
            photo.data[i + 2] as f32 / 255.0,
        ]
    };
    let reach = ((view.cell_m / side * pw as f64) * 0.5).ceil().max(1.0) as i64;
    let mut out = vec![0.0; view.w * view.h];
    for y in 0..view.h {
        for x in 0..view.w {
            let wpt = view.world(x as f64 + 0.5, y as f64 + 0.5);
            let sx = ((wpt[0] / side + 0.5) * pw as f64) as i64;
            let sy = ((wpt[1] / side + 0.5) * ph as f64) as i64;
            let mut c = [0.0f32; 3];
            let mut n = 0.0;
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let p = px(sx + dx, sy + dy);
                    c = [c[0] + p[0], c[1] + p[1], c[2] + p[2]];
                    n += 1.0;
                }
            }
            let c = c.map(|v| v / n);
            let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
            let c = c.map(|v| ((v - 0.06) * 1.18).clamp(0.0, 1.0));
            let c = c.map(|v| l + (v - l) * 1.15);
            let lum = 0.30 * c[0] + 0.55 * c[1] + 0.15 * c[2];
            let lake = smooth(0.0, 0.06, c[2] - c[1]);
            let forest = 0.17 + 0.48 * smooth(0.40, 0.12, lum);
            let d = forest + (0.12 - forest) * lake;
            out[y * view.w + x] = d * G;
        }
    }
    out
}

/// A soft stroke along a line: within `r` cells of it (its edge `ramp` cells soft) the board is taken
/// toward `depth`, as far as `amount`; only ever thinner (a channel, a lake, a scratch are cleared).
#[allow(clippy::too_many_arguments)] // a stroke: where, how wide, how soft, how deep, how much
pub fn stroke(
    t: &mut [f32],
    view: &View,
    a: [f64; 2],
    b: [f64; 2],
    r: f32,
    ramp: f32,
    depth: f32,
    amount: f32,
) {
    let (a, b) = (view.cell(a), view.cell(b));
    let pad = (r + ramp) as f64 + 1.0;
    let x0 = (a[0].min(b[0]) - pad).floor().max(0.0) as usize;
    let y0 = (a[1].min(b[1]) - pad).floor().max(0.0) as usize;
    let x1 = ((a[0].max(b[0]) + pad).ceil().max(0.0) as usize).min(view.w);
    let y1 = ((a[1].max(b[1]) + pad).ceil().max(0.0) as usize).min(view.h);
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-9);
    for y in y0..y1 {
        for x in x0..x1 {
            let p = [x as f64 + 0.5, y as f64 + 0.5];
            let f = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0);
            let d = dist(p, [a[0] + ab[0] * f, a[1] + ab[1] * f]) as f32;
            let k = (1.0 - smooth(r - ramp, r + ramp, d)) * amount;
            if k > 0.0 {
                let c = y * view.w + x;
                let v = t[c] + (depth - t[c]) * k;
                if v < t[c] {
                    t[c] = v;
                }
            }
        }
    }
}

/// Where the river has been: a new point bar thin and pale on the inside of a bend, greening (deepening)
/// over a decade; and every ten years or so of an old bend's growth a line scratched thin across the
/// forest it grew (the scroll bars), fading as the forest closes over them. `years` the year the river
/// was last in each cell (below `NEVER_YEAR` where it never has), `noise` a little unevenness 0..1 a
/// cell (`noise`).
pub fn deposits(t: &mut [f32], now: f32, years: &[f32], noise: &[f32]) {
    let per = 22.0;
    for (c, (&d, &n)) in years.iter().zip(noise).enumerate() {
        let age = now - d;
        if d < NEVER_YEAR || age < 0.0 {
            continue;
        }
        // the bare bar
        let fresh = 1.0 - smooth(1.0, 10.0, age + n * 3.0);
        if fresh > 0.0 && BAR < t[c] {
            t[c] += (BAR - t[c]) * fresh * 0.8;
        }
        // the lines of equal age, scratched a third thinner
        let off = ((d / per).fract() - 0.5).abs() * per; // years from the line
        let line = 1.0 - smooth(0.6, 1.8, off);
        let fade = 1.0 - smooth(40.0, 190.0, age + n * 20.0);
        t[c] *= 1.0 - 0.33 * line * fade;
    }
}

/// A year before any the river has had (where it has never been).
pub const NEVER_YEAR: f32 = -1.0e8;

/// The unevenness of the sand a cell: a little noise, smooth over four cells or so.
pub fn noise(view: &View) -> Vec<f32> {
    (0..view.w * view.h)
        .map(|c| {
            let (x, y) = ((c % view.w) as f32 / 4.0, (c / view.w) as f32 / 4.0);
            let (ix, iy) = (x.floor() as usize, y.floor() as usize);
            let (fx, fy) = (x.fract(), y.fract());
            let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
            let a = hash(ix, iy) + (hash(ix + 1, iy) - hash(ix, iy)) * fx;
            let b = hash(ix, iy + 1) + (hash(ix + 1, iy + 1) - hash(ix, iy + 1)) * fx;
            a + (b - a) * fy
        })
        .collect()
}

/// A lake as the toy paints it: `line` its crescent; `width` cells across at its middle, tapering to
/// points at both ends; `water` 0..1 how much of the river's water is still in it (cleared like the
/// channel), `marsh` how far it has filled, `fade` how much of it is left.
pub fn lake(
    t: &mut [f32],
    view: &View,
    line: &[[f64; 2]],
    width: f32,
    water: f32,
    marsh: f32,
    fade: f32,
) {
    let n = line.len();
    if n < 2 {
        return;
    }
    let span = (n - 1).max(1) as f32;
    let depth = FILM + (LAKE - FILM) * (1.0 - water);
    let amount = fade * (1.0 - 0.55 * marsh);
    for i in 0..n - 1 {
        let e = (i as f32).min((n - 1 - i) as f32) / (span * 0.22);
        let taper = e.clamp(0.0, 1.0).sqrt();
        let r = (width * 0.5 * taper).max(0.3);
        stroke(t, view, line[i], line[i + 1], r, 1.2, depth, amount);
    }
}

/// A ring drawn in the sand with a fingertip, `r` cells across, thinning the sand by up to `amount`.
pub fn ring(t: &mut [f32], view: &View, at: [f64; 2], r: f32, amount: f32) {
    let c = view.cell(at);
    let pad = r + 3.0;
    let x0 = (c[0] - pad as f64).floor().max(0.0) as usize;
    let y0 = (c[1] - pad as f64).floor().max(0.0) as usize;
    let x1 = ((c[0] + pad as f64).ceil().max(0.0) as usize).min(view.w);
    let y1 = ((c[1] + pad as f64).ceil().max(0.0) as usize).min(view.h);
    for y in y0..y1 {
        for x in x0..x1 {
            let d = dist([x as f64 + 0.5, y as f64 + 0.5], c) as f32;
            let k = (1.0 - smooth(0.4, 1.6, (d - r).abs())) * amount;
            if k > 0.0 {
                let i = y * view.w + x;
                t[i] *= 1.0 - 0.65 * k;
            }
        }
    }
}

/// A pellet of sand at a world point: `PELLET` grains in its cell (the hand pinches it along the
/// channel a cell or two a drawing, so the water is seen to run).
pub fn pellet(t: &mut [f32], view: &View, at: [f64; 2]) {
    if let Some(i) = view.index(at) {
        t[i] = t[i].max(PELLET);
    }
}
