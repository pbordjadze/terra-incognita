//! The game of beigoma as Tokyo's children played it (the Kantō way): each player winds a cord round an
//! iron top and, together on the call ("chitchi no chi"), throws it onto the toko, a sheet stretched
//! loosely over a bucket. The tops fight; one knocked off the canvas, or that stops first, loses; the last
//! top spinning on the canvas wins. Played for keeps (honki shōbu), the winner takes the loser's top.
//!
//! Pure rules, no drawing: a throw is a small value with a line of text (`Throw::to_line`, `from_line`),
//! a round is its seed and its throws, played on the canvas (`physics`) to its outcome, and a match is its
//! rounds, so the whole of it comes back from its throws (`Game::replay`).

use crate::physics::{self, Canvas, Kind, Physics, State};
use serde::{Deserialize, Serialize};

/// The most players round one bucket.
pub const MOST: usize = 4;
/// The most wraps of cord a top takes (a 60 cm cord round a 3 cm top).
pub const MOST_WIND: f64 = 6.0;
/// The latest a throw may come after the call (s).
pub const LATEST: f64 = 30.0;
/// A round still going this long (no friction: nothing runs down) is drawn.
pub const LONGEST: f64 = 45.0;
/// Two tops ending closer together than this (s) ended together.
const TOGETHER: f64 = 1.5 * physics::DT;

/// One throw: whose, which top, how many wraps of cord (signed: the way it was wound is the way it will
/// spin), where it was aimed (-1 the thrower's left .. 1 their right), how hard (0..1: about 0.45 lands in
/// the middle), and when (seconds after the call).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Throw {
    pub seat: usize,
    pub kind: Kind,
    pub wind: f64,
    pub aim: f64,
    pub strength: f64,
    pub at: f64,
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Takao => "takao",
        Kind::Chudaka => "chudaka",
        Kind::Pecha => "pecha",
    }
}

impl Throw {
    /// The throw as one line of text: `seat 0 chudaka wind +3.25 aim -0.120 strength 0.640 at 0.317`.
    pub fn to_line(&self) -> String {
        format!(
            "seat {} {} wind {:+.2} aim {:+.3} strength {:.3} at {:.4}",
            self.seat,
            kind_name(self.kind),
            self.wind,
            self.aim,
            self.strength,
            self.at
        )
    }

    /// A throw from its line, or None for one that isn't a throw (junk, a number out of its range, a seat
    /// past `players`). Whether it may be thrown now is the round's to say (`Round::throw`).
    pub fn from_line(line: &str, players: usize) -> Option<Throw> {
        let w: Vec<&str> = line.split_whitespace().collect();
        let [s, seat, kind, w_, wind, a_, aim, s_, strength, t_, at] = w[..] else {
            return None;
        };
        let names = [s, w_, a_, s_, t_];
        if names != ["seat", "wind", "aim", "strength", "at"] {
            return None;
        }
        let kind = Kind::all().into_iter().find(|&k| kind_name(k) == kind)?;
        let num = |x: &str| x.parse::<f64>().ok().filter(|v| v.is_finite());
        let t = Throw {
            seat: seat.parse().ok()?,
            kind,
            wind: num(wind)?,
            aim: num(aim)?,
            strength: num(strength)?,
            at: num(at)?,
        };
        t.whole(players).then_some(t)
    }

    /// The throw as its line will carry it (every number rounded as the line writes it), so a throw
    /// played live and the same throw sent as a line are the same throw.
    pub fn quantized(&self) -> Throw {
        let q = |x: f64, k: f64| (x * k).round() / k;
        Throw {
            wind: q(self.wind, 100.0),
            aim: q(self.aim, 1000.0),
            strength: q(self.strength, 1000.0),
            at: q(self.at, 10000.0),
            ..*self
        }
    }

    fn whole(&self, players: usize) -> bool {
        self.seat < players.min(MOST)
            && (1.0..=MOST_WIND).contains(&self.wind.abs())
            && (-1.0..=1.0).contains(&self.aim)
            && (0.0..=1.0).contains(&self.strength)
            && (0.0..=LATEST).contains(&self.at)
    }
}

