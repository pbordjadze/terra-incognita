//! The contest between two red deer stags in the rut, as the stags on Rùm escalate one (Clutton-Brock and
//! Albon 1979; Reby et al. 2005, `SOURCES.md`): first they roar at each other, and the one that can keep
//! roaring faster is believed and the other gives way; if neither can outroar the other they walk side by
//! side, sizing each other up; then they turn in, lock antlers and push, and the one pushed back turns and
//! runs. A stag that roars hard has less left to push with: roaring is honest because it costs.
//!
//! World units are metres on the glen floor: `u` along the line between the two players (+ toward stag 1's
//! player, at the top of an upright phone), `v` across it (+ to stag 0's player's right). Stag 0 faces +u.
//! Nothing here draws or sounds: `Duel::events` says what happened for the sound and the haptics.

/// The rules a switch can turn off.
pub const RULES: [&str; 3] = [
    "Roaring wears a stag out",
    "The faster roarer wins the bluff",
    "They walk side by side",
];
pub const TIRES: usize = 0;
pub const BLUFF: usize = 1;
pub const WALK: usize = 2;

/// How long one roar lasts (s). A tap before it is nearly over cuts it off: the stag chokes on it.
pub const ROAR_LEN: f64 = 0.6;
/// A tap this close to a roar's end (s) is the next roar, as soon as this one ends, not a choke.
pub const GRACE: f64 = 0.12;
/// A second tap this soon after a roar began (s) is the same tap, not a choke.
pub const BOUNCE: f64 = 0.15;
/// How long a stag takes to fill its lungs again after a roar (s): a roar begun sooner is weaker.
pub const BREATH_IN: f64 = 0.4;
/// Where each stag stands to roar (m from the middle).
pub const ROAR_AT: f64 = 3.7;
/// Between the two shoulders when locked: antler tip to antler tip meets at the lock (m from each body's middle).
pub const REACH: f64 = 1.45;
/// How far back a stag can be pushed before it breaks and runs (m).
pub const BREAK: f64 = 1.6;
/// How far one full heave moves the lock (m).
pub const HEAVE: f64 = 0.3;
/// How long a stag needs between heaves to put its whole weight into the next (s), and the least: a heave
/// sooner than `SLIP` after the last loses its footing and gives ground instead.
pub const HEAVE_IN: f64 = 0.55;
pub const SLIP: f64 = 0.2;
/// How fast a lead in the lock grows by itself (per second), as the one pushed back loses its footing.
pub const RUNAWAY: f64 = 0.3;
/// The longest the roaring lasts before they walk (s), the walk, the longest shove.
pub const ROAR_MAX: f64 = 6.5;
pub const WALK_LEN: f64 = 3.4;
pub const LOCK_MAX: f64 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Standing at their places, waiting for the count-in to end.
    Wait,
    Roar,
    Walk,
    Lock,
    /// One gave way and is running off; `loser` is it (None: they parted, neither gave way).
    Run {
        loser: Option<usize>,
    },
}

/// What happened, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// Stag `i` roars, this hard (0..1).
    Roar { i: usize, strength: f64 },
    /// The antlers met.
    Clash { hard: f64 },
    /// Stag `i` tapped again before its roar was out and choked on it.
    Choke { i: usize },
    /// A heave in the lock (stag, how hard).
    Shove { i: usize, hard: f64 },
    /// A heave too soon after the last: stag `i`'s hooves slip and it gives ground.
    Slip { i: usize },
    /// The contest was decided (the loser turns).
    Broke { loser: Option<usize> },
    /// A hoof on the ground (stag, how hard): a step of the walk, the gallop.
    Step { i: usize, hard: f64 },
}

/// One puff of breath on the cold air.
#[derive(Clone, Copy, Debug, Default)]
pub struct Puff {
    pub at: [f64; 2],
    pub vel: [f64; 2],
    pub age: f64,
    pub size: f64,
}

pub const PUFFS: usize = 10;

