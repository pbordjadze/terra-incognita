//! The glow: the town's light scattered back down to the eye by the air, worked out on a coarse grid of
//! directions (azimuth across, altitude up) each frame and handed to the sky's shader as a small texture.
//!
//! Each projector's upward lumens light the air over it; seen from the eye, its glow is brightest just over its
//! direction on the horizon and fades upward over the angle the haze layer's height makes at its distance
//! (atan(H / D): a near square lights the sky high, a far one only the horizon), spreads sideways over the
//! angle its light spreads to, and falls with distance about as Walker's law has it (D^-2.5). A broad dome of
//! light scattered more than once lies under it all. The whole is scaled once, so that Flagstaff as it is
//! (shielded, amber) gives a sky just over the town of about 19.9 mag/arcsec² from the rise: my reading of
//! what dark-sky surveys report near the town's edge (SOURCES.md); every change from there is the model's.
//!
//! Under a cloud deck the grid's third channel is the deck's own luminance: the ground's and the bare
//! fixtures' upward lumens, each falling on the deck's underside as a Lambertian source's would, and the deck
//! reflecting a share (Kyba et al. 2011: clouds brighten a city's sky many times over).

use crate::optics::{lum, natural};
use crate::town::Town;

pub const GW: usize = 48;
pub const GH: usize = 32;
/// The grid spans az0 ± AZ_SPAN degrees, and ALT_LO..ALT_HI.
pub const AZ_SPAN: f32 = 40.0;
pub const ALT_LO: f32 = -8.0;
pub const ALT_HI: f32 = 64.0;

/// The haze layer's height (m) and the height at which light spreads sideways (m), for the angles above.
const HAZE_M: f32 = 1800.0;
const SPREAD_M: f32 = 2200.0;
/// The share of the glow scattered more than once, laid over the whole sky.
const DOME: f32 = 0.3;
/// The sky over the town as the toy opens, with its old bare lamps lit (my reading: a suburb's sky; Flagstaff's
/// own, shielded and amber, is darker).
const OVER_TOWN_MU: f32 = 19.2;
/// The cloud deck's base above the eye (m) and its reflectance.
const DECK_M: f32 = 1100.0;
const DECK_ALBEDO: f32 = 0.6;
/// The deck is worked out over this many frames, a band of rows each (GH must divide by it).
const DECK_BANDS: u32 = 4;

pub struct Glow {
    pub az0: f32,
    /// per cell (row-major, GW across): the clear sky's glow (cd/m²), the deck's luminance (cd/m²), -, -
    pub cells: Vec<[f32; 4]>,
    scale: f32,
    cols: Vec<f32>,
    frame: u32,
}

/// A grid cell's centre (altitude, azimuth offset), degrees.
fn cell(col: usize, row: usize) -> (f32, f32) {
    let alt = ALT_LO + (row as f32 + 0.5) / GH as f32 * (ALT_HI - ALT_LO);
    let daz = -AZ_SPAN + (col as f32 + 0.5) / GW as f32 * 2.0 * AZ_SPAN;
    (alt, daz)
}

/// Distance classes: a projector's altitude falloff is its class's (so the grid sums cheaply).
const CLASSES: [f32; 7] = [1500.0, 2500.0, 3500.0, 5000.0, 7000.0, 9500.0, 13000.0];

fn class_of(d: f32) -> usize {
    CLASSES
        .iter()
        .position(|&c| d < c * 1.18)
        .unwrap_or(CLASSES.len() - 1)
}

impl Glow {
    pub fn new(az0: f32) -> Glow {
        Glow {
            az0,
            cells: vec![[0.0; 4]; GW * GH],
            scale: 1.0,
            cols: vec![0.0; CLASSES.len() * GW],
            frame: 0,
        }
    }

    /// Scales the model once against the town as it opens (`OVER_TOWN_MU` just over its brightest part).
    pub fn calibrate(&mut self, town: &Town, albedo: f32) {
        self.scale = 1.0;
        self.clear_sky(town, true, albedo, 1.0);
        let row = ((2.0 - ALT_LO) / (ALT_HI - ALT_LO) * GH as f32) as usize;
        let peak = (0..GW)
            .map(|c| self.cells[row * GW + c][0])
            .fold(0.0f32, f32::max);
        let want = lum(OVER_TOWN_MU) - natural(2.0);
        self.scale = if peak > 0.0 { want / peak } else { 1.0 };
    }

    /// The whole grid for the town as it is now: `rule` the shielding rule, `albedo` the ground's, `weight`
    /// how much the eye makes of the lamps' light scattered (1 for amber; more for white, more still to rods),
    /// `deck` how much cloud there is (its luminance is worked out a few times a second while there is any).
    pub fn compute(&mut self, town: &Town, rule: bool, albedo: f32, weight: f32, deck: f32) {
        self.clear_sky(town, rule, albedo, weight);
        self.frame = self.frame.wrapping_add(1);
        // (past sky.wgsl's own line for drawing a deck: the eased cloud never reaches 0 once it has been up,
        // and at `> 0` the deck was worked out for good after the first cloud, unseen)
        if deck > 0.001 {
            // (a quarter of the rows a frame, so each cell is new every fourth frame as before; all of them
            // in one frame was every fourth frame 8 to 12 ms on CI's and a cloud machine's CPU once the deck was
            // lit, against the kit's 8: steam press, perf 4)
            let band = (self.frame % DECK_BANDS) as usize * GH / DECK_BANDS as usize;
            self.deck(
                town,
                rule,
                albedo,
                weight,
                band..band + GH / DECK_BANDS as usize,
            );
        }
    }

