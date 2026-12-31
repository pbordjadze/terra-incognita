//! The castell itself: the plan, the climb and the coming down, and how the tower sways on the pinya.
//!
//! Levels are counted as castellers count them: the baixos (level 1) stand on the ground inside the
//! pinya, and each level above stands on the shoulders of the one below, up to the enxaneta on top (a
//! castell "de 9" has nine). The top three are the pom de dalt: two dosos, the aixecador crouched on
//! them, the enxaneta. A tower of eight or nine stands on a folre, a second ring standing on the
//! pinya's shoulders; of ten, on manilles too, a third ring on the folre.
//!
//! The sway is one number, the tower's lean (radians; positive leans right on the screen), which grows by
//! itself as the tower gets taller (an inverted pendulum, stiffer for every level it carries) and is held
//! by the pinya: the colla's own people, the folre and manilles, and every finger on the glass, each a
//! pair of hands in the pinya at its own side, bracing hardest when the tower leans toward it. A finger
//! put down pushes the tower away from its side, lifted it lets it lean that way, moved it jostles it.
//! Too far over and the tower comes apart (a fall, llenya): the pinya catches the people.

use crate::game::{Outcome, Rng};

/// The rules, as the switches name them.
pub const RULES: [&str; 3] = [
    "The pinya braces",
    "Folre and manilles",
    "The gralla sets the pace",
];
pub const PINYA: usize = 0;
pub const FOLRE: usize = 1;
pub const GRALLA: usize = 2;

/// A level's height (m): each stands on the shoulders of the last.
pub const LEVEL: f64 = 1.34;
/// The pinya's reach either side (m) as the screen shows it; fingers beyond count as at its edge.
pub const REACH: f64 = 4.5;
/// The lean at which a tower can no longer be held (radians).
pub const FALL: f64 = 0.13;
/// The most fingers the pinya keeps track of (any more are still welcome, and count as the last).
pub const MAX_HANDS: usize = 16;
/// Past this share of a fall the tower is in danger: it shows its lean, the pinya on that side heaves, and
/// the plaza groans.
pub const WARN: f64 = 0.55;
/// However fast it goes over, a tower in danger hangs at its worst this long before it can come apart (s),
/// so the table always sees which way it is going and can put hands down there.
pub const HANG: f64 = 1.3;
/// How long the pinya takes to form round the baixos (s): the time fingers have to gather before the climb.
pub const FORMING: f64 = 2.2;
/// A finger held this long is bracing (s); a quicker one is only a push, and claims nothing.
pub const HOLDING: f64 = 0.4;
/// The least claim (a share of a fall held off, times seconds) that wins a tower: below it the tower is the
/// colla's own, and nobody's at the table.
pub const CLAIM: f64 = 0.015;
/// How fast a held hand's claim fades (s): it claims for the lean it came down against.
pub const FRESH: f64 = 1.6;
/// How far toward a hand's side the tower must lean when it comes down for it to be a save.
pub const SAVE: f64 = 0.15;
/// The most seats the tower keeps claims for.
pub const SEATS: usize = 6;

/// What the colla's own pinya holds, the instability a level adds, and what each finger brings.
const K0: f64 = 6.6;
const KG: f64 = 0.18;
const KF: f64 = 1.15;
const K_FOLRE: f64 = 3.0;
const K_MANILLES: f64 = 3.2;
/// The sway's random forcing (radians per second per root second) at the top of a full tower.
const SIGMA: f64 = 0.17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The pinya gathering round the baixos; fingers coming down now decide how high to go.
    Forming,
    /// A level climbing (`climb`).
    Climbing,
    /// The enxaneta on top: the hand goes up (carregat).
    Aleta,
    /// The levels leaving from the top down.
    Descending,
    /// Down whole (descarregat), the plaza cheering.
    Done,
    /// It came apart.
    Fallen,
}

/// The tower attempted this round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub levels: u8,
    pub folre: bool,
    pub manilles: bool,
}

impl Plan {
    /// How high the pinya can go with `hands` fingers in it (the colla's own alone: six).
    pub fn for_hands(hands: usize, extra: bool) -> Plan {
        let levels = match hands {
            0..=1 => 6 + u8::from(extra),
            2..=3 => 7,
            4..=5 => 8,
            6..=7 => 9,
            _ => 10,
        };
        Plan {
            levels,
            folre: levels >= 8,
            manilles: levels >= 10,
        }
    }
    /// How many people stand on level `l` (1 = the baixos) of a tower of three.
    pub fn people(&self, l: u8) -> usize {
        let top = self.levels;
        if l == top || l + 1 == top {
            1
        } else if l + 2 == top {
            2
        } else {
            3
        }
    }
}