/// A clod of turf flung back from a hoof as a stag digs in to push.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chip {
    pub at: [f64; 2],
    pub vel: [f64; 2],
    /// height above the ground (m) and its speed up
    pub h: f64,
    pub vh: f64,
    pub age: f64,
    pub live: bool,
}

pub const CHIPS: usize = 40;

#[derive(Clone, Copy, Debug)]
pub struct Stag {
    /// The body's middle (v, u), m.
    pub at: [f64; 2],
    /// Which way the body points, radians from +u toward +v.
    pub heading: f64,
    /// 0..1: what it has left.
    pub stamina: f64,
    /// Seconds since its roar began (None: not roaring).
    pub roaring: Option<f64>,
    /// How hard the roar being roared is.
    pub strength: f64,
    /// The roars heard lately (each by its strength, fading in a few seconds): the rate the rival hears.
    pub heard: f64,
    /// The legs' phase (cycles), and how fast it is walking (m/s) for the drawing.
    pub gait: f64,
    pub speed: f64,
    /// How hard it is heaving in the lock now (0..1, falling away after each heave).
    pub push: f64,
    /// Its lungs, 0..1: a roar takes all of them, and they fill again in `BREATH_IN`.
    pub breath: f64,
    /// Seconds since its last heave in the lock.
    pub heave_t: f64,
    /// Seconds since it choked or slipped (the drawing's stumble), large when it hasn't.
    pub stumble: f64,
    pub puffs: [Puff; PUFFS],
    next_puff: usize,
    /// The self-played stag's clock to its next roar or heave.
    pub wait: f64,
    /// A tap at the very end of a roar: the next roar, as soon as this one ends.
    pub queued: bool,
}

impl Stag {
    fn new(i: usize) -> Stag {
        let d = dir(i);
        Stag {
            at: [0.0, -d * ROAR_AT],
            heading: if i == 0 { 0.0 } else { std::f64::consts::PI },
            stamina: 1.0,
            roaring: None,
            strength: 0.0,
            heard: 0.0,
            gait: 0.0,
            speed: 0.0,
            push: 0.0,
            breath: 1.0,
            heave_t: 10.0,
            stumble: 10.0,
            puffs: [Puff::default(); PUFFS],
            next_puff: 0,
            wait: 0.4 + 0.25 * i as f64,
            queued: false,
        }
    }

    /// Where its mouth is (v, u).
    pub fn mouth(&self) -> [f64; 2] {
        let lift = self.lift();
        let reach = 1.25 + 0.25 * lift;
        [
            self.at[0] + self.heading.sin() * reach,
            self.at[1] + self.heading.cos() * reach,
        ]
    }

    /// How far its head is raised in a roar, 0..1.
    pub fn lift(&self) -> f64 {
        match self.roaring {
            Some(a) => {
                let up = (a / 0.12).min(1.0);
                let down = ((ROAR_LEN - a) / 0.18).clamp(0.0, 1.0);
                up.min(down)
            }
            None => 0.0,
        }
    }

    fn puff(&mut self, size: f64, rng: &mut Rng) {
        let m = self.mouth();
        let (s, c) = self.heading.sin_cos();
        let k = self.next_puff % PUFFS;
        self.next_puff = (self.next_puff + 1) % PUFFS;
        self.puffs[k] = Puff {
            at: m,
            vel: [s * 1.6 + rng.signed() * 0.3, c * 1.6 + rng.signed() * 0.3],
            age: 0.0,
            size,
        };
    }
}

/// +1 for stag 0 (it faces +u), -1 for stag 1.
pub fn dir(i: usize) -> f64 {
    if i == 0 {
        1.0
    } else {
        -1.0
    }
}

/// A small, fixed random stream (the same contest from the same seed).
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

