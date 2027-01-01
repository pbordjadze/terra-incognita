//! The game as it is played across the table: whose throw, the dice thrown and read, a piece moved, the
//! turn passed; the toy playing the sides no one has taken (`engine.rs`, a slice a frame), and what each
//! thing did, for the sound (`Cue`). Fingers come in through `touch.rs`.

use crate::dice::Dice;
use crate::engine::{Strength, Think, SLICE};
use crate::game::{Done, Game, Move, Rules, HOME};
use crate::layout::Layout;
use crate::pieces::{Pieces, Travel};

/// Something that happened, for the sound and the hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// A die struck the ground (or another die), this hard (points a second), here across the table (0 to 1).
    Knock { hard: f32, other: bool, pan: f32 },
    /// The dice picked up, rattled in the hand.
    Rattle,
    /// The dice came to rest showing this throw.
    Read { throw: u8, side: usize },
    /// A piece picked up.
    Lift,
    /// A piece set on a square on its way (route square, side).
    Step { sq: u8, side: usize },
    /// A piece set down at the end of its move.
    Land { sq: u8, side: usize, rosette: bool },
    /// A piece knocked off.
    Capture { side: usize },
    /// A piece borne off.
    Home { side: usize, count: u8 },
    /// A throw that moved nothing.
    Pass,
    /// It is this side's throw.
    Turn { side: usize },
    /// A game won.
    Won { side: usize },
    /// A piece dropped where it can't go, sliding back.
    Back,
    /// A piece set straight down where the hand put it, from route square `from` to `to`.
    Strum { from: u8, to: u8, side: usize },
}

/// Where the play is.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// Waiting for `side`'s throw (since when).
    Throw { since: f64 },
    /// The dice in a hand.
    Held { finger: u64 },
    /// The toy's hand picking the dice up and flicking them toward the board, as a person would.
    Toss {
        since: f64,
        from: [f64; 2],
        to: [f64; 2],
    },
    /// The dice tumbling.
    Rolling,
    /// The throw read; waiting for a move.
    Read { since: f64, throw: u8 },
    /// A piece on its way.
    Moving,
    /// A throw that moves nothing, showing a moment before the turn passes.
    Passing { since: f64, throw: u8 },
    /// The dice carried to the next thrower.
    Carry {
        since: f64,
        from: [[f64; 2]; 4],
        to: [[f64; 2]; 4],
    },
    /// The game won.
    Over { since: f64 },
}

pub struct Table {
    pub game: Game,
    pub pieces: Pieces,
    pub dice: Dice,
    pub phase: Phase,
    pub travel: Option<Travel>,
    /// A knocked-off piece waiting for the mover to land before it flies.
    pending_capture: Option<usize>,
    /// Who plays each side: a person, or the toy at its strength.
    pub human: [bool; 2],
    pub strength: [Strength; 2],
    think: Option<Think>,
    pub cues: Vec<Cue>,
    /// The last move's result, for the phase after it.
    last: Done,
    seed: u64,
    /// The two seals: how far each has rolled out its strip, lifted and turning on its side's turn.
    pub seals: Seals,
    /// A piece in a person's hand (side, id): left where the hand has it.
    pub dragged: Option<(usize, usize)>,
}

/// Seconds the toy waits before it throws and before it moves, a person's and the toy's slide (squares a
/// second), the dice carried over, a throw that moves nothing shown, and the toy's flick.
const THROW_WAIT: f64 = 0.15;
const MOVE_WAIT: f64 = 0.2;
const SLIDE: f64 = 7.5;
const CARRY: f64 = 0.45;
const PASS_WAIT: f64 = 0.75;
const TOSS: f64 = 0.28;

