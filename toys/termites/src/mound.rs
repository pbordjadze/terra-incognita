//! The mound and its day: a *Macrotermes michaelseni* mound near Otjiwarongo, Namibia, cut away, with its
//! fungus garden underground. What drives it is what King, Ocko and Mahadevan measured (PNAS 2015, and in
//! Namibia, Ocko et al., J. Exp. Biol. 2017): the thin outer channels under the mound's skin warm in the sun
//! faster than its thick core and cool faster at night, so by day air rises up the outside and sinks down
//! the chimney, and at night the loop turns over. The flow is weak by day (CO2 builds up in the nest) and
//! strong at night. The wall is porous: gas leaks out of it by diffusion, but wind can't push air through it;
//! only an open tunnel mouth lets the wind in (and dries the garden).
//!
//! The reader's hand is the builders': a tap sends workers to plug a tunnel with wet soil or dig it open
//! again (Bardunias et al. 2020: wet soil deposited at a tunnel mouth closes it). Six tunnels: three mouths
//! through the skin (the spire's top and two on its flanks) and three underground, joining the nest to the
//! two outer channels and to the chimney's foot.
//!
//! The garden must stay in its band (warm, not hot; fresh enough; damp). Out of it the comb is hurt: heat
//! and drying brown it, chill and stale air let the weed fungus in. A day survived ends at the next dawn with
//! mushrooms; a garden lost is carried out by the workers, or furred over, and the next day begins. Numbers
//! here are a model's, chosen to keep the measured shape (see SOURCES.md); they are never shown.

/// The hour a go begins (before dawn) and how many hours it runs (to the next dawn).
pub const DAWN: f64 = 5.0;
pub const HOURS: f64 = 24.0;
/// Hours a second of play by day; the night (after 20:00) runs twice as fast.
const RATE: f64 = 0.33;
/// Seconds the ending (mushrooms, or the garden carried out) plays before the next day.
pub const ENDING: f64 = 7.5;
/// Seconds a lost garden's panel holds still, its cause lit, before the workers come for the comb.
pub const PAUSE: f64 = 1.8;
/// Seconds the workers take to plug or open a tunnel.
pub const WORK: f64 = 1.1;

/// The garden's band.
pub const WARM_LO: f64 = 23.0;
pub const WARM_HI: f64 = 30.5;
pub const STALE: f64 = 5.5;
pub const DRY: f64 = 0.62;

/// The switches: real rules of the mound, each can be turned off.
pub const RULES: [&str; 3] = [
    "The sun warms the sides",
    "The thick middle warms slowly",
    "Termites breathe out stale air",
];

/// The tunnels, by index: three mouths through the skin, three underground.
pub const APEX: usize = 0;
pub const FLANK_L: usize = 1;
pub const FLANK_R: usize = 2;
pub const BASE_L: usize = 3;
pub const FOOT: usize = 4;
pub const BASE_R: usize = 5;
pub const DOORS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub open: bool,
    /// seconds of the workers' job left (0: none); `open` is what it will be when they finish
    pub work: f64,
}

impl Door {
    /// How open it is now (0..1), the workers' job part done.
    pub fn openness(&self) -> f64 {
        let done = 1.0 - (self.work / WORK).clamp(0.0, 1.0);
        match (self.open, self.work > 0.0) {
            (true, false) => 1.0,
            (false, false) => 0.0,
            (true, true) => done,
            (false, true) => 1.0 - done,
        }
    }
    pub fn surface(i: usize) -> bool {
        i < 3
    }
}

/// What lost a garden: the harm that did the most of it. Heat and drying brown the comb and the workers
/// carry it out; chill and stale air let the weed fungus over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loss {
    Heat,
    Dry,
    Chill,
    Stale,
}

