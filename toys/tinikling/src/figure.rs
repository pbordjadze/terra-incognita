//! People as a newspaper cartoonist of 1950s Manila drew them: round heads with a cap of black hair,
//! dot eyes, a big nose and a wide grin, short sturdy bodies in loose shirts; packed shoulder to
//! shoulder, each nearer one papering over the one behind. Seen from behind, a head is all hair.

use crate::pencil::{Pencil, Rng};
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hair {
    /// a man's short crop
    Short,
    /// a woman's, drawn back into a bun
    Bun,
    /// a woven buri hat over a short crop
    Hat,
    /// a child's tuft
    Tuft,
}

/// How a head is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    pub hair: Hair,
    /// facing us (false: the back of the head)
    pub front: bool,
    /// 0 a smile, 1 laughing out loud
    pub laugh: f64,
    /// glasses (the one hidden in the crowd)
    pub glasses: bool,
    /// where the eyes look (−1..1)
    pub look: f64,
    /// a wince: eyes screwed shut, the mouth an O
    pub ouch: bool,
}

/// A head, centre `c`, radius `r`.
pub fn head(p: &mut Pencil, c: [f64; 2], r: f64, h: Head) {
    p.paper(c, r * 1.05);
    p.ellipse(c, r, r * 1.04, 1.3, 1.0);
    if !h.front {
        // all hair, but the nape and the ears
        p.fill(
            [c[0] - r, c[1] - r * 0.5],
            [c[0] + r, c[1] + r],
            0.9,
            &|q| {
                (q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2) < r * r * 0.92
                    && q[1] > c[1] - r * 0.55
            },
        );
        for s in [-1.0, 1.0] {
            p.curve(
                [c[0] + s * r * 0.95, c[1] + r * 0.1],
                [c[0] + s * r * 1.22, c[1] - r * 0.05],
                [c[0] + s * r * 0.95, c[1] - r * 0.3],
                1.0,
                1.0,
            );
        }
        hair_extra(p, c, r, h.hair, false);
        return;
    }
    // the cap of hair, its edge a low wave over the brow
    let brow = c[1] + r * 0.38;
    p.fill(
        [c[0] - r, brow - r * 0.2],
        [c[0] + r, c[1] + r * 1.05],
        0.9,
        &|q| {
            let d2 = (q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2);
            let edge = brow + 0.1 * r * ((q[0] - c[0]) / r * 5.0).sin();
            d2 < r * r * 0.95 && q[1] > edge
        },
    );
    let lx = c[0] + h.look * r * 0.18;
    features(p, c, r, h, lx);
    // the ears
    for s in [-1.0, 1.0] {
        p.curve(
            [c[0] + s * r * 0.97, c[1] + r * 0.15],
            [c[0] + s * r * 1.25, c[1] - r * 0.02],
            [c[0] + s * r * 0.95, c[1] - r * 0.25],
            1.0,
            1.0,
        );
    }
    hair_extra(p, c, r, h.hair, true);
}

