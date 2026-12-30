//! Playing for keeps: the loser's top carried to the winner, the heap of tops each player has won by their
//! hand, and, the match won, paper thrown and the winner's whole haul raised on the bare canvas.

use crate::cut::{ellipse, hash, Look, Stand};
use crate::figures::{self, upright, TopLook};
use crate::game::Outcome;
use crate::physics::Kind;
use crate::scene::{tone, Shot};
use crate::table::Table;

/// The match's winner, once the last round's top has been carried in and their haul is being set out
/// (the canvas is cleared then: the winner has picked up their own top).
pub fn gathered(t: &Table) -> Option<usize> {
    let (w, at) = t.champion?;
    (t.clock >= set_out_from(t, at)).then_some(w)
}

/// When the haul starts to be set out: after the last round's top has been carried in.
fn set_out_from(t: &Table, at: f64) -> f64 {
    at.max(t.ended.unwrap_or(at) + 1.9)
}

/// A kept top's radius (px) on the stand.
fn kept_r(shot: &Shot, kind: Kind) -> f32 {
    kind.shape().radius as f32 * shot.k() * 0.85
}

/// Where the `k`th top won by `seat` lies in its heap (stand px), and the way it is tipped: heaped by the
/// player's hand on its far side, each new one on the others (a sunflower's spiral, so they overlap as a
/// heap does).
fn heap_spot(shot: &Shot, seat: usize, k: usize) -> ([f32; 2], [f32; 2]) {
    let p = &shot.table.places[seat];
    let c = shot.pt([
        p.hand[0] - p.right[0] * 70.0 - p.up[0] * 6.0,
        p.hand[1] - p.right[1] * 70.0 - p.up[1] * 6.0,
    ]);
    let r = kept_r(shot, Kind::Chudaka);
    let a = k as f32 * 2.4 + seat as f32;
    let d = r * 0.8 * (k as f32).sqrt();
    let at = [c[0] + a.cos() * d, c[1] + a.sin() * d];
    let tilt = hash(k as f32, 31.0 + seat as f32) * std::f32::consts::TAU;
    (at, [tilt.cos(), tilt.sin()])
}

/// Where the `k`th of `n` tops won by the match's winner is raised: on the bare canvas, in a ring round its
/// middle (a second ring inside past ten), every one face up and the right way round for them, to be
/// counted from either side of the tub.
fn haul_spot(shot: &Shot, seat: usize, k: usize, n: usize) -> [f32; 2] {
    let t = shot.table;
    let p = &t.places[seat];
    const OUTER: usize = 10;
    let (j, m, out) = if k < OUTER {
        let m = n.min(OUTER);
        (k, m, (0.12 * m as f64).min(0.66))
    } else {
        (k - OUTER, n - OUTER, 0.3)
    };
    // the ring turned so it sits square to the winner, its first top nearest them
    let base = (-p.up[1]).atan2(-p.up[0]);
    let a = base + std::f64::consts::TAU * (j as f64 - (m as f64 - 1.0) * 0.5) / m.max(1) as f64;
    let d = t.rim * out;
    shot.pt([t.centre[0] + a.cos() * d, t.centre[1] + a.sin() * d])
}

