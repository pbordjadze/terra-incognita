//! The match: two seats, the ledge between them, the kit's rounds (first to three). A finger held in your
//! half holds your ram back; let go and it charges. Before the first touch the two rams fight each other;
//! once a finger has played a seat, that ram is the finger's until the match ends, so lifting your thumb is standing still, never the ram's own mind. A seat
//! no finger has played in the match plays itself, a little slower than against the other ram, so one
//! person alone has someone to beat. A round that runs to `LONGEST` doesn't draw: the rock at the ends
//! starts to give (`Ledge::crumble`), and the ram that has given more ground goes first.

use crate::brush::Rng;
use crate::ledge::{Act, Ev, Ledge};
use crate::mind::{self, Mind};
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Phase, PointerEvent};

/// A round left this long without a fall: the ledge's ends begin to give (s).
pub const LONGEST: f64 = 16.0;
/// A ram that hasn't charged for this long in a round, while the other has, turns away: it has given up,
/// as the loser of a real clash does, and the round is the other's (s).
pub const QUIT: f64 = 8.0;
/// After the match's winner has stood this long, the two play on by themselves until a touch (s).
const ATTRACT: f64 = 6.0;

/// What the duel tells the toy each step: what the ledge did and the match's events.
#[derive(Default)]
pub struct Told {
    pub ledge: Vec<Ev>,
    pub rounds: Vec<Event>,
}

pub struct Duel {
    pub ledge: Ledge,
    pub m: Match,
    pub seats: Seats,
    minds: [Mind; 2],
    /// when a finger last came down in each seat
    touched: [f64; 2],
    /// whether a finger has played each seat in this match
    played: [bool; 2],
    /// when in the round each ram last charged (s of play)
    charged: [f64; 2],
    rng: Rng,
    pub t: f64,
    /// the fingers down (id, seat, where in points), for the mark under each thumb
    fingers: Vec<(u64, usize, [f64; 2])>,
}

impl Duel {
    pub fn new(points: [f64; 2]) -> Duel {
        Duel::seeded(points, 3)
    }

    /// A duel whose minds and loose stones throw from `seed`.
    pub fn seeded(points: [f64; 2], seed: u64) -> Duel {
        let minds = [Mind::rearing(0.35), Mind::waiting(1.3)];
        let mut ledge = Ledge::new();
        ledge.seed(seed);
        // it opens a moment before a clash: one ram already backed up and reared, about to go
        ledge.rams[0].d = crate::ledge::NEAREST + 0.4;
        ledge.rams[0].held = true;
        ledge.rams[0].act = Act::Back;
        ledge.rams[0].since = crate::ledge::REAR_UP;
        Duel {
            ledge,
            m: Match::new(Rules::duel()),
            seats: Seats::facing(2, points),
            minds,
            touched: [-100.0; 2],
            played: [false; 2],
            charged: [0.0; 2],
            rng: Rng::new(seed),
            t: 0.0,
            fingers: Vec::new(),
        }
    }

    pub fn resize(&mut self, points: [f64; 2]) {
        self.seats.resize(points);
    }

