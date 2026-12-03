//! The reindeer's drawings, as the 1928 film's were made: each pose drawn once in ink, white figure and
//! black contour, and the same few drawings laid again and again (a walk of eight, a swim of four, a
//! shake of two), never an in-between made by the machine. A figure is drawn whole in its pose; only
//! where it stands and how large are the camera's.
//!
//! A figure is round-capped strokes in metres, facing right, from the ground under its middle (y up): its
//! contour laid first in black and a little wider, its white over it, then the engraved lines (eye,
//! hooves, the fur along the flank) in black.

use crate::herd::{Deer, Kind, State};
use crate::view::{elevation, View};
use toy_kit::paint::Painter;

/// The ink and the white of the drawing.
pub const INK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
pub const WHITE: [f32; 4] = [0.97, 0.97, 0.97, 1.0];
/// Drawings in a walk, a swim stroke and a shake.
pub const WALK_DRAWINGS: usize = 8;
pub const SWIM_DRAWINGS: usize = 4;

/// One stroke of a figure: from `a` to `b` (m), half-width `r` (m).
#[derive(Clone, Copy)]
struct Part {
    a: [f32; 2],
    b: [f32; 2],
    r: f32,
}

const fn part(a: [f32; 2], b: [f32; 2], r: f32) -> Part {
    Part { a, b, r }
}

/// A figure placed on the glass: its ground point (px), pixels a metre, which way it faces.
#[derive(Clone, Copy)]
pub struct Place {
    pub at: [f32; 2],
    pub s: f32,
    pub face: f32,
    /// the contour's width (px), and whether it leads (a second, white cut round it)
    pub ink: f32,
    pub lead: bool,
}

impl Place {
    fn pt(&self, p: [f32; 2]) -> [f32; 2] {
        [
            self.at[0] + self.face * p[0] * self.s,
            self.at[1] - p[1] * self.s,
        ]
    }
}

/// The figure's strokes in two passes: contour (black, widened) then white.
fn lay(p: &mut Painter, pl: &Place, parts: &[Part]) {
    if pl.lead {
        for q in parts {
            let r = q.r * pl.s + pl.ink * 2.8;
            p.line(pl.pt(q.a), pl.pt(q.b), r, 0.7, WHITE);
        }
    }
    for q in parts {
        let r = q.r * pl.s + pl.ink;
        p.line(pl.pt(q.a), pl.pt(q.b), r, 0.7, INK);
    }
    for q in parts {
        let r = (q.r * pl.s).max(0.45);
        p.line(pl.pt(q.a), pl.pt(q.b), r, 0.6, WHITE);
    }
}

/// Engraved lines over the white: black, thin.
fn engrave(p: &mut Painter, pl: &Place, a: [f32; 2], b: [f32; 2], w: f32) {
    p.line(pl.pt(a), pl.pt(b), (w * pl.s).max(0.5), 0.6, INK);
}

/// A leg from the hip (or shoulder) `top`, swung by `swing` (radians, forward +), its lower half bent
/// back by `bend`; `len` its whole length (m). Its hoof's point.
fn leg(top: [f32; 2], swing: f32, bend: f32, len: f32) -> ([f32; 2], [f32; 2]) {
    let h = len * 0.5;
    let knee = [top[0] + swing.sin() * h, top[1] - swing.cos() * h];
    let low = swing - bend;
    let hoof = [knee[0] + low.sin() * h, knee[1] - low.cos() * h];
    (knee, hoof)
}

/// The body's frame for a kind: size, leg length, antler size.
fn frame(kind: Kind) -> (f32, f32, f32) {
    match kind {
        Kind::Cow => (1.0, 0.78, 0.62),
        Kind::Bull => (1.12, 0.8, 1.15),
        Kind::Calf => (0.72, 0.86, 0.3),
    }
}

/// The antler of one side: a beam sweeping back and up from `base`, tines forward off it, the brow
/// tine's shovel over the face. `k` its size.
fn antler(out: &mut Vec<Part>, base: [f32; 2], k: f32, far: bool) {
    if k <= 0.0 {
        return;
    }
    let o = if far { 0.07 } else { 0.0 };
    let w = 0.035 * k.max(0.7);
    let beam = [
        [base[0] + o, base[1]],
        [base[0] - 0.12 * k + o, base[1] + 0.3 * k],
        [base[0] - 0.22 * k + o, base[1] + 0.62 * k],
        [base[0] - 0.1 * k + o, base[1] + 0.9 * k],
        [base[0] + 0.1 * k + o, base[1] + 1.02 * k],
    ];
    for s in beam.windows(2) {
        out.push(part(s[0], s[1], w));
    }
    // tines forward off the upper beam
    for (i, t) in [(2usize, 0.22f32), (3, 0.2), (4, 0.14)] {
        let b = beam[i];
        out.push(part(b, [b[0] + t * k, b[1] + 0.12 * k], w * 0.8));
    }
    // the brow tine, forward over the face
    if !far {
        let b = beam[0];
        out.push(part(
            [b[0] + 0.02, b[1] + 0.06 * k],
            [b[0] + 0.22 * k, b[1] + 0.12 * k],
            w * 0.9,
        ));
    }
}

