//! What a position is worth, in hundredths of a soldier, to the side to move: the pieces, and where they
//! stand. The weights are this toy's own, from the usual reckoning of xiangqi players (a chariot about two
//! horses, a horse and a cannon near equal, a soldier doubling once it crosses the river), with the
//! cannon worth more early and the horse more late, as the board empties.

use crate::game::{file, own_half, rank, Kind, Position, Side, POINTS};

pub const CHARIOT: i32 = 900;

/// A piece's worth on its own, early in the game.
pub fn value(k: Kind) -> i32 {
    match k {
        Kind::General => 0,
        Kind::Advisor => 200,
        Kind::Elephant => 200,
        Kind::Horse => 400,
        Kind::Chariot => CHARIOT,
        Kind::Cannon => 450,
        Kind::Soldier => 100,
    }
}

/// How far a point is up the board from `side`'s back rank (0 to 9).
fn advance(p: usize, side: Side) -> i32 {
    match side {
        Side::Red => rank(p) as i32,
        Side::Black => 9 - rank(p) as i32,
    }
}

/// The worth of one piece on its point, `phase` 1 at the opening down to 0 with the board nearly bare.
fn piece(k: Kind, p: usize, side: Side, phase: i32) -> i32 {
    let centre = 4 - (file(p) as i32 - 4).abs();
    let up = advance(p, side);
    match k {
        Kind::Soldier => {
            if own_half(p, side) {
                100 + if up == 4 && centre >= 2 { 10 } else { 0 }
            } else {
                // across: worth twice, more toward the palace, less once stuck on the last rank
                let near = if up == 9 { 10 } else { (up - 4) * 18 };
                200 + near + centre * 8
            }
        }
        Kind::Horse => {
            let edge = if file(p) == 0 || file(p) == 8 { -30 } else { 0 };
            400 + centre * 6 + up.min(7) * 6 + edge + (1 - phase) * 40
        }
        Kind::Cannon => {
            let middle = if file(p) == 4 { 20 } else { 0 };
            450 + centre * 3 + middle * phase - (1 - phase) * 40
        }
        Kind::Chariot => {
            let across = if up >= 5 { 20 } else { 0 };
            CHARIOT + centre * 4 + across
        }
        Kind::Advisor | Kind::Elephant => value(k),
        Kind::General => 0,
    }
}

/// The position's worth to the side to move.
pub fn evaluate(pos: &Position) -> i32 {
    // the opening's phase from the attacking pieces left (chariots, horses, cannons)
    let mut heavy = 0;
    for pc in pos.board.iter() {
        if let Some(Kind::Chariot | Kind::Horse | Kind::Cannon) = pc.kind() {
            heavy += 1;
        }
    }
    let phase = i32::from(heavy >= 7);
    let mut score = [0i32; 2];
    let mut guards = [0i32; 2];
    for p in 0..POINTS {
        let pc = pos.board[p];
        let (Some(k), Some(s)) = (pc.kind(), pc.side()) else {
            continue;
        };
        score[s.index()] += piece(k, p, s, phase);
        if matches!(k, Kind::Advisor | Kind::Elephant) {
            guards[s.index()] += 1;
        }
    }
    // a general without its guards is easy to mate: each missing one counts against it, more so early
    for s in 0..2 {
        score[s] -= (4 - guards[s]) * (10 + 20 * phase);
    }
    let red = score[0] - score[1];
    if pos.side == Side::Red {
        red
    } else {
        -red
    }
}
