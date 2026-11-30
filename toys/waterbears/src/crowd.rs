//! The others in the moss's water: bdelloid rotifers, which crawl like leeches (head, then tail) and anchor
//! to whirl their two wheels of cilia; nematodes, thrashing in waves; and what the bears leave: eggs and the
//! cuticles they moult. Rotifers and nematodes dry out too, a rotifer drawn into a ball, a nematode coiled,
//! and come back with water.

use crate::bear::{DRY, WAKE};
use crate::event::Event;
use crate::water::Water;
use crate::world::{add, at, dir, dist, ease, fin, scale, sub, wrap, Rng};

/// A rotifer's length stretched out (µm); a nematode's.
pub const ROT_LEN: f32 = 340.0;
pub const WORM_LEN: f32 = 540.0;
/// A nematode's spine, in points.
pub const WN: usize = 22;
/// An inch-worming rotifer's cycle (s), and the speed of a nematode's head (µm/s).
const CRAWL_S: f32 = 1.5;
const WORM_V: f32 = 75.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RState {
    Crawl,
    Feed,
    Dry,
}

pub struct Rotifer {
    /// the foot, where it holds on
    pub foot: [f32; 2],
    pub head: f32,
    /// how far it is stretched out (0.45 .. 1)
    pub ext: f32,
    pub state: RState,
    pub t: f32,
    pub dur: f32,
    phase: f32,
    /// its wheels: how far out (0..1), and how far turned
    pub corona: f32,
    pub spin: f32,
    /// drawn into a ball (0..1)
    pub ball: f32,
    pub shrink: f32,
    pub seed: u32,
    pub gone: bool,
}

impl Rotifer {
    pub fn new(foot: [f32; 2], head: f32, rng: &mut Rng) -> Rotifer {
        Rotifer {
            foot,
            head,
            ext: 0.6,
            state: RState::Crawl,
            t: 0.0,
            dur: rng.range(3.0, 7.0),
            phase: rng.f(),
            corona: 0.0,
            spin: 0.0,
            ball: 0.0,
            shrink: 0.0,
            seed: rng.u32(),
            gone: false,
        }
    }

    /// Its length now (µm).
    pub fn len(&self) -> f32 {
        ROT_LEN * (0.45 + 0.55 * self.ext) * (1.0 - 0.62 * self.ball.max(self.shrink))
    }

    /// A point a share `u` of the way from foot (0) to head (1).
    pub fn body(&self, u: f32) -> [f32; 2] {
        at(self.foot, dir(self.head), self.len() * u, 0.0)
    }

    pub fn nudge(&mut self, ev: &mut Vec<Event>, x: f32) {
        self.shrink = 1.0;
        if self.state == RState::Feed {
            self.state = RState::Crawl;
            self.t = 0.0;
            ev.push(Event::Wheels { x, on: false });
        }
    }

    pub fn step(
        &mut self,
        dt: f32,
        water: &Water,
        size: [f32; 2],
        rng: &mut Rng,
        ev: &mut Vec<Event>,
    ) {
        self.t += dt;
        self.shrink = (self.shrink - dt * 1.2).max(0.0);
        let wet = water.at(self.body(0.5));
        let x = (self.foot[0] / size[0]).clamp(0.0, 1.0);
        match self.state {
            RState::Dry => {
                ease(&mut self.ball, 1.0, 0.5, dt);
                ease(&mut self.corona, 0.0, 0.1, dt);
                if wet > WAKE {
                    self.state = RState::Crawl;
                    self.t = 0.0;
                    self.dur = rng.range(2.0, 5.0);
                }
                return;
            }
            _ if wet < DRY => {
                if self.state == RState::Feed {
                    ev.push(Event::Wheels { x, on: false });
                }
                self.state = RState::Dry;
                self.t = 0.0;
                return;
            }
            RState::Crawl => self.crawl(dt, water, size, rng),
            RState::Feed => {
                ease(&mut self.ext, 1.0, 0.4, dt);
                ease(&mut self.corona, 1.0, 0.35, dt);
                self.spin += dt * 2.4 * self.corona;
            }
        }
        ease(&mut self.ball, 0.0, 1.2, dt);
        if self.t > self.dur && self.ball < 0.2 {
            self.t = 0.0;
            if self.state == RState::Crawl {
                self.state = RState::Feed;
                self.dur = rng.range(5.0, 11.0);
                ev.push(Event::Wheels { x, on: true });
            } else {
                self.state = RState::Crawl;
                self.dur = rng.range(3.0, 8.0);
                ev.push(Event::Wheels { x, on: false });
            }
        }
        if self.state != RState::Feed {
            ease(&mut self.corona, 0.0, 0.15, dt);
        }
        self.foot = [
            fin(self.foot[0], size[0] * 0.5).clamp(-60.0, size[0] + 60.0),
            fin(self.foot[1], size[1] * 0.5).clamp(-60.0, size[1] + 60.0),
        ];
    }

