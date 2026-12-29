//! The payoff and the marks. A trout netted is lifted out of the stream to the middle of the glass and held
//! there, big, its spots and its buttery flank, then laid in its angler's row on the bank at the foot of the
//! picture, nose to the left, so that every angler's trout lie one over another and the longest shows at a
//! glance. The angler's own catches go back to the river. A hatch that ends with no trout leaves the
//! angler's fly in the row.

use crate::river::View;
use crate::round::{Game, Phase, NET, PLAYERS};
use crate::scene::{oil, Pen, COLOURS};
use toy_kit::paint::Painter;

/// The show's times (s after the round ended): lifted, held, laid down.
pub const LIFTED: f64 = 0.7;
pub const HELD: f64 = 3.6;
pub const LAID: f64 = 4.6;
/// The longest trout the rows have room for (m).
const LONGEST: f64 = 0.6;

fn smooth(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Row `i`'s place on the glass (points): its left end's centre, and the room it has along.
pub fn row(v: &View, i: usize) -> ([f64; 2], f64) {
    let top = v.size[1] * 0.845;
    let h = v.size[1] * 0.135 / PLAYERS as f64;
    (
        [v.size[0] * 0.1, top + h * (i as f64 + 0.5)],
        v.size[0] * 0.82,
    )
}

/// A trout's length on the glass in a row (points).
fn row_len(v: &View, size: f64) -> f64 {
    row(v, 0).1 * (size / LONGEST).min(1.0)
}

pub fn draw(p: &mut Painter, pen: &Pen, g: &Game) {
    let v = &pen.view;
    for i in 0..PLAYERS {
        let (at, _) = row(v, i);
        let mine = g.player == Some(i);
        let kept = g.marks[i];
        if kept.is_none() && !mine {
            continue;
        }
        // the angler's ribbon, tied to a peg in the grass
        let c = COLOURS[i];
        let r = if mine {
            4.2 + (g.t * 4.0).sin().abs() * 1.0
        } else {
            3.6
        };
        let peg = [at[0] - v.size[0] * 0.05, at[1]];
        p.disc(px(pen, peg), pen.pt(r), pen.pt(0.8), oil(c, 1.0));
        if let Some(m) = kept {
            // the one in the row is hidden while this angler's new trout is being laid over it
            let laying = matches!(g.phase, Phase::Ended { at, .. } if g.player == Some(i) && g.t - at < LAID);
            if laying {
                continue;
            }
            match m.size {
                Some(s) => {
                    let l = row_len(v, s);
                    side(p, pen, [at[0] + l * 0.5, at[1]], l, 1.0, i as u64 * 7 + 3);
                }
                None => laid_fly(p, pen, [at[0] + 8.0, at[1]], c),
            }
        }
    }
    if let Phase::Ended { at, fish } = g.phase {
        let k = g.t - at;
        match fish {
            Some(f) => lifted(p, pen, g, f, k),
            None => {
                if let Some(pl) = g.player {
                    let (to, _) = row(v, pl);
                    let from = v.at([g.cast.fly()[0], g.cast.fly()[1], 0.0]);
                    let u = smooth(k / 1.6);
                    let q = [
                        from[0] + (to[0] + 8.0 - from[0]) * u,
                        from[1] + (to[1] - from[1]) * u,
                    ];
                    laid_fly(p, pen, q, COLOURS[pl % 4]);
                }
            }
        }
    }
}

fn px(pen: &Pen, q: [f64; 2]) -> [f32; 2] {
    [(q[0] * pen.k) as f32, (q[1] * pen.k) as f32]
}

/// The netted trout: lifted to the middle, held, then laid in the row (or slipped back, the angler's own).
fn lifted(p: &mut Painter, pen: &Pen, g: &Game, f: usize, k: f64) {
    let v = &pen.view;
    let size = g.fish[f].size;
    let net = v.at([NET[0], NET[1], 0.4]);
    let stage = [v.size[0] * 0.5, v.size[1] * 0.40];
    let big = v.size[0] * 0.86 * (size / LONGEST).min(1.0).max(0.45);
    let small = size * crate::scene::FISH_SCALE * v.s_at(NET[1]);
    let (at, len, alpha) = if k < LIFTED {
        let u = smooth(k / LIFTED);
        (lerp(net, stage, u), small + (big - small) * u, 1.0)
    } else if k < HELD {
        (stage, big * (1.0 + 0.015 * ((k - LIFTED) * 9.0).sin()), 1.0)
    } else {
        let u = smooth((k - HELD) / (LAID - HELD));
        match g.player {
            Some(pl) => {
                let (row_at, _) = row(v, pl);
                let l = row_len(v, size);
                (
                    lerp(stage, [row_at[0] + l * 0.5, row_at[1]], u),
                    big + (l - big) * u,
                    1.0,
                )
            }
            None => {
                let lie = v.at([g.fish[f].lie[0], g.fish[f].lie[1], 0.0]);
                (lerp(stage, lie, u), big + (small - big) * u, 1.0 - u)
            }
        }
    };
    if k > LAID + 0.6 {
        return;
    }
    if (LIFTED..HELD).contains(&k) {
        // the light on it: drops falling from it back to the glass
        for d in 0..6 {
            let s = (k * 1.3 + d as f64 * 0.37).fract();
            let x = at[0] + (d as f64 - 2.5) * len * 0.12;
            let y = at[1] + len * 0.1 + s * v.size[1] * 0.12;
            p.disc(
                px(pen, [x, y]),
                pen.pt(1.6),
                pen.pt(1.0),
                oil([0.95, 0.96, 0.98], (0.7 * (1.0 - s)) as f32),
            );
        }
    }
    side(p, pen, at, len, alpha as f32, f as u64 * 11 + 5);
}

fn lerp(a: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// A fly laid on the grass: its hackle in its angler's colour, its wings.
fn laid_fly(p: &mut Painter, pen: &Pen, at: [f64; 2], c: [f32; 3]) {
    let q = px(pen, at);
    p.disc(q, pen.pt(3.0), pen.pt(0.8), oil(c, 1.0));
    p.line(
        q,
        [q[0] + pen.pt(4.0), q[1] - pen.pt(4.0)],
        pen.pt(1.6),
        pen.pt(0.6),
        oil([0.82, 0.80, 0.62], 1.0),
    );
    p.line(
        q,
        [q[0] - pen.pt(6.0), q[1] + pen.pt(1.0)],
        pen.pt(0.6),
        pen.pt(0.5),
        oil([0.4, 0.3, 0.15], 1.0),
    );
}

/// A brown trout from the side, nose to the right, `len` points long centred at `at`: olive back, buttery
/// flank, black spots and red ones haloed, the adipose fin, the square tail.
pub fn side(p: &mut Painter, pen: &Pen, at: [f64; 2], len: f64, a: f32, seed: u64) {
    let girth = |u: f64| {
        (0.5 - 0.5 * (std::f64::consts::TAU * (u * 0.82 + 0.06)).cos()).powf(0.7) * 0.105 + 0.012
    };
    let point = |u: f64, up: f64| px(pen, [at[0] + len * (u - 0.5), at[1] - len * up]);
    // the tail, the fins, then the body: belly, back, and the lateral wash between
    let tail = point(0.02, 0.0);
    p.line(
        tail,
        point(-0.07, 0.075),
        pen.pt(len * 0.03),
        pen.pt(1.0),
        oil([0.36, 0.30, 0.16], a),
    );
    p.line(
        tail,
        point(-0.07, -0.075),
        pen.pt(len * 0.03),
        pen.pt(1.0),
        oil([0.36, 0.30, 0.16], a),
    );
    p.line(
        point(0.46, 0.09),
        point(0.56, 0.15),
        pen.pt(len * 0.02),
        pen.pt(1.0),
        oil([0.40, 0.34, 0.18], a),
    );
    p.disc(
        point(0.2, 0.075),
        pen.pt(len * 0.014),
        pen.pt(0.8),
        oil([0.62, 0.20, 0.12], a),
    );
    let n = 22;
    for i in 0..n {
        let u = 0.06 + 0.9 * i as f64 / (n - 1) as f64;
        let g = girth(u);
        p.disc(
            point(u, -g * 0.35),
            pen.pt(len * g * 0.75),
            pen.pt(1.0),
            oil([0.86, 0.74, 0.40], a),
        );
        p.disc(
            point(u, g * 0.3),
            pen.pt(len * g * 0.72),
            pen.pt(1.0),
            oil([0.40, 0.36, 0.18], a),
        );
    }
    for i in 0..n {
        let u = 0.08 + 0.86 * i as f64 / (n - 1) as f64;
        let g = girth(u);
        p.disc(
            point(u, -g * 0.05),
            pen.pt(len * g * 0.5),
            pen.pt(len * 0.02),
            oil([0.64, 0.56, 0.30], a * 0.7),
        );
    }
    spots(p, pen, at, len, a, seed);
    // the eye and the jaw
    let eye = point(0.9, 0.025);
    p.disc(
        eye,
        pen.pt(len * 0.012 + 0.6),
        pen.pt(0.5),
        oil([0.10, 0.08, 0.05], a),
    );
    p.disc(
        eye,
        pen.pt(len * 0.005 + 0.3),
        pen.pt(0.4),
        oil([0.85, 0.75, 0.45], a),
    );
    p.line(
        point(0.93, -0.012),
        point(0.86, -0.03),
        pen.pt(len * 0.004 + 0.4),
        pen.pt(0.5),
        oil([0.22, 0.18, 0.10], a),
    );
}

/// The spots, black over the back, red with pale haloes along the flank.
fn spots(p: &mut Painter, pen: &Pen, at: [f64; 2], len: f64, a: f32, seed: u64) {
    let girth = |u: f64| {
        (0.5 - 0.5 * (std::f64::consts::TAU * (u * 0.82 + 0.06)).cos()).powf(0.7) * 0.105 + 0.012
    };
    let point = |u: f64, up: f64| px(pen, [at[0] + len * (u - 0.5), at[1] - len * up]);
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rand = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..26 {
        let u = 0.18 + 0.66 * rand();
        let g = girth(u);
        let up = (rand() * 1.1 - 0.15) * g * 0.8;
        p.disc(
            point(u, up),
            pen.pt(len * 0.008 + 0.6),
            pen.pt(0.6),
            oil([0.08, 0.07, 0.05], a * 0.9),
        );
    }
    for _ in 0..9 {
        let u = 0.25 + 0.55 * rand();
        let g = girth(u);
        let up = (rand() * 0.5 - 0.2) * g;
        let q = point(u, up);
        p.disc(
            q,
            pen.pt(len * 0.012 + 0.8),
            pen.pt(0.6),
            oil([0.95, 0.92, 0.85], a * 0.8),
        );
        p.disc(
            q,
            pen.pt(len * 0.007 + 0.5),
            pen.pt(0.5),
            oil([0.78, 0.16, 0.10], a),
        );
    }
}
