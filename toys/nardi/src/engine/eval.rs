//! The engine's judgement of a board, built by hand from what players count: the race (pips), lone checkers
//! a shot away from being hit, points made (most of all in the home board), primes and walls in front of the
//! other side, checkers on the bar. Larger is better for the side asked about.

use crate::game::{other, Position, Variant};

/// Of the 36 throws, how many hit a lone checker `d` pips away (direct and combined shots, no blocks).
const SHOTS: [f32; 13] = [
    0.0, 11.0, 12.0, 14.0, 15.0, 15.0, 17.0, 6.0, 6.0, 5.0, 3.0, 2.0, 3.0,
];

/// How good `pos` is for `side`, the other side to throw next.
pub fn eval(pos: &Position, v: Variant, side: u8) -> f32 {
    if pos.off[side as usize] == 15 {
        return 10_000.0;
    }
    if pos.off[other(side) as usize] == 15 {
        return -10_000.0;
    }
    let race = pos.pips(v, other(side)) as f32 - pos.pips(v, side) as f32;
    if !pos.contact(v) {
        // a race: the pips, and what bearing off wastes
        return race * 2.0 + (waste(pos, v, other(side)) - waste(pos, v, side));
    }
    let shape = match v {
        Variant::Short => short(pos, side) - short(pos, other(side)),
        Variant::Long => long(pos, side) - long(pos, other(side)),
    };
    race + shape
}

/// Pips a bearing off is likely to waste: checkers piled deep, or left on the low points.
fn waste(pos: &Position, v: Variant, side: u8) -> f32 {
    let mut w = 0.0;
    for p in 1..=6u8 {
        let n = pos.own(v, side, p) as f32;
        w += (n - 3.0).max(0.0) * 1.5;
    }
    w
}

/// The other side's checkers that could hit `side`'s point `p` in short nardi, as distances (its point
/// numbers below `p` in `side`'s count; its bar counts as 0).
fn shot_odds(pos: &Position, side: u8, p: u8) -> f32 {
    let v = Variant::Short;
    let them = other(side);
    let mut miss = 1.0f32;
    if pos.bar[them as usize] > 0 && p <= 12 {
        miss *= 1.0 - SHOTS[p as usize] / 36.0;
    }
    for q in p.saturating_sub(12).max(1)..p {
        // the other side's checker on side's point q (its own point 25 - q) comes toward side's higher points
        if pos.theirs(v, side, q) > 0 {
            miss *= 1.0 - SHOTS[(p - q) as usize] / 36.0;
        }
    }
    1.0 - miss
}

/// Short nardi's shape for `side`: made points, a prime, lone checkers at risk, the other side on the bar.
fn short(pos: &Position, side: u8) -> f32 {
    let v = Variant::Short;
    let mut s = 0.0;
    let mut run = 0u8;
    let mut best_run = 0u8;
    for p in 1..=24u8 {
        let n = pos.own(v, side, p);
        if n >= 2 {
            s += match p {
                1 => 0.5,
                2..=6 => 3.0 + p as f32 * 0.5,
                7 => 4.0,
                8..=12 => 1.5,
                _ => 2.0,
            };
            run += 1;
            best_run = best_run.max(run);
        } else {
            run = 0;
        }
        if n == 1 {
            let odds = shot_odds(pos, side, p);
            s -= odds * (25.0 - p as f32 + 6.0);
        }
        // piled too high
        s -= (n as f32 - 4.0).max(0.0) * 0.8;
    }
    s += (best_run as f32).powi(2) * 0.9;
    let home: f32 = (1..=6u8).filter(|&p| pos.own(v, side, p) >= 2).count() as f32;
    s += pos.bar[other(side) as usize] as f32 * (4.0 + home * 2.5);
    s
}

/// Long nardi's shape for `side`: points held (one checker holds one), runs of them in the other side's
/// way, checkers piled up, the head left late.
fn long(pos: &Position, side: u8) -> f32 {
    let v = Variant::Long;
    let mut s = 0.0;
    let mut run = 0u8;
    for p in 1..=24u8 {
        let n = pos.own(v, side, p);
        if n > 0 {
            s += if p <= 18 { 2.5 } else { 1.0 };
            run += 1;
            // a run of three or more in the other side's road
            if run >= 3 {
                s += run as f32 * 1.2;
            }
        } else {
            run = 0;
        }
        s -= (n as f32 - 3.0).max(0.0) * 0.9;
    }
    s
}
