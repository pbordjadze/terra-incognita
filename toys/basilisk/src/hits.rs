//! What each step leaves on the water, drawn as Laverde said he pictured his ecological shorts, "como una
//! tira cómica": a comic strip's language in cut card. A sweet step throws up the splash's crown in
//! white card round the foot, tall for the frames the animator holds it on, then falling back, a yellow
//! petal tossed out of it, and a clean ring spreading on the surface; a full
//! stroke a smaller ring; a slap alone a flat grey spray; a foot caught a dark swirl that sucks inward.
//! The marks stay on the water as the run's trail: a yellow petal for each sweet step, foam for a full one.

use crate::run::Mark;
use crate::set::{card, shade, Hand, Rng};
use std::f64::consts::TAU;

/// The marks of the run left on the water, and what the last steps threw up. `t` is screen time, `k`
/// the puppet's size.
pub fn marks(h: &mut Hand, marks: &[Mark], t: f64, k: f64) {
    let ks = k.sqrt();
    for m in marks {
        let r = match m.kind {
            2 => 0.0075,
            3 | 4 => 0.009,
            0 => 0.0035,
            _ => 0.0048,
        };
        let col = match m.kind {
            2 => card::SUN,
            3 | 4 => card::DEEP,
            0 => shade(card::SKIN, 0.8),
            _ => card::FOAM,
        };
        h.dot(
            [m.x, -0.003],
            r * ks,
            if m.kind == 2 { 2.4 } else { 1.5 },
            col,
        );
    }
    // what is fresh, drawn over the trail
    for m in marks {
        let age = t - m.t;
        if !(0.0..0.7).contains(&age) {
            continue;
        }
        let at = [m.x + 0.02 * k, -0.002];
        match m.kind {
            2 => {
                ring(h, at, age, 1.0, ks);
                ring(h, at, age - 0.12, 0.7, ks);
                crown(h, m, at, age, ks);
            }
            1 => ring(h, at, age, 0.6, ks),
            3 | 4 => swirl(h, at, age, if m.kind == 4 { 1.3 } else { 1.0 } * ks),
            _ => {}
        }
        if age < 0.4 {
            splash(h, m, age, k);
        }
    }
}

/// A ring spreading on the surface from where a foot struck, seen at a low angle: an ellipse of pale card
/// that thins as it widens.
fn ring(h: &mut Hand, c: [f64; 2], age: f64, size: f64, ks: f64) {
    if !(0.0..0.6).contains(&age) {
        return;
    }
    let rx = (0.012 + 0.16 * age) * size * ks;
    let ry = rx * 0.16;
    let w = 0.0028 * size * ks * (1.0 - age / 0.6);
    let n = 22;
    let mut last = [c[0] + rx, c[1]];
    for i in 1..=n {
        let a = TAU * i as f64 / n as f64;
        let p = [c[0] + rx * a.cos(), c[1] + ry * a.sin()];
        h.piece(last, p, w, card::FOAM);
        last = p;
    }
}

