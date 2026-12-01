//! The monarchs, each with a body temperature (its thorax's, °C) that the sun raises and the air takes
//! away, and what it does following from it (SOURCES.md has the numbers and where they come from):
//!
//! - hung closed in the shade, it cannot fly below its threshold (12.7 to 16 °C, mean 14.35);
//! - in the sun it opens its wings to bask, and in under a minute is well above it; warm, it pours off
//!   into the light and flies about;
//! - when a cloud comes and it is cooling fast while still warm, it takes off (the cloud response), flies a
//!   while, and settles again in shade among the others; one the cold catches in the air glides down to a
//!   bough below it, or the floor, where it crawls (above about 5 °C) to a trunk and climbs back up;
//! - and warm ones stream down to the stream to drink, turning back when a cloud covers the sun.
//!
//! Time runs `TIME` times faster than the forest's (the paper's minutes become the toy's seconds).

use crate::grove::{Grove, MID, NEAR};
use crate::perch::{self, Slot, Want};
use crate::rng::Rng;
use crate::sky::Sky;

/// The toy's seconds to the forest's.
pub const TIME: f32 = 30.0;
/// The heat a monarch loses to the air, a second: Masters et al. (1988), quoted by Calvert et al. (1992):
/// moved into shade at 11.3 °C, a basking monarch fell from 29 °C to below 12.7 °C in under 7 minutes:
/// ln((29 - 11.3) / (12.7 - 11.3)) / 420 s.
pub const LOSS: f32 = 0.00604 * TIME;
/// What full sun gives a basking monarch: enough to hold it at 29 °C in that air.
pub const SUN: f32 = LOSS * (29.0 - 11.3);
/// Its flight threshold ranges over 12.7 to 16 °C (Masters et al. 1988, via Calvert et al. 1992).
pub const THRESH: [f32; 2] = [12.7, 16.0];
/// It can still crawl at 5 °C (Calvert, Journey North).
pub const CRAWL: f32 = 5.0;
/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = ["Warm in the sun", "Cluster together", "Go down to drink"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    /// Hung closed on its slot.
    Hang,
    /// Hung with its wings open to the sun.
    Bask,
    /// Flying about.
    Fly,
    /// Flying to a slot.
    Settle,
    /// Too cold to fly: gliding down to a slot below, or the floor.
    Glide,
    /// On the floor.
    Ground,
    /// Crawling up a trunk.
    Climb,
    /// Walking along the boughs to a place of its own.
    Walk,
    /// Flying down to the stream, and drinking there.
    ToWater,
    Drink,
}

pub struct Monarch {
    pub p: [f32; 2],
    pub v: [f32; 2],
    /// Its scale with distance (1 on a near bough).
    pub z: f32,
    pub temp: f32,
    pub thresh: f32,
    pub state: State,
    pub slot: Option<Slot>,
    pub goal: [f32; 2],
    pub timer: f32,
    /// The wings' beat (radians) and its heading.
    pub phase: f32,
    pub head: f32,
    pub seed: u32,
    /// How fast it is warming (°C a toy second, smoothed).
    pub trend: f32,
    /// Taken off because it was cooling: settles in shade.
    pub restless: bool,
}

pub struct Swarm {
    pub m: Vec<Monarch>,
    pub on: [bool; 3],
    cols: std::rc::Rc<[(u16, u16)]>,
    /// Every column, bare ones too: with the clustering rule off they spread along the whole boughs.
    bare: std::rc::Rc<[(u16, u16)]>,
    rng: Rng,
}

/// What a step needs from the world.
pub struct World<'a> {
    pub grove: &'a mut Grove,
    pub sky: &'a Sky,
    pub dt: f32,
}

impl Swarm {
    /// An empty swarm (`seed` fills it).
    pub fn new(grove: &mut Grove, n: usize, seed: u32) -> Swarm {
        let mut s = Swarm {
            m: Vec::new(),
            on: [true; 3],
            cols: perch::columns(grove).into(),
            bare: perch::all_columns(grove).into(),
            rng: Rng::new(seed),
        };
        s.m.reserve(n);
        s
    }

    /// Seeds `n` more monarchs as the toy opens (a slice of `Toy::warm`).
    pub fn seed(&mut self, grove: &mut Grove, sky: &Sky, n: usize) {
        for _ in 0..n {
            let i = self.m.len() as u32;
            self.seed_one(grove, sky, i);
        }
    }

