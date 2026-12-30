//! The table: one game of oware between two seats, each a person or the toy, and the sowing as it is seen
//! and heard, seed by seed. No drawing here: what the cloth shows (`Shown`) and what is heard (`Ev`).
//!
//! Before anyone touches it the toy plays itself, both sides. A touch on a side takes that side: a new game,
//! the toucher to move. The other side is the toy's until someone touches it on its turn. When a game is
//! over a touch plays again, the winner first (as the Oware Society has it: "in subsequent games the winner
//! starts").

use crate::engine::{Search, Strength, STRENGTHS};
use crate::game::{side_of, Board, Game, Move, Rules, Sowing, Status};
pub use crate::lessons::LESSONS;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use toy_kit::rounds::{self, Event, Match, Outcome, Play, Stage};

/// What the sound hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// A house's seeds scooped up.
    Scoop {
        house: usize,
        seeds: u8,
    },
    /// One seed dropped: its house, which seed of the sowing (from 0), and the seeds in the house now.
    Drop {
        house: usize,
        nth: usize,
        into: u8,
    },
    /// A house's seeds taken up, to fly to a store.
    Take {
        house: usize,
        seeds: u8,
        side: u8,
        nth: usize,
    },
    /// A capture's seeds lifted up together out of their houses, a beat before they fly.
    Rise {
        houses: u8,
        seeds: u8,
    },
    /// Taken seeds come down in their store, pressed like a stamp.
    Land {
        house: usize,
        seeds: u8,
        side: u8,
        nth: usize,
    },
    /// A grand slam's capture given up.
    Forfeit {
        house: usize,
    },
    /// A house lifted by a finger (to see where it goes), or one that can't be played knocked.
    Lift {
        house: usize,
    },
    Knock {
        house: usize,
    },
    /// A side to move.
    Turn {
        side: u8,
    },
    /// The game over: the winner, or none for a draw.
    Over {
        winner: Option<u8>,
    },
    /// A new game.
    Begin,
    /// The toy's strength on a side, 0 to 2.
    Wise {
        side: u8,
        level: usize,
    },
}

/// One step of a sowing, at its time.
#[derive(Clone, Copy, Debug)]
enum Step {
    Scoop(usize),
    /// The hand moves over a house, to drop a seed in it.
    Reach(usize),
    Drop(usize, usize),
    /// A capture's houses (a bit each) lift their seeds together.
    Rise(u16),
    Take(usize, usize),
    Land(usize, usize),
    Forfeit(usize),
    Settle,
}

/// Seeds taken from a house on their way to a store.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub house: usize,
    pub seeds: u8,
    pub side: u8,
    /// When they were taken up, and the store's place the first will land in.
    pub at: f64,
    pub slot: u8,
}

/// Seconds a capture's seeds are held up before they fly.
pub const RISE: f64 = 0.5;

/// Seconds taken seeds fly.
pub const FLIGHT: f64 = 0.55;

/// What the cloth shows now: the houses and stores as the seeds have fallen so far, the seeds in hand and
/// where they are, and when each house and store was last printed into.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub houses: [u8; 12],
    pub stores: [u8; 2],
    pub hand: u8,
    /// The house the hand is over (the last a seed fell in, or the one scooped), the one it came from,
    /// when it set off and the time it has between houses.
    pub over: usize,
    pub from: usize,
    pub moved_at: f64,
    pub gap: f64,
    pub fresh: [f64; 12],
    pub store_fresh: [f64; 2],
    /// The houses that were captured last, and when.
    pub taken: [f64; 12],
    /// When each house to be captured lifted its seeds up (a beat before they fly).
    pub rising: [f64; 12],
    /// Seeds flying to a store.
    pub flights: Vec<Flight>,
    /// The side whose turn it is (or that is sowing), and since when.
    pub mover: u8,
    pub mover_at: f64,
}

impl Shown {
    fn of(b: &Board) -> Shown {
        Shown {
            houses: b.houses,
            stores: b.stores,
            hand: 0,
            over: 0,
            from: 0,
            moved_at: -10.0,
            gap: DROP,
            fresh: [-10.0; 12],
            store_fresh: [-10.0; 2],
            taken: [-10.0; 12],
            rising: [-10.0; 12],
            flights: Vec::with_capacity(12),
            mover: b.to_move,
            mover_at: -10.0,
        }
    }

    fn pass_to(&mut self, side: u8, t: f64) {
        if side != self.mover {
            self.mover = side;
            self.mover_at = t;
        }
    }
}

