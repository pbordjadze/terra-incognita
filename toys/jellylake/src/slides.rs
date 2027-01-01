//! The lake behind the medusae: lantern slides painted on glass in transparent colours, as a Victorian
//! lanternist's were (SOURCES.md), and moved the way their mechanical slides moved.
//!
//! - `water`: the fixed slide: the lake's green water deepening down to the pink haze of the chemocline
//!   (the purple sulphur bacteria's layer, 15 m down) and the dark water under it; the limestone banks with
//!   the mangroves' roots and leaves at the top corners; the anemones on the banks below the surface; the
//!   silvered underside of the surface. Brushed in horizontal strokes, the pigment settling in its grain.
//! - `rays`: a rackwork slide: the sun's shafts scraped out of a pale wash on a round glass that a pinion
//!   turns and slides with the sun (the shader turns it: `lantern.wgsl`).
//! - `grain`: the glass itself (a brush's streaks, settled pigment, motes and hairs), shared by the slips:
//!   the shade's slipping glass, the night's blue glass, the varnish.

use crate::lake::{bank_fracs, CHEMOCLINE, SURFACE};
use crate::trace::{fbm, hash, noise2, Glass};

/// The water slide's width in texels (its height follows the screen's shape).
pub const WATER_W: usize = 560;
pub const RAYS: [usize; 2] = [1024, 128];
pub const GRAIN: usize = 512;

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The colour of the lake's water at depth `v` (fraction of the screen's height): what the wash lets
/// through.
fn water_colour(v: f32) -> [f32; 3] {
    let surface = [0.92, 0.98, 0.9];
    let mid = [0.76, 0.9, 0.82];
    let deep = [0.58, 0.75, 0.74];
    let pink = [0.86, 0.6, 0.7];
    let under = [0.3, 0.17, 0.27];
    let d = (v - SURFACE) / (CHEMOCLINE - SURFACE);
    let mut c = mix3(surface, mid, smooth(0.0, 0.45, d));
    c = mix3(c, deep, smooth(0.45, 0.96, d));
    c = mix3(
        c,
        pink,
        smooth(0.94, 0.99, d) * (1.0 - smooth(1.01, 1.06, d)),
    );
    mix3(c, under, smooth(1.01, 1.1, d))
}

/// The fixed slide, `w` by `h` texels: a row at a time, so the painting can be split (`WaterPainting`).
fn water_row(g: &mut Glass, y: usize) {
    let (w, h) = (g.w, g.h);
    let v = (y as f32 + 0.5) / h as f32;
    let aspect = h as f32 / w as f32;
    for x in 0..w {
        let u = (x as f32 + 0.5) / w as f32;
        // the wash, brushed in long horizontal strokes, its pigment settling in the glass's grain
        // (the strokes run a little aslant, as a hand sweeps, and each dries with a darker tide-line)
        let (su, sv) = (u + v * 0.35 * aspect, v - u * 0.05);
        let stroke = noise2(7, su * 2.4, sv * 34.0) * 0.6 + noise2(8, su * 7.0, sv * 90.0) * 0.4;
        let settle = hash(x as u32 * 7919 + y as u32, 3);
        // the bacteria's layer is a haze, thicker in some places than others, never a ruled band
        let haze =
            (noise2(21, u * 2.2, v * 3.0) - 0.5) * 0.05 * smooth(SURFACE + 0.4, CHEMOCLINE, v);
        let mut c = water_colour(v + (stroke - 0.5) * 0.012 + haze);
        let tide = 1.0 - 0.07 * (1.0 - ((stroke - 0.5).abs() / 0.018).min(1.0));
        let k = (0.88 + 0.16 * stroke - 0.05 * (settle - 0.5)) * tide;
        c = [c[0] * k, c[1] * k, c[2] * k];
        if v < SURFACE {
            // the underside of the surface, silvered by the water it reflects, wrinkled by ripples
            // drawn as the lanternist would: a pale wash crossed by a few wavering pen lines
            c = mix3(
                [0.72, 0.84, 0.8],
                [0.9, 0.96, 0.92],
                smooth(0.0, SURFACE, v),
            );
            // a few ripples, each a brushstroke that swells, thins and lifts off the glass
            let wave = v / SURFACE * 7.0
                + 0.5 * (u * 9.0 + v * 30.0).sin()
                + 0.8 * noise2(13, u * 4.0, v * 6.0);
            let line = 1.0 - ((wave.fract() - 0.5).abs() / 0.09).min(1.0);
            let lift = smooth(0.35, 0.65, noise2(14, u * 6.0, wave.floor() * 3.1));
            c = mix3(c, [0.55, 0.68, 0.64], 0.45 * line * lift);
        }
        g.lay(x, y, c, 1.0);
        banks(g, x, y, u, v, aspect);
    }
}

