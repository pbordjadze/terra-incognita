//! The table: the game being played on it, who plays each side (a person, or the computer at one of its
//! strengths), the computer's arms, a stone held in a finger, stones flying to the lids, and the end:
//! two passes stop the game, the dead stones are estimated and agreed by touch, then counted the
//! Japanese way (the dead stones into the lids, the prisoners filled into the other side's territory,
//! what is left of each territory counted, komi to White). No drawing here: `scene.rs` draws it.

use crate::engine::{Census, Engine, SLICE};
use crate::game::board::{BLACK, CELLS, EMPTY, WHITE};
use crate::game::score::{count, Count, Owner};
use crate::game::{Color, Game, Move, Phase, Rules};
use crate::hand::Arm;
use crate::layout::{Layout, Thing};

/// Who plays a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Side {
    Person,
    /// The computer, at strength 0..=2.
    Engine(u8),
}

/// What a sound or a feel is owed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A stone set on the board: how hard (0 slid quietly, 1 a full thwack), its colour, where (-1..1).
    Click { hard: f32, white: bool, pan: f32 },
    /// Fingers in a bowl, taking a stone (seat).
    Rattle { seat: usize },
    /// Stones dropped into a lid (seat, how many).
    Lid { seat: usize, n: u32 },
    /// A pass laid on the rim (seat).
    Pass { seat: usize },
    /// A stone that may not go there slides back.
    Slide,
    /// A stone filled into territory at the count.
    Fill { white: bool, pan: f32 },
    /// A chain marked dead or alive again at the count.
    Mark,
    /// The count is done: the winner's seat (None for a jigo).
    Result(Option<usize>),
    /// A game begun by a touch.
    Begin,
    /// The incense burner touched: a strength chosen (seat, 0..=2 lit, 3 put out).
    Incense { seat: usize, level: u8 },
}

/// A stone moving between places (screen points), for the picture.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub white: bool,
    pub t: f64,
    pub dur: f64,
    /// Where it lands: a lid (seat), or nothing (it vanishes into a bowl or onto the board).
    pub lid: Option<usize>,
}

/// A stone held in a finger.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub id: u64,
    pub white: bool,
    /// Where the finger is, and the point under the stone (the stone rides a little ahead of the finger).
    pub at: [f64; 2],
    pub over: Option<(usize, usize)>,
    pub down_t: f64,
    pub travelled: f64,
}

/// Where the table is.
pub enum Stage {
    /// The game being played.
    Play,
    /// Stopped by two passes: the dead stones estimated, then marked by touch until both agree.
    Agree {
        census: Option<Box<Census>>,
        dead: Vec<bool>,
        agreed: [bool; 2],
    },
    /// Counting: the dead stones off to the lids, the prisoners filled in, `t` seconds in.
    Count {
        count: Count,
        dead: Vec<bool>,
        fills: Vec<(u16, bool)>,
        t: f64,
        done: bool,
    },
}

/// The most stones in flight at once.
const MOST_FLIGHTS: usize = 64;
/// A finger's stone rides this far ahead of it (points, toward the board's far side for its player),
/// so the finger doesn't hide where it goes.
pub const AHEAD: f64 = 34.0;

pub struct Table {
    pub game: Game,
    pub komi: bool,
    pub sides: [Side; 2],
    pub engine: Engine,
    pub stage: Stage,
    pub arms: [Arm; 2],
    pub held: Option<Held>,
    pub flights: Vec<Flight>,
    pub events: Vec<Event>,
    pub at: Layout,
    /// Passes laid on the rim, by seat, since the last stone.
    pub passes: [u32; 2],
    /// The point the computer's arm is carrying its stone to, and the move.
    carrying: [Option<Move>; 2],
    /// A small wait after each move before the computer's arm moves (seconds).
    wait: f64,
    /// The demo: the computer playing itself until a touch.
    pub demo: bool,
    /// Seconds the table has run.
    pub t: f64,
    /// The last stone set, and when (for its settle).
    pub last_set: Option<(u16, f64)>,
}

/// The seat (0 Black at the bottom, 1 White at the top) of a colour.
pub fn seat(c: Color) -> usize {
    c.index()
}