/// A finger holding up a house's seeds to see where they would go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lift {
    pub id: u64,
    pub house: usize,
    pub since: f64,
}

/// What a save keeps.
#[derive(Serialize, Deserialize)]
struct Saved {
    start: Board,
    lines: String,
    rules: Rules,
    human: [bool; 2],
    wise: [usize; 2],
    first_next: u8,
    #[serde(rename = "match")]
    m: String,
}

pub struct Table {
    pub game: Game,
    pub shown: Shown,
    pub human: [bool; 2],
    /// The toy's strength on each side (index into STRENGTHS).
    pub wise: [usize; 2],
    /// When each side's strength was last changed.
    pub wise_at: [f64; 2],
    pub lift: Option<Lift>,
    pub m: Match,
    pub rules: Rules,
    steps: VecDeque<(f64, Step)>,
    search: Option<Search>,
    /// When the toy may play next (a moment to see its move coming).
    ready_at: f64,
    /// The last time a game ended while the toy played itself.
    over_at: Option<f64>,
    /// Who starts the next game.
    first_next: u8,
    pub events: Vec<Ev>,
    t: f64,
    seed: u64,
    /// A move the toy is to play next, whatever it thinks (a rule being shown).
    forced: Option<Move>,
    /// Playing itself before the toy is shown: a shallow look is enough.
    pub quick: bool,
}

/// Seconds between seeds falling, an eighth note of the guitar's time (a long sowing goes twice as fast).
pub const DROP: f64 = 0.22;
/// The toy playing itself: a little quicker, a little varied.
const ALONE: Strength = Strength {
    wander: 12,
    ..STRENGTHS[1]
};

impl Table {
    pub fn new(rules: Rules) -> Table {
        let game = Game::new(0, rules);
        let mut m = Match::new(rounds::Rules {
            players: 2,
            play: Play::Turns,
            first_to: 1,
            countdown: 0.0,
            point_pause: 2.5,
            won_pause: 1.5,
        });
        m.update(0.0);
        Table {
            shown: Shown::of(&game.board()),
            game,
            human: [false; 2],
            wise: [1, 1],
            wise_at: [-10.0; 2],
            lift: None,
            m,
            rules,
            steps: VecDeque::new(),
            search: None,
            ready_at: 0.6,
            over_at: None,
            first_next: 0,
            events: Vec::new(),
            t: 0.0,
            seed: 0x5EED,
            forced: None,
            quick: false,
        }
    }

    /// Whether the toy is playing itself (no one has sat down).
    pub fn alone(&self) -> bool {
        self.m.stage() == Stage::Ready
    }

    /// Whether a sowing is still being shown.
    pub fn busy(&self) -> bool {
        !self.steps.is_empty()
    }

    pub fn status(&self) -> Status {
        self.game.status()
    }

    /// Whether `side` is the toy's.
    pub fn toy_plays(&self, side: u8) -> bool {
        self.alone() || !self.human[side as usize]
    }

    fn strength(&self, side: u8) -> Strength {
        if self.quick {
            STRENGTHS[0]
        } else if self.alone() {
            ALONE
        } else {
            STRENGTHS[self.wise[side as usize].min(2)]
        }
    }

    /// A fresh game, `first` to move.
    fn begin(&mut self, first: u8) {
        self.game = Game::new(first, self.rules);
        self.forced = None;
        self.shown = Shown::of(&self.game.board());
        self.steps.clear();
        self.search = None;
        self.lift = None;
        self.over_at = None;
        self.ready_at = self.t + 0.8;
        self.events.push(Ev::Begin);
        self.events.push(Ev::Turn { side: first });
        // the match's turn follows the game's
        if self.m.turn() != Some(first as usize) && self.m.playing() {
            self.m.pass();
        }
    }

    /// The rules changed (a switch): the game goes on under them from the position now, which becomes the
    /// game's start, so its move list replays under the rules it is saved with (the moves before were made
    /// under the others).
    pub fn set_rules(&mut self, rules: Rules) {
        self.rules = rules;
        if self.game.moves.is_empty() {
            self.game.rules = rules;
        } else {
            self.game = Game::from(self.game.board(), rules);
        }
        self.search = None;
        self.lift = None;
    }