/// The way each seat faces the bucket's middle, and its right hand, for `players` round it (the kit's
/// `Seats::facing` on an upright screen: the first at the bottom, then round).
pub fn facing(seat: usize, players: usize) -> ([f64; 2], [f64; 2]) {
    const BOTTOM: [f64; 2] = [0.0, -1.0];
    const TOP: [f64; 2] = [0.0, 1.0];
    const RIGHT: [f64; 2] = [-1.0, 0.0];
    const LEFT: [f64; 2] = [1.0, 0.0];
    let up = match (players, seat) {
        (1, _) | (_, 0) => BOTTOM,
        (2, _) => TOP,
        (3, 1) | (4, 1) => RIGHT,
        (3, _) => LEFT,
        (4, 2) => TOP,
        _ => LEFT,
    };
    (up, [-up[1], up[0]])
}

/// A small deterministic hash (splitmix64) to a number in 0..1.
pub fn unit(seed: u64, k: u64) -> f64 {
    let mut z = seed
        .wrapping_add(k.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Where a throw from seat `seat` lands, how it moves, spins and leans as it lands, and how long it flies:
/// (from, at, velocity, spin, tilt, flight).
pub type Launch = ([f64; 2], [f64; 2], [f64; 2], f64, [f64; 2], f64);

pub fn launch(t: &Throw, players: usize, seed: u64) -> Launch {
    let (up, right) = facing(t.seat, players);
    let r = physics::R;
    let mut dir = [
        up[0] + 0.8 * t.aim * right[0],
        up[1] + 0.8 * t.aim * right[1],
    ];
    let l = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    dir = [dir[0] / l, dir[1] / l];
    let from = [-1.45 * r * up[0], -1.45 * r * up[1]];
    let reach = r * (0.15 + 2.0 * t.strength);
    let at = [-r * up[0] + dir[0] * reach, -r * up[1] + dir[1] * reach];
    let k = t.seat as u64 * 31 + 7;
    let jig = |n: u64| unit(seed, k + n) - 0.5;
    let speed = 0.08 + 0.3 * t.strength;
    let vel = [
        dir[0] * speed + 0.04 * jig(1),
        dir[1] * speed + 0.04 * jig(2),
    ];
    let wraps = t.wind.abs().clamp(1.0, MOST_WIND);
    let spin = t.wind.signum() * (80.0 + 45.0 * wraps) * t.kind.shape().spin_gain;
    let lean = 0.02 + 0.05 * unit(seed, k + 3) + 0.04 * (t.strength - 0.45).abs();
    let (a, b) = (jig(4), jig(5));
    let m = (a * a + b * b).sqrt().max(1e-6);
    let tilt = [lean * a / m, lean * b / m];
    (from, at, vel, spin, tilt, 0.2 + 0.15 * t.strength)
}

/// How a round came out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    Won(usize),
    Drawn,
}

/// One round: everyone's throw onto the canvas, played to the last top spinning.
#[derive(Clone, Debug)]
pub struct Round {
    pub players: usize,
    pub seed: u64,
    pub throws: Vec<Throw>,
    pub canvas: Canvas,
    /// Each seat's top on the canvas (its index there), once thrown.
    pub top: [Option<usize>; MOST],
    /// When each seat's top stopped or went off (canvas seconds), or gave up without throwing.
    pub ended: [Option<f64>; MOST],
    pub outcome: Option<Outcome>,
    /// The rules it began under, each switch turned while it was played (canvas seconds), and each seat
    /// that gave up without throwing and when: what it takes, beside the throws, to play it again.
    pub rules_from: Physics,
    pub changes: Vec<(f64, Physics)>,
    pub gave_up: Vec<(usize, f64)>,
}

/// The most switches turned in one round that a record keeps (a round is at most a minute long).
const MOST_CHANGES: usize = 256;

impl Round {
    pub fn new(players: usize, seed: u64, rules: Physics) -> Round {
        Round {
            players: players.clamp(1, MOST),
            seed,
            throws: Vec::with_capacity(MOST),
            canvas: Canvas::new(rules),
            top: [None; MOST],
            ended: [None; MOST],
            outcome: None,
            rules_from: rules,
            changes: Vec::new(),
            gave_up: Vec::new(),
        }
    }

    /// The canvas's rules switched now, kept for playing the round again (once it is decided, a switch
    /// changes only how the canvas runs down).
    pub fn set_rules(&mut self, rules: Physics) {
        if self.canvas.rules == rules {
            return;
        }
        if self.outcome.is_none() {
            if self.changes.len() >= MOST_CHANGES {
                return;
            }
            self.changes.push((self.t(), rules));
        }
        self.canvas.rules = rules;
    }

    /// Seconds since the call.
    pub fn t(&self) -> f64 {
        self.canvas.t
    }

    /// Whether seat `s` may throw now.
    pub fn may_throw(&self, s: usize) -> bool {
        s < self.players
            && self.top[s].is_none()
            && self.ended[s].is_none()
            && self.outcome.is_none()
    }

    /// The throw, if it may be thrown now (its seat in, not yet thrown, its time now or later): played at
    /// once when its time has come, else when the round reaches it. False for one refused.
    pub fn throw(&mut self, t: Throw) -> bool {
        let t = t.quantized();
        if !t.whole(self.players) || !self.may_throw(t.seat) || t.at + physics::DT * 0.5 < self.t()
        {
            return false;
        }
        if self.throws.iter().any(|o| o.seat == t.seat) {
            return false;
        }
        self.throws.push(t);
        self.land_due();
        true
    }

    /// Seat `s` gives up this round without throwing (it lost).
    pub fn give_up(&mut self, s: usize) {
        if self.may_throw(s) && !self.throws.iter().any(|o| o.seat == s) {
            self.ended[s] = Some(-1.0);
            self.gave_up.push((s, self.t()));
        }
    }

    fn land_due(&mut self) {
        let now = self.t();
        for k in 0..self.throws.len() {
            let t = self.throws[k];
            if self.top[t.seat].is_some() || t.at > now + physics::DT * 0.5 {
                continue;
            }
            let (from, at, vel, spin, tilt, flight) = launch(&t, self.players, self.seed);
            self.top[t.seat] = self
                .canvas
                .throw(t.kind, t.seat, from, at, vel, spin, tilt, flight);
        }
    }

    /// One fixed step of the round.
    pub fn step(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        self.canvas.step();
        self.land_due();
        self.judge();
    }

    /// Steps the round on by `seconds`.
    pub fn run(&mut self, seconds: f64) {
        let end = self.t() + seconds;
        while self.t() + physics::DT * 0.5 < end && self.outcome.is_none() {
            self.step();
        }
    }

    /// Whether seat `s`'s top is spinning on the canvas, or in the air.
    pub fn alive(&self, s: usize) -> bool {
        self.top[s].is_some_and(|i| {
            matches!(
                self.canvas.tops[i].state,
                State::Spinning | State::Flying { .. }
            )
        })
    }

    fn judge(&mut self) {
        let now = self.t();
        for s in 0..self.players {
            if self.ended[s].is_none() && self.top[s].is_some() && !self.alive(s) {
                self.ended[s] = Some(now);
            }
        }
        let waiting = (0..self.players).any(|s| self.top[s].is_none() && self.ended[s].is_none());
        let pending = self.throws.iter().any(|t| self.top[t.seat].is_none());
        if waiting || pending {
            return;
        }
        let alive: Vec<usize> = (0..self.players).filter(|&s| self.alive(s)).collect();
        self.outcome = match alive.len() {
            1 if self.players > 1 => Some(Outcome::Won(alive[0])),
            0 => Some(self.last_to_stop()),
            _ if now > LONGEST => Some(Outcome::Drawn),
            _ => None,
        };
    }

    /// Every top has stopped: the last to stop won, or two together drew.
    fn last_to_stop(&self) -> Outcome {
        let mut order: Vec<(usize, f64)> = (0..self.players)
            .filter_map(|s| self.ended[s].map(|e| (s, e)))
            .collect();
        order.sort_by(|a, b| b.1.total_cmp(&a.1));
        match order[..] {
            [(s, a), (_, b), ..] if a - b > TOGETHER => Outcome::Won(s),
            [(s, _)] => Outcome::Won(s),
            _ => Outcome::Drawn,
        }
    }
}

/// A round as it was played, to play it again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub seed: u64,
    pub throws: Vec<Throw>,
    pub outcome: Option<Outcome>,
    /// The rules it began under (None: the match's), the switches turned during it, the seats that gave
    /// up and when, and whether it was played for keeps.
    #[serde(default)]
    pub rules: Option<Physics>,
    #[serde(default)]
    pub changes: Vec<(f64, Physics)>,
    #[serde(default)]
    pub gave_up: Vec<(usize, f64)>,
    #[serde(default = "yes")]
    pub keeps: bool,
}

