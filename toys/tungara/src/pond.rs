//! The puddle's chorus: five male túngara frogs calling, the females choosing among them, and the
//! fringe-lipped bat listening (SOURCES.md, "The real thing").
//!
//! A call is a whine (its fundamental falling from about 1000 to 450 Hz over about 330 ms) and then up to
//! seven chucks. Each male calls in the silence after a rival's call; in a larger chorus, where silence is
//! scarce, a male often starts just before a rival's chucks, and the loud first 150 ms of his whine hides
//! them. A female prefers calls with chucks she can hear, and the leading call of a close pair, unless its
//! chucks were hidden (Larter and Ryan 2023). The bat hunts by the chucks and by the ripples a call leaves
//! on the water, which go on after the frog falls quiet (Halfwerk et al. 2014).
//!
//! One phone keeps the world (`keeper`: alone, or the lowest seat in the room): it runs the frogs no one
//! plays, the females, the bat and the night, and judges every call it hears. Every phone runs the calls it
//! hears, so the sacs, the ripples and the sound answer at once. Frogs are named by slot; a person's slot
//! is their seat.

use std::collections::VecDeque;

/// Frogs in the puddle.
pub const SLOTS: usize = 5;
/// The whine (s), a chuck's onset to the next (s) and a chuck's length (s).
pub const WHINE: f64 = 0.33;
pub const GAP: f64 = 0.08;
pub const CHUCK: f64 = 0.045;
/// The most chucks a male adds.
pub const MOST_CHUCKS: u8 = 7;
/// How much of a rival's whine is loud enough to hide a chuck (s).
const LOUD: f64 = 0.15;
/// A night's chorus, its thinning at the end, and the rain before the next (s).
pub const NIGHT: f64 = 120.0;
pub const DAWN: f64 = 14.0;
pub const RAIN: f64 = 9.0;
/// A pair in amplexus, while the male whips the foam (s); a taken male's empty place; a new male swimming in.
pub const CLASP: f64 = 7.0;
const GONE: f64 = 5.0;
pub const COMING: f64 = 2.2;
/// A female's swim from the bank to the male she chose (s).
pub const SWIM: f64 = 9.0;
/// The bat's phases (s): circling over the pond, closing on one male, flying off.
pub const CIRCLE: f64 = 4.0;
pub const STALK: f64 = 2.6;
pub const LEAVE: f64 = 2.0;
/// How much calling (chucks, ripples) brings the bat: about half a minute of an even chorus.
const HUNGER: f64 = 140.0;

/// The rules a switch turns off (`Toy::switches`).
pub const RULES: [&str; 3] = [
    "Call in each other's silences",
    "Calls ripple the water",
    "Bats hunt by the calls",
];
pub const SILENCES: usize = 0;
pub const RIPPLES: usize = 1;
pub const BATS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Calling,
    /// in amplexus with a female, whipping the foam nest
    Clasped,
    /// taken by the bat: the place empty
    Gone,
    /// a new male swimming in
    Coming,
}

impl Mode {
    pub fn code(self) -> u8 {
        match self {
            Mode::Calling => 0,
            Mode::Clasped => 1,
            Mode::Gone => 2,
            Mode::Coming => 3,
        }
    }
    pub fn from_code(c: u8) -> Mode {
        match c {
            1 => Mode::Clasped,
            2 => Mode::Gone,
            3 => Mode::Coming,
            _ => Mode::Calling,
        }
    }
}

/// A call sounding now (every phone keeps its own, for the sac, the ripples and the sound).
#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub start: f64,
    pub chucks: u8,
    /// whether its chucks are all known (a friend's arrive when they let go)
    pub done: bool,
}

impl Call {
    /// When it falls silent.
    pub fn end(&self) -> f64 {
        self.start + WHINE + self.chucks as f64 * GAP
    }
}

#[derive(Clone, Debug)]
pub struct Frog {
    pub mode: Mode,
    /// when the mode began (this phone's clock)
    pub since: f64,
    pub nests: u8,
    pub call: Option<Call>,
    /// the keeper's: how much the females want him, the ripples round him, the chucks a bat heard
    pub pull: f64,
    pub ripple: f64,
    pub heard: f64,
    /// a frog no one plays: his own time between calls, his next call planned, quiet while a bat is near
    pub ioi: f64,
    pub plan: Option<(f64, u8)>,
    pub quiet: bool,
    /// when he leaves the chorus at dawn (s into the night)
    pub stops: f64,
}

