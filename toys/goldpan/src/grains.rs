//! What is in the pan as the camera saw it, deepest first: the gravel's pebbles (granite and quartz, each
//! its own shape, flecked, its shadow hard under the sun), the quartz sand and the black sand as films,
//! and the gold as metal: flat flakes and a worn nugget, dark where they turn away and white-hot where
//! they catch the sun. And what has gone over the lip: the silt clouding off downstream, the pebbles
//! splashing in, and any gold that went too, lying on the creek's bed beyond the lip where it fell.

use crate::pan::{Grain, Kind};
use crate::round::{Stage, FILL_S, TAIL_S};
use crate::scene::{grey, ink, Look, Place};
use std::f32::consts::TAU;
use toy_kit::paint::Painter;

/// How long the silt of a wash hangs in the creek (s).
const SILT_S: f32 = 2.6;

/// What is in the pan, deepest first, and what has gone over the lip.
pub fn contents(pt: &mut Painter, at: Place, look: &Look) {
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
    // what went over the lip lies under the pan's own shadow side: drawn first, in the creek
    for g in look.grains {
        if !g.here() {
            spill(pt, at, g, tcard);
        }
    }
    for &i in look.order {
        let g = &look.grains[i as usize];
        if gone_to_scale && g.kind.gold() {
            continue;
        }
        let mut p = g.p;
        let mut a = 1.0;
        if let Some(k) = fill {
            // the new scoop falling in off the shovel, from the far side
            let late = (k * 1.6 - (g.turn / TAU) * 0.6).clamp(0.0, 1.0);
            p[1] -= (1.0 - late).powi(2) * 1.6;
            a = late;
        }
        let q = at.px(p);
        let s = g.size * at.r;
        match g.kind {
            Kind::Gravel => pebble(pt, at, g, q, s, a),
            Kind::Sand => {
                let v = 0.48 + 0.12 * (g.turn * 5.3).sin();
                pt.disc(
                    q,
                    s * 2.6,
                    s * 2.0 + 0.6 * at.ppp,
                    ink(v, 1.0, 0.05, a * 0.7),
                );
            }
            Kind::Black => {
                pt.disc(
                    q,
                    s * 3.0,
                    s * 2.4 + 0.6 * at.ppp,
                    ink(0.07, 0.9, 0.3, a * 0.75),
                );
            }
            // (the gold is drawn last, below)
            Kind::Flake | Kind::Nugget => {}
        }
    }
    // the gold: heaviest, it lies on the steel under everything, and shows as the bed over it thins (the
    // black sand is too fine and thin to hide it once the light bed is gone)
    if !gone_to_scale {
        for &i in look.order {
            let g = &look.grains[i as usize];
            if !g.kind.gold() {
                continue;
            }
            let bare = g.bare.max(tail);
            let a = ((bare - 0.12) / 0.4).clamp(0.0, 1.0) * fill.unwrap_or(1.0);
            if a <= 0.0 {
                continue;
            }
            let shine = glint(g, tcard) * (0.8 + 0.4 * tail);
            metal(pt, at, g, at.px(g.p), a, shine, 1.0);
        }
    }
}

/// How the grain's face catches the sun on card `tcard`: it turns a little in the water as the pan moves.
fn glint(g: &Grain, tcard: f32) -> f32 {
    let gl = (g.turn + tcard * (0.35 + 0.1 * (g.turn * 7.0).sin()) + g.p[0] * 9.0).sin();
    0.4 + 0.6 * gl.max(0.0).powi(4)
}

