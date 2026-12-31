//! The table: one game of shogi between the two seats, each played by a person or by the toy, the pieces
//! in a hand or on their way, and what is heard. Nothing here draws; `scene.rs` draws it as it is.
//!
//! Before anyone touches it the toy plays itself, both sides. A touch starts a game of one's own (the
//! seat touched plays first, 先手); the other seat stays the toy's until someone lifts its pieces on its
//! turn (a touch on them off its turn makes the toy wait a moment on its next, for them to). A piece is lifted by a finger, its moves are marked, and it is set down on one (or tapped, then
//! its square tapped); set down anywhere else it slides home. Where a piece may promote but needn't, both
//! its faces are offered and a touch picks one. A finished game waits for a touch to start the next, the
//! sides swapped, as the Association replays a drawn game (第8条4項).

use crate::engine::Think;
use crate::game::{xy, Color, End, Game, Kind, Move, Piece, Position, Rules, HAND};
use crate::layout::{view, Layout};
use toy_kit::rounds::{Match, Outcome, Play};

/// Where a piece is drawn: on a square, on a stand, or at a point of the table (a finger's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Square(u8),
    Stand(Color, usize),
    Point([f64; 2]),
}

/// A piece on its way, drawn from `from` to `to` between `start` and `start + dur`.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub piece: Piece,
    /// The kind it shows when it gets there (a promoted piece turns over on its way to a stand, a
    /// promoting one on its way to its square).
    pub becomes: Kind,
    pub from: Place,
    pub to: Place,
    pub start: f64,
    pub dur: f64,
    /// How high it is lifted on the way (0 to 1).
    pub lift: f64,
}

impl Motion {
    pub fn done(&self, t: f64) -> bool {
        t >= self.start + self.dur
    }
    /// How far along (0 to 1), eased.
    pub fn along(&self, t: f64) -> f64 {
        let u = ((t - self.start) / self.dur.max(1e-3)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    }
}

/// What the table makes heard (and felt).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// A piece picked up off the wood.
    Lift { pan: f32 },
    /// A piece set down on the board: the snap (how hard, 0 to 1).
    Set { hard: f32, pan: f32 },
    /// A piece laid on a stand.
    Stand { pan: f32 },
    /// A piece turned over (promoted).
    Flip { pan: f32 },
    /// Check: the tsuke beaten on its board.
    Check,
    /// A new game: the clappers (ki) struck.
    Begin,
    /// A game won by the side at this seat: the shamisen.
    Won { seat: usize },
    /// No result (sennichite, an impasse).
    Drawn,
    /// A piece slid home without moving.
    Back { pan: f32 },
}

/// A piece in a person's hand.
#[derive(Clone, Debug)]
pub struct Held {
    pub finger: Option<u64>,
    pub from: Place,
    pub piece: Piece,
    pub at: [f64; 2],
    pub down_at: [f64; 2],
    pub moved: bool,
    /// The moves it may make, from the game's rules.
    pub moves: Vec<Move>,
}

/// A move whose promotion is the player's to choose.
#[derive(Clone, Copy, Debug)]
pub struct Choice {
    pub plain: Move,
    pub seat: usize,
    pub piece: Piece,
}

/// How the table is being played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The toy plays itself; a touch starts a game.
    Show,
    /// People play (one or both seats).
    Play,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    lines: Vec<String>,
    /// The rules the switches show now (the next game's too).
    rules: Rules,
    /// The rules the game began under and each switch since (as `Game::switches`): the game replays
    /// exactly. Older saves have neither: the game began under `rules`.
    #[serde(default)]
    began: Option<Rules>,
    #[serde(default)]
    switched: Vec<(usize, Rules)>,
    bottom: Color,
    human: [bool; 2],
    strength: [usize; 2],
    games: u64,
}

