//! One song of a pair of plain-tailed wrens, as Mann, Dingess and Slater heard them on Pasachoa (2005): the
//! phrases come round in a cycle ABCD, the male singing A and C, the female B and D, with no overlap, the
//! gap from D back to A the longest; songs usually start with her (D most often) and end when he fails to
//! come in. Each phrase type is one of a bird's repertoire, the same for every bird of its sex in a song.
//!
//! Times here are a song's own: seconds from its first phrase. Who sings what is the caller's (`Cast`):
//! the reader, a friend on another phone, or the bird itself.

/// Which of the two parts: hers (B and D) or his (A and C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    She,
    He,
}

impl Part {
    /// A seat's part in a room: even seats hers, odd his.
    pub fn of_seat(seat: u8) -> Part {
        if seat.is_multiple_of(2) {
            Part::She
        } else {
            Part::He
        }
    }
    pub fn i(self) -> usize {
        match self {
            Part::She => 0,
            Part::He => 1,
        }
    }
    pub fn other(self) -> Part {
        match self {
            Part::She => Part::He,
            Part::He => Part::She,
        }
    }
}

/// The phrases of a cycle in the order they come round, starting from hers: D, A, B, C.
pub const ORDER: [Part; 4] = [Part::She, Part::He, Part::She, Part::He];
/// Where each phrase starts in its cycle, in beats: D, then A after the longer gap, B, C.
pub const OFFS: [f64; 4] = [0.0, 1.3, 2.3, 3.3];
/// A cycle, in beats.
pub const PERIOD: f64 = 4.3;
/// The share of the time to the next phrase that a phrase lasts (the rest is the gap between them).
pub const FILL: f64 = 0.78;
/// The longest song, in cycles, and the most slots one has.
pub const MOST_CYCLES: u32 = 24;
pub const MOST_SLOTS: usize = MOST_CYCLES as usize * 4;
/// The quiet between songs (s).
pub const REST: f64 = 2.6;
/// The repertoire: phrase types a bird has of each kind (Mann et al.: about 20).
pub const REPERTOIRE: u32 = 20;

/// A small integer hash: the song's choices from its number.
pub fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x
}

/// A number in -1..1 from a hash.
pub fn signed(h: u32) -> f64 {
    (h as f64 / u32::MAX as f64) * 2.0 - 1.0
}

/// A song's shape: its number (which phrase types), its level (how long and how fast) and when it starts
/// on the shared clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub id: u32,
    pub level: u32,
    pub t0: f64,
}

impl Plan {
    /// Seconds a beat: slow at first, then each song a little faster, to the wrens' own pace (they
    /// alternate at up to 6 a second: Coleman, Day and Fortune 2022).
    pub fn beat(&self) -> f64 {
        (0.30 - 0.022 * self.level as f64).max(1.0 / 6.0)
    }
    /// Cycles in the song: each a little longer than the last.
    pub fn cycles(&self) -> u32 {
        (4 + 2 * self.level).min(MOST_CYCLES)
    }
    pub fn slots(&self) -> usize {
        self.cycles() as usize * 4
    }
    pub fn period(&self) -> f64 {
        PERIOD * self.beat()
    }
    /// When slot `i` starts (song time).
    pub fn at(&self, i: usize) -> f64 {
        (i / 4) as f64 * self.period() + OFFS[i % 4] * self.beat()
    }
    /// How long slot `i`'s phrase lasts.
    pub fn dur(&self, i: usize) -> f64 {
        let k = i % 4;
        let next = if k == 3 { PERIOD } else { OFFS[k + 1] };
        (next - OFFS[k]) * self.beat() * FILL
    }
    pub fn part(i: usize) -> Part {
        ORDER[i % 4]
    }
    /// How far from its slot a phrase still counts as that slot's (s).
    pub fn window(&self) -> f64 {
        0.6 * self.beat()
    }
    /// How close to its slot a phrase must come to sound as one bird with the other (s).
    pub fn close(&self) -> f64 {
        (0.28 * self.beat()).max(0.055)
    }
    /// The phrase type of position `k` (0..4) in this song: one of each bird's repertoire.
    pub fn kind(&self, k: usize) -> u32 {
        mix(self.id.wrapping_mul(4).wrapping_add(k as u32) ^ 0x5EED) % REPERTOIRE
    }
    /// The song after this one, starting `REST` after `end` (song time), a level up when it was whole.
    pub fn next(&self, end: f64, whole: bool) -> Plan {
        Plan {
            id: self.id.wrapping_add(1),
            level: if whole {
                (self.level + 1).min(12)
            } else {
                self.level
            },
            t0: self.t0 + end + REST,
        }
    }
}

