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
    /// Its coat: 0 (the near player's: cinnamon, amber horns) or 1 (the far player's: ash, pale horns).
    pub coat: u8,
    /// How fast it goes (m/s): the gait's reach.
    pub speed: f64,
    /// Tumbling over: rolled about its length (radians), and turned as it goes.
    pub roll: f64,
    pub spin: f64,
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
    /// The torso, painted as one shape
    Body,
    Coat,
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
        ([-1.2, 0.0, 0.74], [-0.62, 0.0, 0.76], 0.22, Kind::Body),
        ([-1.25, 0.0, 0.83], [-1.05, 0.0, 0.84], 0.2, Kind::Body),
        ([-1.02, 0.0, 0.86], [-0.82, 0.0, 0.87], 0.25, Kind::Body),
        ([-0.78, 0.0, 0.88], [-0.56, 0.0, 0.9], 0.2, Kind::Body),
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

/// Each player's ram's own colours (sRGB hex): its coat lit and in shade, its horns lit and in shade.
/// The near player's is a cinnamon ram with amber horns; the far player's an ash-grey ram with pale
/// horns; real bighorns run from dark brown to pale grey-brown. Its score and its thumb's mark are the same.
pub const TEAM: [[u32; 4]; 2] = [
    [0xb8703a, 0x55301a, 0xe9a640, 0x9a6422],
    [0x9d958c, 0x3c3838, 0xf1ead8, 0xa69e8c],
];

fn coat(which: u8) -> Coat {
    let t = TEAM[(which as usize).min(1)];
    Coat {
        lit: hex(t[0]),
        shade: hex(t[1]),
        belly: hex(0xd9cbb0),
        rump: hex(0xefe6d3),
        leg: scale3(hex(t[1]), 0.95),
        horn: hex(t[2]),
        horn_shade: hex(t[3]),
        ring: scale3(hex(t[3]), 0.7),
        muzzle: hex(0xe6dcc6),
    }
}

