//! What the experimenters' board adds round the nest once a run is judged: each ring's size scratched in
//! the crust beside it with the stick that drew it, a guess too near the hole to be told from it set just
//! beside it with a pencil tick to where it really ended, and the paper flag on a pin that stands by the
//! nearest guess so far. All in the sheet's pixels.

use crate::stage::View;
use toy_kit::paint::Painter;

/// A loop scratched round `c`, `r` across and `h` high, as ten strokes.
fn hoop(out: &mut Vec<[f32; 4]>, c: [f32; 2], r: f32, h: f32) {
    let at = |i: u32| {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        [c[0] + a.cos() * r, c[1] + a.sin() * h]
    };
    for i in 0..10 {
        let (a, b) = (at(i), at(i + 1));
        out.push([a[0], a[1], b[0], b[1]]);
    }
}

/// The numerals, as a stick scratches them: strokes on a grid two wide and four high (y down).
fn strokes(d: char) -> Vec<[f32; 4]> {
    if d == '8' {
        let mut v = Vec::with_capacity(20);
        hoop(&mut v, [1.0, 0.95], 0.8, 0.95);
        hoop(&mut v, [1.0, 2.95], 1.0, 1.05);
        return v;
    }
    let s: &[[f32; 4]] = match d {
        '1' => &[[1.0, 0.0, 1.0, 4.0], [0.4, 0.7, 1.0, 0.0]],
        '2' => &[
            [0.0, 0.8, 0.6, 0.0],
            [0.6, 0.0, 1.6, 0.1],
            [1.6, 0.1, 2.0, 1.0],
            [2.0, 1.0, 0.0, 4.0],
            [0.0, 4.0, 2.0, 4.0],
        ],
        '4' => &[
            [1.5, 0.0, 0.0, 2.8],
            [0.0, 2.8, 2.0, 2.8],
            [1.5, 0.0, 1.5, 4.0],
        ],
        '6' => &[
            [1.8, 0.0, 0.4, 1.4],
            [0.4, 1.4, 0.0, 3.2],
            [0.0, 3.2, 1.0, 4.0],
            [1.0, 4.0, 2.0, 3.0],
            [2.0, 3.0, 1.0, 2.0],
            [1.0, 2.0, 0.2, 2.4],
        ],
        'm' => &[
            [0.0, 1.6, 0.0, 4.0],
            [0.0, 2.0, 0.6, 1.6],
            [0.6, 1.6, 1.0, 2.0],
            [1.0, 2.0, 1.0, 4.0],
            [1.0, 2.0, 1.5, 1.6],
            [1.5, 1.6, 2.0, 2.0],
            [2.0, 2.0, 2.0, 4.0],
        ],
        _ => &[],
    };
    s.to_vec()
}

/// `text` scratched into the crust, its top left at `o`, `h` pixels high: a groove in shadow with its far
/// edge lit, as the rings are.
pub fn scratched_text(p: &mut Painter, v: &View, o: [f32; 2], h: f32, text: &str, alpha: f32) {
    let u = h / 4.0;
    let w = (0.11 * h).max(0.9 * v.pt);
    let lit = [v.sun[0] * w * 0.8, v.sun[1] * w * 0.8];
    let mut x = o[0];
    for ch in text.chars() {
        if ch == ' ' {
            x += u * 1.4;
            continue;
        }
        for s in &strokes(ch) {
            let a = [x + s[0] * u, o[1] + s[1] * u];
            let b = [x + s[2] * u, o[1] + s[3] * u];
            p.line(a, b, w, 0.7, [0.2, 0.19, 0.18, 0.9 * alpha]);
            p.line(
                [a[0] + lit[0], a[1] + lit[1]],
                [b[0] + lit[0], b[1] + lit[1]],
                w * 0.5,
                0.7,
                [1.0, 0.99, 0.96, 0.6 * alpha],
            );
        }
        x += u * 3.0;
    }
}

/// A ring's size scratched just outside it, up and to the right of the hole, once the ring is big enough
/// on the screen to be read beside: "1 m", then "2", "4", "8", "16".
pub fn ring_label(p: &mut Painter, v: &View, rad: f64, first: bool, alpha: f32) {
    let r = (rad * v.scale) as f32;
    let h = 15.0 * v.pt;
    if r < 2.0 * h || alpha <= 0.0 {
        return;
    }
    let c = v.px([0.0, 0.0]);
    let a = -1.2f32;
    let at = [
        c[0] + a.cos() * (r + 0.5 * h),
        c[1] + a.sin() * (r + 0.5 * h) - h,
    ];
    let n = rad.round() as u32;
    let text = if first {
        format!("{n} m")
    } else {
        n.to_string()
    };
    scratched_text(p, v, at, h, &text, alpha);
}