pub struct Table {
    pub game: Game,
    pub rules: Rules,
    /// The colour seat 0 (the bottom edge) plays.
    pub bottom: Color,
    pub human: [bool; 2],
    /// The toy's strength at each seat (0 to 2).
    pub strength: [usize; 2],
    pub mode: Mode,
    pub motions: Vec<Motion>,
    pub held: Option<Held>,
    pub choice: Option<Choice>,
    pub last: Option<Move>,
    /// Games begun since the toy opened (each a new sheet's numbering, and the toy's randomness).
    pub games: u64,
    /// When the game ended (or None while it goes on).
    pub ended: Option<f64>,
    /// When the move to be answered landed (the side to move's figure wakes from then).
    pub turned_at: f64,
    /// Hits due at a time (a snap when a sliding piece lands).
    due: Vec<(f64, Hit)>,
    hits: Vec<Hit>,
    think: Think,
    /// Not before this may the toy move (a moment to see the last move).
    wait_until: f64,
    last_touch: f64,
    /// When each seat's pieces were last touched while it was the toy's and not its move: someone may be
    /// sitting down to take it, so on its next turn the toy waits a moment for them (`COURTED`, `GRACE`).
    courted: [f64; 2],
    pub now: f64,
    pub round: Match,
}

/// How long a moving piece takes to reach its square.
const SLIDE: f64 = 0.34;
/// How long the toy waits after a move when it plays itself, and against a person.
const PAUSE_SHOW: f64 = 0.6;
const PAUSE_PLAY: f64 = 0.45;
/// How long before the table, left alone, goes back to playing itself.
pub const IDLE: f64 = 120.0;
/// How long a touch on the toy's pieces off its turn is remembered, and how long into its turn it then
/// waits for the person to lift one of them before it moves itself.
const COURTED: f64 = 20.0;
const GRACE: f64 = 3.0;

impl Table {
    pub fn new() -> Table {
        let rules = Rules::default();
        Table {
            game: Game::new(rules),
            rules,
            bottom: Color::Black,
            human: [false; 2],
            strength: [1, 1],
            mode: Mode::Show,
            motions: Vec::with_capacity(8),
            held: None,
            choice: None,
            last: None,
            games: 0,
            ended: None,
            turned_at: 0.0,
            due: Vec::with_capacity(8),
            hits: Vec::with_capacity(16),
            think: Think::new(),
            wait_until: 0.3,
            last_touch: f64::NEG_INFINITY,
            courted: [f64::NEG_INFINITY; 2],
            now: 0.0,
            round: Table::fresh_match(),
        }
    }

    /// The match as the kit keeps it (a game is one round; whose turn; the screen reader's score).
    fn fresh_match() -> Match {
        Match::new(toy_kit::rounds::Rules {
            players: 2,
            play: Play::Turns,
            first_to: 1,
            countdown: 0.0,
            point_pause: 0.0,
            won_pause: 1.5,
        })
    }

    pub fn seat_of(&self, c: Color) -> usize {
        usize::from(c != self.bottom)
    }

    pub fn color_of(&self, seat: usize) -> Color {
        if seat == 0 {
            self.bottom
        } else {
            self.bottom.other()
        }
    }

    /// Whether the toy plays the side to move now.
    pub fn toy_to_move(&self) -> bool {
        !self.human[self.seat_of(self.game.pos.side)]
    }

    pub fn take_hits(&mut self) -> Vec<Hit> {
        std::mem::take(&mut self.hits)
    }

    fn hit(&mut self, h: Hit) {
        if self.hits.len() < 32 {
            self.hits.push(h);
        }
    }

    /// Left and right on the screen for a square, -1 to 1 (for the sound).
    pub fn pan_of(&self, sq: u8) -> f32 {
        let (x, y) = xy(sq);
        let (vx, _) = view(self.bottom, x, y);
        (vx as f32 - 4.0) / 5.0
    }

