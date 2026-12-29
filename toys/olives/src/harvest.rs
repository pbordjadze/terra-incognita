//! The harvest of one tree after another, as a round each (`Harvest`): shake the tree and the olives that
//! let go fall onto the net laid under it; tip the net and they roll down it into the crate at its low end.
//! A player's crate goes to the end of the row as their mark (up to four kept), and the next tree in the row
//! comes into view, laden, for the next player. Left alone, an unseen picker beats the tree with a pole
//! (the vareo) and tips the net himself, and his crates go off on the trailer: the toy plays itself.

use crate::tree::{At, Olive, Ripe, Rng, Tree, CROP_KG, OLIVES};

pub const RULES: [&str; 2] = ["The ripe let go first", "A net under the tree"];

/// The net's half length (m) along the row, and the crate waiting at its right-hand end (its middle and
/// half width).
pub const NET_HALF: f32 = 2.0;
pub const CRATE_X: f32 = 2.46;
pub const CRATE_HALF: f32 = 0.42;
/// How high the hands lift the net's high end for a tilt of one (m). Held by its two corners, the cloth
/// sags: along its length below the straight line from the hands to the ground (a fraction of the lift),
/// and across, between the hands, deepest at the lifted end.
pub const LIFT: f32 = 2.2;
pub const SAG: f32 = 0.2;
pub const DROOP: f32 = 0.2;
pub const G: f32 = 9.8;
/// The most player's crates kept at the end of the row.
pub const MARKS: usize = 4;
/// A round's longest (s): then the crew lifts the net and tips it themselves.
pub const ROUND: f32 = 40.0;
/// How long nobody plays before the picker comes with his pole (s).
pub const IDLE: f32 = 12.0;
/// The kilos chalked on a player's crate, a stroke each, as it stands on the cart (s a stroke), and the
/// pause after (s) before the cart rolls on.
pub const STROKE: f32 = 0.05;
pub const TALLIED: f32 = 1.0;
/// The crate's walk to the row, and the walk to the next tree (s).
pub const CARRY: f32 = 1.0;
/// A cart full with four players' crates goes off to the mill as a fifth comes, and an empty one comes
/// in for the next four (s).
pub const LEAVE: f32 = 2.6;
pub const PAN: f32 = 1.4;
/// How long the sprig takes to fly to the fullest crate (s).
pub const SPRIG: f32 = 0.9;
/// A pole can't beat faster than a man swings it: a strike sooner than this after the last knocks less.
pub const SWING: f32 = 0.4;

/// A player's crate: what it holds, by ripeness, and the player's colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub held: [u16; 3],
    pub colour: u8,
}

impl Mark {
    pub fn kg(&self) -> f32 {
        (self.held[0] + self.held[1] + self.held[2]) as f32 * CROP_KG / OLIVES as f32
    }
    /// The kilos as the chalk tallies them: whole ones.
    pub fn tally(&self) -> u16 {
        self.kg().round() as u16
    }
}

/// Which of the marks holds the most (the first to reach it keeps it): the olive sprig is laid on it.
pub fn best(marks: &[Mark]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, m) in marks.iter().enumerate() {
        if m.tally() > 0 && best.is_none_or(|b| m.tally() > marks[b].tally()) {
            best = Some(i);
        }
    }
    best
}

/// Where the olive sprig is: laid on crate `i`, or flying to the fullest from another (or from above).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sprig {
    On(usize),
    Flying {
        from: Option<usize>,
        to: usize,
        k: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// laden, waiting for a shake
    Ready,
    /// being harvested since `start` (the toy's seconds)
    Picking { start: f32 },
    /// the crew lifting the net to tip it, since
    Tipping { since: f32 },
    /// the crate on its way, since
    Carrying { since: f32 },
    /// a player's crate on the cart, its kilos being chalked on it, since
    Tally { since: f32 },
    /// walking on to the next tree, since
    Walking { since: f32 },
}