/// A finger in the pinya: where it is (m from the tower's axis), when it came, how it has moved.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub id: u64,
    pub x: f64,
    pub since: f64,
    /// whose: the seat the finger came down in
    pub seat: u8,
    /// how much of the tower's lean this hand has caught where it leaned (its save)
    pub caught: f64,
    /// it came down as the tower leaned toward it, at least `SAVE` of a fall: only such a hand can catch
    pub saving: bool,
}

/// A doll the finger brought: it runs in, braces, and steps back when the finger lifts.
#[derive(Clone, Copy, Debug)]
pub struct Joiner {
    pub id: u64,
    pub x: f64,
    /// 0 arriving .. 1 bracing; falls back to 0 as it leaves
    pub in_: f64,
    pub leaving: bool,
    pub seed: u32,
    pub seat: u8,
}

/// One person thrown off a tower that came apart.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub turn: f64,
    pub spin: f64,
    pub level: u8,
    pub caught: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Formed(Plan),
    /// level `l` is up
    Climbed(u8),
    /// a climber's step on someone's shoulders, how hard and where (x, m)
    Step(f64, f64),
    Aleta,
    /// level `l` has come down
    Left(u8),
    Down,
    Fell {
        carregat: bool,
    },
    /// a lurch the plaza gasps at: how far over (0..1 of a fall)
    Wobble(f64),
    Join(f64),
    Leave(f64),
}

#[derive(Clone)]
pub struct Castell {
    pub on: [bool; 3],
    pub plan: Plan,
    pub stage: Stage,
    /// seconds in this stage
    pub age: f64,
    /// levels standing: 1 is the baixos alone, `plan.levels` the whole tower; the fraction is the climber
    /// on the way up (or the one on the way down)
    pub built: f64,
    /// how long this level's climb (or descent) takes
    pub span: f64,
    pub lean: f64,
    pub turn: f64,
    pub hands: Vec<Hand>,
    pub joiners: Vec<Joiner>,
    pub bodies: Vec<Body>,
    /// the most fingers held while the pinya formed
    pub gathered: usize,
    pub carregat: bool,
    pub events: Vec<Event>,
    /// the last lurch gasped at (s ago)
    gasp: f64,
    /// a climber's steps still to come this level: progress at which each lands
    steps: [f64; 3],
    rng: Rng,
    pub t: f64,
    /// the colla tries a seventh level now and then when no one has joined
    bold: bool,
    /// the pinya's half-width on the screen (m): a finger there holds from the edge
    pub reach: f64,
    /// how long the tower has been in danger (s; 0 when it isn't)
    pub warn: f64,
    /// each seat's claim on this tower: its best catch over the climb, a hand that came down where the tower
    /// leaned and held it there (one save counts, so more fingers or more tries win nothing more)
    pub claim: [f64; SEATS],
    /// whose the tower is: the seat whose hands held it best when the enxaneta's hand went up (None: the
    /// colla's own, or not up yet)
    pub crown: Option<u8>,
    /// the night is won: the seat whose colla the plaza cheers (set by the game)
    pub fete: Option<u8>,
    /// the seats that reach both sides of the pinya (the bottom and top of the screen): their catches count
    /// half, as they can catch a lean either way and the side seats only theirs (set by the game)
    pub spans: [bool; SEATS],
}

impl Castell {
    pub fn new(seed: u64) -> Castell {
        Castell {
            on: [true; 3],
            plan: Plan::for_hands(0, false),
            stage: Stage::Forming,
            age: 0.0,
            built: 1.0,
            span: 2.4,
            lean: 0.0,
            turn: 0.0,
            hands: Vec::with_capacity(MAX_HANDS),
            joiners: Vec::with_capacity(MAX_HANDS + 4),
            bodies: Vec::with_capacity(32),
            gathered: 0,
            carregat: false,
            events: Vec::with_capacity(32),
            gasp: 10.0,
            steps: [2.0; 3],
            rng: Rng::new(seed),
            t: 0.0,
            bold: false,
            reach: REACH,
            warn: 0.0,
            claim: [0.0; SEATS],
            crown: None,
            fete: None,
            spans: [false; SEATS],
        }
    }