    /// A new game: the pieces gathered and set out again, `first` the seat that plays first.
    pub fn new_game(&mut self, first: usize, t: f64) {
        self.games += 1;
        self.bottom = if first == 0 {
            Color::Black
        } else {
            Color::White
        };
        self.game = Game::new(self.rules);
        self.think.cancel();
        self.think.forget();
        self.held = None;
        self.choice = None;
        self.last = None;
        self.ended = None;
        self.turned_at = t;
        self.motions.clear();
        self.due.clear();
        self.wait_until = t + if self.mode == Mode::Show { 0.4 } else { 0.9 };
        self.hit(Hit::Begin);
        self.round = Table::fresh_match();
        if self.mode == Mode::Play {
            self.round.touch(t);
            if first == 1 {
                self.round.pass();
            }
        }
    }

    /// The rules switched (a switch on the sheet): the game goes on under them.
    pub fn set_rules(&mut self, rules: Rules) {
        self.rules = rules;
        let was = self.game.end();
        self.game.set_rules(rules);
        // what the toy learned under the old rules may be wrong under the new
        self.think.cancel();
        self.think.forget();
        if let Some(h) = self.held.as_mut() {
            let mut p = self.game.pos.clone();
            h.moves = moves_of(&mut p, h.from);
        }
        if let Some(c) = self.choice {
            // the promotion offered may no longer be a choice
            if !self.game.pos.legal_moves().contains(&c.plain) {
                self.choice = None;
            }
        }
        // a switch can end the game (its only way out of check now against the rules)
        if was.is_none() && self.game.end().is_some() {
            self.choice = None;
            self.held = None;
            self.finish(self.now);
        }
    }

    /// The clock moves on; the toy thinks if it is its move (`think` decides how much a call may do).
    pub fn update(&mut self, t: f64, think: &mut dyn FnMut(&mut Think) -> Option<Move>) {
        self.now = t;
        // the match's events are not read (the picture and the sound say whose turn it is)
        let _ = self.round.take_events();
        let (now_due, later): (Vec<_>, Vec<_>) = self.due.drain(..).partition(|d| d.0 <= t);
        self.due = later;
        for (_, h) in now_due {
            self.hit(h);
        }
        self.motions.retain(|m| !m.done(t) || m.start > t);
        if self.mode == Mode::Play && t - self.last_touch > IDLE {
            self.mode = Mode::Show;
            self.human = [false; 2];
            self.held = None;
            self.choice = None;
        }
        if let Some(e) = self.ended {
            if self.mode == Mode::Show && t - e > 5.0 {
                let first = self.seat_of(Color::White);
                self.new_game(first, t);
            }
            return;
        }
        let busy = !self.motions.is_empty() || self.held.is_some() || self.choice.is_some();
        if busy || !self.toy_to_move() || t < self.wait_until {
            return;
        }
        let seat = self.seat_of(self.game.pos.side);
        if self.mode == Mode::Play
            && t - self.courted[seat] < COURTED
            && t < self.turned_at.max(self.courted[seat]) + GRACE
        {
            return;
        }
        if !self.think.busy() {
            let seed = self.games * 1000 + self.game.moves().len() as u64;
            let (keys, checks) = self.game.past();
            self.think.set_past(keys, checks);
            if self.mode == Mode::Show {
                self.think
                    .begin_at(&self.game.pos, crate::engine::SHOW, seed);
            } else {
                self.think.begin(&self.game.pos, self.strength[seat], seed);
            }
        }
        if let Some(m) = think(&mut self.think) {
            self.commit(m, t, true);
        }
    }

