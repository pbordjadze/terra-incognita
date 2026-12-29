//! The goes: a day's boats to get up and down the stairs before dusk, without running the long pound
//! into its mud. Each go is set by seed from the ones before (more boats, both ways, a dry summer as
//! you win), and searched (`solve.rs`) so that it can be done, in a number of taps that suits it.
//! A go ends won (every boat through), in the mud (the pound run too low) or at dusk; the evening
//! plays out, the night falls and the keepers set the flight for the morning's boats.

use crate::boats::{Boat, Boats};
use crate::flight::{h, Flight, CHAMBERS, FILL, MUD, REGIONS, RISE};
use crate::solve::{pattern, Disc, Found, Outcome, Search, MAX_BOATS};

/// How a go ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Won,
    Mud,
    Dusk,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Playing,
    /// the end playing out, `t` seconds in
    Ending {
        end: End,
        t: f64,
    },
    /// dark, `t` seconds in, the flight being set for the morning
    Night {
        t: f64,
    },
}

/// Seconds the end plays out, and the night.
pub const ENDING: f64 = 7.0;
pub const NIGHT: f64 = 3.0;

/// A go as set: the flight's levels, the pound's, the boats and what the search found.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub levels: [f64; CHAMBERS],
    pub pound: f64,
    pub boats: [(i8, usize); MAX_BOATS],
    pub n: usize,
    pub dry: bool,
    pub found: Found,
    /// a gate whose paddles are already up as the go opens (the first go)
    pub running: Option<usize>,
}

impl Plan {
    /// The first go: one barque half way up, its chamber filling as the toy opens.
    pub fn first() -> Plan {
        let mut levels = [0.0; CHAMBERS];
        for (k, v) in levels.iter_mut().enumerate() {
            *v = h(k + 1);
        }
        // chamber 3 empty, the boat in it, the full one above about to share
        levels[2] = h(2);
        let mut boats = [(0, 0); MAX_BOATS];
        boats[0] = (1, 3);
        Plan {
            levels,
            pound: RISE,
            boats,
            n: 1,
            dry: false,
            found: Found {
                taps: 5,
                water: 1.0,
            },
            running: Some(3),
        }
    }

    /// When nothing better is found: one barque up a flight made ready for it.
    fn plain(dir: i8) -> Plan {
        let mut full = [dir > 0; CHAMBERS];
        full[0] = false;
        let z = pattern(full);
        let mut boats = [(0, 0); MAX_BOATS];
        boats[0] = (dir, if dir > 0 { 0 } else { REGIONS - 1 });
        Plan {
            levels: z.map(|v| v as f64),
            pound: RISE,
            boats,
            n: 1,
            dry: false,
            found: Found {
                taps: 9,
                water: 1.0,
            },
            running: None,
        }
    }

    /// Seconds from morning to dusk: room for the taps it needs, less as you get better.
    pub fn day(&self, wins: u32) -> f64 {
        let slack = [2.0, 2.0, 1.8, 1.6, 1.45][wins.min(4) as usize];
        22.0 + self.found.taps as f64 * 4.5 * slack + self.n as f64 * 4.0
    }

    /// The long pound's water above its mud, in chambers' steps, for this go.
    fn headroom(&self, wins: u32) -> f64 {
        let slack =
            [4.0, 4.0, 3.0, 2.5, 2.0][wins.min(4) as usize] - if self.dry { 0.5 } else { 0.0 };
        self.found.water as f64 + slack
    }
}

/// A small seeded generator (splitmix64).
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn unit(&mut self) -> f64 {
        (self.draw() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize % n.max(1)
    }
}

/// Setting the next go: candidates tried one after another, each searched a slice at a time.
pub struct Maker {
    rng: Rng,
    wins: u32,
    tries: u32,
    trying: Option<(Search, Plan)>,
    pub made: Option<Plan>,
}

impl Maker {
    pub fn new(seed: u64, wins: u32) -> Maker {
        Maker {
            rng: Rng(seed),
            wins,
            tries: 0,
            trying: None,
            made: None,
        }
    }

