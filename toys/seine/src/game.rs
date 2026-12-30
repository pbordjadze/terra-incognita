//! The haul, as the keeper's phone runs it (and alone, yours): a round is one net. The canoe takes it out
//! through the surf and sets it in an arc (`Set`), the two lines haul its wings in to the haul song
//! (`Haul`), the bag comes up the sand (`Beach`) and the catch goes into the basins (`Catch`); then the
//! canoe goes out again.
//!
//! The song keeps the time: a call, then the pull. Each beat each line comes in by what its haulers gave
//! on the pull: the crew their part, each friend (or you) yours, judged by how near the pull came to the
//! song's (`judge`). A pull in the rest, or a second one in a beat, slackens the rope and that wing's float
//! line sags; a wing that lags lets the arc skew open. Fish slip out over a sagging float line, round a
//! lagging wing, and slowly whatever happens, the longer the net is out (Polly Hill, 1963: "If the net is
//! left at sea too long some of the fish may escape").

use serde::{Deserialize, Serialize};

/// The song's cycle (s): the call, then the pull.
pub const BEAT: f64 = 2.0;
/// When in the cycle the pull comes (s).
pub const PULL: f64 = 1.0;
/// How long after a pull its beat is counted (s): room for a friend's pull to come down the line.
pub const COUNT_AFTER: f64 = 0.45;
/// The canoe's setting of the net, the bag's coming up the sand, the catch held (s).
pub const SET: f64 = 7.0;
pub const BEACH: f64 = 3.2;
pub const CATCH: f64 = 6.5;
/// A line wholly in time brings its wing this far a beat (the haul is 1).
pub const STEP: f32 = 1.0 / 30.0;
/// The basins on the sand: a whole net fills them all.
pub const BASINS: u8 = 12;
/// The most who haul (seats 0..3: line seat % 2, place seat / 2 from the front).
pub const SEATS: usize = 4;
/// Each place's part of its line's pull (the front, the second); the crew pull the rest.
pub const SHARE: [f32; 2] = [0.42, 0.2];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Phase {
    #[default]
    Set,
    Haul,
    Beach,
    Catch,
}

/// The rules (the sheet's switches).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    /// the crew pull on the song's pull (off: each to his own time)
    pub in_time: bool,
    /// the lines watch each other and keep the wings even (off: each line hauls as it can)
    pub even: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            in_time: true,
            even: true,
        }
    }
}

/// The shared haul: what the keeper sends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    /// the net's number (every phone's crew moves by it)
    pub n: u32,
    /// the round's clock (s)
    pub c: f64,
    pub ph: Phase,
    /// how far each wing is in (0 out at sea, 1 on the sand)
    pub p: [f32; 2],
    /// each wing's sag (0 taut, 1 lying slack)
    pub g: [f32; 2],
    /// the fish still in the net (1 a whole net)
    pub f: f32,
    /// the beat last counted
    pub b: i32,
    /// the last net's basins, and the most ever
    pub last: u8,
    pub best: u8,
    /// whether the rules were on when this beat was counted (for every phone's crew)
    pub rt: bool,
    pub re: bool,
}

/// What a pull was worth (`judge`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pull {
    /// on the song's pull
    Good,
    /// near it
    Near,
    /// in the rest, or a second in one beat: the rope goes slack
    Slack,
}

impl Pull {
    pub fn worth(self) -> f32 {
        match self {
            Pull::Good => 1.0,
            Pull::Near => 0.6,
            Pull::Slack => -0.5,
        }
    }
    pub fn code(self) -> u8 {
        match self {
            Pull::Good => 2,
            Pull::Near => 1,
            Pull::Slack => 0,
        }
    }
    pub fn of(code: u8) -> Option<Pull> {
        match code {
            2 => Some(Pull::Good),
            1 => Some(Pull::Near),
            0 => Some(Pull::Slack),
            _ => None,
        }
    }
}

/// The beat nearest the round's clock `c`, and how far from its pull (s; negative early).
pub fn nearest(c: f64) -> (i32, f64) {
    let k = ((c - SET - PULL) / BEAT).round();
    let k = k.clamp(-1.0, 10_000.0);
    (k as i32, c - (SET + PULL + k * BEAT))
}

/// A pull's worth by how far from the song's it came (s).
pub fn judge(off: f64) -> Pull {
    let a = off.abs();
    if a < 0.17 {
        Pull::Good
    } else if a < 0.34 {
        Pull::Near
    } else {
        Pull::Slack
    }
}

/// When beat `k`'s pull comes (round clock, s).
pub fn pull_at(k: i32) -> f64 {
    SET + PULL + f64::from(k) * BEAT
}