    /// A new round: the pinya forms again round the baixos.
    pub fn form(&mut self) {
        self.stage = Stage::Forming;
        self.age = 0.0;
        self.built = 1.0;
        self.lean = 0.0;
        self.turn = 0.0;
        self.warn = 0.0;
        self.claim = [0.0; SEATS];
        self.crown = None;
        self.bodies.clear();
        self.carregat = false;
        self.gathered = self.hands.len();
        self.bold = self.rng.unit() < 0.35;
        self.plan = Plan::for_hands(self.gathered, self.bold);
    }

    /// The tableau at the night's end: the last tower standing whole again, still, the hand up in
    /// `crown`'s colours (it stays so until the next `form`).
    pub fn raise(&mut self, crown: Option<u8>) {
        self.stage = Stage::Aleta;
        self.age = 1.0;
        self.built = self.plan.levels as f64;
        self.carregat = true;
        self.crown = crown;
        self.lean = 0.0;
        self.turn = 0.0;
        self.warn = 0.0;
        self.bodies.clear();
    }

    pub fn standing(&self) -> bool {
        matches!(
            self.stage,
            Stage::Climbing | Stage::Aleta | Stage::Descending
        )
    }

    /// Whether the round is over (down whole or fallen).
    pub fn over(&self) -> Option<Outcome> {
        match self.stage {
            Stage::Done => Some(Outcome::Descarregat(self.plan.levels)),
            Stage::Fallen if self.carregat => Some(Outcome::Carregat(self.plan.levels)),
            Stage::Fallen => Some(Outcome::Intent(self.plan.levels)),
            _ => None,
        }
    }

    /// The seat whose hands hold the tower best so far, if its claim is enough and more than any other's.
    pub fn leader(&self) -> Option<u8> {
        let (mut best, mut second, mut who) = (0.0, 0.0, None);
        for (k, &c) in self.claim.iter().enumerate() {
            if c > best {
                second = best;
                best = c;
                who = Some(k as u8);
            } else if c > second {
                second = c;
            }
        }
        who.filter(|_| best >= CLAIM && best > second + 1e-9)
    }

    /// Whose colour the enxaneta wears: the crown once her hand is up, the leader as she climbs.
    pub fn colours(&self) -> Option<u8> {
        if self.carregat {
            self.crown
        } else {
            self.leader()
        }
    }

    /// Each hand's catch, this step: a hand that came down where the tower leans catches it, most just after
    /// it lands; a seat's claim is its best catch (one save, however many fingers or tries).
    fn hold_claims(&mut self, dt: f64) {
        let s = self.lean.signum();
        let o = self.over_by();
        let (t, reach) = (self.t, self.reach);
        for h in self.hands.iter_mut() {
            if !h.saving || t - h.since < HOLDING {
                continue;
            }
            // the save, not the standing there: a hand held on and on still braces, but catches ever less
            let fresh = (-(t - h.since - HOLDING) / FRESH).exp();
            let k = (h.seat as usize).min(SEATS - 1);
            let half = if self.spans[k] { 0.5 } else { 1.0 };
            let w = ((h.x / reach).clamp(-1.0, 1.0) * s).max(0.0) * fresh * half;
            h.caught += dt * o * o * w;
            self.claim[k] = self.claim[k].max(h.caught);
        }
    }

    fn side(&self, x: f64) -> f64 {
        (x / self.reach).clamp(-1.0, 1.0)
    }

    /// How hard a lean is held back, per radian.
    pub fn brace(&self) -> f64 {
        let braces = self.on[PINYA];
        let mut k = if braces { K0 } else { K0 * 0.4 };
        if braces {
            let s = self.lean.signum();
            for h in &self.hands {
                let side = (h.x / self.reach).clamp(-1.0, 1.0);
                // a pair of hands holds most on the side the tower leans to, and some from anywhere
                let w = 0.25 + 1.25 * (side * s).max(0.0);
                k += KF * w;
            }
        }
        if self.on[FOLRE] {
            if self.plan.folre {
                k += K_FOLRE;
            }
            if self.plan.manilles {
                k += K_MANILLES;
            }
        }
        k
    }

    /// How much the standing tower wants to go over, per radian.
    pub fn tips(&self) -> f64 {
        KG * self.built * self.built
    }