impl Loss {
    /// Browned (carried out) rather than furred over.
    pub fn browns(self) -> bool {
        matches!(self, Loss::Heat | Loss::Dry)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Play,
    /// the day survived; seconds since dawn came
    Won(f64),
    /// the garden lost, how, and seconds since
    Lost(Loss, f64),
}

/// The day's weather and the colony, set by the season and a seed.
#[derive(Clone, Copy, Debug)]
pub struct Season {
    pub mean: f64,
    pub swing: f64,
    pub gusts: f64,
    pub colony: f64,
    /// when a noon cloud passes (hour), if one does
    pub cloud: f64,
    pub seed: u64,
}

impl Season {
    /// The season for a go: `won` days in a row so far, `seed` this go's own.
    pub fn of(won: u32, seed: u64) -> Season {
        let mut r = Rng::new(seed);
        let step = (won / 4) as f64;
        let mut s = Season {
            mean: 17.5 + r.signed() * 1.5,
            swing: 10.0 + r.signed() * 1.2,
            gusts: 0.55 + 0.15 * r.unit(),
            colony: 1.0,
            cloud: if r.unit() < 0.45 {
                11.5 + 2.5 * r.unit()
            } else {
                -1.0
            },
            seed,
        };
        // the first day is kind; then a hotter season, a gusty one, a bigger colony, in turn, each round harder
        match won {
            0 => s.mean += 2.5,
            _ => match won % 4 {
                1 => {
                    // a hot season's colony breathes harder too: sealed up all day, its air goes stale by dusk
                    s.mean += 6.0 + step;
                    s.swing += 2.5;
                    s.colony += 0.3;
                }
                2 => s.gusts += 0.55 + 0.2 * step,
                3 => s.colony += 0.2 + 0.1 * step,
                _ => {
                    s.mean += 2.0 + step;
                    s.gusts += 0.3 + 0.1 * step;
                    s.colony += 0.1 + 0.08 * step;
                }
            },
        }
        s.mean = s.mean.min(26.0);
        s.gusts = s.gusts.min(1.8);
        s.colony = s.colony.min(1.9);
        s
    }
}

/// What the sound and the picture hear about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// workers start on a tunnel (which, opening?)
    Work(usize, bool),
    /// workers finish one
    Done(usize, bool),
    Gust(f64),
    Alarm,
    Won,
    Lost(Loss),
    /// a new day begins
    Dawn,
}

/// A small seeded random source.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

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

#[derive(Clone, Debug)]
pub struct Mound {
    pub h: f64,
    pub season: Season,
    /// the air outside, the outer channels, the core, the nest (°C)
    pub ta: f64,
    pub tf: f64,
    pub tc: f64,
    pub tn: f64,
    /// CO2 in the nest and in the mound's air (%)
    pub cn: f64,
    pub cm: f64,
    /// the garden's dampness (0..1)
    pub wet: f64,
    /// the loop's flow (+: up the outer channels and down the chimney, the day's way), and the nest's share
    pub q: f64,
    pub through_nest: f64,
    pub sun: f64,
    pub wind: f64,
    gust_left: f64,
    next_gust: f64,
    pub doors: [Door; DOORS],
    /// the garden's health (1 whole, 0 lost) and how much of the harm was browning or weed
    pub health: f64,
    pub brown: f64,
    pub weed: f64,
    /// the harm each cause has done this day (heat, dry, chill, stale)
    pub cause: [f64; 4],
    /// how far out of band, now (each 0..)
    pub heat: f64,
    pub chill: f64,
    pub stale: f64,
    pub dry: f64,
    pub phase: Phase,
    /// days survived in a row (the mushrooms), and every day survived
    pub won: u32,
    pub tally: u32,
    pub goes: u64,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    rng: Rng,
    alarmed: bool,
}

impl Mound {
    pub fn new(seed: u64) -> Mound {
        let season = Season::of(0, seed);
        let mut m = Mound {
            h: DAWN,
            season,
            ta: 0.0,
            tf: 0.0,
            tc: 0.0,
            tn: 0.0,
            cn: 0.0,
            cm: 0.0,
            wet: 0.0,
            q: 0.0,
            through_nest: 0.0,
            sun: 0.0,
            wind: 0.0,
            gust_left: 0.0,
            next_gust: 0.0,
            doors: [Door {
                open: false,
                work: 0.0,
            }; DOORS],
            health: 1.0,
            brown: 0.0,
            weed: 0.0,
            cause: [0.0; 4],
            heat: 0.0,
            chill: 0.0,
            stale: 0.0,
            dry: 0.0,
            phase: Phase::Play,
            won: 0,
            tally: 0,
            goes: 0,
            on: [true; 3],
            events: Vec::with_capacity(32),
            rng: Rng::new(seed ^ 0x7E57),
            alarmed: false,
        };
        m.begin(seed);
        m
    }

