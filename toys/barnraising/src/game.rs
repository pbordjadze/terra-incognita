//! The raising as a game, without pictures: what the keeper's phone runs and every other phone runs in step
//! between the keeper's word (`play.rs`). A Pennsylvania barn's frame is a row of bents (cross-frames of
//! posts, beams and braces). Each is laid on the floor and pinned there, then lifted by its top, by hand and
//! then with pike poles, a crew at each side, in time to the master carpenter's call, until it stands; he
//! plumbs it and a brace is nailed. A bent pushed up faster on one side than the other twists out of true
//! (racks): past a little it binds and the leading side's push is lost; past more it slips back.
//!
//! When the last bent stands the plates and rafters go up, everyone climbs onto the frame for the picture,
//! and the dinner bell rings; then a new day at the next farm.
//!
//! Who does what: each player in the room is a crew at one side (`side_of`), sides taken in turn; a side no
//! player holds is the neighbours', who heave on every call. The neighbours pin some of each bent's pegs too.

use serde::{Deserialize, Serialize};

/// Bents in a barn (four bays' frame, plus the one that stands when a day opens).
pub const BENTS: usize = 4;
/// Pegs (oak pins through each joint's tenon) a bent takes on the floor.
pub const PEGS: usize = 6;
/// The game's one step (seconds): every phone runs the frame in these, so the same steps give the same
/// frame.
pub const STEP: f64 = 1.0 / 60.0;
/// Seconds between the calls ("Up!").
pub const CALL: f64 = 1.0;
/// A heave this near a call (seconds) is with it.
pub const WINDOW: f64 = 0.3;
/// The neighbours, as the one who pinned a peg.
pub const NEIGHBOURS: u8 = 9;
/// No one yet.
pub const NONE: u8 = 255;
/// The most seats played.
pub const SEATS: usize = 8;

/// Seconds to carry a bent's timbers out and lay them, and to plumb and brace a standing one.
pub const LAY: f64 = 1.3;
const PLUMB: f64 = 1.2;
/// When in the plumbing the brace is nailed.
pub const BRACE: f64 = 0.7;
const PLATES: f64 = 4.5;
pub const PHOTO: f64 = 6.5;
const DINNER: f64 = 4.5;
/// Past this in the day the neighbours lend every side their hands.
pub const LATE: f64 = 140.0;
/// Where a day opens: the second bent part way up.
pub const OPEN_CLOCK: f64 = 22.0;

/// What the game is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Stage {
    /// the bent's timbers carried out and laid on the floor
    #[default]
    Lay,
    /// its joints pinned
    Peg,
    /// pushed up
    Raise,
    /// stood, plumbed and braced
    Plumb,
    /// the plates and rafters
    Plates,
    /// everyone on the frame, held still for the picture
    Photo,
    /// the bell, and the tables
    Dinner,
}

impl Stage {
    pub fn code(self) -> u8 {
        self as u8
    }
    pub fn from_code(c: u8) -> Option<Stage> {
        Some(match c {
            0 => Stage::Lay,
            1 => Stage::Peg,
            2 => Stage::Raise,
            3 => Stage::Plumb,
            4 => Stage::Plates,
            5 => Stage::Photo,
            6 => Stage::Dinner,
            _ => return None,
        })
    }
}

/// The rules, as the sheet's switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// everyone heaves on the call (off: each when they like, and the call is not given)
    pub call: bool,
    /// braces in the bents, keeping them square (off: they rack sooner and slip)
    pub braces: bool,
    /// the joints pinned before the lift (off: no pinning; the joints open as it goes up)
    pub pegs: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            call: true,
            braces: true,
            pegs: true,
        }
    }
}