    /// Inch-worming: the head reaches forward with the foot held, then the foot is drawn up to the head.
    fn crawl(&mut self, dt: f32, water: &Water, size: [f32; 2], rng: &mut Rng) {
        let before = self.phase;
        self.phase = (self.phase + dt / CRAWL_S) % 1.0;
        if self.phase < 0.5 {
            self.ext = 0.5 + self.phase;
            if before > self.phase {
                // a new reach: a little turn, away from the edges and the dry
                let ahead = self.body(1.3);
                let c = [size[0] * 0.5, size[1] * 0.5];
                let out = ahead[0] < 40.0
                    || ahead[1] < 40.0
                    || ahead[0] > size[0] - 40.0
                    || ahead[1] > size[1] - 40.0;
                let to = (c[1] - self.foot[1]).atan2(c[0] - self.foot[0]);
                self.head += rng.sym() * 0.5;
                if out || water.at(ahead) < 0.5 {
                    self.head += wrap(to - self.head) * 0.7;
                }
            }
        } else {
            let tip = self.body(1.0);
            self.ext = 1.0 - (self.phase - 0.5);
            let l = self.len();
            self.foot = sub(tip, scale(dir(self.head), l));
        }
    }
}

pub struct Worm {
    pub pts: [[f32; 2]; WN],
    pub heading: f32,
    pub phase: f32,
    pub coil: f32,
    pub dry: bool,
    pub lash: f32,
    pub seed: u32,
}

impl Worm {
    pub fn new(head: [f32; 2], heading: f32, rng: &mut Rng) -> Worm {
        let seg = WORM_LEN / (WN - 1) as f32;
        let mut pts = [[0.0; 2]; WN];
        for (i, p) in pts.iter_mut().enumerate() {
            let w = (i as f32 * 0.5).sin() * 18.0;
            *p = at(head, dir(heading), -seg * i as f32, w);
        }
        Worm {
            pts,
            heading,
            phase: rng.f() * 6.0,
            coil: 0.0,
            dry: false,
            lash: 0.0,
            seed: rng.u32(),
        }
    }

    pub fn nudge(&mut self, ev: &mut Vec<Event>, x: f32) {
        if !self.dry {
            self.pts.reverse();
            let (a, b) = (self.pts[0], self.pts[1]);
            self.heading = (a[1] - b[1]).atan2(a[0] - b[0]);
            self.lash = 1.5;
            ev.push(Event::Lash { x });
        }
    }

