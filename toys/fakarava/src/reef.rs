//! The reef on the strip's lower edge, cut from card as the fish are: a low ridge of rubble, and on it coral
//! heads (bommies) built up from rounded pieces, staghorn branching, table corals on their stalks and sea
//! fans of thin strips, each piece its own thickness of card, so the overlaps print as steps of grey. Fixed to the pass:
//! the same piece at the same place every exposure.

use crate::pass::Rng;
use crate::table::{keep, Strip};
use toy_kit::paint::Painter;

const STEP: f64 = 0.9;

fn at(strip: &Strip, w: [f64; 2]) -> [f32; 2] {
    let q = strip.flat(w);
    [q[0] as f32, q[1] as f32]
}

pub fn reef(p: &mut Painter, strip: &Strip) {
    let (l, r) = strip.span();
    let crisp = (0.6 * strip.ppp) as f32;
    let seam = (0.9 * strip.ppp) as f32;
    // the ridge of rubble: overlapping rounded pieces of card, thinner and thicker
    let mut x = (l / 0.5).floor() * 0.5 - 1.0;
    while x < r + 1.0 {
        let mut rng = Rng(((x * 2.0).round() as i64 as u64).wrapping_mul(0x9E37_79B9) | 1);
        let rad = rng.range(0.45, 0.85);
        let top = 0.25 + 0.35 * rng.uniform();
        let c = at(strip, [x, top - rad]);
        let rp = (rad * strip.s) as f32;
        p.disc(c, rp, crisp, keep(0.55 + 0.3 * rng.uniform()));
        x += 0.5;
    }
    // the bed below, past the strip's edge
    p.line(
        at(strip, [l - 1.0, -2.0]),
        at(strip, [r + 1.0, -2.0]),
        (1.75 * strip.s) as f32,
        crisp,
        keep(1.0),
    );
    // the corals on it
    let mut x = (l / STEP).floor() * STEP - STEP;
    while x < r + STEP {
        let mut rng = Rng(((x / STEP).round() as i64 as u64).wrapping_mul(0x2545_F491) | 3);
        let base = [x + rng.signed() * 0.25, 0.35];
        match (rng.uniform() * 6.0) as u32 {
            0 => bommie(p, strip, base, &mut rng, crisp),
            1 | 2 => staghorn(p, strip, base, &mut rng, crisp),
            3 => table(p, strip, base, &mut rng, crisp, seam),
            _ => fan(p, strip, base, &mut rng, crisp),
        }
        x += STEP;
    }
}

/// A coral head: three or four rounded pieces stacked, smaller upward.
fn bommie(p: &mut Painter, strip: &Strip, base: [f64; 2], rng: &mut Rng, crisp: f32) {
    let mut y = base[1];
    let mut rad = rng.range(0.45, 0.65);
    let n = 2 + (rng.uniform() * 2.0) as usize;
    for _ in 0..n {
        let c = at(strip, [base[0] + rng.signed() * 0.3, y]);
        let rp = (rad * strip.s) as f32;
        p.disc(c, rp, crisp, keep(0.6 + 0.4 * rng.uniform()));
        y += rad * rng.range(0.5, 0.8);
        rad *= rng.range(0.6, 0.85);
    }
}

/// Staghorn: a trunk forking twice, round-tipped.
fn staghorn(p: &mut Painter, strip: &Strip, base: [f64; 2], rng: &mut Rng, crisp: f32) {
    let w = (0.055 * strip.s) as f32;
    let mut stack: [([f64; 2], f64, f64, u8); 16] = [([0.0; 2], 0.0, 0.0, 0); 16];
    let mut n = 1;
    stack[0] = (base, std::f64::consts::FRAC_PI_2, rng.range(0.45, 0.7), 0);
    while n > 0 {
        n -= 1;
        let (from, ang, len, depth) = stack[n];
        let to = [from[0] + ang.cos() * len, from[1] + ang.sin() * len];
        p.line(at(strip, from), at(strip, to), w, crisp, keep(1.0));
        if depth < 2 && n + 2 <= stack.len() {
            for side in [-1.0, 1.0] {
                stack[n] = (to, ang + side * rng.range(0.3, 0.6), len * 0.72, depth + 1);
                n += 1;
            }
        }
    }
}

/// A table coral: a flat plate on a short stalk.
fn table(p: &mut Painter, strip: &Strip, base: [f64; 2], rng: &mut Rng, crisp: f32, seam: f32) {
    let h = rng.range(0.5, 0.9);
    let half = rng.range(0.45, 0.7);
    p.line(
        at(strip, base),
        at(strip, [base[0], base[1] + h]),
        (0.08 * strip.s) as f32,
        crisp,
        keep(1.0),
    );
    let a = at(strip, [base[0] - half, base[1] + h]);
    let b = at(strip, [base[0] + half, base[1] + h + 0.05]);
    let t = (0.07 * strip.s) as f32;
    p.line(a, b, t + seam, crisp, keep(0.0));
    p.line(a, b, t, crisp, keep(1.0));
}

/// A sea fan: thin strips spread from one root, their tips joined by a rim.
fn fan(p: &mut Painter, strip: &Strip, base: [f64; 2], rng: &mut Rng, crisp: f32) {
    let len = rng.range(0.8, 1.2);
    let lean = rng.signed() * 0.2;
    let w = (0.018 * strip.s).max(0.6 * strip.ppp) as f32;
    let mut prev: Option<[f32; 2]> = None;
    for k in 0..9 {
        let a = std::f64::consts::FRAC_PI_2 + lean + (k as f64 - 4.0) * 0.16;
        let tip = at(strip, [base[0] + a.cos() * len, base[1] + a.sin() * len]);
        p.line(at(strip, base), tip, w, crisp, keep(1.0));
        if let Some(q) = prev {
            p.line(q, tip, w, crisp, keep(1.0));
        }
        prev = Some(tip);
    }
}
