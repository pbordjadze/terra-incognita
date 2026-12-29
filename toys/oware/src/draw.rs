//! One picture of the cloth, printed from nothing: the comb's grid first, then the stamps of the cloth's
//! own squares, then the game, seed by seed (`seeds.rs`, `marks.rs`), each stamp pressed as `print.rs`
//! presses it.
//!
//! Whose turn it is is printed into the cloth: the mover's half is printed with a fresh dip, its lines and
//! symbols dark, the other half with what was left on the comb and the stamps, faded. At a game's end the
//! winner's half is printed over, square by square out from their store, with adinkrahene, the chief.

use crate::layout::Layout;
use crate::play::Table;
use crate::print::{hash, Press, Printer};
use crate::stamps;
use std::f64::consts::PI;

/// Dye on the cloth's own squares: printed earlier, the dye has dried paler.
pub const OLD: f64 = 0.3;
/// Dye on the game's stamps.
pub const FRESH: f64 = 0.82;

/// How wet a print made at `at` is at `t`.
pub fn wet(t: f64, at: f64) -> f64 {
    if t < at {
        0.0
    } else {
        (-(t - at) / 0.9).exp()
    }
}

/// How each half of the cloth is printed this picture.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// 1 the side to move (a fresh dip), 0 the side waiting (faded), between while it turns.
    pub lit: [f64; 2],
    /// The game is over: the winner (none for a draw) and the seconds since.
    pub end: Option<(Option<u8>, f64)>,
}

/// Seconds the turn takes to pass across the cloth.
const PASS: f64 = 0.35;

impl Look {
    pub fn of(tb: &Table, t: f64) -> Look {
        let s = &tb.shown;
        let k = ((t - s.mover_at) / PASS).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let mut lit = [1.0 - k, 1.0 - k];
        lit[s.mover as usize] = k;
        let end = tb
            .over_for()
            .filter(|_| !tb.busy())
            .map(|since| (tb.game.winner(), since));
        if let Some((w, since)) = end {
            let k = (since / 0.6).clamp(0.0, 1.0);
            for (side, l) in lit.iter_mut().enumerate() {
                let to = match w {
                    Some(w) if w as usize == side => 1.0,
                    Some(_) => 0.0,
                    None => 0.5,
                };
                *l += (to - *l) * k;
            }
        }
        Look { lit, end }
    }

    /// A side's dye, from `faded` waiting to `full` to move.
    pub fn dye(&self, side: u8, faded: f64, full: f64) -> f64 {
        faded + (full - faded) * self.lit[side as usize & 1]
    }

    /// When square (`c`, `j`) of `side`'s half is printed over with the chief, if it is to be.
    fn crowned(&self, side: u8, c: i64, j: i64) -> Option<f64> {
        let (Some(w), since) = self.end? else {
            return None;
        };
        let delay = 0.5 + 0.11 * ((c as f64 - 2.5).abs() + (j as f64 - 1.5).abs());
        (w == side && since >= delay).then_some(since - delay)
    }
}

/// The comb's lines: the grid's triple lines, each pulled across the whole cloth, broken only where a panel
/// spans several squares (the stores, the band between the rows).
pub fn grid(p: &mut Printer, l: &Layout, look: &Look) {
    let u = l.u;
    let reach = l.reach() as f64;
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
                comb(p, l, look, side, [x, near], [x, l.rule(1.0)], id);
                comb(p, l, look, side, [x, l.rule(3.0)], [x, far], id ^ 1);
            } else {
                comb(p, l, look, side, [x, near], [x, far], id);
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
                // the store's middle and the seat's are panels
                comb(p, l, look, side, [left, y], [l.x0 + u, y], id);
                comb(p, l, look, side, [l.x0 + 6.0 * u, y], [right, y], id ^ 1);
            } else {
                comb(p, l, look, side, [left, y], [right, y], id);
            }
        }
    }
}

/// One pull of the grid's comb from `a` to `b` in `side`'s half: three tangs, dipped every few squares.
fn comb(p: &mut Printer, l: &Layout, look: &Look, side: u8, a: [f64; 2], b: [f64; 2], id: u64) {
    let u = l.u;
    p.comb(
        l.turn(side, a),
        l.turn(side, b),
        3,
        0.052 * u,
        0.0058 * u + 0.1,
        2.6 * u,
        look.dye(side, 0.3, 0.95),
        id,
    );
}

/// The cloth's own squares, each stamped with one of the 1817 cloth's symbols (or, at a game's end, the
/// chief), and the band's diamonds.
pub fn fillers(p: &mut Printer, l: &Layout, look: &Look, cuts: &mut Vec<crate::print::Cut>) {
    let u = l.u;
    let reach = l.reach();
    let c_lo = -(l.x0 / u).ceil() as i64 - 1;
    let c_hi = ((l.w - l.x0) / u).ceil() as i64 + 1;
    for side in 0..2u8 {
        let dye = look.dye(side, 0.13, 0.4);
        for j in 0..reach {
            for c in c_lo..c_hi {
                let in_board = (0..6).contains(&c);
                // the houses, the store and the toy's seat are the game's
                if in_board && (j == 0 || ((1..=2).contains(&j) && (1..=5).contains(&c))) {
                    continue;
                }
                let x = l.x0 + (c as f64 + 0.5) * u;
                // the houses' row is deep: two symbols to a square there
                let ys: &[f64] = if j == 0 { &[0.27, 0.73] } else { &[0.5] };
                for (k, &f) in ys.iter().enumerate() {
                    let at = l.turn(side, [x, l.rule(j as f64 + f)]);
                    let id = hash(
                        c as u64 ^ 0x77,
                        (j as u64) << 4 | (k as u64) << 1 | side as u64,
                    );
                    let turn = if side == 0 { 0.0 } else { PI };
                    let press = Press {
                        at,
                        size: 0.27 * u,
                        turn,
                        dye,
                        wet: 0.0,
                        id,
                    };
                    if let Some(since) = look.crowned(side, c, j) {
                        let press = Press {
                            dye: FRESH * 0.85,
                            wet: wet(since, 0.0),
                            size: 0.3 * u,
                            ..press
                        };
                        p.stamp(stamps::ADINKRAHENE, press);
                        continue;
                    }
                    // the symbols run in diagonals, as a printer works across the cloth
                    let kind = (c + j + k as i64).rem_euclid(3) as u8;
                    cuts.clear();
                    stamps::filler(kind, cuts);
                    p.stamp(cuts, press);
                }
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
                size: 0.15 * u,
                turn: 0.0,
                dye: OLD,
                wet: 0.0,
                id,
            },
        );
    }
}
