//! The herd at the river: wildebeest and a few zebras massing on the high far bank of the Mara, until one
//! jumps and the rest pour in after it, swim the current to the worn ramp on the near bank and climb out.
//!
//! Each animal at the lip has its own nerve. It grows slowly with the press of the animals behind it, and
//! fast when others near it have just jumped: the herd's excitement (`Herd::excite`) rises with every jump and
//! dies away in a few seconds. So the herd waits, sometimes a long while, until one goes; then the rest follow
//! while the jumping lasts, until something spooks them or the bank empties, and they wait again. Crocodiles
//! lie downstream of the lane and now and then one takes a swimmer: it goes under, a swirl, and it is gone.
//!
//! The world, in metres: `x` along the river (the current runs toward +x), `z` away from the camera across it,
//! `y` up from the water. The camera stands on the near side up on the hill.

use std::f64::consts::PI;

mod crocs;
mod follow;
pub use follow::lip_for;
use follow::{behind_of, heading};
mod water;

/// The far bank's foot, at the water (z), and its lip at the top of the cut.
pub const Z_FOOT: f64 = 43.0;
pub const Z_LIP: f64 = 44.6;
/// The far bank stands this high above the water.
pub const H_FAR: f64 = 6.0;
/// The near bank: its foot at the water, the top of the ramp, its height.
pub const Z_NEAR: f64 = 18.0;
pub const Z_TOP: f64 = 13.5;
pub const H_NEAR: f64 = 2.5;
/// The worn slide down the far bank (x) and its half width; the ramp up the near bank and its half width.
pub const GULLY: f64 = -3.4;
pub const GULLY_W: f64 = 1.8;
pub const RAMP: f64 = 1.2;
pub const RAMP_W: f64 = 4.2;
/// Where the arrivals come from, and the herd's reach along the river.
pub const BACK: f64 = 95.0;
pub const REACH: f64 = 15.0;
/// The current's speed mid-river (m/s).
pub const CURRENT: f64 = 1.1;
/// The most animals, and the most standing on the far bank at once.
pub const MOST: usize = 260;
const CRUSH: usize = 170;

/// The rules as switches: their labels, all on at first.
pub const RULES: [&str; 3] = ["Follow the jumper", "The current", "Crocodiles"];
pub const FOLLOW: usize = 0;
pub const FLOW: usize = 1;
pub const CROCS: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Gnu,
    Zebra,
}

/// Where an animal is in its crossing. The numbers are what the world's messages carry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// on the far bank: arriving, pressing, waiting
    Plain = 0,
    /// going down the bank: a slide down the gully or a leap off the cut
    Down = 1,
    Swim = 2,
    /// up the ramp on the near bank
    Climb = 3,
    /// across, walking away up the near bank
    Away = 4,
    /// taken under by a crocodile: a swirl, then gone
    Under = 5,
    /// out of the picture, waiting to arrive again at the back
    Gone = 6,
}

impl State {
    pub fn from_u8(v: u8) -> Option<State> {
        Some(match v {
            0 => State::Plain,
            1 => State::Down,
            2 => State::Swim,
            3 => State::Climb,
            4 => State::Away,
            5 => State::Under,
            6 => State::Gone,
            _ => return None,
        })
    }
}

