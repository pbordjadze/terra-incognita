//! The phorid flies: tiny parasitoids that hang over the trail and dive at the carriers to lay an egg
//! (some land on the leaf being carried and reach the ant from it; *Apocephalus attophilus* puts its
//! ovipositor to the base of a cutting ant's mandibles). A minim riding the leaf rears up, mandibles
//! open, and the fly is driven off (Feener & Moss 1990); an unguarded carrier is struck, stops and
//! flails. They hunt by day and fly less as night falls.

use crate::colony::{Colony, Job};
use crate::cut::Rng;
use crate::world::World;

/// Flies over the trail at most (by day).
const FLIES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Hanging in the air near `home`.
    Hover,
    /// Diving at ant `id`.
    Dive { id: u32 },
    /// On the leaf of ant `id`, `t` seconds.
    Strike { id: u32, t: f32 },
    /// Driven off: rising, `t` seconds.
    Flee { t: f32 },
    /// Gone for the night (or off screen), back in `t`.
    Away { t: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Fly {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub home: [f32; 2],
    pub mode: Mode,
    /// The wings' beat (stop-motion: two positions, swapped each frame) and its zigzag's phase.
    pub beat: f32,
    pub zig: f32,
    pub patience: f32,
}

/// What the flies did this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Buzz {
    /// A guard drove one off.
    Snap { x: f32 },
    /// One struck a carrier.
    Struck { x: f32 },
}

pub struct Flies {
    pub flies: Vec<Fly>,
    pub buzz: Vec<Buzz>,
    /// How hard the nearest dive is going (0..1), and where (0..1 across): the whine.
    pub whine: f32,
    pub whine_x: f32,
    rng: Rng,
}

impl Flies {
    pub fn new(world: &World, seed: u32) -> Flies {
        let mut rng = Rng(0xf1e5_0000 ^ seed as u64);
        let flies = (0..FLIES)
            .map(|k| {
                let home = hover_home(world, &mut rng);
                Fly {
                    p: home,
                    v: [0.0, 0.0],
                    home,
                    mode: Mode::Hover,
                    beat: 0.0,
                    zig: k as f32 * 2.1,
                    patience: 1.5 + k as f32 * 1.7,
                }
            })
            .collect();
        Flies {
            flies,
            buzz: Vec::with_capacity(8),
            whine: 0.0,
            whine_x: 0.5,
            rng,
        }
    }

    pub fn step(&mut self, colony: &mut Colony, world: &World, dt: f32) {
        let night = colony.night();
        let mut whine: f32 = 0.0;
        let mut whine_x = self.whine_x;
        for k in 0..self.flies.len() {
            let mut f = self.flies[k];
            f.beat += dt;
            f.zig += dt * 5.0;
            let awake = (k as f32) < (FLIES as f32) * (1.0 - night * 0.85);
            f.mode = match f.mode {
                Mode::Hover => self.hover(&mut f, colony, world, awake, dt),
                Mode::Dive { id } => {
                    let m = self.dive(&mut f, colony, world, id, dt);
                    if matches!(m, Mode::Dive { .. }) {
                        whine = whine.max(0.85);
                        whine_x = f.p[0] / world.w;
                    }
                    m
                }
                Mode::Strike { id, t } => self.strike(&mut f, colony, world, id, t, dt),
                Mode::Flee { t } => {
                    f.v = [f.v[0] * 0.98, -70.0];
                    f.p = [f.p[0] + f.v[0] * dt, f.p[1] + f.v[1] * dt];
                    if t > 0.9 {
                        Mode::Hover
                    } else {
                        Mode::Flee { t: t + dt }
                    }
                }
                Mode::Away { t } => {
                    if t <= 0.0 && awake {
                        f.home = hover_home(world, &mut self.rng);
                        f.p = [f.home[0], -20.0];
                        Mode::Hover
                    } else {
                        Mode::Away { t: t - dt }
                    }
                }
            };
            f.p = [
                f.p[0].clamp(-30.0, world.w + 30.0),
                f.p[1].clamp(-30.0, world.floor + 10.0),
            ];
            self.flies[k] = f;
        }
        self.whine += (whine - self.whine) * (dt * 8.0).min(1.0);
        self.whine_x = whine_x;
    }

