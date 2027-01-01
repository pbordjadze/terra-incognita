//! The table's time: whose turn, how long the toy's players think, a tile sliding to its place, the hand
//! counted, the tiles mixed again for the next. The rules are `game.rs`'s; the places are `layout.rs`'s.
//!
//! Each seat is the toy's or a person's. The toy plays its seats briskly (half a second or so). A person's
//! turn waits for them; the tiles that go lift after a few seconds, and if nothing comes the table plays
//! for them, the lightest tile that goes (a careless move, as a friend leaning over would make it), sooner
//! each time it has had to: a street table doesn't wait for ever. A person who can't go knocks; if they
//! don't, the table knocks for them.

use crate::bot;
use crate::game::{Game, Move, Result, Rng, Variant, SEATS};
use crate::layout::{Place, Table};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sit {
    Toy,
    Person,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    /// the tiles being mixed face down and drawn
    Mixing { left: f64 },
    /// the seat whose turn it is, so long on it
    Turn { for_s: f64 },
    /// a tile on its way to its place (the move made)
    Slide { left: f64 },
    /// the hand over, every hand shown
    Count { left: f64 },
    /// the game won by a side
    Over { for_s: f64 },
}

/// What happened, for the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Mix,
    /// a tile laid: by whom, its pips, whether it was a double
    Clack {
        seat: usize,
        pips: u32,
        double: bool,
    },
    /// the last tile, slammed down
    Slam {
        seat: usize,
    },
    Knock {
        seat: usize,
    },
    Draw {
        seat: usize,
    },
    /// a hand's points chalked up for a side
    Chalk {
        side: usize,
        points: u32,
    },
    /// the hand came out so (and the side that scored, if any)
    Hand {
        result: Result,
        scored: Option<(usize, u32)>,
    },
    Won {
        side: usize,
        seat: usize,
    },
    Turn {
        seat: usize,
    },
}

/// The last tile laid, sliding from where it came.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slid {
    pub from: [f64; 2],
    pub axis: [f64; 2],
    pub seat: usize,
}

/// Seconds a slide takes.
pub const SLIDE: f64 = 0.22;
const MIX: f64 = 1.3;
const COUNT: f64 = 2.4;
/// A person's turn: the tiles that go lift after this long...
pub const HINT: f64 = 3.0;
/// ...and the table plays for them after these (once, twice, then every time it has had to).
const HELP: [f64; 3] = [6.0, 2.0, 0.8];
/// A person who can't go knocks, or the table knocks for them after this long.
const KNOCK: f64 = 1.6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Play {
    pub game: Game,
    pub sit: [Sit; SEATS],
    pub phase: Phase,
    pub slid: Option<Slid>,
    /// turns in a row the table has played for each person
    pub helped: [u8; SEATS],
    pub rng: Rng,
    /// how long the toy thinks this turn
    think: f64,
    /// the last hand's result, shown while it is counted
    pub shown: Option<Result>,
    #[serde(skip)]
    pub events: Vec<Ev>,
}

impl Play {
    pub fn new(variant: Variant, seed: u64) -> Play {
        let mut p = Play {
            game: Game::new(variant, seed),
            sit: [Sit::Toy; SEATS],
            phase: Phase::Mixing { left: MIX },
            slid: None,
            helped: [0; SEATS],
            rng: Rng(seed ^ 0x5EED),
            think: 0.5,
            shown: None,
            events: Vec::new(),
        };
        p.events.push(Ev::Mix);
        p
    }

    /// A new game at the same table (people keep their seats).
    pub fn restart(&mut self, variant: Variant, salt: u64) {
        self.game.rng.0 ^= salt;
        self.rng.0 ^= salt.rotate_left(17);
        self.game.restart(variant);
        self.phase = Phase::Mixing { left: MIX };
        self.slid = None;
        self.shown = None;
        self.helped = [0; SEATS];
        self.events.push(Ev::Mix);
    }

    pub fn people(&self) -> usize {
        self.sit.iter().filter(|s| **s == Sit::Person).count()
    }

    pub fn turn(&self) -> usize {
        self.game.hand.turn
    }

    /// Whether it is a person's turn to choose a tile now.
    pub fn persons_turn(&self) -> Option<usize> {
        let s = self.turn();
        (matches!(self.phase, Phase::Turn { .. }) && self.sit[s] == Sit::Person).then_some(s)
    }

    /// How long the turn has gone on.
    pub fn turn_for(&self) -> f64 {
        match self.phase {
            Phase::Turn { for_s } => for_s,
            _ => 0.0,
        }
    }

