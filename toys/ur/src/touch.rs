//! Fingers on the table. On your throw, a finger on your side picks the dice up (they rattle in the hand
//! under it) and letting go throws them the way the finger was moving: a flick throws hard, a tap tosses.
//! On your move, a finger on one of your pieces that may move lifts it, the square it may go to marked; set
//! it down there (or just tap it) and it goes, anywhere else and it slides back. A touch on the toy's side
//! takes that side over; a touch on the toy's clay tag (the seated man at his game) makes it play stronger, round
//! again after the strongest.

use crate::engine::Strength;
use crate::layout::Layout;
use crate::table::{Cue, Phase, Table};

/// A piece in a hand.
#[derive(Clone, Copy, Debug)]
struct Drag {
    finger: u64,
    side: usize,
    id: usize,
    from: u8,
    down: [f64; 2],
    at: f64,
    moved: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Hands {
    drag: Option<Drag>,
    /// The dice hand's last places and times (for the flick's velocity).
    trail: Vec<([f64; 2], f64)>,
    dice_finger: Option<(u64, usize)>,
}

/// How far up a hand holds what it carries, toward the middle (in squares), so the finger doesn't hide it.
const ABOVE: f64 = 0.75;

impl Hands {
    /// Where the dragged piece is going, if one is lifted: (side, target route square).
    pub fn lifted(&self, table: &Table) -> Option<(usize, u8)> {
        let d = self.drag?;
        table.target(d.side, d.from).map(|to| (d.side, to))
    }

    /// Everything let go (the toy paused, the table relaid).
    pub fn clear(&mut self, table: &mut Table) {
        self.drag = None;
        table.dragged = None;
        if let Some((_, side)) = self.dice_finger.take() {
            if matches!(table.phase, Phase::Held { .. }) {
                table.phase = Phase::Throw { since: 0.0 };
                let _ = side;
            }
        }
        self.trail.clear();
    }

    fn up_of(l: &Layout, side: usize) -> [f64; 2] {
        let s = if side == 0 { 1.0 } else { -1.0 };
        [0.0, s * ABOVE * l.s]
    }

    /// Whose a finger is that came down at `q` in `side`'s half: a person's own piece is theirs to lift
    /// wherever it lies (the bridge and the exit are in player 0's half, both entries in player 1's), so
    /// a finger on a piece of the other end's person, and on none of this end's, is that person's.
    fn whose(table: &Table, l: &Layout, side: usize, q: [f64; 2]) -> usize {
        let other = 1 - side.min(1);
        let reach = l.s * 0.5;
        if table.human[other]
            && table.pieces.near(other, q, reach).is_some()
            && table.pieces.near(side, q, reach).is_none()
        {
            other
        } else {
            side
        }
    }

    /// A finger came down at table point `q` in `side`'s half.
    pub fn down(
        &mut self,
        table: &mut Table,
        l: &Layout,
        side: usize,
        id: u64,
        q: [f64; 2],
        t: f64,
    ) {
        let side = Self::whose(table, l, side, q);
        // the toy's token: tapped, it plays that side a step stronger (round again after the strongest)
        if !table.human[side] {
            let k = l.token(side);
            let h = l.token_half();
            let reach = l.s * 0.15;
            // the tag is upright for its end's player, so its sides are the same either way round
            if (q[0] - k[0]).abs() < h[0] + reach && (q[1] - k[1]).abs() < h[1] + reach {
                let next = (table.strength[side].index() + 1) % Strength::ALL.len();
                table.strength[side] = Strength::from_index(next);
                table.cues.push(Cue::Lift);
                return;
            }
        }
        table.take(side);
        if !table.may(side) {
            return;
        }
        match table.phase {
            Phase::Throw { .. } if self.dice_finger.is_none() => {
                table.phase = Phase::Held { finger: id };
                self.dice_finger = Some((id, side));
                self.trail.clear();
                self.trail.push((q, t));
                let up = Self::up_of(l, side);
                table.dice.hold([q[0] + up[0], q[1] + up[1]], l.s * 0.6, t);
                table.cues.push(Cue::Rattle);
            }
            Phase::Read { .. } if self.drag.is_none() => {
                let reach = l.s * 0.7;
                let Some(mut pid) = table.pieces.near(side, q, reach) else {
                    return;
                };
                let mut from = table.pieces.p[side][pid].sq;
                if from == 0 {
                    // from the waiting stack: the top one
                    pid = table.pieces.on(side, 0).unwrap_or(pid);
                    from = 0;
                }
                if table.target(side, from).is_none() {
                    table.cues.push(Cue::Back);
                    return;
                }
                self.drag = Some(Drag {
                    finger: id,
                    side,
                    id: pid,
                    from,
                    down: q,
                    at: t,
                    moved: false,
                });
                table.dragged = Some((side, pid));
                table.pieces.p[side][pid].lift = l.s * 0.5;
                table.cues.push(Cue::Lift);
            }
            _ => {}
        }
    }