fn yes() -> bool {
    true
}

impl Record {
    /// A round's record with nothing but its seed, throws and outcome (the match's rules, for keeps).
    pub fn of(seed: u64, throws: Vec<Throw>, outcome: Option<Outcome>) -> Record {
        Record {
            seed,
            throws,
            outcome,
            rules: None,
            changes: Vec::new(),
            gave_up: Vec::new(),
            keeps: true,
        }
    }
}

/// A match's rounds and what each player holds: played for keeps, the winner takes the losers' tops.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub players: usize,
    pub rules: Physics,
    /// The winner keeps the loser's top (honki shōbu).
    pub keeps: bool,
    pub rounds: Vec<Record>,
    /// The tops each seat has won from the others: (whose it was, its kind).
    pub taken: Vec<Vec<(usize, Kind)>>,
}

impl Game {
    pub fn new(players: usize, rules: Physics, keeps: bool) -> Game {
        let players = players.clamp(1, MOST);
        Game {
            players,
            rules,
            keeps,
            rounds: Vec::new(),
            taken: vec![Vec::new(); players],
        }
    }

    /// A round over: its record kept, and played for keeps, the losers' tops go to the winner.
    pub fn finish(&mut self, round: &Round) {
        let Some(outcome) = round.outcome else {
            return;
        };
        if self.rounds.len() >= 10_000 {
            return;
        }
        if let (Outcome::Won(w), true) = (outcome, self.keeps) {
            for t in &round.throws {
                if t.seat != w && w < self.taken.len() {
                    self.taken[w].push((t.seat, t.kind));
                }
            }
        }
        self.rounds.push(Record {
            seed: round.seed,
            throws: round.throws.clone(),
            outcome: Some(outcome),
            rules: Some(round.rules_from),
            changes: round.changes.clone(),
            gave_up: round.gave_up.clone(),
            keeps: self.keeps,
        });
    }