/// Each player's seal and their end of the table: how far the seal has rolled (points), how far it has
/// turned in the hand on its own (points of its round), how high it is held (0 lying, 1 lifted), the light on
/// that end (0 to 1), and the toy's tag there (0 gone, 1 sitting).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seals {
    pub roll: [f64; 2],
    pub spin: [f64; 2],
    pub lift: [f64; 2],
    pub lit: [f64; 2],
    pub tag: [f64; 2],
    /// The toy's player's hand at that end: 0 on his knee, 1 raised over his game (his turn).
    pub hand: [f64; 2],
    /// The winner's strip, its seven figures done, fired hard and red as a record is (0 wet, 1 fired).
    pub fired: [f64; 2],
    /// The winner's seal, its seventh figure rolled, held up large and turned slowly so its figure rolls
    /// by big (0 its size, 1 large).
    pub big: [f64; 2],
    /// The toy's player at the winner's end risen off the table, his hand up (0 seated, 1 risen).
    pub rise: [f64; 2],
}

impl Table {
    pub fn new(l: &Layout, rules: Rules, seed: u64) -> Table {
        let mut t = Table {
            game: Game::new(rules),
            pieces: Pieces::new(l),
            dice: Dice::new(seed),
            phase: Phase::Throw { since: 0.0 },
            travel: None,
            pending_capture: None,
            human: [false, false],
            strength: [Strength::Player, Strength::Player],
            think: None,
            cues: Vec::with_capacity(32),
            last: Done::default(),
            seed: seed | 1,
            seals: Seals {
                tag: [1.0, 1.0],
                ..Seals::default()
            },
            dragged: None,
        };
        t.dice.walls = l.dice_ground(0);
        t.dice.gather(l.dice_rest(0), 0.0);
        t
    }

    pub fn turn(&self) -> usize {
        self.game.pos.turn as usize
    }

    fn cue(&mut self, c: Cue) {
        if self.cues.len() < 64 {
            self.cues.push(c);
        }
    }

    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A fresh game, the pieces swept back to wait, the first player's throw.
    pub fn new_game(&mut self, l: &Layout, t: f64) {
        let rules = self.game.rules;
        self.game = Game::new(rules);
        for side in 0..2 {
            for id in 0..self.pieces.p[side].len() {
                self.pieces.p[side][id].sq = 0;
            }
        }
        self.travel = None;
        self.pending_capture = None;
        self.think = None;
        self.dice.walls = l.dice_ground(0);
        self.carry_to(l, 0, t);
        self.cue(Cue::Turn { side: 0 });
    }

    /// The dice carried over to `side`'s rest.
    fn carry_to(&mut self, l: &Layout, side: usize, t: f64) {
        let from = self.dice.d.map(|d| [d.at[0], d.at[1]]);
        let rest = l.dice_rest(side);
        let r = crate::dice::EDGE * 0.95;
        let mut to = [[0.0; 2]; 4];
        for (i, q) in to.iter_mut().enumerate() {
            let a = i as f64 * std::f64::consts::FRAC_PI_2 + 0.4;
            *q = [rest[0] + r * a.cos(), rest[1] + r * a.sin()];
        }
        self.phase = Phase::Carry { since: t, from, to };
    }

    /// A side's throw: the dice let go from where they are with velocity `v`.
    pub fn throw(&mut self, l: &Layout, v: [f64; 2]) {
        let side = self.turn();
        self.dice.walls = l.dice_ground(side);
        self.dice.keep_in();
        self.dice.throw(v);
        self.phase = Phase::Rolling;
    }

    /// The toy's thinking dropped (the position it was about changed under it).
    pub fn forget_thinking(&mut self) {
        self.think = None;
    }

    /// The rules switched mid-game: the toy's thinking starts again under them, and a throw waiting for a
    /// move or a pass is read again (a move it allowed may be gone, or a pass may now have one).
    pub fn set_rules(&mut self, rules: Rules) {
        self.game.set_rules(rules);
        self.think = None;
        let rules = self.game.rules;
        match self.phase {
            Phase::Read { since, throw } if self.game.pos.moves(&rules, throw).is_empty() => {
                self.phase = Phase::Passing { since, throw };
            }
            Phase::Passing { since, throw } if !self.game.pos.moves(&rules, throw).is_empty() => {
                self.phase = Phase::Read { since, throw };
            }
            _ => {}
        }
    }

