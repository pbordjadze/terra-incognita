//! The short-tailed shearwaters. They gather on the sea through the afternoon, and at dusk fly in to the
//! colony: thousands wheel over the beach and the dunes in wide stiff-winged circles, and as the light goes
//! each drops out of its circle, comes in low and hard at its own burrow and lands with a thump, then
//! shuffles in. At dawn they come out again, run, and are off to sea. A light on the dunes keeps them off
//! (a ship's deck lights cut the birds landing by about a fifth: SOURCES.md).

use crate::world::{self, Rng, View};

/// The most birds in the air at once (the colony is over ten thousand; these are the ones in view).
pub const MAX: usize = 90;

/// A burrow's mouth in the dune: how far across the screen (-1..1 of the half width there) and how far
/// away (m).
#[derive(Clone, Copy, Debug)]
pub struct Burrow {
    pub xf: f64,
    pub d: f64,
}

impl Burrow {
    pub fn at(&self, v: &View) -> [f64; 3] {
        [
            self.xf * v.half_width(self.d),
            self.d,
            world::ground(self.d),
        ]
    }
}

/// The burrows, the same every time: shearwaters' in the dune face, penguins' nearer its foot.
pub fn burrows() -> Vec<Burrow> {
    let mut r = Rng(0x05EA_B1D5);
    (0..30)
        .map(|i| {
            let d = if i % 3 == 0 {
                r.range(6.8, 8.8)
            } else {
                r.range(4.3, 6.8)
            };
            Burrow {
                xf: r.range(-0.86, 0.86),
                d,
            }
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// circling in the dusk
    Wheel,
    /// dropping out of the circle toward its burrow
    Approach,
    /// down in the dune: shuffling to the mouth (true: going in; false: just out, about to run and fly)
    Ground(bool),
    /// off to sea
    Out,
}

#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub s: State,
    pub p: [f64; 3],
    pub v: [f64; 3],
    centre: [f64; 2],
    radius: f64,
    turn: f64,
    height: f64,
    burrow: usize,
    /// seconds in this state
    t: f64,
    seed: f64,
    /// the shearing roll (rad) and the wings' beat (-1..1)
    pub roll: f64,
    pub flap: f64,
    beats: f64,
    next_beat: f64,
}

impl Bird {
    /// Seconds in its state.
    pub fn age(&self) -> f64 {
        self.t
    }
    /// How long after landing it is in its burrow (s): long enough to be seen standing, shuffling, going in.
    pub fn home_at(&self) -> f64 {
        2.2 + 0.9 * (self.seed % 1.0)
    }
}

/// What the birds did this step, for the sound.
#[derive(Clone, Copy, Debug)]
pub enum Ev {
    /// a bird landing in the dune: across the screen (-1..1), how hard
    Thump { pan: f32, vel: f32 },
    /// a bird calling from its burrow
    Croon { pan: f32, near: f32 },
    /// one off the dune and away
    Off { pan: f32 },
    /// one wheeling overhead, calling to the others
    Cry { pan: f32 },
}

pub struct Env {
    pub t: f64,
    pub tau: f64,
    pub light: f64,
    /// the "Wait for dark" rule
    pub wait: bool,
    /// the "Shy of white light" rule
    pub shy: bool,
    pub view: View,
    /// a torch on the screen: where (px) and its pool's radius (px)
    pub torch: Option<([f64; 2], f64)>,
}

impl Env {
    /// Whether a point in the world lies in the torch's pool, `by` times its radius.
    pub fn lit(&self, p: [f64; 3], by: f64) -> bool {
        match self.torch {
            Some((c, r)) if self.shy => {
                let (q, _) = self.view.px(p);
                (q[0] - c[0]).hypot(q[1] - c[1]) < r * by
            }
            _ => false,
        }
    }
}

pub struct Birds {
    pub b: Vec<Bird>,
    pub burrows: Vec<Burrow>,
    /// birds in their burrows now
    pub home: u32,
    pub ev: Vec<Ev>,
    rng: Rng,
    spawn: f64,
    croon: f64,
    cry: f64,
    leave: f64,
}

impl Default for Birds {
    fn default() -> Self {
        Self::new()
    }
}

impl Birds {
    pub fn new() -> Birds {
        Birds {
            b: Vec::with_capacity(MAX),
            burrows: burrows(),
            home: 0,
            ev: Vec::with_capacity(64),
            rng: Rng(0x00B1_20D5),
            spawn: 0.0,
            croon: 0.0,
            cry: 0.0,
            leave: 0.0,
        }
    }

    /// How many should be in the air now, at this light.
    fn wanted(e: &Env) -> usize {
        let tau = e.tau.rem_euclid(world::CYCLE);
        if !world::evening(tau) {
            return 0;
        }
        let dusk = ((0.86 - e.light) / 0.3).clamp(0.0, 1.0);
        // fewer in the small hours: most are home
        let late = 1.0 - ((tau - 55.0) / 40.0).clamp(0.0, 1.0) * 0.75;
        (MAX as f64 * 0.8 * dusk * late) as usize
    }

    fn new_bird(&mut self, e: &Env) -> Bird {
        let r = &mut self.rng;
        let mut b = Bird {
            s: State::Wheel,
            p: [
                r.range(-70.0, 70.0),
                r.range(200.0, 300.0),
                r.range(1.5, 5.0),
            ],
            v: [0.0, -11.0, 0.0],
            centre: [0.0; 2],
            radius: 10.0,
            turn: 1.0,
            height: 10.0,
            burrow: 0,
            t: 0.0,
            seed: r.f() * 100.0,
            roll: 0.0,
            flap: 0.0,
            beats: 0.0,
            next_beat: r.range(0.0, 3.0),
        };
        self.circle(&mut b, e);
        b
    }

    /// A new circle to wheel on, somewhere over the beach and the near sea.
    fn circle(&mut self, b: &mut Bird, e: &Env) {
        let r = &mut self.rng;
        // most wheel well out; some sweep close past the boardwalk
        let u = r.f();
        let d = 12.0 + 83.0 * u * u;
        let hw = e.view.half_width(d);
        b.centre = [r.range(-0.9, 0.9) * hw, d];
        b.radius = r.range(6.0, 26.0);
        b.turn = if r.f() < 0.5 { -1.0 } else { 1.0 };
        b.height = r.range(3.0, 3.5 + d * 0.22);
    }

    fn steer(b: &mut Bird, want: [f64; 3], dt: f64, k: f64) {
        let a = (k * dt).min(1.0);
        for i in 0..3 {
            b.v[i] += (want[i] - b.v[i]) * a;
        }
    }

    pub fn run(&mut self, e: &Env, dt: f64) {
        self.ev.clear();
        if dt <= 0.0 {
            return;
        }
        self.arrive(e, dt);
        let landing = world::evening(e.tau) && (e.light < 0.55 || !e.wait);
        let rate = if landing {
            0.004 + 0.026 * ((0.55 - e.light) / 0.43).clamp(0.0, 1.0)
        } else if world::evening(e.tau) && !e.wait {
            0.02
        } else {
            0.0
        };
        let mut i = 0;
        while i < self.b.len() {
            let mut b = self.b[i];
            b.t += dt;
            let keep = self.step(&mut b, e, dt, rate);
            if keep {
                self.b[i] = b;
                i += 1;
            } else {
                self.b.swap_remove(i);
            }
        }
        self.calls(e, dt);
        self.depart(e, dt);
    }

    /// New birds in from the sea while it is dusk.
    fn arrive(&mut self, e: &Env, dt: f64) {
        let want = Self::wanted(e);
        let flying = self
            .b
            .iter()
            .filter(|b| matches!(b.s, State::Wheel | State::Approach))
            .count();
        if flying < want && self.b.len() < MAX {
            self.spawn += dt * if e.t <= 0.0 { 40.0 } else { 9.0 };
            while self.spawn >= 1.0 && self.b.len() < MAX {
                self.spawn -= 1.0;
                let mut b = self.new_bird(e);
                if e.t <= 0.0 {
                    // the opening's run-ahead: the evening has been going a while, so the birds are
                    // already out on their circles, not all still coming in from the sea
                    let a = self.rng.f() * std::f64::consts::TAU;
                    b.p = [
                        b.centre[0] + b.radius * a.cos(),
                        b.centre[1] + b.radius * a.sin(),
                        b.height,
                    ];
                    b.v = [-a.sin() * 12.0 * b.turn, a.cos() * 12.0 * b.turn, 0.0];
                }
                self.b.push(b);
            }
        } else {
            self.spawn = 0.0;
        }
    }

    /// One bird's step; false when it has gone (into its burrow, or out of sight to sea).
    fn step(&mut self, b: &mut Bird, e: &Env, dt: f64, rate: f64) -> bool {
        self.wings(b, e.t, dt);
        match b.s {
            State::Wheel => {
                if !world::evening(e.tau) {
                    b.s = State::Out;
                    b.t = 0.0;
                } else if self.rng.f() < rate * dt && b.p[1] < 140.0 {
                    let k = (self.rng.f() * self.burrows.len() as f64) as usize;
                    let k = k.min(self.burrows.len() - 1);
                    if !e.lit(self.burrows[k].at(&e.view), 1.3) {
                        b.burrow = k;
                        b.s = State::Approach;
                        b.t = 0.0;
                    }
                }
                let ang = (b.p[1] - b.centre[1]).atan2(b.p[0] - b.centre[0]) + b.turn * 0.55;
                let to = [
                    b.centre[0] + b.radius * ang.cos(),
                    b.centre[1] + b.radius * ang.sin(),
                    b.height + 2.0 * (e.t * 0.4 + b.seed).sin(),
                ];
                let want = towards(b.p, to, 12.0);
                Self::steer(b, want, dt, 1.6);
            }
            State::Approach => {
                let to = self.burrows[b.burrow].at(&e.view);
                let to = [to[0], to[1], to[2] + 0.25];
                if e.lit(to, 1.3) || !world::evening(e.tau) {
                    // the light is on its burrow: it pulls up and goes round again
                    b.s = State::Wheel;
                    let mut c = *b;
                    self.circle(&mut c, e);
                    *b = Bird {
                        s: State::Wheel,
                        ..c
                    };
                    return true;
                }
                let dist = dist3(b.p, to);
                let speed = (dist * 0.9 + 2.5).min(12.0);
                Self::steer(b, towards(b.p, to, speed), dt, 2.2 + b.t);
                if dist < 0.5 || b.t > 25.0 {
                    let (q, _) = e.view.px(to);
                    let pan = (q[0] / e.view.w * 2.0 - 1.0) as f32;
                    let vel = (len3(b.v) / 8.0).clamp(0.2, 1.0) as f32;
                    self.ev.push(Ev::Thump { pan, vel });
                    b.p = to;
                    b.v = [0.0; 3];
                    b.s = State::Ground(true);
                    b.t = 0.0;
                }
            }
            State::Ground(going_in) => {
                // a shuffle: they are clumsy on land
                let wob = (e.t * 9.0 + b.seed).sin();
                b.p[0] += wob * 0.25 * dt;
                if going_in && b.t > b.home_at() {
                    self.home += 1;
                    return false;
                }
                if !going_in && b.t > 1.4 {
                    let (q, _) = e.view.px(b.p);
                    self.ev.push(Ev::Off {
                        pan: (q[0] / e.view.w * 2.0 - 1.0) as f32,
                    });
                    b.s = State::Out;
                    b.t = 0.0;
                    b.v = [0.0, 3.0, 1.5];
                }
            }
            State::Out => {
                let to = [b.p[0] * 1.2, b.p[1] + 60.0, 7.0 + b.seed % 8.0];
                Self::steer(b, towards(b.p, to, 13.0), dt, 1.2);
            }
        }
        if !matches!(b.s, State::Ground(_)) {
            for i in 0..3 {
                b.p[i] += b.v[i] * dt;
            }
            b.p[2] = b.p[2].max(world::ground(b.p[1]) + 0.2);
        }
        !(b.s == State::Out && b.p[1] > 280.0)
    }

    /// Stiff wings: a slow shearing roll from side to side, and now and then a few quick beats.
    fn wings(&self, b: &mut Bird, t: f64, dt: f64) {
        b.roll = 0.55 * (t * 0.9 + b.seed).sin() + 0.25 * (t * 2.3 + b.seed * 1.7).sin();
        if b.s == State::Approach {
            // banking hard into the last turn
            b.roll *= 1.3;
        }
        b.next_beat -= dt;
        if b.next_beat <= 0.0 {
            b.beats = 3.0 + (b.seed * 7.0) % 3.0;
            b.next_beat = 2.5 + (b.seed * 13.0) % 4.0;
        }
        if b.beats > 0.0 {
            b.beats -= dt * 4.5;
            b.flap = (b.beats * std::f64::consts::TAU).sin();
        } else {
            b.flap *= 0.8;
        }
    }

    /// The colony calling from under the ground: the more birds home, the more voices.
    fn calls(&mut self, e: &Env, dt: f64) {
        self.cries(e, dt);
        if self.home == 0 {
            return;
        }
        let rate = (0.3 + self.home as f64 * 0.02).min(2.5);
        self.croon += rate * dt;
        while self.croon >= 1.0 {
            self.croon -= 1.0;
            let k = (self.rng.f() * self.burrows.len() as f64) as usize;
            let b = self.burrows[k.min(self.burrows.len() - 1)];
            let pan = b.xf as f32;
            let near = (1.0 - (b.d - 3.0) / 6.0).clamp(0.2, 1.0) as f32;
            if self.ev.len() < 60 {
                self.ev.push(Ev::Croon { pan, near });
            }
        }
        let _ = e;
    }

    /// The wheeling birds calling to each other as the dusk comes on, more of them the more are up.
    fn cries(&mut self, e: &Env, dt: f64) {
        if e.light > 0.6 || self.b.is_empty() {
            return;
        }
        let up = self
            .b
            .iter()
            .filter(|b| matches!(b.s, State::Wheel))
            .count();
        self.cry += (up as f64 * 0.012).min(1.1) * dt;
        if self.cry >= 1.0 {
            self.cry -= 1.0;
            let k = ((self.rng.f() * self.b.len() as f64) as usize).min(self.b.len() - 1);
            let (q, _) = e.view.px(self.b[k].p);
            if self.ev.len() < 60 {
                self.ev.push(Ev::Cry {
                    pan: ((q[0] / e.view.w) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32,
                });
            }
        }
    }

    /// At first light the birds home come out, run and fly.
    fn depart(&mut self, e: &Env, dt: f64) {
        if world::evening(e.tau) || e.light < 0.14 || self.home == 0 {
            return;
        }
        self.leave += dt * 3.0;
        while self.leave >= 1.0 && self.home > 0 && self.b.len() < MAX {
            self.leave -= 1.0;
            self.home -= 1;
            let k = (self.rng.f() * self.burrows.len() as f64) as usize;
            let p = self.burrows[k.min(self.burrows.len() - 1)].at(&e.view);
            let mut b = self.new_bird(e);
            b.p = p;
            b.v = [0.0; 3];
            b.s = State::Ground(false);
            b.t = 0.0;
            self.b.push(b);
        }
        if self.b.len() >= MAX {
            self.leave = 0.0;
        }
    }

    /// For a restore: the birds as the light at `tau` would have them, roughly.
    pub fn settle(&mut self, tau: f64) {
        self.b.clear();
        let t = tau.rem_euclid(world::CYCLE);
        self.home = if world::evening(t) {
            ((t - 10.0).max(0.0) * 6.0) as u32
        } else {
            ((125.0 - t).max(0.0) * 8.0) as u32
        }
        .min(600);
    }
}

pub fn towards(p: [f64; 3], to: [f64; 3], speed: f64) -> [f64; 3] {
    let d = [to[0] - p[0], to[1] - p[1], to[2] - p[2]];
    let l = len3(d).max(1e-6);
    [d[0] / l * speed, d[1] / l * speed, d[2] / l * speed]
}

pub fn len3(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

pub fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    len3([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}
