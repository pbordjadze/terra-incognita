//! The people and the marks on a sheet: each handler at his pen, the prize rosettes that keep the score, the
//! burst of strokes a cartoon of the 1920s drew round a figure beside itself with joy, and the drawn hand
//! that points each player to their half before a match. Each player's things share one mark: the bottom
//! player's are brushed solid black (their dog, the handler's coat, their rosettes), the top player's
//! hatched in close pen lines, as their black and tan dog is.

use crate::field::{left, Field, PEN_W};
use crate::ink::{at, Pen, INK};
use toy_kit::paint::pm;

/// The handler drawn a little larger than life, as the animals are.
const H: f64 = 1.5;

/// Seat k's way up the field (toward the middle).
pub fn up(k: usize) -> [f64; 2] {
    if k == 0 {
        [0.0, 1.0]
    } else {
        [0.0, -1.0]
    }
}

/// Where seat k's handler stands: beyond the wing on his left, by the pen's corner, leaning on the wall.
pub fn handler_at(f: Field, k: usize) -> [f64; 2] {
    let (front, face) = f.front(k);
    [left(k) * (PEN_W * 0.5 + 2.1), front - face * 0.9]
}

/// A flat cap from above, its middle `c`, its peak toward `u`, `z` times its size: a tweed crown (hatched)
/// over a stiff peak brushed black, a button on top.
fn cap(pen: &mut Pen, c: [f64; 2], u: [f64; 2], z: f64) {
    let g = [-u[1], u[0]];
    // the peak out in front of the crown, the crown's back a little wider than its front
    let peak = at(c, u, 0.27 * H * z, 0.0);
    pen.fill(peak, g, 0.21 * H * z, 0.11 * H * z, 0.0);
    pen.fill(c, u, 0.25 * H * z, 0.23 * H * z, 1.0);
    pen.outline(c, u, 0.25 * H * z, 0.23 * H * z, 1.5, 0, 0.0);
    // the seam where the crown is snapped down to the peak
    pen.line(
        at(c, u, 0.17 * H * z, -0.17 * H * z),
        at(c, u, 0.21 * H * z, 0.17 * H * z),
        1.1,
    );
    for i in -1..=2 {
        let o = i as f64 * 0.07 * H * z;
        pen.faint(
            at(c, u, o - 0.1 * H * z, -0.12 * H * z),
            at(c, u, o + 0.02 * H * z, 0.13 * H * z),
            0.9,
            0.85,
        );
    }
    pen.dot(at(c, u, -0.03 * H * z, 0.0), 0.03 * z, 0.0);
}

