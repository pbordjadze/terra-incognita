//! Who sits at each end of the table, and whose turn it is: the lamp over the table lights the end of the
//! side to move (the press cuts the grain there wide, so that end prints mostly paper), and at a game's end
//! the winner's end stays lit and the loser's goes dark. The toy's player sits at each end the toy plays,
//! reaching out with the hand on his cap's side to take and carry it, leaning in for a far one; a person
//! taking his side sends him off. A game over, once the winner's caps are counted, the players lean across
//! and shake hands over the board's middle.

use crate::figure::{self, Pose};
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
    let f = ease((t - tb.turn_began()) / 0.8) as f32;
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

/// The player's place at his end: the middle of his shoulders and his size (the board's frame, White's way
/// up), sitting back so his hat clears the sheet's edge.
fn seat(lay: &Layout) -> ([f64; 2], f64) {
    let s = lay.scale();
    let v = (4.0 + lay.margin() - 2.45 * s - 0.15).max(4.3 + 1.6 * s);
    ([0.0, v], s)
}

/// His fingertips at rest (left hand, right): his forearms folded on the table before him, the left over
/// the right, each hand at the other's elbow.
fn rest(lay: &Layout) -> ([f64; 2], [f64; 2]) {
    let (at, s) = seat(lay);
    let v = (at[1] - 2.0 * s).max(4.35);
    ([1.55 * s, v], [-1.55 * s, v + 0.25 * s])
}

/// In White's frame: a point on the board seen from `side`'s end (Black's is turned half round).
fn mine(side: Side, p: [f64; 2]) -> [f64; 2] {
    match side {
        Side::White => p,
        Side::Black => [-p[0], -p[1]],
    }
}

/// Where his fingertips go to push a cap at `p` (his frame): its back edge, seen from his shoulder.
fn behind(lay: &Layout, p: [f64; 2], side: f64) -> [f64; 2] {
    let (at, s) = seat(lay);
    let sh = figure::shoulder(at, s, side);
    let d = [sh[0] - p[0], sh[1] - p[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    let k = crate::print::CAP * 0.9;
    [p[0] + d[0] / l * k, p[1] + d[1] / l * k]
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
    let (hand, lift) = reach_with(tb, side, lay, t, r, if left { -1.0 } else { 1.0 });
    (hand, lift, left)
}

fn reach_with(
    tb: &Table,
    side: Side,
    lay: &Layout,
    t: f64,
    r: [f64; 2],
    hand: f64,
) -> ([f64; 2], f64) {
    let (_, s) = seat(lay);
    let behind = |p: [f64; 2]| behind(lay, p, hand);
    let hover = [hand * 1.4 * s, (r[1] - 0.7 * s).max(4.1)];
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
        return shake(tb, side, t, r, s);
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

/// Where the two right hands clasp over the board (the board's frame) at `t`, pumped twice, then held.
fn meet(tb: &Table, t: f64) -> [f64; 2] {
    let held = (tb.ended_for(t) - SHAKE - SHAKE_REACH).max(0.0);
    let pump = if held < 0.9 {
        0.14 * (held * std::f64::consts::TAU / 0.45).sin()
    } else {
        0.0
    };
    [0.08, 0.13 + pump]
}

/// How far out his hand is to shake (0 at rest, 1 there).
fn shaking(tb: &Table, t: f64) -> f64 {
    if tb.game.end.is_none() {
        return 0.0;
    }
    ease((tb.ended_for(t) - SHAKE) / SHAKE_REACH)
}

/// A game over: the right hand out across the board's middle, on its side, into the other player's.
fn shake(tb: &Table, side: Side, t: f64, r: [f64; 2], s: f64) -> ([f64; 2], f64) {
    let f = shaking(tb, t);
    if f <= 0.0 {
        return (r, 0.0);
    }
    let m = mine(side, meet(tb, t));
    // his fingertips past the middle of the grip, toward the other player
    let tip = [m[0], m[1] - 0.3 * s];
    (lerp(r, tip, f), 0.3 * f)
}

/// The toy's players, each at the end the toy plays (or getting up from it, or sitting back down), and
/// their hands clasped over the board when a game is done and both are there.
pub fn players(tb: &Table, c: &mut Cutter, t: f64) {
    let lay = c.lay;
    let (at, s) = seat(&lay);
    let mut there = 0;
    let shake_f = shaking(tb, t);
    let both = tb.who == [Who::Toy, Who::Toy] && t - tb.seat_t[0] > 0.7 && t - tb.seat_t[1] > 0.7;
    let clasped = both && shake_f >= 0.98;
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
        there += 1;
        let (l, r) = rest(&lay);
        let (hand, lift, left_reaches) = if tb.who[i] == Who::Toy {
            reach(tb, side, &lay, t)
        } else {
            (r, 0.0, false)
        };
        let away = (1.0 - here) * 4.0 * s;
        let (left, right, lifts) = if left_reaches {
            (hand, r, [lift, 0.0])
        } else {
            (l, hand, [0.0, lift])
        };
        let pose = Pose {
            at: [at[0], at[1] + away],
            scale: s,
            tips: [[left[0], left[1] + away], [right[0], right[1] + away]],
            lift: lifts,
            shake: if tb.who[i] == Who::Toy { shake_f } else { 0.0 },
            clasped,
        };
        let up = match side {
            Side::White => 1.0,
            Side::Black => -1.0,
        };
        c.player(&pose, up, 500 + i as u64);
    }
    if clasped && there == 2 {
        c.clasp(meet(tb, t), s);
    }
}

/// Where the winner's `k`th taken cap lies once counted out: the same place, squared into tidy rows.
pub fn counted(lay: &Layout, side: Side, k: usize) -> [f64; 2] {
    lay.pile_at(side, k, true)
}