/// A phrase's pitch through it (Hz), at four points: position `k` in the cycle, its type `kind`.
/// B sweeps up and down across a broader range than the others (Mann et al.); the rest is ours.
pub fn contour(k: usize, kind: u32) -> [f32; 4] {
    let h = |j: u32| signed(mix(kind.wrapping_mul(31).wrapping_add(j) ^ (k as u32 * 977))) as f32;
    let (base, span) = match k {
        0 => (1180.0, 4.0),
        2 => (1120.0, 10.0),
        1 => (820.0, 5.0),
        _ => (760.0, 6.0),
    };
    let semis = |s: f32| base * 2f32.powf(s / 12.0);
    if k == 2 {
        // a broad sweep: up, over and down (or down and up)
        let dir = if h(0) > 0.0 { 1.0 } else { -1.0 };
        let lo = h(1) * 1.5;
        [
            semis(lo),
            semis(lo + dir * span * (0.7 + 0.3 * h(2).abs())),
            semis(lo + dir * span * (0.4 + 0.3 * h(3).abs())),
            semis(lo - dir * 2.0),
        ]
    } else {
        [
            semis(h(1) * span * 0.5),
            semis(h(2) * span * 0.6),
            semis(h(3) * span * 0.7),
            semis(h(4) * span * 0.5),
        ]
    }
}

/// A slot's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    /// Not yet sung, and not yet missed.
    Open,
    /// Sung, this far from its time (s), by whom.
    Sung(f32, Who),
    /// Missed: the window closed with no phrase.
    Gap,
}

/// Who sang a phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Me,
    Friend,
    Bird,
}

/// A phrase that sounded outside every slot (a stray): when and whose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stray {
    pub at: f64,
    pub part: Part,
    pub who: Who,
}

/// Who holds each part now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cast {
    /// The reader's part, while they sing (None: the birds sing both).
    pub me: Option<Part>,
    /// Whether a friend sings each part (hers, his).
    pub friends: [bool; 2],
}

impl Cast {
    /// Whether the bird sings `p`: no one here does.
    pub fn bird(&self, p: Part) -> bool {
        self.me != Some(p) && !self.friends[p.i()]
    }
}

/// The most strays kept for drawing.
const STRAYS: usize = 16;

/// A song as it is sung: its slots, how it ended.
#[derive(Clone, Debug)]
pub struct Song {
    pub plan: Plan,
    pub slots: Vec<Slot>,
    /// The slot it ended before (the song's length when it ran whole), once it has.
    pub end: Option<usize>,
    pub strays: Vec<Stray>,
    /// Whether the reader sang in it.
    pub sang: bool,
}

impl Song {
    pub fn new(plan: Plan) -> Song {
        let mut slots = Vec::with_capacity(MOST_SLOTS);
        slots.resize(plan.slots(), Slot::Open);
        Song {
            plan,
            slots,
            end: None,
            strays: Vec::with_capacity(STRAYS),
            sang: false,
        }
    }

    /// When the song is over (song time): its last phrase's end, or a cycle past now if it runs on.
    pub fn over_at(&self) -> Option<f64> {
        let e = self.end?;
        let last = e.max(1) - 1;
        Some(self.plan.at(last) + self.plan.dur(last))
    }

    /// Whether it ran its whole length.
    pub fn whole(&self) -> bool {
        self.end == Some(self.slots.len())
    }

    /// The cycles in which all four phrases came close enough to sound as one bird.
    pub fn one_bird(&self) -> u32 {
        let close = self.plan.close() as f32;
        self.slots
            .chunks(4)
            .filter(|c| {
                c.len() == 4
                    && c.iter()
                        .all(|s| matches!(s, Slot::Sung(e, _) if e.abs() <= close))
            })
            .count() as u32
    }

    /// A phrase of `part` sung at song time `a` by `who`: the slot it fills (and how far off), or None for
    /// a stray. A slot already sung keeps the closer of the two (two birds of one sex in unison).
    pub fn sing(&mut self, part: Part, a: f64, who: Who) -> Option<(usize, f32)> {
        if !a.is_finite() {
            return None;
        }
        let w = self.plan.window();
        let last = self.end.unwrap_or(self.slots.len());
        let found = (0..last)
            .filter(|&i| Plan::part(i) == part)
            .map(|i| (i, a - self.plan.at(i)))
            .find(|(_, e)| e.abs() <= w);
        match found {
            Some((i, e)) => {
                if who == Who::Me {
                    self.sang = true;
                }
                let e = e as f32;
                match self.slots[i] {
                    Slot::Sung(old, _) if old.abs() <= e.abs() => {}
                    Slot::Gap if who == Who::Friend => self.slots[i] = Slot::Sung(e, who),
                    Slot::Gap => {}
                    _ => self.slots[i] = Slot::Sung(e, who),
                }
                Some((i, e))
            }
            None => {
                if self.strays.len() >= STRAYS {
                    self.strays.remove(0);
                }
                self.strays.push(Stray { at: a, part, who });
                None
            }
        }
    }