/// Whose animal it is: the herd's own, the reader's, or a stranger's in the shared world (by seat).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Wild,
    Me,
    Seat(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct Beast {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub vx: f64,
    pub vz: f64,
    pub kind: Kind,
    pub state: State,
    /// seconds in this state
    pub t: f64,
    pub nerve: f64,
    /// how quickly its nerve grows (0.5 to 1.5)
    pub bold: f64,
    /// the legs' phase (cycles) and how far the head is down to graze (0 up, 1 down)
    pub gait: f64,
    pub head: f64,
    /// which way it faces in the ground's plane (radians, 0 toward +x, -π/2 toward the camera)
    pub face: f64,
    pub seed: u32,
    pub who: Who,
    /// pushing on (the reader's finger, or a stranger's)
    pub hold: bool,
    /// a descent: from, to, how long, and whether it leapt off the cut
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub dur: f64,
    pub leap: bool,
    /// the painted mark on a person's animal, 0 to 1, fading in and out
    pub rim: f64,
    /// what is left of the keeper's correction to where it is (m, x and z), eased in over a moment
    pub nudge: [f64; 2],
}

impl Beast {
    pub fn new(seed: u32, kind: Kind) -> Beast {
        Beast {
            x: 0.0,
            z: BACK,
            y: H_FAR,
            vx: 0.0,
            vz: 0.0,
            kind,
            state: State::Gone,
            t: 0.0,
            nerve: 0.0,
            bold: 1.0,
            gait: 0.0,
            head: 0.0,
            face: -PI / 2.0,
            seed,
            who: Who::Wild,
            hold: false,
            from: [0.0; 3],
            to: [0.0; 3],
            dur: 1.0,
            leap: false,
            rim: 0.0,
            nudge: [0.0; 2],
        }
    }

    pub fn person(&self) -> bool {
        self.who != Who::Wild
    }

    pub fn enter(&mut self, s: State) {
        self.state = s;
        self.t = 0.0;
    }

    /// The speed it moves at (m/s), for the legs and the sound.
    pub fn speed(&self) -> f64 {
        self.vx.hypot(self.vz)
    }
}

/// A crocodile: where it lies, and how long until it can strike again or comes up.
#[derive(Clone, Copy, Debug)]
pub struct Croc {
    pub x: f64,
    pub z: f64,
    pub home: [f64; 2],
    pub vx: f64,
    /// seconds under before it shows again (0: lying at the surface)
    pub under: f64,
    pub face: f64,
    /// its length (m), how much of its back shows at the surface (0 eyes and nostrils only, 1 the whole
    /// ridge), and its own clock for drifting about its place
    pub len: f64,
    pub show: f64,
    pub wander: f64,
    /// how far it has turned its head toward the lane, where someone is pushing on (0 to 1)
    pub look: f64,
    /// where the keeper's crocodile is (x, z, face), for a phone that follows the keeper's world
    pub seen: Option<[f64; 3]>,
}

/// Something the drawing and the sound show once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a beast hit the water (`big`: off the cut)
    Splash {
        x: f64,
        z: f64,
        big: bool,
        by: Who,
    },
    /// one went down the bank; `first` when it started a crossing
    Jump {
        x: f64,
        z: f64,
        first: bool,
    },
    Grunt {
        x: f64,
        z: f64,
        near: bool,
    },
    Bark {
        x: f64,
        z: f64,
    },
    /// a crocodile took one
    Take {
        x: f64,
        z: f64,
    },
    /// the herd shied back from the edge
    Spook,
}

/// A small fast generator, the same on every platform.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn bits(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// 0..1
    pub fn f(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// -1..1
    pub fn s(&mut self) -> f64 {
        self.f() * 2.0 - 1.0
    }
}

pub struct Herd {
    pub b: Vec<Beast>,
    pub crocs: [Croc; 3],
    pub on: [bool; 3],
    pub t: f64,
    /// the herd's excitement: up with each jump, dying in seconds
    pub excite: f64,
    /// whether a crossing is on, how long the herd has been in this phase, and how many crossings so far
    pub crossing: bool,
    pub since: f64,
    pub crossings: u32,
    pub events: Vec<Event>,
    /// this phone follows the keeper's herd (`world.rs`): its own animals and crocodiles don't decide
    /// anything (who jumps, who is taken, who arrives); the keeper's world says
    pub follow: bool,
    /// how hard the reader is pushing on at the lip (0 to 1, eased): the animals behind press after, the
    /// dust goes up, the nearest crocodile turns its head
    pub surge: f64,
    rng: Rng,
    last_take: f64,
    /// neighbours by cell (2 m), rebuilt each step
    grid: Vec<Vec<u16>>,
}

const CELL: f64 = 2.0;
const GX: usize = 24;
const GZ: usize = 64;

/// The far bank's ground under a point on it: the plain at the top, sloping down the gully.
pub fn far_ground(x: f64, z: f64) -> f64 {
    let g = ((x - GULLY).abs() / GULLY_W).min(1.0);
    // the gully is worn down from the lip back a few metres
    let worn = (1.0 - g * g) * (1.0 - ((z - Z_LIP) / 4.0).clamp(0.0, 1.0));
    H_FAR - 0.8 * worn
}