/// A pebble of the creek's gravel: its own lumpy outline (two or three stones' worth of rounding), a hard
/// shadow to the lower right, flecks of its minerals, the sun on its top and a wet highlight.
fn pebble(pt: &mut Painter, at: Place, g: &Grain, q: [f32; 2], s: f32, a: f32) {
    let soft = 0.5 * at.ppp;
    let v = 0.3 + 0.36 * (g.turn * 3.1).sin().abs();
    let (c, sn) = (g.turn.cos(), g.turn.sin());
    // its long axis and how flat it is
    let long = 0.25 + 0.35 * (g.turn * 2.3).sin().abs();
    let ax = [c * s * long, sn * s * long];
    let r = s * (1.0 - long * 0.45);
    let sh = [q[0] + s * 0.28, q[1] + s * 0.34];
    pt.line(
        [sh[0] - ax[0], sh[1] - ax[1]],
        [sh[0] + ax[0], sh[1] + ax[1]],
        r * 1.02,
        soft + s * 0.12,
        grey(0.04, a * 0.7),
    );
    pt.line(
        [q[0] - ax[0], q[1] - ax[1]],
        [q[0] + ax[0], q[1] + ax[1]],
        r,
        soft,
        ink(v * 0.55, 0.7, 0.0, a),
    );
    // a second lump, so no two are round
    let l2 = [q[0] + sn * s * 0.3, q[1] - c * s * 0.3];
    pt.disc(l2, r * 0.8, soft, ink(v * 0.62, 0.7, 0.0, a));
    // the lit top
    let top = [q[0] - s * 0.22, q[1] - s * 0.26];
    pt.line(
        [top[0] - ax[0] * 0.7, top[1] - ax[1] * 0.7],
        [top[0] + ax[0] * 0.7, top[1] + ax[1] * 0.7],
        r * 0.62,
        s * 0.22,
        ink(v, 0.55, 0.0, a * 0.9),
    );
    // flecks: feldspar light, mica and hornblende dark
    for k in 0..3 {
        let t = g.turn * (3.0 + k as f32) + k as f32 * 2.1;
        let d = s * 0.5 * (0.3 + 0.7 * (t * 1.7).sin().abs());
        let f = [q[0] + t.cos() * d, q[1] + t.sin() * d];
        let fv = if k == 1 { 0.12 } else { v + 0.22 };
        pt.disc(
            f,
            s * 0.11 + 0.4 * at.ppp,
            0.4 * at.ppp,
            ink(fv, 0.3, 0.0, a * 0.75),
        );
    }
    // the wet highlight
    pt.disc(
        [q[0] - s * 0.4, q[1] - s * 0.45],
        s * 0.12 + 0.4 * at.ppp,
        0.5 * at.ppp,
        ink(0.97, 0.0, 0.6, a * 0.7),
    );
}

/// A flake or the nugget, `shine` how hard it catches the sun now (0..1), `dim` the water over it (1 none):
/// a flat platelet of metal dark at its rim where it turns from the light, with a hard white face where
/// it catches it; the nugget a worn lump with its own shadow and creases.
pub fn metal(pt: &mut Painter, at: Place, g: &Grain, q: [f32; 2], a: f32, shine: f32, dim: f32) {
    let soft = 0.45 * at.ppp;
    let nug = g.kind == Kind::Nugget;
    let s = g.size * at.r * if nug { 1.6 } else { 3.0 };
    let t = g.turn;
    // its outline: three overlapping lobes at its own angles
    let lobe = |k: usize| -> ([f32; 2], f32) {
        let ang = t + k as f32 * 2.2 + (t * 3.0).sin();
        let d = s * (0.32 + 0.12 * ((t * 5.0 + k as f32).sin()));
        (
            [q[0] + ang.cos() * d, q[1] + ang.sin() * d * 0.8],
            s * (0.55 + 0.15 * ((t + k as f32) * 4.0).cos()),
        )
    };
    // its shadow on the bed (a nugget's deeper)
    let sd = if nug { 0.35 } else { 0.18 };
    pt.disc(
        [q[0] + s * sd, q[1] + s * sd * 1.2],
        s * 0.85,
        soft + s * 0.2,
        grey(0.03, a * if nug { 0.8 } else { 0.5 }),
    );
    // the dark rim, then the face
    for k in 0..3 {
        let (c, r) = lobe(k);
        pt.disc(c, r + s * 0.12, soft, ink(0.22 * dim, 0.0, 0.1, a));
    }
    let face = if nug { 0.6 } else { 0.74 };
    for k in 0..3 {
        let (c, r) = lobe(k);
        pt.disc(c, r, soft, ink(face * dim, 0.0, 0.45, a));
    }
    if nug {
        // worn creases and a hollow, dark; the lit shoulder
        let cr = [
            [q[0] - s * 0.4, q[1] + s * 0.15],
            [q[0] + s * 0.45, q[1] - s * 0.05],
        ];
        pt.line(cr[0], cr[1], s * 0.07, soft, grey(0.18 * dim, a * 0.8));
        pt.disc(
            [q[0] + s * 0.25, q[1] + s * 0.35],
            s * 0.2,
            s * 0.1,
            grey(0.22 * dim, a * 0.7),
        );
        pt.disc(
            [q[0] - s * 0.28, q[1] - s * 0.3],
            s * 0.4,
            s * 0.2,
            ink(0.78 * dim, 0.0, 0.6, a),
        );
    }
    // the sun on its face: a hard white patch where the face turns to it, the brightest a point of light
    // that spreads in the print (`card.wgsl`'s halation)
    if shine > 0.05 {
        let (c, r) = lobe(0);
        let hp = [c[0] - r * 0.25, c[1] - r * 0.3];
        pt.disc(
            hp,
            r * (0.3 + 0.35 * shine),
            soft,
            ink(1.0, 0.0, 1.0, a * shine.min(1.0)),
        );
        if shine > 0.5 {
            let k = (shine - 0.5) * 2.0 * a;
            pt.disc(
                hp,
                0.8 * at.ppp + s * 0.12,
                0.3 * at.ppp,
                ink(1.0, 0.0, 1.0, k),
            );
            pt.glow(hp, hp, s * 0.5, s * 0.6 + at.ppp, grey(1.0, 0.25 * k * dim));
        }
    }
}

