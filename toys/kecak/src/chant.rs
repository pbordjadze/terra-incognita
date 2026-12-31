//! The chant: a shared pulse, the timekeeper's "pung" on each beat, and the circle's six parts calling
//! "cak" on their own counts (`SOURCES.md`). Most kecak choruses know the syncopated *cak telu*, three
//! calls over two beats, sung in three voices that fill each other's gaps: *polos* on the beat, *sangsih*
//! off it, *sanglot* in between. Here a cycle is two beats of four pulses, and each voice calls three
//! times in it on its own rotation of the 3-3-2 figure, so the three together sound every pulse: one
//! continuous shimmer. The circle's arcs take the voices in turn round it, so neighbours interlock.
//!
//! An arc a person keeps calls only when they tap: a tap near one of its own pulses is a true call (the
//! fire grows, a little more when the arcs either side are kept true too). Near is generous, as it is in a
//! circle of a hundred men, where each call is a crowd's and smears a little either side of its moment:
//! a tap counts for the nearest of its own pulses within more than half a pulse. A tap with none of its own
//! that near, or a second tap on a count already called, is a clash;
//! a count of its own left untapped is a gap, and the fire thins. Left untapped a cycle, the part is
//! dropped and goes quiet; quiet two cycles more, the rest of the circle takes it back. Alone, every arc is
//! chanted by the circle, steadily but without the push that grows the fire past a low burn.
//! The pulse quickens through a passage (the placements and the numbers here are drawn, not measured).
//! The fire is drawn back toward its low burn all the while, so one person alone, however true, warms it
//! but can't hold it at the top; three people keeping their parts roughly, as newcomers do, get it there.

use crate::game::{MEN, SEATS};

/// Pulses in a cycle: two beats of four.
pub const PULSES: i64 = 8;
/// The three voices' calls in a cycle: each a rotation of 3-3-2, together every pulse (0 doubled).
pub const VOICES: [[bool; 8]; 3] = [
    // polos: 0, 3, 6
    [true, false, false, true, false, false, true, false],
    // sangsih: 1, 4, 7
    [false, true, false, false, true, false, false, true],
    // sanglot: 2, 5, 0
    [true, false, true, false, false, true, false, false],
];
/// The pulse rate (a second) at a passage's start and end: the chant quickens.
pub const RATE: [f64; 2] = [3.6, 4.8];
/// How far from one of its own pulses (in pulses) a tap is still that pulse's call.
pub const WINDOW: f64 = 0.62;
/// The fire a true call gives (times how true it was), what a clash and a gap take, and how fast the fire is
/// drawn back toward its low burn above it (a second).
const GIVE: f64 = 0.026;
const CLASH: f64 = 0.02;
const GAP: f64 = 0.005;
const DRAW: f64 = 0.075;
/// The fire the circle keeps up alone, and the most it gives.
pub const CHORUS_FIRE: f64 = 0.32;

/// The rules a switch turns off.
pub const RULES: [&str; 2] = ["Parts interlock", "The circle fills a dropped part"];

/// Who is keeping an arc's part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Keeper {
    /// the circle, chanting it steadily
    Circle,
    /// a person, who last tapped at pulse `last`
    Person { last: f64 },
    /// nobody since pulse `since`: it has gone quiet
    Dropped { since: f64 },
}

/// One call heard: which arc, how true (0..1; 0 a clash), and whether a person made it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Cak {
        seat: usize,
        strength: f64,
        person: bool,
    },
    Clash {
        seat: usize,
    },
    Gap {
        seat: usize,
    },
    /// the timekeeper's beat
    Pung {
        down: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub keeper: Keeper,
    /// how high the men's arms are now (0..1), and how they shiver
    pub lift: f64,
    /// how true the part has been kept lately (0..1)
    pub true_: f64,
    /// the fire's answer to a true call: a tongue thrown toward the arc (0..1, fading)
    pub answer: f64,
    /// each front-row man's arms (0..1, fading): the man of the count that called
    pub men: [f64; MEN],
    /// each count's call just made true (0..1, fading), and each count missed, a gap (0..1, fading)
    pub hits: [f64; MEN],
    pub gaps: [f64; MEN],
    /// each count a tap clashed near (0..1, fading)
    pub clashes: [f64; MEN],
    /// the last of its pulses settled (called, or a gap)
    settled: i64,
    /// the last of its pulses a tap has taken
    taken: i64,
}

