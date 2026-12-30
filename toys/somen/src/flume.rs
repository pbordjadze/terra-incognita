//! The flume (SOURCES.md): split bamboo on a slope, cold water running down it, sōmen dropped in at the top
//! in bundles, four guests along it with chopsticks, and a tub at the foot for what nobody caught.
//!
//! The water's speed follows the slope as a channel's does: with the same water let in, Manning's formula
//! gives a wide channel's speed as the slope to the power 0.3 (`water_speed`). A noodle rides a little slower
//! than the water and each strand a little differently, so a bundle strings out as it goes. A guest's
//! chopsticks snap at whatever passes within reach; the faster it goes, the less time it spends there and
//! the likelier it slips through (`catch_rate`, drawn: no study measures chopsticks). A round is five bundles,
//! each asked for by the guest with the emptiest bowl: rush it past the others, slow it for them.

/// The flume's length (m) and the slopes it can be set to (degrees): as it was held, and the two ends.
pub const LENGTH: f64 = 12.0;
pub const FLAT: f64 = 0.15;
pub const HELD: f64 = 6.0;
pub const STEEP: f64 = 13.0;
/// Where the bundles drop in and where the four guests reach, as fractions along the flume.
pub const DROP: f64 = 0.035;
pub const GUESTS: usize = 4;
pub const AT: [f64; GUESTS] = [0.25, 0.44, 0.63, 0.82];
/// Half the stretch a guest's chopsticks reach (a fraction of the flume: 0.54 m).
pub const REACH: f64 = 0.045;
/// Strands a bundle, strands the flume holds at once, bundles a round, players whose trays are kept.
pub const STRANDS: usize = 16;
pub const MAX: usize = 112;
pub const BUNDLES: usize = 5;
pub const PLAYERS: usize = 4;
/// A guest snaps the chopsticks this often (s) while noodles are in reach.
pub const SNAP: f64 = 0.38;
/// Speeds (m/s) above which chopsticks catch nothing, and the rate (per second) a strand is caught when slow.
pub const SLIP: f64 = 1.9;
const GRIP: f64 = 4.0;
/// A caught strand is carried up to the mouth over this long (s).
pub const LIFT: f64 = 0.7;
/// How long a round's tray is shown in the middle (s), and from when a move starts the next round.
pub const SHOWN: f64 = 4.6;
pub const NEXT_AFTER: f64 = 2.2;
/// The gap after a bundle is done before the next is dropped (s): the asker's bow, the bowl set down.
const GAP: f64 = 1.3;
/// How much of a bundle must reach the guest who asked for their bowl to go on the player's stack.
pub const BOWL: f32 = 0.4;

/// The bowls a round's fills put on the stack: one for each bundle that fed its asker.
pub fn bowls(fills: &[f32]) -> usize {
    fills.iter().filter(|f| **f >= BOWL).count()
}

/// The rules, as the switches name them.
pub const RULES: [&str; 3] = [
    "Steeper runs faster",
    "Fast noodles slip through",
    "Bundles string out",
];

/// The water's speed (m/s) at a slope (degrees): v ∝ S^0.3, S the slope's sine (Manning, a wide channel
/// carrying the same water). With the first rule off, it runs at one speed however the flume lies.
pub fn water_speed(deg: f64, steeper_faster: bool) -> f64 {
    if !steeper_faster {
        return 1.6;
    }
    let s = deg.clamp(0.01, 30.0).to_radians().sin();
    4.6 * s.powf(0.3)
}

/// How fast a strand within reach is caught (per second) at a speed (m/s): drawn, not measured.
pub fn catch_rate(v: f64, slip_through: bool) -> f64 {
    if !slip_through {
        return GRIP * 0.8;
    }
    let k = (1.0 - v.abs() / SLIP).max(0.0);
    GRIP * k * k.sqrt()
}

