//! What is drawn in chalk on the board rather than cut: the forest behind, sketched fast at the start of
//! each nest the way Julius drew his lightning sketches before the camera; the rain cloud drawn stroke by
//! stroke as the rain comes; the rain; the silk; the tally of nests; the numbers by the players' ants.

use crate::stand::{hash, Kind, Stand};

/// A polyline drawn by hand: corners rounded (a few in-betweens on a Catmull-Rom curve).
pub fn smooth(pts: &[[f32; 2]], out: &mut Vec<[f32; 2]>) {
    out.clear();
    let n = pts.len();
    if n < 3 {
        out.extend_from_slice(pts);
        return;
    }
    for i in 0..n - 1 {
        let p0 = pts[i.saturating_sub(1)];
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = pts[(i + 2).min(n - 1)];
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (3.0 * b - a - 3.0 * c + d) * t3)
            };
            out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
        }
    }
    out.push(pts[n - 1]);
}

/// The digits as one hand writes them in chalk: a stroke or two each, in a box 0..1 wide and 0..1 tall.
fn digit(d: u8) -> &'static [&'static [[f32; 2]]] {
    match d {
        0 => &[&[
            [0.5, 0.0],
            [0.12, 0.25],
            [0.12, 0.75],
            [0.5, 1.0],
            [0.88, 0.75],
            [0.88, 0.25],
            [0.5, 0.0],
        ]],
        1 => &[&[[0.25, 0.22], [0.55, 0.0], [0.55, 1.0]]],
        2 => &[&[
            [0.1, 0.25],
            [0.35, 0.02],
            [0.72, 0.04],
            [0.88, 0.28],
            [0.7, 0.55],
            [0.1, 1.0],
            [0.95, 0.98],
        ]],
        3 => &[&[
            [0.12, 0.1],
            [0.5, 0.0],
            [0.85, 0.2],
            [0.48, 0.48],
            [0.9, 0.72],
            [0.55, 1.0],
            [0.1, 0.9],
        ]],
        4 => &[&[[0.68, 1.0], [0.68, 0.0], [0.05, 0.7], [0.95, 0.7]]],
        5 => &[&[
            [0.88, 0.0],
            [0.22, 0.02],
            [0.15, 0.45],
            [0.6, 0.38],
            [0.9, 0.66],
            [0.6, 1.0],
            [0.1, 0.9],
        ]],
        6 => &[&[
            [0.8, 0.05],
            [0.4, 0.12],
            [0.12, 0.6],
            [0.3, 0.98],
            [0.75, 0.95],
            [0.85, 0.66],
            [0.5, 0.5],
            [0.15, 0.65],
        ]],
        7 => &[&[[0.05, 0.02], [0.95, 0.0], [0.42, 1.0]]],
        8 => &[&[
            [0.5, 0.48],
            [0.15, 0.25],
            [0.5, 0.0],
            [0.85, 0.25],
            [0.5, 0.48],
            [0.1, 0.76],
            [0.5, 1.0],
            [0.9, 0.76],
            [0.5, 0.48],
        ]],
        _ => &[&[
            [0.86, 0.32],
            [0.5, 0.5],
            [0.15, 0.3],
            [0.5, 0.0],
            [0.86, 0.3],
            [0.8, 0.7],
            [0.42, 1.0],
        ]],
    }
}

/// A number written in chalk, `h` px tall, its top left at `at`.
#[allow(clippy::too_many_arguments)] // a number is all of these: where, how big, how bright, which chalk
pub fn number(
    st: &mut Stand,
    work: &mut Vec<[f32; 2]>,
    n: u32,
    at: [f32; 2],
    h: f32,
    alpha: f32,
    seed: f32,
    kind: Kind,
) {
    let s = n.to_string();
    let w = h * 0.62;
    for (i, ch) in s.bytes().enumerate() {
        let d = ch.wrapping_sub(b'0').min(9);
        let x0 = at[0] + i as f32 * w * 1.05;
        for (k, stroke) in digit(d).iter().enumerate() {
            let pts: Vec<[f32; 2]> = stroke
                .iter()
                .enumerate()
                .map(|(j, p)| {
                    let jx = (hash(seed + j as f32, k as f32) - 0.5) * 0.06 * h;
                    [x0 + p[0] * w + jx, at[1] + p[1] * h]
                })
                .collect();
            smooth(&pts, work);
            st.chalk(
                work,
                0.12 * h,
                alpha,
                seed + k as f32 + i as f32 * 3.0,
                kind,
                1.0,
            );
        }
    }
}

