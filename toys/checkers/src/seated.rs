//! Who sits at each end of the table, and whose turn it is: a small lamp hangs over each seat, lit over the
//! side to move (and the mover's hands raised off the table), and at a game's end the winner's stays lit and
//! the loser's goes out. The toy's player sits at each end the toy plays and never leaves his chair: his
//! hands stay at his edge of the board. He taps the board's frame with the hand on his cap's side, pointing
//! at the cap, and it slides itself where he points, so no arm or body ever covers a cap. A person taking
//! his side sends him off. A game over, once the winner's caps are counted out beside him, the loser holds
//! out his hand at his edge.

use crate::figure::{self, Pose};
use crate::game::board::Side;
use crate::game::End;
use crate::layout::Layout;
use crate::print::Cutter;
use crate::table::{Table, Who, REACH};

/// How far out his fingertips come (squares from the board's middle): onto the frame at his edge, never
/// over a square.
pub const EDGE: f64 = 4.14;
/// How high the mover's hands are raised off the table while it is his turn.
const RAISED: f64 = 0.45;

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
    let f = ease((t - tb.turn_began()) / 0.3) as f32;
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

/// Where his fingertips go to point at a cap at `p` (his frame): on the frame at his edge, on the line from
/// that hand's shoulder to the cap.
fn pointing(lay: &Layout, p: [f64; 2], side: f64) -> [f64; 2] {
    let (at, s) = seat(lay);
    let sh = figure::shoulder(at, s, side);
    let d = [p[0] - sh[0], p[1] - sh[1]];
    let k = if d[1] < -1e-6 {
        ((EDGE - sh[1]) / d[1]).clamp(0.0, 1.0)
    } else {
        0.0
    };
    [(sh[0] + d[0] * k).clamp(-3.9, 3.9), EDGE]
}

/// A hand held up over the table's edge before him (`hand` -1 left, +1 right), on his turn.
fn hover(lay: &Layout, r: [f64; 2], hand: f64) -> [f64; 2] {
    let s = seat(lay).1;
    [hand * 1.4 * s, (r[1] - 0.7 * s).max(EDGE + 0.1)]
}

/// The side whose turn it is now (while its move is shown too), none once the game is over.
fn mover(tb: &Table) -> Option<Side> {
    if tb.game.end.is_some() {
        return None;
    }
    Some(
        tb.showing
            .as_ref()
            .map(|s| s.side)
            .unwrap_or(tb.game.pos.to_move),
    )
}

/// How far his hands are raised (0 resting, 1 up): up through his turn, back down as it passes.
fn raised(tb: &Table, side: Side, t: f64) -> f64 {
    let f = ease((t - tb.turn_began()) / 0.3);
    if mover(tb) == Some(side) {
        f
    } else if tb.game.end.is_none() && !tb.game.played.is_empty() && tb.game.pos.to_move != side {
        1.0 - f
    } else {
        0.0
    }
}

/// Where his pointing hand is and how high: raised while he thinks, going to the frame toward the cap he
/// chose, tapping it on its way and pointing it there, then back; at a game's end, offered if he lost.
/// Also which hand (true: the left) and whether it points.
fn reach(tb: &Table, side: Side, lay: &Layout, t: f64) -> ([f64; 2], f64, bool, bool) {
    let (l, r) = rest(lay);
    // the hand on the side of the cap he moves (or moved, or will)
    let cap = tb
        .showing
        .as_ref()
        .filter(|sh| sh.side == side)
        .map(|sh| sh.mv)
        .or(tb.pending)
        .or(tb.game.played.last().copied());
    // (at a game's end, the right hand, to offer it)
    let left = tb.game.end.is_none()
        && cap.is_some_and(|m| mine(side, Layout::square_b(m.from()))[0] < 0.0);
    let r = if left { l } else { r };
    let (hand, lift, point) = reach_with(tb, side, lay, t, r, if left { -1.0 } else { 1.0 });
    (hand, lift, left, point)
}

fn reach_with(
    tb: &Table,
    side: Side,
    lay: &Layout,
    t: f64,
    r: [f64; 2],
    hand: f64,
) -> ([f64; 2], f64, bool) {
    let point = |p: [f64; 2]| pointing(lay, mine(side, p), hand);
    let up = hover(lay, r, hand);
    if let Some(sh) = tb.showing.as_ref().filter(|sh| sh.side == side) {
        let p = if t >= sh.landed() {
            Layout::square_b(sh.mv.to())
        } else {
            sh.cap_at(t).0
        };
        // the tap that sends it: down on the frame, then lifted a little, pointing it on its way
        let tap = ease((t - sh.t0) / 0.18);
        return (point(p), 0.1 + 0.3 * tap, true);
    }
    if tb.game.end.is_some() {
        let (p, lift) = conceding(tb, side, lay, t, r);
        return (p, lift, false);
    }
    if tb.game.pos.to_move == side {
        let f = ease((t - tb.turn_began()) / 0.3);
        if let Some(m) = tb.pending {
            let g = ease((t - tb.pending_t) / REACH);
            let at = point(Layout::square_b(m.from()));
            return (lerp(up, at, g), RAISED * (1.0 - g) + 0.1 * g, g > 0.3);
        }
        return (lerp(r, up, f), RAISED * f, false);
    }
    // his move just done: the hand comes back from the frame where it pointed
    if let Some(m) = tb.game.played.last() {
        let f = ease((t - tb.turn_began()) / 0.3);
        if f < 1.0 {
            let from = point(Layout::square_b(m.to()));
            return (lerp(from, r, f), 0.4 * (1.0 - f), f < 0.6);
        }
    }
    (r, 0.0, false)
}