    /// Whether `side` may act now (its turn, the game on).
    pub fn may(&self, side: usize) -> bool {
        side == self.turn() && !self.game.over()
    }

    /// The throw waiting to be used, if a move is being waited for.
    pub fn waiting_throw(&self) -> Option<u8> {
        match self.phase {
            Phase::Read { throw, .. } => Some(throw),
            _ => None,
        }
    }

    /// Plays route square `from`'s move with the waiting throw, if it is legal: the piece hops there.
    pub fn play(&mut self, l: &Layout, from: u8, direct: bool) -> bool {
        let Some(throw) = self.waiting_throw() else {
            return false;
        };
        let side = self.turn();
        let Some(id) = self.pieces.on(side, from) else {
            return false;
        };
        let Some(done) = self.game.play(Move {
            throw,
            from: Some(from),
        }) else {
            return false;
        };
        self.last = done;
        let to = done.to;
        let path = if direct {
            // set down where the hand put it: straight there
            vec![self.pieces.p[side][id].at, self.pieces.dest(l, side, to)]
        } else {
            self.pieces.path(l, side, id, from, to)
        };
        if direct {
            self.cue(Cue::Strum { from, to, side });
        }
        self.pieces.place(side, id, to);
        if done.captured {
            // the piece knocked off stays drawn where it was until the mover lands on it
            let other = 1 - side;
            self.pending_capture = self.pieces.on(other, to);
            if let Some(o) = self.pending_capture {
                self.pieces.p[other][o].sq = 0;
            }
        }
        let speed = SLIDE;
        self.travel = Some(Travel {
            side,
            id,
            path,
            t: 0.0,
            speed,
            square: l.s,
            reached: 0,
        });
        self.phase = Phase::Moving;
        true
    }

    /// The frame: the dice, the pieces, the toy's own sides, the phases on.
    pub fn update(&mut self, l: &Layout, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.run_dice(l, dt);
        self.travel_on(l, dt);
        let mut held = [None, None, self.dragged];
        held[0] = self.travel.as_ref().map(|tr| (tr.side, tr.id));
        held[1] = self.pending_capture.map(|o| (1 - self.turn_of_mover(), o));
        self.pieces.ease(l, dt, &held);
        let side = self.turn();
        self.seals_on(l, dt);
        match self.phase.clone() {
            Phase::Throw { since } => {
                if !self.human[side] && t - since > THROW_WAIT {
                    self.pick_up(l, side, t);
                }
            }
            Phase::Toss { since, from, to } => self.tossing(l, t, since, from, to),
            Phase::Rolling => {
                if self.dice.resting() {
                    self.read_dice(t, side);
                }
            }
            Phase::Read { since, .. } => {
                if !self.human[side] {
                    self.think_on(l, t - since > MOVE_WAIT, side);
                }
            }
            Phase::Moving => {
                if self.travel.is_none() {
                    self.after_move(l, t);
                }
            }
            Phase::Passing { since, throw } => {
                if t - since > PASS_WAIT {
                    self.cue(Cue::Pass);
                    let _ = self.game.play(Move { throw, from: None });
                    let next = self.turn();
                    self.carry_to(l, next, t);
                    self.cue(Cue::Turn { side: next });
                }
            }
            Phase::Carry { since, from, to } => self.carrying(l, t, since, &from, &to, side),
            Phase::Held { .. } | Phase::Over { .. } => {}
        }
        self.glow(side, dt);
    }

    /// The dice run on; their knocks become sounds.
    fn run_dice(&mut self, l: &Layout, dt: f64) {
        self.dice.run(dt);
        for k in std::mem::take(&mut self.dice.knocks) {
            let pan = (k.at[0] / l.across.max(1.0)) as f32;
            self.cue(Cue::Knock {
                hard: k.hard as f32,
                other: k.other,
                pan,
            });
        }
    }