/// The face: eyes, glasses, nose, mouth.
fn features(p: &mut Pencil, c: [f64; 2], r: f64, h: Head, lx: f64) {
    // the eyes: dots, or shut tight in a laugh
    for s in [-1.0, 1.0] {
        let e = [lx + s * 0.34 * r, c[1] + 0.12 * r];
        if h.ouch {
            // screwed shut: a chevron each, pointing in
            p.path(
                &[
                    [e[0] + s * 0.14 * r, e[1] + 0.12 * r],
                    [e[0] - s * 0.1 * r, e[1]],
                    [e[0] + s * 0.14 * r, e[1] - 0.12 * r],
                ],
                1.6,
                1.0,
            );
        } else if h.laugh > 0.5 {
            p.curve(
                [e[0] - 0.13 * r, e[1] - 0.02 * r],
                [e[0], e[1] + 0.14 * r],
                [e[0] + 0.13 * r, e[1] - 0.02 * r],
                1.1,
                1.0,
            );
        } else {
            p.ellipse(e, 0.05 * r, 0.075 * r, 2.0, 1.0);
        }
        if h.glasses {
            p.ellipse(e, 0.21 * r, 0.18 * r, 1.0, 1.0);
        }
    }
    if h.glasses {
        p.line(
            [lx - 0.13 * r, c[1] + 0.14 * r],
            [lx + 0.13 * r, c[1] + 0.14 * r],
            1.0,
            1.0,
        );
    }
    // the nose: big and round, a single hooked stroke
    let n = [lx + h.look * r * 0.1, c[1] - 0.08 * r];
    p.curve(
        [n[0] - 0.04 * r, n[1] + 0.2 * r],
        [n[0] - 0.42 * r, n[1] - 0.22 * r],
        [n[0] + 0.14 * r, n[1] - 0.14 * r],
        1.2,
        1.0,
    );
    // the mouth: a wide grin, or open and dark
    let m = [lx, c[1] - 0.52 * r];
    let w = 0.36 * r;
    if h.ouch {
        let (rx, ry) = (0.17 * r, 0.21 * r);
        let o = [m[0], m[1] - 0.06 * r];
        p.ellipse(o, rx, ry, 1.4, 1.0);
        p.fill([o[0] - rx, o[1] - ry], [o[0] + rx, o[1] + ry], 0.9, &|q| {
            ((q[0] - o[0]) / rx).powi(2) + ((q[1] - o[1]) / ry).powi(2) < 0.8
        });
    } else if h.laugh > 0.5 {
        p.line(
            [m[0] - w, m[1] + 0.06 * r],
            [m[0] + w, m[1] + 0.06 * r],
            1.1,
            1.0,
        );
        p.curve(
            [m[0] - w, m[1] + 0.06 * r],
            [m[0], m[1] - 0.42 * r],
            [m[0] + w, m[1] + 0.06 * r],
            1.1,
            1.0,
        );
        p.fill(
            [m[0] - w, m[1] - 0.2 * r],
            [m[0] + w, m[1] + 0.06 * r],
            0.8,
            &|q| {
                let u = (q[0] - m[0]) / w;
                u.abs() < 1.0 && q[1] < m[1] + 0.05 * r && q[1] > m[1] - 0.18 * r * (1.0 - u * u)
            },
        );
    } else {
        p.curve(
            [m[0] - w, m[1] + 0.08 * r],
            [m[0], m[1] - 0.16 * r],
            [m[0] + w, m[1] + 0.08 * r],
            1.1,
            1.0,
        );
    }
}

/// What sits on a head: a bun, a hat, a tuft.
fn hair_extra(p: &mut Pencil, c: [f64; 2], r: f64, hair: Hair, front: bool) {
    match hair {
        Hair::Bun => {
            let b = [c[0], c[1] + r * if front { 1.05 } else { 0.55 }];
            let br = r * 0.36;
            p.paper(b, br);
            p.ellipse(b, br, br * 0.9, 1.2, 1.0);
            p.fill([b[0] - br, b[1] - br], [b[0] + br, b[1] + br], 0.95, &|q| {
                (q[0] - b[0]).powi(2) + (q[1] - b[1]).powi(2) < br * br * 0.8
            });
        }
        Hair::Hat => {
            // a buri hat: a wide brim, a low crown, the weave crossed
            let y = c[1] + r * 0.55;
            let (bw, ch) = (r * 1.55, r * 0.6);
            p.paper_band(
                [c[0] - bw * 0.8, y + 0.05 * r],
                [c[0] + bw * 0.8, y + 0.05 * r],
                r * 0.22,
            );
            p.paper_band([c[0], y + 0.15 * r], [c[0], y + ch - 0.1 * r], r * 0.6);
            p.curve(
                [c[0] - bw, y],
                [c[0], y - 0.32 * r],
                [c[0] + bw, y],
                1.2,
                1.0,
            );
            p.curve(
                [c[0] - bw, y],
                [c[0], y + 0.2 * r],
                [c[0] + bw, y],
                1.2,
                1.0,
            );
            p.path(
                &[
                    [c[0] - r * 0.62, y + 0.08 * r],
                    [c[0] - r * 0.5, y + ch],
                    [c[0] + r * 0.5, y + ch],
                    [c[0] + r * 0.62, y + 0.08 * r],
                ],
                1.2,
                1.0,
            );
            p.line(
                [c[0] - r * 0.58, y + 0.25 * r],
                [c[0] + r * 0.58, y + 0.25 * r],
                1.3,
                1.0,
            );
        }
        Hair::Tuft => {
            let t = [c[0] + r * 0.1, c[1] + r * 0.98];
            p.curve(
                t,
                [t[0] + r * 0.1, t[1] + r * 0.4],
                [t[0] + r * 0.4, t[1] + r * 0.3],
                1.2,
                1.0,
            );
        }
        Hair::Short => {}
    }
}