/// A strike of the pole on the crown: where, and when.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub at: [f32; 2],
    pub t: f32,
    /// how hard it knocked (1: a full swing)
    pub hard: f32,
}

/// What happened this step that the sound and the hand should hear.
#[derive(Default, Debug)]
pub struct Heard {
    /// olives landing on the net (by ripeness) and on the bare ground
    pub landed: [u16; 3],
    pub thud: u16,
    pub crated: u16,
    /// how much is rolling on the net (sum of speeds, m/s)
    pub rolling: f32,
    pub struck: bool,
    pub marked: bool,
    pub new_tree: bool,
    /// strokes of chalk on the crate, and the sprig laid on the fullest crate
    pub chalk: u16,
    pub best: bool,
    /// the full cart set off for the mill
    pub leaving: bool,
}

/// A leaf knocked off by a hard shake or the pole, fluttering down.
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub p: [f32; 3],
    pub v: [f32; 2],
    pub turn: f32,
    pub down: bool,
}

pub struct Harvest {
    pub tree: Tree,
    /// the next tree in the row, already laden (seen as the crew walks on to it)
    pub next: Tree,
    pub phase: Phase,
    /// the player's round (false: the picker's, left alone)
    pub playing: bool,
    pub crate_held: [u16; 3],
    pub marks: Vec<Mark>,
    pub rounds: u32,
    pub trees: u64,
    pub leaves: Vec<Leaf>,
    pub strikes: Vec<Strike>,
    /// the net's slope now (the sine of its tilt: + down to the right), as the hands hold it
    pub slope: f32,
    pub on: [bool; 2],
    pub t: f32,
    /// last time a player did anything
    pub touched: f32,
    /// when the shaking last fell quiet
    pub quiet_since: f32,
    /// the strokes chalked so far on the newest crate, and whether its tally is done
    pub chalked: u16,
    laid: bool,
    /// the full cart has set off this carry
    gone: bool,
    /// when the sprig was laid, and the crate it came from (None: dropped in, the first)
    pub sprig_at: f32,
    pub sprig_from: Option<usize>,
    /// a player was eager during the handover: the next tree is theirs as soon as it comes
    eager: bool,
    next_strike: f32,
    rng: Rng,
    pub heard: Heard,
}

impl Harvest {
    pub fn new(seed: u64) -> Harvest {
        Harvest {
            tree: Tree::new(seed),
            next: Tree::new(seed.wrapping_add(1)),
            phase: Phase::Picking { start: 0.0 },
            playing: false,
            crate_held: [0; 3],
            marks: Vec::with_capacity(MARKS + 1),
            rounds: 0,
            trees: seed,
            leaves: Vec::with_capacity(64),
            strikes: Vec::with_capacity(16),
            slope: 0.0,
            on: [true; 2],
            t: 0.0,
            touched: -IDLE,
            quiet_since: 0.0,
            chalked: 0,
            laid: false,
            gone: false,
            sprig_at: -10.0,
            sprig_from: None,
            eager: false,
            next_strike: 0.0,
            rng: Rng(seed ^ 0x0711_7E5A),
            heard: Heard::default(),
        }
    }