    /// A new day at dawn: a fresh garden, the tunnels as the colony leaves them at night.
    pub fn begin(&mut self, seed: u64) {
        self.season = Season::of(self.won, seed);
        self.rng = Rng::new(seed ^ 0xD1CE);
        self.h = DAWN;
        self.ta = self.air(DAWN);
        // the mound as a night leaves it: the skin cold, the core and nest still warm from the day
        self.tf = self.ta + 1.0;
        self.tc = self.season.mean + 3.5;
        self.tn = 28.0;
        self.cn = 2.5;
        self.cm = 1.2;
        self.wet = 0.95;
        self.q = -1.0;
        self.health = 1.0;
        self.brown = 0.0;
        self.weed = 0.0;
        self.cause = [0.0; 4];
        for (i, d) in self.doors.iter_mut().enumerate() {
            *d = Door {
                open: !Door::surface(i),
                work: 0.0,
            };
        }
        self.wind = 0.1;
        self.gust_left = 0.0;
        self.next_gust = 13.2 + self.rng.unit();
        self.phase = Phase::Play;
        self.alarmed = false;
        self.goes += 1;
        self.events.push(Event::Dawn);
    }

    /// The air outside at hour `h`: coldest near 3 am, warmest at 3 pm.
    pub fn air(&self, h: f64) -> f64 {
        let s = &self.season;
        s.mean + s.swing * (std::f64::consts::TAU * (h - 15.0) / 24.0).cos()
    }

    /// The sun on the mound (0..1) at hour `h`, the noon cloud passing over.
    pub fn sun_at(&self, h: f64) -> f64 {
        let up = ((h - 6.3) / 12.8 * std::f64::consts::PI).sin().max(0.0);
        let c = self.season.cloud;
        let shade = if c > 0.0 {
            0.75 * (-((h - c) / 0.55).powi(2)).exp()
        } else {
            0.0
        };
        up * (1.0 - shade)
    }

    /// The hour of the day it is (0..24).
    pub fn clock(&self) -> f64 {
        self.h.rem_euclid(24.0)
    }

    /// A tap on tunnel `i`: the workers go to plug it, or dig it open; tapped while they work, they turn back.
    pub fn toggle(&mut self, i: usize) {
        if self.phase != Phase::Play || i >= DOORS {
            return;
        }
        let d = &mut self.doors[i];
        let now = d.openness();
        d.open = !d.open;
        // the job left is what the soil still to move takes (a half-plugged tunnel opens in half the time)
        let left = if d.open { 1.0 - now } else { now };
        d.work = WORK * left.max(0.15);
        self.events.push(Event::Work(i, d.open));
    }

