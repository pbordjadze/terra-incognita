//! The pan and what is in it: a scoop of pay dirt from the creek bed (gravel, quartz sand, black sand,
//! colours of gold and sometimes a nugget) in a steel pan of water. Two rules do all the work, as in a real
//! pan (SOURCES.md):
//!
//! - **Shaken, the heavy sink.** Shaking keeps the bed loose, and loose grains sort by weight: gold (16 to
//!   18 times as heavy as water, as it is found) goes down through gravel and sand (about 2.5) to the steel,
//!   the black sand (magnetite, about 5) after it, and the big pebbles ride up (the larger grain rises).
//! - **Tipped, the water takes the light.** Water running to the low side lifts what lies on top, the more
//!   easily the lighter it is, and carries it over the lip into the creek. Only what lies near the top is
//!   reached; tip the pan steeply and the whole loose bed slumps and slides, gold and all, unless the gold
//!   has already gone down to the steel.
//!
//! The pan's coordinates: its middle at 0, its rim at radius 1, y down the screen (the far lip at the top).

/// Where the flat bottom of the pan ends and its sloping side begins (the rim is 1).
pub const BOTTOM: f32 = 0.62;
/// The bed's resting density (gravel and sand), g/cm³.
const RHO_BED: f32 = 2.6;
/// How fast a tipped pan pours its water (a share a second for each unit of steepness past level), and
/// how fast it fills again held level in the creek.
const POUR: f32 = 0.55;
const FILL: f32 = 0.8;
/// The rules, as switches: heavy grains sink when shaken; water lifts the light ones.
pub const RULES: [&str; 2] = ["Heavy sinks when shaken", "Water lifts the light"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Gravel,
    Sand,
    Black,
    Flake,
    Nugget,
}