/// The banks, their roots and leaves, and the anemones on them.
fn banks(g: &mut Glass, x: usize, y: usize, u: f32, v: f32, aspect: f32) {
    let rough = (fbm(21, u * 6.0, v * 6.0 * aspect) - 0.5) * 0.04;
    let (l0, r0) = bank_fracs(v);
    let (left, right) = (l0 + rough * 0.5, r0 + rough * 0.5);
    // limestone, laid in its beds: pale grey-ochre with darker strata
    let beds = 0.94 + 0.06 * (v * 60.0 * aspect + fbm(25, u * 8.0, v * 30.0) * 9.0).sin();
    let rock = [0.74 * beds, 0.72 * beds, 0.58 * beds];
    let edge = 0.012;
    for (inside, dist) in [(u < left, left - u), (u > right, u - right)] {
        if inside {
            let tone = 0.75 + 0.35 * fbm(23, u * 20.0, v * 20.0 * aspect);
            g.lay(x, y, [rock[0] * tone, rock[1] * tone, rock[2] * tone], 0.85);
            if dist < edge {
                // the bank's outline, drawn with the brush's tip
                g.lay(x, y, [0.25, 0.2, 0.15], 0.6 * (1.0 - dist / edge));
            }
        }
    }
    anemones(g, x, y, u, v, aspect, left, right);
    canopy(g, x, y, u, v, aspect);
    // the mangroves' roots down the banks into the water
    let roots = ((u * 90.0 + v * 8.0).sin()).abs();
    if v > SURFACE * 0.5
        && v < SURFACE + 0.06
        && (u < left + 0.035 || u > right - 0.035)
        && roots < 0.14
    {
        g.lay(x, y, [0.24, 0.2, 0.15], 0.75);
    }
}

/// The anemones: small pale cups with a crown of tentacles, scattered on the banks under the surface.
#[allow(clippy::too_many_arguments)] // the texel and the banks there
fn anemones(g: &mut Glass, x: usize, y: usize, u: f32, v: f32, aspect: f32, left: f32, right: f32) {
    // the anemones: small pale cups with a crown of tentacles, scattered on the banks under the surface,
    // thickest on the east
    for (bank, side) in [(left, 1.0f32), (right, -1.0)] {
        if !(SURFACE + 0.01..SURFACE + 0.24).contains(&v) {
            continue;
        }
        let du = (u - bank) * side;
        if !(-0.03..0.02).contains(&du) {
            continue;
        }
        let rows = 46.0 * aspect;
        let cell = (v * rows).floor();
        let k = cell as u32 * 31 + (side > 0.0) as u32;
        let dense = if side < 0.0 { 0.7 } else { 0.4 };
        if hash(k, 41) > dense {
            continue;
        }
        // its place on the rock: a little in from the bank's edge, jittered
        let cu = -0.006 - 0.01 * hash(k, 43);
        let cv = (cell + 0.3 + 0.4 * hash(k, 45)) / rows;
        let (dx, dy) = ((du - cu) / 0.01, (v - cv) * rows * 1.6);
        let r2 = dx * dx + dy * dy;
        if r2 < 1.0 {
            g.lay(x, y, [0.95, 0.8, 0.7], 0.75);
            if r2 > 0.55 {
                g.lay(x, y, [0.4, 0.25, 0.2], 0.6);
            }
        } else if r2 < 3.2 {
            // tentacles: short spokes out from the cup toward the water
            let ang = dy.atan2(dx * side);
            if ang.abs() < 1.3 && (ang * 9.0 + k as f32).sin() > 0.75 {
                g.lay(x, y, [0.85, 0.65, 0.55], 0.55);
            }
        }
    }
}