    /// Runs `dt` seconds of play.
    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.25);
        match self.phase {
            Phase::Play => {}
            Phase::Won(t) | Phase::Lost(_, t) => {
                let t = t + dt;
                if t >= ENDING {
                    let seed = self
                        .season
                        .seed
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    self.begin(seed);
                } else {
                    self.phase = match self.phase {
                        Phase::Won(_) => Phase::Won(t),
                        Phase::Lost(k, _) => Phase::Lost(k, t),
                        Phase::Play => Phase::Play,
                    };
                    // the night goes on into the dawn while it plays (a lost garden's panel holds a moment)
                    let held = matches!(self.phase, Phase::Lost(..)) && t < PAUSE;
                    if !held {
                        self.h = (self.h + dt * RATE * 0.6).min(DAWN + HOURS + 2.0);
                        self.weather(dt * RATE * 0.6);
                    }
                }
                return;
            }
        }
        for (i, d) in self.doors.iter_mut().enumerate() {
            if d.work > 0.0 {
                d.work = (d.work - dt).max(0.0);
                if d.work == 0.0 {
                    self.events.push(Event::Done(i, d.open));
                }
            }
        }
        let rate = if self.clock() >= 20.0 || self.clock() < DAWN {
            2.0 * RATE
        } else {
            RATE
        };
        let mut left = dt * rate;
        while left > 1e-9 {
            let step = left.min(0.02);
            self.step(step);
            left -= step;
        }
        self.judge(dt * rate);
        if self.h >= DAWN + HOURS {
            self.phase = Phase::Won(0.0);
            self.won += 1;
            self.tally += 1;
            self.events.push(Event::Won);
        } else if self.health <= 0.0 {
            let k = self.worst();
            self.phase = Phase::Lost(k, 0.0);
            self.won = 0;
            self.events.push(Event::Lost(k));
        }
    }

    /// The sky: sun, wind and the afternoon's gusts (`dh` hours).
    fn weather(&mut self, dh: f64) {
        self.ta = self.air(self.h);
        self.sun = self.sun_at(self.h);
        let c = self.clock();
        let afternoon = (13.0..19.0).contains(&c);
        if self.gust_left > 0.0 {
            self.gust_left -= dh;
        } else if afternoon && self.h >= self.next_gust {
            let g = self.season.gusts * (0.7 + 0.6 * self.rng.unit());
            self.gust_left = 0.35 + 0.25 * self.rng.unit();
            self.next_gust = self.h + 0.9 + 0.9 * self.rng.unit() / self.season.gusts.max(0.3);
            self.events.push(Event::Gust(g));
        }
        let target = if self.gust_left > 0.0 {
            0.25 + self.season.gusts
        } else if afternoon {
            0.3
        } else {
            0.1
        };
        self.wind += (target - self.wind) * (dh / 0.08).min(1.0);
    }

    /// One step of the mound's air, `dh` hours.
    fn step(&mut self, dh: f64) {
        self.h += dh;
        self.weather(dh);
        let o: [f64; DOORS] = std::array::from_fn(|i| self.doors[i].openness());
        // what the open mouths let in: the outside air, pushed in harder by the wind
        let mouths = o[APEX] + 0.7 * (o[FLANK_L] + o[FLANK_R]);
        let x = mouths * (0.6 + 2.6 * self.wind);
        // the skin: thin, quick to warm in the sun and to cool at night
        let solar = if self.on[0] { 9.0 * self.sun } else { 0.0 };
        self.tf += ((self.ta + solar - self.tf) / 0.6 + x * 0.6 * (self.ta - self.tf)) * dh;
        // the core: thick soil, slow; with that switch off it follows the air as the skin does
        let tau = if self.on[1] { 7.0 } else { 0.6 };
        let core = self.ta + if self.on[1] { 0.45 * solar } else { solar };
        self.tc += ((core - self.tc) / tau + x * 0.35 * (self.ta - self.tc)) * dh;
        // the loop through the nest: the chimney's foot in series with the two side tunnels
        let sides = 0.5 * (o[BASE_L] + o[BASE_R]);
        let nest = 2.0 * o[FOOT] * sides / (o[FOOT] + sides + 1e-6);
        self.through_nest = nest;
        let dt_loop = self.tf - self.tc;
        // weak by day, strong at night (as measured; see SOURCES.md)
        let k = if dt_loop > 0.0 { 0.55 } else { 1.0 };
        self.q = 0.12 * k * dt_loop * (0.35 + 0.65 * nest);
        let e = self.q.abs() * nest;
        // the air coming into the nest: down the chimney by day, down the cold outer channels at night
        let inflow = if self.q > 0.0 { self.tc } else { self.tf };
        let soil = 23.0 + 1.0 * (self.season.mean - 18.5);
        let colony = self.season.colony;
        let open_nest = 0.6 * x * nest;
        // (the nest is deep and its soil heavy: it moves at half the pace of what drives it)
        self.tn += 0.5
            * ((soil - self.tn) / 8.0
                + colony * 0.35
                + 0.3 * e * (inflow - self.tn)
                + open_nest * (self.ta - self.tn))
            * dh;
        // CO2: the colony and its fungus breathe it out; the loop carries it to the mound's air, which leaks
        // it through the porous wall and out of any open mouth
        // (the colony and its fungus breathe faster the warmer they are)
        let q10 = (1.0 + 0.07 * (self.tn - 27.0)).clamp(0.5, 1.8);
        let breathe = if self.on[2] {
            1.3 * q10 * self.season.colony
        } else {
            0.0
        };
        let swap = 0.9 * e * (self.cn - self.cm);
        self.cn += (breathe - swap - 0.05 * (self.cn - 0.04)) * dh;
        self.cm += (0.45 * swap - (0.3 + 1.6 * x) * (self.cm - 0.04)) * dh;
        if !self.on[2] {
            self.cn += (0.04 - self.cn) * (dh / 0.15).min(1.0);
            self.cm += (0.04 - self.cm) * (dh / 0.15).min(1.0);
        }
        // the garden is kept damp by wet soil brought up from below; dry air through an open mouth takes it
        let drying = x * (0.3 + 0.4 * nest) * 0.6;
        self.wet += (0.35 * (0.97 - self.wet) - drying * (self.wet - 0.2)) * dh;
        self.tn = self.tn.clamp(-5.0, 55.0);
        self.tf = self.tf.clamp(-10.0, 70.0);
        self.tc = self.tc.clamp(-10.0, 60.0);
        self.cn = self.cn.clamp(0.0, 20.0);
        self.cm = self.cm.clamp(0.0, 20.0);
        self.wet = self.wet.clamp(0.0, 1.0);
    }

    /// How far out of its band the garden is, and the harm it takes over `dh` hours.
    fn judge(&mut self, dh: f64) {
        self.heat = ((self.tn - WARM_HI) / 2.5).max(0.0);
        self.chill = ((WARM_LO - self.tn) / 2.5).max(0.0);
        self.stale = ((self.cn - STALE) / 1.5).max(0.0);
        self.dry = ((DRY - self.wet) / 0.15).max(0.0);
        let b = self.heat + self.dry;
        let w = self.chill + self.stale;
        let harm = 0.3 * (b + w).min(3.0) * dh;
        if harm > 0.0 {
            let share = if b + w > 0.0 { b / (b + w) } else { 0.5 };
            self.brown += harm * share;
            self.weed += harm * (1.0 - share);
            let all = b + w;
            for (c, x) in self
                .cause
                .iter_mut()
                .zip([self.heat, self.dry, self.chill, self.stale])
            {
                *c += harm * x / all;
            }
            self.health -= harm;
        } else {
            // a comb out of trouble grows back, slowly
            let heal = (0.04 * dh).min(1.0 - self.health);
            let total = self.brown + self.weed;
            if total > 0.0 && heal > 0.0 {
                self.brown -= heal * self.brown / total;
                self.weed -= heal * self.weed / total;
                self.health += heal;
            }
        }
        self.health = self.health.clamp(0.0, 1.0);
        let alarm = self.alarm() > 0.15;
        if alarm && !self.alarmed {
            self.events.push(Event::Alarm);
        }
        self.alarmed = alarm;
    }

    /// The cause that has done the garden the most harm today.
    pub fn worst(&self) -> Loss {
        let mut k = 0;
        for i in 1..4 {
            if self.cause[i] > self.cause[k] {
                k = i;
            }
        }
        [Loss::Heat, Loss::Dry, Loss::Chill, Loss::Stale][k]
    }

    /// How near each cause is to harming the garden now (heat, dry, chill, stale): 0 well inside the band,
    /// 1 at its edge, more past it.
    pub fn near(&self) -> [f64; 4] {
        [
            1.0 + (self.tn - WARM_HI) / 1.5,
            1.0 + (DRY - self.wet) / 0.1,
            1.0 + (WARM_LO - self.tn) / 1.5,
            1.0 + (self.cn - STALE) / 1.2,
        ]
        .map(|x| x.max(0.0))
    }

    /// How alarmed the colony is (0 calm .. 1 and more).
    pub fn alarm(&self) -> f64 {
        if self.phase != Phase::Play {
            return 0.0;
        }
        (self.heat + self.chill + self.stale + self.dry).min(2.0)
    }

    /// The save: the go and how far it has got.
    pub fn save(&self) -> String {
        let mut s = format!(
            "1 {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            self.h,
            self.season.seed,
            self.won,
            self.tally,
            self.tf,
            self.tc,
            self.tn,
            self.cn,
            self.cm,
            self.wet,
            self.health,
            self.brown,
            self.weed,
            self.goes
        );
        for d in &self.doors {
            s.push_str(if d.open { " 1" } else { " 0" });
        }
        s
    }

    /// Takes a save back; anything unreadable leaves the mound as it is.
    pub fn restore(&mut self, saved: &str) {
        let v: Vec<&str> = saved.split_whitespace().collect();
        if v.len() != 15 + DOORS || v[0] != "1" {
            return;
        }
        let f = |i: usize| v[i].parse::<f64>().ok().filter(|x| x.is_finite());
        let (Some(h), Ok(seed), Ok(won), Ok(tally)) = (
            f(1),
            v[2].parse::<u64>(),
            v[3].parse::<u32>(),
            v[4].parse::<u32>(),
        ) else {
            return;
        };
        let nums: Option<Vec<f64>> = (5..14).map(f).collect();
        let Some(n) = nums else { return };
        self.won = won.min(1000);
        self.tally = tally.min(100_000);
        self.begin(seed);
        self.goes = v[14].parse::<u64>().unwrap_or(1).max(1);
        self.h = h.clamp(DAWN, DAWN + HOURS - 0.01);
        self.tf = n[0].clamp(-10.0, 70.0);
        self.tc = n[1].clamp(-10.0, 60.0);
        self.tn = n[2].clamp(-5.0, 55.0);
        self.cn = n[3].clamp(0.0, 20.0);
        self.cm = n[4].clamp(0.0, 20.0);
        self.wet = n[5].clamp(0.0, 1.0);
        self.health = n[6].clamp(0.01, 1.0);
        self.brown = n[7].clamp(0.0, 1.0);
        self.weed = n[8].clamp(0.0, 1.0);
        for (i, d) in self.doors.iter_mut().enumerate() {
            d.open = v[15 + i] == "1";
            d.work = 0.0;
        }
        self.ta = self.air(self.h);
        self.sun = self.sun_at(self.h);
        self.next_gust = self.h.max(13.2);
        self.events.clear();
    }
}
