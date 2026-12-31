//! Inking a block and pressing it on paper, the long way. The mate "dipped it in ink": a block pressed onto
//! an inked pad takes ink where its face meets the pad's cloth, more where the hand bore down, little at
//! the edges the pad missed; oil ink on ivory or bone beads rather than wets. Pressed on the page, the face
//! meets the paper where it stands proud of the paper's tooth by less than the paper gives under the hand:
//! lightly, only the high places of both, so the grain and the laid lines show; hard, all of the face and
//! the gouge's highest ridges too, the ink squeezed out at the edges. The hand tilts (one side heavier);
//! a hand that slides doubles or smears the impression. Each press takes ink off the block.

use crate::carve::{Block, TEX};
use crate::noise::{tooth, value, Rng};

/// A sheet of paper a stamp is pressed on: its ink and how old the ink is, a pixel. Its tooth is worked out
/// where a stamp lands (`noise::tooth`), as the shader works it out where it is seen.
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    /// ink density a pixel (0..255)
    pub dens: Vec<u8>,
    /// how browned the ink is (0 fresh, 255 old)
    pub age: Vec<u8>,
    /// points a pixel, and where the sheet's first pixel sits on its paper, in points
    pub pt: f32,
    pub origin: [f32; 2],
    /// the pixels changed since the last upload (x0, y0, x1, y1)
    pub dirty: Option<[usize; 4]>,
}

impl Sheet {
    pub fn new(w: usize, h: usize, pt: f32, origin: [f32; 2]) -> Sheet {
        Sheet {
            w,
            h,
            dens: vec![0; w * h],
            age: vec![0; w * h],
            pt,
            origin,
            dirty: None,
        }
    }

    pub fn clear(&mut self) {
        self.dens.fill(0);
        self.age.fill(0);
        self.dirty = Some([0, 0, self.w, self.h]);
    }

    pub(crate) fn mark(&mut self, r: [usize; 4]) {
        self.dirty = Some(match self.dirty {
            None => r,
            Some(d) => [
                d[0].min(r[0]),
                d[1].min(r[1]),
                d[2].max(r[2]),
                d[3].max(r[3]),
            ],
        });
    }
}

/// Dips the block on the pad: `load` how wet the pad is (0..1); the hand's dab lands a little off the
/// block's middle, so the far edges are starved.
pub fn ink(b: &mut Block, load: f32, seed: u64) {
    let mut r = Rng::new(seed ^ 0x1A4C);
    let c = b.center();
    let off = [
        r.signed() * 0.22 * b.w as f32,
        r.signed() * 0.22 * b.h as f32,
    ];
    let reach = 0.62 * (b.w.max(b.h) as f32);
    let s = seed as u32;
    for y in 0..b.h {
        for x in 0..b.w {
            let i = y * b.w + x;
            let hgt = b.height[i];
            if hgt < 0.8 {
                continue;
            }
            let (fx, fy) = (x as f32, y as f32);
            let dx = (fx - c[0] - off[0]) / reach;
            let dy = (fy - c[1] - off[1]) / reach;
            // the cloth's weave, and the pad pressing less far from the dab
            let weave = 0.45
                + 0.2 * ((fx * 1.9).sin() + (fy * 1.9).sin()) * 0.5
                + 0.35 * value(fx * 0.12, fy * 0.12, s);
            let reachd = hgt + 0.012 * weave - 0.05 * (dx * dx + dy * dy);
            let contact = ((reachd - 0.93) / 0.05).clamp(0.0, 1.0);
            let take = match b.stuff {
                crate::designs::Stuff::Wood => 1.0,
                // oil ink on a hard, polished face draws up into beads
                _ => {
                    0.45 + 0.55 * ((value(fx * 0.55, fy * 0.55, s + 7) - 0.3) * 2.2).clamp(0.0, 1.0)
                }
            };
            let add = load * contact * (0.55 + 0.45 * weave) * take;
            b.ink[i] = (b.ink[i] + add * (1.0 - b.ink[i] * 0.4)).min(1.0);
        }
    }
}