    /// Rule `i` was switched while the toy plays itself: it sets out a position where the rule acts and
    /// plays the move that shows it.
    pub fn lesson(&mut self, i: usize, on: bool) {
        let Some(&(houses, stores, with, without)) = LESSONS.get(i) else {
            return;
        };
        if !self.alone() {
            return;
        }
        let b = Board {
            houses,
            stores,
            to_move: 0,
        };
        self.game = Game::from(b, self.rules);
        self.shown = Shown::of(&b);
        self.steps.clear();
        self.search = None;
        self.lift = None;
        self.over_at = None;
        self.ready_at = self.t + 1.2;
        self.forced = Some(if on { with } else { without });
        self.events.push(Ev::Begin);
    }

    /// A finger came down at `spot` in `seat`'s half at `t`.
    pub fn down(&mut self, seat: u8, spot: crate::layout::Spot, id: u64, t: f64) {
        use crate::layout::Spot;
        self.t = t;
        if self.alone() || matches!(self.m.stage(), Stage::Won { .. }) {
            // a touch sits the toucher down: a new game, them to move (after a game, its winner first)
            let was_alone = self.alone();
            if was_alone {
                self.first_next = seat;
            }
            let before = self.m.round();
            if self.m.touch(t) && self.m.round() != before {
                if was_alone {
                    self.human = [false; 2];
                }
                self.human[seat as usize] = true;
                self.take_match_events();
                if let Spot::House(h) = spot {
                    if side_of(h) == seat {
                        self.try_lift(h, id, t);
                    }
                }
            }
            return;
        }
        if !self.m.playing() {
            return;
        }
        match spot {
            Spot::Strength(side) if !self.human[side as usize] => {
                let w = &mut self.wise[side as usize];
                *w = (*w + 1) % STRENGTHS.len();
                self.wise_at[side as usize] = t;
                self.events.push(Ev::Wise { side, level: *w });
                if self.game.board().to_move == side {
                    self.search = None;
                }
            }
            Spot::House(h) if side_of(h) == seat => {
                // the side's person takes it from the toy, if it was the toy's
                if !self.human[seat as usize] {
                    self.human[seat as usize] = true;
                    self.search = None;
                }
                self.try_lift(h, id, t);
            }
            _ => {}
        }
    }

    fn try_lift(&mut self, h: usize, id: u64, t: f64) {
        let b = self.game.board();
        let side = side_of(h);
        if b.to_move != side || self.busy() || self.status() != Status::Playing {
            return;
        }
        let m = Move((h % 6) as u8);
        if b.legal(&self.rules).contains(&m) {
            self.lift = Some(Lift {
                id,
                house: h,
                since: t,
            });
            self.events.push(Ev::Lift { house: h });
        } else {
            self.events.push(Ev::Knock { house: h });
        }
    }

    /// A finger moved to `spot`: off its house, the lifted seeds go back.
    pub fn moved(&mut self, id: u64, spot: crate::layout::Spot) {
        if let Some(l) = self.lift.filter(|l| l.id == id) {
            if spot != crate::layout::Spot::House(l.house) {
                self.lift = None;
            }
        }
    }

    /// A finger lifted (or was cancelled): on the house it holds, the seeds are sown.
    pub fn up(&mut self, id: u64, spot: crate::layout::Spot, cancel: bool, t: f64) {
        self.t = t;
        let Some(l) = self.lift.filter(|l| l.id == id) else {
            return;
        };
        self.lift = None;
        if !cancel && spot == crate::layout::Spot::House(l.house) {
            self.play(Move((l.house % 6) as u8));
        }
    }

    /// The preview of the lifted house: what it would do.
    pub fn preview(&self) -> Option<Sowing> {
        let l = self.lift?;
        let b = self.game.board();
        Some(b.sow(Move((l.house % 6) as u8), &self.rules).1)
    }