/// A sweet step's hit: the splash's crown, cut from white card as a puppet maker cuts water (no ink
/// edge): a back wall of pale card and a fan of white fingers standing up round the foot, each with its
/// drop at the tip, open in the middle so the foot and its pocket stay in sight. Tallest for the frames
/// the animator holds it on, larger as the streak grows, half as big again on every fifth sweet step in
/// a row; then the fingers fall back and their drops fly off. A yellow petal is tossed out of it each
/// time and lands on the water as the trail's mark (on every fifth, a handful).
fn crown(h: &mut Hand, m: &Mark, c: [f64; 2], age: f64, ks: f64) {
    let fifth = m.n > 0 && m.n.is_multiple_of(5);
    let hold = if fifth { 0.2 } else { 0.12 };
    let fall = 0.2;
    let life = hold + fall;
    if age > life + 0.25 {
        return;
    }
    let grow = if fifth {
        1.5
    } else {
        1.0 + 0.035 * m.n.min(10) as f64
    };
    let big = 0.05 * ks * grow;
    let mut r = Rng::new(m.t.to_bits() ^ 0xC20A);
    let n = 9;
    if age <= life {
        // up at once to its full height, then down
        let g = if age < hold {
            1.0
        } else {
            1.0 - (age - hold) / fall
        };
        let wide = big * (0.5 + 0.12 * (1.0 - g));
        // the back wall, pale card behind the fingers
        for i in 0..n {
            let f = i as f64 / (n - 1) as f64 * 2.0 - 1.0;
            let tall = big * g * (0.42 + 0.25 * f * f);
            let base = [c[0] + f * wide * 0.85, c[1] + 0.002 * ks];
            let tip = [base[0] + f * tall * 0.35, base[1] + tall];
            h.piece(base, tip, big * 0.11, card::SKIN);
        }
        // the fingers
        for i in 0..n {
            let f = i as f64 / (n - 1) as f64 * 2.0 - 1.0;
            if f.abs() < 0.2 {
                // the middle left open: the foot is there
                continue;
            }
            let tall = big * g * (0.55 + 0.45 * f.abs()) * (0.85 + 0.3 * r.unit());
            let lean = f * 0.75;
            let base = [c[0] + f * wide, c[1]];
            let mid = [
                base[0] + lean.sin() * tall * 0.55,
                base[1] + lean.cos() * tall * 0.55,
            ];
            let tip = [base[0] + lean.sin() * tall, base[1] + lean.cos() * tall];
            let w = big * 0.075;
            h.piece(base, mid, w, card::FOAM);
            h.piece(mid, tip, w * 0.55, card::FOAM);
            let drop = 0.012 * ks + (age - hold).max(0.0) * 0.25 * ks;
            h.disc(
                [tip[0] + lean.sin() * drop, tip[1] + lean.cos() * drop * 0.6],
                w * 0.75,
                card::FOAM,
            );
        }
        // the lip in front, low on the surface
        h.piece(
            [c[0] - wide * 0.95, c[1] - 0.001],
            [c[0] + wide * 0.95, c[1] - 0.001],
            big * 0.07 * g.max(0.3),
            card::FOAM,
        );
    }
    // the petals tossed out of it, to land on the water
    let petals = if fifth { 6 } else { 1 };
    for j in 0..petals {
        let dir = if petals == 1 {
            -0.6
        } else {
            -1.0 + 2.0 * j as f64 / (petals - 1) as f64
        };
        let up = 0.55 * ks * (0.85 + 0.3 * r.unit()) * grow.sqrt();
        let a = age.min(life + 0.25);
        let y = c[1] + 0.02 * ks + up * a - 3.6 * ks * a * a;
        if y < c[1] {
            continue;
        }
        let x = c[0] + dir * 0.12 * ks * a / (life + 0.25);
        let spin = a * 14.0 + j as f64;
        let len = 0.008 * ks * grow.sqrt();
        let d = [spin.cos() * len, spin.sin() * len * 0.6];
        h.piece(
            [x - d[0], y - d[1]],
            [x + d[0], y + d[1]],
            len * 0.55,
            card::SUN,
        );
    }
}

/// A foot caught: the water closing over it, dark rings drawn inward.
fn swirl(h: &mut Hand, c: [f64; 2], age: f64, size: f64) {
    if age > 0.6 {
        return;
    }
    let f = age / 0.6;
    for j in 0..2 {
        let rx = (0.04 - 0.015 * j as f64) * size * (1.0 - 0.7 * f);
        let ry = rx * 0.2;
        let w = 0.002 * size;
        let n = 16;
        let start = 2.0 * f + j as f64;
        let mut last = [c[0] + rx * start.cos(), c[1] + ry * start.sin()];
        for i in 1..=n {
            // an open spiral, three quarters round
            let a = start + 0.75 * TAU * i as f64 / n as f64;
            let p = [c[0] + rx * a.cos(), c[1] + ry * a.sin()];
            h.piece(last, p, w, card::DEEP);
            last = p;
        }
    }
}

/// A splash's drops on their arcs (`age` s since the foot struck): high and many for a sweet step, a few
/// low grey ones for a slap alone.
fn splash(h: &mut Hand, m: &Mark, age: f64, k: f64) {
    let (n, up, col) = match m.kind {
        2 => (12, 1.9, card::FOAM),
        3 => (6, 0.8, card::SKIN),
        4 => (12, 2.2, card::FOAM),
        0 => (4, 0.55, shade(card::SKIN, 0.8)),
        _ => (6, 1.1, card::FOAM),
    };
    let mut r = Rng::new((m.t * 1000.0) as u64 ^ 0x5EA);
    for _ in 0..n {
        let a = 0.5 + 2.1 * r.unit();
        let sp = (0.25 + 0.3 * r.unit()) * up * k.sqrt();
        let x = m.x + a.cos() * sp * age * 0.6;
        let y = a.sin() * sp * age - 2.2 * age * age;
        if y > -0.004 {
            h.disc([x, y], (0.0035 + 0.002 * r.unit()) * k.sqrt(), col);
        }
    }
}