    fn hover(&mut self, f: &mut Fly, colony: &Colony, world: &World, awake: bool, dt: f32) -> Mode {
        if !awake {
            return Mode::Away { t: 3.0 };
        }
        // a phorid's hover: jerky, darting short ways and stopping
        let target = [
            f.home[0] + 14.0 * (f.zig * 0.7).sin() + 6.0 * (f.zig * 2.3).sin(),
            f.home[1] + 8.0 * (f.zig * 1.1).cos(),
        ];
        f.v = [(target[0] - f.p[0]) * 4.0, (target[1] - f.p[1]) * 4.0];
        f.p = [f.p[0] + f.v[0] * dt, f.p[1] + f.v[1] * dt];
        f.patience -= dt;
        if f.patience > 0.0 {
            return Mode::Hover;
        }
        f.patience = self.rng.range(2.5, 5.5);
        // a carrier below and near
        let mut best: Option<(u32, f32)> = None;
        for a in &colony.ants {
            if a.load.is_none() || !matches!(a.job, Job::Walk) || a.flail > 0.0 {
                continue;
            }
            let (p, _, _) = colony.place(a, world);
            let d = (p[0] - f.p[0]).hypot((p[1] - f.p[1]) * 0.7);
            if p[1] > f.p[1] && d < 170.0 && best.is_none_or(|(_, b)| d < b) {
                best = Some((a.id, d));
            }
        }
        match best {
            Some((id, _)) => Mode::Dive { id },
            None => {
                f.home = hover_home(world, &mut self.rng);
                Mode::Hover
            }
        }
    }

    fn dive(&mut self, f: &mut Fly, colony: &mut Colony, world: &World, id: u32, dt: f32) -> Mode {
        let Some(a) = colony.ants.iter().find(|a| a.id == id) else {
            return Mode::Hover;
        };
        if a.load.is_none() {
            return Mode::Hover;
        }
        let (p, way, up) = colony.place(a, world);
        // the leaf stands over the ant's head: aim at its middle
        let aim = [
            p[0] + way[0] * 9.0 + up[0] * 16.0,
            p[1] + way[1] * 9.0 + up[1] * 16.0,
        ];
        let d = [aim[0] - f.p[0], aim[1] - f.p[1]];
        let l = d[0].hypot(d[1]).max(1e-3);
        let speed = 130.0;
        let zig = (f.zig * 3.0).sin() * 30.0;
        f.v = [
            d[0] / l * speed - d[1] / l * zig,
            d[1] / l * speed + d[0] / l * zig,
        ];
        f.p = [f.p[0] + f.v[0] * dt, f.p[1] + f.v[1] * dt];
        if l > 9.0 {
            return Mode::Dive { id };
        }
        let guarded = a.rider.is_some_and(|r| r.up > 0.45);
        let x = f.p[0] / world.w;
        if guarded {
            if let Some(a) = colony.ants.iter_mut().find(|a| a.id == id) {
                if let Some(r) = a.rider.as_mut() {
                    r.snap = 1.0;
                }
            }
            self.buzz.push(Buzz::Snap { x });
            f.v = [self.rng.range(-60.0, 60.0), -80.0];
            Mode::Flee { t: 0.0 }
        } else {
            if let Some(a) = colony.ants.iter_mut().find(|a| a.id == id) {
                a.flail = 1.3;
            }
            self.buzz.push(Buzz::Struck { x });
            Mode::Strike { id, t: 0.0 }
        }
    }

    #[allow(clippy::too_many_arguments)] // a strike follows its ant
    fn strike(
        &mut self,
        f: &mut Fly,
        colony: &Colony,
        world: &World,
        id: u32,
        t: f32,
        dt: f32,
    ) -> Mode {
        let Some(a) = colony.ants.iter().find(|a| a.id == id) else {
            return Mode::Flee { t: 0.0 };
        };
        let (p, way, up) = colony.place(a, world);
        f.p = [
            p[0] + way[0] * 10.0 + up[0] * 9.0,
            p[1] + way[1] * 10.0 + up[1] * 9.0,
        ];
        if t > 0.8 {
            f.v = [self.rng.range(-50.0, 50.0), -60.0];
            Mode::Flee { t: 0.0 }
        } else {
            Mode::Strike { id, t: t + dt }
        }
    }
}

/// Somewhere over the trail to hang.
fn hover_home(world: &World, rng: &mut Rng) -> [f32; 2] {
    let s = rng.range(world.mouth_s() + 40.0, world.len() * 0.85);
    let p = world.at(s).p;
    [p[0] + rng.range(-20.0, 20.0), p[1] - rng.range(40.0, 80.0)]
}