/// How a press is made.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    /// the block's middle on the sheet, in pixels
    pub at: [f32; 2],
    /// its turn (radians)
    pub turn: f32,
    /// pixels a texel
    pub scale: f32,
    /// how hard (0..1)
    pub weight: f32,
    /// which way the hand leans, across the block (-1..1 each way)
    pub tilt: [f32; 2],
    /// how far the block slid while down, in pixels (where it landed minus where it lifted)
    pub slip: [f32; 2],
    /// how browned the ink is (0 fresh, 1 old)
    pub age: f32,
}

/// The pixels a press may touch on `sheet` (x0, y0, x1, y1), or None if it misses the sheet.
pub fn extent(sheet: &Sheet, b: &Block, p: &Press) -> Option<[usize; 4]> {
    let (cs, sn) = (p.turn.cos(), p.turn.sin());
    let half = [b.w as f32 * 0.5 * p.scale, b.h as f32 * 0.5 * p.scale];
    let ext = (
        half[0] * cs.abs() + half[1] * sn.abs(),
        half[0] * sn.abs() + half[1] * cs.abs(),
    );
    let sl = p.slip;
    let x0 = (p.at[0] - ext.0 - sl[0].abs() - 2.0).floor().max(0.0) as usize;
    let y0 = (p.at[1] - ext.1 - sl[1].abs() - 2.0).floor().max(0.0) as usize;
    let x1 = ((p.at[0] + ext.0 + sl[0].abs() + 2.0).ceil().max(0.0) as usize).min(sheet.w);
    let y1 = ((p.at[1] + ext.1 + sl[1].abs() + 2.0).ceil().max(0.0) as usize).min(sheet.h);
    (x0 < x1 && y0 < y1).then_some([x0, y0, x1, y1])
}

/// How far the paper gives under the hand at a texel of the block (heights are the face's 0..1).
fn give(b: &Block, p: &Press, lx: f32, ly: f32) -> f32 {
    let c = b.center();
    let n = [(lx - c[0]) / c[0].max(1.0), (ly - c[1]) / c[1].max(1.0)];
    let w = (p.weight * (1.0 + 0.55 * (p.tilt[0] * n[0] + p.tilt[1] * n[1]))).clamp(0.0, 1.6);
    0.001 + 0.05 * w
}

/// Presses `b` on the rows `y0..y1` of `sheet` within `ext` (a press is made a band of rows at a time, so
/// a big stamp never holds up a frame). Returns the ink it left (summed density).
pub fn press_rows(
    sheet: &mut Sheet,
    b: &Block,
    p: &Press,
    ext: [usize; 4],
    y0: usize,
    y1: usize,
) -> f32 {
    let (cs, sn) = (p.turn.cos(), p.turn.sin());
    let inv = 1.0 / p.scale;
    let sl = p.slip;
    let slipped = sl[0].abs() + sl[1].abs() > 0.6;
    let (y0, y1) = (y0.max(ext[1]), y1.min(ext[3]));
    let mut left = 0.0;
    for y in y0..y1 {
        for x in ext[0]..ext[2] {
            let i = y * sheet.w + x;
            let q = [x as f32 + 0.5 - p.at[0], y as f32 + 0.5 - p.at[1]];
            if !reach(b, q, cs, sn, inv, slipped) {
                continue;
            }
            let pt = [
                sheet.origin[0] + x as f32 * sheet.pt,
                sheet.origin[1] + y as f32 * sheet.pt,
            ];
            let tooth = tooth(pt[0], pt[1]);
            let mut amount = transfer(b, p, q, cs, sn, inv, tooth);
            if slipped {
                // where the block first came down, before the hand slid it
                let first = transfer(b, p, [q[0] + sl[0], q[1] + sl[1]], cs, sn, inv, tooth);
                let mid = transfer(
                    b,
                    p,
                    [q[0] + sl[0] * 0.5, q[1] + sl[1] * 0.5],
                    cs,
                    sn,
                    inv,
                    tooth,
                );
                amount = amount * 0.7 + first * 0.55 + mid * 0.25;
            }
            if amount <= 0.002 {
                continue;
            }
            let a = 1.0 - (-3.4 * amount).exp();
            let d0 = sheet.dens[i] as f32 / 255.0;
            let d = 1.0 - (1.0 - d0) * (1.0 - a);
            let age = (sheet.age[i] as f32 / 255.0 * d0 + p.age * a) / (d0 + a).max(1e-4);
            sheet.dens[i] = (d * 255.0).round() as u8;
            sheet.age[i] = (age.clamp(0.0, 1.0) * 255.0) as u8;
            left += a;
        }
    }
    sheet.mark([ext[0], y0, ext[2], y1.max(y0)]);
    left
}

