//! Where and how a reindeer's drawing is laid on the glass: its pose chosen from what it is doing
//! (`pose`), each figure a black silhouette known by the white line cut round it, and the water's marks
//! round a swimmer (its wake, cut in white lines, and the ripple where the water closes).
//!
//! The front cow is marked in the world, not on the glass: she is the group's one pale cow, her head is
//! up and her wake the widest.

use crate::herd::{Deer, State, CLIMB, SHALLOWS};
use crate::pose::{
    self, Fig, Look, Part, CLIMB_DRAWINGS, SHAKE_DRAWINGS, SWIM_DRAWINGS, WALK_DRAWINGS,
};
use crate::view::{elevation, View, NEAR_EDGE};
use toy_kit::paint::Painter;

/// The ink and the white of the drawing.
pub const INK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
pub const WHITE: [f32; 4] = [0.97, 0.97, 0.97, 1.0];

/// A figure placed on the glass: its ground point (px), pixels a metre, which way it faces, and the
/// white contour's width (px).
#[derive(Clone, Copy)]
pub struct Place {
    pub at: [f32; 2],
    pub s: f32,
    pub face: f32,
    pub ink: f32,
    min: f32,
    pale: bool,
}

impl Place {
    fn pt(&self, p: [f32; 2]) -> [f32; 2] {
        [
            self.at[0] + self.face * p[0] * self.s,
            self.at[1] - p[1] * self.s,
        ]
    }

    fn line(&self, p: &mut Painter, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) {
        p.line(self.pt(a), self.pt(b), (r * self.s).max(self.min), 0.6, c);
    }
}

/// A silhouette: the white contour round the union of its strokes, then its coat over it.
fn silhouette(p: &mut Painter, pl: &Place, parts: &[Part], coat: [f32; 4]) {
    for q in parts {
        p.line(pl.pt(q.a), pl.pt(q.b), q.r * pl.s + pl.ink, 0.6, WHITE);
    }
    for q in parts {
        p.line(pl.pt(q.a), pl.pt(q.b), q.r * pl.s, 0.6, coat);
    }
}

/// The figure: the far legs, the body over them, the cuts over both, then what is cut off the body. The
/// front cow of a group is the pale one, a white figure cut in black, the rest black cut in white.
fn lay(p: &mut Painter, pl: &Place, f: &Fig) {
    let (coat, cut) = if pl.pale { (WHITE, INK) } else { (INK, WHITE) };
    silhouette(p, pl, &f.far, coat);
    if pl.pale {
        // a black line round her body, so the white figure keeps its shape over her far legs
        for q in &f.body {
            p.line(pl.pt(q.a), pl.pt(q.b), q.r * pl.s + pl.ink, 0.6, INK);
        }
        for q in &f.body {
            p.line(pl.pt(q.a), pl.pt(q.b), q.r * pl.s, 0.6, WHITE);
        }
    } else {
        silhouette(p, pl, &f.body, coat);
    }
    for q in &f.cuts {
        pl.line(p, q.a, q.b, q.r, cut);
    }
    for q in &f.free {
        pl.line(p, q.a, q.b, q.r, WHITE);
    }
}

/// Where a figure stands on the glass.
pub fn place(view: &View, deer: &Deer) -> Place {
    let e = if deer.state == State::Swim {
        0.0
    } else {
        elevation(deer.z)
    };
    // each a little its own size, so no two in a file are one stamp
    let own = 0.88 + 0.24 * (deer.seed * 7.31).fract();
    let s = view.figure(deer.z) * 1.15 * own;
    Place {
        at: view.px(deer.x, deer.z, e),
        s,
        face: deer.face,
        ink: (s * 0.028).clamp(0.6 * view.ppp, 2.2 * view.ppp),
        min: 0.45 * view.ppp,
        pale: deer.pale,
    }
}

/// A drawing of `n`, by the animal's phase, offset by its seed so neighbours are not in step.
fn drawing(deer: &Deer, phase: f32, n: usize) -> usize {
    ((phase + deer.seed * 0.618) * n as f32) as usize % n
}

/// One reindeer; `hair` whether its hollow hair holds it up.
pub fn deer(p: &mut Painter, view: &View, deer: &Deer, hair: bool) {
    let pl = place(view, deer);
    if pl.s < 0.5 {
        return;
    }
    let l = pose::look(deer.kind, deer.seed, pl.s > 26.0 * view.ppp);
    match deer.state {
        State::Gone => {}
        State::Swim if deer.z < NEAR_EDGE + SHALLOWS => wader(p, view, &pl, deer, &l),
        State::Swim => swimmer(p, view, &pl, deer, &l, hair),
        State::Ashore if deer.shake < 0.0 => {
            let t = ((NEAR_EDGE - deer.z) / CLIMB).clamp(0.0, 0.999);
            lay(
                p,
                &pl,
                &pose::climb(&l, (t * CLIMB_DRAWINGS as f32) as usize),
            );
        }
        State::Ashore if deer.shake > 0.0 => {
            lay(
                p,
                &pl,
                &pose::shake(&l, drawing(deer, deer.phase * 3.0, SHAKE_DRAWINGS)),
            );
        }
        _ => {
            let raise = if deer.leader { 0.2 } else { 0.0 };
            let d = drawing(deer, deer.phase, WALK_DRAWINGS);
            lay(p, &pl, &pose::trot(&l, d, 0.5, raise));
        }
    }
}

