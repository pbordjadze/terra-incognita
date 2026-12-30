//! Who sits at each end of the table, and whose turn it is: the lamp over the table lights the end of the
//! side to move (the press cuts the grain there wide, so that end prints mostly paper), and at a game's end
//! the winner's end stays lit and the loser's goes dark. The toy's player sits at each end the toy plays,
//! reaching out with the hand on his cap's side to take and carry it, leaning in for a far one; a person
//! taking his side sends him off. A game over, once the winner's caps are counted, the players lean across
//! and shake hands over the board's middle.

use crate::figure::Pose;
use crate::game::board::Side;
use crate::game::End;
use crate::layout::Layout;
use crate::print::Cutter;
use crate::table::{Table, Who, REACH};

fn ease(f: f64) -> f64 {
    let f = f.clamp(0.0, 1.0);
    f * f * (3.0 - 2.0 * f)
}

fn lerp(a: [f64; 2], b: [f64; 2], f: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
}

/// How lit each end is (White's, Black's), 0 to 1.
pub fn lights(tb: &Table, t: f64) -> [f32; 2] {
    if let Some(end) = tb.game.end {
        let f = ease(tb.ended_for(t) / 0.8);
        let out = (1.0 - f) as f32;
        return match end {
            End::Won(Side::White) => [1.0, out],
            End::Won(Side::Black) => [out, 1.0],
            // a draw: both ends half lit
            End::Drawn(_) => [0.5 + 0.5 * out, 0.5 + 0.5 * out],
        };
    }
    let side = tb
        .showing
        .as_ref()
        .map(|s| s.side)
        .unwrap_or(tb.game.pos.to_move);
    let f = ease((t - tb.turn_began()) / 0.45) as f32;
    // the first turn of a game: nothing was lit before
    let before = if tb.game.played.is_empty() && tb.showing.is_none() {
        0.0
    } else {
        1.0 - f
    };
    match side {
        Side::White => [f, before],
        Side::Black => [before, f],
    }
}

/// The player's place at his end: where his shoulders are and his size (the board's frame, White's way up).
fn seat(lay: &Layout) -> ([f64; 2], f64) {
    let m = lay.margin();
    let s = (m / 4.6).clamp(0.45, 1.0);
    let edge = 4.0 + m;
    ([0.0, edge - 0.45 * s], s)
}

/// His hands at rest on the table, in front of him.
fn rest(lay: &Layout) -> ([f64; 2], [f64; 2]) {
    let (at, s) = seat(lay);
    let v = (at[1] - 1.9 * s).max(4.75);
    ([-0.85 * s, v], [0.85 * s, v])
}

/// In White's frame: a point on the board seen from `side`'s end (Black's is turned half round).
fn mine(side: Side, p: [f64; 2]) -> [f64; 2] {
    match side {
        Side::White => p,
        Side::Black => [-p[0], -p[1]],
    }
}

/// Where his reaching hand is and how high: resting, hovering while he thinks, reaching for the cap he chose,
/// carrying it, or going back.
fn reach(tb: &Table, side: Side, lay: &Layout, t: f64) -> ([f64; 2], f64, bool) {
    let (l, r) = rest(lay);
    // the hand on the side of the cap he moves (or moved, or will)
    let cap = tb
        .showing
        .as_ref()
        .filter(|sh| sh.side == side)
        .map(|sh| sh.mv)
        .or(tb.pending)
        .or(tb.game.played.last().copied());
    // (at a game's end, the right hand, to shake on it)
    let left = tb.game.end.is_none()
        && cap.is_some_and(|m| mine(side, Layout::square_b(m.from()))[0] < 0.0);
    let r = if left { l } else { r };
    let (hand, lift) = reach_with(tb, side, lay, t, r);
    (hand, lift, left)
}

