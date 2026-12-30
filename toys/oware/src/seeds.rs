//! The game's seeds printed: each house's hollow and its seeds, the handful being sown (held up over the
//! cloth, a seed falling from it into each house it passes), captured seeds flying to their store, and the
//! marks of a lifted house's sowing and of the houses a person may sow.

use crate::draw::{wet, Look, FRESH};
use crate::game::{side_of, Move, Sowing, Status};
use crate::layout::Layout;
use crate::play::{Table, FLIGHT};
use crate::print::{hash, Cut, Press, Printer};
use crate::stamps;

/// Seconds a seed takes from the hand to its house.
const FALL: f64 = 0.12;
/// How much bigger a seed held up is printed (nearer the eye).
const HELD: f64 = 1.3;
/// How much bigger a capture's seeds are printed, lifted out of their house.
const LIFTED: f64 = 1.4;

/// +1 for a south house, −1 for a north one (which way is "toward the band" from it).
pub fn side_sign(h: usize) -> f64 {
    if side_of(h) == 0 {
        1.0
    } else {
        -1.0
    }
}

/// Where seed `k` of `n` lies in house `h` (offset from its middle, points), and its stamp's size.
pub fn seed_spot(l: &Layout, h: usize, k: usize, n: usize) -> ([f64; 2], f64) {
    let u = l.u;
    let room = n.max(6) as f64;
    let size = (0.52 * (1.15 / room).sqrt()).min(0.165) * u;
    let r = ((k as f64 + 0.5) / room).sqrt();
    let a = k as f64 * 2.399_963 + h as f64 * 0.9;
    ([r * a.cos() * 0.3 * u, r * a.sin() * 0.4 * l.hd], size)
}

/// The house's hollow: a long round-ended ring, as a house is carved long in the board.
fn hollow(l: &Layout, cuts: &mut Vec<Cut>) {
    cuts.clear();
    let (hw, hh, w) = (0.88, 0.88 * (l.hd / l.u) - 0.88 * 0.12, 0.05);
    let straight = (hh - hw).max(0.0);
    for sx in [-hw, hw] {
        cuts.push(Cut::Bar([sx, -straight], [sx, straight], w));
    }
    for (cy, dir) in [(straight, 1.0), (-straight, -1.0)] {
        let mut prev = [hw, cy];
        for k in 1..=8 {
            let a = k as f64 * std::f64::consts::PI / 8.0;
            let q = [hw * a.cos(), cy + dir * hw * a.sin()];
            cuts.push(Cut::Bar(prev, q, w));
            prev = q;
        }
    }
}

/// Every house, its seeds, the hand, the flights and the marks.
pub fn game(p: &mut Printer, l: &Layout, tb: &Table, look: &Look, t: f64, cuts: &mut Vec<Cut>) {
    hollow(l, cuts);
    for h in 0..12 {
        house(p, l, tb, look, t, h, cuts);
    }
    let s = &tb.shown;
    if s.hand > 0 {
        handful(p, l, held_at(l, tb, t), s.over, s.hand as usize);
    }
    if let Some(lift) = tb.lift {
        // a finger holding a house: its seeds up in the hand over it
        let h = lift.house;
        handful(p, l, above(l, h), h, s.houses[h] as usize);
    }
    for f in &s.flights {
        flight(p, l, f, t);
    }
    turn_marks(p, l, tb);
    if let (Some(_), Some(sw)) = (tb.lift, tb.preview()) {
        path(p, l, &sw);
    }
}

#[allow(clippy::too_many_arguments)] // (a house printed is all of these at once)
fn house(p: &mut Printer, l: &Layout, tb: &Table, look: &Look, t: f64, h: usize, hollow: &[Cut]) {
    let s = &tb.shown;
    let side = side_of(h);
    let mid = l.house(h);
    let lifted = tb.lift.map(|x| x.house) == Some(h);
    p.stamp(
        hollow,
        Press {
            at: mid,
            size: 0.5 * l.u,
            turn: 0.0,
            dye: look.dye(side, 0.28, 0.72),
            wet: 0.0,
            id: hash(h as u64, 0x40),
        },
    );
    let n = s.houses[h] as usize;
    // a capture's beat: the seeds lifted up together out of the house, held, before they fly
    let up = t - s.rising[h];
    let rising = up >= 0.0 && s.taken[h] < s.rising[h] && n > 0;
    if rising {
        caught(p, l, mid, h, n, up);
        return;
    }
    let w = wet(t, s.fresh[h]);
    let mut dye = look.dye(side, 0.5, FRESH + 0.08);
    if let Some((_, since)) = look.end {
        // the game over, what is left on the board fades, the counts printed in the stores
        dye += (0.2 - dye) * (since / 0.6).clamp(0.0, 1.0);
    }
    let falling = t - s.fresh[h];
    for k in 0..n {
        let (o, size) = seed_spot(l, h, k, n);
        let at = [mid[0] + o[0], mid[1] + o[1]];
        let turn = (hash(h as u64, k as u64) % 628) as f64 / 100.0;
        let id = hash(h as u64 * 64 + k as u64, 5);
        let press = Press {
            at,
            size,
            turn,
            dye,
            wet: if k + 1 == n { w } else { w * 0.4 },
            id,
        };
        if lifted {
            // held up: only the dent where each seed lay
            p.dry(stamps::SEED, at, size * 1.05, turn, 1.0);
            p.stamp(
                stamps::SEED,
                Press {
                    size: size * 0.8,
                    dye: 0.1,
                    wet: 0.0,
                    ..press
                },
            );
        } else if k + 1 == n {
            newest(p, l, press, falling, held_at(l, tb, t));
        } else {
            p.stamp(stamps::SEED, press);
        }
    }
    // a capture's dent, fading
    let gone = t - s.taken[h];
    if (0.0..1.2).contains(&gone) && n == 0 {
        p.dry(
            stamps::ADINKRAHENE,
            mid,
            0.3 * l.u,
            0.0,
            0.7 * (1.0 - gone / 1.2),
        );
    }
}