pub struct Duel {
    pub stags: [Stag; 2],
    pub phase: Phase,
    /// Seconds into the phase.
    pub phase_t: f64,
    /// Who is winning the bluff, -1..1 (+: stag 0).
    pub bluff: f64,
    /// Where the antlers are locked, along u (m; + toward stag 1's player).
    pub lock: f64,
    /// Whether each stag plays itself (no one's finger has landed in its half).
    pub own: [bool; 2],
    /// Whether a self-played stag plays only half-heartedly (the toy's side in a match, so one person
    /// alone can beat it), rather than as well as it can (the two of them alone, before anyone plays).
    pub weak: [bool; 2],
    pub on: [bool; 3],
    pub events: Vec<Ev>,
    /// Turf flung from the hooves in the lock.
    pub chips: [Chip; CHIPS],
    next_chip: usize,
    /// How far the lock has gone each way this round (m, − and +): the hooves' furrows.
    pub dug: [f64; 2],
    /// The match's winner, once it is won: it roars its biggest.
    pub crown: Option<usize>,
    rng: Rng,
    /// Seconds since the last step was heard, each stag.
    step_t: [f64; 2],
}

impl Duel {
    pub fn new(seed: u64) -> Duel {
        Duel {
            stags: [Stag::new(0), Stag::new(1)],
            phase: Phase::Wait,
            phase_t: 0.0,
            bluff: 0.0,
            lock: 0.0,
            own: [true, true],
            weak: [false, false],
            on: [true; 3],
            events: Vec::with_capacity(16),
            chips: [Chip::default(); CHIPS],
            next_chip: 0,
            dug: [0.0; 2],
            crown: None,
            rng: Rng::new(seed),
            step_t: [0.0; 2],
        }
    }

    /// Both stags back at their places, fresh, waiting (a new round's count-in).
    pub fn reset(&mut self) {
        let was = self.stags;
        self.stags = [Stag::new(0), Stag::new(1)];
        for (s, w) in self.stags.iter_mut().zip(was.iter()) {
            // the puffs still drifting, and where each stands: they walk back to their places
            s.puffs = w.puffs;
            if w.at[0].is_finite() && w.at[1].is_finite() && w.heading.is_finite() {
                s.at = [w.at[0].clamp(-30.0, 30.0), w.at[1].clamp(-30.0, 30.0)];
                s.heading = w.heading;
            }
        }
        self.dug = [0.0; 2];
        self.crown = None;
        self.phase = Phase::Wait;
        self.phase_t = 0.0;
        self.bluff = 0.0;
        self.lock = 0.0;
    }

    /// The round is on: they start roaring.
    pub fn begin(&mut self) {
        for i in 0..2 {
            self.stags[i].wait = 0.3 + self.rng.unit() * 0.6;
        }
        self.set(Phase::Roar);
    }

    fn set(&mut self, p: Phase) {
        self.phase = p;
        self.phase_t = 0.0;
    }

    /// How the contest came out, once it has (the winner; None while it goes on or when neither gave way).
    pub fn result(&self) -> Option<Option<usize>> {
        match self.phase {
            Phase::Run { loser } => Some(loser.map(|l| 1 - l)),
            _ => None,
        }
    }

    /// Stag `i`'s player tapped: a roar, or in the lock a heave.
    pub fn tap(&mut self, i: usize) {
        let i = i.min(1);
        match self.phase {
            Phase::Lock => self.heave(i),
            Phase::Run { .. } => {}
            _ => self.roar(i),
        }
    }

    /// A heave in the lock: the antlers give toward the rival at once, by how much weight the stag had
    /// gathered since its last (a heave a beat after the last is a whole one, a hammered one is nothing)
    /// and what it has left; turf flies back from its hind hooves as it digs in. One too soon slips.
    fn heave(&mut self, i: usize) {
        if self.phase != Phase::Lock || self.phase_t < 0.45 {
            return;
        }
        let tires = self.on[TIRES];
        let s = &mut self.stags[i];
        let gap = s.heave_t;
        s.heave_t = 0.0;
        if gap < SLIP {
            s.stumble = 0.0;
            if tires {
                s.stamina = (s.stamina - 0.01).max(0.0);
            }
            self.lock = (self.lock - dir(i) * 0.05).clamp(-BREAK, BREAK);
            self.events.push(Ev::Slip { i });
            return;
        }
        let k = (gap / HEAVE_IN).min(1.0);
        let k = k * k;
        let heart = if tires { 0.35 + 0.65 * s.stamina } else { 1.0 };
        // a heave late in a long lock is a desperate one: it moves more
        let f = k * heart * (1.0 + self.phase_t / 6.0);
        s.push = s.push.max(f.min(1.0));
        if tires {
            s.stamina = (s.stamina - 0.04 * k).max(0.0);
        }
        self.lock = (self.lock + dir(i) * HEAVE * f).clamp(-BREAK, BREAK);
        self.dug = [self.dug[0].min(self.lock), self.dug[1].max(self.lock)];
        self.events.push(Ev::Shove { i, hard: f });
        self.fling(i, 2 + (f * 5.0) as usize);
    }