/// The match won: a handful of cut paper thrown over the tub (kami-fubuki), each scrap fluttering down,
/// turning over as it falls, its shadow closing in under it, then lying where it landed.
fn scraps(shot: &Shot, s: &mut Stand, from: f64) {
    let t = shot.table;
    let k = shot.ppp;
    for i in 0..36 {
        let h = |b: f32| hash(i as f32, b);
        let u = ((t.clock - from - 0.15 - 1.4 * h(1.0) as f64) / 1.2) as f32;
        if u < 0.0 {
            continue;
        }
        let u = u.min(1.0);
        let high = 1.0 - u * u;
        let a = h(2.0) * std::f32::consts::TAU;
        let d = (h(3.0).sqrt() * 1.25) as f64 * t.rim;
        let land = shot.pt([
            t.centre[0] + a.cos() as f64 * d,
            t.centre[1] + a.sin() as f64 * d,
        ]);
        let flutter = (u * 9.0 + h(4.0) * 6.0) * (1.0 - u * 0.4);
        let sway = high * 14.0 * k;
        let at = [
            land[0] + sway * flutter.sin(),
            land[1] + sway * (flutter * 0.7).cos(),
        ];
        let turn = h(5.0) * 6.0 + high * flutter * 0.6;
        // turning over as it falls: seen edge-on, then face-on
        let show = if u < 1.0 {
            0.2 + 0.8 * (flutter * 1.3).cos().abs()
        } else {
            0.55 + 0.45 * h(6.0)
        };
        let (w, l) = ((3.0 + 1.5 * h(7.0)) * k, (4.5 + 2.0 * h(8.0)) * k * show);
        let (sn, cs) = turn.sin_cos();
        let quad = |o: [f32; 2]| -> Vec<[f32; 2]> {
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .iter()
                .map(|&(x, y)| {
                    let (x, y) = (x * w, y * l);
                    [o[0] + x * cs - y * sn, o[1] + x * sn + y * cs]
                })
                .collect()
        };
        let off = 1.0 + 7.0 * high;
        let shadow = quad([at[0] + s.shadow[0] * off, at[1] + s.shadow[1] * off]);
        s.flat(&shadow, at, 0.0, Look::plain(0.0, 300.0 + i as f32), 0.25);
        let tone = [0.93, 0.16, 0.6][i % 3];
        s.convex(&quad(at), Look::plain(tone, 310.0 + i as f32), false);
    }
}

/// The tops being carried to the winner's heap, how far along (0..1), or None.
fn carrying(shot: &Shot) -> Option<(usize, f32)> {
    let t = shot.table;
    if !t.keeps {
        return None;
    }
    let (Some(Outcome::Won(w)), Some(end)) = (t.round.outcome, t.ended) else {
        return None;
    };
    let u = ((t.clock - end - 0.8) / 1.0) as f32;
    (u < 1.0).then_some((w, u.max(0.0)))
}

/// Whether the canvas's top `i` is being carried to the winner (and is drawn there, not where it lay).
pub fn taken(shot: &Shot, i: usize) -> bool {
    let t = shot.table;
    match (carrying(shot), t.round.canvas.tops.get(i)) {
        (Some((w, _)), Some(top)) => top.owner != w,
        (None, Some(top)) => {
            // carried already: in the heap now
            t.keeps && matches!(t.round.outcome, Some(Outcome::Won(w)) if w != top.owner)
        }
        _ => false,
    }
}

/// A kept top, tipped as it lies in a heap (or face up, `flat`), its character the right way round for
/// the player who keeps it.
#[allow(clippy::too_many_arguments)] // where, how big, what, whose, for whom, how tipped and how high
fn kept(
    shot: &Shot,
    s: &mut Stand,
    at: [f32; 2],
    r: f32,
    kind: Kind,
    owner: usize,
    keeper: usize,
    tilt: Option<[f32; 2]>,
    lift: f32,
) {
    let up = shot.table.places.get(keeper).map_or([0.0, -1.0], |p| p.up);
    let look = TopLook {
        at,
        r,
        kind,
        tone: tone::TOPS[owner % 4],
        spin: 0.0,
        turn: upright(up) + 0.12 * (hash(owner as f32, r) - 0.5),
        lean: tilt.unwrap_or([0.0, 0.0]),
        seed: 140.0 + owner as f32,
        lift,
        seat: owner,
    };
    match tilt {
        Some(_) => figures::tipped(shot, s, look),
        None => figures::top(shot, s, look),
    }
}

/// The losers' tops on their way to the winner's heap.
pub fn carried(shot: &Shot, s: &mut Stand) {
    let t = shot.table;
    let Some((w, u)) = carrying(shot) else {
        return;
    };
    let have = t.game.taken.get(w).map_or(0, |v| v.len());
    let losers = t
        .round
        .canvas
        .tops
        .iter()
        .filter(|top| top.owner != w)
        .count();
    let tops = t.round.canvas.tops.iter().filter(|top| top.owner != w);
    for (j, top) in tops.enumerate() {
        let from = shot.px(top.pos);
        let (to, tilt) = heap_spot(shot, w, have.saturating_sub(losers) + j);
        let e = u * u * (3.0 - 2.0 * u);
        let at = [
            from[0] + (to[0] - from[0]) * e,
            from[1] + (to[1] - from[1]) * e,
        ];
        let lift = 4.0 * e * (1.0 - e);
        let r = kept_r(shot, top.kind);
        kept(shot, s, at, r, top.kind, top.owner, w, Some(tilt), lift);
    }
}