/// Seeds lifted out of house `h` for a capture, `up` seconds ago: they rise, larger, their shadows falling
/// away under them, and a ring is pressed round the house they are taken from.
fn caught(p: &mut Printer, l: &Layout, mid: [f64; 2], h: usize, n: usize, up: f64) {
    let k = (up / 0.15).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let grow = 1.0 + (LIFTED - 1.0) * k;
    let lift = 0.1 * l.u * k;
    p.stamp(
        &[Cut::Ring([0.0, 0.0], 0.9, 0.07)],
        Press {
            at: mid,
            size: 0.55 * l.u * (1.0 + 0.1 * k),
            turn: 0.0,
            dye: FRESH * k,
            wet: 1.0 - k,
            id: hash(h as u64, 0xCA9),
        },
    );
    for i in 0..n {
        let (o, size) = seed_spot(l, h, i, n);
        let at = [mid[0] + o[0], mid[1] + o[1]];
        let turn = (hash(i as u64, h as u64) % 628) as f64 / 100.0;
        p.dry(
            stamps::SEED,
            [at[0] + lift, at[1] - lift],
            size * grow,
            turn,
            0.4 + 0.5 * k,
        );
        p.stamp(
            stamps::SEED,
            Press {
                at,
                size: size * grow,
                turn,
                dye: FRESH,
                wet: 0.5,
                id: hash(i as u64 + 300, h as u64),
            },
        );
    }
}

/// A house's newest seed: on its way down from the hand at `from`, then just fallen, the dye spreading.
fn newest(p: &mut Printer, l: &Layout, press: Press, falling: f64, from: [f64; 2]) {
    let (at, size) = (press.at, press.size);
    if (0.0..FALL).contains(&falling) {
        let f = falling / FALL;
        let at = [
            from[0] + (at[0] - from[0]) * f,
            from[1] + (at[1] - from[1]) * f,
        ];
        let size = size * (HELD + (1.0 - HELD) * f);
        let shadow = [at[0] + 0.05 * l.u, at[1] - 0.05 * l.u];
        p.dry(stamps::SEED, shadow, size, press.turn, 0.8);
        p.stamp(
            stamps::SEED,
            Press {
                at,
                size,
                wet: 0.6,
                ..press
            },
        );
        return;
    }
    if (0.0..0.35).contains(&(falling - FALL)) {
        let k = (falling - FALL) / 0.35;
        let ring = [Cut::Ring([0.0, 0.0], 1.0, 0.12)];
        p.dry(&ring, at, size * (1.4 + 1.6 * k), 0.0, 0.6 * (1.0 - k));
    }
    p.stamp(stamps::SEED, press);
}