/// Seconds after a game's end that the loser holds out his hand (once the winner's caps are counted out),
/// and how long it takes.
pub const CONCEDE: f64 = 2.7;
const CONCEDE_REACH: f64 = 0.6;

/// Whether `side` lost the game (a draw: both offer).
fn lost(tb: &Table, side: Side) -> bool {
    match tb.game.end {
        Some(End::Won(w)) => w != side,
        Some(End::Drawn(_)) => true,
        None => false,
    }
}

/// How far out the loser's hand is (0 at rest, 1 held out).
fn offering(tb: &Table, side: Side, t: f64) -> f64 {
    if !lost(tb, side) {
        return 0.0;
    }
    ease((tb.ended_for(t) - CONCEDE) / CONCEDE_REACH)
}

/// A game over: the loser's right hand held out on its side at his edge, toward the winner.
fn conceding(tb: &Table, side: Side, lay: &Layout, t: f64, r: [f64; 2]) -> ([f64; 2], f64) {
    let f = offering(tb, side, t);
    if f <= 0.0 {
        return (r, 0.0);
    }
    let s = seat(lay).1;
    let out = [0.6 * s, EDGE + 0.05];
    (lerp(r, out, f), 0.5 * f)
}

/// The toy's players' poses, each at the end the toy plays (or getting up from it, or sitting back down),
/// with each one's way up (+1 White's, -1 Black's) and side.
pub fn poses(tb: &Table, lay: &Layout, t: f64) -> Vec<(Pose, f64, Side)> {
    let (at, s) = seat(lay);
    let mut out = Vec::new();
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
        let (l, r) = rest(lay);
        let toy = tb.who[i] == Who::Toy;
        let (hand, lift, left_reaches, points) = if toy {
            reach(tb, side, lay, t)
        } else {
            (r, 0.0, false, false)
        };
        // the other hand: raised on his turn too
        let up = if toy { raised(tb, side, t) } else { 0.0 };
        let (other, sign) = if left_reaches { (r, 1.0) } else { (l, -1.0) };
        let other = lerp(other, hover(lay, other, sign), up);
        let away = (1.0 - here) * 4.0 * s;
        let (left, right, lifts) = if left_reaches {
            (hand, other, [lift, RAISED * up])
        } else {
            (other, hand, [RAISED * up, lift])
        };
        let pose = Pose {
            at: [at[0], at[1] + away],
            scale: s,
            tips: [[left[0], left[1] + away], [right[0], right[1] + away]],
            lift: lifts,
            point: [left_reaches && points, !left_reaches && points],
            offer: if toy { offering(tb, side, t) } else { 0.0 },
        };
        let up = match side {
            Side::White => 1.0,
            Side::Black => -1.0,
        };
        out.push((pose, up, side));
    }
    out
}

/// The toy's players, cut.
pub fn players(tb: &Table, c: &mut Cutter, t: f64) {
    let lay = c.lay;
    for (pose, up, side) in poses(tb, &lay, t) {
        c.player(&pose, up, 500 + side.index() as u64);
    }
}

/// Where each side's lamp hangs (the board's frame): over its seat, beside the player's head on his right,
/// over his shoulder (clear of his bottles, his pile and the sheet's corners).
pub fn lamp_at(lay: &Layout, side: Side) -> [f64; 2] {
    let (at, s) = seat(lay);
    let p = [2.0 * s, at[1] + 1.15 * s];
    mine(side, p)
}

/// The two lamps, each lit as `lights` says.
pub fn lamps(tb: &Table, c: &mut Cutter, t: f64) {
    let lay = c.lay;
    let lit = lights(tb, t);
    for (side, up, lit) in [(Side::White, 1.0, lit[0]), (Side::Black, -1.0, lit[1])] {
        c.lamp(
            lamp_at(&lay, side),
            up,
            lit as f64,
            60 + side.index() as u64,
        );
    }
}

/// Where the winner's `k`th taken cap lies once counted out: the same place, squared into tidy rows.
pub fn counted(lay: &Layout, side: Side, k: usize) -> [f64; 2] {
    lay.pile_at(side, k, true)
}
