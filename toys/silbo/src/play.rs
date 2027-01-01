//! One phone's side of the game: its own whistle (the finger's line, recorded and sent), the whistle it
//! hears (the shepherd's, made here from the word; a friend's, as it arrives), its guess, and the line to the
//! friends (`toy_kit::together::Line`). The keeper runs the game (game.rs); the others follow its word.

use crate::game::{Game, Phase, SHEPHERD};
use crate::net::{self, Msg};
use crate::scene::ARRIVE;
use crate::words::{self, Rules, MAX, RATE, SILENT, WORDS};
use toy_kit::together::{Line, News};

/// How far behind its arrival a friend's whistle is played (s): the time the sound takes to cross the
/// ravine, much shortened (a real two kilometres takes about six seconds), and a cushion for the line's lag.
pub const ACROSS: f64 = 0.45;
/// The words' seed: every phone deals the same, from the turn's number (a saved game goes on from its own).
pub const SEED: u64 = 0x5115_0601;
/// How often the keeper sends the game, and a phone its whistle and its unanswered words (s).
const STATE_EVERY: f64 = 0.33;
const POINTS_EVERY: f64 = 0.2;
const AGAIN_EVERY: f64 = 0.5;

/// What happened this update, for the pictures and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// a friend came into the room, or went
    Came(u8),
    Went(u8),
    /// we are alone again, or in a room
    Alone,
    Joined,
}

/// A whistle's window for a word whose book line lasts `secs`: room to begin late and run slow.
pub fn span_of(secs: f64) -> f64 {
    (secs * 1.3 + 0.4).clamp(1.4, crate::game::LONGEST)
}

/// A whistle's front on its way across (`Play::flight`).
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub v: f32,
    pub pitch: f32,
    pub landed: Option<f32>,
}

pub struct Play {
    pub game: Game,
    seed: u64,
    pub rules: Rules,
    /// my seat (0 alone)
    pub me: u8,
    /// the seats here, mine too
    pub here: Vec<u8>,
    // my whistle this turn
    pub mine: Vec<f32>,
    pub mine_n: usize,
    mine_t0: Option<f64>,
    mine_turn: u32,
    mine_sent: usize,
    pub mine_done: bool,
    pub mine_len: f64,
    /// when my whistle's window closed (its front reached the listener)
    pub mine_end: Option<f64>,
    /// the finger's height at the last update (None: lifted)
    mine_last: Option<f32>,
    /// the finger's height while it whistles (0..1)
    pub finger: Option<f32>,
    // the whistle I hear from a friend
    pub heard: Vec<f32>,
    heard_turn: u32,
    pub heard_t0: Option<f64>,
    // the book's line and the shepherd's, for this turn's word
    pub book: Vec<f32>,
    pub shep: Vec<f32>,
    made_for: Option<(u32, u16, bool, bool)>,
    /// my guess this turn, and when I last sent it
    pub guess: Option<(u32, u8)>,
    guess_sent: f64,
    done_sent: f64,
    state_sent: f64,
    points_sent: f64,
    /// a room just joined: take the keeper's game when it comes
    adopt: bool,
    last: Option<(u32, Phase)>,
    /// how far the sound of this turn's whistle has gone (samples of its line), on into the answer, so its
    /// line fades behind it to the end (`scene::line`)
    pub head: f32,
    /// how far the whole line has been carried on since it was over (samples), and where the sound was then
    pub carry: f32,
    over_head: Option<f32>,
    pub t: f64,
}

impl Play {
    pub fn new(seed: u64) -> Play {
        Play {
            game: Game::new(seed),
            seed,
            rules: Rules::default(),
            me: 0,
            here: vec![0],
            mine: vec![SILENT; MAX],
            mine_n: 0,
            mine_t0: None,
            mine_turn: u32::MAX,
            mine_sent: 0,
            mine_done: false,
            mine_len: 0.0,
            mine_end: None,
            mine_last: None,
            finger: None,
            heard: vec![SILENT; MAX],
            heard_turn: u32::MAX,
            heard_t0: None,
            book: Vec::new(),
            shep: Vec::new(),
            made_for: None,
            guess: None,
            guess_sent: -10.0,
            done_sent: -10.0,
            state_sent: -10.0,
            points_sent: -10.0,
            adopt: false,
            last: None,
            head: 0.0,
            carry: 0.0,
            over_head: None,
            t: 0.0,
        }
    }