    /// Plays a move: into the game, and onto the table as pieces moving (`slide`) or set down where the
    /// finger left them.
    pub fn commit(&mut self, m: Move, t: f64, slide: bool) {
        let before = self.game.pos.clone();
        let Some(piece) = before.mover(m) else { return };
        if !self.game.play(m) {
            return;
        }
        let us = piece.color;
        let pan = self.pan_of(m.to);
        self.round.update(t);
        self.round.pass();
        let from = match m.from {
            crate::game::From::Board(f) => Place::Square(f),
            crate::game::From::Hand(k) => Place::Stand(us, k.hand_index().unwrap_or(0)),
        };
        let becomes = if m.promote {
            piece.kind.promoted().unwrap_or(piece.kind)
        } else {
            piece.kind
        };
        let land = if slide { t + SLIDE } else { t + 0.06 };
        self.motions.push(Motion {
            piece,
            becomes,
            from,
            to: Place::Square(m.to),
            start: t,
            dur: land - t,
            lift: if slide { 1.0 } else { 0.2 },
        });
        if slide {
            self.hit(Hit::Lift { pan });
        }
        let hard = if self.game.pos.in_check() { 1.0 } else { 0.7 };
        self.due.push((land, Hit::Set { hard, pan }));
        if m.promote {
            self.due.push((land + 0.05, Hit::Flip { pan }));
        }
        if let Some(c) = before.at(m.to) {
            if self.rules.drops {
                let i = c.kind.unpromoted().hand_index().unwrap_or(0);
                self.motions.push(Motion {
                    piece: c,
                    becomes: c.kind.unpromoted(),
                    from: Place::Square(m.to),
                    to: Place::Stand(us, i),
                    start: land + 0.1,
                    dur: 0.42,
                    lift: 0.6,
                });
                self.due.push((land + 0.52, Hit::Stand { pan }));
            }
        }
        if self.game.pos.in_check() {
            self.due.push((land + 0.02, Hit::Check));
        }
        self.last = Some(m);
        self.turned_at = land;
        self.wait_until = land
            + match self.mode {
                Mode::Show => PAUSE_SHOW,
                Mode::Play => PAUSE_PLAY,
            };
        self.finish(land);
    }

    /// If the game is over, it ends at `land`: the result heard and counted.
    fn finish(&mut self, land: f64) {
        let Some(e) = self.game.end() else { return };
        self.ended = Some(land);
        let hit = match e.winner() {
            Some(w) => Hit::Won {
                seat: self.seat_of(w),
            },
            None => Hit::Drawn,
        };
        self.round.point(match e.winner() {
            Some(w) => Outcome::Seat(self.seat_of(w)),
            None => Outcome::Draw,
        });
        self.due.push((land + 0.5, hit));
    }

    /// The touch at seat `seat` claims it for a person: it is theirs from now (the toy stops thinking
    /// for it).
    fn claim(&mut self, seat: usize) {
        if !self.human[seat] {
            self.human[seat] = true;
            if self.seat_of(self.game.pos.side) == seat {
                self.think.cancel();
            }
        }
    }

    /// The piece (and where it lies) at a table point, for seat `seat`'s touch.
    pub fn piece_at(&self, l: &Layout, p: [f64; 2]) -> Option<(Place, Piece)> {
        if let Some((vx, vy)) = l.cell_at(p) {
            let (x, y) = view(self.bottom, vx, vy);
            let sq = crate::game::sq_at(x, y)?;
            return self.game.pos.at(sq).map(|q| (Place::Square(sq), q));
        }
        for seat in 0..2 {
            let q = if seat == 0 { p } else { l.mirror(p) };
            let c = self.color_of(seat);
            if let Some(i) = l.stand_hit(q, &self.game.pos.hands[c.index()]) {
                return Some((Place::Stand(c, i), Piece::new(HAND[i], c)));
            }
        }
        None
    }

