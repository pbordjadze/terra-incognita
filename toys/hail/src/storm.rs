//! The storm and its stone, in real units, its time pressed (SOURCES.md). A thunderstorm over the tea
//! estates of Kericho: its updraft is strongest in its core and in the middle of the cloud, weak at its
//! edges, where the air sinks; it grows for half a minute and then dies. A stone hangs where the updraft
//! is as fast as it falls, and falls faster the bigger it is (NSSL's fall speeds), so the updraft that
//! carried it as a pellet cannot hold it as a stone. It grows by catching the supercooled water in the
//! cloud between the freezing level and about -40 °C: where the water is thick and the air not too cold,
//! the water freezes slowly and the ice is clear ("wet growth"); where it is thin or colder, it freezes
//! at once, trapping air, and the ice is white ("dry growth"). The rings are where it changed from one to
//! the other: the cloud it crossed, not trips up and down (Eos, 2025; NSSL). Below the freezing level it
//! melts. The storm moves through the air round it, so a wind blows across it, stronger aloft, and carries
//! a stone no one steers out of the updraft: it falls small. A tilt or a finger moves it back across the
//! storm; a stone kept low in the core and lifted to its edge as it rides up into the cold grows biggest.

/// Where the ground is, km above the sea: the estates lie at 6,500 to 7,000 ft (Henderson, 1975).
pub const GROUND: f64 = 2.1;
/// The top of the picture, km.
pub const TOP: f64 = 13.2;
/// Half the picture's width, km.
pub const HALF: f64 = 2.4;
/// Seconds of the storm a second of the toy (a cell's half hour in under a minute).
pub const PRESS: f64 = 45.0;
/// The stone's growth sped up again, beyond the time pressed, so a round shows a stone (the toy's own).
const GROW: f64 = 2.0;
/// The updraft core's width (km, a Gaussian's) and its strongest (m/s).
const SIGMA: f64 = 0.85;
const W_MAX: f64 = 26.0;
/// How fast the air sinks round the core (m/s) and how fast a tilt can carry the stone across (m/s).
const SINK: f64 = 4.0;
const STEER: f64 = 14.0;
/// The air's temperature at the ground (°C, an afternoon at Kericho) and its fall with height (°C/km).
const T_GROUND: f64 = 21.0;
const LAPSE: f64 = 6.5;
/// The cloud's base, km.
pub const BASE: f64 = 4.0;
/// A stone's first size (cm): an embryo of graupel.
pub const EMBRYO: f64 = 0.5;
/// How long a stone lies on the tea before the next round (s).
pub const LIE: f64 = 5.4;
/// Rings a stone keeps (more are merged into their neighbours).
pub const RINGS: usize = 24;
/// Players whose stones are kept.
pub const PLAYERS: usize = 4;
/// When the updraft dies, seconds into a round (it starts and ends there): a stone kept in the core lasts
/// till then, one left alone falls in seconds.
const DIES: (f64, f64) = (30.0, 46.0);
/// How far the updraft's core wanders from the middle (km) and how fast (radians a second).
const WANDER: (f64, f64) = (1.35, 0.30);
/// The storm-relative wind aloft (m/s).
const SHEAR: f64 = 7.0;
/// A ring thinner than this (cm) changes its kind rather than starting another.
const THIN: f64 = 0.05;

pub const RULES: [&str; 3] = [
    "Bigger stones fall faster",
    "Wet growth freezes clear",
    "The updraft wanders",
];

/// One ring of ice: its outer radius (cm) and whether it froze clear.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ring {
    pub r: f32,
    pub clear: bool,
}

/// A stone's rings, innermost first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rings {
    pub ring: [Ring; RINGS],
    pub n: usize,
}

impl Default for Rings {
    fn default() -> Rings {
        let mut r = Rings {
            ring: [Ring::default(); RINGS],
            n: 1,
        };
        r.ring[0] = Ring {
            r: (EMBRYO * 0.5) as f32,
            clear: false,
        };
        r
    }
}

