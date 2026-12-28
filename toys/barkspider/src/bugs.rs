//! What flies over the river in the late afternoon: mayflies dancing in a swarm over the water (males
//! rise on quick wingbeats and float back down, again and again), damselflies drifting along the reeds, and
//! dragonflies hunting fast up and down the river, which see webs and mostly fly round them, and like to
//! perch on a bridge line. Toward dusk more mayflies come up off the water. Each has a depth `z` across
//! the web's plane (m; the web hangs at z = 0): one that crosses it inside the web may be caught.

use crate::ink::Rng;
use crate::web::Sort;

#[derive(Clone, Copy, Debug)]
pub struct Bug {
    pub p: [f64; 2],
    pub z: f64,
    pub v: [f64; 3],
    pub sort: Sort,
    pub phase: f64,
    /// where it keeps to (a mayfly's dance, a dragonfly's next mark)
    pub home: [f64; 2],
    /// a dragonfly perched on the bridge line: seconds left
    pub perched: f64,
    pub gone: bool,
    /// its weave back and forth across the web's plane: how far (m) and how fast (rad/s)
    pub za: f64,
    pub zw: f64,
}

pub struct Bugs {
    pub b: Vec<Bug>,
    rng: Rng,
    /// a mayfly comes up off the water every so often
    rise: f64,
}

/// The most in the air at once.
const MOST: usize = 46;

impl Bugs {
    pub fn new(seed: u64, w: f64, swarm: f64, dragonflies: usize) -> Bugs {
        let mut b = Bugs {
            b: Vec::with_capacity(MOST + 4),
            rng: Rng::new(seed ^ 0xB065),
            rise: 0.0,
        };
        for k in 0..26 {
            // most dance in the swarm; some wander over the whole river
            let at = if k % 5 == 4 { w * b.rng.unit() } else { swarm };
            b.add_mayfly(at, false);
        }
        for _ in 0..3 {
            let (x, y) = (w * b.rng.unit(), 0.6 + 1.2 * b.rng.unit());
            b.add(Sort::Damselfly, [x, y]);
        }
        for _ in 0..dragonflies {
            let (x, y) = (w * b.rng.unit(), 1.5 + 4.0 * b.rng.unit());
            b.add(Sort::Dragonfly, [x, y]);
        }
        b
    }

    /// Forgets the caught (after the catching has looked at every one).
    pub fn tidy(&mut self) {
        self.b.retain(|b| !b.gone);
    }

    fn add(&mut self, sort: Sort, p: [f64; 2]) {
        if self.b.len() >= MOST {
            return;
        }
        let z = self.rng.signed() * 2.0;
        self.b.push(Bug {
            p,
            z,
            v: [0.0; 3],
            sort,
            phase: self.rng.unit() * std::f64::consts::TAU,
            home: p,
            perched: 0.0,
            gone: false,
            za: 0.4 + 1.4 * self.rng.unit(),
            zw: 0.5 + 0.9 * self.rng.unit(),
        });
    }

    fn add_mayfly(&mut self, swarm: f64, from_water: bool) {
        let x = swarm + self.rng.signed() * 1.1;
        let y = if from_water {
            0.05
        } else {
            0.8 + 2.6 * self.rng.unit()
        };
        let home = [x, 1.0 + 2.2 * self.rng.unit()];
        self.add(Sort::Mayfly, [x, y]);
        if let Some(b) = self.b.last_mut() {
            b.home = home;
        }
    }

    /// One step; `swarm` where the dance is, `dusk` 0..1 how late it is, `river` its width; `perch`, a
    /// point on a tight bridge line a dragonfly might land on.
    #[allow(clippy::too_many_arguments)] // the evening's air: each is its own thing
    pub fn run(
        &mut self,
        dt: f64,
        t: f64,
        wind: [f64; 2],
        swarm: f64,
        dusk: f64,
        river: f64,
        perch: Option<[f64; 2]>,
    ) {
        self.rise += dt * (0.4 + 2.2 * dusk);
        while self.rise > 1.0 {
            self.rise -= 1.0;
            let n = self.b.iter().filter(|b| b.sort == Sort::Mayfly).count();
            if n < 26 + (14.0 * dusk) as usize {
                let at = if self.rng.unit() < 0.3 {
                    river * self.rng.unit()
                } else {
                    swarm
                };
                self.add_mayfly(at, true);
            }
        }
        for i in 0..self.b.len() {
            let r = (self.rng.signed(), self.rng.signed(), self.rng.unit());
            let b = &mut self.b[i];
            b.phase += dt;
            match b.sort {
                Sort::Mayfly => mayfly(b, dt, t, wind, swarm, r),
                Sort::Damselfly => damselfly(b, dt, wind, river, r),
                Sort::Dragonfly => dragonfly(b, dt, river, swarm, perch, r),
            }
        }
    }
}

