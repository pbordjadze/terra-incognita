//! The evaluation: material and where each piece stands, Tomasz Michniewski's "Simplified Evaluation
//! Function" as the Chess Programming Wiki gives it (piece values in centipawns and a piece-square table
//! for each kind, the king's with a middle game and an end game). Deliberately modest: the search finds
//! the tactics, this only says which quiet positions are better.

use crate::game::board::*;

/// The values of a pawn, knight, bishop, rook, queen and king (centipawns), indexed by kind.
pub const VALUE: [i32; 7] = [0, 100, 320, 330, 500, 900, 20000];

// The tables as the wiki prints them: from White's side, rank 8 first, files a to h.
#[rustfmt::skip]
const PAWN_T: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 25, 25, 10,  5,  5,
     0,  0,  0, 20, 20,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];
#[rustfmt::skip]
const KNIGHT_T: [i32; 64] = [
    -50,-40,-30,-30,-30,-30,-40,-50,
    -40,-20,  0,  0,  0,  0,-20,-40,
    -30,  0, 10, 15, 15, 10,  0,-30,
    -30,  5, 15, 20, 20, 15,  5,-30,
    -30,  0, 15, 20, 20, 15,  0,-30,
    -30,  5, 10, 15, 15, 10,  5,-30,
    -40,-20,  0,  5,  5,  0,-20,-40,
    -50,-40,-30,-30,-30,-30,-40,-50,
];
#[rustfmt::skip]
const BISHOP_T: [i32; 64] = [
    -20,-10,-10,-10,-10,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5, 10, 10,  5,  0,-10,
    -10,  5,  5, 10, 10,  5,  5,-10,
    -10,  0, 10, 10, 10, 10,  0,-10,
    -10, 10, 10, 10, 10, 10, 10,-10,
    -10,  5,  0,  0,  0,  0,  5,-10,
    -20,-10,-10,-10,-10,-10,-10,-20,
];
#[rustfmt::skip]
const ROOK_T: [i32; 64] = [
      0,  0,  0,  0,  0,  0,  0,  0,
      5, 10, 10, 10, 10, 10, 10,  5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
      0,  0,  0,  5,  5,  0,  0,  0,
];
#[rustfmt::skip]
const QUEEN_T: [i32; 64] = [
    -20,-10,-10, -5, -5,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5,  5,  5,  5,  0,-10,
     -5,  0,  5,  5,  5,  5,  0, -5,
      0,  0,  5,  5,  5,  5,  0, -5,
    -10,  5,  5,  5,  5,  5,  0,-10,
    -10,  0,  5,  0,  0,  0,  0,-10,
    -20,-10,-10, -5, -5,-10,-10,-20,
];
#[rustfmt::skip]
const KING_MIDDLE: [i32; 64] = [
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -20,-30,-30,-40,-40,-30,-30,-20,
    -10,-20,-20,-20,-20,-20,-20,-10,
     20, 20,  0,  0,  0,  0, 20, 20,
     20, 30, 10,  0,  0, 10, 30, 20,
];
#[rustfmt::skip]
const KING_END: [i32; 64] = [
    -50,-40,-30,-20,-20,-30,-40,-50,
    -30,-20,-10,  0,  0,-10,-20,-30,
    -30,-10, 20, 30, 30, 20,-10,-30,
    -30,-10, 30, 40, 40, 30,-10,-30,
    -30,-10, 30, 40, 40, 30,-10,-30,
    -30,-10, 20, 30, 30, 20,-10,-30,
    -30,-30,  0,  0,  0,  0,-30,-30,
    -50,-30,-30,-30,-30,-30,-30,-50,
];

fn table(k: u8, end: bool) -> &'static [i32; 64] {
    match k {
        PAWN => &PAWN_T,
        KNIGHT => &KNIGHT_T,
        BISHOP => &BISHOP_T,
        ROOK => &ROOK_T,
        QUEEN => &QUEEN_T,
        _ if end => &KING_END,
        _ => &KING_MIDDLE,
    }
}

/// The end game, as Michniewski puts it: neither side has a queen, or each side with a queen has at most
/// one minor piece besides.
fn endgame(b: &Board) -> bool {
    let mut queens = [0; 2];
    let mut others = [0; 2];
    let mut heavy = [false; 2];
    for (_, p) in b.pieces() {
        let c = (colour(p) >> 3) as usize;
        match kind(p) {
            QUEEN => queens[c] += 1,
            KNIGHT | BISHOP => others[c] += 1,
            ROOK => heavy[c] = true,
            _ => {}
        }
    }
    (0..2).all(|c| queens[c] == 0 || (!heavy[c] && others[c] <= 1))
}

/// The position's worth to the side to move (centipawns).
pub fn eval(b: &Board) -> i32 {
    let end = endgame(b);
    let mut score = 0;
    for (s, p) in b.pieces() {
        let i = idx64(s);
        let k = kind(p);
        let t = table(k, end);
        if colour(p) == WHITE {
            score += VALUE[k as usize] + t[i ^ 56];
        } else {
            score -= VALUE[k as usize] + t[i];
        }
    }
    if b.side == WHITE {
        score
    } else {
        -score
    }
}