impl Frog {
    fn new(rng: &mut Rng) -> Frog {
        Frog {
            mode: Mode::Calling,
            since: -10.0,
            nests: 0,
            call: None,
            pull: 0.0,
            ripple: 0.0,
            heard: 0.0,
            ioi: 1.5 + rng.uniform() * 0.8,
            plan: None,
            quiet: false,
            stops: NIGHT - DAWN + rng.uniform() * (DAWN - 2.0),
        }
    }
    pub fn calling(&self) -> bool {
        self.mode == Mode::Calling
    }
}

/// A female: the male she swims to, how far (0 the bank, 1 there) and where on the bank she set off.
#[derive(Clone, Copy, Debug)]
pub struct Female {
    pub to: usize,
    pub p: f64,
    pub o: f64,
    pub think: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Circle,
    Stalk,
    Leave,
}

#[derive(Clone, Copy, Debug)]
pub struct Bat {
    pub phase: Phase,
    pub age: f64,
    pub to: usize,
    pub caught: bool,
}

/// A call the keeper heard: whose, when, and how many chucks (once known).
#[derive(Clone, Copy, Debug)]
struct Heard {
    slot: usize,
    onset: f64,
    chucks: u8,
    done: bool,
    judged: bool,
}

/// What happened, for the sound, the haptics and the friends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a call begins (its chucks when known)
    Call {
        slot: usize,
        chucks: Option<u8>,
    },
    /// one chuck, now
    Chuck {
        slot: usize,
    },
    /// a frog no one plays called: the keeper tells the friends
    Ai {
        slot: usize,
        chucks: u8,
    },
    Clasp {
        slot: usize,
    },
    Nest {
        slot: usize,
    },
    Taken {
        slot: usize,
    },
    Kick {
        slot: usize,
    },
}

pub struct Rng(pub u64);

impl Rng {
    pub fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub struct Pond {
    pub frogs: [Frog; SLOTS],
    pub females: Vec<Female>,
    pub bat: Option<Bat>,
    pub hunger: f64,
    /// seconds into this night (past NIGHT: the dawn and the rain)
    pub clock: f64,
    pub night: u32,
    pub on: [bool; 3],
    /// which slots a person plays (the rest are the keeper's)
    pub people: [bool; SLOTS],
    pub events: Vec<Event>,
    log: VecDeque<Heard>,
    next_female: f64,
    pub rng: Rng,
}

/// The keeper's attention for the calls it judges.
const LOG: usize = 48;

impl Pond {
    pub fn new(seed: u64) -> Pond {
        let mut rng = Rng(seed | 1);
        let frogs = std::array::from_fn(|_| Frog::new(&mut rng));
        let mut people = [false; SLOTS];
        people[0] = true;
        Pond {
            frogs,
            females: Vec::with_capacity(4),
            bat: None,
            hunger: 0.0,
            clock: 0.0,
            night: 0,
            on: [true; 3],
            people,
            events: Vec::with_capacity(32),
            log: VecDeque::with_capacity(LOG),
            next_female: 5.0,
            rng,
        }
    }

    /// Whether the chorus is on (not the dawn or the rain).
    pub fn chorus(&self) -> bool {
        self.clock < NIGHT
    }

    // ---- calls, on every phone

    /// A call begins at `slot` (a finger, a friend's word, or a frog no one plays).
    pub fn begin(&mut self, slot: usize, now: f64, chucks: Option<u8>) -> bool {
        let Some(f) = self.frogs.get_mut(slot) else {
            return false;
        };
        if !f.calling()
            || f.call
                .is_some_and(|c| now < c.end() + 0.05 && now >= c.start)
        {
            return false;
        }
        let c = chucks.unwrap_or(0).min(MOST_CHUCKS);
        f.call = Some(Call {
            start: now,
            chucks: c,
            done: chucks.is_some(),
        });
        self.events.push(Event::Call { slot, chucks });
        if self.log.len() >= LOG {
            self.log.pop_front();
        }
        self.log.push_back(Heard {
            slot,
            onset: now,
            chucks: c,
            done: chucks.is_some(),
            judged: false,
        });
        self.after_onset(slot, now);
        true
    }