    /// A finger came down at a table point in seat `seat`'s part of the screen.
    pub fn down(&mut self, l: &Layout, id: u64, p: [f64; 2], seat: usize, t: f64) -> bool {
        self.last_touch = t;
        match self.mode {
            Mode::Show => {
                self.mode = Mode::Play;
                self.human = [false; 2];
                self.human[seat] = true;
                self.new_game(seat, t);
                return true;
            }
            Mode::Play => {}
        }
        if let Some(e) = self.ended {
            if t - e > 1.5 {
                // the next game, the sides swapped
                let first = self.seat_of(Color::White);
                self.new_game(first, t);
            }
            return true;
        }
        if let Some(c) = self.choice.take() {
            self.choose(l, c, p, t);
            return true;
        }
        for s in 0..2 {
            let q = if s == 0 { p } else { l.mirror(p) };
            if l.on_cartouche(q) && !self.human[s] {
                self.strength[s] = (self.strength[s] + 1) % 3;
                self.think.cancel();
                return true;
            }
        }
        // a lifted piece's square tapped: the move
        if let Some(h) = self.held.as_ref().filter(|h| h.finger.is_none()) {
            if let Some(m) = self.move_to(l, h, p) {
                self.held = None;
                self.play_or_choose(m, t, true);
                return true;
            }
        }
        let Some((from, piece)) = self.piece_at(l, p) else {
            self.drop_held(t);
            return false;
        };
        // a person takes the toy's side by lifting its piece on its turn; a touch off its turn only makes
        // the toy wait for them a moment on its next one, so someone alone may touch its pieces to look
        let s = self.seat_of(piece.color);
        if piece.color == self.game.pos.side {
            self.claim(s);
        } else if !self.human[s] {
            self.courted[s] = t;
        }
        if piece.color != self.game.pos.side || !self.motions.is_empty() {
            self.drop_held(t);
            return true;
        }
        let mut pos = self.game.pos.clone();
        let moves = moves_of(&mut pos, from);
        self.held = Some(Held {
            finger: Some(id),
            from,
            piece,
            at: p,
            down_at: p,
            moved: false,
            moves,
        });
        let pan = match from {
            Place::Square(sq) => self.pan_of(sq),
            _ => 0.0,
        };
        self.hit(Hit::Lift { pan });
        true
    }

    /// The move a held piece makes when set down at `p`, if it may go there (the unpromoted one when
    /// both are allowed).
    fn move_to(&self, l: &Layout, h: &Held, p: [f64; 2]) -> Option<Move> {
        let (vx, vy) = l.cell_at(p)?;
        let (x, y) = view(self.bottom, vx, vy);
        let to = crate::game::sq_at(x, y)?;
        let mut fit = h.moves.iter().filter(|m| m.to == to);
        let first = *fit.next()?;
        Some(match fit.next() {
            Some(&second) => {
                if first.promote {
                    second
                } else {
                    first
                }
            }
            None => first,
        })
    }

    fn play_or_choose(&mut self, m: Move, t: f64, slide: bool) {
        let promoting = Move { promote: true, ..m };
        let both = !m.promote && self.game.pos.legal_moves().contains(&promoting);
        if both {
            let piece = self
                .game
                .pos
                .mover(m)
                .unwrap_or(Piece::new(Kind::Pawn, Color::Black));
            self.choice = Some(Choice {
                plain: m,
                seat: self.seat_of(piece.color),
                piece,
            });
        } else {
            self.commit(m, t, slide);
        }
    }

    /// The panel the promotion is chosen on (its middle and half size, table points, seat 0's view):
    /// beside the square on the chooser's side, clear of every piece (`promote.rs`).
    pub fn choice_panel(&self, l: &Layout, c: &Choice) -> ([f64; 2], [f64; 2]) {
        crate::promote::panel(self, l, c)
    }

    /// The two faces offered for a promotion: (promoted, plain) table points, for seat 0's view, the
    /// promoted one on the chooser's left (it is read first).
    pub fn choice_points(&self, l: &Layout, c: &Choice) -> [[f64; 2]; 2] {
        let (mid, _) = self.choice_panel(l, c);
        let dx = l.sq[0] * 0.58 * if c.seat == 0 { -1.0 } else { 1.0 };
        [[mid[0] + dx, mid[1]], [mid[0] - dx, mid[1]]]
    }

    fn choose(&mut self, l: &Layout, c: Choice, p: [f64; 2], t: f64) {
        let [promo, plain] = self.choice_points(l, &c);
        let d = |q: [f64; 2]| (q[0] - p[0]).hypot(q[1] - p[1]);
        let m = if d(promo) < d(plain) && d(promo) < l.sq[0] * 1.1 {
            Move {
                promote: true,
                ..c.plain
            }
        } else {
            c.plain
        };
        self.commit(m, t, false);
    }

    fn drop_held(&mut self, _t: f64) {
        if let Some(h) = self.held.take() {
            if h.moved || h.finger.is_none() {
                self.hit(Hit::Back { pan: 0.0 });
            }
        }
    }