    /// The toy's hand picks `side`'s dice up to flick them across its end, to one hand or the other and a
    /// little toward the board, so they tumble on the ground before it and never onto it.
    fn pick_up(&mut self, l: &Layout, side: usize, t: f64) {
        let from = l.dice_rest(side);
        let a = (0.35 + 0.5 * self.rand()) * if self.rand() < 0.65 { 1.0 } else { -1.0 };
        let reach = l.s * 0.7;
        let dir = if side == 0 { 1.0 } else { -1.0 };
        let to = [
            from[0] + a.signum() * reach * if side == 0 { 1.0 } else { -1.0 },
            from[1] + a.abs() * reach * 0.3 * dir,
        ];
        self.phase = Phase::Toss { since: t, from, to };
        self.cue(Cue::Rattle);
    }

    /// The toy's hand carrying the dice along its flick, and letting go at its end.
    fn tossing(&mut self, l: &Layout, t: f64, since: f64, from: [f64; 2], to: [f64; 2]) {
        let k = ((t - since) / TOSS).clamp(0.0, 1.0);
        let e = k * k;
        let at = [
            from[0] + (to[0] - from[0]) * e,
            from[1] + (to[1] - from[1]) * e,
        ];
        self.dice.hold(at, l.s * 0.6 * (k * 2.0).min(1.0), t);
        if k >= 1.0 {
            let fast = 2.6 + 1.6 * self.rand();
            let v = [
                (to[0] - from[0]) / TOSS * fast,
                (to[1] - from[1]) / TOSS * fast,
            ];
            self.throw(l, v);
        }
    }

    /// The seals and the ends of the table follow the play: the side to throw lifts its seal and turns it
    /// in the hand, its end lit; a piece borne off rolls the seal one figure on; the game won, the winner's
    /// seal is held up and its end stays lit.
    fn seals_on(&mut self, l: &Layout, dt: f64) {
        let k = 1.0 - (-dt * 5.0).exp();
        // the lamp moves at once to the thrower's end, so the turn reads in a glance
        let quick = 1.0 - (-dt * 11.0).exp();
        let side = self.turn();
        let over = self.game.over() || matches!(self.phase, Phase::Over { .. });
        let winner = self.game.pos.winner().map(|w| w as usize);
        let pitch = l.pitch();
        for p in 0..2 {
            let up = if over { winner == Some(p) } else { p == side };
            let want_lift = if up { 1.0 } else { 0.0 };
            let sl = &mut self.seals;
            sl.lift[p] += (want_lift - sl.lift[p]) * k;
            sl.lit[p] += (want_lift - sl.lit[p]) * quick;
            let won = over && winner == Some(p);
            let hand = if !self.human[p] && (won || (!over && p == side)) {
                1.0
            } else {
                0.0
            };
            sl.hand[p] += (hand - sl.hand[p]) * quick;
            let done = won && sl.roll[p] > pitch * 6.9;
            let fire = if done { 1.0 } else { 0.0 };
            sl.fired[p] += (fire - sl.fired[p]) * (1.0 - (-dt * 1.6).exp());
            // the win's one moment, at the winner's end only: the seal grows in the hand as the strip
            // fires, and the toy's player there rises
            let slow = 1.0 - (-dt * 2.4).exp();
            sl.big[p] += (fire - sl.big[p]) * slow;
            let rise = if done && !self.human[p] { 1.0 } else { 0.0 };
            sl.rise[p] += (rise - sl.rise[p]) * slow;
            let tag = if self.human[p] { 0.0 } else { 1.0 };
            sl.tag[p] += (tag - sl.tag[p]) * k;
            // rolled on at a hand's pace, one figure for each piece home (or back, the clay smoothed)
            let flying = self
                .travel
                .as_ref()
                .is_some_and(|tr| tr.side == p && self.pieces.p[p][tr.id].sq == HOME);
            let want = (self.game.pos.home[p] as f64 - f64::from(u8::from(flying))) * pitch;
            let d = want - sl.roll[p];
            let pace = pitch * 2.2 * dt;
            sl.roll[p] += d.clamp(-pace * 6.0, pace);
            if d.abs() > 0.5 {
                sl.spin[p] = 0.0;
            } else if up {
                // held large, it turns slower, a figure going by in about two seconds
                sl.spin[p] += pitch * (1.2 - 0.7 * sl.big[p]) * dt;
            }
            for x in [
                &mut sl.roll[p],
                &mut sl.spin[p],
                &mut sl.lift[p],
                &mut sl.lit[p],
                &mut sl.tag[p],
                &mut sl.hand[p],
                &mut sl.fired[p],
                &mut sl.big[p],
                &mut sl.rise[p],
            ] {
                if !x.is_finite() {
                    *x = 0.0;
                }
            }
        }
    }

