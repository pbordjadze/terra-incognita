//! What happens on the Brocken, and the hands that work the lanterns.
//!
//! The summit: a walker on the granite at the ridge's edge, the sun low behind, a sea of cloud below
//! in banks that come and go. The walker's shadow falls into the cloud: its head at the antisolar
//! point (as far below the horizon as the sun is above it), its size set by how near the cloud begins
//! (a shadow `h` metres tall on cloud `d` metres off spans atan(h/d)), so the nearer the cloud the
//! greater the giant. Round the head, the glory, whose angular size is set by the droplets alone
//! (1/radius): it does not grow with the shadow.
//!
//! The theatre: Robertson's fantascope rolls on its runners to make the shadow its size (the chariot,
//! never instantly: it has a top speed and must speed up and slow down), its lens racked after it by
//! hand a beat late, so a move blurs before it sharpens (`Chariot`); a second lantern, rolled by the
//! droplets' size, throws the glory.

use crate::mist::Mist;

/// The walker is this tall (m).
pub const WALKER_M: f32 = 1.75;
/// The ridge the walker may walk, metres either side of where the toy opens.
pub const RIDGE_M: f32 = 7.0;
/// The cloud lies this deep behind its near edge (m): the shadow's tunnel through it.
pub const CLOUD_DEPTH_M: f32 = 7.0;
/// Visibility in the cloud (m): light from deeper is dimmed by exp(-z / this).
pub const VISIBILITY_M: f32 = 6.0;

/// The rules, as the sheet lists them.
pub const RULES: [&str; 3] = [
    "Mist below the ridge",
    "The sun low behind you",
    "Droplets all one size",
];

/// A lantern's carriage on its runners: `z` the image's scale (1 = as the slide was painted for), its
/// speed, and the lens's focus following by hand.
#[derive(Clone, Copy, Debug)]
pub struct Chariot {
    pub z: f32,
    pub v: f32,
    pub focus: f32,
    /// top speed and acceleration (scale a second)
    vmax: f32,
    acc: f32,
}

impl Chariot {
    pub fn new(z: f32, vmax: f32, acc: f32) -> Chariot {
        Chariot {
            z,
            v: 0.0,
            focus: z,
            vmax,
            acc,
        }
    }
    /// Rolled toward `target`: braking in time, never past its top speed.
    pub fn roll(&mut self, target: f32, dt: f32) {
        let gap = target - self.z;
        let stop = (2.0 * self.acc * gap.abs()).sqrt() * gap.signum();
        let want = stop.clamp(-self.vmax, self.vmax);
        let dv = (want - self.v).clamp(-self.acc * dt, self.acc * dt);
        self.v += dv;
        self.z = (self.z + self.v * dt).max(0.05);
        // the lens is racked after the carriage, a beat late
        self.focus += (self.z - self.focus) * (1.0 - (-dt / 0.3).exp());
    }
    /// How far out of focus, as a fraction of the image (0 sharp).
    pub fn blur(&self) -> f32 {
        ((self.z - self.focus).abs() / self.z.max(0.05)).min(1.0)
    }
}

/// The weather's turn: a bank coming in, staying, going, and clear air before the next.
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    /// seconds into this bank
    pub age: f32,
    /// how long it stays in
    pub stay: f32,
    /// clear air after it
    pub clear: f32,
    /// its droplets' radius (µm), growing as the bank ages
    pub radius: f32,
    /// how near its surface climbs (screen fraction of the bank's top)
    pub top: f32,
    pub n: u32,
}

impl Bank {
    /// The `n`th bank (seeded, so the toy plays the same each time).
    pub fn nth(n: u32, first: bool) -> Bank {
        let h = |k: u32| crate::glass::hash(n as i32, k as i32, 0xB0C7);
        Bank {
            age: if first { 5.4 } else { 0.0 },
            stay: 26.0 + 18.0 * h(1),
            clear: 5.0 + 5.0 * h(2),
            radius: 7.5 + 5.5 * h(3),
            top: 0.335 + 0.03 * h(4),
            n,
        }
    }
    /// 0..1, how far in the bank is: rising over 6 s, gone in 7 s.
    pub fn level(&self) -> f32 {
        let rise = (self.age / 6.0).min(1.0);
        let fall = ((self.stay + 7.0 - self.age) / 7.0).clamp(0.0, 1.0);
        rise.min(fall)
    }
    pub fn over(&self) -> bool {
        self.age > self.stay + 7.0 + self.clear
    }
}

/// How near the cloud's edge comes below the ridge at `x` metres along it: a crag where it laps close,
/// gentler slopes where it lies far off.
pub fn cloud_near_m(x: f32) -> f32 {
    (4.3 + 1.1 * (x * 0.42 - 1.2).sin() + 0.5 * (x * 1.13 + 2.0).sin()).max(3.0)
}