    /// Plays `m` for the side to move and lays out its sowing in time.
    fn play(&mut self, m: Move) {
        let Some(s) = self.game.play(m) else {
            return;
        };
        self.search = None;
        let n = s.drops.len().max(1);
        let dt = if n <= 12 { DROP } else { DROP * 0.5 };
        self.shown.gap = dt;
        let mut steps = Vec::with_capacity(2 * n + 2 * s.captured.len() + 3);
        let mut at = self.t;
        steps.push((at, Step::Scoop(s.from)));
        at += 0.35;
        for (i, &h) in s.drops.iter().enumerate() {
            let when = at + i as f64 * dt;
            steps.push((when - 0.6 * dt, Step::Reach(h)));
            steps.push((when, Step::Drop(h, i)));
        }
        at += (n - 1) as f64 * dt + 0.45;
        if s.forfeited {
            let last = *s.drops.last().unwrap_or(&s.from);
            steps.push((at, Step::Forfeit(last)));
            at += 0.4;
        }
        if !s.captured.is_empty() {
            // the capture's beat: every taken house's seeds lifted up together, held, then flown
            let mask = s.captured.iter().fold(0u16, |m, &(h, _)| m | 1 << h);
            steps.push((at, Step::Rise(mask)));
            at += RISE;
        }
        for (i, &(h, _)) in s.captured.iter().enumerate() {
            let when = at + i as f64 * 0.34;
            steps.push((when, Step::Take(h, i)));
            steps.push((when + FLIGHT, Step::Land(h, i)));
        }
        if !s.captured.is_empty() {
            at += (s.captured.len() - 1) as f64 * 0.34 + FLIGHT + 0.3;
        }
        steps.push((at, Step::Settle));
        // in time order (a capture's landing comes after the next one is taken up)
        steps.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.steps.extend(steps);
        if self.m.playing() {
            self.m.pass();
        }
    }

    /// The clock moves on to `t`: the sowing shown, the toy thinks a slice and plays, the game ends.
    pub fn update(&mut self, t: f64, slice: u32) {
        let dt = (t - self.t).clamp(0.0, 1.0);
        self.t = t;
        self.m.update(t);
        self.take_match_events();
        self.run_steps();
        let b = self.game.board();
        match self.status() {
            Status::Playing => {
                let side = b.to_move;
                if self.toy_plays(side) {
                    self.think(b, slice);
                }
            }
            Status::Over { seeds, .. } if !self.busy() => self.finish(seeds, dt),
            Status::Over { .. } => {}
        }
    }

    fn think(&mut self, b: Board, slice: u32) {
        if let Some(m) = self.forced {
            if !self.busy() && self.t >= self.ready_at {
                self.forced = None;
                if b.legal(&self.rules).contains(&m) {
                    self.play(m);
                }
            }
            return;
        }
        let strength = self.strength(b.to_move);
        if self.search.is_none() {
            self.seed = self
                .seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.search = Some(Search::new(b, self.rules, strength, self.seed));
        }
        let busy = self.busy() || self.t < self.ready_at;
        let Some(s) = self.search.as_mut() else {
            return;
        };
        if s.step(slice) && !busy {
            if let Some(m) = s.best() {
                self.play(m);
            }
        }
    }

    fn finish(&mut self, seeds: [u8; 2], _dt: f64) {
        // what the end gave each side goes into their stores as it is shown
        if self.shown.stores != seeds {
            self.shown.stores = seeds;
            self.shown.houses = [0; 12];
            self.shown.store_fresh = [self.t; 2];
        }
        if self.over_at.is_none() {
            self.over_at = Some(self.t);
            let winner = self.game.winner();
            self.events.push(Ev::Over { winner });
            if let Some(w) = winner {
                self.first_next = w;
            }
            if self.m.playing() {
                self.m.point(match winner {
                    Some(w) => Outcome::Seat(w as usize),
                    None => Outcome::Draw,
                });
                self.take_match_events();
            }
        }
        // playing itself, it starts again after a while
        if self.alone() && self.over_at.is_some_and(|o| self.t - o > 4.0) {
            let first = self.first_next;
            self.begin(first);
        }
    }

    fn take_match_events(&mut self) {
        for e in self.m.take_events() {
            if e == Event::Go {
                let first = self.first_next;
                self.begin(first);
            }
        }
    }

    /// The sowing's steps whose time has come.
    fn run_steps(&mut self) {
        while let Some(&(at, step)) = self.steps.front() {
            if at > self.t {
                break;
            }
            self.steps.pop_front();
            self.run_step(step);
        }
    }