    /// A person's move (refused unless it is their turn and the rules allow it). `from`: where the tile
    /// was let go.
    pub fn person(&mut self, seat: usize, m: Move, from: Option<Place>, t: &Table) -> bool {
        if self.persons_turn() != Some(seat) {
            return false;
        }
        let ok = self.apply(m, from, t);
        if ok && matches!(m, Move::Play(..)) {
            // (a person who plays again is waited for longer again, a step at a time)
            self.helped[seat] = self.helped[seat].saturating_sub(1);
        }
        ok
    }

    /// The seat whose turn it is makes `m`.
    fn apply(&mut self, m: Move, from: Option<Place>, t: &Table) -> bool {
        let s = self.turn();
        let at = match m {
            Move::Play(tile, _) => self.game.hand.hands[s].iter().position(|&x| x == tile),
            _ => None,
        };
        let n = self.game.hand.hands[s].len();
        if !self.game.hand.play(m) {
            return false;
        }
        match m {
            Move::Play(tile, _) => {
                let p = from.unwrap_or_else(|| t.in_hand(s, at.unwrap_or(0), n, 0.0));
                self.slid = Some(Slid {
                    from: p.c,
                    axis: p.axis,
                    seat: s,
                });
                if self.game.hand.over() {
                    self.events.push(Ev::Slam { seat: s });
                } else {
                    self.events.push(Ev::Clack {
                        seat: s,
                        pips: tile.pips(),
                        double: tile.double(),
                    });
                }
                self.phase = Phase::Slide { left: SLIDE };
            }
            Move::Draw => {
                self.events.push(Ev::Draw { seat: s });
                self.phase = Phase::Slide { left: SLIDE * 0.8 };
            }
            Move::Pass => {
                self.events.push(Ev::Knock { seat: s });
                self.phase = Phase::Slide { left: SLIDE * 0.6 };
            }
        }
        true
    }

    fn next_turn(&mut self) {
        if self.game.hand.over() {
            let r = self.game.hand.result.unwrap_or(Result::Tied);
            self.shown = Some(r);
            self.phase = Phase::Count { left: COUNT };
            return;
        }
        let s = self.turn();
        self.phase = Phase::Turn { for_s: 0.0 };
        let moves = self.game.hand.moves().len();
        self.think = if moves <= 1 {
            0.2 + 0.15 * self.rng.unit()
        } else {
            0.3 + 0.3 * self.rng.unit()
        };
        self.events.push(Ev::Turn { seat: s });
    }

    /// How well the toy plays seat `s`: well beside a person, a little less well against one, worse still
    /// when its side is far ahead, so a beginner wins some.
    fn skill(&self, s: usize) -> f64 {
        let v = self.game.variant;
        let people_against = (0..SEATS)
            .filter(|&o| self.sit[o] == Sit::Person && !v.partners(o, s))
            .count();
        if people_against == 0 {
            return 0.9;
        }
        // against a person: a fair game, a kind one when far ahead
        let mine = self.game.scores.get(v.side(s)).copied().unwrap_or(0);
        let best_other = (0..v.sides())
            .filter(|&x| x != v.side(s))
            .map(|x| self.game.scores[x])
            .max()
            .unwrap_or(0);
        if mine >= best_other + 40 {
            0.25
        } else {
            0.55
        }
    }

    /// The table's clock moves on `dt` seconds.
    pub fn update(&mut self, dt: f64, t: &Table) {
        let dt = dt.clamp(0.0, 0.25);
        match self.phase {
            Phase::Mixing { left } => {
                if left - dt <= 0.0 {
                    self.shown = None;
                    self.next_turn();
                } else {
                    self.phase = Phase::Mixing { left: left - dt };
                }
            }
            Phase::Slide { left } => {
                if left - dt <= 0.0 {
                    self.next_turn();
                } else {
                    self.phase = Phase::Slide { left: left - dt };
                }
            }
            Phase::Turn { for_s } => {
                let for_s = for_s + dt;
                self.phase = Phase::Turn { for_s };
                self.turn_on(for_s, t);
            }
            Phase::Count { left } => {
                if left - dt <= 0.0 {
                    self.settle();
                } else {
                    self.phase = Phase::Count { left: left - dt };
                }
            }
            Phase::Over { for_s } => self.phase = Phase::Over { for_s: for_s + dt },
        }
    }