/// Seat k's handler from above: the shoulders of his coat (his player's mark on it), his flat cap over them,
/// one hand on his hip and the other holding his crook out over the wall toward the gate. `cheer` (0..)
/// is how high he has thrown his cap.
pub fn handler(pen: &mut Pen, f: Field, k: usize, cheer: f64) {
    let u = up(k);
    let c = handler_at(f, k);
    // toward the gate is on his right (across his heading, negative)
    let toward = -1.0;
    let back = at(c, u, -0.08 * H, 0.0);
    // the crook first, so the arm lies over it: from the hand forward over the wall, the hook at its top
    let hand = at(c, u, 0.55 * H, toward * 0.7 * H);
    let lift = cheer.min(1.0);
    let tip = at(
        hand,
        u,
        1.45 * H + 0.5 * lift,
        toward * (0.35 - 0.3 * lift) * H,
    );
    pen.line(hand, tip, 1.6);
    let hook = [
        at(tip, u, 0.14, toward * 0.06),
        at(tip, u, 0.24, toward * -0.06),
        at(tip, u, 0.16, toward * -0.2),
        at(tip, u, 0.04, toward * -0.22),
    ];
    pen.path(&[tip, hook[0], hook[1], hook[2], hook[3]], 1.6);
    // the coat: his shoulders, one broad round-ended band, its sleeves down to his two hands on the crook
    let mark = if k == 0 { 0.0 } else { 1.0 };
    let (ls, rs) = (
        at(back, u, 0.0, -toward * 0.4 * H),
        at(back, u, 0.0, toward * 0.4 * H),
    );
    let other = at(c, u, 0.42 * H, toward * 0.25 * H);
    pen.line(rs, hand, 4.2);
    pen.line(ls, other, 4.2);
    // the coat itself light (the paper inside its outline), so from above he reads as a man in a coat, his
    // player's mark on his collar and in its weave: a black muffler for the bottom player, the top's coat
    // hatched in open lines
    pen.dab(ls, rs, 0.24 * H, 1.0);
    if k == 0 {
        pen.dab(
            at(back, u, 0.02 * H, -0.2 * H),
            at(back, u, 0.02 * H, 0.2 * H),
            0.075 * H,
            mark,
        );
    } else {
        for i in -2..=2 {
            let o = i as f64 * 0.16 * H;
            pen.line(
                at(back, u, -0.17 * H, o - 0.05),
                at(back, u, 0.17 * H, o + 0.05),
                1.1,
            );
        }
    }
    let rim = [
        at(ls, u, 0.0, 0.0),
        at(back, u, -0.25 * H, -toward * 0.3 * H),
        at(back, u, -0.26 * H, toward * 0.3 * H),
        at(rs, u, -0.05, toward * 0.2 * H),
        at(rs, u, 0.22 * H, 0.0),
        at(back, u, 0.24 * H, toward * 0.25 * H),
    ];
    pen.path(&rim, 1.5);
    pen.path(
        &[
            ls,
            at(ls, u, -0.2 * H, -toward * 0.15 * H),
            at(back, u, -0.25 * H, -toward * 0.3 * H),
        ],
        1.5,
    );
    pen.path(
        &[
            ls,
            at(ls, u, 0.2 * H, -toward * 0.1 * H),
            at(back, u, 0.24 * H, -toward * 0.25 * H),
        ],
        1.5,
    );
    pen.dot(other, 0.08 * H, 1.0);
    pen.ring(other, 0.08 * H, 1.0);
    pen.dot(hand, 0.08 * H, 1.0);
    pen.ring(hand, 0.08 * H, 1.0);
    if cheer > 0.02 {
        // his bare head, the cap up in the air turning over, and the strokes of his joy round him
        pen.fill(c, u, 0.19 * H, 0.17 * H, 1.0);
        pen.outline(c, u, 0.19 * H, 0.17 * H, 1.3, 0, 0.0);
        for i in -1..=1 {
            let o = i as f64 * 0.06 * H;
            pen.line(at(c, u, -0.12 * H, o), at(c, u, 0.02 * H, o * 1.4), 1.0);
        }
        let spin = cheer * 2.4;
        let cu = [
            u[0] * spin.cos() - u[1] * spin.sin(),
            u[0] * spin.sin() + u[1] * spin.cos(),
        ];
        cap(
            pen,
            at(c, u, 0.4 + 1.5 * cheer, -toward * 0.6 * cheer),
            cu,
            1.0 + 0.45 * cheer.min(1.6),
        );
        burst(pen, c, 1.0 * H, 1.6 * H, 7, cheer);
    } else {
        cap(pen, at(c, u, 0.1 * H, 0.0), u, 1.0);
    }
}

/// A cartoon's strokes of joy round `c`: `n` short lines between radii `r0` and `r1`, their lengths
/// pulsing with `beat`.
pub fn burst(pen: &mut Pen, c: [f64; 2], r0: f64, r1: f64, n: usize, beat: f64) {
    for i in 0..n {
        let a = i as f64 / n as f64 * std::f64::consts::TAU + 0.3;
        let d = [a.cos(), a.sin()];
        let long = if i % 2 == 0 { 1.0 } else { 0.7 };
        let r = r0 + (r1 - r0) * (0.4 + 0.6 * (beat * 3.0 + i as f64).sin().abs()) * long;
        pen.line(
            [c[0] + d[0] * r0, c[1] + d[1] * r0],
            [c[0] + d[0] * r, c[1] + d[1] * r],
            1.7,
        );
    }
}

/// Where seat k's score rosettes are pinned: on the far side of its right-hand wing (field metres).
pub fn rosette_at(f: Field, k: usize, i: u32) -> [f64; 2] {
    let (front, face) = f.front(k);
    let x = -left(k) * (PEN_W * 0.5 + 1.62 + 1.15 * i as f64);
    let y = f.wing_y(k, x).unwrap_or(front) - face * 1.0;
    [x, y]
}

