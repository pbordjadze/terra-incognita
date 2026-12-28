//! The photograph on each card: looking down over the panner's hands into the pan, held in the creek, with
//! the rock on the near bank where the scale and the pokes stand (`rock.rs`). Painted as light only, with
//! two more things the print needs to know (`ink`): how gritty a surface is and how it sparkles, which
//! `card.wgsl` turns into the photograph's fine texture. Gold shows as it does in a black-and-white
//! photograph of a pan: by its glints.

use crate::pan::{Grain, Kind, Rng, BOTTOM};
use crate::round::{Mark, Stage, FILL_S, TAIL_S};
use toy_kit::paint::Painter;

/// What one card shows.
pub struct Look<'a> {
    pub grains: &'a [Grain],
    pub order: &'a [u32],
    pub stage: Stage,
    pub marks: &'a [Mark],
    pub weighing: Mark,
    pub weights_on: u32,
    /// the stage's seconds, and the card's number
    pub t: f64,
    pub card: i64,
    pub water: [f32; 2],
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
        let r = (w * 0.4).min(h * 0.21);
        Place {
            size: [w, h],
            c: [w * 0.5, h * 0.38],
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
        self.size[1] * 0.7
    }
    /// The scale's foot on the rock.
    pub fn scale(&self) -> [f32; 2] {
        [self.size[0] * 0.3, self.size[1] * 0.915]
    }
    pub fn poke(&self, i: usize) -> [f32; 2] {
        [
            self.size[0] * (0.52 + 0.125 * i as f32),
            self.size[1] * (0.905 + 0.008 * (i % 2) as f32),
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
pub fn paint(pt: &mut Painter, at: Place, look: &Look) {
    creek(pt, at, look.card);
    crate::rock::slab(pt, at);
    let k = at.r * 0.035;
    let mut pan = at;
    pan.c = [at.c[0] + look.jolt[0] * k, at.c[1] + look.jolt[1] * k];
    vessel(pt, pan, look);
    contents(pt, pan, look);
    water(pt, pan, look);
    hands(pt, pan);
    crate::rock::things(pt, at, pan, look);
}

/// The creek round the pan: shallow water over the stones of its bed, the current drawing streaks of sky.
fn creek(pt: &mut Painter, at: Place, card: i64) {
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
fn vessel(pt: &mut Painter, at: Place, look: &Look) {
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

/// What is in the pan, deepest first, and what is going over the lip.
fn contents(pt: &mut Painter, at: Place, look: &Look) {
    let (fill, gone_to_scale) = match look.stage {
        Stage::Fill { .. } => (Some((look.t / FILL_S).clamp(0.0, 1.0) as f32), false),
        Stage::Weigh { .. } => (None, true),
        _ => (None, false),
    };
    let tail = match look.stage {
        Stage::Tail { .. } => (look.t / TAIL_S).clamp(0.0, 1.0) as f32,
        _ => 0.0,
    };
    let tcard = look.card as f32;
    for &i in look.order {
        let g = &look.grains[i as usize];
        if gone_to_scale && g.kind.gold() {
            continue;
        }
        let mut p = g.p;
        let mut a = 1.0;
        if let Some(k) = fill {
            // the new scoop falling in off the shovel, from the far side
            let late = (k * 1.6 - (g.turn / std::f32::consts::TAU) * 0.6).clamp(0.0, 1.0);
            p[1] -= (1.0 - late).powi(2) * 1.6;
            a = late;
        }
        grain(pt, at, g, p, a, tcard, tail);
    }
    // what went over the lip: carried off into the creek and gone in under a second
    for g in look.grains {
        if g.here() || g.out > 0.7 {
            continue;
        }
        spill(pt, at, g);
    }
}

/// A grain gone over the lip, carried off downstream; a pebble splashes.
fn spill(pt: &mut Painter, at: Place, g: &Grain) {
    let k = g.out / 0.7;
    let r = (g.p[0] * g.p[0] + g.p[1] * g.p[1]).sqrt().max(1e-3);
    let out = [g.p[0] / r, g.p[1] / r];
    let p = [
        g.p[0] + out[0] * (0.06 + k * 0.4) + 0.12 * k,
        g.p[1] + out[1] * (0.06 + k * 0.4) + 0.05 * k,
    ];
    let q = at.px(p);
    let big = g.kind == Kind::Gravel;
    let s = g.size * at.r * if big { 1.0 } else { 2.2 };
    pt.disc(
        q,
        s,
        s * 0.6 + k * 6.0 * at.ppp,
        ink(0.5, 0.6, 0.0, (1.0 - k) * 0.6),
    );
    if k < 0.35 && big {
        let w = 0.7 * at.ppp;
        pt.ring(
            q,
            s * (1.4 + 5.0 * k),
            w,
            w,
            ink(0.95, 0.0, 0.6, 0.45 * (1.0 - k / 0.35)),
        );
    }
}

fn grain(pt: &mut Painter, at: Place, g: &Grain, p: [f32; 2], a: f32, tcard: f32, tail: f32) {
    let q = at.px(p);
    let s = g.size * at.r;
    let soft = 0.6 * at.ppp;
    match g.kind {
        Kind::Gravel => {
            let v = 0.3 + 0.38 * (g.turn * 3.1).sin().abs();
            let (cx, cy) = (g.turn.cos() * 0.25, g.turn.sin() * 0.2);
            let foot = [q[0] + s * 0.15, q[1] + s * 0.2];
            pt.disc(
                foot,
                s * 1.05,
                soft + s * 0.25,
                ink(0.08, 0.0, 0.0, a * 0.6),
            );
            pt.disc(q, s, soft + s * 0.1, ink(v * 0.6, 0.5, 0.0, a));
            let top = [q[0] - s * (0.25 + cx * 0.3), q[1] - s * (0.3 + cy * 0.3)];
            pt.disc(top, s * 0.7, s * 0.35, ink(v, 0.4, 0.0, a * 0.9));
            pt.disc(
                [q[0] - s * 0.38, q[1] - s * 0.42],
                s * 0.2,
                s * 0.15,
                ink(0.95, 0.0, 0.5, a * 0.55),
            );
        }
        Kind::Sand => {
            let v = 0.48 + 0.12 * (g.turn * 5.3).sin();
            pt.disc(q, s * 2.6, s * 2.0 + soft, ink(v, 1.0, 0.05, a * 0.7));
        }
        Kind::Black => {
            pt.disc(q, s * 3.0, s * 2.4 + soft, ink(0.07, 0.9, 0.3, a * 0.75));
        }
        Kind::Flake | Kind::Nugget => gold(pt, at, g, q, a, tcard, tail),
    }
}

/// A flake or the nugget: bright metal, and a glint as it turns in the water and catches the sun.
fn gold(pt: &mut Painter, at: Place, g: &Grain, q: [f32; 2], a: f32, tcard: f32, tail: f32) {
    let s = g.size * at.r;
    let soft = 0.6 * at.ppp;
    let bare = g.bare.max(tail);
    let nug = g.kind == Kind::Nugget;
    let k = if nug { 1.0 } else { 1.6 };
    pt.disc(
        q,
        s * k + soft,
        soft,
        ink(if nug { 0.7 } else { 0.86 }, 0.0, 0.6, a),
    );
    if nug {
        // a lump, worn and rounded: a dark crease, its top catching the sun
        pt.disc(
            [q[0] + s * 0.35, q[1] + s * 0.3],
            s * 0.75,
            soft,
            ink(0.6, 0.0, 0.3, a),
        );
        let c = [
            [q[0] - s * 0.35, q[1] + s * 0.25],
            [q[0] + s * 0.5, q[1] + s * 0.05],
        ];
        pt.line(c[0], c[1], s * 0.1, soft, grey(0.25, a * 0.7));
        pt.disc(
            [q[0] - s * 0.3, q[1] - s * 0.35],
            s * 0.4,
            s * 0.3,
            ink(1.0, 0.0, 1.0, a),
        );
    }
    let gl = (g.turn + tcard * (0.35 + 0.1 * (g.turn * 7.0).sin()) + g.p[0] * 9.0).sin();
    let glint = (0.25 + 0.75 * gl.max(0.0).powi(4)) * bare * a * (0.7 + 0.6 * tail);
    if glint > 0.02 {
        let r = s * (1.5 + 2.5 * glint) + 2.0 * at.ppp;
        pt.glow(q, q, r, r, ink(0.9, 0.0, 0.0, 0.6 * glint));
        pt.glow(
            q,
            q,
            s + 0.6 * at.ppp,
            0.8 * at.ppp,
            ink(1.0, 0.0, 1.0, glint),
        );
    }
}

/// The water in the pan: tipped, it runs to the low side and the high side's bed stands out of it, the
/// water's edge a bright line across the pan; the sky on it; rings while it is shaken.
fn water(pt: &mut Painter, at: Place, look: &Look) {
    let r = at.r;
    let w = look.water;
    let m = (w[0] * w[0] + w[1] * w[1]).sqrt();
    let d = if m > 1e-3 {
        [w[0] / m, w[1] / m]
    } else {
        [0.0, -1.0]
    };
    // how far from the middle the water's edge lies, along the tip (toward the high side, negative)
    let edge = 0.95 - 2.6 * m;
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
        // the water's edge: a line of light across the pan, at right angles to the tip
        let half = (1.0 - edge * edge).max(0.0).sqrt() * 0.95;
        let mid = [d[0] * edge, d[1] * edge];
        let side = [-d[1] * half, d[0] * half];
        let a = at.px([mid[0] - side[0], mid[1] - side[1]]);
        let b = at.px([mid[0] + side[0], mid[1] + side[1]]);
        let alpha = 0.22 * (m / 0.15).min(1.0);
        pt.line(a, b, 1.2 * at.ppp, 3.0 * at.ppp, ink(0.9, 0.0, 0.5, alpha));
        // and just behind it the wet bed shines where the water has left it
        let back = [-d[0] * 0.04, -d[1] * 0.04];
        let (a2, b2) = (
            at.px([
                mid[0] - side[0] * 0.9 + back[0],
                mid[1] - side[1] * 0.9 + back[1],
            ]),
            at.px([
                mid[0] + side[0] * 0.9 + back[0],
                mid[1] + side[1] * 0.9 + back[1],
            ]),
        );
        pt.line(a2, b2, r * 0.03, r * 0.04, ink(0.7, 0.0, 0.6, alpha * 0.3));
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

/// The panner's hands on the rim at either side, near the lens and so a little out of focus: the back of
/// each hand outside the rim, its thumb lying over it, the cuff of a wool shirt running off the card.
fn hands(pt: &mut Painter, at: Place) {
    let r = at.r;
    let blur = r * 0.05;
    for side in [-1.0f32, 1.0] {
        let x = |v: f32| side * v;
        let cuff = at.px([x(1.3), 0.95]);
        let wrist = at.px([x(1.17), 0.62]);
        let knuck = at.px([x(1.07), 0.34]);
        // the sleeve, and the cuff turned back
        pt.line(
            cuff,
            [cuff[0] + x(r * 0.3), cuff[1] + r * 0.6],
            r * 0.2,
            blur * 1.5,
            ink(0.09, 0.6, 0.0, 1.0),
        );
        pt.line(
            cuff,
            [cuff[0] - x(r * 0.02), cuff[1] - r * 0.06],
            r * 0.17,
            blur,
            ink(0.16, 0.7, 0.0, 1.0),
        );
        // the back of the hand: shaded away from the sky, its knuckles catching it
        pt.line(wrist, knuck, r * 0.115, blur, ink(0.34, 0.15, 0.0, 1.0));
        let lit = |p: [f32; 2]| [p[0] - x(r * 0.035), p[1] - r * 0.01];
        pt.line(
            lit(wrist),
            lit(knuck),
            r * 0.06,
            blur * 1.2,
            ink(0.5, 0.1, 0.0, 0.8),
        );
        for k in 0..4 {
            let p = at.px([x(1.05 - 0.01 * k as f32), 0.22 + 0.07 * k as f32]);
            pt.disc(
                p,
                r * 0.042,
                blur * 0.6,
                ink(0.42 - 0.03 * k as f32, 0.15, 0.0, 1.0),
            );
            pt.disc(
                [p[0] - x(r * 0.012), p[1] - r * 0.012],
                r * 0.02,
                blur * 0.4,
                ink(0.58, 0.0, 0.05, 0.6),
            );
        }
        // the thumb over the rim, its nail catching the light
        let base = at.px([x(1.04), 0.48]);
        let tip = at.px([x(0.91), 0.36]);
        pt.line(base, tip, r * 0.046, blur * 0.5, ink(0.46, 0.15, 0.0, 1.0));
        pt.line(
            lit(base),
            lit(tip),
            r * 0.02,
            blur * 0.4,
            ink(0.6, 0.0, 0.05, 0.7),
        );
        pt.disc(tip, r * 0.026, blur * 0.3, ink(0.66, 0.0, 0.15, 0.8));
    }
}