/// The top of the rocks under the walker's feet at `x` m (screen fraction of the height).
pub fn ground(x: f32) -> f32 {
    0.785 + 0.012 * (x * 1.7).sin() + 0.008 * (x * 3.1 + 1.0).sin()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// arms' angles from hanging (radians; left, right), legs' (left, right)
    pub arm: [f32; 2],
    pub leg: [f32; 2],
}

pub struct Stage {
    pub t: f32,
    pub on: [bool; 3],
    /// the walker: where along the ridge (m), its speed, where the finger wants it
    pub x: f32,
    pub vx: f32,
    pub goal: Option<f32>,
    /// the arms: raised 0..1 each, where the finger asks them
    pub raise: [f32; 2],
    pub reach: Option<[f32; 2]>,
    /// a wave: seconds since a tap's (for a tap that isn't a drag)
    pub wave: f32,
    stride: f32,
    pub pose: Pose,
    /// the sun's height (degrees) and the evening's clock
    pub sun: f32,
    pub evening: f32,
    pub bank: Bank,
    pub mist: Mist,
    pub spectre: Chariot,
    pub glory: Chariot,
    /// the shadow's angular height now (degrees) and how much of it shows (0..1)
    pub shadow_deg: f32,
    pub seen: f32,
    /// events for the sound: a step, the bank at its greatest, the evening's end
    pub steps: Vec<f32>,
    pub gong: bool,
    gonged: u32,
    /// how near the cloud's edge is now (m), how mixed the droplets (0 one size .. 1 mixed), the wind
    /// drum's crank (0..1), the evenings gone by
    pub near_m: f32,
    pub droplets_mixed: f32,
    crank: f32,
    level: f32,
    /// a gust (a shake of the phone): 1 at once, dying away
    pub gust: f32,
    evenings: u32,
    /// mist steps left of the moment before the curtain opens (`warm`)
    opening: u32,
}

/// The evening: the sun sinks from 7° to just under the horizon in this long (s), then the stage is
/// dark this long and the next evening begins.
pub const EVENING_S: f32 = 170.0;
pub const DARK_S: f32 = 6.0;

impl Stage {
    /// A stage before its first bank has begun to climb (warm it, `warm`, before showing it).
    pub fn cold() -> Stage {
        let bank = Bank::nth(0, true);
        let mut s = Stage {
            t: 0.0,
            on: [true; 3],
            x: 0.0,
            vx: 0.0,
            goal: None,
            raise: [0.0; 2],
            reach: None,
            wave: 9.0,
            stride: 0.0,
            pose: Pose::default(),
            sun: 7.0,
            evening: 0.0,
            bank,
            mist: Mist::new(0x0B0C_C3E7),
            // the opening: the carriage close to the curtain, the figure small, as in Robertson's
            spectre: Chariot::new(0.55, 0.9, 0.7),
            glory: Chariot::new(1.0, 0.5, 0.6),
            shadow_deg: 0.0,
            seen: 0.0,
            steps: Vec::new(),
            gong: false,
            gonged: u32::MAX,
            near_m: 40.0,
            droplets_mixed: 0.0,
            crank: 0.0,
            level: 0.0,
            gust: 0.0,
            evenings: 0,
            opening: 100,
        };
        s.glory = Chariot::new(crate::glory_table::R0_UM / bank.radius, 0.5, 0.6);
        s
    }

    /// A stage as the curtain opens, its first bank already climbing a moment (`warm` run through).
    pub fn new() -> Stage {
        let mut s = Stage::cold();
        while !s.warm() {}
        s
    }

    /// A slice of the moment the bank has been climbing before the curtain opens; true once it is done.
    pub fn warm(&mut self) -> bool {
        for _ in 0..10 {
            if self.opening == 0 {
                return true;
            }
            self.mist
                .step(1.0 / 20.0, self.bank.level(), self.bank.top, 0.25);
            self.bank.age += 1.0 / 20.0;
            self.opening -= 1;
        }
        self.opening == 0
    }