    /// The taps a go at this stage should need.
    fn range(&self) -> (u32, u32) {
        match self.wins {
            0 => (5, 10),
            1 => (6, 14),
            2 => (8, 15),
            3 => (8, 16),
            _ => (10, 18),
        }
    }

    fn candidate(&mut self) -> Plan {
        let w = self.wins;
        let r = &mut self.rng;
        let (ups, downs) = match w {
            0 => {
                if r.unit() < 0.5 {
                    (1, 0)
                } else {
                    (0, 1)
                }
            }
            // from the second go, boats both ways: which goes first is the puzzle
            1 => (1, 1),
            2 => [(1, 1), (2, 0), (0, 2), (2, 1)][r.below(4)],
            3 => [(1, 1), (2, 0), (0, 2)][r.below(3)],
            _ => [(1, 1), (2, 1), (1, 2), (3, 0), (0, 3), (2, 0)][r.below(6)],
        };
        let dry = match w {
            0..=2 => false,
            3 => r.unit() < 0.3,
            _ => r.unit() < 0.5,
        };
        // the flight as the keepers left it: ready for the way most boats go, with some chambers off
        let mut full = [ups >= downs; CHAMBERS];
        if ups >= downs {
            full[0] = false;
        }
        let flips = match w {
            0 | 1 => r.below(2),
            2 => r.below(3),
            _ => 1 + r.below(3),
        };
        for _ in 0..flips {
            let k = r.below(CHAMBERS);
            full[k] = !full[k];
        }
        let levels = pattern(full).map(|v| v as f64);
        let mut boats = [(0, 0); MAX_BOATS];
        let mut n = 0;
        for _ in 0..ups {
            boats[n] = (1, 0);
            n += 1;
        }
        for _ in 0..downs {
            boats[n] = (-1, REGIONS - 1);
            n += 1;
        }
        // sometimes one is already on the stairs
        if n > 0 && r.unit() < 0.3 {
            let k = 1 + r.below(CHAMBERS);
            boats[r.below(n)].1 = k;
        }
        Plan {
            levels,
            pound: RISE,
            boats,
            n,
            dry,
            found: Found {
                taps: 0,
                water: 0.0,
            },
            running: None,
        }
    }

    /// Works on it for up to `budget` positions; `made` holds the go once set.
    pub fn step(&mut self, budget: usize) {
        if self.made.is_some() {
            return;
        }
        if self.tries > 40 {
            let dir = if self.rng.unit() < 0.5 { 1 } else { -1 };
            self.made = Some(Plan::plain(dir));
            return;
        }
        let (lo, hi) = self.range();
        if self.trying.is_none() {
            self.tries += 1;
            let plan = self.candidate();
            let mut d = Disc::new(plan.levels.map(|v| v as f32), RISE as f32);
            let mut used = [false; REGIONS];
            for &(dir, r) in &plan.boats[..plan.n] {
                // one boat to a chamber
                if r != 0 && r != REGIONS - 1 && std::mem::replace(&mut used[r], true) {
                    return;
                }
                d.add(dir, r);
            }
            self.trying = Some((Search::new(d, hi + 1, 60_000), plan));
        }
        let Some((search, plan)) = self.trying.as_mut() else {
            return;
        };
        match search.step(budget) {
            Outcome::Working => {}
            Outcome::Failed => self.trying = None,
            Outcome::Solved(f) => {
                let mut plan = *plan;
                self.trying = None;
                if f.taps >= lo && f.taps <= hi {
                    plan.found = f;
                    self.made = Some(plan);
                }
            }
        }
    }
}

