//! What the block shows at one print: every cap where the table says it is (on its square, carried, sliding,
//! hopping, flying to a pile, stacked), the marks a person needs, the piles, the bottles and the turn.

use crate::game::board::Side;
use crate::game::Position;
use crate::layout::Layout;
use crate::print::{Cutter, Face};
use crate::table::{Table, Who};

fn face(side: Side) -> Face {
    match side {
        Side::Black => Face::Up,
        Side::White => Face::Down,
    }
}

fn lerp(a: [f64; 2], b: [f64; 2], f: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
}

/// An arc through the air from `a` to `b`: how far along, and how high.
fn toss(a: [f64; 2], b: [f64; 2], f: f64) -> ([f64; 2], f64) {
    let e = f * f * (3.0 - 2.0 * f);
    (lerp(a, b, e), (std::f64::consts::PI * f).sin() * 0.8)
}

/// Cuts the whole scene at `t`.
pub fn cut(tb: &Table, c: &mut Cutter, t: f64) {
    let shown = tb.showing.as_ref();
    let pos: Position = shown.map(|s| s.before).unwrap_or(tb.game.pos);
    piles(tb, c, t);
    bottles(tb, c, t);
    movable(tb, c, &pos);
    aimed(tb, c, t);
    board_caps(tb, c, &pos, t);
    crate::seated::players(tb, c, t);
    if let Some(sh) = shown {
        moving(tb, sh, c, t);
    }
    going_back(tb, c, &pos, t);
    marks(tb, c, &pos, t);
    held(tb, c, &pos);
}

/// The piles: each side's taken caps, the other side's colour.
fn piles(tb: &Table, c: &mut Cutter, t: f64) {
    let lay = c.lay;
    let mut piles = tb.piles;
    if let Some(s) = tb.showing.as_ref() {
        if s.crown_from.is_some() && s.crown_at(t) > 0.0 {
            piles[1 - s.side.index()] = piles[1 - s.side.index()].saturating_sub(1);
        }
    }
    let won = match tb.game.end {
        Some(crate::game::End::Won(s)) if tb.showing.is_none() => Some(s),
        _ => None,
    };
    let since = tb.ended_for(t);
    for side in [Side::White, Side::Black] {
        for k in 0..piles[side.index()] {
            let mut at = lay.pile(side, k);
            // after a win, the winner's taken caps are counted out into rows
            if won == Some(side) {
                let f = ((since - crate::table::count_at(k) + 0.16) / 0.16).clamp(0.0, 1.0);
                let to = crate::seated::counted(&lay, side, k);
                let e = f * f * (3.0 - 2.0 * f);
                at = lerp(at, to, e);
            }
            c.cap(
                at,
                face(side.other()),
                0.0,
                900 + k as u64 * 2 + side.index() as u64,
                1,
            );
        }
    }
}

/// The caps standing on their squares (not the one moving, carried or sliding back, nor those being taken).
fn board_caps(tb: &Table, c: &mut Cutter, pos: &Position, t: f64) {
    let shown = tb.showing.as_ref();
    let away = [
        shown.map(|s| s.mv.from()),
        tb.hold.as_ref().map(|h| h.chosen[0] as usize),
        tb.back.map(|b| b.to),
    ];
    let won = tb.game.end.and_then(|e| match e {
        crate::game::End::Won(s) => Some(s),
        _ => None,
    });
    let since = tb.ended_for(t);
    for s in 0..32 {
        let Some(side) = pos.side_at(s) else {
            continue;
        };
        if away.contains(&Some(s)) || shown.is_some_and(|sh| sh.order.contains(&s)) {
            continue;
        }
        let stack = if pos.is_king(s) { 2 } else { 1 };
        // the winner's caps hop for joy, a wave along the board
        let lift = match won {
            Some(w) if w == side && since < 3.5 => {
                let ph = since * 5.0 - Layout::square_b(s)[0] * 0.5;
                (ph.sin().max(0.0) * 0.5) * (1.0 - since / 3.5)
            }
            _ => 0.0,
        };
        c.cap(Layout::square_b(s), face(side), lift, s as u64, stack);
    }
}

/// A cap put down where it couldn't go, sliding back.
fn going_back(tb: &Table, c: &mut Cutter, pos: &Position, t: f64) {
    let Some(b) = tb.back else {
        return;
    };
    let f = ((t - b.t0) / 0.22).clamp(0.0, 1.0);
    let from = c.lay.board(b.from);
    if let Some(side) = pos.side_at(b.to) {
        let stack = if pos.is_king(b.to) { 2 } else { 1 };
        let at = lerp(from, Layout::square_b(b.to), f * f * (3.0 - 2.0 * f));
        c.cap(at, face(side), 0.4 * (1.0 - f), b.to as u64, stack);
    }
}

/// The cap a person holds: carried a little above the finger, or waiting where it was put.
fn held(tb: &Table, c: &mut Cutter, pos: &Position) {
    let Some(h) = tb.hold.as_ref() else {
        return;
    };
    let from = h.chosen[0] as usize;
    if let Some(side) = pos.side_at(from) {
        let stack = if pos.is_king(from) { 2 } else { 1 };
        let here = *h.chosen.last().unwrap_or(&0) as usize;
        let (at, lift) = if h.waiting {
            (Layout::square_b(here), 0.5)
        } else {
            // carried a little above the finger, so the finger doesn't hide it
            let b = c.lay.board(h.at);
            ([b[0], b[1] - 0.25 * flip(&c.lay, side)], 1.0)
        };
        c.cap(at, face(side), lift, from as u64, stack);
    }
}

