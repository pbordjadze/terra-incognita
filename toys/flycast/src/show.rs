//! The payoff and the marks. A trout netted comes up in the net at the angler's side with the line still
//! to its jaw, is held there a moment dripping, then is laid in its angler's row on the bank in the
//! foreground, nose to the right, after the evening's others: each row begins with its angler's hat (the
//! hat the angler wears while it is their evening), so every angler's evening lies one row over another
//! and the best shows at a glance. When the hatch ends at dusk the evening's row is lifted, larger, into
//! the middle of the bank for a moment under a lantern's light, then laid back. The angler's own catches go
//! back to the river. A hatch that ends with no trout leaves a fly by the hat.

use crate::river::View;
use crate::round::{Game, Mark, Phase, HELD, LANDED, LIFTED, PLAYERS, SHOWN};
use crate::scene::{net_at, oil, Pen, COLOURS, FISH_SCALE};
use toy_kit::paint::Painter;

/// How many metres of trout fill a row.
const ROW_M: f64 = 2.0;

fn smooth(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Row `i`'s place on the glass (points): its left end's centre, and the room it has along.
pub fn row(v: &View, i: usize) -> ([f64; 2], f64) {
    let top = v.size[1] * 0.835;
    let h = v.size[1] * 0.145 / PLAYERS as f64;
    (
        [v.size[0] * 0.07, top + h * (i as f64 + 0.5)],
        v.size[0] * 0.86,
    )
}

/// The trout in a row: each one's middle along from the row's start, and its length (points); and the
/// place and length the next would take.
fn layout(room: f64, trout: &[f64]) -> (Vec<(f64, f64)>, (f64, f64)) {
    let start = room * 0.07;
    let gap = room * 0.012;
    let fits = room - start;
    let lens: Vec<f64> = trout.iter().map(|s| fits * s / ROW_M).collect();
    let total: f64 = lens.iter().map(|l| l + gap).sum();
    let squeeze = if total > fits { fits / total } else { 1.0 };
    let mut x = start;
    let mut out = Vec::with_capacity(lens.len());
    for l in lens {
        out.push((x + l * 0.5 * squeeze, l));
        x += (l + gap) * squeeze;
    }
    (out, (x, fits / ROW_M))
}

pub fn draw(p: &mut Painter, pen: &Pen, g: &Game) {
    let v = &pen.view;
    let shown = match g.phase {
        Phase::Ended { at } => g.player.map(|pl| (pl, g.t - at)),
        _ => None,
    };
    for i in 0..PLAYERS {
        let Some(m) = &g.marks[i] else { continue };
        let (at, room) = row(v, i);
        let mine = g.player == Some(i);
        match shown {
            Some((pl, k)) if pl == i => {
                // the evening's row, lifted to the middle of the bank under the lantern, then laid back
                let u = smooth(k / 0.8) * (1.0 - smooth((k - (SHOWN - 1.2)) / 0.9));
                let used = layout(room, &m.trout).1 .0.max(room * 0.2);
                let big = (v.size[0] * 0.9 / used).min(1.7);
                let scale = 1.0 + (big - 1.0) * u;
                let mid = [(v.size[0] - used * big) * 0.5, v.size[1] * 0.79];
                let o = [at[0] + (mid[0] - at[0]) * u, at[1] + (mid[1] - at[1]) * u];
                lantern(p, pen, [o[0] + used * scale * 0.5, o[1]], used * scale, u);
                kept(p, pen, m, o, room, scale, 0.0);
            }
            _ => {
                let pulse = if mine { (g.t * 3.0).sin().abs() } else { 0.0 };
                kept(p, pen, m, at, room, 1.0, pulse);
            }
        }
    }
    if let Phase::Landing { fish, at } = g.phase {
        landing(p, pen, g, fish, g.t - at);
    }
}

fn px(pen: &Pen, q: [f64; 2]) -> [f32; 2] {
    [(q[0] * pen.k) as f32, (q[1] * pen.k) as f32]
}

/// One angler's row from `at` (points), `scale` times its size: the hat, the evening's trout nose to
/// tail, or a fly for a blank evening.
fn kept(p: &mut Painter, pen: &Pen, m: &Mark, at: [f64; 2], room: f64, scale: f64, pulse: f64) {
    let c = COLOURS[m.player % 4];
    hat(p, pen, at, 7.0 * scale * (1.0 + 0.12 * pulse), c);
    let (fish, _) = layout(room, &m.trout);
    if fish.is_empty() {
        laid_fly(p, pen, [at[0] + room * 0.09 * scale, at[1]], c, scale);
    }
    for (j, (x, l)) in fish.into_iter().enumerate() {
        let seed = (m.player * 31 + j * 7) as u64 + 3;
        side(p, pen, [at[0] + x * scale, at[1]], l * scale, 1.0, seed);
    }
}

/// A hat laid on the grass, its brim and crown in its angler's colour.
fn hat(p: &mut Painter, pen: &Pen, at: [f64; 2], r: f64, c: [f32; 3]) {
    let d = [c[0] * 0.75, c[1] * 0.75, c[2] * 0.75];
    p.disc(
        px(pen, [at[0] + r * 0.2, at[1] + r * 0.35]),
        pen.pt(r * 1.05),
        pen.pt(2.0),
        oil([0.08, 0.12, 0.05], 0.35),
    );
    p.disc(px(pen, at), pen.pt(r), pen.pt(0.8), oil(d, 1.0));
    p.disc(
        px(pen, [at[0], at[1] - r * 0.25]),
        pen.pt(r * 0.62),
        pen.pt(0.8),
        oil(c, 1.0),
    );
    p.ring(
        px(pen, [at[0], at[1] - r * 0.12]),
        pen.pt(r * 0.62),
        pen.pt(r * 0.14),
        pen.pt(0.5),
        oil([c[0] * 0.45, c[1] * 0.45, c[2] * 0.45], 1.0),
    );
}

/// The lantern's pool of light on the bank at dusk, under the evening's row: soft dabs, warm.
fn lantern(p: &mut Painter, pen: &Pen, at: [f64; 2], wide: f64, u: f64) {
    if u <= 0.0 {
        return;
    }
    for k in 0..7 {
        let x = (k as f64 / 6.0 - 0.5) * wide * 0.9;
        let r = wide * (0.16 + 0.04 * (k as f64 * 1.7).sin());
        p.disc(
            px(pen, [at[0] + x, at[1] + r * 0.1]),
            pen.pt(r),
            pen.pt(r * 0.9),
            oil([0.96, 0.84, 0.52], (0.16 * u) as f32),
        );
    }
}

/// A trout netted, `k` s after the net came up: in the net at the angler's side, the line to its jaw,
/// dripping; then carried to the end of its angler's row (or slipped back to its lie, the angler's own).
fn landing(p: &mut Painter, pen: &Pen, g: &Game, f: usize, k: f64) {
    let v = &pen.view;
    let size = g.fish[f].size;
    let jaw = g.in_net(f, k);
    let len = size * FISH_SCALE * v.s_at(jaw[1]) * 1.1;
    let hung = v.at([jaw[0] + size * 0.4, jaw[1] - 0.1, jaw[2] - 0.25]);
    let (at, l, a) = if k < HELD {
        (hung, len, 1.0)
    } else {
        let u = smooth((k - HELD) / (LANDED - HELD));
        match g
            .player
            .and_then(|pl| g.marks[pl].as_ref().map(|m| (pl, m)))
        {
            Some((pl, m)) => {
                let (row_at, room) = row(v, pl);
                let (_, (x, per_m)) = layout(room, &m.trout);
                let rl = per_m * size;
                let to = [row_at[0] + x + rl * 0.5, row_at[1]];
                // carried up off the water and down onto the grass
                let lift = (u * std::f64::consts::PI).sin() * v.size[1] * 0.04;
                (
                    [
                        hung[0] + (to[0] - hung[0]) * u,
                        hung[1] + (to[1] - hung[1]) * u - lift,
                    ],
                    len + (rl - len) * u,
                    1.0,
                )
            }
            None => {
                let lie = v.at([NET_BACK[0], NET_BACK[1], 0.0]);
                (
                    [
                        hung[0] + (lie[0] - hung[0]) * u,
                        hung[1] + (lie[1] - hung[1]) * u,
                    ],
                    len,
                    1.0 - u,
                )
            }
        }
    };
    side(p, pen, at, l, a as f32, f as u64 * 11 + 5);
    if k < HELD {
        if let Some((hoop, _)) = net_at(g) {
            // the mesh over it, and drops falling from it back to the stream
            let q = pen.at(hoop);
            p.disc(q, pen.m(0.3), pen.pt(2.0), pen.oil([0.60, 0.60, 0.50], 0.3));
        }
        if k > LIFTED * 0.5 {
            for d in 0..5 {
                let s = (k * 1.4 + d as f64 * 0.41).fract();
                let x = at[0] + (d as f64 - 2.0) * l * 0.14;
                let y = at[1] + l * 0.12 + s * v.size[1] * 0.05;
                p.disc(
                    px(pen, [x, y]),
                    pen.pt(1.4),
                    pen.pt(1.0),
                    pen.oil([0.95, 0.96, 0.98], (0.7 * (1.0 - s)) as f32),
                );
            }
        }
    }
}

/// Where a trout put back slips into the water (m): just out from the angler.
const NET_BACK: [f64; 2] = [0.8, 1.6];

/// A fly laid on the grass: its hackle in its angler's colour, its wings.
fn laid_fly(p: &mut Painter, pen: &Pen, at: [f64; 2], c: [f32; 3], scale: f64) {
    let q = px(pen, at);
    let s = scale;
    p.disc(q, pen.pt(3.0 * s), pen.pt(0.8), oil(c, 1.0));
    p.line(
        q,
        [q[0] + pen.pt(4.0 * s), q[1] - pen.pt(4.0 * s)],
        pen.pt(1.6 * s),
        pen.pt(0.6),
        oil([0.82, 0.80, 0.62], 1.0),
    );
    p.line(
        q,
        [q[0] - pen.pt(6.0 * s), q[1] + pen.pt(1.0 * s)],
        pen.pt(0.6 * s),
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