    /// Where the word's book line starts (samples): its leading silence.
    pub fn lead(&self) -> usize {
        self.book.iter().position(|v| *v >= 0.0).unwrap_or(0)
    }

    /// The whistle's window, the word's book length and a little more (s).
    pub fn span(&self) -> f64 {
        span_of(words::seconds(&self.book) as f64)
    }

    pub fn my_turn(&self) -> bool {
        self.game.who == self.me && self.game.phase == Phase::Listen
    }

    /// Whether I'm to pick a card now.
    pub fn picking(&self) -> bool {
        self.game.phase == Phase::Listen
            && self.game.who != self.me
            && self.game.began.is_some()
            && self.guess.is_none_or(|(n, _)| n != self.game.turn)
    }

    /// The line I'm hearing from across the ravine this turn, and how far into it (samples).
    pub fn hearing(&self) -> Option<(&[f32], usize)> {
        let g = &self.game;
        if g.who == self.me || g.phase == Phase::Dusk {
            return None;
        }
        if g.who == SHEPHERD {
            let b = g.began?;
            let i = ((g.clock - b).max(0.0) * RATE as f64) as usize;
            let i = if g.phase == Phase::Listen {
                i
            } else {
                self.shep.len()
            };
            return Some((&self.shep, i.min(self.shep.len())));
        }
        let t0 = self.heard_t0?;
        let i = ((self.t - t0 - ACROSS).max(0.0) * RATE as f64) as usize;
        let i = if g.phase == Phase::Listen { i } else { MAX };
        Some((&self.heard, i.min(MAX)))
    }

    /// Whether this turn's whistle, mine or the one across, is over: begun, and nothing more of it to come.
    fn whistle_over(&self) -> bool {
        if self.game.who == self.me {
            return self.mine_done;
        }
        self.hearing().is_some_and(|(tr, i)| {
            let i = i.min(tr.len());
            tr[..i].iter().any(|v| *v >= 0.0) && !tr[i..].iter().any(|v| *v >= 0.0)
        })
    }

    /// Whether a whistle from across is sounding now: begun, and with more of it still to come.
    pub fn sounding(&self) -> bool {
        self.game.phase == Phase::Listen
            && self.hearing().is_some_and(|(tr, i)| {
                i > 0 && tr[..i].iter().any(|v| *v >= 0.0) && tr[i..].iter().any(|v| *v >= 0.0)
            })
    }

    /// Where this turn's whistle has got to on its way across, while it is listened for: how far through
    /// its window (`scene::along` puts that on the way; `ARRIVE` is the listener's ear), the pitch at its front (or `SILENT` past the
    /// word's end, when only the sound is still flying), and how long since it reached the ear (s).
    pub fn flight(&self) -> Option<Flight> {
        let g = &self.game;
        if g.phase != Phase::Listen {
            return None;
        }
        let span = (self.span() * f64::from(RATE)).max(1.0) as f32;
        if g.who == self.me {
            self.mine_t0?;
            // after the window closes the sound flies on, at the same pace, to the ear
            let on = self
                .mine_end
                .map_or(0.0, |e| (self.t - e) as f32 * RATE / span);
            let v = self.mine_n as f32 / span + on;
            let pitch = if on > 0.0 {
                SILENT
            } else {
                self.mine[..self.mine_n.min(MAX)]
                    .last()
                    .copied()
                    .unwrap_or(SILENT)
            };
            let landed = (v >= ARRIVE).then(|| (v - ARRIVE) * span / RATE);
            return Some(Flight { v, pitch, landed });
        }
        let (track, upto) = self.hearing()?;
        if !track[..upto].iter().any(|v| *v >= 0.0) {
            return None;
        }
        // the shepherd's sound flies on past his track's end, as a friend's does past their last point
        let upto = match g.began {
            Some(b) if g.who == SHEPHERD => ((g.clock - b).max(0.0) * f64::from(RATE)) as usize,
            _ => upto,
        };
        let v = upto as f32 / span;
        let pitch = track.get(upto.saturating_sub(1)).copied().unwrap_or(SILENT);
        let landed = (v >= ARRIVE).then(|| (v - ARRIVE) * span / RATE);
        Some(Flight { v, pitch, landed })
    }

    /// The turn's lines, made again when the turn, its word or the rules change.
    fn make_lines(&mut self) {
        let key = (
            self.game.turn,
            self.game.word,
            self.rules.vowels,
            self.rules.consonants,
        );
        if self.made_for == Some(key) {
            return;
        }
        self.made_for = Some(key);
        let w = WORDS[usize::from(self.game.word).min(WORDS.len() - 1)];
        self.book = words::line(w.es, self.rules);
        self.shep = self.game.shepherd_track(self.rules);
    }