/// A small seeded hash to 0..1 (the crew's own timing, the leaping fish: the same on every phone).
pub fn hash(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(c.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// How well the crew of a line pulls beat `k` (their mean worth): with the song, all of them on it; without,
/// each to his own time, some on the rest.
pub fn crew_worth(n: u32, line: usize, k: i32, in_time: bool) -> f32 {
    if in_time {
        return 1.0;
    }
    let mut sum = 0.0;
    for m in 0..5u32 {
        let off = (hash(n, (k as u32).wrapping_mul(7) + m, line as u32) - 0.5) * 2.0;
        sum += judge(f64::from(off)).worth();
    }
    sum / 5.0
}

/// Which line and place a seat hauls.
pub fn place_of(seat: u8) -> (usize, usize) {
    (usize::from(seat % 2), usize::from((seat / 2) % 2))
}

impl Game {
    /// A net already being hauled, the opening's.
    pub fn opening() -> Game {
        let mut g = Game::fresh(0, 0, 0);
        g.ph = Phase::Haul;
        g.c = SET + 9.0 * BEAT + 0.35;
        g.b = 8;
        g.p = [0.29, 0.3];
        g.f = 0.975;
        g
    }

    pub fn fresh(n: u32, last: u8, best: u8) -> Game {
        Game {
            n,
            c: 0.0,
            ph: Phase::Set,
            p: [0.0; 2],
            g: [0.0; 2],
            f: 1.0,
            b: -1,
            last,
            best,
            rt: true,
            re: true,
        }
    }

    /// The beat being hauled now, if the net is being hauled.
    pub fn beat(&self) -> Option<i32> {
        (self.ph == Phase::Haul).then(|| nearest(self.c).0)
    }

    /// The basins this net would fill landed now.
    pub fn basins(&self) -> u8 {
        ((self.f.clamp(0.0, 1.0) * (f32::from(BASINS) + 1.0)).floor() as u8).min(BASINS)
    }

    /// Whether every number is one a game can have (a friend's game is read through this).
    pub fn checked(self) -> Option<Game> {
        let fin = self.c.is_finite()
            && (0.0..=3600.0).contains(&self.c)
            && self
                .p
                .iter()
                .chain(self.g.iter())
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
            && self.f.is_finite()
            && (0.0..=1.0).contains(&self.f)
            && (-1..=2000).contains(&self.b)
            && self.last <= BASINS
            && self.best <= BASINS;
        fin.then_some(self)
    }

    /// The round's clock run on by `dt` for the keeper: phases, the beats counted, the fish that slip out.
    /// `pulls[seat]` holds each player's worth for the beat being gathered, `here` who hauls.
    pub fn step(&mut self, dt: f64, pulls: &mut Pulls, here: &[u8], rules: Rules) -> Option<Phase> {
        let was = self.ph;
        self.c += dt;
        self.rt = rules.in_time;
        self.re = rules.even;
        match self.ph {
            Phase::Set => {
                if self.c >= SET {
                    self.ph = Phase::Haul;
                }
            }
            Phase::Haul => {
                self.count(pulls, here, rules);
                self.leak(dt as f32);
                for g in &mut self.g {
                    *g = (*g - dt as f32 * 0.09).max(0.0);
                }
                if self.p[0] >= 1.0 && self.p[1] >= 1.0 {
                    self.ph = Phase::Beach;
                    self.c = 0.0;
                }
            }
            Phase::Beach => {
                if self.c >= BEACH {
                    self.ph = Phase::Catch;
                    self.c = 0.0;
                    self.last = self.basins();
                    self.best = self.best.max(self.last);
                }
            }
            Phase::Catch => {
                if self.c >= CATCH {
                    *self = Game::fresh(self.n.wrapping_add(1), self.last, self.best);
                    pulls.clear();
                }
            }
        }
        (self.ph != was).then_some(self.ph)
    }

    /// Counts every beat whose pull is past by `COUNT_AFTER`.
    fn count(&mut self, pulls: &mut Pulls, here: &[u8], rules: Rules) {
        while pull_at(self.b + 1) + COUNT_AFTER <= self.c {
            let k = self.b + 1;
            let mut gain = [0f32; 2];
            let mut slack = [0f32; 2];
            for line in 0..2 {
                let mut crew = 1.0 - SHARE[0] - SHARE[1];
                for (place, share) in SHARE.iter().enumerate() {
                    let seat = (place * 2 + line) as u8;
                    if here.contains(&seat) {
                        let w = pulls.worth(k, seat);
                        gain[line] += share * w.max(0.0);
                        slack[line] += share * (-w).max(0.0);
                    } else {
                        crew += share;
                    }
                }
                let w = crew_worth(self.n, line, k, rules.in_time);
                gain[line] += crew * w.max(0.0);
                slack[line] += crew * (-w).max(0.0) * 1.6;
            }
            for line in 0..2 {
                let lead = self.p[line] - self.p[1 - line];
                let ease = if rules.even && lead > 0.0 {
                    (1.0 - lead * 9.0).max(0.15)
                } else {
                    1.0
                };
                self.p[line] = (self.p[line] + gain[line] * STEP * ease).min(1.0);
                self.g[line] = (self.g[line] * 0.82 + slack[line] * 1.3).min(1.0);
            }
            pulls.forget(k);
            self.b = k;
        }
    }

    /// The fish that slip out this long (s): over a sagging float line, round a lagging wing, and a few always.
    pub fn leak_rate(&self) -> f32 {
        let skew = ((self.p[0] - self.p[1]).abs() - 0.025).max(0.0);
        0.0014 + 0.05 * (self.g[0] + self.g[1]) + 0.7 * skew
    }

    fn leak(&mut self, dt: f32) {
        self.f = (self.f * (1.0 - self.leak_rate() * dt)).max(0.0);
    }

    /// How far the haul is (0 the net just set, 1 on the sand), the two wings' mean.
    pub fn haul(&self) -> f32 {
        match self.ph {
            Phase::Set => 0.0,
            Phase::Haul => (self.p[0] + self.p[1]) * 0.5,
            _ => 1.0,
        }
    }
}

/// The pulls gathered for the beats not yet counted: two beats' worth, a worth for each seat.
#[derive(Clone, Debug, Default)]
pub struct Pulls {
    beats: [(i32, [Option<f32>; SEATS]); 2],
}

impl Pulls {
    /// A seat's pull for beat `k`: the first counts, a second in one beat slackens it.
    pub fn add(&mut self, k: i32, seat: u8, w: f32) {
        let s = usize::from(seat);
        if s >= SEATS {
            return;
        }
        let slot = match self.beats.iter().position(|(b, _)| *b == k) {
            Some(i) => i,
            None => {
                // the older of the two goes
                let i = if self.beats[0].0 <= self.beats[1].0 {
                    0
                } else {
                    1
                };
                self.beats[i] = (k, [None; SEATS]);
                i
            }
        };
        let v = &mut self.beats[slot].1[s];
        *v = Some(match *v {
            None => w,
            Some(_) => Pull::Slack.worth(),
        });
    }

    fn worth(&self, k: i32, seat: u8) -> f32 {
        self.beats
            .iter()
            .find(|(b, _)| *b == k)
            .and_then(|(_, w)| w.get(usize::from(seat)).copied().flatten())
            .unwrap_or(0.0)
    }

    fn forget(&mut self, k: i32) {
        for b in &mut self.beats {
            if b.0 <= k {
                *b = (i32::MIN, [None; SEATS]);
            }
        }
    }

    pub fn clear(&mut self) {
        *self = Pulls::default();
    }
}

impl Default for Game {
    fn default() -> Game {
        Game::opening()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn haul(mut each: impl FnMut(&Game, &mut Pulls), rules: Rules) -> Game {
        let mut g = Game::fresh(3, 0, 0);
        let mut p = Pulls::default();
        let dt = 1.0 / 60.0;
        for _ in 0..(200.0 / dt) as usize {
            each(&g, &mut p);
            g.step(dt, &mut p, &[0], rules);
            if g.ph == Phase::Catch {
                return g;
            }
        }
        panic!("the net never came in");
    }

    /// Pulls exactly on the song for seat 0 each beat.
    fn on_time(g: &Game, p: &mut Pulls) {
        if g.ph == Phase::Haul {
            let (k, off) = nearest(g.c);
            if off.abs() < 1.0 / 120.0 {
                p.add(k, 0, judge(off).worth());
            }
        }
    }

    #[test]
    fn in_time_fills_the_basins_and_missing_fills_fewer() {
        let good = haul(on_time, Rules::default());
        assert!(good.last >= BASINS - 1, "{}", good.last);
        let idle = haul(|_, _| {}, Rules::default());
        assert!(idle.last < good.last, "{} vs {}", idle.last, good.last);
        let slack = haul(
            |g, p| {
                if g.ph == Phase::Haul {
                    let (k, off) = nearest(g.c);
                    if (off - 0.8).abs() < 1.0 / 120.0 {
                        p.add(k, 0, judge(off).worth());
                    }
                }
            },
            Rules::default(),
        );
        assert!(slack.last < idle.last, "{} vs {}", slack.last, idle.last);
        let ragged = haul(
            on_time,
            Rules {
                in_time: false,
                even: true,
            },
        );
        assert!(ragged.last < good.last);
    }

    #[test]
    fn a_second_pull_in_a_beat_slackens() {
        let mut p = Pulls::default();
        p.add(4, 1, 1.0);
        assert_eq!(p.worth(4, 1), 1.0);
        p.add(4, 1, 1.0);
        assert!(p.worth(4, 1) < 0.0);
        p.add(9, 7, 1.0);
        assert_eq!(p.worth(9, 7), 0.0);
    }

    #[test]
    fn junk_games_are_refused() {
        let mut g = Game::opening();
        g.f = f32::NAN;
        assert!(g.clone().checked().is_none());
        g.f = 0.5;
        g.c = 1e9;
        assert!(g.checked().is_none());
        assert!(Game::opening().checked().is_some());
    }
}