fn scale3(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// The shadow on the stone: a cool violet grey, as a painter mixes it.
pub const SHADE: u32 = 0x857a80;
/// The printer's line under the paint.
const PRINT: u32 = 0x33261d;

/// Turns the figure as it tumbles: rolled about its length through its middle, then turned.
fn tumble(parts: &mut [Part], p: &Pose) {
    if p.roll == 0.0 && p.spin == 0.0 {
        return;
    }
    let c = [-0.75, 0.0, 0.6];
    let (cr, sr) = (p.roll.cos(), p.roll.sin());
    let turn = |q: [f64; 3]| {
        let (y, z) = (q[1] - c[1], q[2] - c[2]);
        let q = [q[0], c[1] + y * cr - z * sr, c[2] + y * sr + z * cr];
        yaw(q, c, p.spin)
    };
    for part in parts {
        part.a = turn(part.a);
        part.b = turn(part.b);
    }
}

/// Paints the ram: its shadow on the rock, then the parts in gouache from the lowest up, each a wash
/// modelled from its shade into the sun's side, the torso as one shape, the printed line under it.
pub fn paint(h: &mut Hand, v: &View, p: &Pose) {
    let mut parts = figure(p);
    tumble(&mut parts, p);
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
    let c = coat(p.coat);
    let sun = [-v.across[0], -v.across[1]];
    // upside down, the camera sees its pale belly
    let belly_up = p.roll.cos() < -0.2;
    let mut body_done = false;
    // the printed line first, round every part but the legs, the paint laid over it
    h.wash = 0.0;
    h.rag = 0.08;
    h.dry = 0.0;
    for &(_, i) in &order {
        let q = &parts[i];
        if q.kind == Kind::Leg || q.kind == Kind::Body {
            continue;
        }
        let r = v.len(q.r) * shrink;
        h.stroke(screen(q.a), screen(q.b), r + v.ppp * 0.6, hex(PRINT), 0.9);
    }
    h.wash = 1.0;
    h.grain = 0.07;
    h.mixing = 0.02;
    h.dry = 0.0;
    for &(_, i) in &order {
        let q = &parts[i];
        if q.kind == Kind::Body {
            if !body_done {
                body_done = true;
                let (lit, shade) = if belly_up {
                    (c.belly, mix(c.belly, c.shade, 0.5))
                } else {
                    (c.lit, c.shade)
                };
                torso(h, v, &parts, &screen, shrink, lit, shade, sun);
            }
            continue;
        }
        let (a, b) = (screen(q.a), screen(q.b));
        let r = v.len(q.r) * shrink;
        let (lit, shade) = match q.kind {
            Kind::Body | Kind::Coat => (c.lit, c.shade),
            Kind::Rump => (c.rump, mix(c.rump, c.shade, 0.35)),
            Kind::Leg => (mix(c.leg, c.lit, 0.35), c.leg),
            Kind::Muzzle => (c.muzzle, mix(c.muzzle, c.shade, 0.4)),
            Kind::Horn => (c.horn, c.horn_shade),
        };
        part(h, a, b, r, lit, shade, sun);
        if q.kind == Kind::Horn {
            // the horn's yearly rings, a dark line across it
            let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
            let n = [-d[1] / l * r, d[0] / l * r];
            h.wash = 0.0;
            h.rag = 0.1;
            h.stroke(
                [m[0] - n[0] * 0.75, m[1] - n[1] * 0.75],
                [m[0] + n[0] * 0.75, m[1] + n[1] * 0.75],
                v.ppp * 0.5,
                c.ring,
                0.65,
            );
            h.wash = 1.0;
        }
    }
    // the eye and the dark of the nostrils, touched in last with a small brush
    let tip = parts
        .iter()
        .find(|q| q.kind == Kind::Muzzle)
        .map(|q| q.b)
        .unwrap_or([0.0; 3]);
    h.rag = 0.1;
    h.dab(screen(tip), v.ppp * 1.5, v.along, hex(0x2b2420), 0.9);
    h.wash = 0.0;
}

/// One part as a painter lays it: a stroke of its shade the part's width, then a narrower stroke of its
/// lit colour along the sun's side, and a thin highlight.
#[allow(clippy::too_many_arguments)] // a part's ends and size, its two colours and the sun
fn part(
    h: &mut Hand,
    a: [f64; 2],
    b: [f64; 2],
    r: f64,
    lit: [f32; 3],
    shade: [f32; 3],
    sun: [f64; 2],
) {
    h.rag = 0.12;
    h.stroke(a, b, r, shade, 1.0);
    let o = [sun[0] * r * 0.3, sun[1] * r * 0.3];
    let mid = mix(shade, lit, 0.75);
    h.stroke(
        [a[0] + o[0], a[1] + o[1]],
        [b[0] + o[0], b[1] + o[1]],
        r * 0.68,
        mid,
        1.0,
    );
    let o = [sun[0] * r * 0.48, sun[1] * r * 0.48];
    h.stroke(
        [a[0] + o[0], a[1] + o[1]],
        [b[0] + o[0], b[1] + o[1]],
        r * 0.36,
        lit,
        1.0,
    );
}

/// The torso: the convex outline round its pieces, the printed line round it, then one wash modelled
/// across it from the shade into the sun.
#[allow(clippy::too_many_arguments)] // the figure, how it is seen, its two colours and the sun
fn torso(
    h: &mut Hand,
    v: &View,
    parts: &[Part],
    screen: &dyn Fn([f64; 3]) -> [f64; 2],
    shrink: f64,
    lit: [f32; 3],
    shade: [f32; 3],
    sun: [f64; 2],
) {
    let mut pts = Vec::with_capacity(96);
    let (mut head, mut tail) = ([0.0; 2], [0.0; 2]);
    let mut first = true;
    for q in parts.iter().filter(|q| q.kind == Kind::Body) {
        let r = v.len(q.r) * shrink;
        for e in [q.a, q.b] {
            let c = screen(e);
            if first {
                tail = c;
                first = false;
            }
            head = c;
            for k in 0..12 {
                let t = k as f64 / 12.0 * std::f64::consts::TAU;
                pts.push([c[0] + t.cos() * r, c[1] + t.sin() * r]);
            }
        }
    }
    let hull = hull(&pts);
    if hull.len() < 3 {
        return;
    }
    // the printed line just outside it
    h.wash = 0.0;
    h.rag = 0.08;
    let print = hex(PRINT);
    let n = hull.len();
    for k in 0..n {
        h.stroke(hull[k], hull[(k + 1) % n], v.ppp * 0.6, print, 0.85);
    }
    h.wash = 1.0;
    let d = [head[0] - tail[0], head[1] - tail[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let dir = if l > 1e-6 {
        [d[0] / l, d[1] / l]
    } else {
        v.along
    };
    let rad = v.len(0.25) * shrink;
    let (ta, tb) = (tail, head);
    h.shape(
        &hull,
        dir,
        (rad * 0.28).max(v.ppp),
        |rng, at| {
            let k = sunward(ta, tb, rad, at, sun);
            mix(shade, lit, k * k * (3.0 - 2.0 * k) + rng.signed() * 0.03)
        },
        1.0,
    );
}

/// The convex hull of `pts` (a monotone chain).
fn hull(pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut p: Vec<[f64; 2]> = pts
        .iter()
        .copied()
        .filter(|q| q[0].is_finite() && q[1].is_finite())
        .collect();
    if p.len() < 3 {
        return p;
    }
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut out: Vec<[f64; 2]> = Vec::with_capacity(p.len() + 1);
    for pass in 0..2 {
        let start = out.len();
        let iter: Box<dyn Iterator<Item = &[f64; 2]>> = if pass == 0 {
            Box::new(p.iter())
        } else {
            Box::new(p.iter().rev())
        };
        for &q in iter {
            while out.len() >= start + 2 && cross(out[out.len() - 2], out[out.len() - 1], q) <= 0.0
            {
                out.pop();
            }
            out.push(q);
        }
        out.pop();
    }
    out
}

/// The shadow: every part laid flat across the rock, toward the east.
fn shadow(h: &mut Hand, v: &View, p: &Pose, parts: &[Part]) {
    if p.down < 1.0 {
        let shade = hex(SHADE);
        h.wash = 1.0;
        h.rag = 0.12;
        h.dry = 0.0;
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
            // a flat wash, a stroke of the part's width laid where its shadow falls
            h.stroke(pa, pb, v.len(part.r) * 0.85, shade, 1.0);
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
    (0.5 + 0.75 * k).clamp(0.0, 1.0)
}