    /// A card tapped.
    pub fn pick(&mut self, line: &mut Line, c: u8) -> bool {
        if !self.picking() || c > 2 {
            return false;
        }
        self.guess = Some((self.game.turn, c));
        if line.keeper() {
            self.game.guess(self.me, c);
        } else {
            line.send(
                Msg::Guess {
                    n: self.game.turn,
                    c,
                }
                .text(),
            );
            self.guess_sent = self.t;
        }
        true
    }

    /// The finger, as a height (or lifted).
    pub fn set_finger(&mut self, h: Option<f32>) {
        self.finger = h.map(|h| h.clamp(0.0, 1.0));
    }

    pub fn update(&mut self, line: &mut Line, t: f64, dt: f64) -> Vec<Ev> {
        self.t = t;
        let ev = self.news(line);
        for m in line.take() {
            if let Some(msg) = Msg::read(&m.text) {
                self.got(line, m.from, msg);
            }
        }
        let keeper = line.keeper();
        if keeper {
            self.game.step(dt, &self.here, self.seed, self.rules);
        } else {
            // a follower's clock runs on between the keeper's words
            self.game.clock += dt.clamp(0.0, 0.5);
        }
        let now = (self.game.turn, self.game.phase);
        if self.last != Some(now) {
            self.last = Some(now);
            self.state_sent = -10.0;
        }
        self.make_lines();
        self.whistle(line);
        self.shepherd_hears();
        self.say(line);
        let span = (self.span() * f64::from(RATE)).max(1.0) as f32;
        self.head = match self.flight() {
            Some(fl) => fl.v * span,
            None if self.game.phase == Phase::Reveal => {
                self.head + dt.clamp(0.0, 0.5) as f32 * RATE
            }
            None => 0.0,
        };
        // once nothing more of it is to come, the whole line goes on across from where it is, at the
        // sound's pace, to fade at the ear (`scene::line`)
        if self.whistle_over() {
            let at = *self.over_head.get_or_insert(self.head);
            self.carry = (self.head - at).max(0.0);
        } else {
            self.over_head = None;
            self.carry = 0.0;
        }
        ev
    }

    fn news(&mut self, line: &mut Line) -> Vec<Ev> {
        let mut ev = Vec::new();
        for n in line.take_news() {
            match n {
                News::Joined(seat) => {
                    let old = self.me;
                    self.me = seat;
                    self.game.reseat(old, seat, line.here());
                    self.adopt = !line.keeper();
                    ev.push(Ev::Joined);
                }
                News::Came(s) => ev.push(Ev::Came(s)),
                News::Went(s) => ev.push(Ev::Went(s)),
                News::Parted => {
                    let old = self.me;
                    self.me = 0;
                    self.game.reseat(old, 0, &[0]);
                    self.adopt = false;
                    ev.push(Ev::Alone);
                }
            }
        }
        self.here = if line.with_friends() {
            line.here().to_vec()
        } else {
            vec![self.me]
        };
        if let Some(me) = line.me() {
            self.me = me;
        }
        ev
    }

    fn got(&mut self, line: &Line, from: u8, m: Msg) {
        let g = &mut self.game;
        match m {
            Msg::State { g: theirs } => {
                // only the keeper (the lowest seat here) keeps the game; a phone just in takes it whole
                if (self.adopt || !line.keeper()) && Some(from) == line.here().first().copied() {
                    self.adopt = false;
                    *g = theirs;
                }
            }
            Msg::Points { n, i, v } => {
                if n == g.turn && from == g.who {
                    if self.heard_turn != n {
                        self.heard_turn = n;
                        self.heard.fill(SILENT);
                        self.heard_t0 = None;
                    }
                    self.heard_t0.get_or_insert(self.t);
                    net::put(&mut self.heard, usize::from(i), &v);
                }
            }
            Msg::Begin { n } if line.keeper() && n == g.turn && from == g.who => g.begin(),
            Msg::Done { n, len } if line.keeper() && n == g.turn && from == g.who => g.finish(len),
            Msg::Guess { n, c } if line.keeper() && n == g.turn => {
                g.guess(from, c);
            }
            _ => {}
        }
    }

