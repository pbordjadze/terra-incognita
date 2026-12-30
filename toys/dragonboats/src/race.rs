//! The race: two boats, ten benches each (two paddlers a bench, one each side), a drummer in the bow and a
//! steerer at the stern, as on the Miluo (22 a crew: 20 paddlers, a drummer, a helmsman). The boat is a mass
//! the strokes push and the water holds back (drag as the square of its speed). Each stroke is one long
//! pull: a force through its drive, its impulse the size of the measured strokes (Gomory, Stokes and Ball
//! 2012: about 30 to 75 N·s a paddler, 68 to 72 strokes a minute, 3.0 to 3.3 m a stroke). Strokes on the
//! drum carry the boat; a stroke caught far from it is weak, and further off it checks the boat: the blade
//! goes in while the boat runs past it (the forward slip of the blade they measured, a braking force). The
//! front bench sets the pace (the pacers) and each bench follows the one in front of it, so a pacer out of
//! time pulls the whole boat out of time. At a faster rate each stroke is shorter (Ho et al.), so the rate
//! that carries the boat furthest is near 72.
//!
//! Who pulls decides it (`spirit`, the toy's own rule): a crew pulls harder for a drummer or a bench that
//! keeps the beat, and goes slack when its own sit idle. A boat with no one of the room in it is the
//! village's own home crew, steady (`HOME`); a boat with the room's paddlers in it pulls as hard as they do:
//! in time it beats the home crew, raggedly it still does a little, idle it loses (`SLACK`). A bench whose
//! phone sits idle pulls nothing, and the bench behind it has no one to follow. Alone, the red boat's crew
//! pulls for the reader's drum the same way. So trying always beats doing nothing.

use crate::figures::BENCHES;

/// The race's length (m): a sprint (the Miluo's own race is 500 m).
pub const RACE_M: f64 = 100.0;
/// The boat and its 22 (kg), and the water's hold on the hull (N for a (m/s)²).
const MASS: f64 = 300.0 + 22.0 * 72.0;
const DRAG: f64 = 85.0;
/// A bench's stroke at its best (two paddlers, N·s).
const IMPULSE: f64 = 120.0;
/// How long the line waits, the gong's three strokes and the start (s); how long the finish holds.
pub const LINE_S: f64 = 4.6;
pub const START_AT: f64 = 3.6;
pub const DONE_S: f64 = 7.5;
/// A phone's bench that hasn't pulled for this long sits idle, its paddle up (s).
pub const IDLE_S: f64 = 2.5;
/// A crew's spirit: the village's own home crew, a crew whose own sit idle, and how much the room's heat
/// adds (a share of the best stroke's power).
pub const HOME: f64 = 0.9;
pub const SLACK: f64 = 0.7;
pub const HEAT: f64 = 0.52;
/// Alone, the reader's boat while nobody drums it: a shade below the home crew, so the race is close but the
/// drum is what wins it.
pub const UNDRUMMED: f64 = HOME - 0.04;
/// The heat at which a crew pulls as the home crew does: where a phone's bench, or a reader's drum, starts.
pub const NEUTRAL: f64 = (HOME - SLACK) / HEAT;
/// How fast a bench's or a drum's heat cools (s).
const COOL_S: f64 = 3.0;

/// The rules, as the switches name them (`Toy::switches`).
pub const RULES: [&str; 3] = [
    "Strokes off the drum check the boat",
    "Each bench follows the one in front",
    "Faster strokes are shorter",
];

/// Which part a race is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// at the line since `since` (the gong strikes, then they go)
    Line { since: f64 },
    /// racing since `since`
    Race { since: f64 },
    /// over: `winner` crossed first, at `since`
    Done { since: f64, winner: usize },
}

/// What happened this step, for the sound and the phones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a gong at the line (`n` of three; 3 is the start)
    Gong { n: u8 },
    /// boat `boat`'s drum, struck (`hard` for the start and the finish's push)
    Drum { boat: usize, hard: bool },
    /// a village paddler's stroke caught (`quality` 0..1; a check below 0)
    Catch {
        boat: usize,
        bench: usize,
        quality: f32,
        human: bool,
    },
    /// a boat crossed the line
    Finish { boat: usize, first: bool },
    /// a beat's strokes, all caught: how together they landed (0 none .. 1 all twenty as one)
    Together { boat: usize, together: f32 },
}

/// One stroke being pulled: when it was caught, how hard and how well.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pull {
    pub at: f64,
    pub drive: f64,
    pub impulse: f64,
    /// a check: braking at the catch (N·s)
    pub check: f64,
}