    /// How far over the tower is, as a share of a fall (0 upright .. 1 about to go).
    pub fn over_by(&self) -> f64 {
        (self.lean.abs() / FALL).min(1.0)
    }

    /// The lean as drawn: small sways as they are, a lean toward a fall shown more than twice as far, so a
    /// table can see from across the room which way it is going.
    pub fn shown_lean(&self) -> f64 {
        let o = self.over_by();
        self.lean * (1.0 + 1.6 * o * o)
    }

    /// A finger came down at `x` (m from the axis), in seat `seat`.
    pub fn down(&mut self, id: u64, x: f64, seat: u8) {
        if self.hands.iter().any(|h| h.id == id) {
            return;
        }
        if self.hands.len() >= MAX_HANDS {
            return;
        }
        self.hands.push(Hand {
            id,
            x,
            since: self.t,
            seat,
            caught: 0.0,
            saving: self.standing() && self.lean * x > 0.0 && self.over_by() >= SAVE,
        });
        self.gathered = self.gathered.max(self.hands.len());
        let more = Plan::for_hands(self.gathered, self.bold);
        // more hands, a taller tower: the colla raises its sights while the tronc is still going up
        let early = self.stage == Stage::Forming
            || (self.stage == Stage::Climbing && self.built + 2.5 < self.plan.levels as f64);
        if early && more.levels > self.plan.levels {
            self.plan = more;
        }
        if self.standing() {
            // put down, a pair of hands pushes the tower away from its side: right where it leans
            let reach = (self.built / 10.0).min(1.0);
            self.turn -= 0.022 * self.side(x) * reach;
        }
        let seed = (id as u32).wrapping_mul(2_654_435_761) ^ (self.t * 1000.0) as u32;
        if let Some(j) = self.joiners.iter_mut().find(|j| j.id == id) {
            j.leaving = false;
            j.seat = seat;
        } else if self.joiners.len() < MAX_HANDS + 4 {
            self.joiners.push(Joiner {
                id,
                x: x.clamp(-6.2, 6.2),
                in_: 0.0,
                leaving: false,
                seed,
                seat,
            });
        }
        self.events.push(Event::Join(x));
    }

    /// A finger moved to `x`.
    pub fn moved(&mut self, id: u64, x: f64) {
        let standing = self.standing();
        let reach = (self.built / 10.0).min(1.0);
        if let Some(h) = self.hands.iter_mut().find(|h| h.id == id) {
            let dx = (x - h.x).clamp(-0.5, 0.5);
            h.x = x;
            if standing {
                // a hand that shifts jostles the people it holds
                self.turn += 0.05 * dx * reach;
            }
        }
        if let Some(j) = self.joiners.iter_mut().find(|j| j.id == id) {
            j.x = x.clamp(-6.2, 6.2);
        }
    }

    /// A finger lifted.
    pub fn up(&mut self, id: u64) {
        let Some(i) = self.hands.iter().position(|h| h.id == id) else {
            return;
        };
        let h = self.hands.swap_remove(i);
        if self.standing() && self.t - h.since > 0.4 {
            // hands that were holding go, and the tower lurches into the gap they leave (a quick tap
            // is only a push)
            let reach = (self.built / 10.0).min(1.0);
            self.turn += 0.035 * self.side(h.x) * reach;
        }
        for j in self.joiners.iter_mut().filter(|j| j.id == id) {
            j.leaving = true;
        }
        self.events.push(Event::Leave(h.x));
    }

    /// Every finger gone at once (the shell lost them).
    pub fn lift_all(&mut self) {
        let ids: Vec<u64> = self.hands.iter().map(|h| h.id).collect();
        for id in ids {
            self.up(id);
        }
    }

    fn climb_time(&mut self, level: u8, down: bool) -> f64 {
        let kid = level + 2 >= self.plan.levels;
        let base = match (down, kid) {
            (false, false) => 3.0,
            (false, true) => 2.0,
            // coming down is quicker than going up: one after another, down the outside
            (true, false) => 1.0,
            (true, true) => 0.6,
        };
        if self.on[GRALLA] {
            base
        } else {
            // with no music to keep them together, climbers go when they like: hurried or slow
            base * (0.5 + 1.0 * self.rng.unit())
        }
    }

    fn start_level(&mut self, level: u8, down: bool) {
        self.span = self.climb_time(level, down);
        let ragged = if self.on[GRALLA] { 0.0 } else { 0.12 };
        for (k, s) in self.steps.iter_mut().enumerate() {
            *s = 0.25 + 0.28 * k as f64 + ragged * self.rng.signed();
        }
    }

