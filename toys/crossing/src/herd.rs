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

/// The far bank's foot, at the water (z), and its lip at the top of the cut.
pub const Z_FOOT: f64 = 43.0;
pub const Z_LIP: f64 = 44.6;
/// The far bank stands this high above the water.
pub const H_FAR: f64 = 6.0;
/// The near bank: its foot at the water, the top of the ramp, its height.
pub const Z_NEAR: f64 = 24.0;
pub const Z_TOP: f64 = 19.0;
pub const H_NEAR: f64 = 2.5;
/// The worn slide down the far bank (x) and its half width; the ramp up the near bank and its half width.
pub const GULLY: f64 = -3.4;
pub const GULLY_W: f64 = 1.8;
pub const RAMP: f64 = 2.2;
pub const RAMP_W: f64 = 3.4;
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
}

impl Beast {
    fn new(seed: u32, kind: Kind) -> Beast {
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
}

/// Something the drawing and the sound show once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a beast hit the water (`big`: off the cut)
    Splash { x: f64, z: f64, big: bool },
    /// one went down the bank; `first` when it started a crossing
    Jump { x: f64, z: f64, first: bool },
    Grunt { x: f64, z: f64, near: bool },
    Bark { x: f64, z: f64 },
    /// a crocodile took one
    Take { x: f64, z: f64 },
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
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// 0..1
    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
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
            let kind = if rng.f() < 0.09 { Kind::Zebra } else { Kind::Gnu };
            let mut a = Beast::new(rng.next() as u32, kind);
            a.bold = 0.5 + rng.f();
            b.push(a);
            let _ = i;
        }
        let crocs = [
            Croc::at([GULLY + 6.5, 36.5]),
            Croc::at([GULLY + 10.5, 30.0]),
            Croc::at([GULLY + 2.0, 27.0]),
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
                a.x = RAMP + self.rng.s() * 6.0;
                a.z = Z_TOP - 1.0 - self.rng.f() * 8.0;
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
        for i in 0..self.b.len() {
            self.step(i, dt);
        }
        self.separate(dt);
        self.crocs_run(dt);
        self.arrive(dt);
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

    fn step(&mut self, i: usize, dt: f64) {
        let s = self.b[i].state;
        self.b[i].t += dt;
        match s {
            State::Plain => self.plain(i, dt),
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
        if sp > 0.15 {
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

    fn plain(&mut self, i: usize, dt: f64) {
        let press = self.press(i);
        let social = if self.on[FOLLOW] { self.excite } else { 0.0 };
        let crossing = self.crossing;
        let r1 = self.rng.s();
        let r2 = self.rng.f();
        let a = &mut self.b[i];
        let at_lip = a.z < Z_LIP + 1.4;
        let near = (-((a.x - GULLY).abs() - GULLY_W).max(0.0) / 4.0).exp();
        // the nerve: the press behind, the jumping near, a finger
        if at_lip {
            let pushed = if a.hold { 0.75 } else { 0.0 };
            // alone, the press takes most of them only part way: only the boldest go by themselves
            let cap = 0.7 + 0.32 * (a.bold - 0.5);
            let alone = if a.nerve < cap {
                a.bold * (0.004 + 0.005 * press)
            } else {
                0.0
            };
            a.nerve += dt * (alone + 1.1 * social * near + pushed);
        } else if !crossing {
            a.nerve = a.nerve.min(0.6);
        }
        // where it heads: on toward the lip, and along it to the gully while the herd is going
        let toward = if a.hold || crossing { 1.6 } else { 0.45 * a.bold };
        let mut want_z = -(a.z - (Z_LIP + 0.35)).clamp(0.0, 1.0) * toward;
        if a.z > Z_LIP + 10.0 {
            want_z = -1.3;
        }
        if a.nerve < 0.0 {
            // shied back: it steps away from the edge a while
            want_z = 0.6;
        }
        let funnel = if crossing || a.hold { 0.9 } else { 0.0 };
        let mut want_x = (GULLY - a.x).clamp(-1.0, 1.0) * funnel * near.max(0.25) + 0.25 * r1;
        if a.x.abs() > REACH {
            want_x = -a.x.signum() * 0.5;
        }
        a.vx += (want_x - a.vx) * (dt * 2.0).min(1.0);
        a.vz += (want_z - a.vz) * (dt * 2.0).min(1.0);
        a.x += a.vx * dt;
        a.z = (a.z + a.vz * dt).max(Z_LIP + 0.3);
        a.y = far_ground(a.x, a.z);
        // a calm beast standing still grazes
        let calm = a.speed() < 0.2 && !crossing && !a.hold;
        let g = if calm && r2 < 0.5 { 1.0 } else { 0.0 };
        a.head += (g - a.head) * (dt * 0.7).min(1.0);
        // a stranger's animal goes when its own phone says it went (world.rs)
        let free = !matches!(a.who, Who::Seat(_));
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
            .any(|o| o.state == State::Down && o.t < 1.1 && (o.x - x).abs() < 1.8)
    }

    pub fn go_down(&mut self, i: usize) {
        let first = !self.crossing;
        let leap_r = self.rng.f();
        let a = &mut self.b[i];
        a.leap = (a.x - GULLY).abs() > GULLY_W * 0.8 || leap_r < 0.25;
        a.from = [a.x, a.z, a.y];
        let out = if a.leap { 2.4 } else { 1.2 };
        a.to = [a.x + 0.5 * (GULLY - a.x).signum(), Z_FOOT - out, 0.0];
        a.dur = if a.leap { 0.85 } else { 1.5 };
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
            let (x, z, big) = (a.x, a.z, a.leap);
            self.events.push(Event::Splash { x, z, big });
        }
    }

    fn swim(&mut self, i: usize, dt: f64) {
        let flow = if self.on[FLOW] { current(self.b[i].z) } else { 0.0 };
        let a = &mut self.b[i];
        let pace = match a.who {
            Who::Wild => 1.0 + 0.3 * a.bold,
            _ if a.hold => 1.55,
            _ => 0.5,
        };
        // aim upstream of the ramp, so the current carries it on to it
        let aim = RAMP - 1.5 - 2.0 * flow;
        let (dx, dz) = (aim - a.x, Z_NEAR - 0.6 - a.z);
        let d = dx.hypot(dz).max(1e-3);
        let (wx, wz) = (dx / d * pace + flow, dz / d * pace);
        a.vx += (wx - a.vx) * (dt * 1.5).min(1.0);
        a.vz += (wz - a.vz) * (dt * 1.5).min(1.0);
        a.x += a.vx * dt;
        a.z = (a.z + a.vz * dt).clamp(Z_NEAR + 0.2, Z_FOOT - 0.4);
        a.y = 0.0;
        if a.z <= Z_NEAR + 0.4 && (a.x - RAMP).abs() < RAMP_W {
            a.enter(State::Climb);
        } else if a.x > REACH + 3.0 {
            // swept past the picture: a person's lands downstream and comes back up the near side; the
            // herd's own is lost to the river
            if a.person() {
                a.x = RAMP + RAMP_W;
                a.z = Z_NEAR;
                a.enter(State::Climb);
            } else {
                a.enter(State::Gone);
            }
        }
    }

    fn climb(&mut self, i: usize, dt: f64) {
        let a = &mut self.b[i];
        let u = ((Z_NEAR - a.z) / (Z_NEAR - Z_TOP)).clamp(0.0, 1.0);
        a.vz += (-1.6 - a.vz) * (dt * 3.0).min(1.0);
        a.vx += ((RAMP - a.x) * 0.3 - a.vx) * (dt * 2.0).min(1.0);
        a.x += a.vx * dt;
        a.z += a.vz * dt;
        a.y = H_NEAR * u.sqrt();
        if a.z <= Z_TOP {
            a.y = H_NEAR;
            a.enter(State::Away);
        }
    }

    fn away(&mut self, i: usize, dt: f64) {
        let r = self.rng.s();
        let a = &mut self.b[i];
        // it runs a few seconds clear of the river, then walks on, grazing
        let run = (1.0 - a.t / 4.0).clamp(0.0, 1.0);
        let pace = 0.45 + 2.6 * run;
        let side = ((a.seed % 7) as f64 - 3.0) * 0.12;
        let (wx, wz) = (side * pace + 0.3 * r, -pace);
        a.vx += (wx - a.vx) * (dt * 1.5).min(1.0);
        a.vz += (wz - a.vz) * (dt * 1.5).min(1.0);
        a.x += a.vx * dt;
        a.z += a.vz * dt;
        a.y = H_NEAR;
        let g = if run <= 0.0 && (a.seed >> 3) % 3 == 0 {
            1.0
        } else {
            0.0
        };
        a.head += (g - a.head) * (dt * 0.6).min(1.0);
        if a.z < 7.5 || a.x.abs() > 9.0 {
            a.enter(State::Gone);
        }
    }

    /// Bodies don't overlap: a soft push apart between neighbours on the bank and in the water.
    fn separate(&mut self, dt: f64) {
        for c in 0..self.grid.len() {
            for k in 0..self.grid[c].len() {
                let i = self.grid[c][k] as usize;
                let (x, z) = (self.b[i].x, self.b[i].z);
                let mut push = [0.0, 0.0];
                self.around(x, z, 1.5, |j, o| {
                    if j != i && o.state == self.b[i].state {
                        let (dx, dz) = (x - o.x, (z - o.z) * 1.6);
                        let d = dx.hypot(dz).max(0.05);
                        let k = (1.5 - d) / d;
                        push[0] += dx * k;
                        push[1] += dz * k * 0.6;
                    }
                });
                let a = &mut self.b[i];
                a.x += push[0] * dt * 0.9;
                let lip = if a.state == State::Plain {
                    Z_LIP + 0.3
                } else {
                    Z_NEAR + 0.2
                };
                a.z = (a.z + push[1] * dt * 0.9).max(lip);
            }
        }
    }

    fn crocs_run(&mut self, dt: f64) {
        for k in 0..self.crocs.len() {
            if self.crocs[k].under > 0.0 {
                self.crocs[k].under -= dt;
                continue;
            }
            let c = self.crocs[k];
            let prey = self.nearest(c.x, c.z, |a| a.state == State::Swim);
            let mut tx = c.home[0];
            let mut tz = c.home[1];
            if let Some(p) = prey {
                let a = self.b[p];
                let d = (a.x - c.x).hypot(a.z - c.z);
                if d < 7.0 {
                    tx = a.x;
                    tz = a.z;
                }
                let ready = self.t - self.last_take > 45.0 && self.on[CROCS];
                if d < 1.0 && ready && !a.person() && self.rng.f() < dt * 0.5 {
                    self.take(k, p);
                    continue;
                }
            }
            let c = &mut self.crocs[k];
            let (dx, dz) = (tx - c.x, tz - c.z);
            let d = dx.hypot(dz).max(1e-3);
            let sp = (d * 0.25).min(0.65);
            c.vx = dx / d * sp;
            c.x += c.vx * dt;
            c.z = (c.z + dz / d * sp * dt).clamp(Z_NEAR + 1.0, Z_FOOT - 1.0);
            if sp > 0.05 {
                c.face += wrap(dz.atan2(dx) - c.face) * (dt * 1.5).min(1.0);
            }
        }
    }

    fn take(&mut self, k: usize, p: usize) {
        self.last_take = self.t;
        let a = &mut self.b[p];
        a.enter(State::Under);
        let (x, z) = (a.x, a.z);
        let c = &mut self.crocs[k];
        c.under = 14.0;
        c.x = c.home[0];
        c.z = c.home[1];
        self.events.push(Event::Take { x, z });
        // the ones still on the bank may shy back from the edge
        if self.rng.f() < 0.5 {
            self.spook();
        }
    }

    /// The herd shies back from the edge: the crossing stops, the front steps back.
    pub fn spook(&mut self) {
        if !self.crossing {
            return;
        }
        self.crossing = false;
        self.since = 0.0;
        self.excite = 0.0;
        for a in &mut self.b {
            if a.state == State::Plain && a.z < Z_LIP + 6.0 && !a.hold {
                a.nerve = -0.4 - 0.4 * ((a.seed % 11) as f64 / 10.0);
            }
        }
        self.events.push(Event::Spook);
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
        } else if self.rng.f() < dt * fright {
            self.spook();
        }
    }

    /// The gone come back as new arrivals at the back, while the bank has room.
    fn arrive(&mut self, dt: f64) {
        let standing = self
            .b
            .iter()
            .filter(|a| a.state == State::Plain)
            .count();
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
            let i = (self.rng.next() % self.b.len() as u64) as usize;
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
        if let Some(n) = self.nearest(GULLY + 2.0, Z_LIP + 1.0, ok) {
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
            }
            a.hold = on;
        }
    }
}