/// A rosette's two ribbons hanging from under its frills toward `down`, splayed a little, each cut in a
/// swallowtail at its end, the paper's white inside its outline (a won rosette's in its player's mark).
fn ribbons(pen: &mut Pen, k: usize, c: [f64; 2], r: f64, down: [f64; 2], won: bool) {
    // the ribbons: two tails hanging from under the frills, splayed a little, each cut in a swallowtail
    // at its end, the paper's white inside its outline (a won rosette's tails in its player's mark)
    let paper = pm([1.0, 1.0, 1.0, 1.0]);
    let ppp = pen.sheet.ppp;
    let side = [-down[1], down[0]];
    for s in [-1.0, 1.0] {
        let p = |along: f64, across: f64| {
            [
                c[0] + down[0] * along * r + side[0] * across * r,
                c[1] + down[1] * along * r + side[1] * across * r,
            ]
        };
        let (top, end) = (s * 0.18, s * 0.62);
        let hw = 0.24;
        let (a, b) = (p(0.3, top), p(2.1, end));
        pen.painter.line(
            [a[0] as f32, a[1] as f32],
            [b[0] as f32, b[1] as f32],
            (hw * r) as f32,
            (0.6 * ppp) as f32,
            paper,
        );
        let tail = [
            p(0.3, top - hw),
            p(2.2, end - hw),
            p(1.9, end),
            p(2.2, end + hw),
            p(0.3, top + hw),
        ];
        pen.stroke_poly_px(&tail, 1.3, 0.0, 1.0);
        if won {
            // the player's mark down the tail's middle
            let w = if k == 0 { 2.4 } else { 1.0 };
            pen.stroke_px(
                p(0.9, top + (end - top) * 0.33),
                p(1.75, end * 0.97),
                w,
                0.0,
                1.0,
            );
        }
    }
}

/// One mark of seat k's score: a prize rosette, `r` px across its frills, at `c` (px), its two ribbons
/// hanging toward `down` (unit, px). Won, its middle is filled in the player's mark; `age` seconds after it
/// was won it is still being pinned (larger, and strokes round it).
pub fn rosette(pen: &mut Pen, k: usize, c: [f64; 2], r: f64, down: [f64; 2], won: bool, age: f64) {
    let pop = if won && age < 0.5 {
        1.0 + 0.6 * (1.0 - age / 0.5).powi(2)
    } else {
        1.0
    };
    let r = r * pop;
    let ppp = pen.sheet.ppp;
    ribbons(pen, k, c, r, down, won);
    let paper = pm([1.0, 1.0, 1.0, 1.0]);
    pen.painter.disc(
        [c[0] as f32, c[1] as f32],
        r as f32,
        (0.6 * ppp) as f32,
        paper,
    );
    // the frills: a scalloped ring, drawn in two strokes
    let n = 11;
    let mut pts = [[0.0; 2]; 2 * 11 + 3];
    for (i, q) in pts.iter_mut().enumerate() {
        let a = i as f64 / (n * 2) as f64 * std::f64::consts::TAU;
        let rr = r * if i % 2 == 0 { 1.0 } else { 0.8 };
        *q = [c[0] + rr * a.cos(), c[1] + rr * a.sin()];
    }
    pen.stroke_poly_px(&pts[..n + 2], 1.5, 0.0, 1.0);
    pen.stroke_poly_px(&pts[n..], 1.5, 0.0, 1.0);
    let inner = r * 0.6;
    if won {
        if k == 0 {
            pen.painter.disc(
                [c[0] as f32, c[1] as f32],
                inner as f32,
                (0.6 * ppp) as f32,
                pm([INK[0], INK[1], INK[2], 1.0]),
            );
        } else {
            for i in -3..=3 {
                let o = i as f64 * inner * 0.27;
                let h = (inner * inner - o * o).max(0.0).sqrt() * 0.95;
                let d = [
                    std::f64::consts::FRAC_1_SQRT_2,
                    std::f64::consts::FRAC_1_SQRT_2,
                ];
                let n = [-d[1], d[0]];
                let m = [c[0] + n[0] * o, c[1] + n[1] * o];
                pen.stroke_px(
                    [m[0] - d[0] * h, m[1] - d[1] * h],
                    [m[0] + d[0] * h, m[1] + d[1] * h],
                    1.5,
                    0.0,
                    1.0,
                );
            }
        }
        if age < 0.9 {
            for i in 0..8 {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let (r0, r1) = (r * 1.25, r * (1.6 + 0.6 * (1.0 - age / 0.9)));
                let d = [a.cos(), a.sin()];
                pen.stroke_px(
                    [c[0] + d[0] * r0, c[1] + d[1] * r0],
                    [c[0] + d[0] * r1, c[1] + d[1] * r1],
                    1.4,
                    0.0,
                    1.0,
                );
            }
        }
    }
    // the ring round its middle
    let mut ring = [[0.0; 2]; 20];
    for (i, q) in ring.iter_mut().enumerate() {
        let a = i as f64 / 18.0 * std::f64::consts::TAU;
        *q = [c[0] + inner * a.cos(), c[1] + inner * a.sin()];
    }
    pen.stroke_poly_px(&ring, 1.3, 0.0, 1.0);
}