/// A standing or walking figure's parts, `d` its drawing of the walk (0..8) or, shaking, of two.
fn walking(kind: Kind, d: usize, shaking: bool) -> (Vec<Part>, Vec<Part>, Vec<[f32; 2]>) {
    let (k, legl, ant) = frame(kind);
    let mut hinges = Vec::with_capacity(4);
    let mut back = Vec::with_capacity(12);
    let mut front = Vec::with_capacity(32);
    let ph = d as f32 / WALK_DRAWINGS as f32 * std::f32::consts::TAU;
    let amp = if shaking { 0.0 } else { 0.68 };
    let body_y = legl * k + 0.06 * k;
    let lift = if shaking {
        0.0
    } else {
        (ph * 2.0).cos() * 0.025 * k
    };
    let jig = if shaking {
        if d.is_multiple_of(2) {
            0.05
        } else {
            -0.05
        }
    } else {
        0.0
    };
    let hip = [-0.52 * k + jig, body_y + lift];
    let sh = [0.5 * k + jig, body_y + 0.04 * k + lift];
    // a trot: diagonal pairs together
    for (top, off, far) in [
        (hip, 0.5, true),
        (sh, 0.0, true),
        (hip, 0.0, false),
        (sh, 0.5, false),
    ] {
        let a = ph + off * std::f32::consts::TAU;
        let swing = a.sin() * amp;
        let bend = (a.cos().max(0.0)) * 1.3 + 0.15;
        let (knee, hoof) = leg(top, swing, bend, legl * k);
        let list = if far { &mut back } else { &mut front };
        // a cut-out leg: a thigh hinged at the body, a thinner shank hinged at the knee
        list.push(part(top, knee, 0.052 * k));
        list.push(part(knee, hoof, 0.032 * k));
        if !far {
            hinges.push(knee);
            hinges.push(hoof);
        }
    }
    let by = body_y + 0.12 * k + lift;
    let mut body = vec![
        part(
            [-0.5 * k + jig, by],
            [0.42 * k + jig, by + 0.04 * k],
            0.31 * k,
        ),
        // the shoulders' hump
        part(
            [0.22 * k + jig, by + 0.1 * k],
            [0.36 * k + jig, by + 0.12 * k],
            0.28 * k,
        ),
        part(
            [0.42 * k + jig, by + 0.05 * k],
            [0.72 * k + jig, by + 0.38 * k],
            0.15 * k,
        ),
        // the pale mane under the neck
        part(
            [0.5 * k + jig, by - 0.02 * k],
            [0.62 * k + jig, by + 0.18 * k],
            0.17 * k,
        ),
        part(
            [0.74 * k + jig, by + 0.42 * k],
            [1.0 * k + jig, by + 0.28 * k],
            0.1 * k,
        ),
        part(
            [0.98 * k + jig, by + 0.28 * k],
            [1.08 * k + jig, by + 0.22 * k],
            0.07 * k,
        ),
        part(
            [-0.78 * k + jig, by + 0.1 * k],
            [-0.86 * k + jig, by + 0.0],
            0.05 * k,
        ),
        part(
            [0.72 * k + jig, by + 0.5 * k],
            [0.64 * k + jig, by + 0.6 * k],
            0.035 * k,
        ),
    ];
    antler(&mut back, [0.74 * k + jig, by + 0.5 * k], ant, true);
    antler(&mut body, [0.74 * k + jig, by + 0.5 * k], ant, false);
    let mut parts = back;
    parts.extend(body);
    (parts, front, hinges)
}

/// A swimmer's parts above the water: the back riding high on its hollow hair (or not), the neck, the
/// head and antlers; `d` its drawing of the stroke (0..4).
fn swimming(kind: Kind, d: usize, high: bool) -> Vec<Part> {
    let (k, _, ant) = frame(kind);
    let bob = (d as f32 / SWIM_DRAWINGS as f32 * std::f32::consts::TAU).sin() * 0.035 * k;
    let mut v = Vec::with_capacity(16);
    let (back_y, head_y) = if high { (0.06, 0.48) } else { (-0.12, 0.3) };
    if high {
        v.push(part(
            [-0.5 * k, back_y * k],
            [0.36 * k, back_y * k + 0.02],
            0.15 * k,
        ));
    }
    v.push(part(
        [0.38 * k, 0.0],
        [0.62 * k, (head_y - 0.08) * k + bob],
        0.14 * k,
    ));
    v.push(part(
        [0.64 * k, head_y * k + bob],
        [0.92 * k, (head_y - 0.12) * k + bob],
        0.1 * k,
    ));
    v.push(part(
        [0.9 * k, (head_y - 0.12) * k + bob],
        [1.0 * k, (head_y - 0.18) * k + bob],
        0.07 * k,
    ));
    antler(&mut v, [0.64 * k, (head_y + 0.08) * k + bob], ant, false);
    v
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
        ink: (s * 0.05).clamp(0.9 * view.ppp * 0.5, 2.4 * view.ppp),
        lead: deer.leader && deer.state != State::Ashore,
    }
}

