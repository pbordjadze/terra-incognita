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

const LAY: f64 = 2.2;
const PLUMB: f64 = 2.0;
const PLATES: f64 = 4.5;
pub const PHOTO: f64 = 6.5;
const DINNER: f64 = 6.0;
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

#[derive(Clone, Debug)]
pub struct Game {
    pub day: u32,
    /// seconds since the day began
    pub clock: f64,
    pub stage: Stage,
    /// seconds in this stage
    pub since: f64,
    /// the bent being worked; those below it stand
    pub bent: u8,
    /// each side's angle, degrees from the floor (0) to standing (90)
    pub th: [f32; 2],
    /// lift still being given, each side
    push: [f32; 2],
    /// each peg's pinner (`NONE` not yet)
    pub pegs: [u8; PEGS],
    /// the last call each seat heaved on
    heaved: [i64; SEATS],
    /// the neighbours' last heave, each side
    nb_heave: [i64; 2],
    /// the next neighbours' peg (stage seconds)
    nb_peg: f64,
    last_call: i64,
    /// slips this day
    pub slips: u32,
    /// the clock when this day's frame was done, and the best day's
    pub done_at: Option<f64>,
    pub best: Option<f64>,
    /// how hard the frame is twisted (degrees, signed) and bound now
    pub bound: f32,
    /// the brace nailed, this stage
    braced: bool,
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

/// Which side a seat's crew holds: the players here, lowest seat first, take the sides in turn.
pub fn side_of(seat: u8, crews: &[u8]) -> u8 {
    crews
        .iter()
        .position(|&s| s == seat)
        .map(|i| (i % 2) as u8)
        .unwrap_or((seat % 2) as u8)
}

/// How many players hold a side.
pub fn on_side(side: u8, crews: &[u8]) -> usize {
    (0..crews.len()).filter(|i| (i % 2) as u8 == side).count()
}

impl Game {
    /// A day that opens with its first bent standing and the second part way up.
    pub fn new() -> Game {
        let mut g = Game {
            day: 0,
            clock: OPEN_CLOCK,
            stage: Stage::Raise,
            since: 4.0,
            bent: 1,
            th: [24.0, 22.0],
            push: [0.0; 2],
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
    pub fn nudge(&mut self, side: u8, lift: f32) {
        if self.stage == Stage::Raise && lift.is_finite() {
            self.push[usize::from(side.min(1))] += lift.clamp(0.0, 20.0);
        }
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
        self.since = 0.0;
        self.braced = false;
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
            (6.0, true)
        } else if off.abs() <= WINDOW as f32 {
            (7.5, true)
        } else {
            (3.0, false)
        }
    }

    fn limits(rules: Rules) -> (f32, f32) {
        match (rules.braces, rules.pegs) {
            (true, true) => (10.0, 16.0),
            (true, false) | (false, true) => (7.0, 12.0),
            (false, false) => (5.0, 9.0),
        }
    }

    /// A heave by a seat's crew on call `call`, `off` seconds from it. Returns the lift given (0 if none).
    pub fn heave(&mut self, seat: u8, call: i64, off: f32, crews: &[u8], rules: Rules) -> f32 {
        if !self.can_heave(seat, call) || !off.is_finite() || off.abs() > 1.0 {
            return 0.0;
        }
        self.heaved[usize::from(seat)] = call;
        let side = side_of(seat, crews);
        let (lift, good) = Game::lift(off, rules);
        self.give(seat, side, lift, good, rules)
    }

    fn give(&mut self, by: u8, side: u8, lift: f32, good: bool, rules: Rules) -> f32 {
        let s = usize::from(side.min(1));
        let lead = self.th[s] + self.push[s] - self.th[1 - s] - self.push[1 - s];
        let (bind, _) = Game::limits(rules);
        let lift = if lead > bind && self.th[s] < 89.0 {
            self.ev(Ev::Bind { side: s as u8 });
            lift * 0.45
        } else {
            lift
        };
        self.push[s] += lift;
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
        if self.stage != Stage::Peg || i >= PEGS || self.pegs[i] != NONE {
            return false;
        }
        self.pegs[i] = seat;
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

    /// The day's work run on by `dt`. `crews`: the seats playing (lowest first; alone, one).
    pub fn step(&mut self, dt: f64, crews: &[u8], rules: Rules) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.clock += dt;
        self.since += dt;
        self.calls(crews, rules);
        self.lift_on(dt as f32, rules);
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
                    9.0
                } else {
                    6.0 + 3.0 * hash(n as u64, 99) as f32
                }
            } else {
                1.5
            };
            self.give(NEIGHBOURS, side, lift, rules.call, rules);
        }
    }

    /// The lift given out over a moment, the weight sagging back between, the twist judged.
    fn lift_on(&mut self, dt: f32, rules: Rules) {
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
                    self.nb_peg = if crews.len() > 1 { 2.4 } else { 1.4 };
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
                    self.ev(Ev::Stood);
                    self.to(Stage::Plumb);
                }
            }
            Stage::Plumb => {
                if self.since >= 1.1 && !self.braced {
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
        if !rules.pegs || self.open_pegs().count() == 0 {
            self.to(Stage::Raise);
        } else if self.since >= self.nb_peg {
            let gap = if crews.len() > 1 && !late { 2.6 } else { 1.5 };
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
        self.clock = 0.0;
        self.bent = 0;
        self.th = [0.0; 2];
        self.push = [0.0; 2];
        self.pegs = [NONE; PEGS];
        self.heaved = [i64::MIN; SEATS];
        self.slips = 0;
        self.done_at = None;
        self.last_call = 0;
        self.to(Stage::Lay);
        self.ev(Ev::Day);
    }

    /// The frame's state as the keeper sends it (`net::State`) taken on.
    pub fn adopt(&mut self, s: &crate::net::State) {
        self.day = s.day;
        self.clock = s.clock;
        if let Some(st) = Stage::from_code(s.stage) {
            if st != self.stage {
                self.ev(Ev::Stage(st));
            }
            self.stage = st;
        }
        self.since = s.since;
        self.bent = s.bent.min(BENTS as u8);
        for k in 0..2 {
            self.th[k] = s.th[k];
            self.push[k] = s.push[k];
        }
        for i in 0..PEGS {
            if self.pegs[i] == NONE && s.pegs[i] != NONE {
                self.ev(Ev::Peg {
                    i: i as u8,
                    by: s.pegs[i],
                });
            }
            self.pegs[i] = s.pegs[i];
        }
        self.slips = s.slips;
        self.done_at = (s.done >= 0.0).then_some(s.done);
        self.best = (s.best >= 0.0).then_some(s.best);
    }
}
