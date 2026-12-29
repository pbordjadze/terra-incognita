//! The photograph on each card: looking down over the panner's hands into the pan, held in the creek, with
//! the rock on the near bank where the scale and the pokes stand (`rock.rs`). Painted as light only, with
//! two more things the print needs to know (`ink`): how gritty a surface is and how it sparkles, which
//! `card.wgsl` turns into the photograph's fine texture. Gold shows as it does in a black-and-white
//! photograph of a pan: by its glints.

use crate::cam::Cam;
use crate::pan::{Grain, Rng, BOTTOM};
use crate::round::{Mark, Stage};

/// What one card shows.
pub struct Look<'a> {
    pub grains: &'a [Grain],
    pub order: &'a [u32],
    pub stage: Stage,
    pub marks: &'a [Mark],
    pub weighing: Mark,
    pub weights_on: u32,
    /// how clean the pan being weighed was: which of its gold went to the scale (`Pan::clean`)
    pub clean: f32,
    /// the stage's seconds, and the card's number
    pub t: f64,
    pub card: i64,
    pub water: [f32; 2],
    /// how much water the pan holds (1 full: `Pan::held`)
    pub held: f32,
    pub tilt: [f32; 2],
    /// the shake now (0..), and the hand's jolt for the pan's jiggle
    pub shake: f32,
    pub jolt: [f32; 2],
}

/// Where things are on the sheet (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub size: [f32; 2],
    pub c: [f32; 2],
    pub r: f32,
    pub ppp: f32,
}

impl Place {
    pub fn new(size: [u32; 2], ppp: f64) -> Place {
        let (w, h) = (size[0] as f32, size[1] as f32);
        let r = (w * 0.38).min(h * 0.19);
        Place {
            size: [w, h],
            c: [w * 0.5, h * 0.3],
            r,
            ppp: ppp as f32,
        }
    }
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [self.c[0] + p[0] * self.r, self.c[1] + p[1] * self.r]
    }
    /// A unit for the things on the rock: a hundredth of the narrower side.
    pub fn u(&self) -> f32 {
        self.size[0].min(self.size[1] * 0.6) / 100.0
    }
    /// Where the rock's face begins.
    pub fn rock_top(&self) -> f32 {
        self.size[1] * 0.545
    }
    /// The scale's foot on the rock, in the middle of it: the weighing is the round's end.
    pub fn scale(&self) -> [f32; 2] {
        [self.size[0] * 0.5, self.size[1] * 0.8]
    }
    /// Where the `i`th round's poke stands, in a row along the rock's front.
    pub fn poke(&self, i: usize) -> [f32; 2] {
        [
            self.size[0] * (0.275 + 0.15 * i as f32),
            self.size[1] * (0.925 + 0.006 * (i % 2) as f32),
        ]
    }
}

/// A mark on the card: its light (0 black..1 white), how gritty the surface it shows is (sand, rock: the
/// print's fine texture, `card.wgsl`), how much it sparkles (gold, wet steel, water), and its cover.
pub fn ink(lum: f32, grit: f32, spark: f32, a: f32) -> [f32; 4] {
    [lum, grit, spark, a]
}

pub fn grey(v: f32, a: f32) -> [f32; 4] {
    ink(v, 0.0, 0.0, a)
}

/// Paints the card for `look` into the painter (one render clears and draws it).
pub fn paint(pt: &mut Cam, at: Place, look: &Look) {
    creek(pt, at, look.card);
    crate::rock::slab(pt, at);
    let k = at.r * 0.035;
    let mut pan = at;
    pan.c = [at.c[0] + look.jolt[0] * k, at.c[1] + look.jolt[1] * k];
    vessel(pt, pan, look);
    crate::grains::contents(pt, pan, look);
    water(pt, pan, look);
    crate::hands::hands(pt, pan);
    crate::scale::things(pt, at, pan, look);
    crate::rock::pokes(pt, at, look);
}