/// A drawn hand as the printer's pointing hand shows it, side on, its finger pointing along `u`, at `c`
/// (field metres): a shirt cuff, the back of the hand, three fingers curled under the first, which points,
/// and the thumb over them. Before a match one points into each player's half.
pub fn hand(pen: &mut Pen, c: [f64; 2], u: [f64; 2]) {
    let z = 1.35;
    let p = |x: f64, y: f64| at(c, u, x * z, y * z);
    // the cuff, two lines round it
    pen.dab(p(-1.08, -0.3), p(-1.08, 0.3), 0.15 * z, 1.0);
    pen.path(
        &[
            p(-1.25, -0.38),
            p(-0.92, -0.38),
            p(-0.92, 0.38),
            p(-1.25, 0.38),
            p(-1.25, -0.38),
        ],
        1.4,
    );
    pen.line(p(-1.15, -0.36), p(-1.15, 0.36), 0.9);
    // the pointing finger, white inside its outline, its nail at the tip
    pen.dab(p(-0.2, 0.27), p(0.78, 0.27), 0.075 * z, 1.0);
    pen.path(
        &[
            p(-0.25, 0.36),
            p(0.78, 0.36),
            p(0.87, 0.33),
            p(0.89, 0.25),
            p(0.82, 0.19),
            p(0.0, 0.18),
        ],
        1.4,
    );
    pen.path(&[p(0.66, 0.34), p(0.7, 0.28), p(0.8, 0.29)], 0.9);
    // the back of the hand
    pen.fill(p(-0.5, -0.02), u, 0.42 * z, 0.36 * z, 1.0);
    pen.path(&[p(-0.9, 0.34), p(-0.3, 0.37), p(-0.1, 0.3)], 1.4);
    pen.path(&[p(-0.9, -0.36), p(-0.4, -0.4), p(-0.1, -0.34)], 1.4);
    // three fingers curled under the first
    for (i, y) in [0.07, -0.1, -0.26].into_iter().enumerate() {
        let k = p(-0.04 - 0.03 * i as f64, y);
        pen.fill(k, u, 0.13 * z, 0.08 * z, 1.0);
        pen.outline(k, u, 0.13 * z, 0.08 * z, 1.3, 0, 0.0);
    }
    // the thumb, laid along the top
    pen.path(
        &[p(-0.7, 0.3), p(-0.5, 0.47), p(-0.25, 0.46), p(-0.12, 0.38)],
        1.3,
    );
}

/// Where seat k's tally stick lies: on the ground beside the pen's right-hand hurdles, beyond its wing, its
/// first notch by the field's end and its last by the gate (field metres: its two ends). Clear of the
/// screen's corners, where the frame keeps its buttons.
pub fn tally_at(f: Field, k: usize) -> ([f64; 2], [f64; 2]) {
    let (front, face) = f.front(k);
    let x = -left(k) * (PEN_W * 0.5 + 0.85);
    ([x, -face * f.hl + face * 0.5], [x, front - face * 1.0])
}

