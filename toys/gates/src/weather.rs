//! The highlands' weather by the season (`sky::season`): in the long rains clouds build over the ridge
//! nearly every day and break in rain, and in their later months in hail; in the dry season the sky is
//! clear and the wind blows dry and dusty; the short rains bring a cloud now and then and a shower.
//!
//! A cloud is a store: it comes, its underside opens like a pair of doors, and what it holds comes out,
//! rain, hail or wind, for a few seconds; then it drifts off spent. A finger on the sky opens one there.
//! Everything here is in points (the toy's layout turns it into pixels) and bounded, so no storm of
//! fingers grows it.

use crate::sky::Season;

pub const MAX_CLOUDS: usize = 6;
pub const MAX_DROPS: usize = 520;
pub const MAX_HAIL: usize = 140;
pub const MAX_GUSTS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Store {
    Rain,
    Hail,
    Wind,
}

/// Seconds a hailstone lies before it has melted.
pub const MELT: f32 = 1.6;

#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub x: f32,
    pub y: f32,
    /// Its half-width, points.
    pub r: f32,
    pub age: f32,
    pub store: Store,
    pub seed: f32,
    /// How long it pours.
    pub pours: f32,
}

impl Cloud {
    /// How far grown (0..1): it comes in over a second.
    pub fn grown(&self) -> f32 {
        (self.age / 1.0).clamp(0.0, 1.0)
    }
    /// How far its doors are open (0..1).
    pub fn open(&self) -> f32 {
        let a = ((self.age - 0.9) / 0.6).clamp(0.0, 1.0);
        let close = ((self.age - 0.9 - self.pours) / 1.0).clamp(0.0, 1.0);
        a * (1.0 - close)
    }
    pub fn pouring(&self) -> bool {
        self.age > 1.2 && self.age < 1.2 + self.pours
    }
    pub fn gone(&self) -> bool {
        self.age > self.pours + 6.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    /// Where it meets the ground (points).
    pub floor: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub floor: f32,
    pub r: f32,
    /// Seconds lying on the ground (melting away).
    pub lying: f32,
    pub seed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Gust {
    pub x: f32,
    pub y: f32,
    pub len: f32,
    pub age: f32,
    pub life: f32,
    pub seed: f32,
}

/// What the weather did this step, for the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A cloud's doors opened (where across the screen, -1..1).
    Opened {
        store: Store,
        pan: f32,
    },
    /// A hailstone hit (how hard 0..1; on the church's roof or the ground).
    Hit {
        pan: f32,
        hard: f32,
        roof: bool,
    },
    Thunder {
        pan: f32,
        near: f32,
    },
}

pub struct Weather {
    pub clouds: Vec<Cloud>,
    pub drops: Vec<Drop>,
    pub hail: Vec<Stone>,
    pub gusts: Vec<Gust>,
    pub events: Vec<Event>,
    /// The wind's strength now (0..1) and which way it blows (+1 to the right).
    pub wind: f32,
    pub wind_dir: f32,
    /// The rain falling now (0..1), for the ear.
    pub rain: f32,
    rng: u32,
    /// Seconds until the season sends a cloud of its own.
    next: f32,
    gust_t: f32,
    /// The screen in points and where the ground begins (the ridge's foot).
    pub w: f32,
    pub h: f32,
    pub ground: f32,
    /// The church roof's span (x0, x1, y), where hail rings.
    pub roof: [f32; 3],
    /// The seasons' weather switched on.
    pub on: bool,
}

impl Weather {
    pub fn new(seed: u32) -> Weather {
        Weather {
            clouds: Vec::with_capacity(MAX_CLOUDS),
            drops: Vec::with_capacity(MAX_DROPS),
            hail: Vec::with_capacity(MAX_HAIL),
            gusts: Vec::with_capacity(MAX_GUSTS),
            events: Vec::with_capacity(32),
            wind: 0.2,
            wind_dir: 1.0,
            rain: 0.0,
            rng: seed | 1,
            next: 2.5,
            gust_t: 0.0,
            w: 393.0,
            h: 852.0,
            ground: 470.0,
            roof: [150.0, 250.0, 760.0],
            on: true,
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// What a cloud of this season holds (the long rains' later months, July to September, hail).
    fn store_for(&mut self, season: Season, month: usize) -> Store {
        if !self.on {
            return Store::Rain;
        }
        match season {
            Season::Rains if (6..=8).contains(&month) && self.rand() < 0.45 => Store::Hail,
            Season::Rains | Season::Short => Store::Rain,
            Season::Dry => Store::Wind,
        }
    }

    /// A cloud opened where a finger touched the sky (points).
    pub fn open_at(&mut self, x: f32, y: f32, season: Season, month: usize) {
        let store = self.store_for(season, month);
        if self.clouds.len() >= MAX_CLOUDS {
            // the oldest moves on to make room
            self.clouds.remove(0);
        }
        let r = 46.0 + 22.0 * self.rand();
        let seed = 1.0 + 97.0 * self.rand();
        let pours = 3.0 + 2.0 * self.rand();
        let y = y.clamp(70.0, (self.ground - 120.0).max(80.0));
        self.clouds.push(Cloud {
            x: x.clamp(-10.0, self.w + 10.0),
            y,
            r,
            age: 0.0,
            store,
            seed,
            pours,
        });
    }

    pub fn step(&mut self, dt: f32, season: Season, month: usize) {
        let dt = dt.clamp(0.0, 0.1);
        // the season's own clouds and wind
        self.next -= dt;
        if self.next <= 0.0 {
            let (gap, sends) = match (self.on, season) {
                (false, _) => (6.0, false),
                (_, Season::Rains) => (5.0, true),
                (_, Season::Short) => (11.0, true),
                (_, Season::Dry) => (8.0, false),
            };
            self.next = gap * (0.7 + 0.6 * self.rand());
            if sends && self.clouds.len() < 3 {
                let x = 40.0 + (self.w - 80.0) * self.rand();
                let y = self.ground * (0.25 + 0.35 * self.rand());
                self.open_at(x, y, season, month);
            }
        }
        let calm = match (self.on, season) {
            (true, Season::Dry) => 0.55,
            (true, Season::Rains) => 0.3,
            _ => 0.15,
        };
        let mut blowing: f32 = calm;
        for c in &self.clouds {
            if c.store == Store::Wind && c.pouring() {
                blowing = blowing.max(1.0);
            }
        }
        self.wind += (blowing - self.wind) * (1.0 - (-dt * 1.2).exp());
        self.drift(dt);
        self.clouds
            .retain(|c| !c.gone() && c.x > -200.0 && c.x < self.w + 200.0);
        self.fall(dt);
        self.blow(dt);
        let falling = self.drops.len() as f32 / MAX_DROPS as f32;
        self.rain += (falling.min(1.0) - self.rain) * (1.0 - (-dt * 3.0).exp());
        if self.events.len() > 32 {
            self.events.drain(..self.events.len() - 32);
        }
    }

    fn drift(&mut self, dt: f32) {
        let drift = self.wind_dir * (4.0 + 14.0 * self.wind);
        for i in 0..self.clouds.len() {
            let mut c = self.clouds[i];
            let was_open = c.open() > 0.05;
            c.age += dt;
            c.x += drift * dt * if c.age > c.pours + 1.5 { 3.0 } else { 1.0 };
            if !was_open && c.open() > 0.05 {
                let pan = (c.x / self.w * 2.0 - 1.0).clamp(-1.0, 1.0);
                self.events.push(Event::Opened {
                    store: c.store,
                    pan,
                });
                if c.store != Store::Wind && self.rand() < 0.5 {
                    let near = 0.4 + 0.6 * self.rand();
                    self.events.push(Event::Thunder { pan, near });
                }
            }
            if c.pouring() {
                self.pour(&c, dt);
            }
            self.clouds[i] = c;
        }
    }

    fn pour(&mut self, c: &Cloud, dt: f32) {
        let w = c.r * c.grown();
        match c.store {
            Store::Rain => {
                let n = (dt * 280.0 * (w / 50.0)).ceil() as usize;
                for _ in 0..n {
                    if self.drops.len() >= MAX_DROPS {
                        break;
                    }
                    let x = c.x + (self.rand() - 0.5) * 1.5 * w;
                    let floor = self.ground - 18.0 * self.rand();
                    let vy = 420.0 + 120.0 * self.rand();
                    self.drops.push(Drop {
                        x,
                        y: c.y + 0.3 * w,
                        vy,
                        floor,
                    });
                }
            }
            Store::Hail => {
                let n = (dt * 40.0 * (w / 50.0)).ceil() as usize;
                for _ in 0..n {
                    if self.hail.len() >= MAX_HAIL {
                        break;
                    }
                    let x = c.x + (self.rand() - 0.5) * 1.0 * w;
                    // it lands on the far ground line, never in front of it
                    let floor = self.ground - 14.0 * self.rand();
                    let r = 1.3 + 1.6 * self.rand();
                    let seed = 1.0 + 50.0 * self.rand();
                    let vx = (self.rand() - 0.5) * 12.0;
                    let vy = 260.0 + 80.0 * self.rand();
                    self.hail.push(Stone {
                        x,
                        y: c.y + 0.3 * w,
                        vx,
                        vy,
                        floor,
                        r,
                        lying: -1.0,
                        seed,
                    });
                }
            }
            Store::Wind => {
                self.gust_t -= dt;
                if self.gust_t <= 0.0 {
                    self.gust_t = 0.08;
                    let y = c.y + (self.rand() - 0.2) * (self.ground - c.y + 120.0);
                    self.gust(c.x, y);
                }
            }
        }
    }

    fn gust(&mut self, x: f32, y: f32) {
        if self.gusts.len() >= MAX_GUSTS {
            return;
        }
        let len = 30.0 + 60.0 * self.rand();
        let life = 1.2 + 0.8 * self.rand();
        let seed = 1.0 + 40.0 * self.rand();
        self.gusts.push(Gust {
            x,
            y,
            len,
            age: 0.0,
            life,
            seed,
        });
    }

    fn fall(&mut self, dt: f32) {
        let slant = self.wind_dir * self.wind * 60.0;
        for d in &mut self.drops {
            d.y += d.vy * dt;
            d.x += slant * dt;
        }
        self.drops.retain(|d| d.y < d.floor);
        let mut hits: [(f32, f32, bool); 4] = [(0.0, 0.0, false); 4];
        let mut n_hits = 0usize;
        for s in &mut self.hail {
            if s.lying >= 0.0 {
                s.lying += dt;
                continue;
            }
            s.vy += 500.0 * dt;
            s.x += (s.vx + slant * 0.5) * dt;
            s.y += s.vy * dt;
            if s.y >= s.floor {
                s.y = s.floor;
                let hard = (s.vy / 600.0).clamp(0.0, 1.0);
                if n_hits < hits.len() && hard > 0.2 {
                    // the near houses' tin roofs ring under the stones that fall over them
                    let roof = s.x > self.roof[0] && s.x < self.roof[1] && s.seed > 25.0;
                    hits[n_hits] = (s.x, hard, roof);
                    n_hits += 1;
                }
                if s.vy > 90.0 {
                    // a bounce scatters it sideways; most break up on the first
                    s.vy *= -0.32;
                    s.vx = s.vx * 0.6 + (s.seed - 26.0) * 2.4;
                    if s.seed > 14.0 && s.vy < -120.0 {
                        s.lying = MELT;
                    }
                } else {
                    s.vy = 0.0;
                    s.lying = 0.0;
                }
            }
        }
        for &(x, hard, roof) in &hits[..n_hits] {
            let pan = (x / self.w * 2.0 - 1.0).clamp(-1.0, 1.0);
            self.events.push(Event::Hit { pan, hard, roof });
        }
        self.hail
            .retain(|s| s.lying < MELT && s.x > -20.0 && s.x < self.w + 20.0);
    }

    fn blow(&mut self, dt: f32) {
        let speed = self.wind_dir * (60.0 + 220.0 * self.wind);
        if self.on && self.wind > 0.45 {
            self.gust_t -= dt * 0.25;
            if self.gust_t <= 0.0 && self.rand() < dt * 6.0 * self.wind {
                let x = if self.wind_dir > 0.0 {
                    -40.0
                } else {
                    self.w + 40.0
                };
                let y = self.ground * (0.4 + 0.9 * self.rand());
                let x = x + self.rand() * self.w * 0.5 * self.wind_dir;
                self.gust(x, y);
            }
        }
        for g in &mut self.gusts {
            g.age += dt;
            g.x += speed * dt;
        }
        self.gusts.retain(|g| g.age < g.life);
    }

    /// The clouds' stores and the like, cleared (a restore of a strange save, a switch).
    pub fn clear(&mut self) {
        self.clouds.clear();
        self.drops.clear();
        self.hail.clear();
        self.gusts.clear();
        self.events.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_storm_of_fingers_stays_bounded() {
        let mut w = Weather::new(7);
        for i in 0..2000 {
            w.open_at((i % 400) as f32, 200.0, Season::Rains, 7);
            w.step(1.0 / 30.0, Season::Rains, 7);
        }
        assert!(w.clouds.len() <= MAX_CLOUDS);
        assert!(w.drops.len() <= MAX_DROPS && w.hail.len() <= MAX_HAIL);
    }

    #[test]
    fn the_dry_season_holds_wind() {
        let mut w = Weather::new(3);
        w.open_at(200.0, 200.0, Season::Dry, 11);
        assert_eq!(w.clouds[0].store, Store::Wind);
        for _ in 0..120 {
            w.step(1.0 / 30.0, Season::Dry, 11);
        }
        assert!(!w.gusts.is_empty());
    }
}
