//! The cels of a moment: the snap where a line parts and the cut kite falling torn, the neighbours' kites going up over the roof that
//! won the match, and the marks that tie a thumb to its kite (the ring under a held thumb, and the
//! breathing ring that asks a half no one holds to be held). Inked and painted like every other cel.

use crate::cel::{patang, Drawing, Puff, BAMBOO, KITE, MANJA, MARK, PAPER};
use crate::pen::{local, rgb, Pen, Rng};
use crate::sky::World;

const GLINT: [f32; 4] = rgb(255, 252, 236);

/// Where a half's thumb rests to fly its kite at home (seat-local shares of across and of the depth).
pub const REST: [f64; 2] = [0.5, 0.16];

/// Where a line parted: the glass's snap, a jagged star in the cutter's dye with a hot cream heart,
/// inked, that bursts out and breaks into its own shards, sharp where the clouds are soft and round, and
/// the cut kite's paper torn off in bits that fall toward its own roof.
pub fn puff(p: &mut Pen, u: &Puff) {
    let age = u.age;
    if age > 1.6 {
        return;
    }
    let c = u.at;
    let cutter = 1 - u.seat.min(1);
    if age < 0.45 {
        let grow = (age / 0.12).min(1.0);
        let grow = 1.0 - (1.0 - grow) * (1.0 - grow);
        let fade = ((age - 0.18) / 0.27).clamp(0.0, 1.0);
        let r = (16.0 + 46.0 * grow) * (1.0 - fade * 0.6);
        if fade < 1.0 {
            star(p, c, [r, r * 0.42], 9, 0.25, PAPER[cutter], 1.6);
            star(
                p,
                c,
                [r * 0.55 * (1.0 - fade), r * 0.22],
                9,
                0.55,
                GLINT,
                0.0,
            );
        }
    }
    // the star's own shards, flying on out once it breaks
    if (0.18..0.9).contains(&age) {
        let k = (age - 0.18) / 0.72;
        for j in 0..9 {
            let a = 0.25 + j as f64 * std::f64::consts::TAU / 9.0;
            let d = 50.0 + 70.0 * k;
            let at = [c[0] + a.cos() * d, c[1] + a.sin() * d];
            let s = 9.0 * (1.0 - k);
            let (o, n) = ([a.cos(), a.sin()], [-a.sin(), a.cos()]);
            p.shape(
                &[
                    [at[0] + o[0] * s, at[1] + o[1] * s],
                    [at[0] + n[0] * s * 0.35, at[1] + n[1] * s * 0.35],
                    [at[0] - o[0] * s * 0.6, at[1] - o[1] * s * 0.6],
                    [at[0] - n[0] * s * 0.35, at[1] - n[1] * s * 0.35],
                ],
                PAPER[cutter],
                0.9,
            );
        }
    }
    // the torn paper: bits of the cut kite's colour thrown out, turning, falling toward its own roof
    let toward = if u.seat == 0 { -1.0 } else { 1.0 };
    let mut rng = Rng::new(17 + u.seat as u64);
    for _ in 0..9 {
        let a = rng.uniform() * std::f64::consts::TAU;
        let v = 50.0 + rng.uniform() * 60.0;
        let spin = rng.signed() * 9.0;
        let s = 4.0 + rng.uniform() * 4.0;
        let at = [
            c[0] + a.cos() * v * age.min(0.8),
            c[1] + a.sin() * v * age.min(0.8) + toward * 60.0 * age * age,
        ];
        let h = spin * age + a;
        let up = [h.sin(), h.cos()];
        let right = [up[1], -up[0]];
        let q = |x: f64, y: f64| local(at, right, up, x * s, y * s);
        p.shape(
            &[q(0.0, 1.0), q(0.9, -0.6), q(-0.8, -0.5)],
            PAPER[u.seat],
            0.8,
        );
    }
}