/// The slope (degrees) a control of -1 (flattest) .. 0 (as held) .. 1 (steepest) sets.
pub fn slope_of(u: f64) -> f64 {
    let u = if u.is_finite() {
        u.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    if u < 0.0 {
        HELD + (HELD - FLAT) * u
    } else {
        HELD + (STEEP - HELD) * u
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where {
    Flowing,
    /// Caught by a guest at a time (flume s), carried up.
    Caught(usize, f64),
}

#[derive(Clone, Copy, Debug)]
pub struct Strand {
    pub s: f64,
    pub v: f64,
    /// Its own share of the water's speed, and a phase for its curl.
    pub k: f64,
    pub curl: f64,
    pub bundle: u32,
    pub at: Where,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Guest {
    /// Strands eaten, ever; the next snap (flume s); snaps made and the last one's catch.
    pub eaten: u32,
    pub next_snap: f64,
    pub snaps: u32,
    pub last_snap: f64,
    pub last_caught: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    pub player: usize,
    /// How much of each bundle reached the guest who asked for it, 0..1.
    pub fills: [f32; BUNDLES],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Nobody's round: the flume runs itself.
    Free,
    /// A player's round, at its bundle.
    Playing(usize),
    /// The round's tray shown, since (flume s).
    Shown(f64),
}

pub struct Flume {
    pub t: f64,
    pub slope: f64,
    pub water: f64,
    pub strands: [Option<Strand>; MAX],
    pub guests: [Guest; GUESTS],
    /// The newest bundle's number and its asker; when the next is due (None: when this one is done).
    pub bundle: u32,
    pub asker: usize,
    next_drop: Option<f64>,
    pub drops: u32,
    pub dropped_at: f64,
    /// Strands in the tub, ever, and this round; when the asker last got a mouthful that counted.
    pub tub: u32,
    pub missed: u32,
    pub cheered: f64,
    pub phase: Phase,
    pub player: Option<usize>,
    /// The round's bundles (their numbers) and what reached each asker.
    round_first: u32,
    /// Which guest asked for each of the round's bundles.
    pub asked: [usize; BUNDLES],
    pub fills: [f32; BUNDLES],
    pub marks: [Option<Mark>; PLAYERS],
    pub next: usize,
    pub rounds: u32,
    pub on: [bool; 3],
    seed: u64,
    /// When the bamboo was last knocked (a touch), so it rocks on its stand.
    pub knocked: f64,
    /// Bundles of the round done, when the last was, what reached its asker and who that was.
    pub settled: usize,
    pub settled_at: f64,
    pub last_fill: f32,
    pub last_asker: usize,
    /// Snaps that took some of a round's bundle by a guest who didn't ask for it (ever), the last one's time
    /// and taker.
    pub stolen: u32,
    pub stolen_at: f64,
    pub thief: usize,
}

impl Flume {
    pub fn new(seed: u64) -> Flume {
        let mut f = Flume {
            t: 0.0,
            slope: HELD,
            water: water_speed(HELD, true),
            strands: [None; MAX],
            guests: [Guest::default(); GUESTS],
            bundle: 0,
            asker: GUESTS - 1,
            next_drop: Some(0.2),
            drops: 0,
            dropped_at: -9.0,
            tub: 0,
            missed: 0,
            cheered: -9.0,
            phase: Phase::Free,
            player: None,
            round_first: 0,
            asked: [0; BUNDLES],
            fills: [0.0; BUNDLES],
            marks: [None; PLAYERS],
            next: 0,
            rounds: 0,
            on: [true; 3],
            seed: seed | 1,
            knocked: -9.0,
            settled: 0,
            settled_at: -9.0,
            last_fill: 0.0,
            last_asker: 0,
            stolen: 0,
            stolen_at: -9.0,
            thief: 0,
        };
        f.asker = f.emptiest();
        f
    }

    fn rand(&mut self) -> f64 {
        // xorshift64*
        let mut x = self.seed;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.seed = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The guest with the emptiest bowl (the first along wins a tie).
    fn emptiest(&self) -> usize {
        let mut best = 0;
        for g in 0..GUESTS {
            if self.guests[g].eaten < self.guests[best].eaten {
                best = g;
            }
        }
        best
    }

    /// Whether any strand of a bundle still runs in the flume.
    pub fn running(&self, bundle: u32) -> bool {
        self.strands
            .iter()
            .flatten()
            .any(|s| s.bundle == bundle && s.at == Where::Flowing)
    }

    /// Whether anything of a bundle is left: running, or caught and on its way up to a mouth.
    pub fn left(&self, bundle: u32) -> bool {
        self.strands.iter().flatten().any(|s| s.bundle == bundle)
    }

    /// Where the newest bundle's strands are, on average (None once none runs).
    pub fn lead(&self) -> Option<f64> {
        let (mut n, mut sum) = (0.0, 0.0);
        for s in self.strands.iter().flatten() {
            if s.bundle == self.bundle && s.at == Where::Flowing {
                n += 1.0;
                sum += s.s;
            }
        }
        (n > 0.0).then(|| sum / n)
    }

    fn drop_bundle(&mut self) {
        self.bundle = self.bundle.wrapping_add(1);
        self.drops = self.drops.wrapping_add(1);
        self.dropped_at = self.t;
        self.asker = self.emptiest();
        let spread = self.on[2];
        for _ in 0..STRANDS {
            let Some(slot) = self.strands.iter().position(|s| s.is_none()) else {
                break;
            };
            let k = if spread {
                0.84 + 0.14 * self.rand()
            } else {
                0.91
            };
            let s = DROP + (self.rand() - 0.5) * 0.02;
            let curl = self.rand() * std::f64::consts::TAU;
            self.strands[slot] = Some(Strand {
                s,
                v: 0.0,
                k,
                curl,
                bundle: self.bundle,
                at: Where::Flowing,
            });
        }
    }

    /// A player takes the flume: the next round begins, if none is being played.
    pub fn claim(&mut self) {
        match self.phase {
            Phase::Playing(_) => {}
            Phase::Shown(at) if self.t - at < NEXT_AFTER => {}
            _ => self.begin(),
        }
    }

    /// The next player's round, from its first bundle, dropped now.
    pub fn begin(&mut self) {
        let p = self.next % PLAYERS;
        self.player = Some(p);
        self.phase = Phase::Playing(0);
        self.fills = [0.0; BUNDLES];
        self.missed = 0;
        self.settled = 0;
        // fresh bowls for the guests
        for g in self.guests.iter_mut() {
            g.eaten = 0;
        }
        self.drop_bundle();
        self.round_first = self.bundle;
        self.asked[0] = self.asker;
        self.next_drop = None;
    }

    /// One step: the slope set by a control (-1 flattest .. 1 steepest), `dt` seconds.
    pub fn step(&mut self, dt: f64, u: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        let target = slope_of(u);
        // the flume swings on its stand quickly but not at once
        self.slope += (target - self.slope) * (1.0 - (-dt / 0.12).exp());
        let v = water_speed(self.slope, self.on[0]);
        self.water += (v - self.water) * (1.0 - (-dt / 0.2).exp());
        self.flow(dt);
        self.snap();
        self.lift();
        self.serve();
    }

    fn flow(&mut self, dt: f64) {
        let w = self.water;
        let mut into_tub = 0;
        for slot in self.strands.iter_mut() {
            let Some(s) = slot else { continue };
            if s.at != Where::Flowing {
                continue;
            }
            s.v += (w * s.k - s.v) * (1.0 - (-dt / 0.35).exp());
            s.s += s.v * dt / LENGTH;
            s.curl += dt * (1.0 + s.v);
            if s.s >= 1.0 {
                into_tub += 1;
                *slot = None;
            }
        }
        self.tub = self.tub.wrapping_add(into_tub);
        self.missed = self.missed.saturating_add(into_tub);
    }

    fn snap(&mut self) {
        for g in 0..GUESTS {
            let near = |s: &Strand| s.at == Where::Flowing && (s.s - AT[g]).abs() < REACH;
            if !self.strands.iter().flatten().any(near) {
                // the chopsticks wait, poised, a moment for what comes into reach
                self.guests[g].next_snap = self.guests[g].next_snap.max(self.t + 0.12);
                continue;
            }
            if self.t < self.guests[g].next_snap {
                continue;
            }
            let mut caught = 0;
            let mut took = false;
            for i in 0..MAX {
                let Some(s) = self.strands[i] else { continue };
                if !near(&s) || caught >= 6 {
                    continue;
                }
                let p = 1.0 - (-catch_rate(s.v, self.on[1]) * SNAP).exp();
                if self.rand() < p {
                    self.strands[i] = Some(Strand {
                        at: Where::Caught(g, self.t),
                        ..s
                    });
                    caught += 1;
                    let b = s.bundle.wrapping_sub(self.round_first) as usize;
                    took |= matches!(self.phase, Phase::Playing(_))
                        && b < BUNDLES
                        && g != self.asked[b % BUNDLES];
                }
            }
            if took {
                // the asker's noodles in someone else's chopsticks: the loss shows the moment they're taken
                self.stolen = self.stolen.wrapping_add(1);
                self.stolen_at = self.t;
                self.thief = g;
            }
            let gu = &mut self.guests[g];
            gu.snaps = gu.snaps.wrapping_add(1);
            gu.last_snap = self.t;
            gu.last_caught = caught;
            gu.next_snap = self.t + SNAP;
        }
    }

    fn lift(&mut self) {
        for i in 0..MAX {
            let Some(s) = self.strands[i] else { continue };
            let Where::Caught(g, at) = s.at else { continue };
            if self.t - at < LIFT {
                continue;
            }
            self.strands[i] = None;
            self.guests[g].eaten = self.guests[g].eaten.wrapping_add(1);
            if let Phase::Playing(_) = self.phase {
                let b = s.bundle.wrapping_sub(self.round_first) as usize;
                if b < BUNDLES && g == self.asked[b % BUNDLES] {
                    self.fills[b] = (self.fills[b] + 1.0 / STRANDS as f32).min(1.0);
                    self.cheered = self.t;
                }
            }
        }
    }

    /// The server: the next bundle once the last is done; a round's end when its five are.
    fn serve(&mut self) {
        if let Phase::Shown(at) = self.phase {
            if self.t - at > SHOWN {
                self.phase = Phase::Free;
                self.player = None;
            }
        }
        if self.left(self.bundle) {
            return;
        }
        let Some(due) = self.next_drop else {
            self.next_drop = Some(self.t + GAP);
            self.settle();
            return;
        };
        if self.t < due {
            return;
        }
        match self.phase {
            Phase::Playing(b) if b + 1 >= BUNDLES => {
                self.end_round();
                self.next_drop = Some(self.t + SHOWN);
            }
            Phase::Playing(b) => {
                self.phase = Phase::Playing(b + 1);
                self.drop_bundle();
                self.asked[b + 1] = self.asker;
                self.next_drop = None;
            }
            _ => {
                // nobody's round: the tub's heap is lifted out a little at a time
                self.missed -= self.missed / 3;
                self.drop_bundle();
                self.next_drop = None;
            }
        }
    }

    /// The newest bundle is done: what reached its asker is known (their bow, their bowl to the stack).
    fn settle(&mut self) {
        if let Phase::Playing(b) = self.phase {
            let b = b.min(BUNDLES - 1);
            self.settled = b + 1;
            self.settled_at = self.t;
            self.last_fill = self.fills[b];
            self.last_asker = self.asked[b];
        }
    }

    fn end_round(&mut self) {
        let p = self.player.unwrap_or(self.next) % PLAYERS;
        self.marks[p] = Some(Mark {
            player: p,
            fills: self.fills,
        });
        self.next = (p + 1) % PLAYERS;
        self.rounds = self.rounds.wrapping_add(1);
        self.phase = Phase::Shown(self.t);
    }

    /// How a good hand would set the flume now (-1 .. 1): rush the newest bundle past the others, slow it
    /// for the guest who asked. The flume plays itself so while nobody's round is on.
    pub fn pilot(&self) -> f64 {
        let Some(lead) = self.lead() else {
            return 0.0;
        };
        let to = AT[self.asker];
        if lead < to - REACH - 0.16 {
            0.8
        } else {
            -1.0
        }
    }

    /// The slope the flume is drawn at: its own, rocking a moment after a knock.
    pub fn shown(&self) -> f64 {
        let age = self.t - self.knocked;
        if (0.0..0.6).contains(&age) {
            self.slope + 1.4 * (-age * 7.0).exp() * (age * 38.0).sin()
        } else {
            self.slope
        }
    }

    pub fn clear_marks(&mut self) {
        self.marks = [None; PLAYERS];
        self.next = 0;
    }

    /// The round's score so far, 0..BUNDLES.
    pub fn score(&self) -> f32 {
        self.fills.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays one whole round with a control chosen each step, and returns what it scored.
    fn round(seed: u64, how: impl Fn(&Flume) -> f64) -> f32 {
        let mut f = Flume::new(seed);
        for _ in 0..300 {
            f.step(1.0 / 30.0, 0.0);
        }
        f.begin();
        for _ in 0..(30 * 150) {
            let u = how(&f);
            f.step(1.0 / 30.0, u);
            if let Phase::Shown(_) = f.phase {
                eprintln!(
                    "{:.1}s {:?} {:?}",
                    f.t - 10.0,
                    f.marks[0].map(|m| m.fills),
                    f.guests.map(|g| g.eaten)
                );
                return f.marks[0].map(|m| bowls(&m.fills) as f32).unwrap_or(-1.0);
            }
        }
        -1.0
    }

    #[test]
    fn steeper_runs_faster_and_fast_slips_through() {
        assert!(water_speed(STEEP, true) > water_speed(HELD, true));
        assert!(water_speed(HELD, true) > water_speed(FLAT, true));
        assert!(water_speed(HELD, true) > SLIP);
        assert!(water_speed(FLAT, true) < SLIP * 0.6);
        assert_eq!(catch_rate(water_speed(HELD, true), true), 0.0);
        assert!(catch_rate(water_speed(FLAT, true), true) > 1.0);
    }

    #[test]
    fn an_untouched_round_scores_little_and_a_good_hand_much() {
        let mut idle = 0.0;
        let mut flat = 0.0;
        let mut good = 0.0;
        for seed in 1..6 {
            let i = round(seed, |_| 0.0);
            let f = round(seed, |_| -1.0);
            let g = round(seed, |f| f.pilot());
            assert!(i >= 0.0 && f >= 0.0 && g >= 0.0, "a round never ended");
            idle += i;
            flat += f;
            good += g;
        }
        eprintln!("idle {idle} flat {flat} good {good} (bowls of 25)");
        assert!(idle < 1.0, "idle {idle}");
        assert!(good > flat * 2.0, "good {good} flat {flat}");
        assert!(good >= 20.0, "good {good}");
    }

    #[test]
    fn nothing_runs_away() {
        let mut f = Flume::new(9);
        for i in 0..(30 * 600) {
            let u = ((i as f64) * 0.013).sin() * 1.3;
            f.step(if i % 97 == 0 { f64::NAN } else { 1.0 / 30.0 }, u);
            if i % 900 == 0 {
                f.claim();
            }
        }
        assert!(f.slope.is_finite() && f.water.is_finite());
        assert!(f
            .strands
            .iter()
            .flatten()
            .all(|s| s.s.is_finite() && s.s < 1.01));
    }
}