    /// The player did something (a shake, a touch, a tip): their round starts if none is going.
    pub fn play(&mut self) {
        self.touched = self.t;
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Picking { start: self.t };
                self.playing = true;
            }
            Phase::Picking { .. } if !self.playing => {
                // the player takes the tree from the picker, and the net with what is on it (his crate
                // goes with him)
                self.phase = Phase::Picking { start: self.t };
                self.playing = true;
                self.strikes.clear();
                self.crate_held = [0; 3];
                for o in self.tree.olives.iter_mut() {
                    if matches!(o.at, At::Net | At::Falling) {
                        o.mine = true;
                    }
                }
            }
            Phase::Carrying { .. } | Phase::Walking { .. } => self.eager = true,
            Phase::Tally { .. } => {
                // the next player is waiting: once the chalk and the sprig are done, walk on
                self.eager = true;
            }
            _ => {}
        }
    }

    /// The player leans the phone to tip the net: while olives lie on it, that is playing too.
    pub fn lean(&mut self) {
        if self.players_round() && self.on_net() > 0 {
            self.touched = self.t;
        }
    }

    /// Whether the player's round is on (their tilt is the net's).
    pub fn players_round(&self) -> bool {
        self.playing && matches!(self.phase, Phase::Picking { .. })
    }

    /// A strike of the pole at `at` (m): the olives near it take a hard knock.
    pub fn strike(&mut self, at: [f32; 2]) {
        // the picker, alone, beats gently (a trickle, as the toy waits); a player's pole hard
        let arm = if self.playing { 1.0 } else { 0.45 };
        // a pole beaten again before it has swung back knocks less
        let swung = self
            .strikes
            .last()
            .map_or(1.0, |s| ((self.t - s.t) / SWING).clamp(0.3, 1.0).powi(2));
        if self.strikes.len() >= 12 {
            self.strikes.remove(0);
        }
        self.strikes.push(Strike {
            at,
            t: self.t,
            hard: swung * arm,
        });
        self.heard.struck = true;
        for i in 0..self.tree.olives.len() {
            let o = self.tree.olives[i];
            if o.at != At::Tree {
                continue;
            }
            let h = self.tree.hanging(&o);
            let d = ((h[0] - at[0]).powi(2) + (h[1] - at[1]).powi(2)).sqrt();
            if d < 0.9 {
                let k = 1.0 - d / 0.9;
                let o = &mut self.tree.olives[i];
                // a pole hits harder than a hand shakes: three knocks bring most of the green ones
                o.stress += k * 0.5 * swung * arm * (2.6 / o.hold.max(0.3));
            }
        }
        for _ in 0..3 {
            self.leaf_off(at);
        }
    }

    fn leaf_off(&mut self, at: [f32; 2]) {
        if self.leaves.len() >= 60 {
            return;
        }
        let r = &mut self.rng;
        self.leaves.push(Leaf {
            p: [
                at[0] + r.range(-0.4, 0.4),
                at[1] + r.range(-0.3, 0.3),
                r.range(0.1, 0.9),
            ],
            v: [r.range(-0.4, 0.4), r.range(-0.3, 0.2)],
            turn: r.range(0.0, std::f32::consts::TAU),
            down: false,
        });
    }

    /// One step: `level` g of shaking, `slope` the player's tilt of the net (used in their round).
    pub fn step(&mut self, dt: f32, level: f32, slope: f32) {
        self.heard = Heard::default();
        self.t += dt;
        let level = self.level(level);
        self.tree.swing(level, dt);
        self.loosen(level, dt);
        self.slope = self.hands(slope, dt);
        self.fall(dt);
        self.roll(dt);
        self.leaves_fall(level, dt);
        self.advance();
    }

    /// The shaking the tree feels: the player's, or the picker's pole knocking it.
    fn level(&mut self, level: f32) -> f32 {
        if level < 0.35 {
            if self.quiet_since < 0.0 {
                self.quiet_since = self.t;
            }
        } else {
            self.quiet_since = -1.0;
            if !self.players_round() {
                // a shake while the tree isn't theirs: take it, or wait eagerly for the next
                self.play();
            } else {
                self.touched = self.t;
            }
        }
        if matches!(self.phase, Phase::Ready) && self.t - self.touched > IDLE {
            // nobody: the picker comes with his pole
            self.phase = Phase::Picking { start: self.t };
            self.playing = false;
            self.next_strike = self.t + 0.4;
        }
        if let Phase::Picking { start } = self.phase {
            if !self.playing && self.t >= self.next_strike && self.t - start < 9.0 {
                let r = &mut self.rng;
                let at = [r.range(-2.0, 2.0), r.range(2.2, 4.6)];
                self.next_strike = self.t + r.range(0.55, 0.9);
                self.strike(at);
            }
        }
        // a struck crown rings for a moment
        let ring = self.strikes.last().map_or(0.0, |s| {
            (1.0 - (self.t - s.t) / 0.35).max(0.0) * 0.85 * s.hard
        });
        level.max(ring)
    }

    /// Olives on the tree let go once shaken past their hold long enough.
    fn loosen(&mut self, level: f32, dt: f32) {
        let ripe_first = self.on[0];
        let mine = self.players_round();
        for i in 0..self.tree.olives.len() {
            let o = self.tree.olives[i];
            if o.at != At::Tree {
                continue;
            }
            let hold = if ripe_first {
                o.hold
            } else {
                crate::tree::HOLD_SAME * o.hold / crate::tree::hold(o.ripe)
            };
            let mut s = o.stress;
            if level > hold {
                s += dt * (1.0 + (level - hold) * 2.0);
            } else {
                s = (s - dt * 0.4).max(0.0);
            }
            if s > o.need {
                let h = self.tree.hanging(&o);
                let r = &mut self.rng;
                let sv = self.tree.sway_v[0] * self.tree.masses[o.mass].reach;
                let o = &mut self.tree.olives[i];
                o.at = At::Falling;
                o.mine = mine;
                o.p = [h[0], h[1], o.p[2]];
                o.v = [sv * 0.5 + r.range(-0.3, 0.3), r.range(-0.4, 0.6), 0.0];
            } else {
                self.tree.olives[i].stress = s;
            }
        }
    }

    /// How the hands hold the net: the player's tilt in their round, the crew's when tipping it.
    fn hands(&self, slope: f32, dt: f32) -> f32 {
        let want = match self.phase {
            Phase::Picking { start } if !self.playing && self.t - start > 10.0 => 0.32,
            Phase::Picking { .. } if self.playing => slope.clamp(-0.5, 0.5),
            Phase::Tipping { .. } => 0.32,
            _ => 0.0,
        };
        let k = 1.0 - (-dt / 0.35).exp();
        self.slope + (want - self.slope) * k
    }

    /// The net's height at `x` (m) along its middle line: the hands lift its high end and the cloth runs
    /// down to the low end on the ground, sagging a little below the straight line between.
    pub fn net_height(&self, x: f32) -> f32 {
        let lift = self.slope.abs() * LIFT;
        let up = self.up(x);
        lift * (up - SAG * (std::f32::consts::PI * up).sin())
    }

    /// How far the cloth hangs down between the hands at `x` along it and `z` across (m): nothing at its
    /// edges, most in the middle, more the higher it is lifted there.
    pub fn net_droop(&self, x: f32, z: f32) -> f32 {
        let lift = self.slope.abs() * LIFT;
        lift * self.up(x) * DROOP * (std::f32::consts::PI * z.clamp(0.0, 1.0)).sin()
    }

    /// How far up the lifted end `x` is, 0 (the end on the ground) to 1 (in the hands).
    fn up(&self, x: f32) -> f32 {
        let u = ((x + NET_HALF) / (2.0 * NET_HALF)).clamp(0.0, 1.0);
        if self.slope > 0.0 {
            1.0 - u
        } else {
            u
        }
    }

    fn fall(&mut self, dt: f32) {
        let net = self.on[1];
        for i in 0..self.tree.olives.len() {
            if self.tree.olives[i].at != At::Falling {
                continue;
            }
            let mut o = self.tree.olives[i];
            o.v[1] -= G * dt;
            o.p[0] += o.v[0] * dt;
            o.p[1] += o.v[1] * dt;
            o.turn += o.v[0] * dt * 3.0;
            // past the net's ends an olive falls on the bare earth, even beside its lifted end
            let on_cloth = net && o.p[0].abs() < NET_HALF;
            let floor = if on_cloth {
                self.net_height(o.p[0])
            } else {
                0.0
            };
            if o.p[1] <= floor {
                o.p[1] = floor;
                o.v = [o.v[0] * 0.25, 0.0, 0.0];
                if on_cloth {
                    o.at = At::Net;
                    self.heard.landed[o.ripe as usize] += 1;
                } else {
                    o.at = At::Ground;
                    self.heard.thud += 1;
                }
            }
            self.tree.olives[i] = o;
        }
    }

    /// Olives on the net roll down it when it is tipped steeply enough to beat the cloth's drag, and over
    /// its low end into the crate.
    fn roll(&mut self, dt: f32) {
        let s = self.slope;
        let lifted = self.slope.abs();
        for i in 0..self.tree.olives.len() {
            if self.tree.olives[i].at != At::Net {
                continue;
            }
            let mut o = self.tree.olives[i];
            // a rolling ball: five sevenths of the slope's pull, less the cloth's drag
            let pull = G * s * 5.0 / 7.0;
            let drag = 0.07 * G;
            if o.v[0].abs() < 1e-3 && pull.abs() <= drag {
                o.v[0] = 0.0;
            } else {
                let a = pull - drag * o.v[0].signum();
                let v = o.v[0] + a * dt;
                // drag stops a ball, it never turns it back
                o.v[0] = if v * o.v[0] < 0.0 && pull.abs() <= drag {
                    0.0
                } else {
                    v.clamp(-4.0, 4.0)
                };
            }
            o.p[0] += o.v[0] * dt;
            o.turn += o.v[0] * dt * 12.0;
            // the lifted net folds: they gather toward its middle
            o.p[2] += (0.5 - o.p[2]) * (lifted * 3.0 * dt).min(1.0);
            o.p[1] = self.net_height(o.p[0]);
            self.heard.rolling += o.v[0].abs();
            if o.p[0] > NET_HALF {
                o.at = At::Crate;
                o.p = [CRATE_X, 0.3, 0.5];
                // the picker's olives taken over with the tree go in his own sack, not the player's
                if o.mine || !self.playing {
                    self.crate_held[o.ripe as usize] += 1;
                }
                self.heard.crated += 1;
            } else if o.p[0] < -NET_HALF {
                o.p[0] = -NET_HALF;
                o.v[0] = 0.0;
            }
            self.tree.olives[i] = o;
        }
    }

    fn leaves_fall(&mut self, level: f32, dt: f32) {
        // only a hard shake strips leaves
        if level > 2.0 {
            let n = ((level - 2.0) * 6.0 * dt + self.rng.unit()) as usize;
            for _ in 0..n {
                let at = [self.rng.range(-2.0, 2.0), self.rng.range(2.0, 4.8)];
                self.leaf_off(at);
            }
        }
        let net = self.on[1];
        let slope = self.slope;
        for k in 0..self.leaves.len() {
            let floor = if net && self.leaves[k].p[0].abs() < NET_HALF {
                self.net_height(self.leaves[k].p[0])
            } else {
                0.0
            };
            let l = &mut self.leaves[k];
            if l.down {
                l.p[1] = floor;
                // a leaf slides only on a steeply tipped net
                if net && slope.abs() > 0.4 {
                    l.p[0] += slope.signum() * 0.6 * dt;
                }
                continue;
            }
            l.v[1] = (l.v[1] - 3.0 * dt).max(-0.9);
            l.p[0] += (l.v[0] + (l.turn * 3.0).sin() * 0.5) * dt;
            l.p[1] += l.v[1] * dt;
            l.turn += dt * 4.0;
            if l.p[1] <= floor {
                l.down = true;
            }
        }
        self.leaves.retain(|l| l.p[0] < NET_HALF + 0.2);
    }

    fn on_net(&self) -> usize {
        self.tree
            .olives
            .iter()
            .filter(|o| matches!(o.at, At::Net | At::Falling))
            .count()
    }

    /// The round's turns: done picking, tipped, carried, walked on.
    fn advance(&mut self) {
        match self.phase {
            Phase::Picking { start } => self.picking(start),
            Phase::Tipping { since } => {
                if self.on_net() == 0 || self.t - since > 6.0 {
                    self.phase = Phase::Carrying { since: self.t };
                }
            }
            Phase::Carrying { since } => {
                let wait = if self.leaving().is_some() { LEAVE } else { 0.0 };
                if wait > 0.0 && !self.gone {
                    self.gone = true;
                    self.heard.leaving = true;
                }
                if self.t - since >= CARRY + wait {
                    self.carried();
                }
            }
            Phase::Tally { since } => self.tallying(since),
            Phase::Walking { since } => {
                if self.t - since >= PAN {
                    self.next_tree();
                }
            }
            Phase::Ready => {}
        }
    }

    fn picking(&mut self, start: f32) {
        let age = self.t - start;
        let on_net = self.on_net();
        if !self.playing {
            // the picker: nine seconds of the pole, then he tips the net
            if age > 10.0 && (on_net == 0 || age > 17.0) {
                self.phase = Phase::Carrying { since: self.t };
            }
            return;
        }
        let held: u16 = self.crate_held.iter().sum();
        let quiet = self.quiet_since >= 0.0 && self.t - self.quiet_since > 2.5;
        let idle = self.t - self.touched > 2.5;
        let done = (quiet && idle) || self.tree.left() == 0;
        // olives in the crate, or (with no net under the tree) lying in the earth
        let down = held > 0 || self.count(At::Ground).iter().any(|&n| n > 0);
        if age > ROUND {
            self.phase = Phase::Tipping { since: self.t };
        } else if on_net == 0 && down && done {
            self.phase = Phase::Carrying { since: self.t };
        } else if on_net > 0 && quiet && self.t - self.touched > 6.0 {
            // shaken and left: the crew tips it
            self.phase = Phase::Tipping { since: self.t };
        } else if on_net == 0 && !down && self.t - self.touched > IDLE {
            // started and left before anything fell: the picker takes the tree back
            self.playing = false;
            self.phase = Phase::Picking { start: self.t };
            self.next_strike = self.t + 0.4;
        }
    }

    /// A player's crate on the cart: its kilos chalked on it a stroke at a time, then the sprig on the
    /// fullest crate, then the cart rolls on.
    fn tallying(&mut self, since: f32) {
        let Some(m) = self.marks.last().copied() else {
            self.phase = Phase::Walking { since: self.t };
            return;
        };
        let n = m.tally();
        let age = self.t - since;
        let due = (((age - 0.35) / STROKE).floor().max(0.0) as u16).min(n);
        if due > self.chalked {
            self.heard.chalk += due - self.chalked;
            self.chalked = due;
        }
        let done = 0.35 + n as f32 * STROKE;
        if age >= done + 0.15 && !self.laid {
            self.laid = true;
            let newest = self.marks.len() - 1;
            if best(&self.marks) == Some(newest) {
                // the sprig flies over from the crate that held it (or drops in, the first time)
                self.sprig_from = best(&self.marks[..newest]);
                self.sprig_at = self.t;
                self.heard.best = true;
            }
        }
        let wait = if self.eager { 0.5 } else { TALLIED };
        if self.laid && age >= done + 0.15 + wait.max(self.sprig_left()) {
            self.phase = Phase::Walking { since: self.t };
        }
    }

    /// How much of the sprig's flight is still to come (s).
    fn sprig_left(&self) -> f32 {
        (SPRIG - (self.t - self.sprig_at)).max(0.0)
    }

    /// Where the sprig is: on a crate, or on its way from one (or from above) to the newest, 0..1.
    pub fn sprig(&self) -> Option<Sprig> {
        let newest = self.marks.len().checked_sub(1)?;
        if matches!(self.phase, Phase::Tally { .. }) && !self.laid {
            // the newest crate's tally isn't done: the sprig is still where it was
            return best(&self.marks[..newest]).map(Sprig::On);
        }
        let k = (self.t - self.sprig_at) / SPRIG;
        let on = best(&self.marks)?;
        if (0.0..1.0).contains(&k) && on == newest {
            return Some(Sprig::Flying {
                from: self.sprig_from,
                to: on,
                k,
            });
        }
        Some(Sprig::On(on))
    }

    fn carried(&mut self) {
        self.gone = false;
        if self.playing {
            let colour = (self.rounds % MARKS as u32) as u8;
            if self.marks.len() >= MARKS {
                // the full cart has gone to the mill: this crate is the first on the empty one
                self.marks.clear();
            }
            self.marks.push(Mark {
                held: self.crate_held,
                colour,
            });
            self.rounds += 1;
            self.heard.marked = true;
            self.chalked = 0;
            self.laid = false;
            self.phase = Phase::Tally { since: self.t };
        } else {
            self.phase = Phase::Walking { since: self.t };
        }
    }

    fn next_tree(&mut self) {
        self.trees = self.trees.wrapping_add(1);
        let next = Tree::new(self.trees.wrapping_add(1));
        self.tree = std::mem::replace(&mut self.next, next);
        self.crate_held = [0; 3];
        self.leaves.clear();
        self.strikes.clear();
        self.heard.new_tree = true;
        // the new tree stirs as the crew comes to it: this one is the next player's
        self.tree.sway_v[0] += 0.5;
        if self.eager {
            self.eager = false;
            self.playing = true;
            self.phase = Phase::Picking { start: self.t };
        } else {
            self.playing = false;
            self.phase = Phase::Ready;
        }
        // the next player has the idle wait from now
        self.touched = self.t;
        self.quiet_since = self.t;
    }

    /// The walk to the next tree, 0..1, and the crate's carry, 0..1 (for the drawing).
    pub fn walk(&self) -> f32 {
        match self.phase {
            Phase::Walking { since } => ((self.t - since) / PAN).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
    pub fn carry(&self) -> f32 {
        match self.phase {
            Phase::Carrying { since } => {
                let wait = if self.leaving().is_some() { LEAVE } else { 0.0 };
                ((self.t - since - wait) / CARRY).clamp(0.0, 1.0)
            }
            Phase::Walking { .. } | Phase::Tally { .. } => 1.0,
            _ => 0.0,
        }
    }

    /// The full cart going off to the mill and the empty one coming in, 0..1, as a fifth player's crate
    /// waits to be carried to it.
    pub fn leaving(&self) -> Option<f32> {
        match self.phase {
            Phase::Carrying { since } if self.playing && self.marks.len() >= MARKS => {
                Some(((self.t - since) / LEAVE).clamp(0.0, 1.0))
            }
            _ => None,
        }
    }

    /// Olives of each ripeness now in a place (for the sound and the checks).
    pub fn count(&self, at: At) -> [usize; 3] {
        let mut n = [0; 3];
        for o in &self.tree.olives {
            if o.at == at {
                n[o.ripe as usize] += 1;
            }
        }
        n
    }

    pub fn olives(&self) -> &[Olive] {
        &self.tree.olives
    }

    /// The marks as words to keep, and back (save/restore): "held0,held1,held2,colour;..." and the rounds.
    pub fn save(&self) -> String {
        let mut s = format!("{}", self.rounds);
        for m in &self.marks {
            s.push_str(&format!(
                " {},{},{},{}",
                m.held[0], m.held[1], m.held[2], m.colour
            ));
        }
        s
    }

    pub fn restore(&mut self, saved: &str) {
        let mut it = saved.split_whitespace();
        let Some(rounds) = it.next().and_then(|r| r.parse::<u32>().ok()) else {
            return;
        };
        let mut marks = Vec::new();
        for m in it.take(MARKS) {
            let v: Vec<u16> = m.split(',').filter_map(|x| x.parse().ok()).collect();
            if v.len() == 4 && v[..3].iter().map(|&x| x as usize).sum::<usize>() <= OLIVES {
                marks.push(Mark {
                    held: [v[0], v[1], v[2]],
                    colour: (v[3] % MARKS as u16) as u8,
                });
            }
        }
        self.rounds = rounds % 1_000_000;
        self.marks = marks;
    }
}

/// Which ripeness, by index.
pub fn ripe_of(i: usize) -> Ripe {
    match i {
        0 => Ripe::Green,
        1 => Ripe::Turning,
        _ => Ripe::Black,
    }
}