/// Where the hand holding the seeds is: over the house it is sowing, toward the band, gliding from one
/// house to the next.
fn held_at(l: &Layout, tb: &Table, t: f64) -> [f64; 2] {
    let s = &tb.shown;
    let (a, b) = (above(l, s.from), above(l, s.over));
    let k = ((t - s.moved_at) / (0.5 * s.gap).max(1e-3)).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

/// Where the hand holds seeds over house `h`: toward the band, where the sowing goes on.
fn above(l: &Layout, h: usize) -> [f64; 2] {
    let m = l.house(h);
    [m[0], m[1] + side_sign(h) * 0.3 * l.hd]
}

/// `n` seeds in hand at `at0` over house `over`: held up over the cloth, so printed large with the dent of
/// their shadow beside.
fn handful(p: &mut Printer, l: &Layout, at0: [f64; 2], over: usize, n: usize) {
    // the hand's shadow on the cloth: a soft dent under the handful
    let spread = 0.36 + 0.03 * (n.min(12) as f64);
    p.dry(
        &[Cut::Bar([-0.5, 0.0], [0.5, 0.0], 0.75)],
        [at0[0] + 0.1 * l.u, at0[1] - 0.1 * l.u],
        spread * l.u,
        0.0,
        0.55,
    );
    for k in 0..n {
        let (o, size) = seed_spot(l, over, k, n.max(10));
        let size = size * HELD;
        let at = [at0[0] + o[0] * 2.3, at0[1] + o[1] * 0.45];
        let turn = (hash(k as u64, 9) % 628) as f64 / 100.0;
        p.dry(
            stamps::SEED,
            [at[0] + 0.07 * l.u, at[1] - 0.07 * l.u],
            size * 1.05,
            turn,
            0.9,
        );
        p.stamp(
            stamps::SEED,
            Press {
                at,
                size,
                turn,
                dye: FRESH,
                wet: 0.35,
                id: hash(k as u64, 0x4A4D),
            },
        );
    }
}

/// Captured seeds on their way: lifted from the emptied house, up over the cloth, down into their store.
fn flight(p: &mut Printer, l: &Layout, f: &crate::play::Flight, t: f64) {
    let k = ((t - f.at) / FLIGHT).clamp(0.0, 1.0);
    let e = k * k * (3.0 - 2.0 * k);
    let from = l.house(f.house);
    let up = (std::f64::consts::PI * k).sin();
    for i in 0..f.seeds as usize {
        let (o, size) = seed_spot(l, f.house, i, f.seeds as usize);
        let a = [from[0] + o[0], from[1] + o[1]];
        let b = l.slot(f.side, f.slot as usize + i);
        let at = [a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e];
        // from held up over their house, higher still, down to the store's size
        let size = size * (LIFTED * (1.0 - e) + 0.8 * e + 0.4 * up);
        let turn = (hash(i as u64, f.house as u64) % 628) as f64 / 100.0;
        let lift = (0.1 * (1.0 - e) + 0.16 * up) * l.u;
        p.dry(
            stamps::SEED,
            [at[0] + lift, at[1] - lift],
            size,
            turn,
            0.4 + 0.5 * up,
        );
        p.stamp(
            stamps::SEED,
            Press {
                at,
                size,
                turn,
                dye: FRESH,
                wet: 0.5,
                id: hash(i as u64 + 300, f.house as u64),
            },
        );
    }
}

/// Where a lifted house's seeds would go: a light print in each house they reach, a ring round the last
/// and round each it would capture.
fn path(p: &mut Printer, l: &Layout, sw: &Sowing) {
    for (i, &d) in sw.drops.iter().enumerate() {
        let mid = l.house(d);
        let lap = (i / 11) as f64;
        let at = [
            mid[0] + lap * 0.16 * l.u,
            mid[1] + side_sign(d) * (0.5 * l.hd - 0.2 * l.u),
        ];
        p.stamp(
            stamps::DIAMOND,
            Press {
                at,
                size: 0.1 * l.u,
                turn: 0.0,
                dye: 0.75,
                wet: 0.0,
                id: hash(i as u64, 0xFA7),
            },
        );
    }
    if let Some(&last) = sw.drops.last() {
        p.dry(stamps::ADINKRAHENE, l.house(last), 0.42 * l.u, 0.0, 1.0);
        ring(p, l, last, 0.6, 0x1A57);
    }
    for &(c, _) in &sw.captured {
        ring(p, l, c, 0.55, 0xCA7 + c as u64);
    }
}

fn ring(p: &mut Printer, l: &Layout, h: usize, dye: f64, id: u64) {
    p.stamp(
        &[Cut::Ring([0.0, 0.0], 0.9, 0.06)],
        Press {
            at: l.house(h),
            size: 0.45 * l.u,
            turn: 0.0,
            dye,
            wet: 0.0,
            id,
        },
    );
}

/// The houses a person may sow now: a diamond at each one's near edge.
fn turn_marks(p: &mut Printer, l: &Layout, tb: &Table) {
    let b = tb.game.board();
    let side = b.to_move;
    if tb.toy_plays(side) || tb.busy() || tb.status() != Status::Playing {
        return;
    }
    for m in b.legal(&tb.rules).iter() {
        let h = Move::house(*m, side);
        let mid = l.house(h);
        let at = [mid[0], mid[1] - side_sign(h) * (0.5 * l.hd + 0.02 * l.u)];
        p.stamp(
            stamps::DIAMOND,
            Press {
                at,
                size: 0.1 * l.u,
                turn: 0.0,
                dye: FRESH,
                wet: 0.0,
                id: hash(h as u64, 0xD1A),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_house_s_seeds_stay_inside_its_hollow() {
        let seats = toy_kit::seats::Seats::facing(2, [390.0, 844.0]);
        let l = Layout::new(&seats, 3.0);
        for n in [1, 4, 9, 20, 48] {
            for k in 0..n {
                let (o, size) = seed_spot(&l, 3, k, n);
                assert!(o[0].abs() + size < 0.5 * l.u, "{n} {k}");
                assert!(o[1].abs() + size < 0.5 * l.hd, "{n} {k}");
            }
        }
    }
}