    fn run_step(&mut self, step: Step) {
        let s = &mut self.shown;
        {
            match step {
                Step::Scoop(h) => {
                    s.hand = s.houses[h];
                    s.houses[h] = 0;
                    s.over = h;
                    s.from = h;
                    s.moved_at = self.t;
                    s.pass_to(side_of(h), self.t);
                    self.events.push(Ev::Scoop {
                        house: h,
                        seeds: s.hand,
                    });
                }
                Step::Reach(h) => {
                    s.from = s.over;
                    s.over = h;
                    s.moved_at = self.t;
                }
                Step::Drop(h, nth) => {
                    s.hand = s.hand.saturating_sub(1);
                    s.houses[h] = s.houses[h].saturating_add(1);
                    s.over = h;
                    s.fresh[h] = self.t;
                    let into = s.houses[h];
                    self.events.push(Ev::Drop {
                        house: h,
                        nth,
                        into,
                    });
                }
                Step::Rise(mask) => {
                    let mut seeds = 0u8;
                    for h in (0..12).filter(|h| mask >> h & 1 == 1) {
                        s.rising[h] = self.t;
                        seeds = seeds.saturating_add(s.houses[h]);
                    }
                    self.events.push(Ev::Rise {
                        houses: mask.count_ones() as u8,
                        seeds,
                    });
                }
                Step::Take(h, nth) => {
                    let side = 1 - side_of(h);
                    let seeds = s.houses[h];
                    s.houses[h] = 0;
                    s.taken[h] = self.t;
                    let flying: u8 = s
                        .flights
                        .iter()
                        .filter(|f| f.side == side)
                        .map(|f| f.seeds)
                        .sum();
                    s.flights.push(Flight {
                        house: h,
                        seeds,
                        side,
                        at: self.t,
                        slot: s.stores[side as usize].saturating_add(flying),
                    });
                    self.events.push(Ev::Take {
                        house: h,
                        seeds,
                        side,
                        nth,
                    });
                }
                Step::Land(h, nth) => {
                    if let Some(i) = s.flights.iter().position(|f| f.house == h) {
                        let f = s.flights.remove(i);
                        let st = &mut s.stores[f.side as usize];
                        *st = st.saturating_add(f.seeds);
                        s.store_fresh[f.side as usize] = self.t;
                        self.events.push(Ev::Land {
                            house: h,
                            seeds: f.seeds,
                            side: f.side,
                            nth,
                        });
                    }
                }
                Step::Forfeit(h) => self.events.push(Ev::Forfeit { house: h }),
                Step::Settle => {
                    // what is shown is what the game holds (so a shown count can never drift)
                    let b = self.game.board();
                    s.houses = b.houses;
                    s.stores = b.stores;
                    s.hand = 0;
                    s.flights.clear();
                    self.ready_at = self.t + 0.5;
                    if b.status(&self.rules) == Status::Playing {
                        s.pass_to(b.to_move, self.t);
                        self.events.push(Ev::Turn { side: b.to_move });
                    }
                }
            }
        }
    }

    /// The table as a save.
    pub fn save(&self) -> String {
        let s = Saved {
            start: self.game.start,
            lines: self.game.to_lines(),
            rules: self.rules,
            human: self.human,
            wise: self.wise,
            first_next: self.first_next,
            m: self.m.save(),
        };
        serde_json::to_string(&s).unwrap_or_default()
    }

    /// The table given back from a save, under the rules it was played by (nothing changes for a save that
    /// isn't whole).
    pub fn restore(&mut self, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        if s.lines.len() > 20_000 || s.wise.iter().any(|&w| w >= STRENGTHS.len()) {
            return;
        }
        let rules = s.rules;
        let Some(game) = Game::replay_from(s.start, rules, &s.lines) else {
            return;
        };
        let Some(m) = Match::restored(&s.m) else {
            return;
        };
        self.game = game;
        self.rules = rules;
        self.human = s.human;
        self.wise = s.wise;
        self.first_next = s.first_next & 1;
        self.m = m;
        self.m.update(self.t);
        self.shown = Shown::of(&self.game.board());
        self.steps.clear();
        self.search = None;
        self.lift = None;
        self.over_at = None;
    }

    /// Every time the table keeps moved by `d` seconds (its clock is to start again from another time).
    pub fn rebase(&mut self, d: f64) {
        self.t += d;
        self.ready_at += d;
        for (at, _) in self.steps.iter_mut() {
            *at += d;
        }
        let s = &mut self.shown;
        for f in s
            .fresh
            .iter_mut()
            .chain(s.taken.iter_mut())
            .chain(s.rising.iter_mut())
            .chain(s.store_fresh.iter_mut())
            .chain(self.wise_at.iter_mut())
            .chain([&mut s.moved_at, &mut s.mover_at])
            .chain(s.flights.iter_mut().map(|f| &mut f.at))
        {
            *f += d;
        }
        if let Some(o) = self.over_at.as_mut() {
            *o += d;
        }
        self.lift = None;
    }

    /// The seconds since the last game ended (None while one is on).
    pub fn over_for(&self) -> Option<f64> {
        self.over_at.map(|o| self.t - o)
    }

    /// Whether the toy is thinking now (its search not done).
    pub fn thinking(&self) -> bool {
        self.search.as_ref().is_some_and(|s| !s.done())
    }
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod tests;