impl Table {
    pub fn new(at: Layout, seed: u64) -> Table {
        let lines = at.lines;
        Table {
            game: Game::new(lines, Rules::default()),
            komi: true,
            sides: [Side::Engine(1), Side::Engine(1)],
            engine: Engine::new(seed),
            stage: Stage::Play,
            arms: [
                Arm::new(at.seats[0].shoulder),
                Arm::new(at.seats[1].shoulder),
            ],
            held: None,
            flights: Vec::with_capacity(MOST_FLIGHTS),
            events: Vec::with_capacity(32),
            at,
            passes: [0; 2],
            carrying: [None; 2],
            wait: 0.6,
            demo: true,
            t: 0.0,
            last_set: None,
        }
    }

    /// A new game on `lines` lines, keeping who plays each side and the rules.
    pub fn new_game(&mut self, lines: usize) {
        let rules = self.game.rules;
        self.game = Game::new(lines, rules);
        if self.at.lines != self.game.size() {
            self.at = Layout::new(self.at.size, self.game.size());
        }
        self.stage = Stage::Play;
        self.passes = [0; 2];
        self.carrying = [None; 2];
        self.held = None;
        self.engine.forget();
        for a in &mut self.arms {
            a.withdraw();
        }
        self.wait = 0.5;
        self.last_set = None;
    }

    pub fn to_play(&self) -> Color {
        self.game.to_play()
    }

    /// The screen point of a board point.
    pub fn screen(&self, p: u16) -> [f64; 2] {
        let (x, y) = self.game.board.xy(p);
        self.at.point(x, y)
    }