/// Its way across the glass (a unit vector, px), from its motion.
fn heading(view: &View, pl: &Place, deer: &Deer) -> [f32; 2] {
    let ahead = view.px(deer.x + deer.vx, deer.z + deer.vz, 0.0);
    let (dx, dy) = (ahead[0] - pl.at[0], ahead[1] - pl.at[1]);
    let l = dx.hypot(dy);
    if l < 1e-3 {
        [pl.face, 0.0]
    } else {
        [dx / l, dy / l]
    }
}

/// The wake: a V of white cuts opening back from the chest, each side three lines broken in dashes,
/// `len` px long.
fn wake(p: &mut Painter, pl: &Place, dir: [f32; 2], chest: [f32; 2], len: f32, deer: &Deer) {
    let w = (0.014 * pl.s).max(pl.min);
    for side in [-1.0f32, 1.0] {
        let n = [-dir[1] * side, dir[0] * side];
        for j in 0..3 {
            let l = len * (1.0 - 0.25 * j as f32);
            let spread = 0.36 + 0.1 * j as f32;
            let back = 0.12 * j as f32 * len;
            let end = [
                chest[0] - dir[0] * (l + back) + n[0] * l * spread,
                chest[1] - dir[1] * (l + back) * 0.55 + n[1] * l * spread * 0.45,
            ];
            let start = [chest[0] - dir[0] * back, chest[1] - dir[1] * back * 0.55];
            // broken: dashes with gaps, each animal's in its own places
            let dashes = 3 + j;
            for k in 0..dashes {
                let t0 =
                    (k as f32 + 0.25 * (deer.seed * 9.0 + k as f32 * 0.7).fract()) / dashes as f32;
                let t1 = t0 + 0.6 / dashes as f32;
                let a = [
                    start[0] + (end[0] - start[0]) * t0,
                    start[1] + (end[1] - start[1]) * t0,
                ];
                let b = [
                    start[0] + (end[0] - start[0]) * t1,
                    start[1] + (end[1] - start[1]) * t1,
                ];
                p.line(a, b, w * (1.0 - 0.5 * t0), 0.6, WHITE);
            }
        }
    }
}

/// The water closing over a figure down to `deep` (m): black below the line, then the ripple either side.
fn waterline(p: &mut Painter, pl: &Place, deep: f32, from: f32, to: f32, gap: [f32; 2]) {
    let r = deep * 0.5;
    p.line(
        pl.pt([from, -r]),
        pl.pt([to, -r]),
        r * pl.s + pl.ink,
        0.5,
        INK,
    );
    for (a, b) in [(from - 0.15, gap[0]), (gap[1], to + 0.1)] {
        if b > a {
            pl.line(p, [a, 0.0], [b, 0.0], 0.016, WHITE);
        }
    }
    pl.line(p, [from + 0.1, -0.06], [from + 0.45, -0.06], 0.011, WHITE);
}

fn swimmer(p: &mut Painter, view: &View, pl: &Place, deer: &Deer, l: &Look, hair: bool) {
    let k = l.k;
    let d = drawing(deer, deer.phase, SWIM_DRAWINGS);
    // each holds its head its own way; the front cow holds hers highest and pushes the widest wake
    let own = ((deer.seed * 23.1).fract() - 0.5) * 0.5;
    let (a, big) = if deer.leader {
        (1.25, 1.6)
    } else {
        (if hair { 0.95 } else { 0.8 } + own, 1.0)
    };
    let chest = pl.pt([0.42 * k, 0.0]);
    wake(
        p,
        pl,
        heading(view, pl, deer),
        chest,
        1.1 * k * pl.s * big,
        deer,
    );
    if deer.leader {
        // the bow wave she pushes before her
        pl.line(p, [0.5 * k, 0.02], [0.75 * k, -0.04], 0.02, WHITE);
    }
    lay(p, pl, &pose::swim(l, d, hair, a));
    waterline(p, pl, 0.3 * k, -0.6 * k, 0.75 * k, [0.25 * k, 0.6 * k]);
}

/// In the shallows: the whole figure, standing deeper the farther out, the river closing over it.
fn wader(p: &mut Painter, view: &View, pl: &Place, deer: &Deer, l: &Look) {
    let k = l.k;
    let t = ((deer.z - NEAR_EDGE) / SHALLOWS).clamp(0.0, 1.0);
    let sink = 0.95 * k * t * t * (3.0 - 2.0 * t);
    let chest = pl.pt([0.5 * k, 0.0]);
    wake(
        p,
        pl,
        heading(view, pl, deer),
        chest,
        0.8 * k * pl.s * (0.4 + 0.6 * t),
        deer,
    );
    let raise = if deer.leader { 0.2 } else { 0.0 };
    let mut f = pose::trot(l, drawing(deer, deer.phase, WALK_DRAWINGS), 0.35, raise);
    f.lower(sink);
    lay(p, pl, &f);
    if sink > 0.02 {
        waterline(p, pl, sink + 0.04, -0.85 * k, 0.85 * k, [0.3 * k, 0.65 * k]);
    }
}