    /// A held call adds a chuck now (the finger still down past the whine).
    pub fn chuck(&mut self, slot: usize, now: f64) -> bool {
        let Some(c) = self.frogs.get_mut(slot).and_then(|f| f.call.as_mut()) else {
            return false;
        };
        if c.done || c.chucks >= MOST_CHUCKS || now < c.start + WHINE + c.chucks as f64 * GAP {
            return false;
        }
        c.chucks += 1;
        let (start, n) = (c.start, c.chucks);
        self.events.push(Event::Chuck { slot });
        self.heard_more(slot, start, n, false);
        true
    }

    /// The call at `slot` is finished with `chucks` (a finger let go, or a friend's word that it did).
    pub fn finish(&mut self, slot: usize, chucks: u8) {
        let Some(c) = self.frogs.get_mut(slot).and_then(|f| f.call.as_mut()) else {
            return;
        };
        if c.done {
            return;
        }
        let chucks = chucks.min(MOST_CHUCKS).max(c.chucks);
        c.chucks = chucks;
        c.done = true;
        let start = c.start;
        self.heard_more(slot, start, chucks, true);
    }

    fn heard_more(&mut self, slot: usize, start: f64, chucks: u8, done: bool) {
        if let Some(h) = self
            .log
            .iter_mut()
            .rev()
            .find(|h| h.slot == slot && (h.onset - start).abs() < 1e-9)
        {
            h.chucks = h.chucks.max(chucks);
            h.done |= done;
        }
    }

    /// The chucks a phone still has to play for a friend's finished call: when each is due.
    pub fn chuck_times(&self, slot: usize) -> Option<(f64, u8)> {
        self.frogs
            .get(slot)
            .and_then(|f| f.call)
            .map(|c| (c.start + WHINE, c.chucks))
    }

    // ---- the keeper's world

    /// One step of the world, for the keeper (`keep`) or a phone following one.
    pub fn step(&mut self, now: f64, dt: f64, keep: bool) {
        let dt = dt.clamp(0.0, 0.25);
        self.clock += dt;
        if keep {
            self.night_turns(now);
            self.ai(now);
            self.judge_all(now);
            self.keep_frogs(now, dt);
            self.keep_females(now, dt);
            self.keep_bat(now, dt);
        } else {
            for f in &mut self.females {
                f.p = (f.p + dt / SWIM).min(1.0);
            }
            if let Some(b) = self.bat.as_mut() {
                b.age += dt;
            }
        }
        for f in &mut self.frogs {
            // (a friend gone mid-call never says it ended: after two seconds it has)
            if let Some(c) = f.call.as_mut().filter(|c| !c.done && now > c.start + 2.0) {
                c.done = true;
            }
            if f.call.is_some_and(|c| c.done && now > c.end() + 0.4) {
                f.call = None;
            }
        }
    }

    fn night_turns(&mut self, now: f64) {
        if self.clock >= NIGHT + RAIN {
            self.clock -= NIGHT + RAIN;
            self.night += 1;
            self.next_female = 4.0 + self.rng.uniform() * 3.0;
            self.hunger = 0.0;
            for f in &mut self.frogs {
                f.pull = 0.0;
                f.stops = NIGHT - DAWN + self.rng.uniform() * (DAWN - 2.0);
            }
        }
        if self.clock > NIGHT + RAIN * 0.5 {
            // the rain has washed the night's nests off the puddle's edge (the eggs hatch elsewhere, later)
            for f in &mut self.frogs {
                f.nests = 0;
                if f.mode == Mode::Clasped {
                    f.mode = Mode::Calling;
                    f.since = now;
                }
            }
        }
        if !self.chorus() {
            self.females.clear();
        }
    }

    /// The males how many have called in the last three seconds, not counting `but`.
    fn chorus_size(&self, now: f64, but: usize) -> usize {
        let mut seen = [false; SLOTS];
        for h in self
            .log
            .iter()
            .filter(|h| now - h.onset < 3.0 && h.slot != but)
        {
            seen[h.slot] = true;
        }
        seen.iter().filter(|s| **s).count()
    }