/// The dance: up on beating wings, then a long float down, wings held still, tails spread.
fn mayfly(b: &mut Bug, dt: f64, t: f64, wind: [f64; 2], swarm: f64, r: (f64, f64, f64)) {
    let cycle = (b.phase * 0.55).fract();
    let up = if cycle < 0.3 { 1.6 } else { -0.45 };
    b.home[0] += wind[0] * 0.03 * dt;
    let _ = swarm;
    let pull = [(b.home[0] - b.p[0]) * 0.8, (b.home[1] - b.p[1]) * 0.25];
    b.v[0] += ((pull[0] + wind[0] * 0.25 + r.0 * 0.8) - b.v[0]) * (3.0 * dt).min(1.0);
    b.v[1] += ((up + pull[1]) - b.v[1]) * (5.0 * dt).min(1.0);
    b.p[0] += b.v[0] * dt;
    b.p[1] = (b.p[1] + b.v[1] * dt).max(0.15);
    b.z = b.za * (b.zw * b.phase).sin() + 0.1 * r.1;
    let _ = t;
}

fn damselfly(b: &mut Bug, dt: f64, wind: [f64; 2], river: f64, r: (f64, f64, f64)) {
    if (b.p[0] - b.home[0]).abs() < 0.3 || r.2 < 0.004 {
        b.home = [
            (river * (0.5 + 0.5 * r.0)).clamp(0.5, river - 0.3),
            0.5 + 1.6 * (0.5 + 0.5 * r.1),
        ];
    }
    let d = [b.home[0] - b.p[0], b.home[1] - b.p[1]];
    let l = d[0].hypot(d[1]).max(0.1);
    b.v[0] += (d[0] / l * 0.9 + wind[0] * 0.2 - b.v[0]) * (2.0 * dt).min(1.0);
    b.v[1] += (d[1] / l * 0.6 - b.v[1]) * (2.0 * dt).min(1.0);
    b.p[0] += b.v[0] * dt;
    b.p[1] = (b.p[1] + b.v[1] * dt).max(0.2);
    b.z = b.za * (b.zw * 0.7 * b.phase).sin();
    let _ = r.1;
}

/// A hunter: darts from mark to mark, hovers, darts again; sometimes lands on the bridge line.
fn dragonfly(
    b: &mut Bug,
    dt: f64,
    river: f64,
    swarm: f64,
    perch: Option<[f64; 2]>,
    r: (f64, f64, f64),
) {
    if b.perched > 0.0 {
        b.perched -= dt;
        b.v = [0.0; 3];
        return;
    }
    let d = [b.home[0] - b.p[0], b.home[1] - b.p[1], -b.z];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if l < 0.4 || r.2 < 0.002 {
        if let (Some(p), true) = (perch, r.0 > 0.75) {
            b.home = p;
        } else if r.1 > 0.0 {
            // after the mayflies
            b.home = [swarm + 1.5 * r.0, 0.8 + 2.5 * r.2];
        } else {
            b.home = [
                (river * (0.5 + 0.55 * r.0)).clamp(0.3, river + 0.5),
                1.2 + 4.5 * (0.5 + 0.5 * r.1),
            ];
        }
        if let Some(p) = perch {
            if (b.p[0] - p[0]).hypot(b.p[1] - p[1]) < 0.4 {
                b.perched = 3.0 + 4.0 * r.2.max(0.3);
                b.p = p;
                b.z = 0.0;
                b.home = [b.p[0] - 3.0 * r.0, b.p[1] - 1.0];
                return;
            }
        }
    }
    let speed = 4.2;
    let l = l.max(0.1);
    b.v[0] += (d[0] / l * speed - b.v[0]) * (4.0 * dt).min(1.0);
    b.v[1] += (d[1] / l * speed * 0.6 - b.v[1]) * (4.0 * dt).min(1.0);
    b.p[0] += b.v[0] * dt;
    b.p[1] = (b.p[1] + b.v[1] * dt).max(0.4);
    b.z = 2.0 * b.za * (b.zw * 1.3 * b.phase).sin();
}
