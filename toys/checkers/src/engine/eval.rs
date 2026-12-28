//! How good a position looks, without searching: the side to move's material and shape, in hundredths of a
//! man. Written here from the ideas every checkers player is taught (and the Chess Programming Wiki's pages on
//! evaluation): kings are worth far more than men, the more so when they fly; men gain as they near the king
//! row; a man in the middle of the board does more than one on the edge; while the other side has no king, a
//! man left on your own back row keeps theirs from being crowned; a flying king on the long diagonal (the
//! "main road", 29 to 4) commands the board; and ahead, trade down.

use crate::game::board::{col, row, Position, Side};
use crate::game::Rules;

pub const MAN: i32 = 100;

/// A king's worth: a flying king is worth about three men, a short one about one and a half.
pub fn king(rules: &Rules) -> i32 {
    if rules.flying {
        300
    } else {
        150
    }
}

/// The long diagonal, 29 to 4 (its squares less one).
const MAIN_ROAD: u32 =
    (1 << 28) | (1 << 24) | (1 << 21) | (1 << 17) | (1 << 14) | (1 << 10) | (1 << 7) | (1 << 3);

/// The middle of the board: rows 2 to 5, columns 2 to 5.
const fn middle() -> u32 {
    let mut m = 0u32;
    let mut s = 0;
    while s < 32 {
        let (r, c) = (row(s), col(s));
        if r >= 2 && r <= 5 && c >= 2 && c <= 5 {
            m |= 1 << s;
        }
        s += 1;
    }
    m
}
const MIDDLE: u32 = middle();

fn side_score(p: &Position, side: Side, rules: &Rules) -> (i32, u32) {
    let me = p.pieces[side.index()];
    let men = me & !p.kings;
    let kings = me & p.kings;
    let other_kings = p.pieces[side.other().index()] & p.kings;
    let mut s = men.count_ones() as i32 * MAN + kings.count_ones() as i32 * king(rules);
    // men nearer their crowning
    let mut m = men;
    while m != 0 {
        let q = m.trailing_zeros() as usize;
        m &= m - 1;
        let ahead = match side {
            Side::Black => row(q),
            Side::White => 7 - row(q),
        } as i32;
        s += ahead * ahead / 2;
    }
    s += (men & MIDDLE).count_ones() as i32 * 4;
    if other_kings == 0 {
        let back = match side {
            Side::Black => 0x0000_000F,
            Side::White => 0xF000_0000,
        };
        s += (men & back).count_ones() as i32 * 6;
    }
    if rules.flying {
        s += (kings & MAIN_ROAD).count_ones() as i32 * 12;
    } else {
        s += (kings & MIDDLE).count_ones() as i32 * 6;
    }
    (s, me.count_ones())
}

/// The position's worth to the side to move.
pub fn evaluate(p: &Position, rules: &Rules) -> i32 {
    let (a, na) = side_score(p, p.to_move, rules);
    let (b, nb) = side_score(p, p.to_move.other(), rules);
    let mut d = a - b;
    // ahead, fewer pieces on the board makes the lead count for more: trade down
    let left = (na + nb) as i32;
    d += d * (24 - left) / 48;
    d
}
