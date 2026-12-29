//! One picture of the cloth, printed from nothing: the comb's grid first, then the stamps of the cloth's
//! own squares, then the game, seed by seed (`play::Shown`), each stamp pressed as `print.rs` presses it.

use crate::game::{side_of, Move, Status};
use crate::layout::Layout;
use crate::play::Table;
use crate::print::{hash, Cut, Press, Printer};
use crate::stamps;
use std::f64::consts::PI;

/// Dye on the cloth's own squares: printed earlier, the dye has dried paler.
const OLD: f64 = 0.36;
/// Dye on the game's stamps.
const FRESH: f64 = 0.82;

/// How wet a print made at `at` is at `t`.
fn wet(t: f64, at: f64) -> f64 {
    if t < at {
        0.0
    } else {
        (-(t - at) / 0.9).exp()
    }
}

/// The comb's lines: the grid's triple lines, each pulled across the whole cloth, broken only where a panel
/// spans several squares (the stores, the band between the rows).
pub fn grid(p: &mut Printer, l: &Layout) {
    let u = l.u;
    let (tangs, gap, width, dip) = (3, 0.052 * u, 0.0058 * u + 0.1, 2.6 * u);
    let reach = (l.d * 0.5 / u).ceil() + 1.0;
    // columns: from off the left edge to off the right
    let c_lo = -(l.x0 / u).ceil() as i64 - 1;
    let c_hi = ((l.w - l.x0) / u).ceil() as i64 + 1;
    for c in c_lo..=c_hi {
        let x = l.x0 + c as f64 * u;
        for side in 0..2u8 {
            // from the band out to the edge, broken in the store for its inner columns
            let near = l.rule(0.0);
            let far = l.rule(reach);
            let id = hash(c as u64 + 100, side as u64);
            if (2..=4).contains(&c) {
                comb(
                    p,
                    l,
                    side,
                    [x, near],
                    [x, l.rule(1.0)],
                    tangs,
                    gap,
                    width,
                    dip,
                    id,
                );
                comb(
                    p,
                    l,
                    side,
                    [x, l.rule(3.0)],
                    [x, far],
                    tangs,
                    gap,
                    width,
                    dip,
                    id ^ 1,
                );
            } else {
                comb(p, l, side, [x, near], [x, far], tangs, gap, width, dip, id);
            }
        }
    }
    // rows: the band's two edges and every square out to the edges
    let (left, right) = (l.x0 + c_lo as f64 * u, l.x0 + c_hi as f64 * u);
    for side in 0..2u8 {
        for j in 0..=reach as i64 {
            let y = l.rule(j as f64);
            let id = hash(j as u64 + 500, side as u64);
            if j == 2 {
                // the store's middle is one panel
                comb(
                    p,
                    l,
                    side,
                    [left, y],
                    [l.x0 + u, y],
                    tangs,
                    gap,
                    width,
                    dip,
                    id,
                );
                comb(
                    p,
                    l,
                    side,
                    [l.x0 + 5.0 * u, y],
                    [right, y],
                    tangs,
                    gap,
                    width,
                    dip,
                    id ^ 1,
                );
            } else {
                comb(
                    p,
                    l,
                    side,
                    [left, y],
                    [right, y],
                    tangs,
                    gap,
                    width,
                    dip,
                    id,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)] // (the comb's pull, turned to a side)
fn comb(
    p: &mut Printer,
    l: &Layout,
    side: u8,
    a: [f64; 2],
    b: [f64; 2],
    tangs: usize,
    gap: f64,
    width: f64,
    dip: f64,
    id: u64,
) {
    p.comb(
        l.turn(side, a),
        l.turn(side, b),
        tangs,
        gap,
        width,
        dip,
        0.9,
        id,
    );
}

/// The cloth's own squares, each stamped with one of the 1817 cloth's symbols, and the band's diamonds.
pub fn fillers(p: &mut Printer, l: &Layout, cuts: &mut Vec<Cut>) {
    let u = l.u;
    let reach = (l.d * 0.5 / u).ceil() as i64 + 1;
    let c_lo = -(l.x0 / u).ceil() as i64 - 1;
    let c_hi = ((l.w - l.x0) / u).ceil() as i64 + 1;
    for side in 0..2u8 {
        for j in 0..reach {
            for c in c_lo..c_hi {
                let in_board = (0..6).contains(&c);
                // the houses, the store and the toy's square are the game's
                if in_board
                    && (j == 0
                        || ((1..=2).contains(&j) && (1..=4).contains(&c))
                        || (j == 1 && c == 5))
                {
                    continue;
                }
                let at = l.turn(side, [l.x0 + (c as f64 + 0.5) * u, l.rule(j as f64 + 0.5)]);
                // the symbols run in diagonals, as a printer works across the cloth
                let kind = (c + j).rem_euclid(3) as u8;
                cuts.clear();
                stamps::filler(kind, cuts);
                let turn = if side == 0 { 0.0 } else { PI };
                let id = hash(c as u64 ^ 0x77, (j as u64) << 2 | side as u64);
                p.stamp(
                    cuts,
                    Press {
                        at,
                        size: 0.27 * u,
                        turn,
                        dye: OLD,
                        wet: 0.0,
                        id,
                    },
                );
            }
        }
    }
    // the band: a row of small diamonds, two to a square
    for k in 0..12 {
        let at = [l.x0 + (k as f64 + 0.5) * u * 0.5, l.d * 0.5];
        let id = hash(k, 0xBA4D);
        p.stamp(
            stamps::DIAMOND,
            Press {
                at,
                size: 0.13 * u,
                turn: 0.0,
                dye: OLD,
                wet: 0.0,
                id,
            },
        );
    }
}

/// Where seed `k` of `n` lies in house `h` (offset from its middle, points).
pub fn seed_spot(l: &Layout, h: usize, k: usize, n: usize) -> ([f64; 2], f64) {
    let u = l.u;
    let c = 0.36 * u / (n.max(5) as f64).sqrt();
    let size = (0.62 * c).min(0.085 * u);
    let r = c * (k as f64 + 0.5).sqrt();
    let a = k as f64 * 2.399_963 + h as f64 * 0.9;
    ([r * a.cos(), r * a.sin()], size)
}

/// The seeds of every house and store, the seeds in hand, and the marks of the turn and the lifted house.
pub fn game(p: &mut Printer, l: &Layout, tb: &Table, t: f64) {
    let s = &tb.shown;
    let lifted = tb.lift.map(|x| x.house);
    let preview = tb.preview();
    for h in 0..12 {
        let mid = l.house(h);
        // the house's hollow, a ring printed round where its seeds lie
        p.stamp(
            &[Cut::Ring([0.0, 0.0], 0.93, 0.035)],
            Press {
                at: mid,
                size: 0.44 * l.u,
                turn: 0.0,
                dye: OLD * 1.6,
                wet: 0.0,
                id: hash(h as u64, 0x40),
            },
        );
        let n = s.houses[h] as usize;
        let w = wet(t, s.fresh[h]);
        for k in 0..n {
            let (o, size) = seed_spot(l, h, k, n);
            let at = [mid[0] + o[0], mid[1] + o[1]];
            let turn = (hash(h as u64, k as u64) % 628) as f64 / 100.0;
            if lifted == Some(h) {
                // held up: only the dent where each seed lay
                p.dry(stamps::SEED, at, size * 1.05, turn, 1.0);
                p.stamp(
                    stamps::SEED,
                    Press {
                        at,
                        size: size * 0.8,
                        turn,
                        dye: 0.1,
                        wet: 0.0,
                        id: hash(h as u64 * 64 + k as u64, 6),
                    },
                );
            } else {
                // the seed that just fell is the wettest
                let w = if k + 1 == n { w } else { w * 0.4 };
                p.stamp(
                    stamps::SEED,
                    Press {
                        at,
                        size,
                        turn,
                        dye: FRESH,
                        wet: w,
                        id: hash(h as u64 * 64 + k as u64, 5),
                    },
                );
            }
        }
        // a capture's dent, fading
        let gone = t - s.taken[h];
        if (0.0..1.2).contains(&gone) && n == 0 {
            p.dry(
                stamps::ADINKRAHENE,
                mid,
                0.2 * l.u,
                0.0,
                0.7 * (1.0 - gone / 1.2),
            );
        }
    }
    stores(p, l, tb, t);
    if s.hand > 0 {
        hand(p, l, s.over, s.hand as usize);
    }
    turn_marks(p, l, tb);
    if let (Some(_), Some(sw)) = (lifted, preview) {
        path(p, l, &sw);
    }
}

/// Where a lifted house's seeds would go: a light print in each house they reach, a ring round the last
/// and round each it would capture.
fn path(p: &mut Printer, l: &Layout, sw: &crate::game::Sowing) {
    // where the lifted seeds would go: a light print in each house they reach, a ring round the last
    for (i, &d) in sw.drops.iter().enumerate() {
        let mid = l.house(d);
        let lap = (i / 11) as f64;
        let at = [
            mid[0] + lap * 0.14 * l.u,
            mid[1] + 0.36 * l.u * side_sign(d),
        ];
        p.stamp(
            stamps::DIAMOND,
            Press {
                at,
                size: 0.075 * l.u,
                turn: 0.0,
                dye: 0.7,
                wet: 0.0,
                id: hash(i as u64, 0xFA7),
            },
        );
    }
    if let Some(&last) = sw.drops.last() {
        let ring = [Cut::Ring([0.0, 0.0], 0.9, 0.05)];
        p.stamp(
            &ring,
            Press {
                at: l.house(last),
                size: 0.47 * l.u,
                turn: 0.0,
                dye: 0.55,
                wet: 0.0,
                id: 0x1A57,
            },
        );
        p.dry(stamps::ADINKRAHENE, l.house(last), 0.4 * l.u, 0.0, 1.0);
    }
    for &(c, _) in &sw.captured {
        let ring = [Cut::Ring([0.0, 0.0], 0.9, 0.05)];
        p.stamp(
            &ring,
            Press {
                at: l.house(c),
                size: 0.4 * l.u,
                turn: 0.0,
                dye: 0.55,
                wet: 0.0,
                id: 0xCA7 + c as u64,
            },
        );
    }
}

/// +1 for a south house, −1 for a north one (which way is "toward its player").
fn side_sign(h: usize) -> f64 {
    if side_of(h) == 0 {
        1.0
    } else {
        -1.0
    }
}

/// The seeds in hand: dry prints, a cluster over the house they are falling into, a little toward the band.
fn hand(p: &mut Printer, l: &Layout, over: usize, n: usize) {
    let mid = l.house(over);
    let up = side_sign(over) * 0.55 * l.u;
    for k in 0..n {
        let (o, size) = seed_spot(l, over, k, n.max(8));
        let at = [mid[0] + o[0] * 0.8, mid[1] + up + o[1] * 0.5];
        let turn = (hash(k as u64, 9) % 628) as f64 / 100.0;
        p.dry(stamps::SEED, at, size, turn, 0.95);
        p.stamp(
            stamps::SEED,
            Press {
                at,
                size: size * 0.9,
                turn,
                dye: 0.55,
                wet: 0.0,
                id: hash(k as u64, 0x4A4D),
            },
        );
    }
}

/// Each side's store: 25 places, a seed printed in each captured, the 25th ringed; and the toy's square.
fn stores(p: &mut Printer, l: &Layout, tb: &Table, t: f64) {
    let mut cuts = Vec::new();
    for side in 0..2u8 {
        store(p, l, tb, t, side);
        square(p, l, tb, t, side, &mut cuts);
    }
}

fn store(p: &mut Printer, l: &Layout, tb: &Table, t: f64, side: u8) {
    let s = &tb.shown;
    let u = l.u;
    let n = s.stores[side as usize] as usize;
    let w = wet(t, s.store_fresh[side as usize]);
    let turn = if side == 0 { 0.0 } else { PI };
    for i in 0..n.max(25) {
        let at = l.slot(side, i);
        let id = hash(i as u64 + 1000, side as u64);
        if i < n {
            let w = if i + 4 >= n { w } else { 0.0 };
            p.stamp(
                stamps::SEED,
                Press {
                    at,
                    size: 0.085 * u,
                    turn: turn + 0.4,
                    dye: FRESH,
                    wet: w,
                    id,
                },
            );
        } else if i == 24 {
            p.stamp(
                stamps::ADINKRAHENE,
                Press {
                    at,
                    size: 0.1 * u,
                    turn,
                    dye: OLD,
                    wet: 0.0,
                    id,
                },
            );
        } else {
            p.stamp(
                &[Cut::Disc([0.0, 0.0], 1.0)],
                Press {
                    at,
                    size: 0.022 * u,
                    turn,
                    dye: OLD,
                    wet: 0.0,
                    id,
                },
            );
        }
    }
}

/// The toy's square: one mate masie a strength; a person's, nsroma; the winner's, adinkrahene, the chief.
fn square(p: &mut Printer, l: &Layout, tb: &Table, t: f64, side: u8, cuts: &mut Vec<Cut>) {
    let u = l.u;
    let mid = l.strength(side);
    let turn = if side == 0 { 0.0 } else { PI };
    let won = tb.status() != Status::Playing && tb.game.winner() == Some(side) && !tb.busy();
    if won {
        let at = t - tb.over_for().unwrap_or(9.0);
        p.stamp(
            stamps::ADINKRAHENE,
            Press {
                at: mid,
                size: 0.36 * u,
                turn,
                dye: FRESH,
                wet: wet(t, at),
                id: 77 + side as u64,
            },
        );
    } else if tb.toy_plays(side) {
        let level = if tb.alone() {
            1
        } else {
            tb.wise[side as usize]
        };
        cuts.clear();
        stamps::mate_masie(cuts);
        let spots: &[[f64; 2]] = match level {
            0 => &[[0.0, 0.0]],
            1 => &[[-0.2, 0.0], [0.2, 0.0]],
            _ => &[[-0.22, -0.16], [0.22, -0.16], [0.0, 0.2]],
        };
        let sgn = if side == 0 { 1.0 } else { -1.0 };
        for (k, o) in spots.iter().enumerate() {
            let at = [mid[0] + sgn * o[0] * u, mid[1] + sgn * o[1] * u];
            p.stamp(
                cuts,
                Press {
                    at,
                    size: 0.13 * u,
                    turn,
                    dye: FRESH,
                    wet: 0.0,
                    id: hash(k as u64, 31 + side as u64),
                },
            );
        }
    } else {
        cuts.clear();
        stamps::nsroma(cuts);
        p.stamp(
            cuts,
            Press {
                at: mid,
                size: 0.27 * u,
                turn,
                dye: OLD,
                wet: 0.0,
                id: 91 + side as u64,
            },
        );
    }
}

/// The houses a person may sow now: a small diamond at each one's near edge.
fn turn_marks(p: &mut Printer, l: &Layout, tb: &Table) {
    let b = tb.game.board();
    let side = b.to_move;
    if tb.toy_plays(side) || tb.busy() || tb.status() != Status::Playing {
        return;
    }
    for m in b.legal(&tb.rules).iter() {
        let h = Move::house(*m, side);
        let mid = l.house(h);
        let at = [mid[0], mid[1] - side_sign(h) * 0.4 * l.u];
        p.stamp(
            stamps::DIAMOND,
            Press {
                at,
                size: 0.075 * l.u,
                turn: 0.0,
                dye: FRESH,
                wet: 0.0,
                id: hash(h as u64, 0xD1A),
            },
        );
    }
}