    fn turn_on(&mut self, for_s: f64, t: &Table) {
        let s = self.turn();
        let h = &self.game.hand;
        if self.sit[s] == Sit::Toy {
            if for_s >= self.think {
                let (a, b) = (self.rng.unit(), self.rng.unit());
                let m = bot::choose(&h.view(s), self.skill(s), a, b);
                self.apply(m, None, t);
            }
            return;
        }
        if !h.can_go() {
            if for_s >= KNOCK {
                let m = h.moves()[0];
                self.apply(m, None, t);
            }
            return;
        }
        let wait = HELP[(self.helped[s] as usize).min(HELP.len() - 1)];
        if for_s >= wait {
            // the lightest tile that goes
            let m = h
                .moves()
                .into_iter()
                .filter(|m| matches!(m, Move::Play(..)))
                .min_by_key(|m| match m {
                    Move::Play(t, _) => t.pips(),
                    _ => 99,
                });
            if let Some(m) = m {
                self.helped[s] = self.helped[s].saturating_add(1);
                self.apply(m, None, t);
            }
        }
    }

    /// The counted hand's points go up; the game is won, or the next hand is mixed.
    fn settle(&mut self) {
        let result = self.game.hand.result.unwrap_or(Result::Tied);
        let scored = self.game.settle();
        if let Some((side, points)) = scored {
            self.events.push(Ev::Chalk { side, points });
        }
        self.events.push(Ev::Hand { result, scored });
        if let Some(side) = self.game.won() {
            let seat = result.winner().unwrap_or(side);
            self.events.push(Ev::Won { side, seat });
            self.phase = Phase::Over { for_s: 0.0 };
            return;
        }
        self.game.next_hand();
        self.phase = Phase::Mixing { left: MIX };
        self.slid = None;
        self.events.push(Ev::Mix);
    }

    /// How far the last tile has slid (0 to 1; 1 when none is sliding).
    pub fn slide(&self) -> f64 {
        match self.phase {
            Phase::Slide { left } if self.slid.is_some() => (1.0 - left / SLIDE).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// How far through the mixing (0 to 1), when the tiles are being mixed.
    pub fn mixing(&self) -> Option<f64> {
        match self.phase {
            Phase::Mixing { left } => Some((1.0 - left / MIX).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    /// How far through the counting (0 to 1).
    pub fn counting(&self) -> Option<f64> {
        match self.phase {
            Phase::Count { left } => Some((1.0 - left / COUNT).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    pub fn take_events(&mut self) -> Vec<Ev> {
        std::mem::take(&mut self.events)
    }

    /// A save given back is whole: four hands, a line that follows the rules, numbers in range.
    pub fn whole(&self) -> bool {
        let h = &self.game.hand;
        let v = self.game.variant;
        let ok_tile = |t: &crate::game::Tile| t.0 <= t.1 && t.1 <= v.top;
        let all = h.hands.iter().flatten().chain(&h.sleeping);
        let count =
            h.hands.iter().map(|x| x.len()).sum::<usize>() + h.sleeping.len() + h.line.len();
        let mut seen = std::collections::HashSet::new();
        let unique = all
            .clone()
            .chain(h.line.iter().map(|l| &l.tile))
            .all(|t| seen.insert(*t));
        (v.top == 6 || v.top == 9)
            && h.variant == v
            && all.clone().all(ok_tile)
            && count == v.set().len()
            && unique
            && h.turn < SEATS
            && h.leader < SEATS
            && h.passes <= SEATS
            && self.game.scores.len() == v.sides()
            && self.game.scores.iter().all(|&s| s < 10_000)
            && h.line
                .iter()
                .all(|l| l.by < SEATS && l.inner <= v.top && l.outer <= v.top)
            && h.ends.is_none() == h.line.is_empty()
            && h.ends.is_none_or(|e| e.iter().all(|&n| n <= v.top))
            && h.opening.is_none_or(|t| ok_tile(&t))
            && h.result.and_then(|r| r.winner()).is_none_or(|s| s < SEATS)
            && self.phase_whole()
    }

    fn phase_whole(&self) -> bool {
        let ok = |x: f64| x.is_finite() && (0.0..=1e6).contains(&x);
        let slid = self
            .slid
            .is_none_or(|s| s.from.iter().chain(&s.axis).all(|x| x.is_finite()) && s.seat < SEATS);
        slid && ok(self.think)
            && match self.phase {
                Phase::Mixing { left } | Phase::Slide { left } | Phase::Count { left } => ok(left),
                Phase::Turn { for_s } | Phase::Over { for_s } => ok(for_s),
            }
    }
}

#[cfg(test)]
mod whole_tests {
    use super::*;

    #[test]
    fn a_save_with_open_ends_out_of_range_is_refused() {
        let mut p = Play::new(Variant::default(), 7);
        assert!(p.whole(), "a fresh table is whole");
        p.game.hand.ends = Some([40, 3]);
        assert!(
            !p.whole(),
            "ends with no line, or past the set's top, are refused"
        );
    }
}