/// What happened in a step, for the pictures and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// the call: its number
    Call(i64),
    /// a crew heaved: whose (a seat, or `NEIGHBOURS`), which side, with the call or not, how much
    Heave {
        by: u8,
        side: u8,
        good: bool,
        lift: f32,
    },
    /// a peg driven, by whom
    Peg { i: u8, by: u8 },
    /// the bent bound (racked and the leading side's push lost)
    Bind { side: u8 },
    /// it slipped back
    Slip,
    /// it stood (its feet seated in the sill)
    Stood,
    /// the brace nailed
    Brace,
    /// a new stage
    Stage(Stage),
    /// the dinner bell
    Bell,
    /// a new day
    Day,
}

const MOST_EVENTS: usize = 64;
/// Steps from a heave to its lift beginning.
pub const DELAY: u64 = 12;
/// Steps from the keeper seeing every peg in to the lift beginning.
pub const GO: u32 = 18;
/// The most lifts waiting.
pub const QUEUE: usize = 24;

#[derive(Clone, Debug)]
pub struct Game {
    pub day: u32,
    /// steps since the toy began (never reset: the clock every phone keeps to), since the day began, in
    /// this stage
    pub total: u64,
    pub n: u64,
    pub sn: u32,
    /// seconds since the day began (`n` steps)
    pub clock: f64,
    pub stage: Stage,
    /// seconds in this stage
    pub since: f64,
    /// the bent being worked; those below it stand
    pub bent: u8,
    /// each side's angle, degrees from the floor (0) to standing (90)
    pub th: [f32; 2],
    /// lift still being given, each side
    pub push: [f32; 2],
    /// lifts given but not yet begun: the step they begin, the side, how much (a heave takes `DELAY` steps
    /// to reach the bent, so every phone has heard of it before it moves anything)
    pub queue: Vec<(u64, u8, f32)>,
    /// each peg's pinner (`NONE` not yet)
    pub pegs: [u8; PEGS],
    /// the last call each seat heaved on
    heaved: [i64; SEATS],
    /// the neighbours' last heave, each side
    pub nb_heave: [i64; 2],
    /// the next neighbours' peg (stage seconds)
    pub nb_peg: f64,
    pub last_call: i64,
    /// slips this day
    pub slips: u32,
    /// the clock when this day's frame was done, and the best day's
    pub done_at: Option<f64>,
    pub best: Option<f64>,
    /// how hard the frame is twisted (degrees, signed) and bound now
    pub bound: f32,
    /// the brace nailed, this stage
    pub braced: bool,
    /// this phone follows a keeper: what turns on a touch that may not have reached it yet (the
    /// neighbours' choice of peg, the word that every peg is in) is left to the keeper's word; the rest
    /// (the bent standing, a slip) it runs as the keeper does, by the same steps from the same state
    pub follow: bool,
    /// the stage step of the last peg
    pub pegged: u32,
    /// the stage step the lift begins, once every peg is in (0 not yet)
    pub go: u32,
    pub events: Vec<Ev>,
}

impl Default for Game {
    fn default() -> Game {
        Game::new()
    }
}