/// A body from the shoulders down to `hip` (a packed crowd shows only so much): shoulders at `sh`,
/// half as wide as `w`, in a shirt of `cloth` (0 white, 1 striped, 2 dark, 3 checked).
#[allow(clippy::too_many_arguments)] // a body is all of these: where, how wide, its cloth, which way
pub fn torso(
    p: &mut Pencil,
    sh: [f64; 2],
    hip: [f64; 2],
    w: f64,
    cloth: u8,
    seed: u64,
    front: bool,
) {
    let mut g = Rng::new(seed);
    let hw = w * (0.85 + 0.1 * g.unit());
    p.paper_band(
        [sh[0], sh[1] - w * 0.3],
        [hip[0], hip[1] + w * 0.5],
        w * 0.95,
    );
    p.paper_band(
        [sh[0] - w * 0.55, sh[1] - w * 0.25],
        [sh[0] + w * 0.55, sh[1] - w * 0.25],
        w * 0.45,
    );
    for side in [-1.0, 1.0] {
        let q = [
            [sh[0] + side * hw, hip[1]],
            [sh[0] + side * w * 1.02, sh[1] - w * 0.45],
            [sh[0] + side * w * 0.75, sh[1]],
            [sh[0] + side * w * 0.25, sh[1] + w * 0.08],
        ];
        p.curve(
            q[0],
            [q[1][0] + side * w * 0.05, (q[0][1] + q[1][1]) * 0.5],
            q[1],
            1.25,
            1.0,
        );
        p.curve(q[1], [q[1][0], q[2][1]], q[2], 1.25, 1.0);
        p.line(q[2], q[3], 1.25, 1.0);
    }
    // the collar's V
    if front {
        p.path(
            &[
                [sh[0] - w * 0.25, sh[1] + w * 0.06],
                [sh[0], sh[1] - w * 0.3],
                [sh[0] + w * 0.25, sh[1] + w * 0.06],
            ],
            1.0,
            1.0,
        );
    }
    let inside = move |q: [f64; 2]| {
        let u = ((q[1] - hip[1]) / (sh[1] - hip[1])).clamp(0.0, 1.0);
        let half = hw + (w - hw) * u;
        q[1] > hip[1] && q[1] < sh[1] - w * 0.1 && (q[0] - sh[0]).abs() < half * 0.95
    };
    let lo = [sh[0] - w * 1.1, hip[1]];
    let hi = [sh[0] + w * 1.1, sh[1]];
    match cloth {
        1 => p.hatch(lo, hi, PI * 0.5, 6.0, 0.8, &inside, &|_| 0.6),
        2 => p.fill(lo, hi, 0.55, &inside),
        3 => {
            p.hatch(lo, hi, PI * 0.5, 7.0, 0.8, &inside, &|_| 0.5);
            p.hatch(lo, hi, 0.0, 7.0, 0.8, &inside, &|_| 0.5);
        }
        _ => {}
    }
}

/// An arm from the shoulder `a` by the elbow `e` to the hand `h`, a hand a small round mitt.
pub fn arm(p: &mut Pencil, a: [f64; 2], e: [f64; 2], h: [f64; 2], r: f64) {
    p.curve(a, e, h, 1.3, 1.0);
    p.paper(h, r);
    p.ellipse(h, r, r * 0.9, 1.1, 1.0);
}

/// A leg from the hip `a` by the knee `k` to the foot `f`, the foot a short oval pointing `dir`.
pub fn leg(p: &mut Pencil, a: [f64; 2], k: [f64; 2], f: [f64; 2], dir: f64, r: f64) {
    p.curve(a, k, f, 1.4, 1.0);
    let fc = [f[0] + dir * r * 0.8, f[1] - r * 0.15];
    p.paper(fc, r * 0.6);
    p.ellipse(fc, r * 1.1, r * 0.48, 1.2, 1.0);
}