#[derive(Clone, Debug)]
pub struct Chant {
    /// pulses since the passage began (fractional)
    pub pos: f64,
    pub parts: [Part; SEATS],
    /// the fire (0..1); 1 is the top
    pub fire: f64,
    /// switches: the parts interlock; the circle takes a dropped part back
    pub on: [bool; 2],
    /// what was heard since the last take (the toy drains it each frame)
    pub calls: Vec<Call>,
    /// the fire reached the top this passage
    pub topped: bool,
    rng: u64,
}

impl Chant {
    pub fn new() -> Chant {
        let part = Part {
            keeper: Keeper::Circle,
            lift: 0.0,
            true_: 0.0,
            answer: 0.0,
            men: [0.0; MEN],
            hits: [0.0; MEN],
            gaps: [0.0; MEN],
            clashes: [0.0; MEN],
            settled: -1,
            taken: -1,
        };
        Chant {
            pos: 0.0,
            parts: [part; SEATS],
            fire: CHORUS_FIRE,
            on: [true, true],
            calls: Vec::with_capacity(64),
            topped: false,
            rng: 0x9E37_79B9_7F4A_7C15,
        }
    }

    /// A new passage: the pulse from its start, every part back with the circle, the fire as the circle
    /// keeps it.
    pub fn restart(&mut self) {
        self.pos = 0.0;
        for p in &mut self.parts {
            p.keeper = Keeper::Circle;
            p.settled = -1;
            p.taken = -1;
            p.true_ = 0.0;
        }
        self.fire = self.fire.min(CHORUS_FIRE + 0.05);
        self.topped = false;
    }

