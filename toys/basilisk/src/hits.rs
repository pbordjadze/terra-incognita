//! What each step leaves on the water, drawn as Laverde said he pictured his ecological shorts, "como una
//! tira cómica": a comic strip's language in cut card. A sweet step is a comic strip's hit, a star of
//! yellow card petals behind the foot with the white crown of the splash in front of it, big for the
//! frames the animator holds it on, then folding away, and a clean ring spreading on the surface; a full
//! stroke a smaller ring; a slap alone a flat grey spray; a foot caught a dark swirl that sucks inward.
//! The marks stay on the water as the run's trail: a yellow petal for each sweet step, foam for a full one.

use crate::run::Mark;
use crate::set::{card, shade, Hand, Rng};
use std::f64::consts::{PI, TAU};

const INK: [f32; 3] = [0.16, 0.1, 0.06];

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
                burst(h, m, at, age, ks);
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

/// A sweet step's hit: a comic strip's star of yellow card petals, outlined in ink, with the splash's
/// white crown standing in front of it. Biggest for its first frames, larger as the streak grows, and
/// half as big again on every fifth sweet step in a row.
fn burst(h: &mut Hand, m: &Mark, c: [f64; 2], age: f64, ks: f64) {
    let fifth = m.n > 0 && m.n.is_multiple_of(5);
    let hold = if fifth { 0.2 } else { 0.12 };
    let fold = 0.12;
    if age > hold + fold {
        return;
    }
    let g = if age < hold {
        1.0
    } else {
        1.0 - (age - hold) / fold
    };
    let grow = if fifth {
        1.6
    } else {
        1.0 + 0.03 * m.n.min(10) as f64
    };
    let big = 0.032 * ks * grow * g;
    let mut r = Rng::new(m.t.to_bits() ^ 0xB0057);
    let turn = r.unit() * TAU;
    let n = 10;
    for (pass, col, pad) in [(0, INK, 0.005 * ks), (1, card::SUN, 0.0)] {
        for i in 0..n {
            let a = turn + TAU * i as f64 / n as f64;
            let len = big * if i % 2 == 0 { 1.0 } else { 0.66 };
            let d = [a.cos(), a.sin() * 0.9];
            let at = |f: f64| [c[0] + d[0] * len * f, c[1] + 0.012 * ks + d[1] * len * f];
            let w = big * 0.17;
            h.piece(at(0.0), at(0.55), w + pad * g, col);
            h.piece(at(0.5), at(0.82), w * 0.55 + pad * g, col);
            h.piece(at(0.8), at(1.0), w * 0.25 + pad * g, col);
        }
        if pass == 1 {
            h.disc(
                [c[0], c[1] + 0.012 * ks],
                big * 0.34,
                shade(card::SUN, 1.08),
            );
        }
    }
    // the crown of the splash, white spikes up from the surface in front
    for i in 0..7 {
        let f = i as f64 / 6.0;
        let a = PI * (0.18 + 0.64 * f);
        let tall = big * (0.55 + 0.25 * (i % 2) as f64);
        let base = [c[0] + (f - 0.5) * big * 0.6, c[1]];
        let tip = [base[0] + a.cos() * tall * 0.5, base[1] + a.sin() * tall];
        h.piece(base, tip, big * 0.05, card::FOAM);
        h.disc(tip, big * 0.07, card::FOAM);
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