/// One reindeer, its drawing chosen from its gait; `hair` whether its hollow hair holds it up.
pub fn deer(p: &mut Painter, view: &View, deer: &Deer, hair: bool) {
    let pl = place(view, deer);
    if pl.s < 0.5 {
        return;
    }
    match deer.state {
        State::Swim => swimmer(p, view, &pl, deer, hair),
        State::Gone => {}
        _ => walker(p, &pl, deer),
    }
}

fn walker(p: &mut Painter, pl: &Place, deer: &Deer) {
    let shaking = deer.shake > 0.0;
    let d = if shaking {
        (deer.phase * 8.0) as usize % 2
    } else {
        (deer.phase * WALK_DRAWINGS as f32) as usize % WALK_DRAWINGS
    };
    let (body, front, hinges) = walking(deer.kind, d, shaking);
    lay(p, pl, &body);
    lay(p, pl, &front);
    let (k, legl, _) = frame(deer.kind);
    // the knees' hinges of the near legs
    if pl.s > 10.0 {
        for h in hinges.iter().step_by(2) {
            engrave(p, pl, *h, *h, 0.018 * k);
        }
    }
    let by = legl * k + 0.18 * k;
    // the engraver's lines: the eye, the flank's fur, the dark of the hooves
    engrave(
        p,
        pl,
        [0.86 * k, by + 0.38 * k],
        [0.87 * k, by + 0.38 * k],
        0.03 * k,
    );
    if pl.s > 14.0 {
        for i in 0..3 {
            let x = -0.4 * k + i as f32 * 0.26 * k;
            engrave(
                p,
                pl,
                [x, by - 0.16 * k],
                [x + 0.16 * k, by - 0.06 * k],
                0.012 * k,
            );
        }
        engrave(
            p,
            pl,
            [-0.55 * k, by + 0.14 * k],
            [0.2 * k, by + 0.2 * k],
            0.012 * k,
        );
    }
    if shaking {
        // the water thrown off it
        for i in 0..7 {
            let a = deer.seed * 40.0 + i as f32 * 0.9 + d as f32 * 0.5;
            let r = 0.75 * k + (i % 3) as f32 * 0.18 * k;
            let c = [a.cos() * r * 0.9, by + a.sin().abs() * r * 0.8];
            p.disc(pl.pt(c), (0.035 * k * pl.s).max(0.8), 0.6, WHITE);
        }
    }
}

fn swimmer(p: &mut Painter, view: &View, pl: &Place, deer: &Deer, hair: bool) {
    let d = (deer.phase * SWIM_DRAWINGS as f32) as usize % SWIM_DRAWINGS;
    let (k, _, _) = frame(deer.kind);
    // the wake first, behind it: a V of engraved lines opening back from the chest
    let dir = {
        let ahead = view.px(deer.x + deer.vx, deer.z + deer.vz, 0.0);
        let dx = ahead[0] - pl.at[0];
        let dy = ahead[1] - pl.at[1];
        let l = dx.hypot(dy).max(1e-3);
        [dx / l, dy / l]
    };
    let chest = pl.pt([0.45 * k, 0.0]);
    let wake = 1.1 * k * pl.s;
    for side in [-1.0f32, 1.0] {
        let n = [-dir[1] * side, dir[0] * side];
        let end = [
            chest[0] - dir[0] * wake + n[0] * wake * 0.42,
            chest[1] - dir[1] * wake * 0.55 + n[1] * wake * 0.25,
        ];
        p.line(chest, end, (0.016 * pl.s).max(0.5), 0.8, WHITE);
    }
    let parts = swimming(deer.kind, d, hair);
    lay(p, pl, &parts);
    // the water closes over what is under it: a band of black at the line, then the line itself
    let cut = 0.1 * k;
    p.line(
        pl.pt([-0.75 * k, -cut]),
        pl.pt([0.75 * k, -cut]),
        cut * pl.s + pl.ink,
        0.5,
        INK,
    );
    // the ripple where the water closes, cut in two short strokes either side
    for (a, b) in [(-0.7, -0.38), (0.5, 0.78)] {
        p.line(
            pl.pt([a * k, 0.0]),
            pl.pt([b * k, 0.0]),
            (0.018 * pl.s).max(0.5),
            0.6,
            WHITE,
        );
    }
    let head_y = if hair { 0.48 } else { 0.3 };
    engrave(
        p,
        pl,
        [0.8 * k, (head_y - 0.02) * k],
        [0.81 * k, (head_y - 0.02) * k],
        0.028 * k,
    );
}