/// The creek round the pan: shallow water over the stones of its bed, the current drawing streaks of sky.
fn creek(pt: &mut Cam, at: Place, card: i64) {
    let [w, _] = at.size;
    let bottom = at.rock_top();
    let mut r = Rng::new(17);
    // the stones of the bed under the moving water, fixed: flat cobbles, softened by the water over them
    for _ in 0..120 {
        let p = [r.unit() * w, r.unit() * bottom];
        let s = (0.01 + 0.04 * r.unit() * r.unit()) * w;
        let v = 0.27 + 0.16 * r.unit();
        let t = r.unit() * std::f32::consts::TAU;
        let o = [t.cos() * s * 0.45, t.sin() * s * 0.3];
        pt.disc(
            [p[0] + s * 0.1, p[1] + s * 0.15],
            s * 1.1,
            s * 0.5,
            ink(0.16, 0.2, 0.0, 0.45),
        );
        pt.line(
            [p[0] - o[0], p[1] - o[1]],
            [p[0] + o[0], p[1] + o[1]],
            s * 0.75,
            s * 0.4,
            ink(v, 0.3, 0.0, 0.85),
        );
        pt.disc(
            [p[0] - s * 0.25, p[1] - s * 0.25],
            s * 0.45,
            s * 0.45,
            ink(v + 0.06, 0.2, 0.05, 0.45),
        );
    }
    // the current: bright streaks of the sky on the water, drifting downstream (to the lower right)
    let mut q = Rng::new(card.rem_euclid(1 << 20) as u64 ^ 0x5EA);
    let mut s = Rng::new(29);
    let step = card.rem_euclid(1 << 20) as f32 * 0.004;
    for i in 0..90 {
        let x0 = s.unit();
        let y0 = s.unit();
        let len = (0.02 + 0.07 * s.unit()) * w;
        let k = (step * (0.7 + 0.6 * s.unit()) + i as f32 * 0.137) % 1.0;
        let x = ((x0 + k * 0.4) % 1.1 - 0.05) * w;
        let y = ((y0 + k * 0.17) % 1.0) * bottom;
        let a = 0.1 + 0.12 * q.unit();
        let wob = q.signed() * 0.002 * w;
        let th = 0.0015 * w + 0.002 * w * s.unit();
        pt.line(
            [x, y + wob],
            [x + len, y + len * 0.35 + wob],
            th,
            th,
            ink(0.85, 0.0, 0.6, a),
        );
    }
}

/// The steel pan: its shadow in the creek, the rim catching the sky, the sloping side, the dark bottom.
fn vessel(pt: &mut Cam, at: Place, look: &Look) {
    let r = at.r;
    let c = at.c;
    // tipped, the bottom's middle shifts toward the low lip as the far side sinks from the eye
    let off = [look.tilt[0] * r * 0.06, look.tilt[1] * r * 0.06];
    pt.disc(
        [c[0] + r * 0.1, c[1] + r * 0.12],
        r * 1.1,
        r * 0.16,
        grey(0.05, 0.65),
    );
    pt.disc(c, r * 1.04, r * 0.01, ink(0.42, 0.1, 0.0, 1.0));
    pt.ring(c, r * 1.02, r * 0.05, r * 0.012, ink(0.76, 0.05, 0.15, 1.0));
    let hi = [c[0] - r * 0.01, c[1] - r * 0.012];
    pt.ring(hi, r * 1.025, r * 0.012, r * 0.01, ink(0.95, 0.0, 0.2, 0.8));
    pt.ring(c, r * 0.995, r * 0.012, r * 0.006, grey(0.22, 1.0));
    // the side, lighter on the far side where the sky falls on it
    pt.disc(c, r * 0.98, r * 0.03, ink(0.34, 0.15, 0.05, 1.0));
    pt.disc(
        [c[0] - r * 0.05, c[1] - r * 0.08],
        r * 0.86,
        r * 0.2,
        ink(0.46, 0.1, 0.1, 0.55),
    );
    // the rings the spinning left in the pressed steel, faint, and a patch of wear
    for k in 0..9 {
        let rr = r * (BOTTOM + 0.04 * k as f32);
        pt.ring(
            c,
            rr,
            0.6,
            1.2,
            ink(0.5, 0.0, 0.0, 0.05 + 0.02 * (k % 3) as f32),
        );
    }
    pt.disc(
        [c[0] + r * 0.55, c[1] + r * 0.5],
        r * 0.12,
        r * 0.12,
        ink(0.25, 0.8, 0.0, 0.25),
    );
    let b = [c[0] + off[0], c[1] + off[1]];
    pt.disc(b, r * BOTTOM, r * 0.1, ink(0.2, 0.15, 0.05, 1.0));
    pt.ring(b, r * BOTTOM, r * 0.03, r * 0.04, grey(0.12, 0.7));
}