    /// `n` clods of turf from stag `i`'s hind hooves, flung back.
    fn fling(&mut self, i: usize, n: usize) {
        let s = &self.stags[i];
        let (fs, fc) = s.heading.sin_cos();
        for _ in 0..n.min(8) {
            let side = self.rng.signed() * 0.18;
            let at = [
                s.at[0] - fs * 0.6 + fc * side,
                s.at[1] - fc * 0.6 - fs * side,
            ];
            let back = 1.6 + self.rng.unit() * 1.8;
            let k = self.next_chip % CHIPS;
            self.next_chip = (self.next_chip + 1) % CHIPS;
            self.chips[k] = Chip {
                at,
                vel: [
                    -fs * back + self.rng.signed() * 0.8,
                    -fc * back + self.rng.signed() * 0.8,
                ],
                h: 0.05,
                vh: 1.5 + self.rng.unit() * 1.5,
                age: 0.0,
                live: true,
            };
        }
    }

    fn fly(&mut self, dt: f64) {
        for c in &mut self.chips {
            if !c.live {
                continue;
            }
            c.age += dt;
            c.vh -= 9.8 * dt;
            c.h += c.vh * dt;
            if c.h <= 0.0 {
                // it lands and lies a moment
                c.h = 0.0;
                c.vh = 0.0;
                c.vel = [0.0; 2];
            }
            c.at = [c.at[0] + c.vel[0] * dt, c.at[1] + c.vel[1] * dt];
            if c.age > 1.6 {
                c.live = false;
            }
        }
    }

    /// A roar, if its lungs are full enough; a tap while it is still roaring cuts the roar off (it chokes
    /// and has no breath left), unless the roar is nearly out, when it is the next roar.
    pub fn roar(&mut self, i: usize) {
        let tires = self.on[TIRES];
        let s = &mut self.stags[i];
        if let Some(a) = s.roaring {
            if a < BOUNCE {
                // the same tap landing twice: still the one roar
                return;
            }
            if a >= ROAR_LEN - GRACE {
                s.queued = true;
                return;
            }
            s.roaring = None;
            s.breath = 0.0;
            s.stumble = 0.0;
            s.queued = false;
            if tires {
                s.stamina = (s.stamina - 0.02).max(0.0);
            }
            self.events.push(Ev::Choke { i });
            return;
        }
        s.queued = false;
        if tires && s.stamina < 0.04 {
            return;
        }
        let heart = if tires { 0.4 + 0.6 * s.stamina } else { 1.0 };
        let strength = s.breath * heart;
        s.breath = 0.0;
        s.roaring = Some(0.0);
        s.strength = strength;
        if tires {
            s.stamina = (s.stamina - 0.045).max(0.0);
        }
        s.puff(0.5 + 1.2 * strength, &mut self.rng);
        self.events.push(Ev::Roar { i, strength });
    }

    pub fn run(&mut self, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.phase_t += dt;
        for i in 0..2 {
            self.self_play(i, dt);
            self.breathe(i, dt);
            let s = &self.stags[i];
            if s.queued && s.roaring.is_none() && s.breath >= 1.0 {
                if matches!(self.phase, Phase::Roar | Phase::Walk | Phase::Wait) {
                    self.roar(i);
                } else {
                    self.stags[i].queued = false;
                }
            }
        }
        match self.phase {
            Phase::Wait => self.stand(dt),
            Phase::Roar => self.roaring(dt),
            Phase::Walk => self.walking(dt),
            Phase::Lock => self.locked(dt),
            Phase::Run { loser } => self.running(loser, dt),
        }
        for i in 0..2 {
            self.feet(i, dt);
        }
        self.fly(dt);
    }