    pub fn moved(&mut self, table: &mut Table, l: &Layout, id: u64, q: [f64; 2], t: f64) {
        if let Some((f, side)) = self.dice_finger {
            if f == id && matches!(table.phase, Phase::Held { .. }) {
                self.trail.push((q, t));
                if self.trail.len() > 12 {
                    self.trail.remove(0);
                }
                let up = Self::up_of(l, side);
                table.dice.hold([q[0] + up[0], q[1] + up[1]], l.s * 0.6, t);
                let g = l.dice_ground(side);
                for d in table.dice.d.iter_mut() {
                    d.at[0] = d.at[0].clamp(g[0], g[2]);
                    d.at[1] = d.at[1].clamp(g[1], g[3]);
                }
            }
        }
        if let Some(d) = self.drag.as_mut().filter(|d| d.finger == id) {
            if (q[0] - d.down[0]).hypot(q[1] - d.down[1]) > l.s * 0.25 {
                d.moved = true;
            }
            if d.moved {
                let up = Self::up_of(l, d.side);
                let pc = &mut table.pieces.p[d.side][d.id];
                pc.at = [q[0] + up[0], q[1] + up[1]];
                pc.lift = l.s * 0.5;
            }
        }
    }

    pub fn up(
        &mut self,
        table: &mut Table,
        l: &Layout,
        id: u64,
        q: [f64; 2],
        t: f64,
        cancel: bool,
    ) {
        if let Some((f, _)) = self.dice_finger {
            if f == id {
                self.dice_finger = None;
                if matches!(table.phase, Phase::Held { .. }) {
                    if cancel {
                        table.phase = Phase::Throw { since: t };
                    } else {
                        self.trail.push((q, t));
                        let mut v = self.velocity(t);
                        if v[0].hypot(v[1]) < 300.0 {
                            // a tap or a let-go: a gentle toss toward the middle of the table
                            let toward = if table.turn() == 0 { 1.0 } else { -1.0 };
                            v = [0.0, 420.0 * toward];
                        }
                        table.throw(l, v);
                    }
                }
                self.trail.clear();
            }
        }
        if let Some(d) = self.drag.filter(|d| d.finger == id) {
            self.drag = None;
            table.dragged = None;
            let tap = !d.moved && t - d.at < 0.45;
            let Some(to) = table.target(d.side, d.from) else {
                return;
            };
            let dest = table.pieces.dest(l, d.side, to);
            let at = table.pieces.p[d.side][d.id].at;
            let near = (at[0] - dest[0]).hypot(at[1] - dest[1]) < l.s * 0.8;
            if !cancel && (tap || near) {
                table.play(l, d.from, !tap);
            } else {
                table.cues.push(Cue::Back);
            }
        }
    }

    /// The hand's velocity over its last tenth of a second (table points a second).
    fn velocity(&self, t: f64) -> [f64; 2] {
        let recent: Vec<&([f64; 2], f64)> =
            self.trail.iter().filter(|(_, s)| t - s < 0.1).collect();
        if recent.len() < 2 {
            return [0.0, 0.0];
        }
        let (a, b) = (recent[0], recent[recent.len() - 1]);
        let dt = (b.1 - a.1).max(1.0 / 120.0);
        let v = [(b.0[0] - a.0[0]) / dt, (b.0[1] - a.0[1]) / dt];
        if v[0].is_finite() && v[1].is_finite() {
            v
        } else {
            [0.0, 0.0]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Rules;
    use toy_kit::seats::Edge;

    #[test]
    fn a_persons_piece_is_theirs_in_either_half() {
        let l = Layout::new([390.0, 844.0], Edge::Bottom);
        let mut tb = Table::new(&l, Rules::default(), 3);
        // player 1's piece on their last square, in player 0's half (the exit is at player 0's end)
        tb.pieces.place(1, 0, 14);
        tb.pieces.snap(&l);
        let q = l.square(1, 14);
        assert_eq!(l.half(q), 0);
        // the toy plays player 1: a finger there is player 0's (and takes nothing of the toy's)
        assert_eq!(Hands::whose(&tb, &l, 0, q), 0);
        // a person plays player 1: it is theirs
        tb.human = [true, true];
        assert_eq!(Hands::whose(&tb, &l, 0, q), 1);
        // and a finger on one of player 0's own pieces stays theirs
        let own = l.waiting(0, 0);
        assert_eq!(Hands::whose(&tb, &l, 0, own), 0);
        // empty table: the half it came down in
        assert_eq!(Hands::whose(&tb, &l, 1, l.mid), 1);
    }
}