    fn clear_sky(&mut self, town: &Town, rule: bool, albedo: f32, weight: f32) {
        self.cols.iter_mut().for_each(|c| *c = 0.0);
        let mut dome = 0.0;
        for (i, p) in town.projectors.iter().enumerate() {
            let u = town.sky_lumens(i, rule, albedo) * weight;
            if u <= 0.0 {
                continue;
            }
            let dkm = p.dist / 1000.0;
            let a = u / (dkm * dkm + 1.0).powf(1.25);
            dome += a;
            let sigma = (SPREAD_M / p.dist.max(1.0)).atan().to_degrees().max(4.0);
            let k = class_of(p.dist);
            let off = crate::camera::wrap(p.az - self.az0);
            for c in 0..GW {
                let d = cell(c, 0).1 - off;
                self.cols[k * GW + c] += a * (-0.5 * d * d / (sigma * sigma)).exp();
            }
        }
        let falls: Vec<f32> = CLASSES
            .iter()
            .map(|&d| (HAZE_M / d).atan().to_degrees().max(3.0))
            .collect();
        for row in 0..GH {
            let alt = cell(0, row).0.max(0.0);
            let f: Vec<f32> = falls.iter().map(|t| (-alt / t).exp()).collect();
            let broad = DOME * dome / GW as f32 * 6.0 * (-alt / 35.0).exp();
            for c in 0..GW {
                let mut b = broad;
                for (k, fk) in f.iter().enumerate() {
                    b += self.cols[k * GW + c] * fk;
                }
                self.cells[row * GW + c][0] = b * self.scale;
            }
        }
    }

    /// The deck's luminance where each ray meets it, over `rows`.
    fn deck(
        &mut self,
        town: &Town,
        rule: bool,
        albedo: f32,
        weight: f32,
        rows: std::ops::Range<usize>,
    ) {
        let ups: Vec<(f32, [f32; 3])> = town
            .projectors
            .iter()
            .enumerate()
            .map(|(i, p)| (town.sky_lumens(i, rule, albedo) * weight, p.at))
            .filter(|(u, _)| *u > 0.0)
            .collect();
        for row in rows {
            for c in 0..GW {
                let (alt, daz) = cell(c, row);
                let alt = alt.max(1.0).to_radians();
                let az = (self.az0 + daz).to_radians();
                let r = DECK_M / alt.tan();
                let at = [az.sin() * r, az.cos() * r];
                let mut e = 0.0;
                for (u, p) in &ups {
                    let dz = (DECK_M - p[2]).max(200.0);
                    let (dx, dy) = (at[0] - p[0], at[1] - p[1]);
                    let d2 = dx * dx + dy * dy + dz * dz;
                    e += u * dz * dz / (std::f32::consts::PI * d2 * d2);
                }
                let l = DECK_ALBEDO * e / std::f32::consts::PI * (-r / 40000.0).exp();
                self.cells[row * GW + c][1] = l;
            }
        }
    }

    /// The clear sky's glow (cd/m²) toward (altitude, azimuth), bilinear.
    pub fn at(&self, alt: f32, az: f32) -> f32 {
        let x = (crate::camera::wrap(az - self.az0) + AZ_SPAN) / (2.0 * AZ_SPAN) * GW as f32 - 0.5;
        let y = (alt - ALT_LO) / (ALT_HI - ALT_LO) * GH as f32 - 0.5;
        let x = x.clamp(0.0, (GW - 1) as f32);
        let y = y.clamp(0.0, (GH - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(GW - 1), (y0 + 1).min(GH - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let g = |c: usize, r: usize| self.cells[r * GW + c][0];
        let top = g(x0, y0) * (1.0 - fx) + g(x1, y0) * fx;
        let bot = g(x0, y1) * (1.0 - fx) + g(x1, y1) * fx;
        top * (1.0 - fy) + bot * fy
    }

    /// The mean glow over the part of the sky the glass shows (for the eye's adaptation).
    pub fn mean_in(&self, half_across: f32, top: f32) -> f32 {
        let mut s = 0.0;
        let mut n = 0.0;
        for row in 0..GH {
            let (alt, _) = cell(0, row);
            if alt < 0.0 || alt > top {
                continue;
            }
            for c in 0..GW {
                if cell(c, row).1.abs() <= half_across {
                    s += self.cells[row * GW + c][0];
                    n += 1.0;
                }
            }
        }
        if n > 0.0 {
            s / n
        } else {
            0.0
        }
    }
}