/// A number from 0 to 1 for these.
pub fn hash(a: u64, b: u64) -> f64 {
    let mut x = a
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add(0x1656_67B1_9E37_79F9);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// Which side a seat's crew holds: the players here, lowest seat first, take the sides in turn; one alone
/// keeps the side its seat had (so a friend left alone stays where they were).
pub fn side_of(seat: u8, crews: &[u8]) -> u8 {
    if crews.len() <= 1 {
        return seat % 2;
    }
    crews
        .iter()
        .position(|&s| s == seat)
        .map(|i| (i % 2) as u8)
        .unwrap_or(seat % 2)
}

/// How many players hold a side.
pub fn on_side(side: u8, crews: &[u8]) -> usize {
    crews.iter().filter(|&&s| side_of(s, crews) == side).count()
}

impl Game {
    /// A day that opens with its first bent standing and the second part way up.
    pub fn new() -> Game {
        let n = (OPEN_CLOCK / STEP).round() as u64;
        let mut g = Game {
            day: 0,
            total: 0,
            n,
            sn: 240,
            clock: n as f64 * STEP,
            stage: Stage::Raise,
            since: 240.0 * STEP,
            bent: 1,
            th: [24.0, 22.0],
            push: [0.0; 2],
            queue: Vec::with_capacity(QUEUE),
            pegs: [NEIGHBOURS; PEGS],
            heaved: [i64::MIN; SEATS],
            nb_heave: [i64::MIN; 2],
            nb_peg: 0.0,
            last_call: (OPEN_CLOCK / CALL).floor() as i64,
            slips: 0,
            done_at: None,
            best: None,
            bound: 0.0,
            braced: false,
            follow: false,
            pegged: 0,
            go: 0,
            events: Vec::with_capacity(MOST_EVENTS),
        };
        g.events.clear();
        g
    }

    /// An event for the pictures and the sound alone (a friend's heave the keeper gives).
    pub fn note(&mut self, e: Ev) {
        self.ev(e);
    }

    /// Lift added to a side ahead of the keeper's word (my own heave, not yet in it).
    pub fn nudge(&mut self, at: u64, side: u8, lift: f32) {
        if self.stage == Stage::Raise && lift.is_finite() && self.queue.len() < QUEUE {
            self.queue.push((at, side.min(1), lift.clamp(0.0, 20.0)));
        }
    }

    /// Lift waiting for a side.
    fn waiting(&self, s: usize) -> f32 {
        self.queue
            .iter()
            .filter(|q| usize::from(q.1) == s)
            .map(|q| q.2)
            .sum()
    }

    /// The lift still being given, each side, and in all.
    pub fn pushing(&self) -> ([f32; 2], f32) {
        (self.push, self.push[0] + self.push[1])
    }

    fn ev(&mut self, e: Ev) {
        if self.events.len() < MOST_EVENTS {
            self.events.push(e);
        }
    }

    fn to(&mut self, s: Stage) {
        self.stage = s;
        self.sn = 0;
        self.since = 0.0;
        self.braced = false;
        self.pegged = 0;
        self.go = 0;
        self.ev(Ev::Stage(s));
    }

    /// The call nearest this clock, and how far from it (seconds, signed).
    pub fn call_near(clock: f64) -> (i64, f32) {
        let n = (clock / CALL).round();
        (n as i64, (clock - n * CALL) as f32)
    }

    /// Seconds to the next call.
    pub fn to_call(&self) -> f64 {
        let n = (self.clock / CALL).floor() + 1.0;
        n * CALL - self.clock
    }

    /// Whether a seat may heave now (once a call).
    pub fn can_heave(&self, seat: u8, call: i64) -> bool {
        self.stage == Stage::Raise
            && self
                .heaved
                .get(usize::from(seat))
                .is_some_and(|&c| c != call)
    }

    /// The lift one player's heave gives, by how near the call it came.
    pub fn lift(off: f32, rules: Rules) -> (f32, bool) {
        if !rules.call {
            (8.0, true)
        } else if off.abs() <= WINDOW as f32 {
            (10.0, true)
        } else {
            (4.0, false)
        }
    }

    fn limits(rules: Rules) -> (f32, f32) {
        match (rules.braces, rules.pegs) {
            (true, true) => (12.5, 20.0),
            (true, false) | (false, true) => (9.0, 15.0),
            (false, false) => (6.5, 11.0),
        }
    }

    /// A heave by a seat's crew on call `call`, `off` seconds from it. Returns the lift given (0 if none).
    pub fn heave(&mut self, seat: u8, call: i64, off: f32, crews: &[u8], rules: Rules) -> f32 {
        self.heave_at(seat, call, off, crews, rules, self.total + DELAY)
    }

    /// A heave whose lift begins at step `at` (a friend's, timed by their phone; never before the next
    /// step, never more than a second on).
    pub fn heave_at(
        &mut self,
        seat: u8,
        call: i64,
        off: f32,
        crews: &[u8],
        rules: Rules,
        at: u64,
    ) -> f32 {
        let (now, _) = Game::call_near(self.clock);
        let near = call.checked_sub(now).is_some_and(|k| k.abs() <= 2);
        if !near || !off.is_finite() || off.abs() > 1.0 {
            return 0.0;
        }
        let s = usize::from(seat);
        if self.stage == Stage::Plumb && self.sn < 90 && s < SEATS && self.heaved[s] != call {
            // a heave that came as it stood: the crew still pushes, the frame needs no more
            self.heaved[s] = call;
            let (_, good) = Game::lift(off, rules);
            self.ev(Ev::Heave {
                by: seat,
                side: side_of(seat, crews),
                good,
                lift: 0.0,
            });
            return 0.0;
        }
        if !self.can_heave(seat, call) {
            return 0.0;
        }
        self.heaved[usize::from(seat)] = call;
        let side = side_of(seat, crews);
        let (lift, good) = Game::lift(off, rules);
        let at = at.clamp(self.total + 1, self.total + 60);
        self.give(seat, side, lift, good, rules, at)
    }

    fn give(&mut self, by: u8, side: u8, lift: f32, good: bool, rules: Rules, at: u64) -> f32 {
        let s = usize::from(side.min(1));
        let lead = self.th[s] + self.push[s] + self.waiting(s)
            - self.th[1 - s]
            - self.push[1 - s]
            - self.waiting(1 - s);
        let (bind, _) = Game::limits(rules);
        let lift = if lead > bind && self.th[s] < 89.0 {
            self.ev(Ev::Bind { side: s as u8 });
            lift * 0.45
        } else {
            lift
        };
        if self.queue.len() < QUEUE {
            self.queue.push((at, s as u8, lift));
        }
        self.ev(Ev::Heave {
            by,
            side: s as u8,
            good,
            lift,
        });
        lift
    }

    /// A peg driven by a seat. Whether it was.
    pub fn peg(&mut self, seat: u8, i: usize) -> bool {
        // a player's peg the neighbours just took is the player's (their word was on its way)
        let free = |p: u8| p == NONE || (p == NEIGHBOURS && seat != NEIGHBOURS);
        if self.stage != Stage::Peg || i >= PEGS || !free(self.pegs[i]) {
            return false;
        }
        self.pegs[i] = seat;
        self.pegged = self.sn;
        self.ev(Ev::Peg {
            i: i as u8,
            by: seat,
        });
        true
    }

    /// The pegs not yet driven.
    pub fn open_pegs(&self) -> impl Iterator<Item = usize> + '_ {
        (0..PEGS).filter(|&i| self.pegs[i] == NONE)
    }

    /// The hour of the day (for the sun): 8 in the morning at the start, about 4 by the time a quick
    /// frame is up, dusk past `LATE`.
    pub fn hour(&self) -> f64 {
        8.0 + (self.clock / LATE).min(1.25) * 11.0
    }

    /// The day's work run on by one step. `crews`: the seats playing (lowest first; alone, one).
    pub fn tick(&mut self, crews: &[u8], rules: Rules) {
        self.total += 1;
        self.n += 1;
        self.sn = self.sn.saturating_add(1);
        self.clock = self.n as f64 * STEP;
        self.since = f64::from(self.sn) * STEP;
        self.calls(crews, rules);
        self.lift_on(STEP as f32, rules);
        self.stages(crews, rules);
    }

    /// The call, and the neighbours' heaves on it.
    fn calls(&mut self, crews: &[u8], rules: Rules) {
        let n = (self.clock / CALL).floor() as i64;
        let late = self.clock > LATE;
        if n != self.last_call {
            self.last_call = n;
            if self.stage == Stage::Raise && rules.call {
                self.ev(Ev::Call(n));
            }
        }
        if self.stage != Stage::Raise {
            return;
        }
        for side in 0..2u8 {
            // with the call, on it; without, each when he likes, somewhere in the beat
            let at = if rules.call {
                0.0
            } else {
                0.85 * hash(n as u64, u64::from(side) + 7)
            };
            let due = self.clock - n as f64 * CALL >= at * CALL;
            if !due || self.nb_heave[usize::from(side)] == n {
                continue;
            }
            self.nb_heave[usize::from(side)] = n;
            let players = on_side(side, crews);
            let lift = if players == 0 || late {
                if rules.call {
                    12.0
                } else {
                    8.0 + 4.0 * hash(n as u64, 99) as f32
                }
            } else {
                2.5
            };
            self.give(
                NEIGHBOURS,
                side,
                lift,
                rules.call,
                rules,
                self.total + DELAY,
            );
        }
    }

    /// The lift given out over a moment, the weight sagging back between, the twist judged.
    fn lift_on(&mut self, dt: f32, rules: Rules) {
        let now = self.total;
        let push = &mut self.push;
        self.queue.retain(|q| {
            if q.0 > now {
                return true;
            }
            push[usize::from(q.1)] += q.2;
            false
        });
        for s in 0..2 {
            let d = self.push[s] * (dt * 7.0).min(1.0);
            self.push[s] -= d;
            self.th[s] += d;
            if self.stage == Stage::Raise && self.th[s] < 89.0 {
                let sag = 2.2 * self.th[s].to_radians().cos();
                self.th[s] -= sag * dt;
            }
            self.th[s] = self.th[s].clamp(0.0, 90.0);
            if !self.th[s].is_finite() {
                self.th[s] = 0.0;
            }
        }
        self.bound = self.th[0] - self.th[1];
        let (_, slip) = Game::limits(rules);
        if self.stage == Stage::Raise && self.bound.abs() > slip {
            for s in 0..2 {
                self.th[s] = (self.th[s] - 11.0).max(0.0);
                self.push[s] = 0.0;
            }
            self.queue.clear();
            // the leading side drops further: they let go to save it
            let hi = if self.bound > 0.0 { 0 } else { 1 };
            self.th[hi] = (self.th[hi] - self.bound.abs() * 0.5).max(0.0);
            self.slips += 1;
            self.ev(Ev::Slip);
        }
    }

    fn stages(&mut self, crews: &[u8], rules: Rules) {
        match self.stage {
            Stage::Lay => {
                if self.since >= LAY {
                    self.pegs = [NONE; PEGS];
                    self.th = [0.0; 2];
                    self.nb_peg = if crews.len() > 1 { 0.8 } else { 0.6 };
                    if rules.pegs {
                        self.to(Stage::Peg);
                    } else {
                        self.to(Stage::Raise);
                    }
                }
            }
            Stage::Peg => self.pinning(crews, rules),
            Stage::Raise => {
                let stood = self.th.iter().all(|&a| a >= 89.0) && self.bound.abs() < 2.5;
                if stood {
                    self.th = [90.0; 2];
                    self.push = [0.0; 2];
                    self.queue.clear();
                    self.ev(Ev::Stood);
                    self.to(Stage::Plumb);
                }
            }
            Stage::Plumb => {
                if self.since >= BRACE && !self.braced {
                    self.braced = true;
                    self.ev(Ev::Brace);
                }
                if self.since >= PLUMB {
                    self.bent += 1;
                    if usize::from(self.bent) >= BENTS {
                        self.to(Stage::Plates);
                    } else {
                        self.to(Stage::Lay);
                    }
                }
            }
            Stage::Plates => {
                if self.since >= PLATES {
                    self.done_at = Some(self.clock);
                    self.best = Some(self.best.map_or(self.clock, |b| b.min(self.clock)));
                    self.to(Stage::Photo);
                    self.ev(Ev::Bell);
                }
            }
            Stage::Photo => {
                if self.since >= PHOTO {
                    self.to(Stage::Dinner);
                }
            }
            Stage::Dinner => {
                if self.since >= DINNER {
                    self.new_day();
                }
            }
        }
    }

    /// The neighbours' pegs, and the lift once all are in.
    fn pinning(&mut self, crews: &[u8], rules: Rules) {
        let late = self.clock > LATE;
        // all in, and a moment for a friend's last word to arrive
        let settled = self.sn >= self.pegged.saturating_add(24);
        if self.open_pegs().count() == 0 && settled && !self.follow && self.go == 0 {
            // the keeper's word that the lift begins, said far enough ahead that every phone has it
            // before then and they all begin at the same step
            self.go = self.sn.saturating_add(GO);
        }
        if !rules.pegs || (self.go != 0 && self.sn >= self.go) {
            self.to(Stage::Raise);
        } else if self.since >= self.nb_peg && !self.follow && self.open_pegs().count() > 0 {
            let gap = if crews.len() > 1 && !late { 1.0 } else { 0.75 };
            self.nb_peg = self.since + gap;
            let open: Vec<usize> = self.open_pegs().collect();
            let k = hash(
                u64::from(self.day) * 31 + u64::from(self.bent),
                self.since.to_bits(),
            );
            let i = open[((k * open.len() as f64) as usize).min(open.len() - 1)];
            self.peg(NEIGHBOURS, i);
        }
    }

    /// The next farm, at eight in the morning.
    pub fn new_day(&mut self) {
        self.day = self.day.wrapping_add(1);
        self.n = 0;
        self.clock = 0.0;
        self.bent = 0;
        self.th = [0.0; 2];
        self.push = [0.0; 2];
        self.queue.clear();
        self.pegs = [NONE; PEGS];
        self.heaved = [i64::MIN; SEATS];
        self.slips = 0;
        self.done_at = None;
        self.last_call = 0;
        self.to(Stage::Lay);
        self.ev(Ev::Day);
    }

    /// The frame's state as the keeper sends it (`net::State`) taken on: everything the steps need, so
    /// this phone runs on from it exactly as the keeper does. No events: what happened comes in the
    /// keeper's own list.
    pub fn adopt(&mut self, s: &crate::net::State) {
        self.day = s.day;
        self.total = s.total;
        self.n = s.n;
        self.sn = s.sn;
        self.clock = s.n as f64 * STEP;
        self.since = f64::from(s.sn) * STEP;
        if let Some(st) = Stage::from_code(s.stage) {
            self.stage = st;
        }
        self.bent = s.bent.min(BENTS as u8);
        self.th = s.th;
        self.push = s.push;
        self.queue.clone_from(&s.q);
        self.bound = self.th[0] - self.th[1];
        self.pegs = s.pegs;
        self.nb_heave = s.nb;
        self.nb_peg = s.np;
        self.last_call = s.lc;
        self.braced = s.br;
        self.pegged = s.pg;
        self.go = s.go;
        self.slips = s.slips;
        self.done_at = (s.done >= 0.0).then_some(s.done);
        self.best = (s.best >= 0.0).then_some(s.best);
    }
}

impl Game {
    /// The keeper's word on the frame, without the room's parts (`Play` adds them).
    pub fn state(&self) -> crate::net::State {
        crate::net::State {
            day: self.day,
            total: self.total,
            n: self.n,
            sn: self.sn,
            stage: self.stage.code(),
            bent: self.bent,
            th: self.th,
            push: self.push,
            q: self.queue.clone(),
            pegs: self.pegs,
            nb: self.nb_heave,
            lc: self.last_call,
            np: self.nb_peg,
            br: self.braced,
            pg: self.pegged,
            go: self.go,
            slips: self.slips,
            done: self.done_at.unwrap_or(-1.0),
            best: self.best.unwrap_or(-1.0),
            a: [0; SEATS],
            r: 7,
            w: vec![0],
            e: Vec::new(),
        }
    }
}