    fn sun_height(&self) -> f32 {
        if !self.on[1] {
            return 34.0;
        }
        7.0 - 7.6 * (self.evening / EVENING_S).min(1.0)
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.walk(dt);
        self.arms(dt);
        // the sun: sinking through the evening; switched off, it stands high
        self.evening += dt;
        if self.evening > EVENING_S + DARK_S {
            self.evening = 0.0;
            self.evenings += 1;
        }
        let want = self.sun_height();
        let k = if self.on[1] {
            1.0 - (-dt / 0.4).exp()
        } else {
            1.0 - (-dt / 1.2).exp()
        };
        self.sun += (want - self.sun) * k;
        // the weather
        self.bank.age += dt;
        if self.bank.over() {
            self.bank = Bank::nth(self.bank.n + 1, false);
        }
        // droplets grow as the bank ages: its glory slowly shrinks
        let r = self.bank.radius * (1.0 + self.bank.age * 0.004);
        let level = if self.on[0] { self.bank.level() } else { 0.0 };
        // the wind drum is cranked while a bank climbs or drains
        let change = ((level - self.level) / dt.max(1e-3)).abs();
        self.level = level;
        self.gust *= (-dt / 2.5).exp();
        let want = ((change * 4.0).min(1.0) * 0.85 + 0.06 + self.gust).min(1.0);
        self.crank += (want - self.crank) * (1.0 - (-dt / 0.6).exp());
        let mixed = if self.on[2] { 0.0 } else { 1.0 };
        self.droplets_mixed += (mixed - self.droplets_mixed) * (1.0 - (-dt / 0.5).exp());
        self.mist
            .step(dt, level, self.bank.top, 0.25 + 4.0 * self.gust);
        // the shadow: the nearer the cloud's edge, the greater; the cloud's edge comes nearer as the bank
        // climbs (from 40 m off to its place under the crag)
        let near = cloud_near_m(self.x) + (1.0 - level) * 40.0;
        self.near_m = near;
        let deg = (WALKER_M / near).atan().to_degrees();
        self.shadow_deg = deg;
        // the carriage is rolled to the size (scale 1 = a shadow 20° tall)
        self.spectre.roll(deg / 20.0, dt);
        self.glory.roll(crate::glory_table::R0_UM / r, dt);
        let lit = smooth(-0.6, 0.8, self.sun) * (1.0 - smooth(10.0, 18.0, self.sun));
        self.seen = level * lit;
        // the tam-tam, struck once a bank, when the giant is at its greatest (Mémoires I p. 357)
        if self.bank.n != self.gonged
            && self.bank.age > 4.0
            && self.spectre.v.abs() < 0.02
            && self.seen > 0.5
        {
            self.gong = true;
            self.gonged = self.bank.n;
        }
    }

    fn walk(&mut self, dt: f32) {
        let want_v = match self.goal {
            Some(g) => ((g - self.x) * 2.2).clamp(-1.3, 1.3),
            None => 0.0,
        };
        self.vx += (want_v - self.vx) * (1.0 - (-dt / 0.18).exp());
        let before = self.x;
        self.x = (self.x + self.vx * dt).clamp(-RIDGE_M, RIDGE_M);
        if (self.x - before).abs() < 1e-6 {
            self.vx *= 0.5;
        }
        // a stride of 0.7 m; each half a step's footfall
        let old = self.stride;
        self.stride += (self.x - before).abs() / 0.7;
        if (old * 2.0).floor() != (self.stride * 2.0).floor() {
            self.steps.push((self.vx.abs() / 1.3).clamp(0.2, 1.0));
        }
        let swing =
            (self.stride * std::f32::consts::PI).sin() * (self.vx.abs() / 1.3).min(1.0) * 0.22;
        self.pose.leg = [swing, -swing];
    }

    fn arms(&mut self, dt: f32) {
        self.wave += dt;
        let mut want = [0.0f32; 2];
        if let Some(r) = self.reach {
            // the finger's height raises both arms, the arm on its side more
            want = [
                r[1] * (0.75 + 0.25 * (1.0 - r[0])),
                r[1] * (0.75 + 0.25 * r[0]),
            ];
        } else if self.wave < 1.4 {
            let w = (self.wave / 1.4 * std::f32::consts::PI).sin();
            want = [w * 0.55, w * 0.95];
        }
        for i in 0..2 {
            self.raise[i] += (want[i] - self.raise[i]) * (1.0 - (-dt / 0.16).exp());
        }
        // from hanging to straight up (with a little swing with the stride)
        let swing = self.pose.leg[0] * 0.5;
        let flutter = if self.wave < 1.4 {
            (self.wave * 14.0).sin() * 0.12
        } else {
            0.0
        };
        self.pose.arm = [
            -(self.raise[0] * 2.7) + swing,
            self.raise[1] * 2.7 - swing + flutter * self.raise[1],
        ];
    }

    /// The wind drum's crank, 0..1.
    pub fn wind(&self) -> f32 {
        self.crank
    }

    /// The hall's lamps: out at the evening's end while the slides are changed, up again for the next.
    pub fn house(&self) -> f32 {
        let out = smooth(EVENING_S, EVENING_S + 2.0, self.evening);
        let up = if self.evenings > 0 {
            smooth(0.0, 1.5, self.evening)
        } else {
            1.0
        };
        (1.0 - out) * up
    }
}

impl Default for Stage {
    fn default() -> Self {
        Stage::new()
    }
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
