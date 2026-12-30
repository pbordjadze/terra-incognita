//! The table: the game, who plays each side (a person, or the toy and its hand), the discs as they lie and
//! move, and what a finger does. Before anyone touches it the toy plays itself, both hands; a touch in a
//! player's half takes that side and sets up a new game, and a second person takes the other side by
//! moving one of its discs on its turn.

use crate::discs::{Discs, Home};
use crate::engine::{Engine, Strength, SLICE};
use crate::game::movegen::legal_from;
use crate::game::{End, Game, Kind, Laws, Move, Side};
use crate::hands::{Did, Hand};
use crate::layout::Layout;
use toy_kit::rounds::{Event, Match, Outcome, Play as Turns, Rules};

/// Who plays a side.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Who {
    Toy,
    Person,
}

/// What happened, for the sound (pan: -1 left to 1 right).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue {
    /// A disc slapped down on the cloth (`loud` 0 to 1).
    Slap { loud: f32, pan: f32 },
    /// A disc taken: struck by the one landing on it, lifted off.
    Click { pan: f32 },
    /// A disc lifted off the cloth.
    Lift { pan: f32 },
    /// A disc let go where it can't go, sliding back.
    Back { pan: f32 },
    /// A general in check.
    Check { pan: f32 },
    /// The game won by this side, or drawn.
    Won(Option<Side>),
    /// The beaten general fallen over onto the cloth.
    Fall { pan: f32 },
    /// The toy's strength for a side set to this many flames.
    Flame(u8),
    /// A new game set up.
    Reset,
    /// The toy's hand drumming as it thinks (one tap).
    Drum { pan: f32 },
}

/// A disc lifted by a finger.
#[derive(Clone, Debug)]
pub struct Lifted {
    pub disc: usize,
    pub from: usize,
    /// the finger holding it (None: lifted by a tap, waiting for a tap where it goes)
    pub finger: Option<u64>,
    pub moves: Vec<Move>,
    /// where the finger came down (points), to tell a tap from a drag
    pub down: [f64; 2],
    pub moved: bool,
}

/// How long the toy waits at least before its hand moves (seconds), so a move can be followed; playing
/// itself, it is quicker (a move every second or two, so Terra's card is lively).
const MIN_THINK: f64 = 0.55;
const MIN_THINK_SELF: f64 = 0.2;
/// The strongest the toy thinks when it plays itself (its card has no time for long thought).
const SELF_STRENGTH: u8 = 2;
/// Seconds after a game ends before the toy, playing itself, sets up the next.
const SELF_RESET: f64 = 4.5;
/// Seconds without a touch after which the toy goes back to playing itself.
const IDLE: f64 = 150.0;
/// At mate, seconds before the beaten general starts to fall, and how long it falls.
pub const FALL_FROM: f64 = 0.35;
pub const FALL_FOR: f64 = 0.8;

pub struct Play {
    pub game: Game,
    pub laws: Laws,
    pub who: [Who; 2],
    pub strength: [u8; 2],
    pub discs: Discs,
    pub hands: [Hand; 2],
    pub lifted: Option<Lifted>,
    pub matched: Match,
    pub cues: Vec<Cue>,
    /// the side whose turn the light leans toward (0 Red, 1 Black, smoothed)
    pub lean: f64,
    /// a law just switched and when, so its pieces show it
    pub shown: Option<(usize, f64)>,
    /// where the last disc was slapped down (points)
    pub slap_at: [f64; 2],
    /// when each side's lamp last had a wick lit by a finger (its new flame leaps)
    pub lit_at: [f64; 2],
    landed: Vec<usize>,
    finger_at: [f64; 2],
    engine: Engine,
    think_from: f64,
    chosen: Option<Move>,
    ended: Option<f64>,
    /// the beaten general has landed (its sound made)
    fell: bool,
    touched: f64,
    t: f64,
    drum_next: f64,
}

impl Play {
    pub fn new(lay: &Layout) -> Play {
        let game = Game::default();
        Play {
            discs: Discs::new(&game.pos, lay),
            game,
            laws: Laws::default(),
            who: [Who::Toy; 2],
            strength: [2, 3],
            hands: [Hand::new(Side::Red, lay), Hand::new(Side::Black, lay)],
            lifted: None,
            matched: Match::new(Rules {
                players: 2,
                play: Turns::Turns,
                first_to: 1,
                countdown: 0.0,
                point_pause: 3.5,
                won_pause: 2.5,
            }),
            cues: Vec::with_capacity(16),
            lean: 0.0,
            shown: None,
            slap_at: [0.0; 2],
            lit_at: [-10.0; 2],
            landed: Vec::with_capacity(32),
            finger_at: [0.0; 2],
            engine: Engine::new(),
            think_from: 0.0,
            chosen: None,
            ended: None,
            fell: false,
            touched: -1e9,
            t: 0.0,
            drum_next: 0.0,
        }
    }