/// A bench: its pair of paddlers, who (if anyone) in the room is paddling it, and its last stroke.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bench {
    /// a phone's seat, while one paddles it
    pub human: Option<u8>,
    /// the last stroke's catch (s), its length 0..1 and its timing 0..1 (below 0: a check)
    pub caught: f64,
    pub len: f32,
    pub quality: f32,
    /// the last stroke's offset from its beat (s), which the bench behind follows
    pub off: f64,
    /// a village paddler's catch, waiting for its time
    pub due: Option<f64>,
    /// when its phone last pulled (s)
    pub heard: f64,
    /// its phone is pulling (not gone quiet)
    pub awake: bool,
    /// how hot its phone's pulling is (0 idle .. 1 every stroke in time), cooling
    pub heat: f64,
    /// the last beat its phone's stroke counted for (a second stroke on one beat fights the boat)
    pub beat_n: i64,
}

/// A drum: its beats, either the drummer's program or a reader's taps.
#[derive(Clone, Debug, Default)]
pub struct Drum {
    /// the next beat (s) and its number
    pub next: f64,
    pub n: u64,
    /// the beat now and the one before (s)
    pub last: f64,
    pub interval: f64,
    /// a reader drumming: the times of their last taps
    pub taps: Vec<f64>,
    pub by_hand: bool,
    /// a reader's drumming: how hot (0..1, cooling), and whether they have drummed this race
    pub heat: f64,
    pub hand_race: bool,
}

impl Drum {
    /// The drum's rate (strokes a minute).
    pub fn rate(&self) -> f64 {
        60.0 / self.interval.max(0.2)
    }
    /// The beat nearest `t` (its number and time), counting on from the last.
    pub fn nearest(&self, t: f64) -> (u64, f64) {
        if (t - self.last).abs() <= (self.next - t).abs() {
            (self.n.saturating_sub(1), self.last)
        } else {
            (self.n, self.next)
        }
    }
    /// How steady a reader's hand is: the spread of their last intervals against their mean (0 steady).
    pub fn wobble(&self) -> f64 {
        if !self.by_hand || self.taps.len() < 3 {
            return 0.0;
        }
        let iv: Vec<f64> = self.taps.windows(2).map(|w| w[1] - w[0]).collect();
        let m = iv.iter().sum::<f64>() / iv.len() as f64;
        let var = iv.iter().map(|d| (d - m).powi(2)).sum::<f64>() / iv.len() as f64;
        (var.sqrt() / m.max(0.05)).min(1.0)
    }
}

/// One boat.
#[derive(Clone, Debug, Default)]
pub struct Boat {
    pub x: f64,
    pub v: f64,
    pub benches: [Bench; BENCHES],
    pub drum: Drum,
    pub pulls: Vec<Pull>,
    pub finished: Option<f64>,
    pub wins: u32,
    /// the drummer's stick, for the picture: when it last struck
    pub struck: f64,
    /// how hard the crew pulls now (`SLACK` .. about 1.1; `HOME` for the village's own crew)
    pub spirit: f64,
    /// the last beat's strokes: when it was struck, how many caught and their summed timing
    pub window: (f64, u32, f64),
    /// the finish's flag: when this boat's drummer pulled it
    pub flag: Option<f64>,
}

/// Timing's worth: a stroke `o` seconds off its beat (1 on it; below 0, a check).
pub fn quality(o: f64, checks: bool) -> f32 {
    let a = o.abs();
    let q = if a <= 0.08 {
        1.0
    } else if a <= 0.3 {
        1.0 - 0.5 * (a - 0.08) / 0.22
    } else {
        0.3
    };
    if checks && a > 0.3 {
        -0.5
    } else {
        q as f32
    }
}

/// A stroke's length for the drum's rate (1 at 60 a minute, shorter faster).
pub fn length(rate: f64, on: bool) -> f64 {
    if on {
        (1.0 - 0.012 * (rate - 60.0)).clamp(0.45, 1.15)
    } else {
        1.0
    }
}

/// A small fast random number (xorshift), seeded, for the village paddlers' hands.
#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    pub fn new(s: u64) -> Rng {
        Rng(s.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// about normal, mean 0 and spread 1
    pub fn n(&mut self) -> f64 {
        (self.f() + self.f() + self.f() + self.f() - 2.0) * 1.732
    }
}

/// The race and both boats.
#[derive(Clone, Debug)]
pub struct Race {
    pub boats: [Boat; 2],
    pub phase: Phase,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    pub rng: Rng,
    pub races: u32,
    /// the reader drums this boat by hand (alone); the drummer drums it when they stop
    pub hand: Option<usize>,
    /// each crew's own spread of catches round the beat (s): a village crew's steady hands
    pub spread: [f64; 2],
    /// the line's last gong (its line's start, its number)
    rang: (f64, u8),
}