impl Croc {
    fn at(home: [f64; 2]) -> Croc {
        Croc {
            x: home[0],
            z: home[1],
            home,
            vx: 0.0,
            under: 0.0,
            face: PI,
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

/// An angle brought into -π..π.
pub fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(h: &Herd, s: State) -> usize {
        h.b.iter().filter(|a| a.state == s).count()
    }

    #[test]
    fn left_alone_it_crosses_and_waits_again() {
        let mut h = Herd::new(3);
        let mut crossed = 0;
        let mut waits = 0;
        let mut was = h.crossing;
        for _ in 0..(180 * 60) {
            h.run(1.0 / 60.0);
            for e in h.events.drain(..) {
                if let Event::Jump { .. } = e {
                    crossed += 1;
                }
            }
            if was && !h.crossing {
                waits += 1;
            }
            was = h.crossing;
            for a in &h.b {
                assert!(a.x.is_finite() && a.z.is_finite() && a.y.is_finite());
            }
        }
        assert!(crossed > 40, "only {crossed} went down in three minutes");
        assert!(waits >= 1, "it never stopped to wait");
        assert!(h.crossings >= 2, "{} crossings", h.crossings);
        assert!(count(&h, State::Plain) > 40);
    }

    #[test]
    fn with_no_following_only_a_few_go() {
        let mut h = Herd::new(5);
        h.on[FOLLOW] = false;
        let mut went = 0;
        for _ in 0..(60 * 60) {
            h.run(1.0 / 60.0);
            went += h
                .events
                .drain(..)
                .filter(|e| matches!(e, Event::Jump { .. }))
                .count();
        }
        let mut f = Herd::new(5);
        let mut went_f = 0;
        for _ in 0..(60 * 60) {
            f.run(1.0 / 60.0);
            went_f += f
                .events
                .drain(..)
                .filter(|e| matches!(e, Event::Jump { .. }))
                .count();
        }
        assert!(went * 3 < went_f, "{went} alone against {went_f} following");
    }

    #[test]
    fn a_held_finger_jumps_and_swims_across() {
        let mut h = Herd::new(7);
        let me = h.me().unwrap();
        h.hold(true);
        let mut states = Vec::new();
        for _ in 0..(40 * 60) {
            h.run(1.0 / 60.0);
            h.events.clear();
            let Some(m) = h.me() else { break };
            if m != me {
                break;
            }
            let s = h.b[m].state;
            if states.last() != Some(&s) {
                states.push(s);
            }
        }
        assert!(states.contains(&State::Down), "{states:?}");
        assert!(states.contains(&State::Swim), "{states:?}");
        assert!(states.contains(&State::Away), "{states:?}");
    }
}
