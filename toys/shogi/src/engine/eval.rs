//! What a position is worth to the side to move: the pieces (on the board and in hand), and how each king
//! is guarded and pressed. Values in hundredths of a pawn, written for this toy in the order every shogi
//! text gives them (rook over bishop over gold over silver, a promoted minor worth a gold).

use crate::game::{xy, Color, Kind, Position, HAND};

/// A piece on the board, by kind.
pub fn value(k: Kind) -> i32 {
    match k {
        Kind::Pawn => 100,
        Kind::Lance => 330,
        Kind::Knight => 400,
        Kind::Silver => 520,
        Kind::Gold => 560,
        Kind::Bishop => 860,
        Kind::Rook => 1000,
        Kind::King => 0,
        Kind::ProPawn => 560,
        Kind::ProLance => 540,
        Kind::ProKnight => 540,
        Kind::ProSilver => 540,
        Kind::Horse => 1050,
        Kind::Dragon => 1300,
    }
}

/// A piece in hand: worth a little more than on the board, since it can go anywhere.
pub fn in_hand(k: Kind) -> i32 {
    value(k) * 11 / 10
}

/// What taking this piece wins: it leaves the board and, unpromoted, joins the hand.
pub fn capture_gain(k: Kind, drops: bool) -> i32 {
    value(k) + if drops { in_hand(k.unpromoted()) } else { 0 }
}

fn dist(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// The position's worth to the side to move.
pub fn evaluate(p: &Position) -> i32 {
    let mut s = [0i32; 2];
    let kings = [p.king(Color::Black), p.king(Color::White)].map(|k| k.map(xy));
    for (sq, q) in p.pieces() {
        let c = q.color.index();
        let at = xy(sq);
        s[c] += value(q.kind);
        if q.kind == Kind::King {
            continue;
        }
        // guards near their own king, attackers near the other
        if let Some(k) = kings[c] {
            if matches!(q.kind, Kind::Gold | Kind::Silver) || q.kind.is_promoted() {
                let d = dist(at, k);
                if d <= 1 {
                    s[c] += 45;
                } else if d == 2 {
                    s[c] += 18;
                }
            }
        }
        if let Some(k) = kings[1 - c] {
            let d = dist(at, k);
            if d <= 2 {
                s[c] += match q.kind {
                    Kind::Pawn => 10,
                    Kind::Dragon | Kind::Horse | Kind::Rook | Kind::Bishop => 60,
                    _ => 35,
                } * (3 - d);
            }
        }
        // a pawn a little forward, a rook or bishop with room
        if q.kind == Kind::Pawn {
            let fwd = match q.color {
                Color::Black => 6 - at.1,
                Color::White => at.1 - 2,
            };
            s[c] += fwd.clamp(-1, 3) * 4;
        }
    }
    for (c, hand) in p.hands.iter().enumerate() {
        for (i, &n) in hand.iter().enumerate() {
            s[c] += in_hand(HAND[i]) * n as i32;
        }
    }
    // a king castled toward a side is safer than one in the middle
    for (c, k) in kings.iter().enumerate() {
        if let Some(k) = k {
            let edge = k.0.min(8 - k.0);
            s[c] += (4 - edge.min(4)) * 6;
        }
    }
    let us = p.side.index();
    s[us] - s[1 - us]
}
