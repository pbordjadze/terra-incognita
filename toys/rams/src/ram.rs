//! A bighorn ram, posed on the computer and painted by hand. Its pose is worked out as a figure: a body
//! round its spine (rump, haunches, barrel, shoulders, withers, the thick neck of the rut into the head),
//! a head, two horns that curl back, down and forward beside the face, and four legs, tilted back on the
//! hind legs when it rears and with its head dropped when it charges or braces, as the film's figures were
//! posed on the computer before each frame was printed. The camera is overhead, so the figure is seen from
//! above, and the sun throws its shape beside it on the rock. Each frame is then printed as a thin line and
//! painted over in gouache, a part at a time, from the ground up.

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
    Coat,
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

/// The figure in this pose: its parts (legs, head, horns) and its body's outline from above, in its own
/// frame.
fn figure(p: &Pose) -> (Vec<Part>, Vec<[f64; 3]>) {
    let mut parts = Vec::with_capacity(24);
    let hip = [-1.27, 0.0, 0.78];
    let rear = p.rear.clamp(0.0, 1.0) * 0.85;
    let up = |q: [f64; 3]| pitch(q, hip, rear);
    legs(p, &mut parts, hip, rear);
    // the neck and head: up, or dropped and forward for the blow
    let duck = p.duck.clamp(0.0, 1.0);
    let turn = p.turn.clamp(-1.0, 1.0) * 0.5;
    let neck0 = up([-0.6, 0.0, 0.95]);
    let skull = up([-0.2, 0.0, 1.02 - 0.22 * duck]);
    let skull = yaw(skull, neck0, turn);
    let body = outline(&up, neck0, skull, turn);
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
    (parts, body)
}

/// The spine from the tail to the withers (ram's frame: f, z) and the body's half-width there from
/// above (m): a narrow rump with its tail, the haunches, a waist, the deep barrel, the shoulders, the
/// withers; then the thick neck of a ram in the rut, tapering into the head.
const SPINE: [(f64, f64, f64); 11] = [
    (-1.58, 0.79, 0.04),
    (-1.55, 0.81, 0.12),
    (-1.49, 0.83, 0.18),
    (-1.38, 0.85, 0.225),
    (-1.24, 0.86, 0.215),
    (-1.1, 0.87, 0.175),
    (-0.96, 0.88, 0.205),
    (-0.82, 0.9, 0.255),
    (-0.72, 0.92, 0.27),
    (-0.64, 0.94, 0.225),
    (-0.6, 0.95, 0.16),
];
const NECK: [(f64, f64); 4] = [(0.25, 0.125), (0.5, 0.11), (0.75, 0.095), (0.97, 0.08)];

/// The body's outline from above: round the spine (reared with the hips), then up the neck to the skull,
/// the left side forward and the right side back.
fn outline(
    up: &dyn Fn([f64; 3]) -> [f64; 3],
    neck0: [f64; 3],
    skull: [f64; 3],
    turn: f64,
) -> Vec<[f64; 3]> {
    let mut mid: Vec<([f64; 3], f64, f64)> = SPINE
        .iter()
        .map(|&(f, z, w)| (up([f, 0.0, z]), w, 0.0))
        .collect();
    for &(u, w) in &NECK {
        let q = [
            neck0[0] + (skull[0] - neck0[0]) * u,
            neck0[1] + (skull[1] - neck0[1]) * u,
            neck0[2] + (skull[2] - neck0[2]) * u,
        ];
        mid.push((q, w, turn * u));
    }
    let side = |q: [f64; 3], w: f64, a: f64, k: f64| {
        [q[0] - a.sin() * w * k, q[1] + a.cos() * w * k, q[2]]
    };
    let mut pts: Vec<[f64; 3]> = mid.iter().map(|&(q, w, a)| side(q, w, a, 1.0)).collect();
    pts.extend(mid.iter().rev().map(|&(q, w, a)| side(q, w, a, -1.0)));
    pts
}

