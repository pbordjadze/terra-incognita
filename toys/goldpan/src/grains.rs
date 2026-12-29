//! What is in the pan as the camera saw it, deepest first: the gravel's pebbles (granite and quartz, each
//! its own shape, flecked, its shadow hard under the sun), the quartz sand and the black sand as films,
//! and the gold as metal: flat flakes and a worn nugget, dark where they turn away and white-hot where
//! they catch the sun. And what has gone over the lip: the silt clouding off downstream, the pebbles
//! splashing in, and any gold that went too, lying on the creek's bed beyond the lip where it fell.

use crate::cam::Cam;
use crate::pan::{Grain, Kind};
use crate::round::{Stage, FILL_S, TAIL_S};
use crate::scene::{grey, ink, Look, Place};
use std::f32::consts::TAU;

/// How long the silt of a wash hangs in the creek (s).
const SILT_S: f32 = 2.6;

/// What is in the pan, deepest first, and what has gone over the lip.
pub fn contents(pt: &mut Cam, at: Place, look: &Look) {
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
    {
        for &i in look.order {
            let g = &look.grains[i as usize];
            // (weighing, what was picked out is on the scale; what wasn't is still in the dirt)
            if !g.kind.gold() || (gone_to_scale && g.picked(look.clean)) {
                continue;
            }
            let bare = g.bare.max(tail);
            // (quickly: a half-seen piece of metal drawn translucent reads as a bubble)
            let a = ((bare - 0.12) / 0.14).clamp(0.0, 1.0) * fill.unwrap_or(1.0);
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
fn pebble(pt: &mut Cam, at: Place, g: &Grain, q: [f32; 2], s: f32, a: f32) {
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
/// heavy metal as a photograph sees it, not a light: a flat, bent platelet in two facets, one turned to
/// the sky and one away, its edge dark and crisp, and where a facet catches the sun a small hard white
/// glint with no glow round it; the nugget a worn, lumpy slug with its own deep shadow and creases.
pub fn metal(pt: &mut Cam, at: Place, g: &Grain, q: [f32; 2], a: f32, shine: f32, dim: f32) {
    if g.kind == Kind::Flake {
        return flake(pt, at, g, q, a, shine, dim);
    }
    let soft = 0.3 * at.ppp;
    let nug = g.kind == Kind::Nugget;
    let s = g.size * at.r * if nug { 2.5 } else { 4.4 };
    let t = g.turn;
    // its outline: lobes at its own angles (a flake flattened, a nugget round-shouldered)
    let flat = if nug { 0.85 } else { 0.55 };
    let (ct, st) = (t.cos(), t.sin());
    let lobe = |k: usize| -> ([f32; 2], f32) {
        let ang = k as f32 * 2.1 + (t * 3.0).sin();
        let d = s * (0.34 + 0.12 * ((t * 5.0 + k as f32).sin()));
        let (x, y) = (ang.cos() * d, ang.sin() * d * flat);
        (
            [q[0] + x * ct - y * st, q[1] + x * st + y * ct],
            s * (0.5 + 0.14 * ((t + k as f32) * 4.0).cos()),
        )
    };
    // its shadow on the bed, hard under the sun (a nugget's deeper)
    let sd = if nug { 0.3 } else { 0.14 };
    for k in 0..3 {
        let (c, r) = lobe(k);
        pt.disc(
            [c[0] + s * sd, c[1] + s * sd * 1.3],
            r,
            soft,
            grey(0.02, a * if nug { 0.85 } else { 0.6 }),
        );
    }
    // the body, the dull facet turned from the sky: one irregular mass, darker toward the shadow side
    let dull = if nug { 0.34 } else { 0.42 };
    for k in 0..3 {
        let (c, r) = lobe(k);
        pt.disc(
            [c[0] + s * 0.05, c[1] + s * 0.06],
            r,
            soft,
            ink(dull * 0.5 * dim, 0.0, 0.0, a),
        );
    }
    for k in 0..3 {
        let (c, r) = lobe(k);
        pt.disc(c, r * 0.94, soft, ink(dull * dim, 0.0, 0.1, a));
    }
    // the bent half turned to the sky, bright: a broad stroke across the flake, its own shape
    let (c0, r0) = lobe(0);
    let (c1, r1) = lobe(1);
    let (c2, _) = lobe(2);
    let lit = if nug { 0.6 } else { 0.72 };
    let toward = |c: [f32; 2], k: f32| [c[0] + (q[0] - c[0]) * k, c[1] + (q[1] - c[1]) * k];
    pt.line(
        toward(c0, 0.2),
        toward(c2, 0.45),
        r0 * 0.55,
        soft,
        ink(lit * dim, 0.0, 0.2, a),
    );
    if nug {
        // worn creases and a hollow, dark; a pitted face
        let cr = [
            [q[0] - s * 0.4, q[1] + s * 0.15],
            [q[0] + s * 0.45, q[1] - s * 0.05],
        ];
        pt.line(cr[0], cr[1], s * 0.06, soft, grey(0.12 * dim, a * 0.85));
        pt.disc(
            [q[0] + s * 0.22, q[1] + s * 0.3],
            s * 0.16,
            soft,
            grey(0.16 * dim, a * 0.8),
        );
        for k in 0..4 {
            let u = t * 3.0 + k as f32 * 1.9;
            let pit = [q[0] + u.cos() * s * 0.3, q[1] + u.sin() * s * 0.25];
            pt.disc(
                pit,
                s * 0.05 + 0.3 * at.ppp,
                soft,
                grey(0.25 * dim, a * 0.7),
            );
        }
    }
    // the sun on the lit facet: a small, hard, white glint, the brighter the more squarely it turns to
    // the sun (no halo: it is metal in a photograph, not a lamp)
    if shine > 0.05 {
        let hp = toward(c0, 0.25);
        let k = shine.min(1.0);
        pt.disc(
            hp,
            r0 * (0.08 + 0.14 * k) + 0.4 * at.ppp,
            soft,
            ink(0.9 + 0.1 * k, 0.0, 0.25 + 0.55 * k, a * k),
        );
        if k > 0.85 && !nug {
            // and the facet's edge, a thin bright line
            let e = [c1[0] - r1 * 0.2, c1[1] - r1 * 0.5];
            pt.line(
                hp,
                e,
                0.35 * at.ppp + s * 0.03,
                soft,
                ink(1.0, 0.0, 0.4, a * (k - 0.85) * 4.0),
            );
        }
    }
}

/// A grain gone over the lip. Sand and black sand go as silt, clouding the creek downstream and thinning;
/// a pebble splashes in and sinks; gold sinks at once (it is the heaviest thing there) and lies on the
/// creek's bed just past the lip, glinting up through the water, until the next scoop.
fn spill(pt: &mut Cam, at: Place, g: &Grain, tcard: f32) {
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
            let k = (g.out / 0.9).min(1.0);
            let p = [
                g.p[0] + out[0] * (0.05 + 0.12 * k) + 0.06 * k,
                g.p[1] + out[1] * (0.05 + 0.12 * k) + 0.02 * k,
            ];
            let q = at.px(p);
            let s = g.size * at.r;
            // it sinks, and lies on the creek's bed past the lip with the rest of the pan's tailings,
            // a heap that grows wash by wash: the pan's progress, seen
            pt.disc(
                q,
                s,
                s * 0.4 + k * 2.5 * at.ppp,
                ink(0.35 - 0.1 * k, 0.6, 0.0, 0.75 - 0.3 * k),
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

/// A flake: a flat, hammered scrap of metal with straight torn edges and sharp corners, bent along one
/// fold into two facets, the one turned to the sky bright and the other dull; its rim a crisp dark line,
/// and where the lit facet meets the sun a hard white glint along the fold, no glow.
fn flake(pt: &mut Cam, at: Place, g: &Grain, q: [f32; 2], a: f32, shine: f32, dim: f32) {
    let s = g.size * at.r * 6.0;
    let t = g.turn;
    let (ct, st) = (t.cos(), t.sin());
    // six torn corners, each at its own angle and reach, the scrap flattened along its turn
    let mut v = [[0.0f32; 2]; 6];
    for (k, p) in v.iter_mut().enumerate() {
        let kf = k as f32;
        let ang = kf * TAU / 6.0 + 0.45 * (t * 4.1 + kf * 2.3).sin();
        let d = s * (0.36 + 0.2 * (t * 6.7 + kf * 1.9).sin().abs());
        let (x, y) = (ang.cos() * d, ang.sin() * d * 0.62);
        *p = [x * ct - y * st, x * st + y * ct];
    }
    let at_q = |p: [f32; 2], k: f32| [q[0] + p[0] * k, q[1] + p[1] * k];
    let rr = (0.45 * at.ppp).max(s * 0.04);
    let crisp = 0.25 * at.ppp;
    // its shadow on the bed, thin (it lies flat; the fan's strokes overlap, so a light alpha builds up)
    let sh = [q[0] + s * 0.1, q[1] + s * 0.13];
    poly(pt, sh, &v, 1.0, rr, crisp, grey(0.02, a * 0.2));
    // the rim, then the dull facet and the lit one either side of the fold (corner 0 to corner 3)
    poly(pt, q, &v, 1.0, rr, crisp, ink(0.14 * dim, 0.0, 0.0, a));
    let dull = [[0.0, 0.0], v[3], v[4], v[5], v[0]];
    poly(pt, q, &dull, 0.8, rr, crisp, ink(0.28 * dim, 0.0, 0.08, a));
    let lit = [[0.0, 0.0], v[0], v[1], v[2], v[3]];
    let k = shine.min(1.0);
    poly(
        pt,
        q,
        &lit,
        0.8,
        rr,
        crisp,
        ink((0.38 + 0.3 * k) * dim, 0.0, 0.15 + 0.2 * k, a),
    );
    // hammer marks on the lit face: two short dark strokes
    let m = |i: usize, j: usize, f: f32| {
        let (p, r) = (v[i], v[j]);
        at_q([p[0] + (r[0] - p[0]) * f, p[1] + (r[1] - p[1]) * f], 0.5)
    };
    pt.line(
        m(1, 2, 0.3),
        m(1, 2, 0.7),
        rr * 0.6,
        crisp,
        grey(0.3 * dim, a * 0.5),
    );
    // the glint: the fold's edge struck by the sun, a hard thin line and a point at its brightest
    if k > 0.05 {
        let (f0, f1) = (at_q(v[0], 0.8), at_q(v[3], 0.8));
        let mid = [(f0[0] + f1[0]) * 0.5, (f0[1] + f1[1]) * 0.5];
        let lift = [(v[1][0] + v[2][0]) * 0.06, (v[1][1] + v[2][1]) * 0.06];
        let (f0, f1) = (
            [f0[0] + lift[0], f0[1] + lift[1]],
            [f1[0] + lift[0], f1[1] + lift[1]],
        );
        let half = 0.25 + 0.5 * k;
        let e0 = [
            mid[0] + (f0[0] - mid[0]) * half,
            mid[1] + (f0[1] - mid[1]) * half,
        ];
        let e1 = [
            mid[0] + (f1[0] - mid[0]) * half,
            mid[1] + (f1[1] - mid[1]) * half,
        ];
        pt.line(
            e0,
            e1,
            0.35 * at.ppp,
            crisp,
            ink(1.0, 0.0, 0.3 + 0.5 * k, a * k),
        );
        if k > 0.7 {
            let c = [mid[0] + lift[0], mid[1] + lift[1]];
            pt.disc(
                c,
                0.7 * at.ppp,
                crisp,
                ink(1.0, 0.0, 0.9, a * (k - 0.7) / 0.3),
            );
        }
    }
}

/// A flat polygon round `c` (its corners `v` relative to it, scaled by `k`), filled as a fan of thin
/// strokes from its centre to its edges, so its corners stay sharp.
fn poly(pt: &mut Cam, c: [f32; 2], v: &[[f32; 2]], k: f32, rr: f32, soft: f32, col: [f32; 4]) {
    let n = v.len();
    // the fan's centre: the corners' mean, so a facet's fan stays inside it
    let mut o = [0.0f32; 2];
    for p in v {
        o = [o[0] + p[0] / n as f32, o[1] + p[1] / n as f32];
    }
    let pin = |p: [f32; 2]| {
        let (dx, dy) = (p[0] - o[0], p[1] - o[1]);
        let d = (dx * dx + dy * dy).sqrt().max(1e-3);
        let f = (1.0 - rr / d).max(0.0);
        [c[0] + (o[0] + dx * f) * k, c[1] + (o[1] + dy * f) * k]
    };
    let oc = [c[0] + o[0] * k, c[1] + o[1] * k];
    for i in 0..n {
        let (p, r) = (pin(v[i]), pin(v[(i + 1) % n]));
        let len = ((r[0] - p[0]).powi(2) + (r[1] - p[1]).powi(2)).sqrt();
        let steps = ((len / (1.4 * rr)).ceil() as usize).clamp(1, 24);
        for j in 0..steps {
            let f = j as f32 / steps as f32;
            pt.line(
                oc,
                [p[0] + (r[0] - p[0]) * f, p[1] + (r[1] - p[1]) * f],
                rr,
                soft,
                col,
            );
        }
    }
}