    /// The frogs no one plays: each calls in a rival's silence, or at his own pace when it's quiet.
    fn ai(&mut self, now: f64) {
        for s in 0..SLOTS {
            if self.people[s] || !self.frogs[s].calling() {
                self.frogs[s].plan = None;
                continue;
            }
            if let Some((at, c)) = self.frogs[s].plan {
                if now >= at {
                    self.frogs[s].plan = None;
                    if self.begin(s, now, Some(c)) {
                        self.events.push(Event::Ai { slot: s, chucks: c });
                        let j = 0.85 + self.rng.uniform() * 0.3;
                        self.frogs[s].ioi =
                            (self.frogs[s].ioi * 0.7 + 1.85 * j * 0.3).clamp(1.2, 2.6);
                    }
                }
                continue;
            }
            if self.frogs[s].quiet || self.clock > self.frogs[s].stops || !self.chorus() {
                continue;
            }
            let since = now - self.last_onset(s).unwrap_or(-10.0);
            let loud = self.rival_loud(s, now);
            let slow = since > self.frogs[s].ioi * 1.25;
            let free = !self.on[SILENCES] && since > self.frogs[s].ioi * (0.7 + self.rng.uniform());
            if (slow && !loud) || free {
                let c = self.ai_chucks(s, now);
                self.frogs[s].plan = Some((now + 0.05, c));
            }
        }
    }

    fn last_onset(&self, s: usize) -> Option<f64> {
        self.log.iter().rev().find(|h| h.slot == s).map(|h| h.onset)
    }

    /// Whether a rival's whine is in its loud start (which holds a male back, Larter and Ryan 2023).
    fn rival_loud(&self, s: usize, now: f64) -> bool {
        self.log
            .iter()
            .any(|h| h.slot != s && now - h.onset >= 0.0 && now - h.onset < 0.225)
    }

    /// A rival just began: frogs no one plays answer in the silence after his call, or, in a big chorus,
    /// just before his chucks.
    fn after_onset(&mut self, by: usize, now: f64) {
        let rival_end = self.frogs[by]
            .call
            .map(|c| c.start + WHINE + c.chucks.max(1) as f64 * GAP)
            .unwrap_or(now + WHINE);
        for s in 0..SLOTS {
            if s == by || self.people[s] || !self.frogs[s].calling() || self.frogs[s].quiet {
                continue;
            }
            if self.clock > self.frogs[s].stops || !self.chorus() || !self.on[SILENCES] {
                continue;
            }
            let since = now - self.last_onset(s).unwrap_or(-10.0);
            if since < self.frogs[s].ioi * 0.45 {
                continue;
            }
            let big = self.chorus_size(now, s) >= 3;
            let u = self.rng.uniform();
            let at = if big && u < 0.3 {
                now + 0.25 + self.rng.uniform() * 0.06
            } else if u < 0.75 {
                rival_end + 0.06 + self.rng.uniform() * 0.08
            } else {
                continue;
            };
            let c = self.ai_chucks(s, now);
            let keep = self.frogs[s].plan.is_none_or(|(t, _)| at < t);
            if keep {
                self.frogs[s].plan = Some((at, c));
            }
        }
    }

    /// How many chucks a frog no one plays adds: alone mostly none, in company one to three, two most.
    fn ai_chucks(&mut self, s: usize, now: f64) -> u8 {
        let n = self.chorus_size(now, s);
        let u = self.rng.uniform();
        match n {
            0 => u8::from(u > 0.75),
            1 => 1 + u8::from(u > 0.6),
            _ => {
                if u < 0.2 {
                    1
                } else if u < 0.8 {
                    2
                } else {
                    3
                }
            }
        }
    }

    /// Every call heard and finished is judged once: how much it draws the females, how loud its
    /// chucks were to a bat, the ripples it left.
    fn judge_all(&mut self, now: f64) {
        for i in 0..self.log.len() {
            let h = self.log[i];
            let over = h.onset + WHINE + h.chucks as f64 * GAP + LOUD;
            if h.judged || !(h.done && now > over || now > h.onset + 2.5) {
                continue;
            }
            self.log[i].judged = true;
            let a = self.worth(&h);
            let f = &mut self.frogs[h.slot];
            f.pull += a;
            f.heard += h.chucks as f64;
            self.hunger += h.chucks as f64;
            if self.on[RIPPLES] {
                f.ripple += 1.0 + 0.5 * h.chucks as f64;
                self.hunger += 0.5;
            }
        }
    }