/// The forest behind, sketched in chalk: tall trunks with buttresses, lianas looping between them, and fan
/// palms' (Licuala) round fans of folded leaflets: polylines in screen fractions, made once a nest.
pub fn forest(seed: f32) -> Vec<Vec<[f32; 2]>> {
    let mut out = Vec::new();
    let r = |k: f32| hash(seed, k);
    // trunks, from the board's foot up past its top
    for i in 0..3 {
        let x = [0.04, 0.83, 0.95][i] + (r(i as f32) - 0.5) * 0.03;
        let w = 0.012 + 0.012 * r(10.0 + i as f32);
        for side in [-1.0f32, 1.0] {
            let mut l = Vec::new();
            for k in 0..9 {
                let y = 1.05 - k as f32 * 0.14;
                let flare = if k < 2 { (2 - k) as f32 * 0.018 } else { 0.0 };
                l.push([
                    x + side * (w + flare) + (r(i as f32 * 7.0 + k as f32) - 0.5) * 0.006,
                    y,
                ]);
            }
            out.push(l);
        }
    }
    // lianas: long loops hanging from above
    for i in 0..4 {
        let x0 = 0.05 + 0.3 * i as f32 + r(30.0 + i as f32) * 0.1;
        let x1 = x0 + 0.12 + 0.1 * r(40.0 + i as f32);
        let sag = 0.25 + 0.3 * r(50.0 + i as f32);
        out.push(
            (0..=12)
                .map(|k| {
                    let u = k as f32 / 12.0;
                    [
                        x0 + (x1 - x0) * u,
                        -0.02 + sag * (std::f32::consts::PI * u).sin(),
                    ]
                })
                .collect(),
        );
    }
    // fan palms: a stalk and a round fan of leaflets with split, drooping tips
    for (i, (cx, cy, rr)) in [(0.1, 0.62, 0.11), (0.9, 0.55, 0.1), (0.55, 0.72, 0.08)]
        .iter()
        .enumerate()
    {
        let fi = i as f32;
        out.push(vec![
            [*cx, 1.05],
            [cx + 0.01 * (r(60.0 + fi) - 0.5), (cy + 1.05) * 0.5],
            [*cx, *cy],
        ]);
        let n = 15;
        for k in 0..n {
            let a = std::f32::consts::PI * (1.05 + 0.9 * k as f32 / (n - 1) as f32)
                + (r(70.0 + fi * 20.0 + k as f32) - 0.5) * 0.08;
            let len = rr * (0.85 + 0.25 * r(90.0 + fi * 20.0 + k as f32));
            let (dx, dy) = (a.cos() * len, a.sin() * len * 1.6);
            out.push(vec![
                [*cx, *cy],
                [cx + dx * 0.55, cy + dy * 0.55],
                [cx + dx, cy + dy + 0.012],
                [cx + dx * 1.04, cy + dy + 0.03],
            ]);
        }
    }
    out
}

/// The rain cloud, its strokes in order, in a box 0..1 (drawn as much as the rain is near).
pub fn cloud() -> Vec<Vec<[f32; 2]>> {
    let mut out = Vec::new();
    out.push(vec![[0.02, 0.8], [0.98, 0.8]]);
    for (cx, cy, r) in [
        (0.2, 0.62, 0.2),
        (0.42, 0.42, 0.26),
        (0.68, 0.48, 0.22),
        (0.86, 0.66, 0.14),
    ] {
        out.push(
            (0..=10)
                .map(|k| {
                    let a = std::f32::consts::PI * (1.0 + k as f32 / 10.0);
                    [cx + r * a.cos(), cy + r * 1.1 * a.sin()]
                })
                .collect(),
        );
    }
    out
}

/// Strokes in order drawn up to `upto` of all of them (a sketch being made): each stroke's share.
#[allow(clippy::too_many_arguments)] // the lines, where they go, and the stick: width, alpha, how far drawn, seed
pub fn sketch(
    st: &mut Stand,
    work: &mut Vec<[f32; 2]>,
    lines: &[Vec<[f32; 2]>],
    place: impl Fn([f32; 2]) -> [f32; 2],
    w: f32,
    alpha: f32,
    upto: f32,
    seed: f32,
) {
    let n = lines.len().max(1) as f32;
    for (i, l) in lines.iter().enumerate() {
        let u = (upto * n - i as f32).clamp(0.0, 1.0);
        if u <= 0.0 {
            break;
        }
        let pts: Vec<[f32; 2]> = l.iter().map(|p| place(*p)).collect();
        smooth(&pts, work);
        st.chalk(work, w, alpha, seed + i as f32 * 1.7, Kind::Chalk, u);
    }
}

/// Rain in chalk: short slanting dashes, new places every exposure, `n` of them over the box.
/// (the colourist leaves the rain white where it crosses a leaf)
pub fn rain(
    st: &mut Stand,
    dye: &mut crate::dye::Dye,
    size: [f32; 2],
    frame: f32,
    amount: f32,
    ppp: f32,
) {
    let n = (amount.clamp(0.0, 1.0) * 140.0) as usize;
    for i in 0..n {
        let x = hash(i as f32, frame) * size[0] * 1.1;
        let y = hash(frame, i as f32 + 0.5) * size[1];
        let l = (14.0 + 18.0 * hash(i as f32, 3.0)) * ppp;
        let (a, b) = ([x, y], [x - 0.3 * l, y + l]);
        st.chalk(&[a, b], 1.6 * ppp, 0.7, i as f32, Kind::Chalk, 1.0);
        dye.wash(
            &crate::stand::bar(a, b, 2.0 * ppp, 2.0 * ppp),
            [1.0, 1.0, 1.0],
            0.85,
            0.5 * ppp,
            i as f32,
        );
    }
}

/// Tally strokes, a gate of five, `h` tall, from `at`.
pub fn tally(st: &mut Stand, n: u32, at: [f32; 2], h: f32, seed: f32) {
    let n = n.min(40);
    for i in 0..n {
        let g = (i / 5) as f32;
        let k = i % 5;
        let x = at[0] + g * h * 1.1 + k as f32 * h * 0.2;
        let jit = (hash(seed, i as f32) - 0.5) * 0.1 * h;
        if k == 4 {
            let x0 = at[0] + g * h * 1.1 - 0.08 * h;
            st.chalk(
                &[[x0, at[1] + 0.75 * h], [x0 + 0.95 * h, at[1] + 0.2 * h]],
                0.1 * h,
                0.85,
                seed + i as f32,
                Kind::Chalk,
                1.0,
            );
        } else {
            st.chalk(
                &[[x + jit, at[1]], [x - jit, at[1] + h]],
                0.1 * h,
                0.85,
                seed + i as f32,
                Kind::Chalk,
                1.0,
            );
        }
    }
}