/// The legs: the hind ones stand; the front ones swing, and fold under when reared.
fn legs(p: &Pose, parts: &mut Vec<Part>, hip: [f64; 3], rear: f64) {
    let up = |q: [f64; 3]| pitch(q, hip, rear);
    let reach = (0.08 + p.speed * 0.03).min(0.32);
    for (k, (f, y)) in [(-0.68, 0.13), (-0.68, -0.13), (-1.3, 0.13), (-1.3, -0.13)]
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
            r: 0.042,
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
    // fallen: over the brink and down the scree off the bench's west side, into the sunlit valley and
    // clear of the score at the ledge's end, smaller with the drop
    // (it goes on toward the middle as it slides off sideways, so its rump never crosses the score at the
    // end)
    let back = -(p.down * 0.6).min(1.3);
    [
        p.s + p.facing * (q[0] - back),
        LANE + p.facing * q[1] - p.down * 0.65,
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
/// A ram's shadow's length for each metre of its height: the sun higher than the ledge's dust and stones
/// have it, so a ram's shadow keeps its body's shape beside it.
const SUN: f64 = 0.75;
/// The printer's line under the paint.
const PRINT: u32 = 0x33261d;

/// Turns a point of the figure as it tumbles: rolled about its length through its middle, then turned.
fn tumbled(q: [f64; 3], p: &Pose) -> [f64; 3] {
    if p.roll == 0.0 && p.spin == 0.0 {
        return q;
    }
    let c = [-0.75, 0.0, 0.6];
    let (cr, sr) = (p.roll.cos(), p.roll.sin());
    let (y, z) = (q[1] - c[1], q[2] - c[2]);
    let q = [q[0], c[1] + y * cr - z * sr, c[2] + y * sr + z * cr];
    yaw(q, c, p.spin)
}

/// Paints the ram: its shadow on the rock, its legs, the body as one shape seen from above with the
/// printed line round it, then the head and horns, each a wash modelled from its shade into the sun's side.
pub fn paint(h: &mut Hand, v: &View, p: &Pose) {
    let (mut parts, mut body) = figure(p);
    for part in parts.iter_mut() {
        part.a = tumbled(part.a, p);
        part.b = tumbled(part.b, p);
    }
    for q in body.iter_mut() {
        *q = tumbled(*q, p);
    }
    let shrink = 1.0 / (1.0 + p.down * 0.12);
    shadow(h, v, p, &parts, &body);
    let screen = |q: [f64; 3]| {
        let w = world(p, q);
        v.up(w[0], w[1], w[2].max(0.0) * shrink)
    };
    let c = coat(p.coat);
    let sun = [-v.across[0], -v.across[1]];
    // upside down, the camera sees its pale belly, and its legs over it
    let belly_up = p.roll.cos() < -0.2;
    let mut order: Vec<(f64, usize)> = parts
        .iter()
        .enumerate()
        .filter(|(_, q)| q.kind != Kind::Leg)
        .map(|(i, q)| {
            let z = (q.a[2] + q.b[2]) * 0.5 + if q.kind == Kind::Horn { 0.3 } else { 0.0 };
            (z, i)
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    if !belly_up {
        legs_paint(h, v, &parts, &screen, shrink, &c, sun);
    }
    let (lit, shade) = if belly_up {
        (c.belly, mix(c.belly, c.shade, 0.5))
    } else {
        (c.lit, c.shade)
    };
    torso(h, v, &body, &screen, shrink, (lit, shade, c.rump), sun);
    if belly_up {
        legs_paint(h, v, &parts, &screen, shrink, &c, sun);
    }
    // the printed line round the head and horns, then their paint over it
    h.wash = 0.0;
    h.rag = 0.08;
    h.dry = 0.0;
    for &(_, i) in &order {
        let q = &parts[i];
        let r = v.len(q.r) * shrink;
        h.stroke(screen(q.a), screen(q.b), r + v.ppp * 0.6, hex(PRINT), 0.9);
    }
    h.wash = 1.0;
    h.grain = 0.07;
    h.mixing = 0.02;
    for &(_, i) in &order {
        let q = &parts[i];
        let (a, b) = (screen(q.a), screen(q.b));
        let r = v.len(q.r) * shrink;
        let (lit, shade) = match q.kind {
            Kind::Muzzle => (c.muzzle, mix(c.muzzle, c.shade, 0.4)),
            Kind::Horn => (c.horn, c.horn_shade),
            _ => (c.lit, c.shade),
        };
        part(h, a, b, r, lit, shade, sun);
        if q.kind == Kind::Horn {
            horn_ring(h, v, a, b, r, c.ring);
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

/// A horn's yearly ring, a dark line across it.
fn horn_ring(h: &mut Hand, v: &View, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 3]) {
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
        col,
        0.65,
    );
    h.wash = 1.0;
}

/// The legs, under the body: from above only what reaches out of its outline shows, the lower legs and
/// hooves striding out fore and aft as it runs; each a dark stroke, a hoof touched in at its foot.
fn legs_paint(
    h: &mut Hand,
    v: &View,
    parts: &[Part],
    screen: &dyn Fn([f64; 3]) -> [f64; 2],
    shrink: f64,
    c: &Coat,
    sun: [f64; 2],
) {
    h.wash = 1.0;
    h.rag = 0.1;
    h.dry = 0.0;
    for q in parts.iter().filter(|q| q.kind == Kind::Leg) {
        let (a, b) = (screen(q.a), screen(q.b));
        let r = v.len(q.r) * shrink;
        part(h, a, b, r, mix(c.leg, c.lit, 0.35), c.leg, sun);
        h.dab(b, r * 1.1, v.along, hex(0x2a221c), 0.95);
    }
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

/// The body as one shape from above, as the film paints a figure's mass: the printed line round its
/// outline, a wash modelled across it from the shade into the sun, then the shoulder and the haunch
/// caught by the light, the darker line of the back, and the bighorn's pale rump patch with its dark tail.
fn torso(
    h: &mut Hand,
    v: &View,
    body: &[[f64; 3]],
    screen: &dyn Fn([f64; 3]) -> [f64; 2],
    shrink: f64,
    (lit, shade, rump): ([f32; 3], [f32; 3], [f32; 3]),
    sun: [f64; 2],
) {
    let pts: Vec<[f64; 2]> = body.iter().map(|&q| screen(q)).collect();
    let n = pts.len();
    if n < 6 {
        return;
    }
    let half = n / 2;
    // the spine on the screen: each pair of sides' middle, tail to head
    let spine: Vec<[f64; 2]> = (0..half)
        .map(|k| {
            let (a, b) = (pts[k], pts[n - 1 - k]);
            [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
        })
        .collect();
    let (tail, head) = (spine[0], spine[half - 1]);
    h.wash = 0.0;
    h.rag = 0.08;
    let print = hex(PRINT);
    for k in 0..n {
        h.stroke(pts[k], pts[(k + 1) % n], v.ppp * 0.6, print, 0.85);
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
    h.shape(
        &pts,
        dir,
        (rad * 0.26).max(v.ppp),
        |rng, at| {
            let k = sunward(tail, head, rad, at, sun);
            mix(shade, lit, k * k * (3.0 - 2.0 * k) + rng.signed() * 0.03)
        },
        1.0,
    );
    let at = |k: usize| spine[k.min(half - 1)];
    let sunny = |q: [f64; 2], m: f64| [q[0] + sun[0] * rad * m, q[1] + sun[1] * rad * m];
    let bright = mix(lit, hex(0xf0dcb8), 0.25);
    h.rag = 0.12;
    // the shoulder and the haunch, caught by the sun
    h.stroke(
        sunny(at(7), 0.45),
        sunny(at(9), 0.36),
        rad * 0.22,
        bright,
        0.7,
    );
    h.stroke(
        sunny(at(2), 0.3),
        sunny(at(4), 0.36),
        rad * 0.2,
        bright,
        0.6,
    );
    // the back's darker line, down the neck to the withers and along to the rump
    for k in 1..half - 1 {
        h.stroke(at(k), at(k + 1), rad * 0.07, mix(shade, lit, 0.3), 0.45);
    }
    // the rump patch and the tail
    h.stroke(at(1), at(3), rad * 0.36, rump, 0.95);
    h.dab(at(0), rad * 0.16, dir, hex(0x3a2a20), 0.9);
    fleece(h, &pts, &spine, dir, rad, (lit, shade), sun);
}

/// The coat's hair, as the film's painters broke a figure's edge: short strokes of the brush's tip laid
/// with the hair, back toward the tail, across the outline (so the edge is ragged, not cut clean) and
/// over the body, each its shade or its lit colour by which side the sun is on.
fn fleece(
    h: &mut Hand,
    pts: &[[f64; 2]],
    spine: &[[f64; 2]],
    dir: [f64; 2],
    rad: f64,
    (lit, shade): ([f32; 3], [f32; 3]),
    sun: [f64; 2],
) {
    let n = pts.len();
    let mid = spine[spine.len() / 2];
    let (rag, dry) = (h.rag, h.dry);
    h.rag = 0.25;
    h.dry = 0.3;
    let tuft = rad * 0.16;
    for k in 0..n {
        let (a, b) = (pts[k], pts[(k + 1) % n]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let m = (l / (rad * 0.14)).ceil().clamp(1.0, 12.0) as usize;
        for j in 0..m {
            let u = (j as f64 + h.rng.unit()) / m as f64;
            let q = [a[0] + d[0] * u, a[1] + d[1] * u];
            // outward from the body's middle, laid back along the hair
            let o = [q[0] - mid[0], q[1] - mid[1]];
            let ol = (o[0] * o[0] + o[1] * o[1]).sqrt().max(1e-6);
            let out = [o[0] / ol, o[1] / ol];
            let hair = [out[0] * 0.6 - dir[0], out[1] * 0.6 - dir[1]];
            let hl = (hair[0] * hair[0] + hair[1] * hair[1]).sqrt().max(1e-6);
            let hair = [hair[0] / hl, hair[1] / hl];
            let sunny = (out[0] * sun[0] + out[1] * sun[1]) * 0.5 + 0.5;
            let col = mix(shade, lit, sunny * 0.9 + h.rng.signed() * 0.1);
            let len = tuft * h.rng.range(0.7, 1.3);
            let from = [q[0] - out[0] * tuft * 0.5, q[1] - out[1] * tuft * 0.5];
            let to = [from[0] + hair[0] * len, from[1] + hair[1] * len];
            h.stroke(from, to, rad * 0.05, col, 0.9);
        }
    }
    // over the back, the hair's lie: a scatter of short strokes toward the tail
    let s = spine.len();
    for k in 1..s - 4 {
        for _ in 0..3 {
            let c = spine[k];
            let side = h.rng.signed();
            let w = rad * 0.7 * side;
            let q = [c[0] - dir[1] * w, c[1] + dir[0] * w];
            let toward = (-dir[1] * sun[0] + dir[0] * sun[1]) * side;
            let col = mix(shade, lit, 0.55 + toward * 0.35 + h.rng.signed() * 0.08);
            let len = tuft * h.rng.range(0.6, 1.1);
            h.stroke(
                q,
                [q[0] - dir[0] * len, q[1] - dir[1] * len],
                rad * 0.04,
                col,
                0.6,
            );
        }
    }
    h.rag = rag;
    h.dry = dry;
}

/// The shadow on the rock: the body's outline and every part laid flat across it toward the east, a
/// flat wash, so the shadow has the ram's shape and shows the rear and the run.
fn shadow(h: &mut Hand, v: &View, p: &Pose, parts: &[Part], body: &[[f64; 3]]) {
    if p.down >= 1.0 {
        return;
    }
    let shade = hex(SHADE);
    h.wash = 1.0;
    h.rag = 0.12;
    h.dry = 0.0;
    // past the bench's east edge a shadow goes down the cliff, seen edge on from above: it is lost in the
    // cliff's own shade
    let lay = |q: [f64; 3]| {
        let w = world(p, q);
        let edge = crate::ground::east(w[0]) - 0.06;
        let x = (w[1] + w[2].max(0.0) * SUN).min(edge);
        v.px(w[0], x)
    };
    let outline: Vec<[f64; 2]> = body.iter().map(|&q| lay(q)).collect();
    h.shape(&outline, v.along, v.len(0.05), |_, _| shade, 1.0);
    // the head and horns by their own height; the legs, under the body, show only as the hooves' touch
    for part in parts {
        if part.kind == Kind::Leg {
            h.dab(lay(part.b), v.len(0.05), v.along, shade, 1.0);
        } else {
            h.stroke(lay(part.a), lay(part.b), v.len(part.r) * 0.85, shade, 1.0);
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