/// The current's speed at `z` across the river (m/s, toward +x): fastest mid-stream.
pub fn current(z: f64) -> f64 {
    let mid = 0.5 * (Z_NEAR + Z_FOOT);
    let half = 0.5 * (Z_FOOT - Z_NEAR);
    let u = ((z - mid) / half).clamp(-1.0, 1.0);
    CURRENT * (1.0 - 0.75 * u * u)
}

impl Herd {
    pub fn new(seed: u64) -> Herd {
        let mut rng = Rng::new(seed);
        let mut b = Vec::with_capacity(MOST);
        for i in 0..MOST {
            let kind = if rng.f() < 0.09 {
                Kind::Zebra
            } else {
                Kind::Gnu
            };
            let mut a = Beast::new(rng.bits() as u32, kind);
            a.bold = 0.5 + rng.f();
            b.push(a);
            let _ = i;
        }
        // not three alike: a big one close under the far bank showing little, one lying out in the stream
        // with its back up, a small one that is only eyes near the ramp
        let crocs = [
            Croc::at([GULLY + 7.5, 38.2], 4.4, 0.35, 0.0),
            Croc::at([GULLY + 14.0, 29.5], 3.4, 0.9, 2.1),
            Croc::at([GULLY + 1.5, 22.0], 2.5, 0.05, 4.4),
        ];
        let mut h = Herd {
            b,
            crocs,
            on: [true; 3],
            t: 0.0,
            excite: 0.0,
            crossing: false,
            since: 0.0,
            crossings: 0,
            events: Vec::with_capacity(64),
            follow: false,
            surge: 0.0,
            rng,
            last_take: -60.0,
            grid: vec![Vec::new(); GX * GZ],
        };
        h.opening();
        h
    }

    /// The herd as the toy opens: the far bank full and pressing, the boldest near going, more coming in from
    /// the back, and a few already across on the near side, walking away.
    fn opening(&mut self) {
        for i in 0..MOST {
            let r = self.rng.f();
            let a = &mut self.b[i];
            if i < 150 {
                // the crush, densest by the gully
                let row = (i / 25) as f64;
                a.x = GULLY + self.rng.s() * (4.0 + 2.2 * row) + 1.5 * self.rng.s();
                a.z = Z_LIP + 0.5 + row * 1.6 + self.rng.f() * 1.2;
                a.state = State::Plain;
                a.nerve = 0.15 + 0.55 * r * r;
            } else if i < 205 {
                a.x = self.rng.s() * REACH;
                a.z = Z_LIP + 12.0 + self.rng.f() * (BACK - Z_LIP - 12.0);
                a.state = State::Plain;
            } else if i < 216 {
                a.z = Z_TOP - 0.3 - self.rng.f() * 3.5;
                a.x = self.rng.s() * 0.3 * a.z;
                a.state = State::Away;
                a.t = 4.0 + 6.0 * r;
                a.face = -PI / 2.0 + 0.8 * self.rng.s();
            }
            a.y = if a.state == State::Away {
                H_NEAR
            } else {
                far_ground(a.x, a.z)
            };
        }
        // the reader's own: in the front rank, by the gully
        if let Some(me) = self.nearest(GULLY + 1.2, Z_LIP + 0.6, |a| a.state == State::Plain) {
            self.b[me].who = Who::Me;
            self.b[me].kind = Kind::Gnu;
            self.b[me].rim = 1.0;
            self.b[me].nerve = 0.1;
        }
        self.since = 0.0;
    }

    /// The beast nearest a place among those `ok` lets through.
    pub fn nearest(&self, x: f64, z: f64, ok: impl Fn(&Beast) -> bool) -> Option<usize> {
        self.b
            .iter()
            .enumerate()
            .filter(|(_, a)| ok(a))
            .min_by(|(_, a), (_, c)| {
                let da = (a.x - x).hypot(a.z - z);
                let dc = (c.x - x).hypot(c.z - z);
                da.total_cmp(&dc)
            })
            .map(|(i, _)| i)
    }