/// The forest leaning out over the water from both banks.
fn canopy(g: &mut Glass, x: usize, y: usize, u: f32, v: f32, aspect: f32) {
    // the forest on the limestone, leaning out over the water from both banks: the trees whose shade
    // the medusae turn back from. Leaf masses dabbed in two greens, darker underneath, a trunk or two.
    if v < SURFACE + 0.004 {
        let up = 1.0 - v / SURFACE;
        let reach = 0.07 + 0.2 * up.powf(0.8) + (fbm(33, u * 4.0, v * 9.0 * aspect) - 0.5) * 0.12;
        let edge = u.min(1.0 - u);
        let clump = fbm(31, u * 26.0, v * 26.0 * aspect);
        if edge < reach && clump > 0.3 + 0.3 * (edge / reach).powi(3) {
            let under = smooth(0.0, 0.6, 1.0 - up);
            let leaf = mix3(
                [0.36, 0.5, 0.28],
                [0.17, 0.27, 0.16],
                under * 0.7 + (0.55 - clump).max(0.0),
            );
            g.lay(x, y, leaf, 0.93);
            if clump < 0.34 {
                g.lay(x, y, [0.12, 0.18, 0.1], 0.5);
            }
        }
        let trunk = ((edge - 0.03 - up * 0.05) * 160.0).abs();
        if trunk < 1.0 && edge < 0.12 {
            g.lay(x, y, [0.22, 0.17, 0.12], 0.85);
        }
    }
}

/// Rows of a painted slide read out as RGBA8 in one warm slice (the water's 1,214 rows at once were 4 ms).
const READ_ROWS: usize = 128;

/// A slide's glass read out as RGBA8 (`disc::rgba`'s bytes) `READ_ROWS` rows a slice, once it is painted:
/// true once all of it is.
fn read_out(glass: &Glass, rgba: &mut Vec<u8>) -> bool {
    let done = rgba.len() / 4 / glass.w;
    let end = (done + READ_ROWS).min(glass.h);
    crate::disc::rgba_rows(glass, done..end, rgba);
    end >= glass.h
}

/// The water slide, painted a band of rows at a time, then read out as RGBA8 (`rgba`) a band at a time.
pub struct WaterPainting {
    pub glass: Glass,
    pub rgba: Vec<u8>,
    next: usize,
}

impl WaterPainting {
    pub fn new(aspect: f32) -> WaterPainting {
        let h = ((WATER_W as f32 * aspect).round() as usize).clamp(64, 4096);
        WaterPainting {
            glass: Glass::clear(WATER_W, h),
            rgba: Vec::new(),
            next: 0,
        }
    }

    /// Paints the next rows, or once they are all painted reads the next band out; true once the slide is
    /// painted and read out.
    pub fn step(&mut self, rows: usize) -> bool {
        if self.next >= self.glass.h {
            return read_out(&self.glass, &mut self.rgba);
        }
        let end = (self.next + rows).min(self.glass.h);
        for y in self.next..end {
            water_row(&mut self.glass, y);
        }
        self.next = end;
        false
    }
}

/// The rackwork slide's glass, unrolled: across, the angle from the sun (-70..70 degrees); down, the
/// distance from it. A pale wash with the shafts scraped out of it, painted a band of rows at a time (the toy's warm slices: the whole glass at once
/// took 15 to 25 ms here, past the kit's 25 ms slice on a busy runner).
pub struct RaysPainting {
    pub glass: Glass,
    pub rgba: Vec<u8>,
    shafts: Vec<(f32, f32, f32)>,
    next: usize,
}

impl Default for RaysPainting {
    fn default() -> Self {
        RaysPainting::new()
    }
}

impl RaysPainting {
    pub fn new() -> RaysPainting {
        let [w, h] = RAYS;
        let shafts = (0..46)
            .map(|i| {
                let a = hash(i, 1) * 2.0 - 1.0;
                let width = 0.003 + 0.012 * hash(i, 2) * hash(i, 2);
                let strength = 0.35 + 0.65 * hash(i, 3);
                (a, width, strength)
            })
            .collect();
        RaysPainting {
            glass: Glass::clear(w, h),
            rgba: Vec::new(),
            shafts,
            next: 0,
        }
    }