    /// A stag no finger plays: it roars as soon as its lungs are full, or nearly, and heaves in the lock a
    /// beat after each heave; weak (the toy's side in a match), it waits longer between and wanders.
    fn self_play(&mut self, i: usize, dt: f64) {
        if !self.own[i] {
            return;
        }
        let phase = self.phase;
        let weak = self.weak[i];
        let r = self.rng.unit();
        let s = &mut self.stags[i];
        let ready = match phase {
            Phase::Roar | Phase::Walk => s.roaring.is_none() && s.breath >= 1.0,
            Phase::Lock => s.heave_t >= HEAVE_IN * 0.8,
            _ => false,
        };
        if !ready {
            return;
        }
        s.wait -= dt;
        if s.wait > 0.0 {
            return;
        }
        // its next wait once lungs or weight are back: it saves itself a little as it tires
        let tired = 1.0 - s.stamina;
        s.wait = match (phase, weak) {
            (Phase::Lock, false) => 0.05 + r * 0.25,
            (Phase::Lock, true) => 0.9 + r * 1.8,
            (_, false) => 0.05 + r * 0.35 + tired * 0.3,
            (_, true) => 1.2 + r * 1.8 + tired * 0.5,
        };
        if phase == Phase::Walk {
            s.wait += 0.9;
        }
        if phase == Phase::Lock {
            self.heave(i);
        } else {
            self.roar(i);
        }
    }

    fn breathe(&mut self, i: usize, dt: f64) {
        let tires = self.on[TIRES];
        let bluffing = self.phase == Phase::Roar;
        let s = &mut self.stags[i];
        if let Some(a) = s.roaring {
            let a = a + dt;
            if a >= ROAR_LEN {
                // a whole roar, heard by the rival
                s.roaring = None;
                if bluffing {
                    s.heard += s.strength;
                }
            } else {
                s.roaring = Some(a);
            }
        } else {
            s.breath = (s.breath + dt / BREATH_IN).min(1.0);
        }
        s.heard *= (-dt / 2.6).exp();
        s.heave_t = (s.heave_t + dt).min(10.0);
        s.stumble = (s.stumble + dt).min(10.0);
        s.push *= (-dt * 3.0).exp();
        if tires {
            if s.roaring.is_none() && self.phase != Phase::Lock {
                s.stamina = (s.stamina + 0.035 * dt).min(1.0);
            }
        } else {
            s.stamina = 1.0;
        }
        for p in &mut s.puffs {
            if p.size > 0.0 {
                p.age += dt;
                let drag = (-dt * 1.6).exp();
                p.vel = [p.vel[0] * drag + 0.25 * dt, p.vel[1] * drag];
                p.at = [p.at[0] + p.vel[0] * dt, p.at[1] + p.vel[1] * dt];
                if p.age > 2.4 {
                    p.size = 0.0;
                }
            }
        }
    }

    /// Hooves on the ground as the legs come round.
    fn feet(&mut self, i: usize, dt: f64) {
        let s = &mut self.stags[i];
        let was = s.gait;
        // a walk's stride is a metre, a gallop's well over two
        let stride = if s.speed > 2.6 { 2.4 } else { 1.1 };
        s.gait += s.speed * dt / stride;
        self.step_t[i] += dt;
        if s.speed > 0.2 && (was * 2.0).floor() != (s.gait * 2.0).floor() {
            let hard = (s.speed / 6.0).clamp(0.15, 1.0);
            self.events.push(Ev::Step { i, hard });
            self.step_t[i] = 0.0;
        }
    }