    /// The reader's animal.
    pub fn me(&self) -> Option<usize> {
        self.b.iter().position(|a| a.who == Who::Me)
    }

    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.since += dt;
        self.excite *= (-dt / 3.5).exp();
        self.rebuild_grid();
        let press = self.pushing_at(dt);
        for i in 0..self.b.len() {
            self.step(i, dt, press);
        }
        self.separate(dt);
        self.nudged(dt);
        if self.follow {
            self.crocs_follow(dt);
        } else {
            self.crocs_run(dt);
            self.arrive(dt);
        }
        self.crocs_look(dt);
        self.phase(dt);
        self.voices(dt);
        self.pass_me_on();
    }

    fn rebuild_grid(&mut self) {
        for c in &mut self.grid {
            c.clear();
        }
        for (i, a) in self.b.iter().enumerate() {
            if matches!(a.state, State::Plain | State::Swim) {
                if let Some(c) = cell(a.x, a.z) {
                    self.grid[c].push(i as u16);
                }
            }
        }
    }

    fn step(&mut self, i: usize, dt: f64, press: Option<[f64; 2]>) {
        let s = self.b[i].state;
        self.b[i].t += dt;
        match s {
            State::Plain => self.plain(i, dt, press),
            State::Down => self.down(i, dt),
            State::Swim => self.swim(i, dt),
            State::Climb => self.climb(i, dt),
            State::Away => self.away(i, dt),
            State::Under => {
                let a = &mut self.b[i];
                a.y -= dt * 0.8;
                if a.t > 1.6 {
                    a.enter(State::Gone);
                }
            }
            State::Gone => {}
        }
        let a = &mut self.b[i];
        let target = if a.person() { 1.0 } else { 0.0 };
        a.rim += (target - a.rim) * (dt / 0.8).min(1.0);
        let sp = a.speed();
        a.gait += dt * (0.35 + 0.9 * sp).min(3.2);
        if sp > 0.15 && a.state != State::Down {
            let want = a.vz.atan2(a.vx);
            a.face += wrap(want - a.face) * (dt * 4.0).min(1.0);
        }
    }

    /// The press behind a beast at the lip: how many stand within a few metres behind it.
    fn press(&self, i: usize) -> f64 {
        let a = &self.b[i];
        let mut n = 0.0;
        self.around(a.x, a.z + 2.0, 3.2, |j, o| {
            if j != i && o.z > a.z + 0.3 && (o.x - a.x).abs() < 2.2 {
                n += 1.0;
            }
        });
        n
    }

    fn around(&self, x: f64, z: f64, r: f64, mut f: impl FnMut(usize, &Beast)) {
        let k = (r / CELL).ceil() as i64;
        let (cx, cz) = ((x / CELL).floor() as i64, (z / CELL).floor() as i64);
        for dz in -k..=k {
            for dx in -k..=k {
                if let Some(c) = cell_at(cx + dx, cz + dz) {
                    for &j in &self.grid[c] {
                        let j = j as usize;
                        let o = &self.b[j];
                        if (o.x - x).hypot(o.z - z) < r {
                            f(j, o);
                        }
                    }
                }
            }
        }
    }

    fn plain(&mut self, i: usize, dt: f64, pushing: Option<[f64; 2]>) {
        let press = self.press(i);
        let social = if self.on[FOLLOW] { self.excite } else { 0.0 };
        let crossing = self.crossing;
        let r1 = self.rng.s();
        let r2 = self.rng.f();
        let surge = self.surge;
        let follow = self.follow;
        let a = &mut self.b[i];
        // the ones just behind the reader's, pushing on, press after it
        let behind = pushing.map_or(0.0, |p| surge * behind_of(a, p));
        let at_lip = a.z < Z_LIP + 1.4;
        let near = (-((a.x - GULLY).abs() - GULLY_W).max(0.0) / 4.0).exp();
        // the nerve: the press behind, the jumping near, a finger
        if at_lip {
            a.nerve += dt * nerve_rate(a, press, social, near);
        } else if !crossing {
            a.nerve = a.nerve.min(0.6);
        }
        let (want_x, want_z) = heading(a, crossing, near, (pushing, behind), r1, dt);
        let lip = lip_for(a);
        a.vx += (want_x - a.vx) * (dt * 2.0).min(1.0);
        a.vz += (want_z - a.vz) * (dt * 2.0).min(1.0);
        a.x += a.vx * dt;
        a.z = (a.z + a.vz * dt).max(lip);
        a.y = far_ground(a.x, a.z);
        // a calm beast standing still grazes
        let calm = a.speed() < 0.2 && !crossing && !a.hold && behind < 0.05;
        let g = if calm && r2 < 0.5 { 1.0 } else { 0.0 };
        a.head += (g - a.head) * (dt * 0.7).min(1.0);
        // a stranger's animal goes when its own phone says it went (world.rs)
        // and on a phone following the keeper's world, the herd's own go when the keeper's do
        let free = match a.who {
            Who::Seat(_) => false,
            Who::Wild => !follow,
            Who::Me => true,
        };
        if free && at_lip && a.nerve >= 1.0 && (a.x - GULLY).abs() < 4.5 && self.room(i) {
            self.go_down(i);
        }
    }

    /// Whether the bank below is clear: no one went down just here a moment ago.
    fn room(&self, i: usize) -> bool {
        let x = self.b[i].x;
        !self
            .b
            .iter()
            .any(|o| o.state == State::Down && o.t < 1.3 && (o.x - x).abs() < 2.4)
    }

    pub fn go_down(&mut self, i: usize) {
        let first = !self.crossing;
        let leap_r = self.rng.f();
        let a = &mut self.b[i];
        a.leap = (a.x - GULLY).abs() > GULLY_W * 0.8 || leap_r < 0.25;
        a.from = [a.x, a.z, a.y];
        let out = if a.leap { 3.0 } else { 1.0 };
        // down and along: off the cut outward and sideways, or down the slide on a slant, downstream
        let dir = if a.seed.is_multiple_of(4) { -1.0 } else { 1.0 };
        let along = if a.leap { 1.6 } else { 2.6 };
        a.to = [a.x + along * dir, Z_FOOT - out, 0.0];
        a.face = (-0.55f64).atan2(dir);
        a.dur = if a.leap { 1.0 } else { 1.8 };
        a.nerve = 0.0;
        a.head = 0.0;
        a.enter(State::Down);
        let (x, z) = (a.x, a.z);
        self.excite = (self.excite + 0.38).min(3.0);
        if first {
            self.crossing = true;
            self.since = 0.0;
            self.crossings = self.crossings.wrapping_add(1);
        }
        self.events.push(Event::Jump { x, z, first });
    }

    fn down(&mut self, i: usize, dt: f64) {
        let a = &mut self.b[i];
        let u = (a.t / a.dur).min(1.0);
        let e = u * u * (3.0 - 2.0 * u);
        let lerp = |k: usize| a.from[k] + (a.to[k] - a.from[k]) * if k == 2 { u * u } else { e };
        let (px, pz) = (a.x, a.z);
        a.x = lerp(0);
        a.z = lerp(1);
        a.y = if a.leap {
            // off the cut: out a little, then down
            a.from[2] * (1.0 - u * u) + 1.2 * u * (1.0 - u)
        } else {
            lerp(2)
        };
        a.vx = (a.x - px) / dt.max(1e-3);
        a.vz = (a.z - pz) / dt.max(1e-3);
        if u >= 1.0 {
            a.y = 0.0;
            a.enter(State::Swim);
            a.vz = -0.6;
            let (x, z, big, by) = (a.x, a.z, a.leap, a.who);
            self.events.push(Event::Splash { x, z, big, by });
        }
    }

    /// The crossing begins (a shared world's keeper says so): the herd's excitement as if one had just gone.
    pub fn start(&mut self) {
        if !self.crossing {
            self.excite = self.excite.max(0.9);
            self.crossing = true;
            self.since = 0.0;
            self.crossings = self.crossings.wrapping_add(1);
        }
    }

    /// The phase: a crossing ends when the jumping dies away or the herd takes fright.
    fn phase(&mut self, dt: f64) {
        for a in &mut self.b {
            if a.nerve < 0.0 && a.state == State::Plain {
                a.nerve = (a.nerve + dt * 0.12).min(0.0);
            }
        }
        if !self.crossing {
            return;
        }
        let fright = 0.012 + 0.006 * (self.since - 22.0).max(0.0);
        if self.excite < 0.12 && self.since > 3.0 {
            self.crossing = false;
            self.since = 0.0;
        } else if !self.follow && self.rng.f() < dt * fright {
            self.spook();
        }
    }

    /// The gone come back as new arrivals at the back, while the bank has room.
    fn arrive(&mut self, dt: f64) {
        let standing = self.b.iter().filter(|a| a.state == State::Plain).count();
        if standing >= CRUSH || self.rng.f() > dt * 3.0 {
            return;
        }
        if let Some(i) = self
            .b
            .iter()
            .position(|a| a.state == State::Gone && a.who == Who::Wild)
        {
            let a = &mut self.b[i];
            a.x = self.rng.s() * REACH;
            a.z = BACK + self.rng.f() * 6.0;
            a.y = H_FAR;
            a.vx = 0.0;
            a.vz = -1.2;
            a.nerve = 0.0;
            a.hold = false;
            a.enter(State::Plain);
        }
    }

    /// Grunts and barks, more of them as the herd grows restless.
    fn voices(&mut self, dt: f64) {
        let rate = 1.5 + 6.0 * self.excite.min(1.5);
        if self.rng.f() < dt * rate {
            let i = (self.rng.bits() % self.b.len() as u64) as usize;
            let a = self.b[i];
            if a.state != State::Gone && a.state != State::Under {
                if a.kind == Kind::Zebra {
                    self.events.push(Event::Bark { x: a.x, z: a.z });
                } else {
                    self.events.push(Event::Grunt {
                        x: a.x,
                        z: a.z,
                        near: false,
                    });
                }
            }
        }
    }

    /// When the reader's animal has walked out of the picture, the reader is one in the front rank again.
    fn pass_me_on(&mut self) {
        let Some(me) = self.me() else {
            return;
        };
        if self.b[me].state != State::Gone {
            return;
        }
        let ok = |a: &Beast| a.state == State::Plain && a.who == Who::Wild && a.kind == Kind::Gnu;
        // one of the few nearest the slide, not always the nearest: two in a shared world passing on at
        // once seldom pick the same one
        let mut near: Vec<(f64, usize)> = (0..self.b.len())
            .filter(|&j| ok(&self.b[j]))
            .map(|j| {
                (
                    (self.b[j].x - GULLY - 2.0).hypot(self.b[j].z - Z_LIP - 1.0),
                    j,
                )
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(8);
        let pick =
            (!near.is_empty()).then(|| near[(self.rng.bits() % near.len() as u64) as usize].1);
        if let Some(n) = pick {
            self.b[me].who = Who::Wild;
            self.b[me].hold = false;
            self.b[me].rim = 0.0;
            self.b[n].who = Who::Me;
            self.b[n].rim = 0.0;
            self.b[n].nerve = 0.0;
        }
    }

    /// The reader pushes on (a finger down) or waits (up).
    pub fn hold(&mut self, on: bool) {
        if let Some(me) = self.me() {
            let a = &mut self.b[me];
            if on && !a.hold {
                self.events.push(Event::Grunt {
                    x: a.x,
                    z: a.z,
                    near: true,
                });
                // it starts forward at once, head up
                match a.state {
                    State::Plain => {
                        a.vz -= 0.9;
                        a.head = 0.0;
                    }
                    State::Swim => a.vz -= 0.5,
                    _ => {}
                }
            }
            a.hold = on;
        }
    }
}

fn cell(x: f64, z: f64) -> Option<usize> {
    cell_at((x / CELL).floor() as i64, (z / CELL).floor() as i64)
}

fn cell_at(cx: i64, cz: i64) -> Option<usize> {
    // x from -24 m, z from 0
    let gx = cx + (GX as i64) / 2;
    if gx < 0 || gx >= GX as i64 || cz < 0 || cz >= GZ as i64 {
        return None;
    }
    Some(cz as usize * GX + gx as usize)
}

/// How fast a beast at the lip gathers its nerve: the press behind, the jumping near, a finger.
fn nerve_rate(a: &Beast, press: f64, social: f64, near: f64) -> f64 {
    let pushed = if a.hold { 0.6 } else { 0.0 };
    // alone, the press takes most of them only part way: only the boldest go by themselves
    let cap = 0.7 + 0.32 * (a.bold - 0.5);
    let alone = if a.nerve < cap {
        a.bold * (0.004 + 0.005 * press)
    } else {
        0.0
    };
    alone + 1.1 * social * near + pushed
}

/// An angle brought into -π..π.
pub fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

#[cfg(test)]
mod tests;