/// Each player's rounds won, as marks along their edge (a brush dot won, a ring to come), and the tops
/// they have won heaped by their hand; the match won, cut paper thrown and the winner's whole haul raised
/// on the bare canvas.
pub fn piles(shot: &Shot, s: &mut Stand) {
    let t = shot.table;
    if let (Some(_), Some((_, at))) = (gathered(t), t.champion) {
        scraps(shot, s, set_out_from(t, at));
    }
    let scores = t.scores();
    let k = shot.ppp;
    for (seat, sc) in scores.iter().enumerate().take(t.seats.len()) {
        let marks =
            toy_kit::rounds::tally(t.seats.seat(seat), *sc, t.m.rules().first_to, 22.0, 26.0);
        for (j, m) in marks.iter().enumerate() {
            let c = shot.pt(m.at);
            if m.won {
                let dot = ellipse(c, [7.5 * k, 7.0 * k], 12, j as f32);
                s.convex(&dot, Look::plain(0.06, 160.0 + j as f32), false);
            } else {
                figures::mark_ring(s, c, 7.0 * k, 1.1 * k, 170.0 + j as f32);
            }
        }
        heap(shot, s, seat);
    }
}

/// One player's tops won: heaped by their hand, or, theirs the match, raised on the canvas.
fn heap(shot: &Shot, s: &mut Stand, seat: usize) {
    let t = shot.table;
    let won = t.game.taken.get(seat).map_or(0, |v| v.len());
    let moving = match carrying(shot) {
        Some((w, _)) if w == seat => t.round.throws.len().saturating_sub(1),
        _ => 0,
    };
    let ending = t
        .champion
        .filter(|c| c.0 == seat)
        .map(|(_, at)| set_out_from(t, at));
    for j in 0..won.saturating_sub(moving).min(16) {
        let (owner, kind) = t.game.taken[seat][j];
        let r = kept_r(shot, kind);
        let (at, tilt) = heap_spot(shot, seat, j);
        match ending {
            Some(from) if t.clock >= from => {
                // one after another, lifted out of the heap and set down in the row
                let u = (((t.clock - from - 0.12 * j as f64) / 0.6) as f32).clamp(0.0, 1.0);
                let e = u * u * (3.0 - 2.0 * u);
                let to = haul_spot(shot, seat, j, won.min(16));
                let p = [at[0] + (to[0] - at[0]) * e, at[1] + (to[1] - at[1]) * e];
                // lifted high on the way, and held up a little off the sheet once there, breathing
                let bob = 0.04 * ((t.clock * 2.2) as f32 + j as f32 * 0.9).sin();
                let lift = 1.6 * e * (1.0 - e) + (0.42 + bob) * e;
                // raised bigger, as many as the ring has room for
                let grow = match won {
                    0..=5 => 0.4,
                    6..=8 => 0.05,
                    _ => -0.25,
                };
                let r = r * (1.0 + grow * e);
                let tilt = (e < 0.5).then_some(tilt);
                kept(shot, s, p, r, kind, owner, seat, tilt, lift);
            }
            _ => kept(shot, s, at, r, kind, owner, seat, Some(tilt), 0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::gathered;
    use crate::table::Table;

    #[test]
    fn the_haul_is_set_out_only_once_the_last_top_is_carried_in() {
        let mut t = Table::new([393.0, 852.0], 7);
        assert_eq!(gathered(&t), None);
        t.ended = Some(10.0);
        t.champion = Some((1, 10.0));
        t.clock = 11.0;
        assert_eq!(gathered(&t), None, "still carrying the last top");
        t.clock = 12.0;
        assert_eq!(gathered(&t), Some(1));
    }
}
