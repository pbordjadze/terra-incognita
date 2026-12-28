//! A bighorn ram, posed on the computer and painted by hand. Its pose is worked out as a figure of a few
//! solid parts (a torso, a neck, a head, two horns that curl back, down and forward beside the face, four
//! legs), tilted back on the hind legs when it rears and with its head dropped when it charges, as the
//! film's figures were posed on the computer before each frame was printed. The camera is overhead, so the
//! figure is seen from above, and the low sun throws its profile across the rock as a shadow: there you see
//! the rear and the run. Each frame is then printed as a thin line and painted over in gouache, a part at
//! a time, from the ground up.

use crate::brush::{hex, mix, Hand};
use crate::ground::LANE;
use crate::view::View;
use std::f64::consts::PI;

/// What the painting needs of a ram now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// Its horns on the ledge's axis (m), and which way it faces (+1 toward seat 1).
    pub s: f64,
    pub facing: f64,
    pub rear: f64,
    pub duck: f64,
    pub stride: f64,
    /// Down the drop (m), when fallen.
    pub down: f64,
    /// Its head turned to show its horns (−1..1).
    pub turn: f64,
    /// Its coat: 0 or 1 (one a little greyer than the other).
    pub coat: u8,
    /// How fast it goes (m/s): the gait's reach.
    pub speed: f64,
}