/// A jagged star of `n` points round `c`, out to `r[0]` and in to `r[1]`, turned `turn`; painted from its
/// middle (it is star-shaped from there) and inked round its edge when `w > 0`.
fn star(p: &mut Pen, c: [f64; 2], r: [f64; 2], n: usize, turn: f64, col: [f32; 4], w: f64) {
    let mut pts = [[0.0; 2]; 2 * 12 + 2];
    let n = n.min(12);
    pts[0] = c;
    for k in 0..2 * n {
        let a = turn + k as f64 * std::f64::consts::PI / n as f64;
        // the points uneven, as a hand cuts them
        let rr = if k % 2 == 1 {
            r[1]
        } else if k % 4 == 0 {
            r[0]
        } else {
            r[0] * 0.78
        };
        pts[k + 1] = [c[0] + a.cos() * rr, c[1] + a.sin() * rr];
    }
    pts[2 * n + 1] = pts[1];
    p.paint(&pts[..2 * n + 2], col);
    if w > 0.0 {
        p.outline(&pts[1..2 * n + 1], w);
    }
}

/// A cut kite falling: nothing holds its nose to the wind, so it flips over and over (seen edge on and
/// back), its paper torn half away on one side in a ragged edge, a flap of it streaming, the spine
/// snapped at the bow, and it grows smaller as it falls away. `age`: seconds since the cut.
pub fn torn(p: &mut Pen, at: [f64; 2], nose: f64, age: f64, seat: usize) {
    let s = KITE * (1.0 - 0.4 * (age / 1.6).min(1.0));
    let up = [nose.sin(), nose.cos()];
    let flip = (age * 9.0).cos();
    // (never quite edge on: a sliver of paper always shows)
    let flip = flip.signum() * flip.abs().max(0.18);
    let right = [up[1] * flip, -up[0] * flip];
    let q = |u: f64, v: f64| local(at, right, up, u * s, v * s);
    // the half left whole, then the torn half's ragged remains
    p.shape(
        &[q(0.0, 0.5), q(0.0, -0.5), q(-0.52, 0.04)],
        PAPER[seat],
        1.4,
    );
    let rag = [
        q(0.0, 0.5),
        q(0.2, 0.22),
        q(0.09, 0.12),
        q(0.26, -0.02),
        q(0.12, -0.12),
        q(0.18, -0.3),
        q(0.0, -0.5),
    ];
    // (a fan from the spine's middle: the ragged edge is star-shaped from there)
    let mut fan = [[0.0; 2]; 8];
    fan[0] = q(0.0, 0.0);
    fan[1..].copy_from_slice(&rag);
    p.paint(&fan, PAPER[seat]);
    for k in 0..rag.len() - 1 {
        p.line(rag[k], rag[k + 1], 1.2);
    }
    // a flap of the torn paper streaming off the ragged edge
    let flap = (age * 23.0).sin() * 0.12;
    p.shape(
        &[q(0.26, -0.02), q(0.5 + flap, -0.2), q(0.12, -0.12)],
        PAPER[seat],
        1.0,
    );
    // the spine, snapped: the top half bent off at the bow
    let ic = p.ink_c;
    p.ink_c = BAMBOO;
    p.line(q(0.0, -0.5), q(0.0, 0.04), 1.7);
    p.line(q(0.0, 0.04), q(0.16, 0.52), 1.7);
    p.ink_c = ic;
}