impl Rings {
    pub fn all(&self) -> &[Ring] {
        &self.ring[..self.n]
    }
    /// The stone grew to radius `r` (cm), freezing clear or white: the outer ring grows, or a new one
    /// begins where the kind changed. Says whether a ring began.
    pub fn grow(&mut self, r: f32, clear: bool) -> bool {
        let n = self.n;
        let inner = if n > 1 { self.ring[n - 2].r } else { 0.0 };
        let last = &mut self.ring[n - 1];
        if last.clear == clear {
            last.r = last.r.max(r);
            return false;
        }
        if (last.r - inner) < THIN as f32 && n > 1 {
            // too thin to show: it was this kind all along
            last.clear = clear;
            last.r = last.r.max(r);
            return false;
        }
        if n == RINGS {
            // the two thinnest neighbours merge (the inner takes the outer's edge)
            let mut k = 1;
            let mut thinnest = f32::MAX;
            for i in 1..n - 1 {
                let w = self.ring[i].r - self.ring[i - 1].r;
                if w < thinnest {
                    thinnest = w;
                    k = i;
                }
            }
            let outer = self.ring[k + 1].r;
            self.ring.copy_within(k + 1..n, k);
            self.ring[k].r = outer.max(self.ring[k].r);
            self.n -= 1;
        }
        let n = self.n;
        self.ring[n] = Ring { r, clear };
        self.n += 1;
        true
    }
    /// The stone melted back to radius `r`: rings outside it go.
    pub fn melt(&mut self, r: f32) {
        while self.n > 1 && self.ring[self.n - 2].r >= r {
            self.n -= 1;
        }
        let n = self.n;
        self.ring[n - 1].r = r.min(self.ring[n - 1].r);
    }
    pub fn outer(&self) -> f32 {
        self.ring[self.n - 1].r
    }
}

/// A kept stone: whose, and its rings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub player: usize,
    pub rings: Rings,
    /// Its bulges' seed (the round it grew in), so it keeps its shape.
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Flying,
    /// On the tea since this round time (s).
    Landed(f64),
}

pub struct Rng(pub u64);

