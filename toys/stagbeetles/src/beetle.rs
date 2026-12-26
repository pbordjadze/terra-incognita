//! One stag beetle: what it is doing (`Act`), and where its body is in the wood (`Frame`), from which the
//! puppet is posed (`puppet.rs`).

use crate::wood::{branch, slope};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sex {
    Male,
    Female,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// on the wing from `from` to `to`; lands there if `land`, else leaves the picture
    Fly {
        t: f64,
        dur: f64,
        from: [f64; 3],
        to: [f64; 3],
        land: bool,
    },
    Walk {
        goal: f64,
    },
    Drink,
    /// face to face with `rival`, reared up, jaws open
    Square {
        rival: usize,
        t: f64,
    },
    /// jaws locked with `rival`; `win` says who will lift whom
    Grapple {
        rival: usize,
        t: f64,
        dur: f64,
        win: bool,
    },
    Lift {
        rival: usize,
        t: f64,
    },
    Held {
        by: usize,
    },
    Fall {
        v: [f64; 3],
        spin: f64,
    },
    /// out of the picture for `t` more seconds
    Away {
        t: f64,
    },
    Retreat {
        t: f64,
    },
    /// in a finger's hold
    Carried,
}

/// Where a body is: its origin (between the hind and middle legs, on the bark) and its axes.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub o: [f64; 3],
    pub fwd: [f64; 3],
    pub left: [f64; 3],
    pub up: [f64; 3],
}

impl Frame {
    /// A local point (forward, left, up; cm) in the wood.
    pub fn at(&self, l: [f64; 3]) -> [f64; 3] {
        let mut p = self.o;
        for k in 0..3 {
            p[k] += self.fwd[k] * l[0] + self.left[k] * l[1] + self.up[k] * l[2];
        }
        p
    }
    /// A local direction in the wood.
    pub fn dir(&self, l: [f64; 3]) -> [f64; 3] {
        let mut p = [0.0; 3];
        for k in 0..3 {
            p[k] = self.fwd[k] * l[0] + self.left[k] * l[1] + self.up[k] * l[2];
        }
        p
    }
}

/// Turns `v` about the unit axis `a` by `ang` (Rodrigues).
pub fn rotate(v: [f64; 3], a: [f64; 3], ang: f64) -> [f64; 3] {
    let (s, c) = ang.sin_cos();
    let d = v[0] * a[0] + v[1] * a[1] + v[2] * a[2];
    let x = [
        a[1] * v[2] - a[2] * v[1],
        a[2] * v[0] - a[0] * v[2],
        a[0] * v[1] - a[1] * v[0],
    ];
    [
        v[0] * c + x[0] * s + a[0] * d * (1.0 - c),
        v[1] * c + x[1] * s + a[1] * d * (1.0 - c),
        v[2] * c + x[2] * s + a[2] * d * (1.0 - c),
    ]
}

/// Where the hind legs bear when a beetle rears (local, at size 1).
pub const PIVOT: [f64; 3] = [-1.5, 0.0, 0.0];
/// The tips of a male's jaws, closed (local, at size 1).
pub const JAW_TIP: [f64; 3] = [3.75, 0.0, 1.3];
/// Where a held beetle is gripped: under the front of its body, where the rival's antlers get in (local, at
/// size 1).
pub const GRIPPED: [f64; 3] = [0.9, 0.0, 0.45];

#[derive(Clone, Debug)]
pub struct Beetle {
    pub id: u32,
    pub sex: Sex,
    /// body length against a 5 cm male's
    pub size: f64,
    /// along the branch, and across it (cm)
    pub x: f64,
    pub y: f64,
    /// heading on the bark: 0 toward +x, π toward −x
    pub yaw: f64,
    /// up on the hind legs (0 flat, 1 reared, more when lifting)
    pub rear: f64,
    /// jaws apart (0 closed, 1 wide)
    pub open: f64,
    /// the walk's phase (cycles)
    pub gait: f64,
    /// seconds since it last took wing (the wings' beat)
    pub wing: f64,
    /// where the body is when it isn't standing on the bark (cm)
    pub p: [f64; 3],
    /// how far a falling beetle has turned over (rad)
    pub tumble: f64,
    /// how a held beetle hangs from its lifter's jaws (rad)
    pub held_pitch: f64,
    pub act: Act,
}

impl Beetle {
    pub fn new(id: u32, sex: Sex, size: f64, x: f64) -> Beetle {
        let mut b = Beetle {
            id,
            sex,
            size,
            x,
            y: 0.0,
            yaw: 0.0,
            rear: 0.0,
            open: 0.3,
            gait: id as f64 * 0.37,
            wing: 0.0,
            p: [x, 0.0, 0.0],
            tumble: 0.0,
            held_pitch: 0.0,
            act: Act::Walk { goal: x },
        };
        b.settle();
        b
    }