    /// Ease stag `i` toward a place and heading, at most `speed` m/s.
    fn go(&mut self, i: usize, to: [f64; 2], heading: f64, speed: f64, dt: f64) {
        let s = &mut self.stags[i];
        let d = [to[0] - s.at[0], to[1] - s.at[1]];
        let n = d[0].hypot(d[1]);
        let step = (speed * dt).min(n);
        if n > 1e-6 {
            s.at[0] += d[0] / n * step;
            s.at[1] += d[1] / n * step;
        }
        s.speed = if dt > 0.0 { step / dt } else { 0.0 };
        let mut dh = heading - s.heading;
        dh = (dh + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        s.heading += dh * (1.0 - (-dt * 6.0).exp());
    }

    fn stand(&mut self, dt: f64) {
        for i in 0..2 {
            let to = [0.0, -dir(i) * ROAR_AT];
            let s = &self.stags[i];
            let far = (to[0] - s.at[0]).hypot(to[1] - s.at[1]);
            // walking back to its stand, facing where it goes, then turning to face the rival
            let h = if far > 0.4 {
                (to[0] - s.at[0]).atan2(to[1] - s.at[1])
            } else if i == 0 {
                0.0
            } else {
                std::f64::consts::PI
            };
            self.go(i, to, h, 1.4 + far * 0.5, dt);
        }
    }

    fn roaring(&mut self, dt: f64) {
        let (h0, h1) = (self.stags[0].heard, self.stags[1].heard);
        if self.on[BLUFF] {
            self.bluff = (self.bluff + (h0 - h1) * 0.42 * dt).clamp(-1.0, 1.0);
        } else {
            self.bluff *= (-dt * 2.0).exp();
        }
        // the one being outroared gives ground, the other steps up
        for i in 0..2 {
            let ahead = self.bluff * dir(i);
            let at = [0.0, -dir(i) * (ROAR_AT - 0.9 * ahead)];
            let h = if i == 0 { 0.0 } else { std::f64::consts::PI };
            self.go(i, at, h, 1.2, dt);
        }
        let without = !self.on[BLUFF] && self.phase_t > 2.2;
        if self.bluff.abs() >= 1.0 {
            let loser = usize::from(self.bluff > 0.0);
            self.broke(Some(loser));
        } else if self.phase_t > ROAR_MAX || without {
            if self.on[WALK] {
                self.set(Phase::Walk);
            } else {
                self.lock_in();
            }
        }
    }

    fn walking(&mut self, dt: f64) {
        let t = self.phase_t / WALK_LEN;
        // side by side, a few metres apart, the same way, then each turns in to face the other
        for i in 0..2 {
            let side = -dir(i) * 1.5;
            let (to, h, speed) = if t < 0.18 {
                ([-1.5, side], std::f64::consts::FRAC_PI_2, 2.4)
            } else if t < 0.82 {
                let v = -1.5 + 2.0 * (t - 0.18) / 0.64;
                ([v + 0.3, side], std::f64::consts::FRAC_PI_2, 1.1)
            } else {
                let h = if i == 0 { 0.0 } else { std::f64::consts::PI };
                ([0.4, side * 1.2], h, 1.0)
            };
            self.go(i, to, h, speed, dt);
        }
        if t >= 1.0 {
            self.lock_in();
        }
    }

    /// They turn in and lock antlers; the one that was winning the bluff comes in with the lock a little
    /// its way.
    fn lock_in(&mut self) {
        self.set(Phase::Lock);
        self.lock = (self.bluff * 0.5).clamp(-0.5, 0.5);
        self.dug = [self.lock.min(0.0), self.lock.max(0.0)];
        for s in &mut self.stags {
            s.heave_t = HEAVE_IN;
        }
    }

    fn locked(&mut self, dt: f64) {
        let tires = self.on[TIRES];
        for s in &mut self.stags {
            if tires {
                // holding the lock at all wears a stag down
                s.stamina = (s.stamina - 0.012 * dt).max(0.0);
            }
        }
        let closing = (self.phase_t / 0.45).min(1.0);
        if closing >= 1.0 {
            // the ground underfoot gives here and there: the lock sways a little of itself
            self.lock += self.rng.signed() * 0.14 * dt.sqrt();
            // a stag pushed back loses its footing more the further it goes: a lead runs away
            // and the longer they are locked, the more spent and the faster it goes
            let run = RUNAWAY * (1.0 + self.phase_t / 3.0);
            self.lock = (self.lock * (1.0 + run * dt)).clamp(-BREAK, BREAK);
        }
        if self.phase_t >= 0.45 && self.phase_t - dt < 0.45 {
            self.events.push(Ev::Clash { hard: 1.0 });
        }
        for i in 0..2 {
            // each heave thrusts the body forward a moment
            let lunge = 0.25 * self.stags[i].push;
            let target = [0.0, self.lock - dir(i) * (REACH * (2.0 - closing) - lunge)];
            let h = if i == 0 { 0.0 } else { std::f64::consts::PI };
            let sp = if closing < 1.0 { 5.0 } else { 3.0 };
            self.go(i, target, h, sp, dt);
            if closing >= 1.0 {
                // the legs work as they push
                let s = &mut self.stags[i];
                s.speed = s.speed.max(s.push * 2.4 + 0.3);
            }
        }
        if self.lock >= BREAK {
            self.broke(Some(1));
        } else if self.lock <= -BREAK {
            self.broke(Some(0));
        } else if self.phase_t > LOCK_MAX {
            // time: the one pushed back gives way; dead level, the one more spent
            let l = self.lock;
            let loser = if l.abs() > 1e-3 {
                usize::from(l > 0.0)
            } else {
                let (a, b) = (self.stags[0].stamina, self.stags[1].stamina);
                if (a - b).abs() > 1e-3 {
                    usize::from(b < a)
                } else {
                    usize::from(self.rng.unit() < 0.5)
                }
            };
            self.broke(Some(loser));
        }
    }

    fn broke(&mut self, loser: Option<usize>) {
        self.events.push(Ev::Broke { loser });
        self.set(Phase::Run { loser });
        for s in &mut self.stags {
            s.push = 0.0;
        }
    }

    fn running(&mut self, loser: Option<usize>, dt: f64) {
        let t = self.phase_t;
        for i in 0..2 {
            if Some(i) == loser {
                // it turns tail and trots off to its player's right, then wheels and gallops the whole
                // width of the glen to their left, side on along its own end, so it is seen going
                let d = dir(i);
                let lane = (-d * ROAR_AT * 0.9).clamp(-5.0, 5.0);
                let (to, sp) = if t < 0.9 {
                    ([d * 1.5, lane], (1.0 + t * 2.0).min(2.0))
                } else {
                    ([-d * 7.0, lane - d * 0.3], (2.4 + (t - 0.9) * 2.0).min(2.9))
                };
                let at = self.stags[i].at;
                let h = (to[0] - at[0]).atan2(to[1] - at[1]);
                self.go(i, to, h, sp, dt);
            } else {
                let at = self.stags[i].at;
                let h = if i == 0 { 0.0 } else { std::f64::consts::PI };
                self.go(i, at, h, 0.0, dt);
                self.boast(i, t, loser.is_none(), dt);
            }
        }
    }

    /// The winner roars after the one it beat: at once, its breath a great cloud; the match's winner
    /// roars its biggest, again and again.
    fn boast(&mut self, i: usize, t: f64, parted: bool, dt: f64) {
        let crowned = self.crown == Some(i);
        let every = if crowned { 1.15 } else { 1.6 };
        let first = if parted { 0.5 } else { 0.12 };
        if self.stags[i].roaring.is_some() || t < first || (t - first) % every >= dt {
            return;
        }
        let stamina = self.stags[i].stamina;
        self.stags[i].stamina = 1.0;
        self.stags[i].breath = 1.0;
        self.roar(i);
        self.stags[i].stamina = stamina;
        if !parted {
            // a winner's roar is a full one, whatever it cost
            let s = &mut self.stags[i];
            let big = if crowned { 3.6 } else { 2.8 };
            let k = (s.next_puff + PUFFS - 1) % PUFFS;
            s.puffs[k].size = big;
        }
    }
}