/// A grain gone over the lip. Sand and black sand go as silt, clouding the creek downstream and thinning;
/// a pebble splashes in and sinks; gold sinks at once (it is the heaviest thing there) and lies on the
/// creek's bed just past the lip, glinting up through the water, until the next scoop.
fn spill(pt: &mut Painter, at: Place, g: &Grain, tcard: f32) {
    let r = (g.p[0] * g.p[0] + g.p[1] * g.p[1]).sqrt().max(1e-3);
    let out = [g.p[0] / r, g.p[1] / r];
    match g.kind {
        Kind::Flake | Kind::Nugget => {
            let k = (g.out / 0.5).min(1.0);
            let fall = 0.06 + 0.12 * k * (2.0 - k) + 0.05 * (g.turn * 3.0).sin().abs();
            let drift = 0.05 * k;
            let p = [
                g.p[0] + out[0] * fall + drift,
                g.p[1] + out[1] * fall + drift * 0.4,
            ];
            let q = at.px(p);
            let shine = glint(g, tcard) * (0.8 + 0.2 * (1.0 - k));
            metal(pt, at, g, q, 1.0, shine, 0.85);
        }
        Kind::Gravel => {
            if g.out > 0.9 {
                return;
            }
            let k = g.out / 0.9;
            let p = [
                g.p[0] + out[0] * (0.05 + 0.12 * k) + 0.06 * k,
                g.p[1] + out[1] * (0.05 + 0.12 * k) + 0.02 * k,
            ];
            let q = at.px(p);
            let s = g.size * at.r;
            pt.disc(
                q,
                s,
                s * 0.4 + k * 4.0 * at.ppp,
                ink(0.35, 0.6, 0.0, (1.0 - k) * 0.7),
            );
            if k < 0.5 {
                let w = 0.9 * at.ppp;
                pt.ring(
                    q,
                    s * (1.3 + 6.0 * k),
                    w,
                    w,
                    ink(0.9, 0.0, 0.4, 0.25 * (1.0 - k / 0.5)),
                );
            }
        }
        Kind::Sand | Kind::Black => {
            if g.out > SILT_S {
                return;
            }
            // silt: a cloud spreading downstream (to the lower right), thinning as it goes
            let k = g.out / SILT_S;
            let p = [
                g.p[0] + out[0] * (0.04 + 0.16 * k.sqrt()) + 0.45 * k,
                g.p[1] + out[1] * (0.04 + 0.16 * k.sqrt()) + 0.16 * k,
            ];
            let q = at.px(p);
            let s = g.size * at.r * 2.5 + k * at.r * 0.1;
            let v = if g.kind == Kind::Black { 0.22 } else { 0.5 };
            pt.disc(q, s, s * 0.8, ink(v, 0.5, 0.0, (1.0 - k).powf(1.5) * 0.16));
        }
    }
}