    /// The bark under its feet (cm).
    pub fn stand(&self) -> [f64; 3] {
        let (zc, r) = branch(self.x);
        let y = self.y.clamp(-r * 0.9, r * 0.9);
        [self.x, y, zc + (r * r - y * y).sqrt()]
    }

    /// Puts it back on its feet on the bark.
    pub fn settle(&mut self) {
        self.p = self.stand();
        self.tumble = 0.0;
        self.held_pitch = 0.0;
    }

    /// +1 facing along +x, −1 along −x.
    pub fn face(&self) -> f64 {
        if self.yaw.cos() >= 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    /// Turns toward heading `want` (only 0 or π are asked); true once facing it.
    pub fn turn_to(&mut self, want: f64, dt: f64) -> bool {
        let mut d = (want - self.yaw).rem_euclid(2.0 * PI);
        if d > PI {
            d -= 2.0 * PI;
        }
        if d.abs() < 0.05 {
            self.yaw = want;
            return true;
        }
        // turning on the spot: the legs step as it turns, toward the camera's side
        let step = (2.2 * dt).min(d.abs());
        self.yaw += step
            * if d.abs() > PI - 0.05 {
                -1.0
            } else {
                d.signum()
            };
        self.gait += dt * 1.2;
        false
    }

    /// Settles back down from a fight: off the hind legs, jaws half closed.
    pub fn relax(&mut self, dt: f64) {
        self.rear += (0.0 - self.rear) * (dt * 2.5).min(1.0);
        self.open += (0.3 - self.open) * (dt * 2.5).min(1.0);
    }

    /// Whether it's on the bark and free to meet a rival.
    pub fn free(&self) -> bool {
        matches!(self.act, Act::Walk { .. } | Act::Drink)
    }

    /// Whether it's on the bark at all.
    pub fn on_bark(&self) -> bool {
        matches!(
            self.act,
            Act::Walk { .. }
                | Act::Drink
                | Act::Square { .. }
                | Act::Grapple { .. }
                | Act::Lift { .. }
                | Act::Retreat { .. }
        )
    }

    /// Its body's place and axes now.
    pub fn frame(&self) -> Frame {
        let s = self.size;
        let (sy, cy) = self.yaw.sin_cos();
        let fwd = [cy, sy, 0.0];
        let left = [-sy, cy, 0.0];
        let up = [0.0, 0.0, 1.0];
        let flat = Frame {
            o: self.stand(),
            fwd,
            left,
            up,
        };
        match self.act {
            Act::Fly { .. } => {
                // flying, the body hangs nearly upright under the beating wings
                let pitch = 1.05;
                let mut f = tilt(flat, pitch);
                f.o = self.p;
                f
            }
            Act::Held { .. } => {
                let f = tilt(flat, self.held_pitch.abs());
                let g = f.dir([GRIPPED[0] * s, 0.0, GRIPPED[2] * s]);
                Frame {
                    o: [self.p[0] - g[0], self.p[1] - g[1], self.p[2] - g[2]],
                    ..f
                }
            }
            Act::Fall { .. } => {
                let mut f = tilt(flat, self.tumble);
                f.left = rotate(f.left, f.fwd, self.tumble * 0.6);
                f.up = rotate(f.up, f.fwd, self.tumble * 0.6);
                f.o = self.p;
                f
            }
            Act::Carried => {
                let mut f = tilt(flat, -0.35);
                f.o = [self.p[0], self.p[1] - 1.0, self.p[2]];
                f
            }
            _ => {
                // the bark's slope along its heading, and up on the hind legs about where they bear
                let lean = slope(self.x).atan() * cy;
                let pitch = lean + self.rear * 0.62;
                let f = tilt(flat, pitch);
                // reared, the body turns about its hind legs, which stay on the bark
                let piv = [PIVOT[0] * s, 0.0, 0.0];
                let before = flat.dir(piv);
                let after = f.dir(piv);
                Frame {
                    o: [
                        flat.o[0] + before[0] - after[0],
                        flat.o[1] + before[1] - after[1],
                        flat.o[2] + before[2] - after[2],
                    ],
                    ..f
                }
            }
        }
    }

    /// Where a male's jaws close now (cm).
    pub fn jaw_tip(&self) -> [f64; 3] {
        let f = self.frame();
        let s = self.size;
        f.at([JAW_TIP[0] * s, 0.0, JAW_TIP[2] * s])
    }
}

/// The frame pitched nose up by `a` (rad) about its left axis.
pub fn tilt(f: Frame, a: f64) -> Frame {
    Frame {
        fwd: rotate(f.fwd, f.left, -a),
        up: rotate(f.up, f.left, -a),
        ..f
    }
}