    pub fn step(
        &mut self,
        dt: f32,
        water: &Water,
        size: [f32; 2],
        rng: &mut Rng,
        ev: &mut Vec<Event>,
    ) {
        let mid = self.pts[WN / 2];
        let wet = water.at(mid);
        if !self.dry && wet < DRY {
            self.dry = true;
        } else if self.dry && wet > WAKE {
            self.dry = false;
            self.lash = 1.0;
            ev.push(Event::Lash {
                x: (mid[0] / size[0]).clamp(0.0, 1.0),
            });
        }
        if self.dry {
            ease(&mut self.coil, 1.0, 0.8, dt);
            self.coil_up(dt, mid);
            return;
        }
        ease(&mut self.coil, 0.0, 0.6, dt);
        self.lash = (self.lash - dt).max(0.0);
        let fast = 1.0 + 1.5 * self.lash;
        self.phase += dt * std::f32::consts::TAU * 1.1 * fast;
        // turn: a slow drift, away from the edge and the dry
        let ahead = at(self.pts[0], dir(self.heading), 120.0, 0.0);
        let c = [size[0] * 0.5, size[1] * 0.5];
        let to = (c[1] - self.pts[0][1]).atan2(c[0] - self.pts[0][0]);
        let out = ahead[0] < 30.0
            || ahead[1] < 30.0
            || ahead[0] > size[0] - 30.0
            || ahead[1] > size[1] - 30.0;
        self.heading += rng.sym() * 0.6 * dt;
        if out || water.at(ahead) < 0.5 {
            self.heading += wrap(to - self.heading) * 1.5 * dt;
        }
        let swing = self.heading + 0.85 * self.phase.sin();
        self.pts[0] = at(self.pts[0], dir(swing), WORM_V * fast * dt, 0.0);
        self.follow();
        self.pts[0] = [
            fin(self.pts[0][0], size[0] * 0.5).clamp(-80.0, size[0] + 80.0),
            fin(self.pts[0][1], size[1] * 0.5).clamp(-80.0, size[1] + 80.0),
        ];
    }

    /// Each point of the spine follows the one ahead at a segment's length.
    fn follow(&mut self) {
        let seg = WORM_LEN / (WN - 1) as f32;
        for i in 1..WN {
            let d = sub(self.pts[i], self.pts[i - 1]);
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
            self.pts[i] = add(self.pts[i - 1], scale(d, seg / l));
        }
    }

    /// Drying, it coils into a flat spiral about its middle.
    fn coil_up(&mut self, dt: f32, mid: [f32; 2]) {
        let turns = 1.7;
        let k = 1.0 - (-dt / 0.7).exp();
        for i in 0..WN {
            let u = i as f32 / (WN - 1) as f32;
            let a = self.heading + u * turns * std::f32::consts::TAU;
            let r = 30.0 + 26.0 * u;
            let to = [mid[0] + a.cos() * r, mid[1] + a.sin() * r];
            self.pts[i] = add(self.pts[i], scale(sub(to, self.pts[i]), k));
        }
    }
}

/// An egg: the herbivore's ornamented one laid freely, or the carnivore's smooth one in its cuticle.
pub struct Egg {
    pub p: [f32; 2],
    pub age: f32,
    pub hatch: f32,
    pub ornate: bool,
    pub seed: u32,
}

/// A cast cuticle: the outline of the bear that left it, claws and all.
pub struct Cuticle {
    pub p: [f32; 2],
    pub head: f32,
    pub len: f32,
    pub age: f32,
    pub seed: u32,
}

/// Whether `p` is within `r` of any point of a rotifer's body.
pub fn touches(r: &Rotifer, p: [f32; 2], reach: f32) -> bool {
    (0..=6).any(|i| dist(r.body(i as f32 / 6.0), p) < reach)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rotifer_crawls_and_a_worm_coils_when_dry() {
        let mut water = Water::new(1200.0, 2600.0);
        let mut rng = Rng::new(2);
        let mut ev = Vec::new();
        let mut r = Rotifer::new([600.0, 1500.0], 0.3, &mut rng);
        let mut w = Worm::new([500.0, 1800.0], 1.0, &mut rng);
        let f0 = r.foot;
        for _ in 0..90 {
            r.step(1.0 / 30.0, &water, [1200.0, 2600.0], &mut rng, &mut ev);
            w.step(1.0 / 30.0, &water, [1200.0, 2600.0], &mut rng, &mut ev);
        }
        assert!(dist(r.foot, f0) > 30.0 || r.state == RState::Feed);
        water.holds = false;
        for _ in 0..150 {
            water.step(1.0 / 30.0, &[]);
            r.step(1.0 / 30.0, &water, [1200.0, 2600.0], &mut rng, &mut ev);
            w.step(1.0 / 30.0, &water, [1200.0, 2600.0], &mut rng, &mut ev);
        }
        assert_eq!(r.state, RState::Dry);
        assert!(w.dry && w.coil > 0.9);
    }
}