    /// The dice have come to rest: the throw is read, and the side moves or passes.
    fn read_dice(&mut self, t: f64, side: usize) {
        let throw = self.dice.score();
        self.cue(Cue::Read { throw, side });
        let moves = self.game.pos.moves(&self.game.rules, throw);
        if moves.is_empty() {
            self.phase = Phase::Passing { since: t, throw };
            return;
        }
        self.phase = Phase::Read { since: t, throw };
        if !self.human[side] {
            let seed = (self.rand() * 1e15) as u64;
            self.think = Some(Think::new(
                self.game.pos,
                self.game.rules,
                throw,
                self.strength[side],
                seed,
            ));
        }
    }

    /// The toy's side thinks on by a slice, and moves once it has chosen and `ready`.
    fn think_on(&mut self, l: &Layout, ready: bool, side: usize) {
        if let Some(th) = self.think.as_mut() {
            if th.step(SLICE) && ready {
                let m = th.chosen();
                self.think = None;
                if let Some(Move { from: Some(f), .. }) = m {
                    self.cue(Cue::Lift);
                    self.play(l, f, false);
                }
            }
        } else if let Some(throw) = self.waiting_throw() {
            // taken back from a person mid-move, or restored: think again
            self.think = Some(Think::new(
                self.game.pos,
                self.game.rules,
                throw,
                self.strength[side],
                7,
            ));
        }
    }

    /// The dice slid across to the next thrower.
    fn carrying(
        &mut self,
        l: &Layout,
        t: f64,
        since: f64,
        from: &[[f64; 2]; 4],
        to: &[[f64; 2]; 4],
        side: usize,
    ) {
        let k = ((t - since) / CARRY).clamp(0.0, 1.0);
        let e = k * k * (3.0 - 2.0 * k);
        // handed round the board's side, never over its squares or the toy's tags: a curve out past the
        // board's edge on the side away from them
        let out = l.round_side();
        for i in 0..4 {
            let d = &mut self.dice.d[i];
            // a cubic whose middle two points lie out past the board's side, level with each end
            let f = 1.0 - e;
            let (a, b, c, z) = (f * f * f, 3.0 * f * f * e, 3.0 * f * e * e, e * e * e);
            d.at[0] = a * from[i][0] + (b + c) * out + z * to[i][0];
            d.at[1] = (a + b) * from[i][1] + (c + z) * to[i][1];
            // carried up in a hand, and set down
            d.settle_on_floor();
            d.at[2] += (k * std::f64::consts::PI).sin() * l.s * 0.9;
            d.resting = true;
        }
        if k >= 1.0 {
            self.dice.walls = l.dice_ground(side);
            self.phase = Phase::Throw { since: t };
        }
    }

    /// The pieces that may move glow while a person is to move.
    fn glow(&mut self, side: usize, dt: f64) {
        let throw = match self.phase {
            Phase::Read { throw, .. } if self.human[side] => Some(throw),
            _ => None,
        };
        let moves = throw.map(|th| self.game.pos.moves(&self.game.rules, th));
        let top = self.pieces.on(side, 0);
        let k = 1.0 - (-dt * 6.0).exp();
        for s in 0..2 {
            for id in 0..self.pieces.p[s].len() {
                let sq = self.pieces.p[s][id].sq;
                let may = s == side
                    && (sq != 0 || top == Some(id))
                    && moves.as_ref().is_some_and(|m| m.contains(sq));
                let g = &mut self.pieces.p[s][id].glow;
                *g += (if may { 1.0 } else { 0.0 } - *g) * k;
            }
        }
    }