    /// Paints the next rows, or once they are all painted reads the next band out; true once the slide is
    /// painted and read out.
    pub fn step(&mut self, rows: usize) -> bool {
        let [w, h] = RAYS;
        if self.next >= h {
            return read_out(&self.glass, &mut self.rgba);
        }
        let end = (self.next + rows).min(h);
        for y in self.next..end {
            let r = y as f32 / h as f32;
            for x in 0..w {
                // the glass's unrolled width tiles: shafts near one end come round at the other
                let a = x as f32 / w as f32 * 2.0 - 1.0;
                let mut clear: f32 = 0.0;
                for &(sa, sw, ss) in &self.shafts {
                    let gap = (a - sa).abs();
                    let d = gap.min(2.0 - gap) / sw;
                    if d < 1.0 {
                        // scraped with a blade: firm at the middle, ragged at its edges, fading as it goes down
                        let rag = noise2(51, a * 300.0, r * 12.0);
                        clear =
                            clear.max(ss * (1.0 - d * d) * (0.75 + 0.25 * rag) * (1.0 - r * 0.85));
                    }
                }
                let wash = 0.84 + 0.04 * noise2(53, a * 40.0, r * 30.0);
                let t = wash + (1.0 - wash) * clear;
                self.glass.lay(x, y, [t, t, t * 0.97], 1.0);
            }
        }
        self.next = end;
        false
    }
}

/// The glass's grain, tiling: r a brush's streaky load, g the settled pigment's speckle, b motes and hairs.
pub fn grain() -> Vec<u8> {
    let n = GRAIN;
    let mut v = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (u, w) = (x as f32 / n as f32, y as f32 / n as f32);
            // tiling: blend the noise with itself shifted a period
            let tile = |s: u32, fx: f32, fy: f32| {
                let a = fbm(s, u * fx, w * fy);
                let b = fbm(s, (u - 1.0) * fx, w * fy);
                let c = fbm(s, u * fx, (w - 1.0) * fy);
                let d = fbm(s, (u - 1.0) * fx, (w - 1.0) * fy);
                (a * (1.0 - u) + b * u) * (1.0 - w) + (c * (1.0 - u) + d * u) * w
            };
            let streak = tile(61, 4.0, 48.0);
            let speck = hash(x as u32 * 4099 + y as u32, 63);
            let mote = if hash(x as u32 * 131 + y as u32 * 7, 65) > 0.9993 {
                1.0
            } else {
                0.0
            };
            let i = (y * n + x) * 4;
            v[i] = (streak * 255.0) as u8;
            v[i + 1] = (speck * 255.0) as u8;
            v[i + 2] = (mote * 255.0) as u8;
            v[i + 3] = 255;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rays slide in its warm slices' bands is the slide painted in one go, and so is its read-out.
    #[test]
    fn the_rays_in_bands_are_the_rays_in_one_go() {
        let mut banded = RaysPainting::new();
        while !banded.step(4) {}
        let mut whole = RaysPainting::new();
        assert!(!whole.step(RAYS[1]));
        assert_eq!(banded.glass.t, whole.glass.t);
        assert_eq!(banded.rgba, crate::disc::rgba(&whole.glass));
    }

    /// The water slide, painted and read out in its warm slices' bands, is the slide painted and read out
    /// whole.
    #[test]
    fn the_water_in_bands_is_the_water_in_one_go() {
        let mut banded = WaterPainting::new(2.17);
        while !banded.step(4) {}
        let mut whole = WaterPainting::new(2.17);
        assert!(!whole.step(4096));
        assert_eq!(banded.glass.t, whole.glass.t);
        assert_eq!(banded.rgba, crate::disc::rgba(&whole.glass));
    }

    #[test]
    fn the_water_deepens_and_the_haze_is_pink() {
        let top = water_colour(SURFACE + 0.01);
        let deep = water_colour(CHEMOCLINE - 0.1);
        assert!(top[1] > deep[1]);
        let haze = water_colour(CHEMOCLINE + 0.01);
        assert!(haze[0] > haze[1]);
    }
}