    fn unit(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The voice an arc sings: round the circle in turn, or (interlocking off) all on the beat.
    pub fn voice(&self, seat: usize) -> usize {
        if self.on[0] {
            seat % 3
        } else {
            0
        }
    }

    /// Whether `seat` calls on pulse `n`.
    pub fn calls_on(&self, seat: usize, n: i64) -> bool {
        VOICES[self.voice(seat)][n.rem_euclid(PULSES) as usize]
    }

    /// The first pulse of a cycle `seat` calls on: where the touch that starts a passage from that seat
    /// lands, so it is that seat's first call.
    pub fn first_call(&self, seat: usize) -> i64 {
        (0..PULSES).find(|&n| self.calls_on(seat, n)).unwrap_or(0)
    }

    /// The pulse rate `into` seconds into a passage.
    pub fn rate(into: f64) -> f64 {
        let u = (into / crate::game::PASSAGE).clamp(0.0, 1.0);
        RATE[0] + (RATE[1] - RATE[0]) * u
    }

    fn push(&mut self, c: Call) {
        if self.calls.len() < 64 {
            self.calls.push(c);
        }
    }

    /// How many of `seat`'s neighbours are kept true now.
    fn locked(&self, seat: usize) -> f64 {
        let l = &self.parts[(seat + SEATS - 1) % SEATS];
        let r = &self.parts[(seat + 1) % SEATS];
        let k = |p: &Part| {
            if matches!(p.keeper, Keeper::Person { .. }) {
                p.true_
            } else {
                0.0
            }
        };
        k(l) + k(r)
    }

    /// A tap in `seat`: matched to the nearest of its own pulses; near enough and not yet taken, a true
    /// call; otherwise a clash. Heard at once either way.
    /// `ahead` is how far past the last step the tap came (s), at the pulse's rate `rate`.
    pub fn tap(&mut self, seat: usize, ahead: f64, rate: f64) {
        let seat = seat.min(SEATS - 1);
        let pos = self.pos + (ahead.clamp(0.0, 0.1) * rate.clamp(0.0, 20.0));
        let near = pos.round() as i64;
        let n = (near - 2..=near + 2)
            .filter(|&k| self.calls_on(seat, k))
            .min_by(|a, b| (pos - *a as f64).abs().total_cmp(&(pos - *b as f64).abs()))
            .unwrap_or(near);
        let err = (pos - n as f64).abs();
        let own = self.calls_on(seat, n);
        let locked = self.locked(seat);
        let p = &mut self.parts[seat];
        if !matches!(p.keeper, Keeper::Person { .. }) {
            // taking the part over: its next count is theirs
            p.taken = p.taken.min(near - 1);
            p.settled = p.settled.min(near - 1);
        }
        p.keeper = Keeper::Person { last: pos };
        if own && err < WINDOW && n > p.taken {
            let q = 1.0 - (err / WINDOW) * 0.6;
            p.taken = n;
            p.lift = 1.0;
            let k = count(n);
            p.men[k] = 1.0;
            p.hits[k] = 1.0;
            p.answer = q;
            p.true_ = (p.true_ * 0.7 + 0.3 * q).min(1.0);
            // parts locked together grow the fire faster
            let g = GIVE * q * (1.0 + 0.2 * locked);
            self.fire = (self.fire + g).min(1.0);
            self.topped |= self.fire >= 1.0;
            self.push(Call::Cak {
                seat,
                strength: q,
                person: true,
            });
        } else {
            p.lift = p.lift.max(0.55);
            let k = count(near);
            p.men[k] = p.men[k].max(0.5);
            p.clashes[k] = 1.0;
            p.true_ *= 0.75;
            self.fire = (self.fire - CLASH).max(0.0);
            self.push(Call::Clash { seat });
        }
    }

    /// Runs the pulse on by `dt` seconds of a passage `into` seconds in, while `playing`.
    pub fn run(&mut self, dt: f64, into: f64, playing: bool) {
        let dt = dt.clamp(0.0, 0.25);
        let before = self.pos;
        if playing {
            self.pos += Chant::rate(into) * dt;
        }
        // every pulse passed: the beat, the circle's calls and the people's gaps
        let (from, to) = (before.floor() as i64, self.pos.floor() as i64);
        for n in (from + 1)..=to.min(from + 8) {
            if n.rem_euclid(4) == 0 {
                self.push(Call::Pung {
                    down: n.rem_euclid(PULSES) == 0,
                });
            }
            self.pulse(n);
        }
        // a person's pulse not tapped by the end of its window is a gap
        let deadline = (self.pos - WINDOW).floor() as i64;
        for s in 0..SEATS {
            self.settle(s, deadline);
        }
        self.keepers();
        // the fire: drawn down toward what the circle keeps alone, slowly
        let rest = CHORUS_FIRE;
        let pull = if self.fire > rest { DRAW } else { 0.03 };
        self.fire += (rest - self.fire) * pull * dt;
        self.fire = self.fire.clamp(0.0, 1.0);
        for p in &mut self.parts {
            p.lift *= (-dt / 0.3).exp();
            p.answer *= (-dt / 0.22).exp();
            let (fast, slow) = ((-dt / 0.16).exp(), (-dt / 0.7).exp());
            p.men.iter_mut().for_each(|m| *m *= fast);
            p.hits.iter_mut().for_each(|m| *m *= slow);
            p.gaps.iter_mut().for_each(|m| *m *= slow);
            p.clashes.iter_mut().for_each(|m| *m *= slow);
            if matches!(p.keeper, Keeper::Circle) {
                p.true_ *= (-dt / 2.0).exp();
            }
        }
    }

    /// Pulse `n` sounds: each part the circle keeps calls if it's its count.
    fn pulse(&mut self, n: i64) {
        for s in 0..SEATS {
            if self.parts[s].keeper == Keeper::Circle && self.calls_on(s, n) {
                let strength = 0.45 + 0.15 * self.unit();
                self.parts[s].lift = self.parts[s].lift.max(0.8);
                let k = count(n);
                self.parts[s].men[k] = self.parts[s].men[k].max(0.85);
                if self.fire < CHORUS_FIRE + 0.04 {
                    self.fire += 0.0016;
                }
                self.push(Call::Cak {
                    seat: s,
                    strength,
                    person: false,
                });
            }
        }
    }

    /// `seat`'s own pulses up to `deadline` not taken by a tap: gaps (while a person keeps it or it has
    /// been dropped).
    fn settle(&mut self, s: usize, deadline: i64) {
        let from = self.parts[s].settled.max(deadline - 8);
        for n in (from + 1)..=deadline {
            if !self.calls_on(s, n) {
                continue;
            }
            let (keeper, taken) = (self.parts[s].keeper, self.parts[s].taken);
            let gap = match keeper {
                Keeper::Person { .. } | Keeper::Dropped { .. } => n > taken,
                Keeper::Circle => false,
            };
            if gap {
                self.parts[s].true_ *= 0.8;
                self.parts[s].gaps[count(n)] = 1.0;
                let k = if matches!(keeper, Keeper::Dropped { .. }) {
                    GAP * 0.7
                } else {
                    GAP
                };
                self.fire = (self.fire - k).max(0.0);
                self.push(Call::Gap { seat: s });
            }
        }
        self.parts[s].settled = self.parts[s].settled.max(deadline);
    }

    /// A part untapped a cycle is dropped; quiet two more, the circle takes it back (if it fills them).
    fn keepers(&mut self) {
        let pos = self.pos;
        let fills = self.on[1];
        for p in &mut self.parts {
            p.keeper = match p.keeper {
                Keeper::Person { last } if pos - last > PULSES as f64 * 1.25 => {
                    Keeper::Dropped { since: pos }
                }
                Keeper::Dropped { since } if fills && pos - since > PULSES as f64 * 2.0 => {
                    Keeper::Circle
                }
                Keeper::Circle if !fills => Keeper::Dropped { since: pos },
                k => k,
            };
            if p.keeper == Keeper::Circle {
                p.taken = p.taken.max(pos.floor() as i64);
            }
        }
    }

    /// How many arcs a person keeps now.
    pub fn people(&self) -> usize {
        self.parts
            .iter()
            .filter(|p| matches!(p.keeper, Keeper::Person { .. }))
            .count()
    }
}

/// The count of the cycle pulse `n` falls on: which man of an arc's front row it is.
pub fn count(n: i64) -> usize {
    n.rem_euclid(PULSES) as usize
}

impl Default for Chant {
    fn default() -> Self {
        Chant::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_voices_sound_every_pulse() {
        for n in 0..PULSES as usize {
            assert!(VOICES.iter().any(|v| v[n]), "pulse {n} is silent");
        }
        for v in VOICES {
            assert_eq!(v.iter().filter(|&&b| b).count(), 3);
        }
    }

    /// A small seeded random source for the tables below.
    struct Dice(u64);
    impl Dice {
        fn unit(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        fn gauss(&mut self) -> f64 {
            let (a, b) = (self.unit().max(1e-12), self.unit());
            (-2.0 * a.ln()).sqrt() * (TAU * b).cos()
        }
    }
    use std::f64::consts::TAU;

    /// How a person at the table taps.
    #[derive(Clone, Copy)]
    enum Hand {
        /// on their own counts, `sloppy` seconds early or late (one sigma), missing a share of them and
        /// adding a stray tap now and then
        Counts { sloppy: f64, miss: f64, stray: f64 },
        /// a tap every `every` seconds whatever the chant is doing
        Every { every: f64 },
    }

    /// Plays one passage with these people (seat, hand); the seconds it took to reach the top, if it did.
    fn passage(people: &[(usize, Hand)], seed: u64) -> Option<f64> {
        let seconds = crate::game::PASSAGE;
        let dt = 1.0 / 60.0;
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // when each pulse falls, as the chant runs it
        let mut times = Vec::new();
        let (mut pos, mut t) = (0.0f64, 0.0);
        while t < seconds + 1.0 {
            let next = pos.floor() + 1.0;
            pos += Chant::rate(t) * dt;
            t += dt;
            if pos >= next {
                times.push(t - (pos - next) / Chant::rate(t));
            }
        }
        let mut taps: Vec<(f64, usize)> = Vec::new();
        let c0 = Chant::new();
        for &(seat, hand) in people {
            match hand {
                Hand::Counts {
                    sloppy,
                    miss,
                    stray,
                } => {
                    for (k, &at) in times.iter().enumerate() {
                        let n = k as i64 + 1;
                        if c0.calls_on(seat, n) && dice.unit() >= miss {
                            taps.push(((at + sloppy * dice.gauss()).max(0.0), seat));
                        }
                        if dice.unit() < stray {
                            taps.push((at + 0.1 * dice.unit(), seat));
                        }
                    }
                }
                Hand::Every { every } => {
                    let mut at = every * dice.unit();
                    while at < seconds {
                        taps.push((at, seat));
                        at += every;
                    }
                }
            }
        }
        taps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut c = Chant::new();
        let (mut t, mut next) = (0.0, 0);
        while t < seconds {
            c.run(dt, t, true);
            while next < taps.len() && taps[next].0 <= t + dt {
                let (at, seat) = taps[next];
                c.tap(seat, (at - t).max(0.0), Chant::rate(t));
                next += 1;
            }
            c.calls.clear();
            t += dt;
            if c.topped {
                return Some(t);
            }
        }
        None
    }

    fn newcomer() -> Hand {
        Hand::Counts {
            sloppy: 0.07,
            miss: 0.15,
            stray: 0.04,
        }
    }

    #[test]
    fn three_newcomers_hold_a_passage() {
        // three people anywhere round the table, tapping roughly on their dots: most passages held, in
        // well under the passage's time
        let mut held = Vec::new();
        for (k, seats) in [[0, 1, 5], [0, 2, 4], [1, 3, 5], [0, 1, 2], [3, 4, 0]]
            .iter()
            .enumerate()
        {
            for seed in 0..4 {
                let people: Vec<_> = seats.iter().map(|&s| (s, newcomer())).collect();
                held.extend(passage(&people, (k * 10 + seed) as u64));
            }
        }
        held.sort_by(f64::total_cmp);
        println!("newcomers held {} of 20: {held:?}", held.len());
        assert!(held.len() >= 17, "{held:?}");
        assert!(held[held.len() / 2] < 28.0, "{held:?}");
    }

    #[test]
    fn one_alone_and_two_roughly_dont_hold() {
        let true_ = Hand::Counts {
            sloppy: 0.0,
            miss: 0.0,
            stray: 0.0,
        };
        for seed in 0..6 {
            assert_eq!(passage(&[(0, true_)], seed), None);
            assert_eq!(passage(&[(0, newcomer()), (3, newcomer())], seed), None);
        }
        assert_eq!(passage(&[], 1), None);
    }

    #[test]
    fn a_table_hammering_or_tapping_at_random_doesnt_hold() {
        for every in [0.125, 0.2, 0.25, 0.28, 0.33, 0.5, 1.0, 3.0] {
            for seed in 0..4 {
                let all: Vec<_> = (0..SEATS).map(|s| (s, Hand::Every { every })).collect();
                assert_eq!(passage(&all, seed), None, "every {every} s, seed {seed}");
            }
        }
    }
}