    /// One monarch as the toy opens: most hung in clusters, those in the beam basking or flying.
    fn seed_one(&mut self, g: &mut Grove, sky: &Sky, i: u32) {
        let r = &mut self.rng;
        let from = [r.range(-20.0, 410.0), r.range(20.0, 620.0)];
        let thresh = r.range(THRESH[0], THRESH[1]);
        let mut m = Monarch {
            p: from,
            v: [0.0; 2],
            z: 1.0,
            temp: crate::sky::AIR,
            thresh,
            state: State::Hang,
            slot: None,
            goal: from,
            timer: r.range(2.0, 12.0),
            phase: r.range(0.0, std::f32::consts::TAU),
            head: r.range(0.0, std::f32::consts::TAU),
            seed: crate::rng::hash(i.wrapping_mul(2_654_435_761) ^ 0x6A09),
            trend: 0.0,
            restless: false,
        };
        let lit = sky.light(from);
        if lit > 0.5 && r.chance(0.04) {
            m.state = State::Fly;
            m.temp = r.range(22.0, 28.0);
            m.z = r.range(0.5, 1.7);
        } else {
            let light = |p: [f32; 2]| sky.light(p);
            let want = Want {
                from,
                cluster: true,
                shade: false,
                reach: 400.0,
                below: None,
            };
            if let Some(s) = perch::choose(g, &self.cols, r, want, &light, 24) {
                m.p = perch::at(g, s);
                m.z = perch::scale(g, s);
                m.slot = Some(s);
                let l = sky.light(m.p);
                m.temp = crate::sky::AIR + (29.0 - 11.3) * l * 0.9;
                if l > 0.3 {
                    m.state = State::Bask;
                }
            }
        }
        self.m.push(m);
    }

    /// The step: each monarch's heat, then what it does.
    pub fn step(&mut self, w: &mut World) {
        let (air, wind) = w.sky.air();
        for i in 0..self.m.len() {
            let m = &self.m[i];
            let mut light = w.sky.light(m.p);
            if let (State::Hang | State::Bask, Some(s)) = (m.state, m.slot) {
                if !perch::exposed(w.grove, s) {
                    light *= 0.3;
                }
            }
            self.heat(i, w, light, air, wind);
            self.act(i, w, light);
        }
    }

    fn heat(&mut self, i: usize, w: &World, light: f32, air: f32, wind: f32) {
        let m = &mut self.m[i];
        let (absorb, loss) = match m.state {
            State::Bask | State::Drink => (1.0, 1.0),
            State::Hang => {
                // others round it keep its heat in (drawn: how much)
                let h = m.slot.map(|s| perch::huddled(w.grove, s)).unwrap_or(0.0);
                (0.55, 1.0 - 0.5 * h)
            }
            State::Ground | State::Climb | State::Walk => (0.55, 1.0),
            _ => (0.6, 1.6),
        };
        let sun = if self.on[0] {
            SUN * absorb * light
        } else {
            0.0
        };
        let d = LOSS * wind * loss * (air - m.temp) + sun;
        m.temp += d * w.dt;
        m.trend += (d - m.trend) * (w.dt * 3.0).min(1.0);
    }

    fn act(&mut self, i: usize, w: &mut World, light: f32) {
        match self.m[i].state {
            State::Hang | State::Bask => self.hung(i, w, light),
            State::Fly => self.fly(i, w, light),
            State::Settle => self.settle(i, w),
            State::Glide => self.glide(i, w),
            State::Ground | State::Climb => self.crawl(i, w, light),
            State::Walk => self.walk(i, w),
            State::ToWater | State::Drink => self.water(i, w, light),
        }
        let m = &mut self.m[i];
        if matches!(m.state, State::Fly | State::Settle | State::ToWater) {
            m.phase += w.dt * std::f32::consts::TAU * (4.5 + (m.seed % 7) as f32 * 0.25);
        } else if m.state == State::Glide {
            m.phase += w.dt * std::f32::consts::TAU * 1.5;
        }
    }

    fn hung(&mut self, i: usize, w: &mut World, light: f32) {
        let on = self.on;
        let dt = w.dt;
        let r = self.rng.f();
        let m = &mut self.m[i];
        if let Some(s) = m.slot {
            m.p = perch::at(w.grove, s);
        }
        // a cloud: still warm but cooling fast as the sun goes, it takes off (not a gust's chill)
        if m.temp > m.thresh && m.trend < -1.4 && w.sky.gust < 0.1 {
            self.take_off(i, w, true);
            return;
        }
        let m = &mut self.m[i];
        let sunny = on[0] && light > 0.25 && m.temp > 11.0;
        m.state = if sunny {
            State::Bask
        } else if light < 0.15 || !on[0] {
            State::Hang
        } else {
            m.state
        };
        if m.state == State::Bask && m.temp > m.thresh + 5.0 && r < 0.035 * dt {
            self.take_off(i, w, false);
            return;
        }
        // among others with the rule off: it lets go and glides off to a place of its own
        let loose = !on[1]
            && self.m[i]
                .slot
                .is_some_and(|s| perch::huddled(w.grove, s) > 0.0);
        if loose && r < 0.4 * dt {
            self.spread(i, w);
        }
    }