pub struct Game {
    pub go: u32,
    pub wins: u32,
    pub seed: u64,
    pub phase: Phase,
    /// seconds into the go, and when its dusk comes
    pub t: f64,
    pub dusk: f64,
    pub dry: bool,
    pub plan: Plan,
    maker: Option<Maker>,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let plan = Plan::first();
        Game {
            go: 0,
            wins: 0,
            seed,
            phase: Phase::Playing,
            t: 0.0,
            dusk: plan.day(0),
            dry: false,
            plan,
            maker: None,
        }
    }

    /// Lays a go's flight and boats out.
    pub fn begin(&mut self, plan: Plan, flight: &mut Flight, boats: &mut Boats) {
        self.plan = plan;
        self.dry = plan.dry;
        self.t = 0.0;
        self.dusk = plan.day(self.wins);
        let pound = (MUD + plan.headroom(self.wins) * FILL + 0.02).min(RISE);
        flight.set(&plan.levels, pound);
        flight.feed = if plan.dry { FILL / 120.0 } else { FILL / 30.0 };
        *boats = Boats::default();
        for (i, &(dir, r)) in plan.boats[..plan.n].iter().enumerate() {
            let mut b = Boat::new(dir, r, ((self.go as usize * 7 + i * 3) % 10) as f64 / 10.0);
            b.alpha = if plan.running.is_some() { 1.0 } else { 0.0 };
            boats.add(b);
        }
        if let Some(g) = plan.running {
            flight.tap(g);
            flight.events.clear();
        }
        self.phase = Phase::Playing;
    }

    /// The light: 0 morning to 1 at dusk, on past it as the end plays out.
    pub fn sun(&self) -> f64 {
        match self.phase {
            Phase::Playing => (self.t / self.dusk).min(1.0),
            Phase::Ending { end, t } => {
                // dusk: the sun goes down behind the mountain; a won day or the mud: it stands, then dims
                if end == End::Dusk {
                    1.0 + 0.15 * (t / ENDING).min(1.0)
                } else {
                    (self.t / self.dusk).min(1.0)
                }
            }
            Phase::Night { .. } => 1.2,
        }
    }

    /// How dark: 0 day, 1 night.
    pub fn night(&self) -> f64 {
        match self.phase {
            Phase::Playing => ((self.t / self.dusk - 0.88) / 0.12).clamp(0.0, 1.0) * 0.35,
            Phase::Ending { t, end } => {
                // dusk falls into a starry night; a won day into the fireworks' dark; the mud in daylight
                let (from, to) = match end {
                    End::Dusk => (0.35, 0.85),
                    End::Won => (0.1, 0.6),
                    End::Mud => (0.0, 0.3),
                };
                from + (to - from) * (t / ENDING).powi(2)
            }
            Phase::Night { t } => {
                let u = t / NIGHT;
                if u < 0.6 {
                    1.0
                } else {
                    1.0 - (u - 0.6) / 0.4
                }
            }
        }
    }

    /// A finger: during the play it's the flight's; during an end it hurries the night on.
    pub fn hurry(&mut self) {
        if let Phase::Ending { end, t } = self.phase {
            if t > 1.5 {
                self.phase = Phase::Ending {
                    end,
                    t: t.max(ENDING - 0.6),
                };
            }
        }
    }

    pub fn playing(&self) -> bool {
        self.phase == Phase::Playing
    }

    pub fn run(&mut self, flight: &mut Flight, boats: &mut Boats, dt: f64) {
        match self.phase {
            Phase::Playing => {
                self.t += dt;
                let end = if boats.all_through() {
                    Some(End::Won)
                } else if flight.pound() < MUD {
                    Some(End::Mud)
                } else if self.t > self.dusk {
                    Some(End::Dusk)
                } else {
                    None
                };
                if let Some(end) = end {
                    if end == End::Won {
                        self.wins += 1;
                    }
                    self.phase = Phase::Ending { end, t: 0.0 };
                    self.go += 1;
                    let seed = self.seed ^ (self.go as u64).wrapping_mul(0x2545_F491_4F6C_DD1D);
                    self.maker = Some(Maker::new(seed, self.wins));
                }
            }
            Phase::Ending { end, t } => {
                let t = t + dt;
                self.phase = if t >= ENDING {
                    Phase::Night { t: 0.0 }
                } else {
                    Phase::Ending { end, t }
                };
            }
            Phase::Night { t } => {
                let t = t + dt;
                self.phase = Phase::Night { t };
                let made = self.maker.as_ref().and_then(|m| m.made);
                if t >= NIGHT * 0.6 {
                    if let Some(plan) = made {
                        self.maker = None;
                        self.begin(plan, flight, boats);
                    } else if t > NIGHT * 3.0 || self.maker.is_none() {
                        self.maker = None;
                        self.begin(Plan::plain(1), flight, boats);
                    }
                }
            }
        }
        if let Some(m) = self.maker.as_mut() {
            m.step(700);
        }
    }

    /// How near the long pound is to its mud while the go is played: 0 more than two lockfuls and a half
    /// above it, 1 at it (the herons come looking).
    pub fn danger(&self, flight: &Flight) -> f64 {
        if !self.playing() {
            return 0.0;
        }
        ((MUD + 2.5 * FILL - flight.pound()) / (2.5 * FILL)).clamp(0.0, 1.0)
    }

    /// Whether the boats waiting in the long pound sit in its mud.
    pub fn mud(&self, flight: &Flight) -> f64 {
        ((MUD + 0.3 - flight.pound()) / 0.3).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_sets_a_go() {
        for wins in 0..6 {
            for seed in 1..6u64 {
                let mut m = Maker::new(seed * 977 + wins as u64, wins);
                let mut n = 0;
                while m.made.is_none() {
                    m.step(2000);
                    n += 1;
                    assert!(n < 20_000, "wins {wins} seed {seed} never set");
                }
                let p = m.made.unwrap();
                assert!(p.found.taps <= 18, "{p:?}");
            }
        }
    }

    #[test]
    fn a_go_left_alone_ends_and_the_next_begins() {
        let mut g = Game::new(3);
        let mut f = Flight::new();
        let mut b = Boats::default();
        g.begin(Plan::first(), &mut f, &mut b);
        let mut t = 0.0;
        while g.go == 0 && t < 400.0 {
            f.run(&mut b, 1.0 / 30.0);
            g.run(&mut f, &mut b, 1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        assert_eq!(g.go, 1);
        let mut t = 0.0;
        while !g.playing() && t < 60.0 {
            f.run(&mut b, 1.0 / 30.0);
            g.run(&mut f, &mut b, 1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        assert!(g.playing(), "the next go began");
        assert!(b.live().count() >= 1);
    }
}

#[cfg(test)]
mod play {
    use super::*;

    /// A player who taps the next gate of whichever boat is resting: the first go is won well before dusk.
    #[test]
    fn a_player_wins_the_first_go() {
        let mut g = Game::new(3);
        let mut f = Flight::new();
        let mut b = Boats::default();
        g.begin(Plan::first(), &mut f, &mut b);
        let mut t = 0.0;
        let mut last = -10.0;
        while g.playing() && t < 300.0 {
            let dt = 1.0 / 30.0;
            f.run(&mut b, dt);
            g.run(&mut f, &mut b, dt);
            t += dt;
            if t - last > 1.0 && !f.busy() {
                if let Some(gate) = b.live().find(|x| x.resting()).and_then(|x| x.gate()) {
                    if f.head(gate).abs() > 0.05 {
                        eprintln!("t={t:.1} tap {gate}");
                        f.tap(gate);
                        last = t;
                    }
                }
            }
        }
        eprintln!("ended at {t:.1} of {:.1}: {:?}", g.dusk, g.phase);
        assert!(matches!(g.phase, Phase::Ending { end: End::Won, .. }));
    }
}

#[cfg(test)]
mod morning {
    use super::*;

    /// The next go's boats are all to be seen once the morning has come, wherever they lie.
    #[test]
    fn the_next_goes_boats_show() {
        let mut g = Game::new(3);
        let mut f = Flight::new();
        let mut b = Boats::default();
        g.begin(Plan::first(), &mut f, &mut b);
        let mut m = Maker::new(77, 1);
        while m.made.is_none() {
            m.step(700);
        }
        let mut plan = m.made.unwrap();
        plan.boats[0] = (1, 1);
        plan.levels[0] = 0.0;
        plan.n = 1;
        plan.running = None;
        g.begin(plan, &mut f, &mut b);
        for _ in 0..120 {
            f.run(&mut b, 1.0 / 30.0);
            g.run(&mut f, &mut b, 1.0 / 30.0);
        }
        for x in b.live() {
            eprintln!(
                "{} {} {:?} {:.2} {:.1}",
                x.dir, x.region, x.state, x.alpha, x.s
            );
            assert!(x.finished() || x.alpha > 0.9);
        }
    }
}