/// Whether a pixel is under the block's face at all (cheap, before the paper's tooth is worked out).
#[inline]
fn reach(b: &Block, q: [f32; 2], cs: f32, sn: f32, inv: f32, slipped: bool) -> bool {
    if slipped {
        return true;
    }
    let c = b.center();
    let lx = (q[0] * cs + q[1] * sn) * inv + c[0];
    let ly = (-q[0] * sn + q[1] * cs) * inv + c[1];
    b.sample(lx, ly)
        .is_some_and(|(h, ink)| ink > 0.0 && h >= 0.5)
}

/// The block gives up the ink it left.
pub fn deplete(b: &mut Block, p: &Press) {
    for y in 0..b.h {
        for x in 0..b.w {
            let i = y * b.w + x;
            let ink = b.ink[i];
            if ink <= 0.0 {
                continue;
            }
            let gap = 1.0 - b.height[i];
            let touch = ((give(b, p, x as f32, y as f32) - gap) / 0.010).clamp(0.0, 1.0);
            b.ink[i] = ink * (1.0 - 0.62 * touch);
        }
    }
}

/// A whole press at once (the proof's, and the tests').
pub fn press(sheet: &mut Sheet, b: &mut Block, p: &Press) -> f32 {
    let Some(ext) = extent(sheet, b, p) else {
        return 0.0;
    };
    let left = press_rows(sheet, b, p, ext, ext[1], ext[3]);
    deplete(b, p);
    left
}

/// The ink a pixel takes, `q` its offset from the block's middle in pixels and `t` the paper's tooth there.
#[inline]
fn transfer(b: &Block, p: &Press, q: [f32; 2], cs: f32, sn: f32, inv: f32, t: f32) -> f32 {
    let c = b.center();
    let lx = (q[0] * cs + q[1] * sn) * inv + c[0];
    let ly = (-q[0] * sn + q[1] * cs) * inv + c[1];
    let Some((h, ink)) = b.sample(lx, ly) else {
        return 0.0;
    };
    if ink <= 0.0 || h < 0.5 {
        return 0.0;
    }
    let gap = 1.0 - h - 0.012 * t;
    let e = give(b, p, lx, ly) - gap;
    let contact = (e / 0.010).clamp(0.0, 1.0);
    // a heavy press squeezes ink out round the face's edge
    let squeeze = if e > 0.026 && h < 0.985 { 0.25 } else { 0.0 };
    ink * contact * (0.62 + squeeze)
}

/// A press's hand for a seed: how hard, leaning which way, turned a little, sliding sometimes.
pub fn hand(seed: u64, weight: f32, steady: bool) -> ([f32; 2], f32, [f32; 2]) {
    if steady {
        return ([0.0, 0.0], 0.0, [0.0, 0.0]);
    }
    let mut r = Rng::new(seed ^ 0x4A4D);
    let tilt = [r.signed() * 0.8, r.signed() * 0.8];
    let turn = r.signed() * 0.045;
    let slip = if r.unit() < 0.18 {
        let a = r.unit() * std::f32::consts::TAU;
        let l = r.range(1.0, 3.5) * (1.0 + weight);
        [a.cos() * l, a.sin() * l]
    } else {
        [0.0, 0.0]
    };
    (tilt, turn, slip)
}

/// Pixels a texel on a screen of `ppp` pixels a point.
pub fn scale(ppp: f32) -> f32 {
    ppp / TEX
}
