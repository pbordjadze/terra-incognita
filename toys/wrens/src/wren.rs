//! A plain-tailed wren cut from the paper: one flat piece, as Eggeling's forms are cut, of true arcs and
//! straight cuts: the round body an ellipse, the head a circle, the beak two blades, the cocked tail a
//! wedge, the legs two strips. Laid in one flat colour they read as a single cut-out with no seam; its
//! marks (the eye, the dark stripe through it, the wing's edge) are slits left in black paper.
//!
//! What it is says how it is cut: a wren a person sings (yours or a friend's) is cut clean through, white;
//! a wild wren is cut and covered with tissue, under half the light, brightening as it sings, never white. Yours has a
//! second cut round it, a thin line of light with black between. Singing, it lifts, throws its head back,
//! opens its beak and fans its tail, and rings of light go out from the beak toward the song.

use crate::cut::Pieces;
use crate::sheet::Perch;

/// How a wren is posed now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// 0 quiet .. 1 singing (beak open, head up, tail fanned)
    pub sing: f64,
    /// seconds since its last phrase began (for the rings from its beak), and that phrase's length
    pub since: f64,
    pub dur: f64,
    /// the reader's own: a cut round it
    pub mine: bool,
    /// cut clean through (a person's) rather than under tissue (a wild bird's)
    pub person: bool,
    /// how far in from off the sheet it has come (0 off .. 1 on its perch)
    pub here: f64,
}

const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The wren's convex pieces in its own frame (x toward its face, y down, feet at 0, size 1).
fn pieces(pose: &Pose, out: &mut Vec<Vec<[f64; 2]>>) {
    let s = pose.sing;
    let lift = 0.16 * s;
    // the head thrown back about the neck
    let tilt = -0.42 * s;
    let neck = [0.32, -0.86 - lift];
    let turn = |p: [f64; 2]| {
        let (c, sn) = (tilt.cos(), tilt.sin());
        let d = [p[0] - neck[0], p[1] - lift - neck[1]];
        [
            neck[0] + d[0] * c - d[1] * sn,
            neck[1] + d[0] * sn + d[1] * c,
        ]
    };
    let up = |p: [f64; 2]| [p[0], p[1] - lift];
    // body: an ellipse tipped a little back as it sings
    out.push(ellipse([0.0, -0.6 - lift], [0.5, 0.37], -0.12 * s, 22));
    // neck, filling between body and head
    out.push(
        [[0.12, -0.92], [0.36, -1.12], [0.64, -0.86], [0.36, -0.66]]
            .iter()
            .map(|p| turn(*p))
            .collect(),
    );
    // head
    let hc = turn([0.5, -1.0]);
    out.push(ellipse(hc, [0.25, 0.25], 0.0, 16));
    // the beak's two blades, parting as it sings
    let gape = 0.04 + 0.2 * s;
    out.push(
        [[0.68, -1.08], [1.14, -1.05 - gape], [0.72, -0.98]]
            .iter()
            .map(|p| turn(*p))
            .collect(),
    );
    out.push(
        [[0.72, -0.98], [1.08, -0.95 + gape], [0.66, -0.92]]
            .iter()
            .map(|p| turn(*p))
            .collect(),
    );
    // the tail: a wedge cocked up and back, fanned wider as it sings
    let ang = -2.05 - 0.15 * s;
    let len = 0.64 + 0.06 * s;
    let half = 0.07 + 0.11 * s;
    let base = [up([-0.36, -0.88]), up([-0.5, -0.66])];
    let mid = [
        (base[0][0] + base[1][0]) * 0.5,
        (base[0][1] + base[1][1]) * 0.5,
    ];
    let tip = [mid[0] + ang.cos() * len, mid[1] + ang.sin() * len];
    let side = [-ang.sin() * half, ang.cos() * half];
    out.push(vec![
        base[0],
        [tip[0] - side[0], tip[1] - side[1]],
        [tip[0] + side[0], tip[1] + side[1]],
        base[1],
    ]);
    // legs: two strips to the perch
    for (top, foot) in [([-0.08, -0.3], [-0.13, 0.0]), ([0.1, -0.3], [0.11, 0.0])] {
        out.push(strip(up(top), foot, 0.035));
    }
}

/// The slits left in black: the eye, the dark stripe through it, the wing's edge.
fn marks(pose: &Pose, out: &mut Vec<Vec<[f64; 2]>>) {
    let s = pose.sing;
    let lift = 0.16 * s;
    let tilt = -0.42 * s;
    let neck = [0.32, -0.86 - lift];
    let turn = |p: [f64; 2]| {
        let (c, sn) = (tilt.cos(), tilt.sin());
        let d = [p[0] - neck[0], p[1] - lift - neck[1]];
        [
            neck[0] + d[0] * c - d[1] * sn,
            neck[1] + d[0] * sn + d[1] * c,
        ]
    };
    out.push(ellipse(turn([0.6, -1.06]), [0.055, 0.055], 0.0, 10));
    // the stripe through the eye, toward the nape
    out.push(vec![
        turn([0.36, -1.03]),
        turn([0.72, -1.07]),
        turn([0.36, -1.0]),
    ]);
    // the wing's edge: a thin blade from the shoulder back over the body
    out.push(vec![
        [0.26, -0.84 - lift],
        [-0.34, -0.7 - lift],
        [0.22, -0.8 - lift],
    ]);
}