impl Race {
    pub fn new(seed: u64) -> Race {
        let mut r = Race {
            boats: [Boat::default(), Boat::default()],
            phase: Phase::Line { since: 0.0 },
            on: [true; 3],
            events: Vec::new(),
            rng: Rng::new(seed),
            races: 0,
            hand: None,
            rang: (-1.0, 0),
            spread: [0.028; 2],
        };
        r.to_line(0.0);
        r
    }

    /// Both boats back at the line.
    pub fn to_line(&mut self, t: f64) {
        for (i, b) in self.boats.iter_mut().enumerate() {
            b.x = 0.0;
            b.v = 0.0;
            b.pulls.clear();
            b.finished = None;
            b.flag = None;
            b.window = (-10.0, 0, 0.0);
            b.drum.interval = 60.0 / 88.0;
            // (a reader who drummed lately drums the next race too)
            let last = b.drum.taps.last().copied().unwrap_or(-1e9);
            b.drum.hand_race = t - last < 6.0;
            if b.spirit == 0.0 {
                b.spirit = HOME;
            }
            // (the two drums half a beat apart, so the room hears both; which leads changes each race)
            let lead = (i as u32 + self.races) % 2;
            b.drum.next = t + START_AT + 0.05 + lead as f64 * 0.5 * b.drum.interval;
            b.drum.last = b.drum.next - b.drum.interval;
            b.drum.n = 0;
            b.drum.taps.clear();
            for bench in &mut b.benches {
                bench.due = None;
                bench.off = 0.0;
                bench.caught = -10.0;
                bench.beat_n = -1;
            }
        }
        self.phase = Phase::Line { since: t };
    }

    /// The drummer's rate where the boat is: a quick start, the race's pace, the push to the line.
    fn program(&self, i: usize) -> f64 {
        let b = &self.boats[i];
        let behind = self.boats[1 - i].x - b.x;
        if b.drum.n < 8 {
            88.0
        } else if b.x < 20.0 {
            80.0
        } else if b.x < RACE_M - 25.0 {
            // a drummer whose boat is behind pushes the pace
            if behind > 3.0 {
                78.0
            } else {
                72.0
            }
        } else {
            90.0
        }
    }

    /// A reader's tap on the drum of boat `i` (alone): the crew catches on it.
    pub fn tap(&mut self, i: usize, t: f64) {
        let d = &mut self.boats[i].drum;
        d.by_hand = true;
        d.taps.push(t);
        if d.taps.len() > 5 {
            d.taps.remove(0);
        }
        if d.taps.len() >= 2 {
            let n = d.taps.len();
            d.interval = ((d.taps[n - 1] - d.taps[0]) / (n - 1) as f64).clamp(0.3, 2.0);
        }
        // a steady beat at a crew's pace warms the crew; a wild one barely
        let pace = (50.0..=110.0).contains(&d.rate());
        let steady = (1.0 - 2.5 * d.wobble()).clamp(0.15, 1.0);
        if !d.hand_race {
            // a reader taking the drum starts as warm as the home crew was
            d.heat = d.heat.max(NEUTRAL);
        }
        d.heat = (d.heat + 0.22 * if pace { steady } else { 0.15 }).min(1.0);
        d.hand_race = true;
        if matches!(self.phase, Phase::Race { .. }) {
            self.beat(i, t);
        }
    }

    /// A stroke from a phone: boat `i`, bench `k`, `off` seconds from beat `n` (as the phone heard it), `len`.
    /// One stroke a beat: another on the same beat fights the boat (a check), so pulling wildly never pays.
    #[allow(clippy::too_many_arguments)] // (a stroke is all of these)
    pub fn pull(&mut self, i: usize, k: usize, n: i64, off: f64, len: f64, t: f64) -> f32 {
        let racing = matches!(self.phase, Phase::Race { .. });
        let checks = self.on[0];
        let rate = self.boats[i].drum.rate();
        let Some(b) = self.boats.get_mut(i) else {
            return 0.0;
        };
        let Some(bench) = b.benches.get_mut(k) else {
            return 0.0;
        };
        let again = n >= 0 && n <= bench.beat_n;
        let q = if again {
            if checks {
                -0.5
            } else {
                0.0
            }
        } else {
            quality(off, checks)
        };
        bench.beat_n = bench.beat_n.max(n);
        if racing && !again {
            bench.heat = (bench.heat + 0.25 * (0.35 + 0.65 * q.max(0.0) as f64)).min(1.0);
        }
        if racing && b.window.0 > t - 0.4 {
            b.window.1 += 1;
            b.window.2 += q.max(0.0) as f64;
        }
        bench.caught = t;
        bench.len = len as f32;
        bench.quality = q;
        bench.off = off;
        bench.heard = t;
        bench.awake = true;
        if racing {
            let drive = drive_time(rate);
            let imp = IMPULSE * len.clamp(0.2, 1.0) * length(rate, self.on[2]) * q.max(0.0) as f64;
            let check = if q < 0.0 { IMPULSE * 0.5 } else { 0.0 };
            if b.pulls.len() < 64 {
                b.pulls.push(Pull {
                    at: t,
                    drive,
                    impulse: imp,
                    check,
                });
            }
        }
        q
    }