/// Seat k's tally: one shepherd's hazel stick with a V cut into its field-side edge for each sheep it must
/// pen to win (`need`, more than half the flock), cut deep and inked black for each sheep in its pen (`n`),
/// a pencilled tick where the rest are to go; the newest cut `fresh` seconds ago drawn with strokes round
/// it. The last notch, the one that wins, is cut deeper with a cross beside it; so a glance at the two
/// sticks says who is nearer and that it takes more than half.
pub fn tally(pen: &mut Pen, f: Field, k: usize, n: usize, need: usize, fresh: f64) {
    let (a, b) = tally_at(f, k);
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    let t = [d[0] / l, d[1] / l];
    let w = 0.27;
    // the edge away from the pen's hurdles takes the cuts, so the stick and the hurdles never read as a pair of rails
    let e = left(k) * if k == 0 { 1.0 } else { -1.0 };
    let step = l / (need as f64 + 0.2);
    let mid = |i: usize| step * (i as f64 + 0.6);
    // the stick: the paper's white inside its outline, its back edge one stroke, its ends cut slant
    pen.dab(a, b, w, 1.0);
    pen.line(at(a, t, 0.0, -e * w), at(b, t, 0.0, -e * w), 1.7);
    pen.line(at(a, t, 0.0, -e * w), at(a, t, -0.07, e * w), 1.3);
    pen.line(at(b, t, 0.0, -e * w), at(b, t, 0.09, e * w), 1.3);
    // the notched edge: straight between the cuts, a V into the wood at each one made
    let mut edge = [[0.0; 2]; 3 * 8 + 2];
    let mut m = 0;
    edge[m] = at(a, t, -0.07, e * w);
    m += 1;
    for i in 0..need.min(8) {
        let c = mid(i);
        if i < n {
            let (half, deep) = if i + 1 == need {
                (0.17, 1.15 * w)
            } else {
                (0.13, 0.9 * w)
            };
            edge[m] = at(a, t, c - half, e * w);
            edge[m + 1] = at(a, t, c, e * (w - deep));
            edge[m + 2] = at(a, t, c + half, e * w);
            m += 3;
            // the cut's dark: inked down into the V
            let v = at(a, t, c, e * (w - deep * 0.62));
            pen.dab(at(a, t, c, e * (w - deep * 0.2)), v, half * 0.32, 0.0);
            if i + 1 == n && fresh < 0.7 {
                let grow = 1.0 - fresh / 0.7;
                for j in [-1.0, 0.0, 1.0] {
                    let o = at(a, t, c + j * 0.22, e * (w + 0.16));
                    let q = at(a, t, c + j * 0.4, e * (w + 0.16 + 0.4 * grow));
                    pen.line(o, q, 1.2);
                }
            }
        } else {
            // where the next is to be cut: a shallow pencilled V on the edge
            let v = at(a, t, c, e * (w * 0.55));
            pen.faint(at(a, t, c - 0.11, e * w), v, 1.4, 0.7);
            pen.faint(v, at(a, t, c + 0.11, e * w), 1.4, 0.7);
        }
    }
    edge[m] = at(a, t, l + 0.09, e * w);
    m += 1;
    pen.path(&edge[..m], 1.7);
    // the winning notch marked beside the stick, past its cut edge: a cross
    let c = at(a, t, mid(need.saturating_sub(1)), 0.0);
    let x = at(c, t, 0.0, e * (w + 0.36));
    pen.line(at(x, t, -0.14, -0.14), at(x, t, 0.14, 0.14), 1.4);
    pen.line(at(x, t, -0.14, 0.14), at(x, t, 0.14, -0.14), 1.4);
}

/// Where a player's finger holds their dog: a paw print in their mark (solid for the bottom player, ringed
/// for the top's), its toes toward `u`.
pub fn paw(pen: &mut Pen, k: usize, c: [f64; 2], u: [f64; 2]) {
    let z = 0.85;
    let pad = at(c, u, -0.12 * z, 0.0);
    let toes = [(-0.22, 0.12), (-0.08, 0.27), (0.08, 0.27), (0.22, 0.12)];
    let tone = if k == 0 { 0.0 } else { 1.0 };
    pen.fill(pad, [-u[1], u[0]], 0.2 * z, 0.15 * z, tone);
    pen.outline(pad, [-u[1], u[0]], 0.2 * z, 0.15 * z, 1.4, 0, 0.0);
    for (x, y) in toes {
        let p = at(c, u, y * z, x * z);
        pen.dot(p, 0.075 * z, tone);
        pen.ring(p, 0.075 * z, 1.2);
    }
}