    /// What one call is worth to a female: the whine, then the chucks she could hear; the leading call
    /// of a close pair a little more, unless its chucks were hidden.
    fn worth(&self, h: &Heard) -> f64 {
        let mut clear = 0u8;
        for i in 0..h.chucks {
            let t = h.onset + WHINE + i as f64 * GAP;
            let hidden = self
                .log
                .iter()
                .any(|o| o.slot != h.slot && t >= o.onset && t < o.onset + LOUD);
            clear += u8::from(!hidden);
        }
        let mut a = 1.0;
        if clear > 0 {
            a += 1.2 + 0.25 * (clear - 1) as f64;
        }
        let near = self
            .log
            .iter()
            .filter(|o| o.slot != h.slot && (o.onset - h.onset).abs() < 0.45)
            .min_by(|x, y| {
                let (dx, dy) = ((x.onset - h.onset).abs(), (y.onset - h.onset).abs());
                dx.total_cmp(&dy)
            });
        if let Some(o) = near {
            if clear == h.chucks {
                a += if h.onset < o.onset { 0.3 } else { -0.3 };
            }
        }
        a.max(0.2)
    }

    fn keep_frogs(&mut self, now: f64, dt: f64) {
        for s in 0..SLOTS {
            let f = &mut self.frogs[s];
            f.pull *= (-dt / 3.5).exp();
            f.ripple *= (-dt / 1.6).exp();
            f.heard *= (-dt / 3.0).exp();
            let age = now - f.since;
            match f.mode {
                Mode::Clasped if age > CLASP => {
                    f.mode = Mode::Calling;
                    f.since = now;
                    f.nests = f.nests.saturating_add(1).min(9);
                    self.events.push(Event::Nest { slot: s });
                }
                Mode::Gone if age > GONE => {
                    f.mode = Mode::Coming;
                    f.since = now;
                }
                Mode::Coming if age > COMING => {
                    f.mode = Mode::Calling;
                    f.since = now;
                }
                _ => {}
            }
        }
        self.hunger *= (-dt / 40.0).exp();
    }

    /// A female's choice now: the male calling who draws her most, if any does.
    fn choose(&mut self) -> Option<usize> {
        let mut best = None;
        let mut most = 0.08;
        for (s, f) in self.frogs.iter().enumerate() {
            let w = f.pull * (0.8 + 0.4 * self.rng.uniform());
            if f.calling() && w > most {
                most = w;
                best = Some(s);
            }
        }
        best
    }

    fn keep_females(&mut self, now: f64, dt: f64) {
        if self.chorus() && self.clock > self.next_female && self.clock < NIGHT - DAWN {
            self.next_female = self.clock + 10.0 + self.rng.uniform() * 5.0;
            if self.females.len() < 3 {
                let o = self.rng.uniform();
                self.females.push(Female {
                    to: usize::MAX,
                    p: 0.0,
                    o,
                    think: now,
                });
            }
        }
        let mut i = 0;
        while i < self.females.len() {
            let mut q = self.females[i];
            if now >= q.think {
                q.think = now + 1.5;
                self.rethink(&mut q);
            }
            if q.to < SLOTS {
                q.p = (q.p + dt / SWIM).min(1.0);
            }
            if q.p >= 1.0 && q.to < SLOTS {
                if self.frogs[q.to].calling() {
                    let f = &mut self.frogs[q.to];
                    f.mode = Mode::Clasped;
                    f.since = now;
                    f.call = None;
                    self.events.push(Event::Clasp { slot: q.to });
                    self.females.swap_remove(i);
                    continue;
                }
                q.p = 0.55;
                q.to = usize::MAX;
            }
            self.females[i] = q;
            i += 1;
        }
    }

    /// She keeps to her male unless another draws her far more, or he's gone.
    fn rethink(&mut self, q: &mut Female) {
        let Some(best) = self.choose() else {
            return;
        };
        let cur = self.frogs.get(q.to).filter(|f| f.calling()).map(|f| f.pull);
        match cur {
            None => q.to = best,
            Some(c) if q.p < 0.75 && self.frogs[best].pull > c * 1.5 + 0.3 => q.to = best,
            _ => {}
        }
    }