    /// Boat `i`'s drum strikes now: each village bench sets its catch for this beat.
    fn beat(&mut self, i: usize, t: f64) {
        let hard = self.boats[i].drum.n < 8 || self.boats[i].x > RACE_M - 45.0;
        self.events.push(Event::Drum { boat: i, hard });
        let wob = self.boats[i].drum.wobble();
        let by_hand = self.boats[i].drum.by_hand;
        let follow = self.on[1];
        let b = &mut self.boats[i];
        b.struck = t;
        b.window = (t, 0, 0.0);
        // a slack crew is a ragged one
        let slack = (1.05 - b.spirit).max(0.0) * 0.12;
        let mut ahead = 0.0;
        for k in 0..BENCHES {
            let bench = &mut b.benches[k];
            if bench.human.is_some() {
                // the room's bench: its phone pulls it; idle, the bench behind has no one to follow
                ahead = if bench.awake {
                    bench.off
                } else {
                    self.rng.n() * 0.15
                };
                continue;
            }
            {
                // a steady village hand on a steady drum; less sure the less steady the drum
                let spread = self.spread[i] + 0.35 * wob + slack;
                let mut o = self.rng.n() * spread;
                if follow {
                    o += 0.55 * ahead;
                }
                if by_hand {
                    // they hear a reader's beat, they can't see it coming
                    o = o.abs() + 0.02;
                }
                let o = o.clamp(-0.45, 0.45);
                bench.due = Some(t + o.max(0.0));
                bench.off = o;
            }
            ahead = bench.off;
        }
        b.drum.last = t;
        b.drum.n += 1;
    }

    /// The step: drums, catches, the boats' motion, the line.
    pub fn step(&mut self, t: f64, dt: f64) {
        match self.phase {
            Phase::Line { since } => self.line(t, since),
            Phase::Race { since } => self.racing(t, since),
            Phase::Done { since, .. } => {
                if t - since > DONE_S {
                    self.to_line(t);
                }
            }
        }
        for i in 0..2 {
            self.warmth(i, t, dt);
            self.catches(i, t);
            self.motion(i, t, dt);
        }
        self.finish(t);
    }

    /// The crew's spirit: the home crew's own, or as hot as the room's paddlers (or the reader's drum) are.
    fn warmth(&mut self, i: usize, t: f64, dt: f64) {
        let cool = (-dt / COOL_S).exp();
        let hand = self.hand == Some(i);
        let b = &mut self.boats[i];
        b.drum.heat *= cool;
        let mut seated = 0;
        let mut heat = 0.0;
        for bench in &mut b.benches {
            bench.heat *= cool;
            if bench.human.is_some() {
                bench.awake = t - bench.heard < IDLE_S;
                seated += 1;
                heat += bench.heat;
            }
        }
        let goal = if seated > 0 {
            SLACK + HEAT * heat / seated as f64
        } else if hand && b.drum.hand_race {
            SLACK + HEAT * b.drum.heat
        } else if hand {
            UNDRUMMED
        } else {
            HOME
        };
        b.spirit += (goal - b.spirit) * (1.0 - (-dt / 0.8).exp());
        // a beat's strokes are all in a moment after it: how together they were
        if b.window.0 > 0.0 && t - b.window.0 > 0.4 {
            let (_, n, q) = b.window;
            b.window.0 = -10.0;
            if matches!(self.phase, Phase::Race { .. }) && n > 0 {
                let together = (q / BENCHES as f64).min(1.0) as f32;
                self.events.push(Event::Together { boat: i, together });
            }
        }
    }

    fn line(&mut self, t: f64, since: f64) {
        for (n, at) in [(0u8, 0.6), (1, 1.6), (2, 2.6)] {
            if t - since >= at && t - since - at < 0.5 && !self.gonged(since, n) {
                self.events.push(Event::Gong { n });
                self.rang = (since, n);
            }
        }
        if t - since >= START_AT {
            self.events.push(Event::Gong { n: 3 });
            self.phase = Phase::Race { since: t };
            self.races += 1;
        }
    }