    /// My whistle: the finger's height recorded `RATE` times a second, from its first touch through the window.
    fn whistle(&mut self, line: &mut Line) {
        if self.mine_turn != self.game.turn {
            self.mine_turn = self.game.turn;
            self.mine.fill(SILENT);
            self.mine_n = 0;
            self.mine_t0 = None;
            self.mine_sent = 0;
            self.mine_done = false;
            self.mine_len = 0.0;
            self.mine_end = None;
        }
        if !self.my_turn() || self.mine_done {
            return;
        }
        if self.mine_t0.is_none() && self.finger.is_some() {
            // the whistle is timed from where the book's line starts, so the two lie together
            let lead = self.lead();
            self.mine_t0 = Some(self.t - lead as f64 / RATE as f64);
            self.mine_n = lead;
            self.mine_last = None;
            if line.keeper() {
                self.game.begin();
            } else {
                line.send(Msg::Begin { n: self.game.turn }.text());
            }
        }
        let Some(t0) = self.mine_t0 else { return };
        let span = self.span();
        let to = (((self.t - t0).min(span)) * RATE as f64) as usize;
        // the finger since the last update, slid between where it was and where it is
        let (from, to) = (self.mine_n, to.min(MAX));
        for k in from..to {
            let u = (k + 1 - from) as f32 / (to - from) as f32;
            self.mine[k] = match (self.mine_last, self.finger) {
                (Some(a), Some(b)) => a + (b - a) * u,
                (_, Some(b)) => b,
                (_, None) => SILENT,
            };
        }
        if to > from {
            self.mine_last = self.finger;
        }
        self.mine_n = to.max(from);
        if self.t - t0 >= span {
            self.mine_done = true;
            self.mine_len = span;
            self.mine_end = Some(self.t);
            if line.keeper() {
                self.game.finish(span);
            }
            self.done_sent = -10.0;
        }
    }

    /// Alone, the shepherd listens to my whistle and picks the card it sounds most like.
    fn shepherd_hears(&mut self) {
        let g = &self.game;
        let Some(b) = g.began else { return };
        let waiting = g.phase == Phase::Listen
            && g.who == self.me
            && g.done
            && g.guessers(&self.here).contains(&SHEPHERD)
            && !g.guesses.iter().any(|(s, _)| *s == SHEPHERD)
            && g.clock > b + g.len + 0.9;
        if !waiting {
            return;
        }
        let said = &self.mine[..self.mine_n];
        if !said.iter().any(|x| *x >= 0.0) {
            return;
        }
        let c = (0..3u8)
            .min_by(|&a, &b| {
                let w = |k: u8| words::book(usize::from(g.ch[usize::from(k)]));
                words::unlike(said, &w(a)).total_cmp(&words::unlike(said, &w(b)))
            })
            .unwrap_or(0);
        self.game.guess(SHEPHERD, c);
    }

    /// What this phone sends now: the game (keeper), the whistle's new points, and unanswered words again.
    fn say(&mut self, line: &mut Line) {
        if !line.with_friends() {
            return;
        }
        let turn = self.game.turn;
        if line.keeper() && self.t - self.state_sent > STATE_EVERY {
            self.state_sent = self.t;
            line.send(
                Msg::State {
                    g: self.game.clone(),
                }
                .text(),
            );
        }
        if self.game.who == self.me
            && self.mine_t0.is_some()
            && self.t - self.points_sent > POINTS_EVERY
        {
            self.points_sent = self.t;
            while self.mine_sent + 1 < self.mine_n {
                let to = (self.mine_sent + net::MOST_POINTS * 2).min(self.mine_n & !1);
                if to <= self.mine_sent {
                    break;
                }
                let v = net::points(&self.mine, self.mine_sent, to);
                line.send(
                    Msg::Points {
                        n: turn,
                        i: (self.mine_sent / 2) as u16,
                        v,
                    }
                    .text(),
                );
                self.mine_sent = to;
            }
        }
        if !line.keeper() {
            if self.mine_done && !self.game.done && self.t - self.done_sent > AGAIN_EVERY {
                self.done_sent = self.t;
                line.send(
                    Msg::Done {
                        n: turn,
                        len: self.mine_len,
                    }
                    .text(),
                );
            }
            if let Some((n, c)) = self.guess {
                let shown = self.game.guesses.iter().any(|(s, _)| *s == self.me);
                if n == turn
                    && !shown
                    && self.game.phase == Phase::Listen
                    && self.t - self.guess_sent > AGAIN_EVERY
                {
                    self.guess_sent = self.t;
                    line.send(Msg::Guess { n, c }.text());
                }
            }
        }
    }
}