    fn keep_bat(&mut self, now: f64, dt: f64) {
        if !self.on[BATS] || !self.chorus() {
            if let Some(b) = self.bat.as_mut().filter(|b| b.phase != Phase::Leave) {
                b.phase = Phase::Leave;
                b.age = 0.0;
            }
        }
        let Some(mut b) = self.bat else {
            if self.on[BATS] && self.chorus() && self.clock > 14.0 && self.hunger > HUNGER {
                self.bat = Some(Bat {
                    phase: Phase::Circle,
                    age: 0.0,
                    to: 0,
                    caught: false,
                });
                for f in &mut self.frogs {
                    f.quiet = self.rng.uniform() < 0.85;
                }
            }
            return;
        };
        b.age += dt;
        match b.phase {
            Phase::Circle if b.age > CIRCLE => {
                b.phase = Phase::Stalk;
                b.age = 0.0;
                b.to = self.prey().unwrap_or(0);
            }
            Phase::Stalk if b.age > STALK => {
                b.phase = Phase::Leave;
                b.age = 0.0;
                let f = &self.frogs[b.to];
                let called = self.last_onset(b.to).is_some_and(|t| now - t < 0.9);
                if f.calling() && (called || f.ripple > 0.7) {
                    b.caught = true;
                    let f = &mut self.frogs[b.to];
                    f.mode = Mode::Gone;
                    f.since = now;
                    f.call = None;
                    f.nests = f.nests.min(9);
                    self.events.push(Event::Taken { slot: b.to });
                }
            }
            Phase::Leave if b.age > LEAVE => {
                self.bat = None;
                self.hunger = 0.0;
                for f in &mut self.frogs {
                    f.quiet = false;
                }
                return;
            }
            _ => {}
        }
        self.bat = Some(b);
    }

    /// The male the bat goes for: the loudest chucks and ripples about him now.
    fn prey(&self) -> Option<usize> {
        let mut best = None;
        let mut most = -1.0;
        for (s, f) in self.frogs.iter().enumerate() {
            let w = f.heard + if self.on[RIPPLES] { f.ripple } else { 0.0 };
            if f.calling() && w > most {
                most = w;
                best = Some(s);
            }
        }
        best
    }

    /// A tap on a pair in amplexus: the male kicks the foam, and the nest comes sooner.
    pub fn kick(&mut self, slot: usize, now: f64) -> bool {
        let Some(f) = self.frogs.get_mut(slot).filter(|f| f.mode == Mode::Clasped) else {
            return false;
        };
        f.since = (f.since - 0.25).max(now - CLASP);
        self.events.push(Event::Kick { slot });
        true
    }

    /// Two slots trade frogs (a phone's seat moved: its frog keeps its nests).
    pub fn swap(&mut self, a: usize, b: usize) {
        if a == b || a >= SLOTS || b >= SLOTS {
            return;
        }
        self.frogs.swap(a, b);
        let map = |s: usize| {
            if s == a {
                b
            } else if s == b {
                a
            } else {
                s
            }
        };
        for q in &mut self.females {
            q.to = if q.to < SLOTS { map(q.to) } else { q.to };
        }
        if let Some(bt) = self.bat.as_mut() {
            bt.to = map(bt.to);
        }
        for h in &mut self.log {
            h.slot = map(h.slot);
        }
    }

    /// A friend's frog slips under as they go: the slot is empty a while, then a male swims in.
    pub fn leave(&mut self, slot: usize, now: f64) {
        if let Some(f) = self.frogs.get_mut(slot) {
            if f.mode != Mode::Gone {
                f.mode = Mode::Gone;
                f.since = now;
                f.call = None;
            }
        }
    }

    /// A new male swims in to a slot (a friend came: theirs).
    pub fn newcomer(&mut self, slot: usize, now: f64) {
        if let Some(f) = self.frogs.get_mut(slot) {
            f.mode = Mode::Coming;
            f.since = now;
            f.call = None;
            f.nests = 0;
            f.pull = 0.0;
        }
    }
}

#[cfg(test)]
#[path = "pond_tests.rs"]
mod tests;