fn reach_with(tb: &Table, side: Side, lay: &Layout, t: f64, r: [f64; 2]) -> ([f64; 2], f64) {
    let (_, s) = seat(lay);
    let behind = |p: [f64; 2]| [p[0], p[1] + 0.36];
    let hover = [r[0] * 0.9, r[1] - 0.7 * s];
    if let Some(sh) = tb.showing.as_ref().filter(|sh| sh.side == side) {
        let (p, lift) = sh.cap_at(t);
        // after the cap lands, the hand stays on it until the move is done
        let p = if t >= sh.landed() {
            Layout::square_b(sh.mv.to())
        } else {
            p
        };
        return (behind(mine(side, p)), 0.4 + 0.6 * lift);
    }
    if tb.game.end.is_some() {
        return shake(tb, side, t, r);
    }
    let to_move = tb.game.pos.to_move == side;
    if to_move {
        if let Some(m) = tb.pending {
            let f = ease((t - tb.pending_t) / REACH);
            let at = behind(mine(side, Layout::square_b(m.from())));
            return (lerp(hover, at, f), 0.3 + 0.2 * f);
        }
        let f = ease((t - tb.turn_began()) / 0.3);
        return (lerp(r, hover, f), 0.3 * f);
    }
    // his move just done: the hand comes back from where it put the cap down
    if let Some(m) = tb.game.played.last() {
        let f = ease((t - tb.turn_began()) / 0.3);
        if f < 1.0 {
            let from = behind(mine(side, Layout::square_b(m.to())));
            return (lerp(from, r, f), 0.4 * (1.0 - f));
        }
    }
    (r, 0.0)
}

/// Seconds after a game's end that the players reach across to shake hands on it (once the winner's caps
/// are counted out), and how long the reach takes.
pub const SHAKE: f64 = 2.7;
const SHAKE_REACH: f64 = 0.6;

/// A game over: the right hand out across the board's middle to the other player's, pumped twice, held.
fn shake(tb: &Table, side: Side, t: f64, r: [f64; 2]) -> ([f64; 2], f64) {
    let e = tb.ended_for(t) - SHAKE;
    let f = ease(e / SHAKE_REACH);
    if f <= 0.0 {
        return (r, 0.0);
    }
    let held = (e - SHAKE_REACH).max(0.0);
    let pump = if held < 0.9 {
        0.16 * (held * std::f64::consts::TAU / 0.45).sin()
    } else {
        0.0
    };
    // the two hands clasped over the board's middle, moving together
    let m = mine(side, [0.08, 0.13]);
    let meet = [m[0] + pump, m[1]];
    (lerp(r, meet, f), 0.25 * f)
}

/// The toy's players, each at the end the toy plays (or getting up from it, or sitting back down).
pub fn players(tb: &Table, c: &mut Cutter, t: f64) {
    let lay = c.lay;
    for side in [Side::White, Side::Black] {
        let i = side.index();
        let since = t - tb.seat_t[i];
        let here = match tb.who[i] {
            Who::Toy => ease(since / 0.7),
            Who::Person => 1.0 - ease(since / 0.7),
        };
        if here <= 0.0 {
            continue;
        }
        let (at, s) = seat(&lay);
        let (l, r) = rest(&lay);
        let (hand, lift, left_reaches) = if tb.who[i] == Who::Toy {
            reach(tb, side, &lay, t)
        } else {
            (r, 0.0, false)
        };
        // leaning in as far as his reach needs: an arm's length of about three squares (his size), his
        // shoulders over the board's edge at the most
        let most = (at[1] - 4.35).clamp(0.0, 1.5 * s);
        let lean = ((r[1] - hand[1]) - 2.2 * s).clamp(0.0, most);
        let away = (1.0 - here) * 3.4 * s;
        // he reaches with the hand on the cap's side
        let other = if left_reaches { r } else { l };
        let other = [other[0], other[1] - lean * 0.5];
        let (left, right, lifts) = if left_reaches {
            (hand, other, [lift, 0.0])
        } else {
            (other, hand, [0.0, lift])
        };
        let pose = Pose {
            at: [at[0], at[1] - lean + away],
            scale: s,
            left: [left[0], left[1] + away],
            right: [right[0], right[1] + away],
            lift: lifts,
        };
        let up = match side {
            Side::White => 1.0,
            Side::Black => -1.0,
        };
        c.player(&pose, up, 500 + i as u64);
    }
}

/// Where the winner's `k`th taken cap lies once counted out: in tidy rows of six before him.
pub fn counted(lay: &Layout, side: Side, k: usize) -> [f64; 2] {
    let deep = (lay.margin() * 0.5).clamp(0.6, 2.2);
    let per = lay.per_row();
    let p = [
        -3.1 + (k % per) as f64 * if per == 6 { 0.8 } else { 0.62 },
        4.0 + deep * 0.4 + (k / per) as f64 * 0.82,
    ];
    mine(side, p)
}