    pub fn self_play(&self) -> bool {
        self.who == [Who::Toy; 2]
    }

    fn pan(lay: &Layout, p: [f64; 2]) -> f32 {
        ((p[0] / lay.size[0]) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32
    }

    /// A new game with the laws as they are; the discs slide home.
    pub fn new_game(&mut self) {
        self.engine.stop();
        self.chosen = None;
        self.lifted = None;
        for h in &mut self.hands {
            h.job = None;
        }
        self.game = Game::new(self.laws);
        self.discs.reset(&self.game.pos);
        self.ended = None;
        self.fell = false;
        self.cues.push(Cue::Reset);
    }

    /// A law switched on or off: the game goes on under it from here (the same moves, replayed if they are
    /// still legal; else a new game).
    pub fn set_law(&mut self, i: usize, on: bool, t: f64) {
        self.laws.set(i, on);
        self.shown = Some((i, t));
        let lines = self.game.lines();
        match Game::from_lines(self.laws, &lines) {
            Some(g) if self.lifted.is_none() && self.hands.iter().all(|h| !h.busy()) => {
                self.game = g;
                self.engine.stop();
                self.chosen = None;
                // the replay may end the game under the new law (a mate, a stalemate), or go on past an end
                match self.game.end {
                    Some(end) if self.ended.is_none() => self.finished(end),
                    Some(_) => {}
                    None => {
                        self.ended = None;
                        self.fell = false;
                    }
                }
            }
            _ => self.new_game(),
        }
    }

    /// A game restored from a save: over already if it ended (its point was counted when it did), so the
    /// toy plays again after the usual pause and a touch starts the next.
    pub fn restored(&mut self) {
        self.engine.stop();
        self.chosen = None;
        self.lifted = None;
        self.ended = self.game.end.map(|_| self.t);
        self.fell = self.ended.is_some();
    }

    /// Whose turn: the side to move, while the game is on.
    pub fn to_move(&self) -> Option<Side> {
        self.game.end.is_none().then_some(self.game.pos.side)
    }

    fn toy_to_move(&self) -> Option<Side> {
        self.to_move().filter(|s| self.who[s.index()] == Who::Toy)
    }

    /// The clock moves on: the toy thinks a slice, the hands and discs move, the game is judged.
    pub fn update(&mut self, lay: &Layout, t: f64, dt: f64) {
        self.t = t;
        self.rounds(t);
        self.think(t);
        self.hands_run(lay, t, dt);
        self.carry(lay);
        self.discs_run(lay, dt);
        // the light leans to whoever is to move, and once it is over to the winner (even, for a draw)
        let toward = match self
            .to_move()
            .or_else(|| self.game.end.and_then(|e| e.winner()))
        {
            Some(Side::Black) => 1.0,
            Some(Side::Red) => 0.0,
            None => 0.5,
        };
        self.lean += (toward - self.lean) * (dt * 2.5).clamp(0.0, 1.0);
        if let Some(e) = self.ended {
            self.landing(lay, t - e);
            if self.self_play() && t - e > SELF_RESET {
                self.new_game();
            }
        }
        if self.cues.len() > 32 {
            self.cues.drain(..self.cues.len() - 32);
        }
    }

    /// The beaten general lands on the cloth: its sound, once.
    fn landing(&mut self, lay: &Layout, since: f64) {
        if self.fell || since < FALL_FROM + FALL_FOR {
            return;
        }
        self.fell = true;
        let Some(w) = self.game.end.and_then(|e| e.winner()) else {
            return;
        };
        let g = self.game.pos.general(w.other());
        let pan = Play::pan(lay, lay.point(g));
        self.cues.push(Cue::Fall { pan });
    }

    /// How bright the lamp flares at a win (0 to 1): it catches as the mate lands, and dies back slowly.
    pub fn flare(&self) -> f64 {
        let (Some(e), Some(_)) = (self.ended, self.game.end.and_then(|e| e.winner())) else {
            return 0.0;
        };
        let s = self.t - e;
        let rise = ((s - 0.2) / 0.45).clamp(0.0, 1.0);
        let rise = rise * rise * (3.0 - 2.0 * rise);
        rise * (-(s - 0.65).max(0.0) / 1.4).exp()
    }

    /// The match's clock, a new game when its next round starts, and back to playing itself when left.
    fn rounds(&mut self, t: f64) {
        self.matched.update(t);
        for e in self.matched.take_events() {
            if let Event::Started(r) = e {
                if r > 1 || self.game.end.is_some() {
                    self.new_game();
                }
            }
        }
        if !self.self_play() && t - self.touched > IDLE && self.lifted.is_none() {
            self.who = [Who::Toy; 2];
            self.matched.restart();
            self.new_game();
        }
    }

    fn hands_run(&mut self, lay: &Layout, t: f64, dt: f64) {
        let thinking = self.engine.thinking() || self.chosen.is_some();
        let pace = if self.self_play() { 0.72 } else { 1.0 };
        for k in 0..2 {
            let mine = thinking && self.toy_to_move().map(|s| s.index()) == Some(k);
            // a hand waits raised toward the board on its turn, drawn back to its edge on the other's
            // (and the winner's is raised at the end)
            let won = self.game.end.and_then(|e| e.winner()).map(|s| s.index()) == Some(k);
            self.hands[k].ready = won || self.toy_to_move().map(|s| s.index()) == Some(k);
            self.hands[k].won = won;
            self.hands[k].pace = pace;
            if let Some(did) = self.hands[k].run(lay, dt, mine) {
                self.hand_did(lay, k, did);
            }
            if mine && t >= self.drum_next && !self.hands[k].busy() {
                self.drum_next = t + 0.23;
                let pan = Play::pan(lay, self.hands[k].pos);
                self.cues.push(Cue::Drum { pan });
            }
        }
    }

    fn discs_run(&mut self, lay: &Layout, dt: f64) {
        let mut landed = std::mem::take(&mut self.landed);
        landed.clear();
        self.discs.run(lay, dt, &mut landed);
        // many landing at once (a new game set up) is a clatter, not a slap each
        let many = landed.len() > 2;
        for &i in landed.iter().take(3) {
            let pan = Play::pan(lay, self.discs.d[i].pos);
            let loud = if matches!(self.discs.d[i].home, Home::Taken { .. }) {
                0.35
            } else if many {
                0.45
            } else {
                1.0
            };
            if loud > 0.6 {
                self.slap_at = self.discs.d[i].pos;
            }
            self.cues.push(Cue::Slap { loud, pan });
        }
        self.landed = landed;
    }

    /// The toy's thought, a slice a frame, and its hand sent once it has chosen.
    fn think(&mut self, t: f64) {
        let Some(side) = self.toy_to_move() else {
            self.engine.stop();
            self.chosen = None;
            return;
        };
        let k = side.index();
        if self.hands[k].busy() || self.lifted.is_some() {
            return;
        }
        if self.chosen.is_none() && !self.engine.thinking() {
            let s = if self.self_play() {
                self.strength[k].min(SELF_STRENGTH)
            } else {
                self.strength[k]
            };
            self.engine.start(&self.game, Strength(s));
            self.think_from = t;
        }
        if self.chosen.is_none() {
            self.chosen = self.engine.think(SLICE);
            if self.chosen.is_none() && !self.engine.thinking() {
                // (no move: the game is over, judged already)
                return;
            }
        }
        if let Some(m) = self.chosen {
            let wait = if self.self_play() {
                MIN_THINK_SELF
            } else {
                MIN_THINK
            };
            if t - self.think_from >= wait && self.game.is_legal(m) {
                self.chosen = None;
                self.hands[k].start(m);
            } else if !self.game.is_legal(m) {
                self.chosen = None;
            }
        }
    }

    /// A disc carried by a hand goes with it.
    fn carry(&mut self, _lay: &Layout) {
        for h in &self.hands {
            let Some(lift) = h.carry_lift() else { continue };
            let Some(j) = h.job else { continue };
            if let Some(i) = self.discs.on(j.mv.from as usize) {
                let d = &mut self.discs.d[i];
                d.home = Home::Held;
                d.pos = h.pos;
                d.vel = [0.0; 2];
                d.lift = lift;
            }
        }
    }

    fn hand_did(&mut self, lay: &Layout, _k: usize, did: Did) {
        match did {
            Did::Gripped(m) => {
                let pan = Play::pan(lay, lay.point(m.from as usize));
                self.cues.push(Cue::Lift { pan });
            }
            Did::Slapped(m) => {
                if self.game.is_legal(m) {
                    self.make(lay, m);
                    if let Some(i) = self.discs.on(m.to as usize) {
                        let d = &mut self.discs.d[i];
                        d.lift = 0.0;
                        d.lift_v = 0.0;
                        d.pos = lay.point(m.to as usize);
                    }
                    let pan = Play::pan(lay, lay.point(m.to as usize));
                    self.slap_at = lay.point(m.to as usize);
                    self.cues.push(Cue::Slap { loud: 1.0, pan });
                } else if let Some(i) = self.discs.on(m.from as usize) {
                    self.discs.d[i].home = Home::Point(m.from);
                }
            }
        }
    }

    /// A legal move made: the game, the discs, the sound.
    pub fn make(&mut self, lay: &Layout, m: Move) {
        let Ok(ply) = self.game.play(m) else { return };
        let to = lay.point(m.to as usize);
        let pan = Play::pan(lay, to);
        if let Some(i) = self.discs.on(m.from as usize) {
            // the mover lands at once where it was put
            self.discs.d[i].lift = self.discs.d[i].lift.min(0.25);
        }
        if self.discs.moved(m.from as usize, m.to as usize).is_some() {
            self.cues.push(Cue::Click { pan });
        }
        if ply.check {
            let g = self.game.pos.general(self.game.pos.side);
            if let Some(i) = self.discs.on(g) {
                self.discs.d[i].shake = 1.0;
            }
            self.cues.push(Cue::Check { pan });
        }
        self.matched.pass();
        if let Some(end) = self.game.end {
            self.finished(end);
        }
    }

    fn finished(&mut self, end: End) {
        self.ended = Some(self.t);
        let winner = end.winner();
        if let Some(w) = winner {
            // the beaten general trembles
            let g = self.game.pos.general(w.other());
            if let Some(i) = self.discs.on(g) {
                self.discs.d[i].shake = 2.0;
            }
        }
        self.cues.push(Cue::Won(winner));
        if !self.self_play() {
            let o = winner.map_or(Outcome::Draw, |w| Outcome::Seat(w.index()));
            self.matched.point(o);
        }
    }

    /// A finger came down at `s` (points), `seat` the side whose half it is in.
    pub fn down(&mut self, lay: &Layout, id: u64, s: [f64; 2], seat: Side, t: f64) {
        self.touched = t;
        if self.self_play() {
            // a touch takes the side whose half it came down in: a new game, the toy playing the other
            self.who[seat.index()] = Who::Person;
            self.matched.restart();
            self.matched.touch(t);
            self.new_game();
            return;
        }
        if self.game.end.is_some() {
            // a touch after the end plays again, the same people in the same seats
            if self.ended.is_some_and(|e| t - e > 0.8) {
                self.matched.restart();
                self.matched.touch(t);
                self.new_game();
            }
            return;
        }
        if !self.matched.playing() {
            self.matched.touch(t);
        }
        let p = lay.point_at(s, 0.55);
        if let Some(l) = self.lifted.clone() {
            if l.finger.is_none() {
                // lifted by a tap: this tap puts it down
                if let Some(m) =
                    p.and_then(|p| l.moves.iter().copied().find(|m| m.to as usize == p))
                {
                    self.drop_at(lay, m);
                } else if p != Some(l.from) {
                    self.put_back(lay);
                    self.try_lift(lay, id, s, p);
                } else {
                    self.put_back(lay);
                }
                return;
            }
            return;
        }
        self.try_lift(lay, id, s, p);
    }

    fn try_lift(&mut self, lay: &Layout, id: u64, s: [f64; 2], p: Option<usize>) {
        let Some(side) = self.to_move() else { return };
        let Some(p) = p else { return };
        let Some(i) = self.discs.on(p) else { return };
        if self.discs.d[i].piece.side() != Some(side) {
            return;
        }
        let k = side.index();
        if self.who[k] == Who::Toy {
            if self.hands[k].busy() {
                return;
            }
            // a second person takes the toy's side by moving its disc on its turn
            self.who[k] = Who::Person;
            self.engine.stop();
            self.chosen = None;
        }
        let moves = legal_from(&self.game.pos, p);
        self.discs.d[i].home = Home::Held;
        self.discs.d[i].lift = 1.0;
        self.cues.push(Cue::Lift {
            pan: Play::pan(lay, s),
        });
        self.lifted = Some(Lifted {
            disc: i,
            from: p,
            finger: Some(id),
            moves,
            down: s,
            moved: false,
        });
        self.follow(lay, id, s);
    }

    /// Where a held disc is drawn: a little ahead of the finger, toward the middle, so it isn't under it.
    fn held_at(lay: &Layout, side: Side, s: [f64; 2]) -> [f64; 2] {
        let up = lay.seats.seat(side.index()).edge.up();
        [s[0] + up[0] * lay.g * 0.45, s[1] + up[1] * lay.g * 0.45]
    }

    pub fn follow(&mut self, lay: &Layout, id: u64, s: [f64; 2]) {
        self.finger_at = s;
        let Some(l) = self.lifted.as_mut() else {
            return;
        };
        if l.finger != Some(id) {
            return;
        }
        if (s[0] - l.down[0]).hypot(s[1] - l.down[1]) > lay.g * 0.3 {
            l.moved = true;
        }
        let side = self.discs.d[l.disc].piece.side().unwrap_or(Side::Red);
        let at = if l.moved {
            Play::held_at(lay, side, s)
        } else {
            lay.point(l.from)
        };
        let d = &mut self.discs.d[l.disc];
        d.pos = at;
        d.vel = [0.0; 2];
        d.lift = 1.0;
    }

    /// The point a held disc would go to if let go now: the legal point nearest the disc, or else nearest
    /// the finger under it.
    pub fn over(&self, lay: &Layout) -> Option<usize> {
        let l = self.lifted.as_ref()?;
        let near = |at: [f64; 2], reach: f64| {
            l.moves
                .iter()
                .map(|m| m.to as usize)
                .map(|p| {
                    let q = lay.point(p);
                    (p, (q[0] - at[0]).hypot(q[1] - at[1]))
                })
                .filter(|&(_, d)| d < reach * lay.g)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(p, _)| p)
        };
        near(self.discs.d[l.disc].pos, 0.62).or_else(|| near(self.finger_at, 0.5))
    }