impl Kind {
    pub fn gold(self) -> bool {
        matches!(self, Kind::Flake | Kind::Nugget)
    }
    /// Specific gravity (USGS: gold as found 16 to 18, waste rock about 2.5; magnetite about 5).
    fn rho(self) -> f32 {
        match self {
            Kind::Gravel => 2.6,
            Kind::Sand => 2.65,
            Kind::Black => 5.0,
            Kind::Flake | Kind::Nugget => 17.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Grain {
    pub p: [f32; 2],
    pub v: [f32; 2],
    /// Its height in the bed, 0 on the steel to 1 on top.
    pub key: f32,
    /// How much of the water's pull reaches it (1 on top, near 0 buried).
    pub bare: f32,
    /// Its radius, in pan radii.
    pub size: f32,
    pub kind: Kind,
    /// Seconds since it went over the lip (negative: still in the pan).
    pub out: f32,
    /// Its own turn, for its glint and its shape.
    pub turn: f32,
}

impl Grain {
    pub fn here(&self) -> bool {
        self.out < 0.0
    }
    /// Whether it is picked out of a pan `clean` (`Pan::clean`): gold, and seen (its own share of the
    /// pans in which it would be, so a pan half washed gives up some of its gold and keeps the rest).
    pub fn picked(&self, clean: f32) -> bool {
        self.kind.gold() && clean > 0.0 && (self.turn * 7.31).fract() < clean
    }
    /// What it weighs, in the pan's own units: a flake a few, a nugget many.
    pub fn weight(&self) -> f32 {
        match self.kind {
            Kind::Flake => (self.size / 0.006).powi(2),
            Kind::Nugget => (self.size / 0.006).powi(2) * 2.0,
            _ => 0.0,
        }
    }
}

/// What happened in a step, for the sound and the haptics.
#[derive(Default, Clone, Copy, Debug)]
pub struct Heard {
    /// Grains over the lip this step: light and heavy.
    pub washed: f32,
    pub pebbles: f32,
    pub gold_lost: f32,
    /// Grains knocking the steel and each other (the shake's rattle), 0..
    pub rattle: f32,
    /// The water's run, 0..1.
    pub run: f32,
}

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

pub struct Pan {
    pub grains: Vec<Grain>,
    /// The pan's tip now (screen directions; 1 is as steep as a pan is tipped).
    pub tilt: [f32; 2],
    /// How hard it is shaken now (0 still, 1 a good shake).
    pub shake: f32,
    /// The water's slosh: where its weight sits, and how fast it moves.
    pub water: [f32; 2],
    water_v: [f32; 2],
    /// How much water the pan holds (1 full, as dipped in the creek): a tip pours it over the lip, so
    /// one wash carries only so much away, and held level in the creek the pan fills again (dip and tip).
    pub held: f32,
    /// How much of the light bed is gone (0 full, 1 none left).
    pub light_left: f32,
    light0: f32,
    pub on: [bool; 2],
    /// The tail's swirl now (0 none, 1 the panner tailing the gold).
    pub tailing: f32,
    pub heard: Heard,
    rng: Rng,
}

/// What a step of the pan holds the same for every grain.
struct Step {
    dt: f32,
    shake: f32,
    /// the tip's direction (the low lip), its steepness and the water's run
    down: [f32; 2],
    steep: f32,
    run: f32,
    /// how far into the bed the water reaches, and how far the loose bed slumps
    reach: f32,
    slump: f32,
    sinks: bool,
    lifts: bool,
    /// the last of the water swirled gently over what is left (the tail): the black sand moves ahead
    tailing: f32,
}

impl Step {
    /// Shaken: the grain sorts by weight, the larger pebbles riding up, and is stirred.
    fn sort(&self, g: &mut Grain, n: (f32, f32, f32)) {
        let (dt, shake) = (self.dt, self.shake);
        if shake > 0.02 {
            let sink = if self.sinks {
                0.032 * (RHO_BED - g.kind.rho())
            } else {
                0.0
            };
            let nut = 5.0 * (g.size - 0.02).max(0.0);
            g.key += dt * shake * (sink + nut) + n.0 * (dt * shake).sqrt() * 0.12;
            g.key = g.key.clamp(0.0, 1.0);
            let jig = 0.25 * shake * dt.sqrt();
            g.p[0] += n.1 * jig * 0.12;
            g.p[1] += n.2 * jig * 0.12;
        }
        g.bare = (-(1.0 - g.key) / self.reach).exp();
    }

    /// How hard the water and the slumping bed push the grain toward the low lip.
    fn push(&self, g: &Grain) -> f32 {
        let rho = g.kind.rho();
        // the water lifts what it reaches, more easily the lighter
        let heavy = if self.lifts {
            (rho - 1.0) * (g.size / 0.012).sqrt()
        } else {
            2.0
        };
        let lift = self.run * g.bare / heavy;
        let mut push = (lift - 0.09).max(0.0) * 3.5;
        // what hasn't gone down yet is carried along by the moving top, whatever its weight
        if g.kind.gold() && g.key > 0.3 {
            push += self.run * g.bare * 0.45 * ((g.key - 0.3) / 0.7);
        } else if g.kind.gold() && !self.lifts {
            // (and with the water taking heavy and light alike, the gold goes as soon as it is bare)
            push += self.run * g.bare * 0.6;
        }
        // tailing: a little clear water swirled over the concentrate carries the black sand ahead, back
        // across the bottom, and the gold stays behind in the crease
        if self.tailing > 0.0 && g.kind == Kind::Black {
            push -= self.tailing * 0.22 * (0.4 + 0.6 * g.bare);
        }
        // too steep, and the loose bed slides over the lip as one, gold and all (not what lies on the steel)
        if g.key > 0.12 && !(g.kind.gold() && g.key < 0.2) {
            push += self.slump * 0.9 * (0.3 + 0.7 * g.key);
        } else if g.kind.gold() {
            // and what lies bare on the steel goes too, once little is left to hold it
            push += self.slump * self.slump * 0.8 * g.bare;
        }
        push
    }

    /// Tipped, what lies heavy on the steel creeps down the bottom to the low side and gathers in the crease
    /// where the bottom meets the side, along its arc; the side holds it while the water runs over.
    fn creep(&self, g: &Grain) -> [f32; 2] {
        let hold = match g.kind {
            Kind::Flake | Kind::Nugget if g.key < 0.25 => 1.0,
            Kind::Black if g.key < 0.3 && self.tailing <= 0.0 => 0.45,
            _ => 0.0,
        };
        if hold <= 0.0 || self.steep < 0.1 {
            return [0.0; 2];
        }
        let d = self.down;
        let side = [-d[1], d[0]];
        let along = g.p[0] * d[0] + g.p[1] * d[1];
        let perp = g.p[0] * side[0] + g.p[1] * side[1];
        let arc = (BOTTOM * BOTTOM - perp * perp).max(0.0).sqrt() * 0.94 - g.size;
        let k = hold * (self.steep / 0.5).min(1.0);
        let f = ((arc - along) * 1.6).clamp(-0.4, 0.4) * k;
        let gather = -perp * 0.04 * k;
        [d[0] * f + side[0] * gather, d[1] * f + side[1] * gather]
    }

    /// Moves the grain by its push (and, level and shaken, back down the pan's side onto the bottom); at
    /// the rim it stops, or at the low lip goes over into the creek (its kind returned).
    fn carry(&self, g: &mut Grain, push: f32) -> Option<Kind> {
        let (dt, down) = (self.dt, self.down);
        let r = (g.p[0] * g.p[0] + g.p[1] * g.p[1]).sqrt();
        let slide = if r > BOTTOM && self.steep < 0.2 {
            -0.35 * self.shake.max(0.15) * (r - BOTTOM)
        } else {
            0.0
        };
        let creep = self.creep(g);
        let want = [
            down[0] * push + slide * g.p[0] / r.max(1e-3) + creep[0],
            down[1] * push + slide * g.p[1] / r.max(1e-3) + creep[1],
        ];
        let k = 1.0 - (-dt * 6.0).exp();
        g.v[0] += (want[0] - g.v[0]) * k;
        g.v[1] += (want[1] - g.v[1]) * k;
        g.p[0] += g.v[0] * dt;
        g.p[1] += g.v[1] * dt;
        let r = (g.p[0] * g.p[0] + g.p[1] * g.p[1]).sqrt();
        let lim = 0.985 - g.size;
        if r <= lim {
            return None;
        }
        let out = [g.p[0] / r, g.p[1] / r];
        let at_lip = out[0] * down[0] + out[1] * down[1];
        let going = g.v[0] * out[0] + g.v[1] * out[1];
        if self.steep > 0.25 && at_lip > 0.55 && going > 0.02 {
            g.out = 0.0;
            return Some(g.kind);
        }
        g.p = [out[0] * lim, out[1] * lim];
        g.v[0] -= going.max(0.0) * out[0];
        g.v[1] -= going.max(0.0) * out[1];
        None
    }
}

impl Pan {
    /// A fresh scoop of pay dirt; `seed` decides it (a nugget in most, not all).
    pub fn new(seed: u64) -> Pan {
        let mut p = Pan {
            grains: Vec::with_capacity(1400),
            tilt: [0.0; 2],
            shake: 0.0,
            water: [0.0; 2],
            water_v: [0.0; 2],
            held: 1.0,
            light_left: 1.0,
            light0: 1.0,
            on: [true; 2],
            tailing: 0.0,
            heard: Heard::default(),
            rng: Rng::new(seed),
        };
        p.fill(seed);
        p
    }

    /// Shovels a new scoop into the pan (the old one gone).
    pub fn fill(&mut self, seed: u64) {
        self.rng = Rng::new(seed ^ 0x601D);
        self.grains.clear();
        let counts = [
            (Kind::Gravel, 150),
            (Kind::Sand, 760),
            (Kind::Black, 340),
            (Kind::Flake, 34),
        ];
        for (kind, n) in counts {
            for _ in 0..n {
                let g = self.grain(kind);
                self.grains.push(g);
            }
        }
        if self.rng.unit() < 0.75 {
            let g = self.grain(Kind::Nugget);
            self.grains.push(g);
        }
        self.light0 = self.light_mass().max(1e-6);
        self.light_left = 1.0;
        self.water = [0.0; 2];
        self.water_v = [0.0; 2];
        self.held = 1.0;
    }

    fn grain(&mut self, kind: Kind) -> Grain {
        let r = &mut self.rng;
        let size = match kind {
            Kind::Gravel => 0.022 + 0.05 * r.unit() * r.unit(),
            Kind::Sand => 0.009 + 0.006 * r.unit(),
            Kind::Black => 0.006 + 0.004 * r.unit(),
            Kind::Flake => 0.005 + 0.008 * r.unit() * r.unit(),
            Kind::Nugget => 0.026 + 0.012 * r.unit(),
        };
        // a heap in the middle, mixed through
        let a = r.unit() * std::f32::consts::TAU;
        let d = 0.78 * r.unit().sqrt();
        Grain {
            p: [d * a.cos(), d * a.sin()],
            v: [0.0; 2],
            key: r.unit(),
            bare: 0.0,
            size,
            kind,
            out: -1.0,
            turn: r.unit() * std::f32::consts::TAU,
        }
    }

    fn light_mass(&self) -> f32 {
        self.grains
            .iter()
            .filter(|g| g.here() && matches!(g.kind, Kind::Gravel | Kind::Sand))
            .map(|g| g.size * g.size)
            .sum()
    }

    /// How much of the gold a panner can pick out of the pan now (0..1): all of it once the gravel and the
    /// sand are washed away and it lies bare on the black sand, none while the scoop is still dirt. (An
    /// unwashed pan's gold is still in the gravel: it goes back to the creek with it.)
    pub fn clean(&self) -> f32 {
        ((0.45 - self.light_left) / 0.37).clamp(0.0, 1.0)
    }

    /// The gold a panner picks out of a pan `clean` (`Pan::clean`), by weight.
    pub fn gold_kept(&self, clean: f32) -> f32 {
        self.grains
            .iter()
            .filter(|g| g.here() && g.picked(clean))
            .map(Grain::weight)
            .sum()
    }

    /// The gold still in the pan, by weight.
    pub fn gold(&self) -> f32 {
        self.grains
            .iter()
            .filter(|g| g.here())
            .map(Grain::weight)
            .sum()
    }

    /// The bed's thickness now against a full scoop's (1 full).
    fn thickness(&self) -> f32 {
        let v: f32 = self
            .grains
            .iter()
            .filter(|g| g.here())
            .map(|g| g.size * g.size)
            .sum();
        (v / (self.light0 * 1.35)).clamp(0.0, 1.0)
    }

    /// Runs the pan `dt` seconds with its tilt and shake as set.
    pub fn run(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        self.heard = Heard::default();
        // (a tip or shake that is not a number is none: it would stay in the water and every grain)
        if !(self.tilt[0].is_finite() && self.tilt[1].is_finite()) {
            self.tilt = [0.0; 2];
        }
        if !self.shake.is_finite() {
            self.shake = 0.0;
        }
        self.slosh(dt);
        let thick = self.thickness();
        let shake = self.shake.clamp(0.0, 1.6);
        let tilt = self.tilt;
        let steep = (tilt[0] * tilt[0] + tilt[1] * tilt[1]).sqrt();
        let down = if steep > 1e-4 {
            [tilt[0] / steep, tilt[1] / steep]
        } else {
            [0.0, -1.0]
        };
        // the water's run: tipped, it runs to the low side; sloshing, it runs as it moves
        let wv = (self.water_v[0].powi(2) + self.water_v[1].powi(2)).sqrt();
        // the water pours over the lip as the pan is tipped, and fills it again held level in the creek
        if steep > 0.2 {
            self.held -= dt * (steep - 0.1) * POUR;
        } else {
            self.held += dt * FILL;
        }
        self.held = self.held.clamp(0.0, 1.0);
        let run = (steep * 0.9 + wv * 0.35).min(1.4) * (0.12 + 0.88 * self.held);
        self.heard.run = run.min(1.0);
        self.heard.rattle = shake * thick.sqrt();
        let (sinks, lifts) = (self.on[0], self.on[1]);
        // how far into the bed the water's pull reaches (in the bed's height): a few grains
        let reach = 0.24 / thick.max(0.05);
        let slump = ((steep - 0.72) / 0.28).clamp(0.0, 1.0);
        let st = Step {
            dt,
            shake,
            down,
            steep,
            run,
            reach,
            slump,
            sinks,
            lifts,
            tailing: if self.tailing.is_finite() {
                self.tailing.clamp(0.0, 1.0)
            } else {
                0.0
            },
        };
        for i in 0..self.grains.len() {
            let n = (self.rng.signed(), self.rng.signed(), self.rng.signed());
            let g = &mut self.grains[i];
            if !g.here() {
                g.out += dt;
                continue;
            }
            st.sort(g, n);
            let push = st.push(g);
            if let Some(kind) = st.carry(g, push) {
                match kind {
                    Kind::Gravel => self.heard.pebbles += 1.0,
                    Kind::Flake | Kind::Nugget => self.heard.gold_lost += 1.0,
                    _ => self.heard.washed += 1.0,
                }
            }
        }
        self.light_left = (self.light_mass() / self.light0).clamp(0.0, 1.0);
    }

    /// The water: its weight swings toward the low side on a spring, so a tip makes it run and a stop
    /// makes it slop back.
    fn slosh(&mut self, dt: f32) {
        let want = [self.tilt[0] * 0.45, self.tilt[1] * 0.45];
        for a in 0..2 {
            let f = (want[a] - self.water[a]) * 40.0 - self.water_v[a] * 3.5;
            self.water_v[a] += f * dt;
            self.water[a] += self.water_v[a] * dt;
        }
        let m = (self.water[0].powi(2) + self.water[1].powi(2)).sqrt();
        if m > 0.6 {
            self.water = [self.water[0] * 0.6 / m, self.water[1] * 0.6 / m];
        }
    }

    /// The grains in the order a photograph sees them: deepest first, so what lies on top covers it.
    pub fn order(&self, out: &mut Vec<u32>) {
        out.clear();
        out.extend((0..self.grains.len() as u32).filter(|&i| self.grains[i as usize].here()));
        out.sort_unstable_by(|&a, &b| {
            self.grains[a as usize]
                .key
                .total_cmp(&self.grains[b as usize].key)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(p: &mut Pan, shake: f32, tilt: [f32; 2], secs: f32) {
        p.shake = shake;
        p.tilt = tilt;
        let mut t = 0.0;
        while t < secs {
            p.run(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn shaken_then_washed_keeps_the_gold() {
        let mut p = Pan::new(3);
        let g0 = p.gold();
        play(&mut p, 1.0, [0.0, 0.0], 5.0);
        for _ in 0..8 {
            play(&mut p, 0.0, [0.0, -0.6], 3.0);
            play(&mut p, 1.0, [0.0, 0.0], 1.5);
        }
        assert!(p.light_left < 0.3, "light left {}", p.light_left);
        assert!(p.gold() > 0.6 * g0, "gold {} of {}", p.gold(), g0);
    }

    #[test]
    fn tipped_steeply_at_once_loses_gold() {
        let mut p = Pan::new(3);
        let g0 = p.gold();
        play(&mut p, 0.0, [0.0, -1.0], 8.0);
        assert!(p.gold() < 0.8 * g0, "gold {} of {}", p.gold(), g0);
    }
}

#[cfg(test)]
mod tune {
    use super::*;

    #[test]
    #[ignore = "a probe for tuning: prints how a pan goes under a few ways of panning"]
    fn probe() {
        for (name, on, shake0, tip, shake1) in [
            ("sinks off", [false, true], 1.0, 0.5, 1.0),
            ("lifts off", [true, false], 1.0, 0.5, 1.0),
            ("careful 0.4", [true; 2], 1.0, 0.4, 1.0),
            ("careful 0.5", [true; 2], 1.0, 0.5, 1.0),
            ("careful 0.6", [true; 2], 1.0, 0.6, 1.0),
            ("bold 0.8", [true; 2], 1.0, 0.8, 1.0),
            ("no shake 0.6", [true; 2], 0.0, 0.6, 0.0),
            ("rash 1.0", [true; 2], 0.0, 1.0, 0.0),
        ] {
            let mut p = Pan::new(3);
            p.on = on;
            let g0 = p.gold();
            let mut t = 0.0;
            let mut line = String::new();
            let step = |p: &mut Pan, s: f32, tl: [f32; 2], secs: f32, t: &mut f32| {
                p.shake = s;
                p.tilt = tl;
                let mut k = 0.0;
                while k < secs {
                    p.run(1.0 / 60.0);
                    k += 1.0 / 60.0;
                }
                *t += secs;
            };
            step(&mut p, shake0, [0.0, 0.0], 4.0, &mut t);
            for _ in 0..10 {
                step(&mut p, 0.0, [0.0, -tip], 3.0, &mut t);
                step(&mut p, shake1, [0.0, 0.0], 1.5, &mut t);
                line.push_str(&format!(" {:.2}/{:.2}", p.light_left, p.gold() / g0));
            }
            println!("{name}: {line}");
        }
    }
}