    /// The side whose piece is travelling (or whose turn it is).
    fn turn_of_mover(&self) -> usize {
        self.travel.as_ref().map(|t| t.side).unwrap_or(self.turn())
    }

    /// The travelling piece goes on a hop; the last hop lands it.
    fn travel_on(&mut self, l: &Layout, dt: f64) {
        let Some(tr) = self.travel.as_mut() else {
            return;
        };
        tr.t += dt;
        let (at, up) = tr.now();
        let (side, id) = (tr.side, tr.id);
        let hop = tr.passed();
        let n = tr.path.len();
        let mut stepped = Vec::new();
        while tr.reached < hop.min(n - 1) {
            tr.reached += 1;
            stepped.push(tr.reached);
        }
        let done = tr.done();
        let pc = &mut self.pieces.p[side][id];
        pc.at = at;
        pc.lift = up * l.s * 0.3 + if done { 0.0 } else { l.s * 0.06 };
        let to = pc.sq;
        let from = to as i64 - (n as i64 - 1);
        for k in stepped {
            if k + 1 < n {
                let sq = (from + k as i64).clamp(1, 14) as u8;
                self.cue(Cue::Step { sq, side });
            }
        }
        if done {
            self.travel = None;
            let rest = self.pieces.rest(l, side, id);
            let pc = &mut self.pieces.p[side][id];
            pc.lift = 0.0;
            pc.at = rest;
            let rosette = crate::game::rosette(to) && to != HOME;
            if to == HOME {
                let count = self.game.pos.home[side];
                self.cue(Cue::Home { side, count });
            } else {
                self.cue(Cue::Land {
                    sq: to,
                    side,
                    rosette,
                });
            }
            if self.pending_capture.take().is_some() {
                self.cue(Cue::Capture { side: 1 - side });
            }
        }
    }

    fn after_move(&mut self, l: &Layout, t: f64) {
        let done = self.last;
        let side = self.turn();
        if done.won || self.game.over() {
            let w = self.game.pos.winner().unwrap_or(0) as usize;
            self.phase = Phase::Over { since: t };
            self.cue(Cue::Won { side: w });
        } else if done.again {
            // the same side throws again: the dice gathered back to its rest
            self.carry_to(l, side, t);
        } else {
            self.carry_to(l, side, t);
            self.cue(Cue::Turn { side });
        }
    }

    /// A person takes `side` from the toy (a touch on their side of the table).
    pub fn take(&mut self, side: usize) {
        if !self.human[side] {
            self.human[side] = true;
            if self.turn() == side {
                self.think = None;
            }
        }
    }

    /// The table's layout changed: everything put where it now belongs.
    pub fn relay(&mut self, l: &Layout) {
        self.pieces.snap(l);
        // the dice lie at the thrower's end (after a win, the winner's)
        let side = match (&self.phase, self.game.pos.winner()) {
            (Phase::Over { .. }, Some(w)) => w as usize,
            _ => self.turn(),
        };
        self.dice.walls = l.dice_ground(side);
        if let Some(tr) = self.travel.take() {
            let _ = tr;
            self.pending_capture = None;
            self.phase = Phase::Moving;
        }
        match self.phase {
            Phase::Rolling | Phase::Held { .. } | Phase::Toss { .. } => {
                self.dice.gather(l.dice_rest(side), 0.0);
                self.phase = Phase::Throw { since: 0.0 };
            }
            Phase::Carry { .. } => {}
            // a throw lies on the table (being read, passed, moved by or the last of the game): the same
            // faces up, carried to where that end's dice now lie
            _ => self.dice.shift_to(l.dice_rest(side)),
        }
        self.dice.keep_in();
    }