impl Rng {
    pub fn uniform(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A drop of supercooled water riding the updraft (seen, not counted: the cloud's water is `water`).
#[derive(Clone, Copy, Default)]
pub struct Drop {
    pub x: f64,
    pub z: f64,
    pub s: f32,
}

pub const DROPS: usize = 140;

pub struct Storm {
    /// Seconds into this round, and the round's number.
    pub t: f64,
    pub round: u32,
    pub x: f64,
    pub z: f64,
    /// The stone's diameter, cm, and its rings.
    pub d: f64,
    pub rings: Rings,
    /// Whether it is catching water now, and whether that freezes clear.
    pub growing: bool,
    pub clear: bool,
    pub phase: Phase,
    /// The updraft's core (km across) and its own wander's phase.
    pub core: f64,
    wander: [f64; 2],
    /// Whose round it is (None: no one has steered it yet, and it isn't kept).
    pub player: Option<usize>,
    /// The next player's colour.
    pub next: usize,
    pub marks: [Option<Mark>; PLAYERS],
    pub on: [bool; 3],
    pub drops: [Drop; DROPS],
    /// Rings begun, stones landed (counters the sound and the haptics read).
    pub rings_begun: u32,
    pub landed: u32,
    rng: Rng,
}

pub fn temperature(z: f64) -> f64 {
    T_GROUND - LAPSE * (z - GROUND)
}

/// A hailstone's fall speed (m/s) for its diameter (cm): about 9 √D, as NSSL's 25 to 40 mph for 1 to
/// 1.75 in and 44 to 72 mph for 2 to 4 in.
pub fn fall_speed(d: f64) -> f64 {
    9.0 * d.max(0.0).sqrt()
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Storm {
    pub fn new(seed: u64) -> Storm {
        let mut s = Storm {
            t: 0.0,
            round: 0,
            x: 0.0,
            z: 6.0,
            d: EMBRYO,
            rings: Rings::default(),
            growing: false,
            clear: false,
            phase: Phase::Flying,
            core: 0.0,
            wander: [0.0, 0.0],
            player: None,
            next: 0,
            marks: [None; PLAYERS],
            on: [true; 3],
            drops: [Drop::default(); DROPS],
            rings_begun: 0,
            landed: 0,
            rng: Rng(seed | 1),
        };
        s.wander = [s.rng.uniform() * 6.3, s.rng.uniform() * 6.3];
        for i in 0..DROPS {
            s.drops[i] = s.new_drop(true);
        }
        s.begin();
        s
    }

    fn new_drop(&mut self, anywhere: bool) -> Drop {
        let x = self.core + (self.rng.uniform() - 0.5) * 2.0 * SIGMA * 1.6;
        let z = if anywhere {
            BASE + self.rng.uniform() * (TOP - BASE)
        } else {
            BASE + self.rng.uniform() * 0.6
        };
        Drop {
            x,
            z,
            s: 0.6 + 0.4 * self.rng.uniform() as f32,
        }
    }

    /// A new round: a pellet of graupel in the updraft's core, low in the cold cloud.
    pub fn begin(&mut self) {
        self.t = 0.0;
        self.round = self.round.wrapping_add(1);
        self.x = self.core + (self.rng.uniform() - 0.5) * 0.4;
        self.z = 5.6 + self.rng.uniform() * 0.4;
        self.d = EMBRYO;
        self.rings = Rings::default();
        self.phase = Phase::Flying;
        self.player = None;
        self.growing = false;
    }

    /// The updraft's strength through the storm's life (m/s): it builds, holds, then dies, so every
    /// round ends on the tea.
    pub fn strength(&self) -> f64 {
        let t = self.t;
        let build = 0.75 + 0.25 * smooth(0.0, 4.0, t);
        let die = 1.0 - 0.85 * smooth(DIES.0, DIES.1, t);
        W_MAX * build * die
    }

    /// The vertical wind (m/s) at (x, z) km.
    pub fn updraft(&self, x: f64, z: f64) -> f64 {
        let g = (-((x - self.core) / SIGMA).powi(2)).exp();
        let s = ((z - GROUND) / (TOP - GROUND)).clamp(0.0, 1.0);
        let h = 0.2 + 0.8 * (std::f64::consts::PI * s.powf(0.75)).sin();
        self.strength() * h * g - SINK * (1.0 - g) * smooth(GROUND, BASE, z)
    }

    /// How fast the stone rises (m/s; falls, below 0): the updraft where it is, less its fall speed.
    pub fn net(&self) -> f64 {
        let vt = if self.on[0] {
            fall_speed(self.d)
        } else {
            fall_speed(EMBRYO)
        };
        self.updraft(self.x, self.z) - vt
    }

    /// The supercooled water (g/m³) at (x, z): thickest in the core, from the freezing level up to
    /// about -40 °C.
    pub fn water(&self, x: f64, z: f64) -> f64 {
        let g = (-((x - self.core) / SIGMA).powi(2)).exp();
        let t = temperature(z);
        let band = smooth(0.0, -6.0, t)
            * (1.0 - smooth(-28.0, -40.0, t))
            * smooth(BASE - 0.3, BASE + 0.3, z);
        // pockets richer and poorer in water, drifting through the cloud
        let a = (3.1 * z + 1.7 * x + 1.6 * self.t).sin() * (2.3 * z - 2.9 * x + 0.7 * self.t).sin();
        let pockets = 0.3 + 1.4 * (0.5 + 0.5 * a);
        (0.25 + 2.5 * g.powf(0.6)) * pockets * band * (self.strength() / W_MAX).sqrt()
    }

    /// The air blown out sideways at the top, under the anvil (m/s, outward from the core).
    pub fn outflow(&self, x: f64, z: f64) -> f64 {
        (x - self.core).signum() * 9.0 * smooth(10.8, 12.8, z)
    }

    /// The wind the storm moves through, relative to it (m/s across, from the east at every height and
    /// stronger aloft): it carries a stone no one steers out of the updraft, downwind.
    pub fn shear(&self, z: f64) -> f64 {
        -SHEAR * (0.4 + 0.6 * smooth(BASE, TOP, z))
    }

    fn wander(&mut self, dt: f64) {
        if !self.on[2] {
            self.core += (0.0 - self.core) * (1.0 - (-dt / 1.5).exp());
            return;
        }
        self.wander[0] += dt * WANDER.1;
        self.wander[1] += dt * WANDER.1 * 2.7;
        let want = WANDER.0 * (0.8 * self.wander[0].sin() + 0.2 * self.wander[1].sin());
        self.core += (want - self.core) * (1.0 - (-dt / 1.2).exp());
    }

    /// The storm `dt` seconds on (the toy's), the stone steered across by `steer` (-1 left .. 1 right).
    /// Says whether a round ended on the tea (the stone landed this step).
    pub fn step(&mut self, dt: f64, steer: f64) -> bool {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let steer = if steer.is_finite() { steer } else { 0.0 };
        if !(self.x.is_finite()
            && self.z.is_finite()
            && self.d.is_finite()
            && self.core.is_finite())
        {
            // nothing a frame can give should get here; if it does, a new pellet, not a NaN storm
            self.core = 0.0;
            self.begin();
        }
        self.t += dt;
        self.wander(dt);
        self.drops(dt);
        match self.phase {
            Phase::Flying => self.fly(dt, steer.clamp(-1.0, 1.0)),
            Phase::Landed(at) => {
                if self.t - at > LIE {
                    self.begin();
                }
                false
            }
        }
    }

    fn fly(&mut self, dt: f64, steer: f64) -> bool {
        let real = dt * PRESS;
        let net = self.net();
        let u = steer * STEER + self.outflow(self.x, self.z) + self.shear(self.z);
        self.x = (self.x + u * real / 1000.0).clamp(-HALF * 0.9, HALF * 0.9);
        // under the cloud, falling, nothing more happens to it but melting: that fall is pressed again
        let drop = if self.z < BASE && net < 0.0 { 2.0 } else { 1.0 };
        self.z = (self.z + net * real * drop / 1000.0).min(TOP);
        let t = temperature(self.z);
        let l = self.water(self.x, self.z);
        self.growing = false;
        if t < 0.0 && l > 0.05 {
            // wet growth where the stone can't freeze all it catches at once: warm, wet, big
            let limit = -(5.0 * l + 1.6 * self.d).clamp(2.0, 30.0);
            self.clear = self.on[1] && t > limit;
            let rho = if self.clear { 900.0 } else { 700.0 };
            let grow = 0.8 * l * 1e-3 * fall_speed(self.d) / (2.0 * rho) * 100.0;
            self.d += grow * real * GROW;
            self.growing = true;
            if self.rings.grow((self.d * 0.5) as f32, self.clear) {
                self.rings_begun = self.rings_begun.wrapping_add(1);
            }
        } else if t > 0.0 {
            self.d = (self.d - 0.0016 * t * real * GROW / PRESS).max(0.3);
            self.rings.melt((self.d * 0.5) as f32);
        }
        if self.z <= GROUND {
            self.z = GROUND;
            self.phase = Phase::Landed(self.t);
            self.landed = self.landed.wrapping_add(1);
            if let Some(p) = self.player {
                self.marks[p] = Some(Mark {
                    player: p,
                    rings: self.rings,
                    seed: self.round,
                });
                self.next = (p + 1) % PLAYERS;
            }
            return true;
        }
        false
    }

    fn drops(&mut self, dt: f64) {
        let real = dt * PRESS;
        for i in 0..DROPS {
            let d = self.drops[i];
            let w = self.updraft(d.x, d.z) - 1.5;
            let u = self.outflow(d.x, d.z);
            let mut n = Drop {
                x: d.x + u * real / 1000.0,
                z: d.z + w * real / 1000.0,
                ..d
            };
            if n.z > TOP + 0.3 || n.z < BASE - 0.2 || n.x.abs() > HALF * 1.2 {
                n = self.new_drop(false);
            }
            self.drops[i] = n;
        }
    }

    /// How a player who knows the storm would steer: into the core while the stone is low in the wet
    /// cloud, out to the core's edge to sink when it rides up into the cold (the tests' good player).
    pub fn balance(&self) -> f64 {
        let aim = self.core + 1.2 * smooth(7.5, 9.5, self.z);
        ((aim - self.x) * 2.2).clamp(-1.0, 1.0)
    }

    /// A touch on the stone on the tea: its show skips on to the cut (`k` s after landing) at once.
    pub fn hurry(&mut self, k: f64) {
        if let Phase::Landed(at) = self.phase {
            if self.t - at < k {
                self.phase = Phase::Landed(self.t - k);
            }
        }
    }

    /// Someone steered: the round is theirs from now.
    pub fn claim(&mut self) {
        if self.player.is_none() && self.phase == Phase::Flying {
            self.player = Some(self.next);
        }
    }

    pub fn clear_marks(&mut self) {
        self.marks = [None; PLAYERS];
        self.next = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pellet_rises_in_the_core_and_falls_at_the_edge() {
        let s = Storm::new(7);
        let core = s.updraft(s.core, 7.5);
        let edge = s.updraft(s.core + 2.0, 7.5);
        assert!(core > fall_speed(EMBRYO));
        assert!(edge < fall_speed(EMBRYO));
    }

    #[test]
    fn every_round_ends_on_the_tea_and_a_steered_one_is_kept() {
        let mut s = Storm::new(3);
        let mut ended = 0;
        for i in 0..(60 * 200) {
            let steer = s.balance();
            if i % 600 == 5 {
                s.claim();
            }
            if s.step(1.0 / 60.0, steer) {
                ended += 1;
            }
            assert!(s.d.is_finite() && s.z.is_finite());
        }
        assert!(ended >= 3, "{ended} rounds ended in 200 s");
        assert!(s.marks.iter().any(|m| m.is_some()));
    }

    #[test]
    fn rings_change_where_the_kind_changes() {
        let mut r = Rings::default();
        assert!(r.grow(0.5, true));
        assert!(!r.grow(0.6, true));
        assert!(r.grow(0.7, false));
        assert_eq!(r.n, 3);
        for i in 0..100 {
            r.grow(0.7 + 0.05 * i as f32, i % 2 == 0);
        }
        assert!(r.n <= RINGS);
        assert!(r.all().windows(2).all(|w| w[0].r <= w[1].r));
        r.melt(0.6);
        assert!(r.outer() <= 0.6);
    }

    #[test]
    fn without_the_fall_speed_rule_a_stone_stays_up_longer() {
        let run = |on: bool| {
            let mut s = Storm::new(11);
            s.on[0] = on;
            let mut t = 0.0;
            while s.phase == Phase::Flying && t < 120.0 {
                let p = s.balance();
                s.step(1.0 / 30.0, p);
                t += 1.0 / 30.0;
            }
            s.d
        };
        assert!(run(false) > run(true));
    }
}

#[cfg(test)]
mod plays {
    use super::*;
    /// One round played by `steer` (the storm, the second), claimed at once: its length and stone (cm).
    pub fn play(seed: u64, steer: &mut dyn FnMut(&Storm, f64) -> f64) -> (f64, f64) {
        let mut s = Storm::new(seed);
        s.claim();
        let mut t = 0.0;
        while s.phase == Phase::Flying && t < 120.0 {
            let k = steer(&s, t);
            s.step(1.0 / 30.0, k);
            t += 1.0 / 30.0;
        }
        eprintln!(
            "  rings {} clear {}",
            s.rings.n,
            s.rings.all().iter().filter(|r| r.clear).count()
        );
        (t, s.d)
    }
    #[test]
    fn a_stone_left_alone_stays_small_and_a_played_one_grows() {
        for seed in 1..6 {
            let (t_idle, idle) = play(seed, &mut |_, _| 0.0);
            let (t_good, good) = play(seed, &mut |s, _| s.balance());
            assert!(idle < 1.3, "seed {seed}: left alone {idle} cm");
            assert!(good > 4.0, "seed {seed}: played {good} cm");
            assert!(t_good > t_idle + 15.0 && t_good < 60.0, "{t_idle} {t_good}");
        }
    }

    #[test]
    #[ignore]
    fn print_plays() {
        for seed in 1..6 {
            let idle = play(seed, &mut |_, _| 0.0);
            let follow = play(seed, &mut |s, _| ((s.core - s.x) * 2.2).clamp(-1.0, 1.0));
            let mut late = 0.0;
            let lag = play(seed, &mut |s, t| {
                if (t * 2.0).fract() < 0.07 {
                    late = s.core;
                }
                ((late - s.x) * 2.2).clamp(-1.0, 1.0)
            });
            let middle = play(seed, &mut |s, _| ((0.0 - s.x) * 2.2).clamp(-1.0, 1.0));
            let mut r = Rng(seed * 77 + 1);
            let mut aim = 0.0;
            let random = play(seed, &mut |s, t| {
                if (t * 1.5).fract() < 0.03 {
                    aim = (r.uniform() - 0.5) * 2.0 * HALF;
                }
                ((aim - s.x) * 2.2).clamp(-1.0, 1.0)
            });
            let balance = play(seed, &mut |s, _| s.balance());
            println!("seed {seed} balance {balance:.1?} idle {idle:.1?} follow {follow:.1?} lag {lag:.1?} middle {middle:.1?} random {random:.1?}");
        }
    }
}

#[cfg(test)]
mod trace {
    use super::*;
    #[test]
    #[ignore]
    fn trace_a_round() {
        let mut s = Storm::new(crate::SEED);
        for i in 0..(30 * 60) {
            let p = s.balance();
            s.step(1.0 / 30.0, p);
            if i % 30 == 0 {
                println!(
                    "t {:5.1} r {} x {:5.2} core {:5.2} z {:5.2} T {:6.1} d {:4.2} w {:5.1} vt {:5.1} L {:4.2} grow {} clear {} rings {}",
                    s.t, s.round, s.x, s.core, s.z, temperature(s.z), s.d, s.updraft(s.x, s.z), fall_speed(s.d), s.water(s.x, s.z), s.growing, s.clear, s.rings.n
                );
            }
        }
    }
}