/// +1 if this side's player sits past row 7 in the board's frame (White), -1 for Black.
fn flip(_lay: &Layout, side: Side) -> f64 {
    match side {
        Side::White => 1.0,
        Side::Black => -1.0,
    }
}

fn moving(tb: &Table, sh: &crate::table::Showing, c: &mut Cutter, t: f64) {
    let lay = c.lay;
    let side = sh.side;
    let other = side.other();
    // the taken caps, standing until the cap has landed, then tossed to the pile
    let mut slot = sh.pile_from[0];
    for (i, &s) in sh.order.iter().enumerate() {
        let king = sh.before.is_king(s);
        let f = sh.sweep_at(i, t);
        for k in 0..(1 + usize::from(king)) {
            let to = lay.pile(side, slot + k);
            if f <= 0.0 {
                if k == 0 {
                    c.cap(
                        Layout::square_b(s),
                        face(other),
                        0.0,
                        s as u64,
                        1 + usize::from(king),
                    );
                }
            } else {
                let (at, lift) = toss(Layout::square_b(s), to, f);
                c.cap(
                    at,
                    face(other),
                    lift,
                    900 + (slot + k) as u64 * 2 + side.index() as u64,
                    1,
                );
            }
        }
        slot += 1 + usize::from(king);
    }
    let (at, lift) = sh.cap_at(t);
    let was_king = sh.before.is_king(sh.mv.from());
    let crowned = sh.mv.crowns && sh.crown_at(t) >= 1.0;
    let stack = if was_king || crowned { 2 } else { 1 };
    c.cap(at, face(side), lift, sh.mv.to() as u64, stack);
    // the crown: a cap of its own colour, from the other side's pile (or the box beside the board)
    if sh.mv.crowns {
        let f = sh.crown_at(t);
        if f > 0.0 && f < 1.0 {
            let from = match sh.crown_from {
                Some(k) => lay.pile(other, k),
                None => [-5.2 * flip(&lay, side), 4.6 * flip(&lay, side)],
            };
            let (p, l) = toss(from, at, f);
            c.cap(p, face(side), l, 77, 1);
        }
    }
    let _ = tb;
}

/// The toy's player's move, as his hand goes for it: where it will land, ringed (under the caps), until
/// it lands there.
fn aimed(tb: &Table, c: &mut Cutter, t: f64) {
    let going = tb.pending.filter(|_| tb.hold.is_none()).or(tb
        .showing
        .as_ref()
        .filter(|sh| t < sh.landed())
        .map(|sh| sh.mv));
    if let Some(m) = going {
        c.may_go(m.to(), m.to() as u64 + 300);
    }
}

fn marks(tb: &Table, c: &mut Cutter, pos: &Position, t: f64) {
    let _ = t;
    if let Some(h) = &tb.hold {
        let n = h.chosen.len();
        let mut done = 0u32;
        for m in tb.going_on(&h.chosen) {
            for (k, &s) in m.stops()[n..].iter().enumerate() {
                // the next landing, and where the jump ends
                if (k == 0 || n + k == m.len as usize - 1) && done & (1 << s) == 0 {
                    done |= 1 << s;
                    c.may_go(s as usize, s as u64 + 300);
                }
            }
        }
        // a half-made jump: what it has taken so far, crossed out
        if n > 1 {
            if let Some(m) = tb.going_on(&h.chosen).next() {
                let order = crate::table::taken_order(pos, m);
                let hops = n - 1;
                for &s in order.iter().take(hops) {
                    c.crossed(s);
                }
            }
        }
    }
}

/// The caps a person may move now: their squares cleared (under the caps).
fn movable(tb: &Table, c: &mut Cutter, pos: &Position) {
    let side = pos.to_move;
    if tb.hold.is_none() && tb.showing.is_none() && tb.may_move(side) {
        let mut done = 0u32;
        for m in tb.game.legal() {
            if done & (1 << m.from()) == 0 {
                done |= 1 << m.from();
                c.movable(m.from());
            }
        }
    }
}

/// The toy's soda bottles beside its player, one to three: a tap stands one more on the table (his hand
/// bringing it from beside him), or takes two off back to one.
fn bottles(tb: &Table, c: &mut Cutter, t: f64) {
    let lay = c.lay;
    let n = tb.strength.index() + 1;
    let was = tb.bottles_was;
    let f = ((t - tb.bottles_t) / 0.4).clamp(0.0, 1.0);
    let e = f * f * (3.0 - 2.0 * f);
    for side in [Side::White, Side::Black] {
        if tb.who[side.index()] != Who::Toy {
            continue;
        }
        let up = flip(&lay, side);
        for k in 0..3 {
            let (now, before) = (k < n, k < was);
            // standing, coming on (from beside him), or going off (back beside him)
            let off = match (before, now) {
                (_, true) if before || f >= 1.0 => 0.0,
                (false, true) => 1.0 - e,
                (true, false) if f < 1.0 => e,
                _ => continue,
            };
            let at = lay.bottle(side, k);
            let at = [at[0] + 0.5 * off * up, at[1] + 1.6 * off * up];
            c.bottle(at, up, k as u64 + 40 + side.index() as u64 * 7);
        }
    }
}
