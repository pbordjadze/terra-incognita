//! The match: two seats, the ledge between them, the kit's rounds (first to three). A finger held in your
//! half holds your ram back; let go and it charges. A ram with no finger on it plays itself, so one player
//! alone has someone to fight, and before the first touch the two fight each other.

use crate::brush::Rng;
use crate::ledge::{Act, Ev, Ledge, Ram};
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Phase, PointerEvent};

/// A round left this long without a fall is drawn (s).
const LONGEST: f64 = 45.0;
/// A player who hasn't touched their half for this long gives it back to the ram's own mind (s).
const AWAY: f64 = 12.0;
/// After the match's winner has stood this long, the two play on by themselves until a touch (s).
const ATTRACT: f64 = 6.0;

/// A ram's own mind: stand a while, back up a while, charge; and now and then meet a charge with one.
#[derive(Clone, Copy, Debug, Default)]
struct Mind {
    wait: f64,
    hold: f64,
    holding: bool,
    /// counting down to meet the other's charge (s), when it means to
    react: Option<f64>,
}

impl Mind {
    fn think(&mut self, me: &Ram, other: &Ram, dt: f64, rng: &mut Rng) -> bool {
        if !me.free() || me.act == Act::Run {
            self.holding = false;
            self.react = None;
            if self.wait <= 0.0 {
                self.wait = rng.range(0.5, 1.6);
            }
            return false;
        }
        if self.holding {
            self.hold -= dt;
            if self.hold <= 0.0 {
                self.holding = false;
                self.wait = rng.range(0.7, 2.0);
            }
            return self.holding;
        }
        if other.act == Act::Run && me.act == Act::Stand && self.react.is_none() {
            self.react = if rng.unit() < 0.55 {
                Some(rng.range(0.15, 0.5))
            } else {
                Some(f64::INFINITY)
            };
        }
        if other.act != Act::Run {
            self.react = None;
        }
        if let Some(r) = self.react.as_mut() {
            *r -= dt;
            if *r <= 0.0 {
                self.react = Some(f64::INFINITY);
                self.holding = true;
                self.hold = rng.range(0.1, 0.35);
                return true;
            }
        }
        self.wait -= dt;
        if self.wait <= 0.0 && me.act == Act::Stand {
            self.holding = true;
            self.hold = rng.range(0.4, 1.5);
        }
        self.holding
    }
}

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
    rng: Rng,
    pub t: f64,
    /// the fingers down (id, seat, where in points), for the mark under each thumb
    fingers: Vec<(u64, usize, [f64; 2])>,
}

impl Duel {
    pub fn new(points: [f64; 2]) -> Duel {
        let mut minds = [Mind::default(); 2];
        minds[0].wait = 0.15;
        minds[1].wait = 1.3;
        let mut ledge = Ledge::new();
        // it opens a moment before a clash: one ram already backed up and reared, about to go
        ledge.rams[0].d = crate::ledge::NEAREST + 0.4;
        ledge.rams[0].held = true;
        minds[0].holding = true;
        minds[0].hold = 0.35;
        Duel {
            ledge,
            m: Match::new(Rules::duel()),
            seats: Seats::facing(2, points),
            minds,
            touched: [-100.0; 2],
            rng: Rng::new(3),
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
            if let Some(s) = seat {
                self.touched[s] = e.t;
            }
            self.m.touch(e.t);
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
        self.seats.down_in(i) > 0 || self.t - self.touched[i] < AWAY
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
        }
        let stage = self.m.stage();
        let (play, falls, attract) = match stage {
            Stage::Ready => (false, true, true),
            Stage::Countdown { .. } => (false, false, false),
            Stage::Playing { .. } => (true, true, false),
            Stage::Point { .. } => (false, false, false),
            Stage::Won { for_s, .. } => (false, for_s > ATTRACT, for_s > ATTRACT),
        };
        for i in 0..2 {
            let (me, other) = (self.ledge.rams[i], self.ledge.rams[1 - i]);
            let mind = self.minds[i].think(&me, &other, dt, &mut self.rng);
            let held = if play && self.human(i) {
                self.seats.down_in(i) > 0
            } else if play || attract {
                mind
            } else {
                false
            };
            self.ledge.rams[i].held = held;
        }
        if matches!(stage, Stage::Countdown { .. }) || attract {
            self.ledge.climb(dt);
        }
        self.winner_rears(stage);
        self.ledge.step(dt, falls);
        told.ledge = std::mem::take(&mut self.ledge.events);
        if let Stage::Playing { for_s } = stage {
            for e in &told.ledge {
                if let Ev::Fell { ram } = e {
                    self.m.point(Outcome::Seat(1 - ram));
                }
            }
            if for_s > LONGEST && self.m.playing() {
                self.m.point(Outcome::Draw);
            }
            told.rounds.extend(self.m.take_events());
        }
        told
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
        if let Some(m) = lines.next().and_then(Match::restored) {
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