/// The water in the pan: tipped, it runs to the low side and the high side's bed stands out of it, the
/// water's edge a bright line across the pan; the sky on it; rings while it is shaken.
fn water(pt: &mut Cam, at: Place, look: &Look) {
    let r = at.r;
    let w = look.water;
    let m = (w[0] * w[0] + w[1] * w[1]).sqrt();
    let d = if m > 1e-3 {
        [w[0] / m, w[1] / m]
    } else {
        [0.0, -1.0]
    };
    // how far from the middle the water's edge lies, along the tip (toward the high side, negative)
    // (the less water the pan holds, the less of it runs down to the lip)
    let edge = 0.95 - 2.6 * m * (0.3 + 0.7 * look.held.clamp(0.0, 1.0));
    for i in 0..18 {
        // the body of the water, from the low lip back to its edge
        let u = i as f32 / 17.0;
        let along = 0.95 - u * (0.95 - edge).max(0.0);
        if along < -0.95 {
            break;
        }
        let half = (1.0 - along * along).max(0.0).sqrt() * 0.97;
        let c = at.px([d[0] * along, d[1] * along]);
        // (each patch kept inside the pan)
        let rr = r * half.min(0.6).min(0.97 - along.abs()).max(0.02);
        pt.disc(c, rr, rr * 0.6, ink(0.55, 0.0, 0.3, 0.05));
    }
    if edge > -0.95 {
        // the water's edge: not a line but the water's own lip, wavering over the bed's grains and
        // broken where they stand out of it; just behind it the wet bed shines where the water left it
        let half = (1.0 - edge * edge).max(0.0).sqrt() * 0.92;
        let side = [-d[1], d[0]];
        let alpha = (m / 0.15).min(1.0);
        let mut q = Rng::new(look.card.rem_euclid(1 << 20) as u64 ^ 0xED6E);
        let n = 16;
        for k in 0..n {
            if q.unit() < 0.3 {
                continue;
            }
            let u0 = -half + 2.0 * half * (k as f32 + 0.15 * q.unit()) / n as f32;
            let u1 = u0 + 2.0 * half * (0.5 + 0.4 * q.unit()) / n as f32;
            let j = [0.02 * q.signed(), 0.02 * q.signed()];
            let bend = |u: f32, j: f32| edge + 0.05 * (u * u / half.max(0.1)) + j;
            let (b0, b1) = (bend(u0, j[0]), bend(u1, j[1]));
            let pa = at.px([d[0] * b0 + side[0] * u0, d[1] * b0 + side[1] * u0]);
            let pb = at.px([d[0] * b1 + side[0] * u1, d[1] * b1 + side[1] * u1]);
            pt.line(
                pa,
                pb,
                0.7 * at.ppp,
                1.6 * at.ppp,
                ink(0.75, 0.0, 0.5, alpha * (0.06 + 0.06 * q.unit())),
            );
            let back = [-d[0] * 0.035 * r, -d[1] * 0.035 * r];
            pt.line(
                [pa[0] + back[0], pa[1] + back[1]],
                [pb[0] + back[0], pb[1] + back[1]],
                r * 0.02,
                r * 0.03,
                ink(0.62, 0.0, 0.5, alpha * 0.05),
            );
        }
    }
    // the sky's reflection, a soft band across the water
    let sky = at.px([-0.4 + w[0] * 0.5, -0.45 + w[1] * 0.5]);
    let to = [sky[0] + r * 0.55, sky[1] + r * 0.18];
    pt.line(sky, to, r * 0.05, r * 0.1, ink(0.95, 0.0, 0.4, 0.1));
    if look.shake > 0.1 {
        let mut q = Rng::new(look.card.rem_euclid(1 << 20) as u64);
        for _ in 0..5 {
            let p = at.px([q.signed() * 0.55, q.signed() * 0.55]);
            let rr = r * (0.06 + 0.2 * q.unit());
            pt.disc(
                p,
                rr,
                rr * 0.8,
                ink(0.75, 0.0, 0.5, 0.05 * look.shake.min(1.0)),
            );
        }
    }
}