    pub fn up(&mut self, lay: &Layout, id: u64, cancel: bool) {
        let Some(l) = self.lifted.as_mut() else {
            return;
        };
        if l.finger != Some(id) {
            return;
        }
        if !l.moved && !cancel {
            // a tap: it stays lifted until a tap where it goes
            l.finger = None;
            return;
        }
        let moves = l.moves.clone();
        let over = self.over(lay);
        let m = over.and_then(|p| moves.iter().copied().find(|m| m.to as usize == p));
        match m {
            Some(m) if !cancel => self.drop_at(lay, m),
            _ => self.put_back(lay),
        }
    }

    fn drop_at(&mut self, lay: &Layout, m: Move) {
        let Some(l) = self.lifted.take() else { return };
        self.discs.d[l.disc].home = Home::Point(l.from as u8);
        self.make(lay, m);
    }

    fn put_back(&mut self, lay: &Layout) {
        let Some(l) = self.lifted.take() else { return };
        self.discs.d[l.disc].home = Home::Point(l.from as u8);
        self.cues.push(Cue::Back {
            pan: Play::pan(lay, self.discs.d[l.disc].pos),
        });
    }

    /// The toy's strength for a side, one flame more (back to one after four).
    pub fn brighter(&mut self, side: Side) {
        self.lit_at[side.index()] = self.t;
        let s = &mut self.strength[side.index()];
        *s = if *s >= Strength::MOST { 1 } else { *s + 1 };
        let n = *s;
        self.cues.push(Cue::Flame(n));
        if self.toy_to_move() == Some(side) && self.chosen.is_none() {
            self.engine.stop();
        }
    }

    /// The pieces a law governs, to show it when it is switched.
    pub fn governed(law: usize) -> &'static [Kind] {
        match law {
            0 => &[Kind::General],
            1 => &[Kind::Elephant],
            2 => &[Kind::Horse],
            _ => &[Kind::Cannon],
        }
    }

    pub fn now(&self) -> f64 {
        self.t
    }

    /// When the game ended (the clock's seconds), if it has.
    pub fn ended_at(&self) -> Option<f64> {
        self.ended
    }
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod tests;