    /// Rounds won by each seat.
    pub fn wins(&self) -> Vec<u32> {
        let mut w = vec![0u32; self.players];
        for r in &self.rounds {
            if let Some(Outcome::Won(s)) = r.outcome {
                if s < w.len() {
                    w[s] += 1;
                }
            }
        }
        w
    }

    /// A round's record played again from its seed and throws, as it would be played live.
    pub fn play(players: usize, rules: Physics, rec: &Record) -> Round {
        let mut round = Round::new(players, rec.seed, rec.rules.unwrap_or(rules));
        let mut throws = rec.throws.clone();
        throws.sort_by(|a, b| a.at.total_cmp(&b.at));
        let due = |at: f64, round: &Round| at <= round.t() + physics::DT * 0.5;
        let (mut k, mut c, mut g) = (0, 0, 0);
        let mut guard = 0u32;
        while round.outcome.is_none() && guard < (LONGEST / physics::DT) as u32 + 10 {
            // in the order a frame of the live toy does them: switches, give-ups, throws, then the step
            while c < rec.changes.len() && due(rec.changes[c].0, &round) {
                round.set_rules(rec.changes[c].1);
                c += 1;
            }
            while g < rec.gave_up.len() && due(rec.gave_up[g].1, &round) {
                round.give_up(rec.gave_up[g].0);
                g += 1;
            }
            while k < throws.len() && due(throws[k].at, &round) {
                round.throw(throws[k]);
                k += 1;
            }
            round.step();
            guard += 1;
        }
        round
    }

    /// A whole match from its rounds' records, played again: None if any round's throws are refused or it
    /// doesn't come out as recorded.
    pub fn replay(players: usize, rules: Physics, keeps: bool, rounds: &[Record]) -> Option<Game> {
        let mut g = Game::new(players, rules, keeps);
        for rec in rounds {
            let round = Game::play(g.players, rules, rec);
            if round.throws.len() != rec.throws.len()
                || round.gave_up.len() != rec.gave_up.len()
                || round.outcome != rec.outcome
            {
                return None;
            }
            g.keeps = rec.keeps;
            g.finish(&round);
        }
        g.keeps = keeps;
        Some(g)
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