    fn gonged(&self, since: f64, n: u8) -> bool {
        self.rang.0 == since && self.rang.1 >= n
    }

    fn racing(&mut self, t: f64, since: f64) {
        for i in 0..2 {
            let by_hand = self.hand == Some(i) && self.boats[i].drum.by_hand;
            if by_hand {
                // a reader who stops: after a few seconds the drummer takes the drum back
                let last = self.boats[i].drum.taps.last().copied().unwrap_or(-1e9);
                if t - last > 3.0 {
                    self.boats[i].drum.by_hand = false;
                    self.boats[i].drum.next = t + 0.2;
                }
                continue;
            }
            if t >= self.boats[i].drum.next {
                let at = self.boats[i].drum.next;
                self.beat(i, at);
                let iv = 60.0 / self.program(i);
                let d = &mut self.boats[i].drum;
                d.interval = iv;
                d.next = (at + iv).max(t);
            }
        }
        let _ = since;
    }

    fn catches(&mut self, i: usize, t: f64) {
        let racing = matches!(self.phase, Phase::Race { .. });
        let rate = self.boats[i].drum.rate();
        let checks = self.on[0];
        let on2 = self.on[2];
        let b = &mut self.boats[i];
        for k in 0..BENCHES {
            let bench = &mut b.benches[k];
            let Some(due) = bench.due else { continue };
            if t < due {
                continue;
            }
            bench.due = None;
            let q = quality(bench.off, checks);
            bench.caught = due;
            bench.len = length(rate, on2) as f32;
            bench.quality = q;
            if racing && b.window.0 > due - 0.45 {
                b.window.1 += 1;
                b.window.2 += q.max(0.0) as f64;
            }
            if racing && b.pulls.len() < 64 {
                b.pulls.push(Pull {
                    at: due,
                    drive: drive_time(rate),
                    impulse: IMPULSE * b.spirit * length(rate, on2) * q.max(0.0) as f64,
                    check: if q < 0.0 { IMPULSE * 0.5 } else { 0.0 },
                });
            }
            self.events.push(Event::Catch {
                boat: i,
                bench: k,
                quality: q,
                human: false,
            });
        }
    }

    fn motion(&mut self, i: usize, t: f64, dt: f64) {
        let b = &mut self.boats[i];
        let mut f = -DRAG * b.v * b.v.abs();
        for p in &b.pulls {
            let s = t - p.at;
            if s < 0.0 {
                continue;
            }
            if s < p.drive {
                f += p.impulse * std::f64::consts::PI / (2.0 * p.drive)
                    * (std::f64::consts::PI * s / p.drive).sin();
            }
            if s < 0.12 && b.v > 0.3 {
                // the blade caught off the beat: the boat runs past it before it bites
                f -= p.check / 0.12;
            }
        }
        b.pulls.retain(|p| t - p.at < p.drive.max(0.12));
        b.v = (b.v + f / MASS * dt).clamp(0.0, 8.0);
        if b.finished.is_none() || b.v > 0.0 {
            b.x += b.v * dt;
        }
        // after the line, they ease
        if b.finished.is_some() {
            b.v *= (-dt / 3.0).exp();
        }
    }

    fn finish(&mut self, t: f64) {
        let mut first = None;
        for i in 0..2 {
            if self.boats[i].finished.is_none() && self.boats[i].x >= RACE_M {
                let was_first = !self.boats.iter().any(|b| b.finished.is_some());
                self.boats[i].finished = Some(t);
                // its drummer pulls down the standard as the bow passes under it
                self.boats[i].flag = Some(t);
                self.events.push(Event::Finish {
                    boat: i,
                    first: was_first,
                });
                if was_first {
                    first = Some(i);
                }
            }
        }
        if let (Some(w), Phase::Race { .. }) = (first, self.phase) {
            self.boats[w].wins += 1;
            self.phase = Phase::Done {
                since: t,
                winner: w,
            };
        }
    }

    /// The leader's distance and the gap between them (m).
    pub fn lead(&self) -> (f64, f64) {
        let (a, b) = (self.boats[0].x, self.boats[1].x);
        (a.max(b), (a - b).abs())
    }
}

/// How long a stroke's drive lasts at a rate: about half the stroke (Ho et al.: 43 to 55 %).
pub fn drive_time(rate: f64) -> f64 {
    (0.5 * 60.0 / rate.max(30.0)).clamp(0.28, 0.6)
}