    /// A finger: the match takes it (to start, or while a result stands), or it holds its seat's ram.
    pub fn pointer(&mut self, e: &PointerEvent) {
        let seat = self.seats.finger(e);
        let at = [e.x, e.y];
        match e.phase {
            Phase::Down | Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.0 == e.id) {
                    f.2 = at;
                } else if let (Phase::Down, Some(s)) = (e.phase, seat) {
                    if self.fingers.len() < 16 {
                        self.fingers.push((e.id, s, at));
                    }
                }
            }
            Phase::Up | Phase::Cancel => self.fingers.retain(|f| f.0 != e.id),
        }
        if e.phase == Phase::Down {
            self.m.touch(e.t);
            if let Some(s) = seat {
                self.touched[s] = e.t;
                self.played[s] = true;
            }
        }
    }

    /// Where the latest finger held in seat `i` is (points), while one is.
    pub fn thumb(&self, i: usize) -> Option<[f64; 2]> {
        if self.seats.down_in(i) == 0 {
            return None;
        }
        self.fingers.iter().rev().find(|f| f.1 == i).map(|f| f.2)
    }

    /// Whether a person plays seat `i` now.
    pub fn human(&self, i: usize) -> bool {
        self.seats.down_in(i) > 0 || self.played[i]
    }

    /// A seat is the finger's for the match, given back to its ram's mind only once the match is over: a
    /// person who walks away mid-match leaves a ram that stands, and gives up each round (`QUIT`).
    fn keep_seats(&mut self, stage: Stage) {
        if matches!(stage, Stage::Won { .. } | Stage::Ready) {
            self.played = [false; 2];
        }
    }

    /// One step.
    pub fn step(&mut self, t: f64, dt: f64) -> Told {
        self.t = t;
        self.m.update(t);
        let mut told = Told {
            rounds: self.m.take_events(),
            ..Default::default()
        };
        if told.rounds.iter().any(|e| matches!(e, Event::Started(_))) {
            self.ledge.places();
            self.charged = [0.0; 2];
        }
        let stage = self.m.stage();
        self.keep_seats(stage);
        let (play, falls, attract) = match stage {
            Stage::Ready => (false, true, true),
            Stage::Countdown { .. } => (false, false, false),
            Stage::Playing { .. } => (true, true, false),
            Stage::Point { .. } => (false, false, false),
            Stage::Won { for_s, .. } => (false, for_s > ATTRACT, for_s > ATTRACT),
        };
        self.hold(play, attract, dt);
        if matches!(stage, Stage::Countdown { .. }) || attract {
            self.ledge.climb(dt);
        }
        if !play && !attract {
            self.ledge.stand_down();
        }
        self.winner_rears(stage);
        if let Stage::Playing { for_s } = stage {
            if for_s > LONGEST {
                self.ledge.crumble(dt, ((for_s - LONGEST) / 6.0).min(2.0));
            }
        }
        let before = [self.ledge.rams[0].act, self.ledge.rams[1].act];
        self.ledge.step(dt, falls);
        told.ledge = std::mem::take(&mut self.ledge.events);
        if let Stage::Playing { for_s } = stage {
            self.judge(for_s, before, &mut told);
        }
        told
    }

    /// The round's result, if this step made one: a fall or a ram giving up.
    fn judge(&mut self, for_s: f64, before: [Act; 2], told: &mut Told) {
        for i in 0..2 {
            if self.ledge.rams[i].act == Act::Run && before[i] != Act::Run {
                self.charged[i] = for_s;
            }
        }
        if let Some(i) = self.quitter(for_s) {
            self.ledge.turn_away(i);
            told.ledge.push(Ev::Quit { ram: i });
            self.m.point(Outcome::Seat(1 - i));
        }
        for e in &told.ledge {
            if let Ev::Fell { ram } = e {
                self.m.point(Outcome::Seat(1 - ram));
            }
        }
        // (a round the crumbling ledge somehow can't end is drawn)
        if for_s > 3.0 * LONGEST && self.m.playing() {
            self.m.point(Outcome::Draw);
        }
        told.rounds.extend(self.m.take_events());
    }

    /// Who holds each ram back: a person's finger in a seat played this match, its own mind otherwise
    /// (in play, and before the first touch); out of play, no one.
    fn hold(&mut self, play: bool, attract: bool, dt: f64) {
        // against a person a ram's mind is slower than against the other ram's
        let person = self.played.iter().any(|&p| p);
        let sharp = if person {
            mind::AGAINST_PERSON
        } else {
            mind::AGAINST_RAM
        };
        for i in 0..2 {
            let (me, other) = (self.ledge.rams[i], self.ledge.rams[1 - i]);
            let mind = self.minds[i].think(&me, &other, dt, sharp, &mut self.rng);
            let held = if play && self.human(i) {
                self.seats.down_in(i) > 0
            } else if play || attract {
                mind
            } else {
                false
            };
            self.ledge.rams[i].held = held;
        }
    }

    /// The ram that gives up now, if one does: the one that hasn't charged for `QUIT` while the other
    /// has (both silent that long: the one silent longer, or the dice's choice).
    fn quitter(&mut self, for_s: f64) -> Option<usize> {
        let quiet = [for_s - self.charged[0], for_s - self.charged[1]];
        let free = |r: &crate::ledge::Ram| matches!(r.act, Act::Stand | Act::Back | Act::Reel);
        if !self.ledge.rams.iter().all(free) {
            return None;
        }
        match (quiet[0] > QUIT, quiet[1] > QUIT) {
            (true, false) => Some(0),
            (false, true) => Some(1),
            (true, true) if quiet[0] > quiet[1] + 0.01 => Some(0),
            (true, true) if quiet[1] > quiet[0] + 0.01 => Some(1),
            (true, true) => Some(if self.rng.unit() < 0.5 { 0 } else { 1 }),
            _ => None,
        }
    }

    /// How near each ram is to giving up (0 far, 1 turning away), while a round is played.
    pub fn giving_up(&self, i: usize) -> f64 {
        match self.m.stage() {
            Stage::Playing { for_s } => {
                let quiet = for_s - self.charged[i.min(1)];
                ((quiet - (QUIT - 3.0)) / 3.0).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    /// The match's winner rears again and again, standing over the valley.
    fn winner_rears(&mut self, stage: Stage) {
        if let Stage::Won {
            outcome: Outcome::Seat(w),
            for_s,
        } = stage
        {
            let r = &mut self.ledge.rams[w.min(1)];
            if for_s < ATTRACT
                && r.proud <= 0.0
                && r.rear < 0.15
                && matches!(r.act, Act::Stand | Act::Reel)
            {
                r.proud = 0.8;
                r.held = false;
            }
        }
    }

    /// The match's winner, while it stands.
    pub fn winner(&self) -> Option<usize> {
        match self.m.stage() {
            Stage::Won {
                outcome: Outcome::Seat(i),
                ..
            } => Some(i),
            _ => None,
        }
    }

    pub fn save(&self) -> String {
        format!(
            "{}\n{} {}\n{}",
            self.m.save(),
            self.ledge.rams[0].d,
            self.ledge.rams[1].d,
            self.ledge
                .on
                .iter()
                .map(|&o| if o { '1' } else { '0' })
                .collect::<String>()
        )
    }

    pub fn restore(&mut self, saved: &str) {
        let mut lines = saved.lines();
        if let Some(m) = lines
            .next()
            .and_then(Match::restored)
            .filter(|m| m.players() == 2)
        {
            self.m = m;
        }
        if let Some(l) = lines.next() {
            let v: Vec<f64> = l
                .split_whitespace()
                .filter_map(|x| x.parse().ok())
                .collect();
            if v.len() == 2 {
                self.ledge.restore([v[0], v[1]]);
            }
        }
        if let Some(l) = lines.next() {
            for (o, c) in self.ledge.on.iter_mut().zip(l.chars()) {
                *o = c != '0';
            }
        }
    }
}