/// Where a mark is drawn: where its line ended, or, if that is so near the hole the two would be one blot,
/// just beside the hole the way it lay, `room` pixels out (the second is whether it was moved).
pub fn beside(v: &View, at: [f64; 2], room: f32) -> ([f32; 2], bool) {
    let c = v.px([0.0, 0.0]);
    let q = v.px(at);
    let d = [q[0] - c[0], q[1] - c[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if l >= room {
        return (q, false);
    }
    // exactly on it: set it up and to the right, away from the pin
    let f = if l > 0.5 {
        [d[0] / l, d[1] / l]
    } else {
        [0.7, -0.7]
    };
    ([c[0] + f[0] * room, c[1] + f[1] * room], true)
}

/// The pencil's short tick from a mark set beside the hole back to where its line really ended.
pub fn tick(p: &mut Painter, v: &View, from: [f32; 2], to: [f32; 2], alpha: f32) {
    let d = [to[0] - from[0], to[1] - from[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if l < 2.0 * v.pt {
        return;
    }
    let s = 0.45;
    p.line(
        [from[0] + d[0] * s, from[1] + d[1] * s],
        [to[0] - d[0] * 0.08, to[1] - d[1] * 0.08],
        0.6 * v.pt,
        0.6,
        [0.2, 0.2, 0.21, 0.8 * alpha],
    );
}

/// The paper flag on a pin, stuck in the crust at `c` (the pin's foot), `s` pixels tall, `k` of the way
/// pushed in (0 not there, 1 standing): a small pennant the board's nearest guess holds.
pub fn flag(p: &mut Painter, v: &View, c: [f32; 2], s: f32, k: f32, seed: u32) {
    if k <= 0.0 {
        return;
    }
    // set down from above: it drops the last of the way as it is pushed in
    let top = [c[0] + s * 0.05, c[1] - s * (0.6 + 0.4 * k)];
    let foot = [c[0], c[1] - s * 0.4 * (1.0 - k)];
    let sh = [-v.sun[0] * s * 0.5, -v.sun[1] * s * 0.5];
    // the pin's and the pennant's shadow, thrown along the crust
    p.line(
        foot,
        [foot[0] + sh[0], foot[1] + sh[1]],
        0.6 * v.pt,
        1.0,
        [0.0, 0.0, 0.0, 0.2],
    );
    let wave = 0.06 * s * ((seed % 7) as f32 - 3.0) / 3.0;
    let cloth = [
        top,
        [top[0] + s * 0.62, top[1] + s * 0.17 + wave],
        [top[0], top[1] + s * 0.36],
    ];
    let shadow: Vec<[f32; 2]> = cloth
        .iter()
        .map(|q| {
            let up = (foot[1] - q[1]) / s;
            [
                foot[0] + sh[0] * up + (q[0] - foot[0]) * 0.9,
                foot[1] + sh[1] * up,
            ]
        })
        .collect();
    for i in 0..3 {
        p.line(
            shadow[i],
            shadow[(i + 1) % 3],
            1.2 * v.pt,
            1.2,
            [0.0, 0.0, 0.0, 0.12],
        );
    }
    // the pin, and its bead
    p.line(
        foot,
        [top[0], top[1] - s * 0.04],
        0.55 * v.pt,
        0.6,
        [0.32, 0.31, 0.3, 1.0],
    );
    // the pennant: white paper filled with short strokes, its edge pencilled
    let rows = ((s * 0.36) / (0.9 * v.pt)).ceil().clamp(3.0, 40.0) as u32;
    for i in 0..=rows {
        let u = i as f32 / rows as f32;
        let y = top[1] + s * 0.36 * u;
        let reach = 1.0 - (2.0 * u - 1.0).abs();
        let x1 = top[0] + s * 0.62 * reach;
        let wy = wave * reach;
        p.line(
            [top[0], y],
            [x1, y + wy],
            0.8 * v.pt,
            0.5,
            [0.97, 0.96, 0.93, 1.0],
        );
    }
    for i in 0..3 {
        p.line(
            cloth[i],
            cloth[(i + 1) % 3],
            0.45 * v.pt,
            0.5,
            [0.15, 0.15, 0.16, 0.9],
        );
    }
    p.disc(
        [top[0], top[1] - s * 0.04],
        1.3 * v.pt,
        0.6,
        [0.12, 0.12, 0.12, 1.0],
    );
    p.disc(
        [
            top[0] + v.sun[0] * 0.5 * v.pt,
            top[1] - s * 0.04 + v.sun[1] * 0.5 * v.pt,
        ],
        0.5 * v.pt,
        0.6,
        [0.9, 0.9, 0.88, 0.8],
    );
}