/// A part: a capsule from `a` to `b` (ram's frame: f forward, y right, z up; m), radius `r`.
#[derive(Clone, Copy)]
struct Part {
    a: [f64; 3],
    b: [f64; 3],
    r: f64,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Coat,
    Belly,
    Rump,
    Leg,
    Muzzle,
    Horn,
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Turns `p` about the y axis through `c` by `a` (radians; + lifts what is forward).
fn pitch(p: [f64; 3], c: [f64; 3], a: f64) -> [f64; 3] {
    let (f, z) = (p[0] - c[0], p[2] - c[2]);
    let (cs, sn) = (a.cos(), a.sin());
    [c[0] + f * cs - z * sn, p[1], c[2] + f * sn + z * cs]
}

/// Turns `p` about the z axis through `c` by `a`.
fn yaw(p: [f64; 3], c: [f64; 3], a: f64) -> [f64; 3] {
    let (f, y) = (p[0] - c[0], p[1] - c[1]);
    let (cs, sn) = (a.cos(), a.sin());
    [c[0] + f * cs - y * sn, c[1] + f * sn + y * cs, p[2]]
}

/// The figure in this pose: its parts, in its own frame.
fn figure(p: &Pose) -> Vec<Part> {
    let mut parts = Vec::with_capacity(24);
    let hip = [-1.15, 0.0, 0.78];
    let rear = p.rear.clamp(0.0, 1.0) * 0.85;
    let up = |q: [f64; 3]| pitch(q, hip, rear);
    legs(p, &mut parts, hip, rear);
    // the body: haunch, barrel and chest, the barrel widest, as a sheep is from above
    for (a, b, r, kind) in [
        ([-1.2, 0.0, 0.74], [-0.62, 0.0, 0.76], 0.22, Kind::Belly),
        ([-1.25, 0.0, 0.83], [-1.05, 0.0, 0.84], 0.2, Kind::Coat),
        ([-1.02, 0.0, 0.86], [-0.82, 0.0, 0.87], 0.25, Kind::Coat),
        ([-0.78, 0.0, 0.88], [-0.56, 0.0, 0.9], 0.2, Kind::Coat),
    ] {
        parts.push(Part {
            a: up(a),
            b: up(b),
            r,
            kind,
        });
    }
    parts.push(Part {
        a: up([-1.39, 0.0, 0.8]),
        b: up([-1.35, 0.0, 0.82]),
        r: 0.11,
        kind: Kind::Rump,
    });
    // the neck and head: up, or dropped and forward for the blow
    let duck = p.duck.clamp(0.0, 1.0);
    let turn = p.turn.clamp(-1.0, 1.0) * 0.5;
    let neck0 = up([-0.5, 0.0, 0.95]);
    let skull = up([-0.2, 0.0, 1.02 - 0.22 * duck]);
    let skull = yaw(skull, neck0, turn);
    parts.push(Part {
        a: neck0,
        b: skull,
        r: 0.12,
        kind: Kind::Coat,
    });
    // the head pitches forward (horn bosses to the front) as it drops
    let head_pitch = -0.55 - 0.75 * duck;
    let dir = [head_pitch.cos(), 0.0, head_pitch.sin()];
    let dir = yaw(dir, [0.0; 3], turn);
    let muzzle = add(skull, [dir[0] * 0.27, dir[1] * 0.27, dir[2] * 0.27]);
    parts.push(Part {
        a: skull,
        b: muzzle,
        r: 0.085,
        kind: Kind::Coat,
    });
    parts.push(Part {
        a: add(skull, [dir[0] * 0.2, dir[1] * 0.2, dir[2] * 0.2]),
        b: muzzle,
        r: 0.06,
        kind: Kind::Muzzle,
    });
    horns(&mut parts, skull, head_pitch, turn);
    parts
}

/// The legs: the hind ones stand; the front ones swing, and fold under when reared.
fn legs(p: &Pose, parts: &mut Vec<Part>, hip: [f64; 3], rear: f64) {
    let up = |q: [f64; 3]| pitch(q, hip, rear);
    let reach = (0.08 + p.speed * 0.03).min(0.32);
    for (k, (f, y)) in [(-0.5, 0.11), (-0.5, -0.11), (-1.15, 0.12), (-1.15, -0.12)]
        .iter()
        .enumerate()
    {
        let phase = p.stride * std::f64::consts::TAU + [0.0, PI, PI, 0.0][k];
        let swing = phase.sin() * reach;
        let lift = phase.cos().max(0.0) * 0.08 * (p.speed.min(3.0) / 3.0);
        let top = [*f, *y, 0.62];
        let foot = [f + swing, *y, lift];
        let (a, b) = if k < 2 {
            let a = up(top);
            // folded under the chest as it rears
            let tuck = add(a, [0.1, 0.0, -0.32]);
            let b = if rear > 0.25 {
                tuck
            } else {
                let fb = up(foot);
                [fb[0], fb[1], fb[2].max(0.0)]
            };
            (a, b)
        } else {
            (top, foot)
        };
        parts.push(Part {
            a,
            b,
            r: 0.055,
            kind: Kind::Leg,
        });
    }
}

/// The horns: from the top of the skull, back, down and round forward beside the face, thinning.
fn horns(parts: &mut Vec<Part>, skull: [f64; 3], head_pitch: f64, turn: f64) {
    for side in [-1.0, 1.0] {
        let base = add(skull, [0.0, side * 0.06, 0.08]);
        let mut prev = base;
        let n = 9;
        for k in 1..=n {
            let th = k as f64 / n as f64 * 1.7 * std::f64::consts::PI;
            let rad = 0.19 * (1.0 - 0.3 * th / std::f64::consts::TAU);
            // the curl: start at the top, back (−f), down, then forward; flaring outward as it goes
            let local = [
                -th.sin() * rad,
                side * (0.04 + 0.05 * th),
                th.cos() * rad - rad,
            ];
            let q = pitch(add(base, local), skull, -head_pitch - 0.55);
            let q = yaw(q, skull, turn);
            let r = 0.07 * (1.0 - 0.6 * k as f64 / n as f64) + 0.02;
            parts.push(Part {
                a: prev,
                b: q,
                r,
                kind: Kind::Horn,
            });
            prev = q;
        }
    }
}

/// The world point (s, x, z) of a figure point.
fn world(p: &Pose, q: [f64; 3]) -> [f64; 3] {
    // fallen: gone back over the brink and down, smaller with the drop
    let back = (p.down * 0.3).min(0.7);
    [
        p.s + p.facing * (q[0] - back),
        LANE + p.facing * q[1],
        q[2] - p.down,
    ]
}

/// The ram's colours.
struct Coat {
    lit: [f32; 3],
    shade: [f32; 3],
    belly: [f32; 3],
    rump: [f32; 3],
    leg: [f32; 3],
    horn: [f32; 3],
    horn_shade: [f32; 3],
    ring: [f32; 3],
    muzzle: [f32; 3],
}

fn coat(which: u8) -> Coat {
    let (lit, shade) = if which == 0 {
        (hex(0xa77a50), hex(0x5c4130))
    } else {
        (hex(0x9a7c5c), hex(0x54443a))
    };
    Coat {
        lit,
        shade,
        belly: hex(0xd9cbb0),
        rump: hex(0xefe6d3),
        leg: hex(0x4c3a2e),
        horn: hex(0xd2b787),
        horn_shade: hex(0x8a6e4c),
        ring: hex(0x6e5640),
        muzzle: hex(0xe6dcc6),
    }
}

/// The shadow on the stone: a cool violet grey, as a painter mixes it.
pub const SHADE: u32 = 0x857a80;
/// The printer's line under the paint.
const PRINT: u32 = 0x33261d;

/// Paints the ram: its shadow on the rock, the printed line, the parts in gouache from the lowest up.
pub fn paint(h: &mut Hand, v: &View, p: &Pose) {
    let parts = figure(p);
    let shrink = 1.0 / (1.0 + p.down * 0.12);
    shadow(h, v, p, &parts);
    // the parts, lowest first, so the higher cover the lower as the camera above sees
    let mut order: Vec<(f64, usize)> = parts
        .iter()
        .enumerate()
        .map(|(i, q)| {
            (
                (q.a[2] + q.b[2]) * 0.5 + if q.kind == Kind::Horn { 0.3 } else { 0.0 },
                i,
            )
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let screen = |q: [f64; 3]| {
        let w = world(p, q);
        v.up(w[0], w[1], w[2].max(0.0) * shrink)
    };
    // the printed line: thin, black, crisp, the computer's drawing under the paint
    h.rag = 0.05;
    h.dry = 0.0;
    let print = hex(PRINT);
    for &(_, i) in &order {
        let q = &parts[i];
        if q.kind == Kind::Leg {
            continue;
        }
        let (a, b) = (screen(q.a), screen(q.b));
        let r = v.len(q.r) * shrink;
        outline(h, a, b, r * 0.97, v.ppp * 0.4, print);
    }
    let c = coat(p.coat);
    let sun = [-v.across[0], -v.across[1]];
    for &(_, i) in &order {
        let q = &parts[i];
        let (a, b) = (screen(q.a), screen(q.b));
        let r = v.len(q.r) * shrink;
        let (lit, shade) = match q.kind {
            Kind::Coat => (c.lit, c.shade),
            Kind::Belly => (mix(c.shade, c.belly, 0.4), c.shade),
            Kind::Rump => (c.rump, mix(c.rump, c.shade, 0.35)),
            Kind::Leg => (mix(c.leg, c.lit, 0.3), c.leg),
            Kind::Muzzle => (c.muzzle, mix(c.muzzle, c.shade, 0.4)),
            Kind::Horn => (c.horn, c.horn_shade),
        };
        h.rag = if q.kind == Kind::Horn { 0.3 } else { 0.55 };
        h.dry = 0.3;
        let brush = (r * 0.24).max(v.ppp * 1.1);
        h.capsule(
            a,
            b,
            r,
            brush,
            |rng, at| {
                let lit_k = sunward(a, b, r, at, sun);
                mix(shade, lit, lit_k + rng.signed() * 0.08)
            },
            1.0,
        );
        if q.kind == Kind::Horn {
            // the horn's yearly rings, a dark line across it
            let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
            let n = [-d[1] / l * r, d[0] / l * r];
            h.rag = 0.2;
            h.stroke(
                [m[0] - n[0] * 0.8, m[1] - n[1] * 0.8],
                [m[0] + n[0] * 0.8, m[1] + n[1] * 0.8],
                v.ppp * 0.6,
                c.ring,
                0.7,
            );
        }
    }
    // the eye and the dark of the nostrils, touched in last with a small brush
    let skull = parts
        .iter()
        .find(|q| q.kind == Kind::Muzzle)
        .map(|q| q.b)
        .unwrap_or([0.0; 3]);
    let tip = screen(skull);
    h.rag = 0.2;
    h.dry = 0.0;
    h.dab(tip, v.ppp * 1.6, v.along, hex(0x2b2420), 0.9);
}

/// The shadow: every part laid flat across the rock, toward the east.
fn shadow(h: &mut Hand, v: &View, p: &Pose, parts: &[Part]) {
    if p.down < 1.0 {
        let shade = hex(SHADE);
        h.rag = 0.45;
        h.dry = 0.15;
        for part in parts {
            let a = world(p, part.a);
            let b = world(p, part.b);
            // past the bench's east edge a shadow goes down the cliff, seen edge on from above: it
            // is lost in the cliff's own shade
            let lay = |q: [f64; 3]| {
                let edge = crate::ground::east(q[0]) - 0.06;
                let x = q[1] + q[2].max(0.0) * crate::view::SHADOW;
                // (the east cliff is in shade already: a shadow on it can't be seen)
                let x = x.min(edge);
                v.px(q[0], x)
            };
            let pa = lay(a);
            let pb = lay(b);
            let r = v.len(part.r) * 0.85;
            h.capsule(pa, pb, r, v.len(0.07), |_, _| shade, 1.0);
        }
    }
}

/// How much a point `at` of the capsule a–b (radius r) faces the sun (0..1).
fn sunward(a: [f64; 2], b: [f64; 2], r: f64, at: [f64; 2], sun: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
    let t = (((at[0] - a[0]) * d[0] + (at[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
    let c = [a[0] + d[0] * t, a[1] + d[1] * t];
    let o = [(at[0] - c[0]) / r.max(1e-3), (at[1] - c[1]) / r.max(1e-3)];
    let k = o[0] * sun[0] + o[1] * sun[1];
    (0.55 + 0.55 * k).clamp(0.0, 1.0)
}

/// A capsule's outline as the printer's thin line.
fn outline(h: &mut Hand, a: [f64; 2], b: [f64; 2], r: f64, w: f64, c: [f32; 3]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let dir = if l > 1e-6 {
        [d[0] / l, d[1] / l]
    } else {
        [1.0, 0.0]
    };
    let n = [-dir[1], dir[0]];
    let hl = l * 0.5 + r;
    let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let pts: Vec<[f64; 2]> = (0..=16)
        .map(|k| {
            let t = k as f64 / 16.0 * std::f64::consts::TAU;
            let (x, y) = (t.cos() * hl, t.sin() * r);
            [m[0] + dir[0] * x + n[0] * y, m[1] + dir[1] * x + n[1] * y]
        })
        .collect();
    h.line(&pts, w, c, 0.85);
}
