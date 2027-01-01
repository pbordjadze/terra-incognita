//! The game: a day of messages across the ravine. Each turn someone whistles a word (the shepherd across
//! the ravine, you, or a friend on their own phone) and everyone else picks it from three cards. A message
//! understood brings a goat up to your side; a day is `TURNS` messages, and at dusk the goats are counted.
//! The words grow longer day by day.
//!
//! One phone keeps the game (alone, yours; together, the lowest seat: `Line::keeper`) and sends it to the
//! others a few times a second; the others follow it, sending only what their own finger does (a whistle's
//! start, its end, a guess). Everything here is plain data, so a friend's copy can be checked and taken.

use crate::words::{self, Rng, WORDS};
use serde::{Deserialize, Serialize};

/// The seat that is the shepherd across the ravine (no phone's).
pub const SHEPHERD: u8 = 255;
/// Messages in a day.
pub const TURNS: u8 = 6;
/// When the shepherd starts to whistle, into his turn (s).
pub const SHEP_AT: f64 = 1.2;
/// How long the cards wait after a whistle ends (s).
pub const GUESS_WAIT: f64 = 7.0;
/// How long a turn waits for its whistler to begin (s): then it passes.
pub const BEGIN_WAIT: f64 = 14.0;
/// The longest a whistle may run (s).
pub const LONGEST: f64 = 8.0;
/// How long the answer shows (s), and the dusk's count.
pub const REVEAL: f64 = 3.6;
pub const DUSK: f64 = 7.0;
/// The most guesses kept (one a seat), and words remembered so a day doesn't repeat one.
const MOST_GUESSES: usize = 9;
const RECENT: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// someone whistles, the others pick a card
    Listen,
    /// the answer shows
    Reveal,
    /// the day's goats are counted
    Dusk,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub day: u32,
    /// every turn's number, never reused (so a late message names the turn it was for)
    pub turn: u32,
    /// the turn's place in the day, 0..TURNS
    pub of_day: u8,
    /// who whistles: a seat, or `SHEPHERD`
    pub who: u8,
    pub word: u16,
    /// the three cards, and which is the word
    pub ch: [u16; 3],
    pub at: u8,
    pub phase: Phase,
    /// seconds into the phase
    pub clock: f64,
    /// when the whistle began (phase seconds), once it has
    pub began: Option<f64>,
    /// how long the whistle is (s), once known
    pub len: f64,
    pub done: bool,
    /// each guess: the seat and its card
    pub guesses: Vec<(u8, u8)>,
    /// today's goats, and the most a day has brought
    pub goats: u8,
    pub best: u8,
    /// the turn's outcome, while it shows
    pub got: Option<bool>,
    recent: Vec<u16>,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let mut g = Game {
            day: 0,
            turn: 0,
            of_day: 0,
            who: SHEPHERD,
            word: 0,
            ch: [0, 1, 2],
            at: 0,
            phase: Phase::Listen,
            clock: 0.0,
            began: None,
            len: 0.0,
            done: false,
            guesses: Vec::new(),
            goats: 0,
            best: 0,
            got: None,
            recent: Vec::new(),
        };
        g.deal(seed);
        g
    }

    /// The tier of the words for this turn: longer as the day goes on and day by day.
    fn tier(&self) -> u8 {
        (self.day + u32::from(self.of_day >= TURNS / 2)).min(3) as u8
    }

    /// Picks the turn's word and cards.
    fn deal(&mut self, seed: u64) {
        let mut rng = Rng::new(seed ^ (u64::from(self.turn) << 20) ^ u64::from(self.day));
        let pool = words::of_tier(self.tier());
        let fresh: Vec<usize> = pool
            .iter()
            .copied()
            .filter(|w| !self.recent.contains(&(*w as u16)))
            .collect();
        let from = if fresh.is_empty() { &pool } else { &fresh };
        let word = from[rng.below(from.len())];
        let (at, ch) = words::choices(word, &mut rng);
        self.word = word as u16;
        self.ch = ch.map(|c| c as u16);
        self.at = at as u8;
        self.recent.push(self.word);
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
    }

    /// The shepherd's whistle this turn: the word, said his way (the same on every phone).
    pub fn shepherd_track(&self, r: words::Rules) -> Vec<f32> {
        let mut rng = Rng::new(u64::from(self.turn) * 31 + 7);
        let m = words::Manner {
            pace: 1.05 + 0.12 * rng.signed(),
            wander: 0.035,
            seed: u64::from(self.turn),
        };
        let w = WORDS[usize::from(self.word).min(WORDS.len() - 1)];
        words::sample(&words::keys(&words::sounds(w.es), r, m, 0.0))
    }

    /// Who may guess now: everyone here but the whistler (alone, with you whistling, the shepherd).
    pub fn guessers(&self, here: &[u8]) -> Vec<u8> {
        let mut g: Vec<u8> = here.iter().copied().filter(|s| *s != self.who).collect();
        if self.who != SHEPHERD && here.len() <= 1 {
            g.push(SHEPHERD);
        }
        g
    }

    /// A seat's guess (the first counts).
    pub fn guess(&mut self, seat: u8, c: u8) -> bool {
        if self.phase != Phase::Listen
            || c > 2
            || seat == self.who
            || self.guesses.iter().any(|(s, _)| *s == seat)
            || self.guesses.len() >= MOST_GUESSES
        {
            return false;
        }
        self.guesses.push((seat, c));
        true
    }

    /// The whistler began (the keeper's clock now).
    pub fn begin(&mut self) {
        if self.phase == Phase::Listen && self.began.is_none() {
            self.began = Some(self.clock);
        }
    }

    /// The whistler finished, `len` seconds of whistle.
    pub fn finish(&mut self, len: f64) {
        if self.phase == Phase::Listen && !self.done {
            self.begin();
            self.len = len.clamp(0.0, LONGEST);
            self.done = true;
        }
    }

    /// The keeper's clock: `dt` seconds on, with these seats here; `seed` deals the next words.
    pub fn step(&mut self, dt: f64, here: &[u8], seed: u64, r: words::Rules) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.5)
        } else {
            0.0
        };
        self.clock += dt;
        match self.phase {
            Phase::Listen => self.listen(here, r),
            Phase::Reveal if self.clock > REVEAL => self.next(here, seed),
            Phase::Dusk if self.clock > DUSK => {
                self.day = self.day.saturating_add(1);
                self.of_day = 0;
                self.goats = 0;
                self.start_turn(here, seed);
            }
            _ => {}
        }
    }

    fn listen(&mut self, here: &[u8], r: words::Rules) {
        if self.who == SHEPHERD {
            if self.began.is_none() && self.clock >= SHEP_AT {
                self.began = Some(SHEP_AT);
                self.len = words::seconds(&self.shepherd_track(r)) as f64;
            }
            if let Some(b) = self.began {
                self.done |= self.clock >= b + self.len;
            }
        } else if !here.contains(&self.who) && self.began.is_none() {
            // the whistler went before beginning: the shepherd takes the turn
            self.who = SHEPHERD;
            self.clock = 0.0;
            self.guesses.clear();
            return;
        } else if let Some(b) = self.began {
            // a whistler whose end never came (their line dropped) is over at the longest
            if self.clock > b + LONGEST + 1.0 {
                self.finish(LONGEST);
            }
        }
        let guessers = self.guessers(here);
        let all = !guessers.is_empty()
            && guessers
                .iter()
                .all(|s| self.guesses.iter().any(|(g, _)| g == s));
        let over = match self.began {
            Some(b) => self.done && (all || self.clock > b + self.len + GUESS_WAIT),
            None => self.clock > BEGIN_WAIT,
        };
        if over {
            let right = self.guesses.iter().filter(|(_, c)| *c == self.at).count();
            let got = right > 0 && right * 2 >= self.guesses.len();
            self.got = Some(got);
            if got {
                self.goats = self.goats.saturating_add(1).min(TURNS);
            }
            self.phase = Phase::Reveal;
            self.clock = 0.0;
        }
    }

    fn next(&mut self, here: &[u8], seed: u64) {
        self.of_day += 1;
        if self.of_day >= TURNS {
            self.best = self.best.max(self.goats);
            self.phase = Phase::Dusk;
            self.clock = 0.0;
            self.got = None;
            return;
        }
        self.start_turn(here, seed);
    }

    fn start_turn(&mut self, here: &[u8], seed: u64) {
        self.turn = self.turn.wrapping_add(1);
        let mut order = vec![SHEPHERD];
        order.extend(here.iter().copied());
        self.who = order[self.turn as usize % order.len()];
        self.phase = Phase::Listen;
        self.clock = 0.0;
        self.began = None;
        self.len = 0.0;
        self.done = false;
        self.guesses.clear();
        self.got = None;
        self.deal(seed);
    }

    /// Who whistles which word in the next `turns` turns, with these seats here and nobody coming or going
    /// (for the plans: tools/toys/silbo).
    pub fn preview(&self, here: &[u8], seed: u64, turns: usize) -> Vec<Game> {
        let mut g = self.clone();
        let mut out = vec![g.clone()];
        for _ in 1..turns {
            g.of_day += 1;
            if g.of_day >= TURNS {
                g.day += 1;
                g.of_day = 0;
            }
            g.start_turn(here, seed);
            out.push(g.clone());
        }
        out
    }

    /// Takes up where a saved game left off: its day, its best, and its count of turns (so the words go on
    /// from there), dealing afresh.
    pub fn resume(&mut self, day: u32, best: u8, turn: u32, seed: u64) {
        self.day = day.min(10_000);
        self.best = best.min(TURNS);
        self.turn = turn;
        self.of_day = 0;
        self.goats = 0;
        self.who = SHEPHERD;
        self.phase = Phase::Listen;
        self.clock = 0.0;
        self.began = None;
        self.done = false;
        self.guesses.clear();
        self.got = None;
        self.deal(seed);
    }

    /// Seats renumbered (a phone that was `from` is now `to`, and those not in `keep` have gone).
    pub fn reseat(&mut self, from: u8, to: u8, keep: &[u8]) {
        let map = |s: u8| if s == from { to } else { s };
        self.who = map(self.who);
        for g in &mut self.guesses {
            g.0 = map(g.0);
        }
        self.guesses
            .retain(|(s, _)| *s == SHEPHERD || keep.contains(s));
    }

    /// A game from a friend, made safe: every number in its range, else None.
    pub fn checked(mut self) -> Option<Game> {
        let n = WORDS.len() as u16;
        if !(self.cards_ok(n) && self.numbers_ok()) {
            return None;
        }
        self.recent.retain(|w| *w < n);
        Some(self)
    }

    /// The word and three different cards, the word among them.
    fn cards_ok(&self, n: u16) -> bool {
        self.word < n
            && self.ch.iter().all(|c| *c < n)
            && self.ch[0] != self.ch[1]
            && self.ch[1] != self.ch[2]
            && self.ch[0] != self.ch[2]
            && self.at < 3
            && self.ch[usize::from(self.at)] == self.word
    }

    /// The clocks, counts and lists in their ranges.
    fn numbers_ok(&self) -> bool {
        let time = |x: f64| x.is_finite() && (0.0..=600.0).contains(&x);
        self.of_day < TURNS
            && self.day < 100_000
            && time(self.clock)
            && self.len.is_finite()
            && (0.0..=LONGEST).contains(&self.len)
            && self.began.is_none_or(time)
            && self.guesses.len() <= MOST_GUESSES
            && self.guesses.iter().all(|(_, c)| *c < 3)
            && self.goats <= TURNS
            && self.best <= TURNS
            && self.recent.len() <= RECENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(g: &mut Game, secs: f64, here: &[u8]) {
        for _ in 0..(secs * 20.0) as usize {
            g.step(0.05, here, 9, words::Rules::default());
        }
    }

    #[test]
    fn alone_the_shepherd_whistles_then_you() {
        let mut g = Game::new(1);
        assert_eq!(g.who, SHEPHERD);
        run(&mut g, 2.0, &[0]);
        assert!(g.began.is_some());
        let len = g.len;
        run(&mut g, len, &[0]);
        assert!(g.guess(0, g.at));
        run(&mut g, 0.2, &[0]);
        assert_eq!(g.phase, Phase::Reveal);
        assert_eq!(g.got, Some(true));
        assert_eq!(g.goats, 1);
        run(&mut g, REVEAL + 0.1, &[0]);
        assert_eq!((g.phase, g.who, g.of_day), (Phase::Listen, 0, 1));
    }

    #[test]
    fn a_turn_nobody_begins_passes_and_a_day_ends_at_dusk() {
        let mut g = Game::new(2);
        for _ in 0..TURNS {
            run(&mut g, BEGIN_WAIT + GUESS_WAIT + 4.0 + REVEAL + 1.0, &[0]);
        }
        assert!(
            g.phase == Phase::Dusk || g.day == 1,
            "{:?} {}",
            g.phase,
            g.day
        );
        run(&mut g, DUSK + 1.0, &[0]);
        assert_eq!(g.day, 1);
        assert_eq!(g.goats, 0);
    }

    #[test]
    fn a_friend_who_leaves_before_whistling_hands_the_turn_to_the_shepherd() {
        let mut g = Game::new(3);
        g.who = 1;
        run(&mut g, 1.0, &[0, 1]);
        assert_eq!(g.who, 1);
        run(&mut g, 0.1, &[0]);
        assert_eq!(g.who, SHEPHERD);
    }

    #[test]
    fn a_mangled_game_is_refused() {
        let g = Game::new(4);
        let mut bad = g.clone();
        bad.at = 7;
        assert!(bad.checked().is_none());
        let mut bad = g.clone();
        bad.clock = f64::NAN;
        assert!(bad.checked().is_none());
        assert!(g.checked().is_some());
    }

    #[test]
    fn a_game_fits_in_one_message() {
        let mut g = Game::new(5);
        for s in 0..9 {
            g.guesses.push((s, 2));
        }
        let t = serde_json::to_string(&g).unwrap_or_default();
        assert!(t.len() < 700, "{}", t.len());
    }
}