    fn pan(&self, q: [f64; 2]) -> f32 {
        ((q[0] / self.at.size[0].max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32
    }

    fn fly(&mut self, f: Flight) {
        if self.flights.len() < MOST_FLIGHTS {
            self.flights.push(f);
        }
    }

    /// Where in a seat's lid the `k`th stone lies (a heap, the same place for the same stone).
    pub fn in_lid(&self, s: usize, k: u32) -> [f64; 2] {
        let place = &self.at.seats[s];
        let a = (k as f64 * 2.399_963) + s as f64;
        let r = place.r * 0.62 * ((k % 37) as f64 / 37.0).sqrt();
        [place.lid[0] + r * a.cos(), place.lid[1] + r * a.sin()]
    }

    /// Plays `m` for the side to move, with its sounds and its stones' flights; false if illegal.
    pub fn play(&mut self, m: Move, hard: f32) -> bool {
        let mover = self.to_play();
        let s = seat(mover);
        let Ok(done) = self.game.play(m) else {
            return false;
        };
        self.engine.forget();
        match m {
            Move::Pass => {
                self.passes[s] += 1;
                let at = self.at.seats[s].pass;
                self.events.push(Event::Pass { seat: s });
                self.events.push(Event::Click {
                    hard: 0.25,
                    white: mover == Color::White,
                    pan: self.pan(at),
                });
            }
            Move::Play(..) => {
                self.passes = [0; 2];
                let p = self.game.point(m).unwrap_or(0);
                let at = self.screen(p);
                self.last_set = Some((p, self.t));
                self.events.push(Event::Click {
                    hard,
                    white: mover == Color::White,
                    pan: self.pan(at),
                });
                // taken stones go to the taker's lid (a suicide's to the other's)
                let taker = if done.own { 1 - s } else { s };
                let white_taken = if done.own {
                    mover == Color::White
                } else {
                    mover == Color::Black
                };
                let n = done.taken.len() as u32;
                let held = self.game.board.prisoners[taker];
                for (k, q) in done.taken.iter().enumerate() {
                    let from = self.screen(*q);
                    let to = self.in_lid(taker, held.saturating_sub(n) + k as u32);
                    self.fly(Flight {
                        from,
                        to,
                        white: white_taken,
                        t: -(k as f64) * 0.05,
                        dur: 0.55,
                        lid: Some(taker),
                    });
                }
                if n > 0 {
                    self.events.push(Event::Lid { seat: taker, n });
                }
            }
        }
        self.wait = 0.35;
        if self.game.phase() == Phase::Stopped {
            self.stop();
        }
        true
    }

    /// Two passes: the game stops, and the dead stones are estimated.
    pub fn stop(&mut self) {
        let seed = self.game.moves.len() as u64 * 7919 + 1;
        self.stage = Stage::Agree {
            census: Some(Box::new(Census::new(&self.game.board, seed))),
            dead: vec![false; CELLS],
            agreed: [false; 2],
        };
    }

    /// A stone placed by a person's finger at (x, y): played if legal (the side becomes a person's if
    /// it was the computer's); false and a slide back if not.
    pub fn drop_at(&mut self, x: usize, y: usize, hard: f32) -> bool {
        let c = self.to_play();
        let s = seat(c);
        if self.carrying[s].is_some() {
            self.events.push(Event::Slide);
            return false;
        }
        let m = Move::Play(x as u8, y as u8);
        if self.game.legal(m).is_err() {
            self.events.push(Event::Slide);
            return false;
        }
        if let Side::Engine(_) = self.sides[s] {
            self.sides[s] = Side::Person;
            self.arms[s].withdraw();
        }
        self.play(m, hard)
    }

    /// The person on move passes (or, stopped, agrees to the count) by touching their bowl.
    pub fn bowl(&mut self, s: usize) {
        match &mut self.stage {
            Stage::Play => {
                if seat(self.to_play()) == s && self.carrying[s].is_none() {
                    if let Side::Engine(_) = self.sides[s] {
                        self.sides[s] = Side::Person;
                        self.arms[s].withdraw();
                    }
                    self.play(Move::Pass, 0.3);
                } else {
                    self.events.push(Event::Rattle { seat: s });
                }
            }
            Stage::Agree { agreed, census, .. } => {
                if census.is_none() {
                    agreed[s] = true;
                }
                self.events.push(Event::Rattle { seat: s });
            }
            Stage::Count { .. } => self.events.push(Event::Rattle { seat: s }),
        }
    }

    /// The incense touched: the computer's strength for that side, or the side given to a person.
    pub fn incense(&mut self, s: usize) {
        let next = match self.sides[s] {
            Side::Engine(2) => Side::Person,
            Side::Engine(l) => Side::Engine(l + 1),
            Side::Person => Side::Engine(0),
        };
        self.sides[s] = next;
        if next == Side::Person {
            self.arms[s].withdraw();
            self.carrying[s] = None;
        }
        self.engine.forget();
        let level = match next {
            Side::Engine(l) => l,
            Side::Person => 3,
        };
        self.events.push(Event::Incense { seat: s, level });
    }

    /// A touch on a stone while the dead are being agreed: its chain marked dead, or alive again.
    pub fn toggle_dead(&mut self, x: usize, y: usize) {
        let p = self.game.board.at(x, y);
        let b = &self.game.board;
        let c = b.get(p);
        if c != BLACK && c != WHITE {
            return;
        }
        let stones: Vec<u16> = b.chain_stones(p).collect();
        if let Stage::Agree {
            dead,
            agreed,
            census,
        } = &mut self.stage
        {
            if census.is_some() {
                return;
            }
            let now = !dead[p as usize];
            for s in stones {
                dead[s as usize] = now;
            }
            *agreed = [false; 2];
            self.events.push(Event::Mark);
        }
    }

    /// Resumes a stopped game (a stone played on an empty point during the agreement).
    pub fn resume(&mut self) {
        if matches!(self.stage, Stage::Agree { .. }) {
            self.stage = Stage::Play;
            self.game.board.passes = 0;
            self.passes = [0; 2];
        }
    }

    /// Whose turn the computer plays now, if any.
    fn engine_turn(&self) -> Option<(usize, u8)> {
        if !matches!(self.stage, Stage::Play) {
            return None;
        }
        let s = seat(self.to_play());
        match self.sides[s] {
            Side::Engine(l) => Some((s, l)),
            Side::Person => None,
        }
    }

    /// The table moves on by `dt`.
    pub fn step(&mut self, dt: f64) {
        self.t += dt;
        self.step_flights(dt);
        self.wait = (self.wait - dt).max(0.0);
        // the computer's turn: its arm reaches while it thinks, then carries
        if let Some((s, level)) = self.engine_turn() {
            if self.held.is_none() || self.demo {
                if self.wait <= 0.0 && self.arms[s].away() {
                    self.arms[s].reach();
                    self.events.push(Event::Rattle { seat: s });
                }
                if self.carrying[s].is_none() {
                    self.engine.level = level as usize;
                    if let Some(m) = self.engine.think(&self.game, self.komi, SLICE) {
                        self.carrying[s] = Some(m);
                    }
                }
                if let Some(m) = self.carrying[s] {
                    if self.arms[s].waiting() {
                        let to = match self.game.point(m) {
                            Some(p) => self.screen(p),
                            None => self.at.seats[s].pass,
                        };
                        self.arms[s].carry(to);
                    }
                }
            }
        }
        self.step_arms(dt);
        self.step_end(dt);
    }

    fn step_arms(&mut self, dt: f64) {
        for s in 0..2 {
            let place = self.at.seats[s];
            let far = self.at.point(self.at.lines - 1, self.at.lines - 1);
            let near = self.at.point(0, 0);
            let reach = [far, near, self.at.point(0, self.at.lines - 1)]
                .iter()
                .map(|q| (q[0] - place.shoulder[0]).hypot(q[1] - place.shoulder[1]))
                .fold(0.0, f64::max)
                * 1.04;
            let set = self.arms[s].step(dt, place.shoulder, place.bowl, reach);
            if set {
                if let Some(m) = self.carrying[s].take() {
                    let hard = self.hardness(m);
                    if seat(self.to_play()) == s && !self.play(m, hard) {
                        self.engine.forget();
                    }
                }
            }
        }
    }

    /// How hard the computer sets a stone: firmly for a capture or a threat, quietly otherwise ("hand
    /// talk": the manner of a move says something).
    fn hardness(&self, m: Move) -> f32 {
        let Some(p) = self.game.point(m) else {
            return 0.3;
        };
        let b = &self.game.board;
        let c = b.to_play;
        let mut hard: f32 = 0.45;
        for q in b.around(p) {
            let v = b.get(q);
            if v == c.other().cell() {
                let mut libs = Vec::new();
                b.liberties(q, 3, &mut libs);
                if libs.len() <= 2 {
                    hard = hard.max(if libs.len() == 1 { 1.0 } else { 0.8 });
                }
            }
        }
        hard
    }

    fn step_flights(&mut self, dt: f64) {
        for f in &mut self.flights {
            f.t += dt;
        }
        self.flights.retain(|f| f.t < f.dur);
    }

    /// The agreement and the count, run a little each frame.
    fn step_end(&mut self, dt: f64) {
        let sides = self.sides;
        let komi = self.komi;
        match &mut self.stage {
            Stage::Play => {}
            Stage::Agree {
                census,
                dead,
                agreed,
            } => {
                if let Some(c) = census {
                    if c.run(SLICE) {
                        *dead = c.dead();
                        *census = None;
                        self.events.push(Event::Mark);
                    }
                    return;
                }
                for s in 0..2 {
                    if let Side::Engine(_) = sides[s] {
                        agreed[s] = true;
                    }
                }
                if agreed[0] && agreed[1] {
                    let dead = std::mem::take(dead);
                    self.begin_count(dead, komi);
                }
            }
            Stage::Count { t, .. } => {
                *t += dt;
                self.step_count();
            }
        }
    }

    fn begin_count(&mut self, dead: Vec<bool>, komi: bool) {
        let b = &self.game.board;
        let c = count(b, &dead, if komi { crate::game::KOMI } else { 0.0 });
        // the dead stones fly to the lids at once
        let mut lid_n = b.prisoners;
        let mut flights = Vec::new();
        for p in b.points() {
            let v = b.get(p);
            if (v == BLACK || v == WHITE) && dead[p as usize] {
                let taker = if v == BLACK { 1 } else { 0 };
                flights.push((self.screen(p), taker, v == WHITE, lid_n[taker]));
                lid_n[taker] += 1;
            }
        }
        // then the prisoners into the other side's territory, one by one (Black's lid holds White's
        // stones, which fill White's territory)
        let fills = fill_order(b, &c);
        for (k, (from, taker, white, n)) in flights.into_iter().enumerate() {
            let to = self.in_lid(taker, n);
            self.fly(Flight {
                from,
                to,
                white,
                t: -(k as f64) * 0.04,
                dur: 0.5,
                lid: Some(taker),
            });
        }
        self.stage = Stage::Count {
            count: c,
            dead,
            fills,
            t: -0.8,
            done: false,
        };
    }

    fn step_count(&mut self) {
        let Stage::Count {
            count,
            fills,
            t,
            done,
            ..
        } = &mut self.stage
        else {
            return;
        };
        if *done {
            return;
        }
        let k = (*t / 0.07).floor();
        let shown = if k < 0.0 { 0 } else { k as usize };
        if shown >= fills.len() {
            if *t > fills.len() as f64 * 0.07 + 0.6 {
                *done = true;
                let w = count.winner().map(seat);
                self.events.push(Event::Result(w));
            }
            return;
        }
        // a click for each stone as it is filled (at most one a frame is heard)
        let (p, white) = fills[shown];
        let before = ((*t - 1.0 / 60.0) / 0.07).floor();
        if before < k {
            let x = self.game.board.xy(p).0 as f32 / self.game.size().max(1) as f32;
            self.events.push(Event::Fill {
                white,
                pan: x * 2.0 - 1.0,
            });
        }
    }

    /// The stones filled in so far at the count (point, white?), for the picture.
    pub fn filled(&self) -> &[(u16, bool)] {
        match &self.stage {
            Stage::Count { fills, t, .. } => {
                let k = (*t / 0.07).floor();
                let n = if k < 0.0 {
                    0
                } else {
                    (k as usize + 1).min(fills.len())
                };
                &fills[..n]
            }
            _ => &[],
        }
    }

    /// The dead marks, while being agreed or counted.
    pub fn dead(&self) -> Option<&[bool]> {
        match &self.stage {
            Stage::Agree { dead, .. } | Stage::Count { dead, .. } => Some(dead),
            Stage::Play => None,
        }
    }

    /// The count once its filling is done.
    pub fn result(&self) -> Option<&Count> {
        match &self.stage {
            Stage::Count {
                count, done: true, ..
            } => Some(count),
            _ => None,
        }
    }

    /// The count while counting.
    pub fn counting(&self) -> Option<&Count> {
        match &self.stage {
            Stage::Count { count, .. } => Some(count),
            _ => None,
        }
    }

    /// Prisoners in each lid now, as drawn: those taken (and, at the count, the dead), less those still
    /// flying in and those already filled out of it.
    pub fn lid_count(&self, s: usize) -> u32 {
        let mut n = match &self.stage {
            Stage::Count { count, .. } => count.prisoners[s],
            _ => self.game.board.prisoners[s],
        };
        let flying = self.flights.iter().filter(|f| f.lid == Some(s)).count() as u32;
        let out = self
            .filled()
            .iter()
            .filter(|(_, white)| (s == 0) == *white)
            .count() as u32;
        n = n.saturating_sub(flying);
        n.saturating_sub(out)
    }

    /// A touch on one of the things by the board: the bowl, the lid, the incense, a board size.
    pub fn touch_thing(&mut self, seat_i: usize, thing: Thing) {
        match thing {
            Thing::Bowl => self.bowl(seat_i),
            Thing::Lid => self.events.push(Event::Lid { seat: seat_i, n: 1 }),
            Thing::Incense => self.incense(seat_i),
            Thing::Size(k) => {
                let lines = [9, 13, 19][k.min(2)];
                self.new_game(lines);
                self.events.push(Event::Rattle { seat: 0 });
            }
        }
    }

    /// Whether the point under (x, y) is empty.
    pub fn empty_at(&self, x: usize, y: usize) -> bool {
        self.game.board.get(self.game.board.at(x, y)) == EMPTY
    }
}

/// The order the prisoners are filled in: each lid's stones into the other side's territory, nearest
/// the middle first, as many as there are stones or points.
fn fill_order(b: &crate::game::Board, c: &Count) -> Vec<(u16, bool)> {
    let mut out = Vec::new();
    // Black's prisoners are White stones: they fill White's territory
    for (taker, owner, white) in [(0usize, Owner::White, true), (1, Owner::Black, false)] {
        let mut pts: Vec<u16> = b
            .points()
            .filter(|&p| c.owner[p as usize] == owner)
            .collect();
        let mid = (b.size() as f64 - 1.0) * 0.5;
        pts.sort_by(|&p, &q| {
            let d = |p: u16| {
                let (x, y) = b.xy(p);
                (x as f64 - mid).hypot(y as f64 - mid)
            };
            d(p).total_cmp(&d(q))
        });
        let n = c.prisoners[taker] as usize;
        out.extend(pts.into_iter().take(n).map(|p| (p, white)));
    }
    // interleave the two sides' fills so both lids empty together
    let (w, k): (Vec<_>, Vec<_>) = out.into_iter().partition(|f| f.1);
    let mut mixed = Vec::with_capacity(w.len() + k.len());
    let (mut a, mut b2) = (w.into_iter(), k.into_iter());
    loop {
        match (a.next(), b2.next()) {
            (None, None) => break,
            (x, y) => {
                mixed.extend(x);
                mixed.extend(y);
            }
        }
    }
    mixed
}