    /// Closes the windows that have passed by song time `now`: a part sung here (the reader's, or the
    /// bird's) is missed as soon as its window shuts; a friend's waits `wait` longer, for the word to come.
    pub fn close(&mut self, now: f64, cast: &Cast, wait: f64) {
        let w = self.plan.window();
        let last = self.end.unwrap_or(self.slots.len());
        for i in 0..last {
            if self.slots[i] != Slot::Open {
                continue;
            }
            let p = Plan::part(i);
            let late = if cast.friends[p.i()] && cast.me != Some(p) {
                wait
            } else {
                0.0
            };
            if now > self.plan.at(i) + w + late {
                self.slots[i] = Slot::Gap;
            }
        }
    }

    /// The bird's male stops when it has lost its cue: her two phrases before slot `i` both missed.
    pub fn cue_lost(&self, i: usize) -> bool {
        let hers = (0..i).rev().filter(|&j| Plan::part(j) == Part::She).take(2);
        let mut n = 0;
        for j in hers {
            if self.slots[j] != Slot::Gap {
                return false;
            }
            n += 1;
        }
        n == 2
    }

    /// The song's end by the rule that it ends when the male fails to come in: two of his phrases missed
    /// running. With `stop` off it runs its length. Returns the slot it ends before, once known.
    pub fn ended(&self, stop: bool) -> Option<usize> {
        let mut missed = 0;
        let mut decided = true;
        for (i, s) in self.slots.iter().enumerate() {
            if Plan::part(i) != Part::He {
                continue;
            }
            match s {
                Slot::Gap if stop => {
                    missed += 1;
                    if missed == 2 {
                        return Some(i + 1);
                    }
                }
                Slot::Open => decided = false,
                _ => missed = 0,
            }
            if !decided {
                return None;
            }
        }
        let all = self.slots.iter().all(|s| *s != Slot::Open);
        all.then_some(self.slots.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Plan {
        Plan {
            id: 3,
            level: 0,
            t0: 0.0,
        }
    }

    #[test]
    fn slots_alternate_and_d_to_a_is_longest() {
        let p = plan();
        assert_eq!(Plan::part(0), Part::She);
        assert_eq!(Plan::part(1), Part::He);
        let gaps: Vec<f64> = (0..4).map(|i| p.at(i + 1) - p.at(i)).collect();
        assert!(gaps[0] > gaps[1] && gaps[0] > gaps[2] && gaps[0] > gaps[3]);
    }

    #[test]
    fn a_phrase_fills_its_slot_or_strays() {
        let mut s = Song::new(plan());
        let a = s.plan.at(2) + 0.02;
        assert_eq!(s.sing(Part::She, a, Who::Me).map(|x| x.0), Some(2));
        // his part near her slot is a stray
        assert!(s.sing(Part::He, s.plan.at(2), Who::Me).is_none());
        assert_eq!(s.strays.len(), 1);
    }

    #[test]
    fn two_missed_male_phrases_end_it() {
        let mut s = Song::new(plan());
        let cast = Cast {
            me: Some(Part::He),
            friends: [false; 2],
        };
        let t = s.plan.at(5) + 1.0;
        s.close(t, &cast, 0.0);
        assert_eq!(s.ended(true), Some(4));
        assert_eq!(s.ended(false), None);
    }

    #[test]
    fn the_bird_loses_its_cue() {
        let mut s = Song::new(plan());
        s.slots[0] = Slot::Gap;
        s.slots[2] = Slot::Gap;
        assert!(s.cue_lost(3));
        s.slots[2] = Slot::Sung(0.0, Who::Me);
        assert!(!s.cue_lost(3));
    }

    #[test]
    fn junk_never_panics() {
        let mut s = Song::new(plan());
        for a in [f64::NAN, f64::INFINITY, -1e300, 1e300, 0.0] {
            let _ = s.sing(Part::He, a, Who::Friend);
        }
        for _ in 0..100 {
            let _ = s.sing(Part::He, 1e6, Who::Friend);
        }
        assert!(s.strays.len() <= STRAYS);
    }
}