    /// The square a dragged piece of `side` from `from` would go to with the waiting throw.
    pub fn target(&self, side: usize, from: u8) -> Option<u8> {
        let throw = self.waiting_throw()?;
        if side != self.turn() || !self.game.pos.moves(&self.game.rules, throw).contains(from) {
            return None;
        }
        let mut p = self.game.pos;
        let d = p.play(
            &self.game.rules,
            Move {
                throw,
                from: Some(from),
            },
        );
        Some(d.to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toy_kit::seats::Edge;

    #[test]
    fn left_alone_the_toy_plays_whole_games() {
        let l = Layout::new([390.0, 844.0], Edge::Bottom);
        let mut tb = Table::new(&l, Rules::default(), 5);
        let mut t = 0.0;
        let mut last = (0usize, 0.0);
        while !tb.game.over() && t < 900.0 {
            tb.update(&l, t, 1.0 / 60.0);
            t += 1.0 / 60.0;
            if tb.game.record.len() != last.0 {
                last = (tb.game.record.len(), t);
            }
            assert!(t - last.1 < 20.0, "stuck in {:?} at {t}", tb.phase);
        }
        assert!(tb.game.over(), "{t} {:?}", tb.phase);
        // brisk: a throw every two seconds or so, a game in a few minutes
        let throws = tb.game.record.len() as f64;
        eprintln!("a game of {throws} throws in {t:.0} s");
        assert!(t / throws < 2.6, "{} s a throw", t / throws);
    }

    #[test]
    fn a_relaid_table_shows_the_throw_being_played() {
        let l = Layout::new([390.0, 844.0], Edge::Bottom);
        let mut tb = Table::new(&l, Rules::default(), 7);
        let mut t = 0.0;
        let mut seen = 0;
        while seen < 6 && t < 300.0 {
            tb.update(&l, t, 1.0 / 60.0);
            t += 1.0 / 60.0;
            if let Phase::Read { throw, .. } = tb.phase {
                if tb.dice.resting() && tb.dice.score() == throw {
                    // the phone turned, or the card opened full: the same faces, at that end's new place
                    let turned = Layout::new([844.0, 390.0], Edge::Right);
                    tb.relay(&turned);
                    assert_eq!(tb.dice.score(), throw);
                    let g = turned.dice_ground(tb.turn());
                    for d in &tb.dice.d {
                        assert!(
                            d.at[0] >= g[0]
                                && d.at[0] <= g[2]
                                && d.at[1] >= g[1]
                                && d.at[1] <= g[3]
                        );
                    }
                    tb.relay(&l);
                    assert_eq!(tb.dice.score(), throw);
                    seen += 1;
                    // on to the next throw
                    while matches!(tb.phase, Phase::Read { .. }) && t < 300.0 {
                        tb.update(&l, t, 1.0 / 60.0);
                        t += 1.0 / 60.0;
                    }
                }
            }
        }
        assert_eq!(seen, 6);
    }

    #[test]
    fn the_win_is_one_moment_at_the_winners_end() {
        let l = Layout::new([390.0, 844.0], Edge::Bottom);
        let mut tb = Table::new(&l, Rules::default(), 11);
        let mut t = 0.0;
        while !matches!(tb.phase, Phase::Over { .. }) && t < 900.0 {
            tb.update(&l, t, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        let w = tb.game.pos.winner().expect("a winner") as usize;
        for _ in 0..240 {
            tb.update(&l, t, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        let sl = tb.seals;
        // the winner's seal held large, its strip fired, the toy's player there risen with his hand up
        assert!(sl.big[w] > 0.9 && sl.fired[w] > 0.9 && sl.rise[w] > 0.9 && sl.hand[w] > 0.9);
        // the loser's end as it was: nothing grows, rises or fires there
        let o = 1 - w;
        assert!(sl.big[o] < 0.01 && sl.fired[o] < 0.01 && sl.rise[o] < 0.01 && sl.hand[o] < 0.01);
        // a person who wins has no tag to rise; the seal still grows
        tb.human[w] = true;
        for _ in 0..240 {
            tb.update(&l, t, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(tb.seals.rise[w] < 0.05 && tb.seals.big[w] > 0.9);
        // the next game puts it all back
        tb.new_game(&l, t);
        for _ in 0..240 {
            tb.update(&l, t, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(tb
            .seals
            .big
            .iter()
            .chain(&tb.seals.fired)
            .all(|&x| x < 0.05));
    }
}