    pub fn moved(&mut self, l: &Layout, id: u64, p: [f64; 2]) {
        if let Some(h) = self.held.as_mut().filter(|h| h.finger == Some(id)) {
            h.at = p;
            if (p[0] - h.down_at[0]).hypot(p[1] - h.down_at[1]) > l.sq[0] * 0.25 {
                h.moved = true;
            }
        }
    }

    pub fn up(&mut self, l: &Layout, id: u64, p: [f64; 2], t: f64) {
        self.last_touch = t;
        let Some(h) = self.held.take() else { return };
        if h.finger != Some(id) {
            self.held = Some(h);
            return;
        }
        if !h.moved {
            // a tap: the piece stays lifted, its moves marked, till a square is tapped
            self.held = Some(Held { finger: None, ..h });
            return;
        }
        match self.move_to(l, &h, p) {
            Some(m) => self.play_or_choose(m, t, false),
            None => {
                self.motions.push(Motion {
                    piece: h.piece,
                    becomes: h.piece.kind,
                    from: Place::Point(p),
                    to: h.from,
                    start: t,
                    dur: 0.22,
                    lift: 0.3,
                });
                self.hit(Hit::Back { pan: 0.0 });
            }
        }
    }

    /// A finger lost (the toy paused): what it held goes home.
    pub fn cancel(&mut self) {
        self.held = None;
    }

    pub fn save(&self) -> String {
        serde_json::to_string(&Saved {
            lines: self.game.lines(),
            rules: self.rules,
            began: Some(self.game.began()),
            switched: self.game.switches().to_vec(),
            bottom: self.bottom,
            human: self.human,
            strength: self.strength,
            games: self.games,
        })
        .unwrap_or_default()
    }

    /// The table from a save; nothing changes if it isn't a whole one, or its moves aren't a game.
    pub fn restore(&mut self, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        if s.lines.len() > 2000 || s.switched.len() > 2000 {
            return;
        }
        let began = s.began.unwrap_or(s.rules);
        let Some(mut g) = Game::from_record(began, &s.switched, &s.lines) else {
            return;
        };
        g.set_rules(s.rules);
        self.rules = s.rules;
        self.game = g;
        self.bottom = s.bottom;
        self.human = s.human;
        self.strength = s.strength.map(|x| x.min(2));
        self.games = s.games % 1_000_000;
        self.mode = if s.human.iter().any(|&h| h) {
            Mode::Play
        } else {
            Mode::Show
        };
        self.last = self.game.moves().last().copied();
        self.motions.clear();
        self.due.clear();
        self.held = None;
        self.choice = None;
        self.think.cancel();
        self.think.forget();
        self.last_touch = self.now;
        self.turned_at = self.now;
        self.wait_until = self.now + PAUSE_PLAY;
        // the match as it stands: the turn the side to move's, the result counted if it is over
        self.round = Table::fresh_match();
        self.ended = None;
        if self.mode == Mode::Play {
            self.round.touch(self.now);
            if self.seat_of(self.game.pos.side) == 1 {
                self.round.pass();
            }
        }
        if self.game.end().is_some() {
            self.ended = Some(self.now);
            let e = self.game.end();
            self.round.point(match e.and_then(|e| e.winner()) {
                Some(w) => Outcome::Seat(self.seat_of(w)),
                None => Outcome::Draw,
            });
        }
    }

    /// The score for the screen reader and the end, if over.
    pub fn end(&self) -> Option<End> {
        self.game.end()
    }
}

impl Default for Table {
    fn default() -> Table {
        Table::new()
    }
}

/// The moves a piece lying at `from` may make in `pos`.
fn moves_of(pos: &mut Position, from: Place) -> Vec<Move> {
    pos.legal_moves()
        .into_iter()
        .filter(|m| match (from, m.from) {
            (Place::Square(s), crate::game::From::Board(f)) => s == f,
            (Place::Stand(_, i), crate::game::From::Hand(k)) => k.hand_index() == Some(i),
            _ => false,
        })
        .collect()
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