fn ellipse(c: [f64; 2], r: [f64; 2], rot: f64, n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let (x, y) = (a.cos() * r[0], a.sin() * r[1]);
            [
                c[0] + x * rot.cos() - y * rot.sin(),
                c[1] + x * rot.sin() + y * rot.cos(),
            ]
        })
        .collect()
}

fn strip(a: [f64; 2], b: [f64; 2], w: f64) -> Vec<[f64; 2]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let n = [-d[1] / l * w * 0.5, d[0] / l * w * 0.5];
    vec![
        [a[0] + n[0], a[1] + n[1]],
        [b[0] + n[0], b[1] + n[1]],
        [b[0] - n[0], b[1] - n[1]],
        [a[0] - n[0], a[1] - n[1]],
    ]
}

/// A convex piece grown outward by `d` (its own units), from its centre.
fn grown(rim: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = rim.len().max(1) as f64;
    let c = rim
        .iter()
        .fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
    rim.iter()
        .map(|p| {
            let v = [p[0] - c[0], p[1] - c[1]];
            let l = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
            [p[0] + v[0] / l * d, p[1] + v[1] / l * d]
        })
        .collect()
}

/// Where the wren's beak is on the sheet (px), for the song's rings.
pub fn beak(q: &Perch, pose: &Pose) -> [f64; 2] {
    let (o, f, s) = place(q, pose);
    let lift = 0.16 * pose.sing;
    [
        o[0] + f * 1.0 * s,
        o[1] + (-1.02 - lift - 0.2 * pose.sing) * s,
    ]
}

fn place(q: &Perch, pose: &Pose) -> ([f64; 2], f64, f64) {
    let s = q.s;
    let f = q.face;
    // laid in from the sheet's edge it faces away from
    let off = -(1.0 - pose.here).powi(2) * 0.6 * f * s * 12.0;
    ([q.at[0] + off, q.at[1] - (1.0 - pose.here) * s * 2.0], f, s)
}

/// Lays the wren on the sheet. `work` is the caller's room for its pieces, reused each frame.
pub fn wren(out: &mut Pieces, work: &mut Vec<Vec<[f64; 2]>>, q: &Perch, pose: &Pose) {
    if pose.here <= 0.0 {
        return;
    }
    let (o, f, s) = place(q, pose);
    let to = |p: &[f64; 2]| [o[0] + f * p[0] * s, o[1] + p[1] * s];
    work.clear();
    pieces(pose, work);
    let body = work.len();
    marks(pose, work);
    let px = |v: &Vec<[f64; 2]>| v.iter().map(to).collect::<Vec<_>>();
    if pose.mine {
        // a second cut round it: light, then black paper between
        let k = 4.0 / s.max(1.0);
        for piece in &work[..body] {
            out.over(&px(&grown(piece, 2.2 * k)), [1.0, 0.0, 0.0, 1.0]);
        }
        for piece in &work[..body] {
            out.over(&px(&grown(piece, 1.2 * k)), BLACK);
        }
    }
    let lum = if pose.person {
        1.0
    } else {
        0.4 + 0.32 * pose.sing
    } as f32;
    for piece in &work[..body] {
        out.over(&px(piece), [lum, 0.0, 0.0, 1.0]);
    }
    for piece in &work[body..] {
        out.over(&px(piece), BLACK);
    }
    rings(out, q, pose);
}

/// Rings of light from the beak while it sings, opening toward the diagonal and fading.
fn rings(out: &mut Pieces, q: &Perch, pose: &Pose) {
    if !(0.0..0.7).contains(&pose.since) || pose.here < 0.9 {
        return;
    }
    let b = beak(q, pose);
    let f = q.face;
    // toward the diagonal: down and forward for hers (on its high side), up and forward for his
    let aim: f64 = if f > 0.0 {
        0.55
    } else {
        std::f64::consts::PI + 0.55
    };
    for k in 0..3 {
        let t = pose.since - k as f64 * 0.07;
        if !(0.0..0.55).contains(&t) || t > pose.dur + 0.4 {
            continue;
        }
        let r = q.s * (0.25 + 1.6 * t);
        let w = q.s * 0.035;
        let fade = (1.0 - t / 0.55).powi(2);
        let n = 9;
        let inner: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let a = aim - 0.55 + 1.1 * i as f64 / (n - 1) as f64;
                [b[0] + a.cos() * r, b[1] + a.sin() * r]
            })
            .collect();
        let outer: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let a = aim - 0.55 + 1.1 * i as f64 / (n - 1) as f64;
                [b[0] + a.cos() * (r + w), b[1] + a.sin() * (r + w)]
            })
            .collect();
        out.light_band(&inner, &outer, 0.85 * fade);
    }
}