    /// With the clustering rule off: it walks out along the boughs to a place with no one beside it, or,
    /// finding none near, lets go and glides down.
    fn spread(&mut self, i: usize, w: &mut World) {
        let p = self.m[i].p;
        let light = |q: [f32; 2]| w.sky.light(q);
        let want = Want {
            from: p,
            cluster: false,
            shade: false,
            reach: 70.0,
            below: None,
        };
        let cols = self.bare.clone();
        match perch::choose(w.grove, &cols, &mut self.rng, want, &light, 60) {
            Some(s) => {
                let m = &mut self.m[i];
                if let Some(old) = m.slot.replace(s) {
                    perch::free(w.grove, old);
                }
                m.state = State::Walk;
            }
            None if self.rng.chance(0.03) => self.let_go(i, w),
            None => {}
        }
    }

    pub(crate) fn take_off(&mut self, i: usize, w: &mut World, restless: bool) {
        let r = self.rng.f();
        let m = &mut self.m[i];
        if let Some(s) = m.slot.take() {
            perch::free(w.grove, s);
        }
        m.state = State::Fly;
        m.restless = restless;
        m.timer = if restless {
            3.0 + 5.0 * r
        } else {
            3.0 + 6.0 * r
        };
        m.head = -std::f32::consts::FRAC_PI_2 + (r - 0.5) * 2.4;
        m.v = [0.0, -20.0 * m.z];
    }

    /// Lets go of its slot and glides down (the cold, a gust, or the clustering rule turned off).
    pub fn let_go(&mut self, i: usize, w: &mut World) {
        let m = &mut self.m[i];
        if let Some(s) = m.slot.take() {
            perch::free(w.grove, s);
        }
        m.state = State::Glide;
        self.glide_goal(i, w);
    }

    fn glide_goal(&mut self, i: usize, w: &mut World) {
        // in a gust it falls downwind
        let p = self.m[i].p;
        let p = [p[0] + 90.0 * w.sky.gust * w.sky.gust_dir, p[1]];
        let light = |q: [f32; 2]| w.sky.light(q);
        let want = Want {
            from: p,
            cluster: self.on[1],
            shade: false,
            reach: 260.0,
            below: Some(p[1]),
        };
        let tries = if self.on[1] { 40 } else { 90 };
        let cols = self.columns();
        let s = perch::choose(w.grove, &cols, &mut self.rng, want, &light, tries);
        let m = &mut self.m[i];
        m.slot = s;
        m.goal = match s {
            Some(s) => perch::at(w.grove, s),
            None => {
                let depth = ((m.z - 0.45) / 1.1).clamp(0.0, 1.0);
                // never above it: one already low lands where it is
                let floor = w.grove.floor_at(depth).max(m.p[1]);
                [p[0] + (m.seed % 60) as f32 - 30.0, floor]
            }
        };
    }

    /// Chooses a slot to fly to and goes.
    pub(crate) fn go_settle(&mut self, i: usize, w: &mut World) {
        let p = self.m[i].p;
        let light = |q: [f32; 2]| w.sky.light(q);
        let want = Want {
            from: p,
            cluster: self.on[1],
            shade: self.m[i].restless,
            reach: 320.0,
            below: None,
        };
        let cols = self.columns();
        match perch::choose(w.grove, &cols, &mut self.rng, want, &light, 28) {
            Some(s) => {
                let m = &mut self.m[i];
                m.slot = Some(s);
                m.goal = perch::at(w.grove, s);
                m.state = State::Settle;
            }
            None => self.m[i].timer = 2.0,
        }
    }

    /// The share of them in the air now.
    pub fn flying(&self) -> f32 {
        let n = self
            .m
            .iter()
            .filter(|m| matches!(m.state, State::Fly | State::Settle | State::ToWater))
            .count();
        n as f32 / self.m.len().max(1) as f32
    }

    /// A cold gust: those outermost on the clusters are shaken off (drawn), and the chill does the rest.
    pub fn gust(&mut self, w: &mut World) {
        for i in 0..self.m.len() {
            let outer = self.m[i].slot.is_some_and(|s| s.row >= 2);
            let hung = matches!(self.m[i].state, State::Hang | State::Bask);
            if hung && outer && self.rng.chance(0.35) {
                self.let_go(i, w);
            }
        }
    }

    pub fn set(&mut self, k: usize, on: bool) {
        if let Some(o) = self.on.get_mut(k) {
            *o = on;
        }
    }

    /// Which cel a monarch is drawn on when it is not flying.
    pub fn cel(m: &Monarch) -> u8 {
        if m.z > 0.8 {
            NEAR
        } else {
            MID
        }
    }

    /// The columns a monarch chooses among under the clustering rule as it is now: the clusters' with it
    /// on, every column with it off (a shared handle: cheap).
    pub fn columns(&self) -> std::rc::Rc<[(u16, u16)]> {
        if self.on[1] {
            self.cols.clone()
        } else {
            self.bare.clone()
        }
    }

    pub fn rng(&mut self) -> &mut Rng {
        &mut self.rng
    }
}