/// The match won: the winner's neighbours come up onto the roofs along the winner's side of the city, each
/// a small figure in the winner's dye, and put up a kite of that colour, each on its own line from its
/// flier's raised hand, climbing in a fan over the winning roof.
pub fn party(p: &mut Pen, w: &World, seat: usize, age: f64) {
    let mut rng = Rng::new(41);
    for k in 0..9 {
        let x = 0.1 + 0.8 * (k as f64 + 0.3 + 0.4 * rng.uniform()) / 9.0;
        let delay = 0.15 * k as f64 * 0.5 + rng.uniform() * 0.4;
        let pop = ((age - delay) / 0.25).clamp(0.0, 1.0);
        if pop <= 0.0 {
            continue;
        }
        // the neighbour on the roof, popping up over the parapet, a hand up with the line
        let foot = 0.172 + 0.02 * rng.uniform();
        let q = |u: f64, v: f64| w.of_seat(seat, [w.across * x + u, w.deep * foot + v]);
        let up = 13.0 * pop;
        p.shape(
            &[q(-5.0, 0.0), q(5.0, 0.0), q(4.0, up), q(-4.0, up)],
            PAPER[seat],
            0.8,
        );
        p.disc(q(0.0, up + 4.0), 3.6, crate::cel::INK, 0.0);
        let wave = 2.0 * (age * 5.0 + k as f64).sin();
        let hand = q(6.0 + wave, up + 12.0);
        p.line(q(3.5, up - 1.0), hand, 1.6);
        // the kite: up from the hand and away, swaying
        let rise = ((age - delay - 0.2) / 1.4).clamp(0.0, 1.0);
        if rise <= 0.0 {
            continue;
        }
        let rise = 1.0 - (1.0 - rise) * (1.0 - rise);
        let top = 0.25 + 0.08 * rng.uniform();
        let lean = (x - 0.5) * 0.12;
        let sway = 0.4 * (age * (1.3 + rng.uniform()) + k as f64).sin();
        let at = w.of_seat(
            seat,
            [
                w.across * (x + lean * rise) + 8.0 * sway,
                w.deep * (foot + 0.03 + (top - foot - 0.03) * rise),
            ],
        );
        p.line_c(hand, at, 0.9, MANJA[seat]);
        let nose = if seat == 0 { 0.0 } else { std::f64::consts::PI } + sway + lean * 3.0;
        let s = 18.0 + 6.0 * rng.uniform();
        let (paper, mark) = if k % 3 == 1 {
            (MARK[seat], PAPER[seat])
        } else {
            (PAPER[seat], MARK[seat])
        };
        patang(p, at, nose, s, paper, mark, 0.9);
    }
}

/// A ring of the player's colour round `c`: dashed when it asks to be held, whole under a thumb.
fn ring(p: &mut Pen, c: [f64; 2], r: f64, col: [f32; 4], dashed: bool, turn: f64) {
    let n = 24;
    for k in 0..n {
        if dashed && k % 2 == 1 {
            continue;
        }
        let a0 = turn + k as f64 / n as f64 * std::f64::consts::TAU;
        let a1 = turn + (k + 1) as f64 / n as f64 * std::f64::consts::TAU;
        p.line_c(
            [c[0] + a0.cos() * r, c[1] + a0.sin() * r],
            [c[0] + a1.cos() * r, c[1] + a1.sin() * r],
            2.6,
            col,
        );
    }
}

/// A dotted thread from `a` (leaving a ring of `r`) to the kite at `b`, in the player's manja.
fn thread(p: &mut Pen, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = d[0].hypot(d[1]);
    let stop = KITE * 0.55;
    if len < r + stop + 4.0 {
        return;
    }
    let u = [d[0] / len, d[1] / len];
    let mut s = r + 4.0;
    while s + 4.0 < len - stop {
        p.line_c(
            [a[0] + u[0] * s, a[1] + u[1] * s],
            [a[0] + u[0] * (s + 4.0), a[1] + u[1] * (s + 4.0)],
            1.3,
            col,
        );
        s += 10.0;
    }
}

/// Ties each thumb to its kite: a ring under a held thumb and a dotted thread from it to the kite; on a
/// half no one holds, a dashed ring breathing where a thumb would rest, threaded to the kite the same.
pub fn ties(p: &mut Pen, w: &World, d: &Drawing) {
    for i in 0..2 {
        let kite = d.kites[i].p;
        let mut thin = MANJA[i];
        thin[3] = 0.75;
        if let Some(g) = d.grips[i] {
            ring(p, g, 30.0, PAPER[i], false, 0.0);
            if !d.kites[i].free {
                thread(p, g, kite, 30.0, thin);
            }
        } else if d.cue[i] > 0.01 {
            let rest = w.of_seat(i, [w.across * REST[0], w.deep * REST[1]]);
            let r = (28.0 + 3.0 * (d.t * 2.4).sin()) * d.cue[i];
            ring(p, rest, r, PAPER[i], true, d.t * 0.4);
            if d.cue[i] > 0.9 && !d.kites[i].free {
                thread(p, rest, kite, r, thin);
            }
        }
    }
}