    /// Runs the tower `dt` seconds.
    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.age += dt;
        self.gasp += dt;
        self.run_joiners(dt);
        if self.fete.is_some() {
            // the tableau holds still
            return;
        }
        match self.stage {
            Stage::Forming => {
                if self.age > FORMING {
                    self.plan = Plan::for_hands(self.gathered.max(self.hands.len()), self.bold);
                    self.stage = Stage::Climbing;
                    self.age = 0.0;
                    self.start_level(2, false);
                    self.events.push(Event::Formed(self.plan));
                }
            }
            Stage::Climbing => self.climbing(dt),
            Stage::Aleta => {
                if !self.carregat && self.age > 0.6 {
                    self.crown = self.leader();
                    self.carregat = true;
                    self.events.push(Event::Aleta);
                }
                if self.age > 2.2 {
                    self.stage = Stage::Descending;
                    self.age = 0.0;
                    let top = self.plan.levels;
                    self.start_level(top, true);
                }
            }
            Stage::Descending => self.descending(dt),
            Stage::Done => {}
            Stage::Fallen => self.run_bodies(dt),
        }
        if matches!(self.stage, Stage::Climbing) {
            self.hold_claims(dt);
        }
        if self.standing() {
            self.sway(dt);
        } else if self.stage != Stage::Fallen {
            self.lean *= (-dt * 2.0).exp();
            self.turn *= (-dt * 2.0).exp();
        }
    }

    fn climbing(&mut self, dt: f64) {
        let level = self.built.floor() as u8 + 1;
        let before = self.built.fract();
        self.built = (self.built + dt / self.span).min(self.plan.levels as f64);
        let after = if self.built.fract() < before {
            1.0
        } else {
            self.built.fract()
        };
        self.steps_between(before, after, level);
        if after >= 1.0 || self.built >= self.plan.levels as f64 {
            self.built = level as f64;
            self.events.push(Event::Climbed(level));
            if level >= self.plan.levels {
                self.stage = Stage::Aleta;
                self.age = 0.0;
            } else {
                self.start_level(level + 1, false);
            }
        }
    }

    fn descending(&mut self, dt: f64) {
        let level = self.built.ceil() as u8;
        let before = 1.0 - (self.built - (level as f64 - 1.0));
        self.built = (self.built - dt / self.span).max(1.0);
        let after = 1.0 - (self.built - (level as f64 - 1.0));
        self.steps_between(before, after.min(1.0), level);
        if self.built <= level as f64 - 1.0 + 1e-9 {
            self.built = level as f64 - 1.0;
            self.events.push(Event::Left(level));
            if self.built <= 1.0 + 1e-9 {
                self.built = 1.0;
                self.stage = Stage::Done;
                self.age = 0.0;
                self.events.push(Event::Down);
            } else {
                self.start_level(level - 1, true);
            }
        }
    }

    /// A climber's steps between progress `a` and `b` of level `level`: each a small shove.
    fn steps_between(&mut self, a: f64, b: f64, level: u8) {
        for k in 0..3 {
            let s = self.steps[k];
            if s > a && s <= b {
                let hard = 0.6 + 0.4 * self.rng.unit();
                let hard = if self.on[GRALLA] { hard } else { hard * 1.8 };
                let reach = level as f64 / 10.0;
                self.turn += 0.012 * hard * reach * self.rng.signed();
                let x = (k as f64 - 1.0) * 0.3;
                self.events.push(Event::Step(hard, x));
            }
        }
    }

    fn sway(&mut self, dt: f64) {
        let n = (dt / (1.0 / 120.0)).ceil().max(1.0) as usize;
        let h = dt / n as f64;
        let top = (self.built / 10.0).min(1.0);
        for _ in 0..n {
            let k = self.brace() - self.tips();
            let damp = 1.2 + 0.05 * self.hands.len().min(10) as f64;
            // a tower in danger shakes: the people in it can't hold still
            let shake = if self.warn > 0.0 { 1.5 } else { 1.0 };
            let kick = shake * SIGMA * top * h.sqrt() * self.rng.gauss();
            self.turn += (-k * self.lean - damp * self.turn) * h + kick;
            self.lean += self.turn * h;
        }
        if !self.lean.is_finite() || !self.turn.is_finite() {
            self.lean = 0.0;
            self.turn = 0.0;
        }
        let over = self.lean.abs() / FALL;
        if over > WARN {
            if self.warn == 0.0 && self.gasp > 1.0 {
                self.gasp = 0.0;
                self.events.push(Event::Wobble(over.min(1.0)));
            }
            self.warn += dt;
        } else {
            self.warn = (self.warn - 2.0 * dt).max(0.0);
            if self.warn < 0.2 {
                self.warn = 0.0;
            }
        }
        if self.lean.abs() > FALL {
            if self.warn >= HANG {
                self.collapse();
            } else {
                // hanging at its worst, trembling: the pinya holds it a moment longer
                self.lean = FALL * self.lean.signum();
                if self.turn * self.lean > 0.0 {
                    self.turn *= -0.15;
                }
            }
        }
    }

    /// The tower comes apart: everyone on it is thrown the way it leant, and the pinya catches them.
    pub fn collapse(&mut self) {
        self.bodies.clear();
        let dir = self.lean.signum();
        let levels = self.built.ceil() as u8;
        for l in 2..=levels {
            let n = self.plan.people(l);
            let y = (l as f64 - 1.0) * LEVEL + 0.9;
            for i in 0..n {
                if self.bodies.len() >= self.bodies.capacity() {
                    break;
                }
                let x0 = (i as f64 - (n as f64 - 1.0) * 0.5) * 0.42 + self.lean * y;
                let out = 0.6 + 0.25 * y;
                self.bodies.push(Body {
                    p: [x0, y],
                    v: [
                        dir * out * (0.6 + 0.6 * self.rng.unit()) + 0.6 * self.rng.signed(),
                        0.4 * self.rng.unit(),
                    ],
                    turn: 0.0,
                    spin: dir * (1.5 + 2.5 * self.rng.unit()),
                    level: l,
                    caught: false,
                });
            }
        }
        self.stage = Stage::Fallen;
        self.age = 0.0;
        self.built = 1.0;
        self.events.push(Event::Fell {
            carregat: self.carregat,
        });
    }

    fn run_bodies(&mut self, dt: f64) {
        for b in self.bodies.iter_mut().filter(|b| !b.caught) {
            b.v[1] -= 9.8 * dt;
            b.p[0] += b.v[0] * dt;
            b.p[1] += b.v[1] * dt;
            b.turn += b.spin * dt;
            // the pinya's raised arms catch them; past its edge, the sand
            let floor = if b.p[0].abs() < REACH { 1.55 } else { 0.3 };
            if b.p[1] <= floor {
                b.p[1] = floor;
                b.caught = true;
            }
            b.p[0] = b.p[0].clamp(-REACH * 1.6, REACH * 1.6);
        }
    }

    fn run_joiners(&mut self, dt: f64) {
        for j in self.joiners.iter_mut() {
            if j.leaving {
                j.in_ -= dt / 0.6;
            } else {
                j.in_ = (j.in_ + dt / 0.45).min(1.0);
            }
        }
        self.joiners.retain(|j| j.in_ > 0.0 || !j.leaving);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays a round with `hands` fingers held still, evenly spread, and says how it ended.
    fn round(hands: usize, seed: u64) -> Option<Outcome> {
        let mut c = Castell::new(seed);
        for i in 0..hands {
            let x = -3.0 + 6.0 * (i as f64 + 0.5) / hands as f64;
            c.down(i as u64, x, 0);
        }
        c.form();
        for _ in 0..(90 * 60) {
            c.run(1.0 / 60.0);
            if let Some(o) = c.over() {
                return Some(o);
            }
        }
        None
    }

    #[test]
    fn rounds_end() {
        for hands in [0, 3, 6, 10] {
            for seed in 1..4 {
                assert!(round(hands, seed).is_some(), "{hands} hands, seed {seed}");
            }
        }
    }
}

#[cfg(test)]
mod grow {
    use super::*;

    #[test]
    fn hands_raise_the_tower_while_it_climbs() {
        let mut c = Castell::new(5);
        c.form();
        while c.built < 3.0 {
            c.run(1.0 / 60.0);
        }
        for i in 0..7 {
            c.down(i, i as f64 - 3.0, 0);
        }
        assert_eq!(c.plan.levels, 9, "{:?} built {}", c.plan, c.built);
    }
}

#[cfg(test)]
#[path = "tower_claims.rs"]
mod claims;
