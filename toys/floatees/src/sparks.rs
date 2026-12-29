//! The splashes and wakes, as the Genesis Demo's explosions were made (Reeves 1983, section 3): each a particle
//! system whose generation shape is a small circle on the planet's surface, its particles thrown up within an
//! ejection cone at a mean speed and variance, pulled back by gravity along parabolas, their colour cooling as
//! they age, and killed when their lifetime runs out or they fall below the surface. A toy dropped in throws one
//! up; each of the people's toys, a parent system, keeps a thin one going behind it, its wake; two that meet
//! throw one together. A drop also sends out rings as the Genesis Demo's wall of fire was made (section 3): a
//! top-level system at the drop whose particles are themselves small splashes, spaced at random round
//! concentric rings, each ring's as many as its circumference holds, each starting when the ring's distance
//! from the drop says. All are in the frame's own seconds (not the sea's), on a globe of radius 1.

use crate::drift::unit;

/// The most sparks alive at once, everyone's together (a hundred people tapping must stay a picture).
pub const MOST: usize = 4000;

#[derive(Clone, Copy)]
pub struct Spark {
    pub p: [f32; 3],
    pub v: [f32; 3],
    pub c: [f32; 3],
    pub life: f32,
    pub age: f32,
    pub size: f32,
    /// cools as the paper's fire did (green and blue first), or only dims
    pub cool: bool,
}

#[derive(Default)]
pub struct Sparks {
    pub all: Vec<Spark>,
    seed: u32,
    /// the second-level systems waiting to start: when (this clock), where, what
    waiting: Vec<(f32, f32, f32, Burst)>,
    clock: f32,
}

/// The most second-level systems waiting at once.
const WAITING_MOST: usize = 800;

/// A wall of rings: how many rings, the outermost's radius (globe radii), how fast the wall spreads (radii a
/// second), how far apart its systems sit round a ring (radii), and each system's splash.
#[derive(Clone, Copy)]
pub struct Rings {
    pub rings: usize,
    pub reach: f32,
    pub speed: f32,
    pub spacing: f32,
    pub each: Burst,
}

impl Rings {
    /// The rings a drop sends out across the water.
    pub fn drop(colour: [f32; 3]) -> Rings {
        Rings {
            rings: 5,
            reach: 0.07,
            speed: 0.035,
            spacing: 0.005,
            each: Burst {
                n: 7,
                radius: 0.002,
                speed: 0.05,
                speed_var: 0.015,
                cone: 0.5,
                life: 1.2,
                size: 2.0,
                colour,
                colour_var: 0.12,
                cool: false,
            },
        }
    }
}

/// A place on the unit sphere (x towards 0 E on the equator, y towards 90 E, z north).
pub fn unit3(lon: f32, lat: f32) -> [f32; 3] {
    let (l, a) = (lon.to_radians(), lat.to_radians());
    [a.cos() * l.cos(), a.cos() * l.sin(), a.sin()]
}

fn norm(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / n, v[1] / n, v[2] / n]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// What one explosion is: how many, how far out its circle reaches (globe radii), its mean upward speed and
/// variance (radii a second), the cone's half angle (radians), its lifetime, the particles' size, its colour.
#[derive(Clone, Copy)]
pub struct Burst {
    pub n: usize,
    pub radius: f32,
    pub speed: f32,
    pub speed_var: f32,
    pub cone: f32,
    pub life: f32,
    pub size: f32,
    pub colour: [f32; 3],
    pub colour_var: f32,
    pub cool: bool,
}

impl Burst {
    /// A toy dropped into the sea: a tall column of spray.
    pub fn splash(colour: [f32; 3]) -> Burst {
        Burst {
            n: 220,
            radius: 0.004,
            speed: 0.17,
            speed_var: 0.07,
            cone: 0.4,
            life: 3.0,
            size: 1.6,
            colour,
            colour_var: 0.15,
            cool: false,
        }
    }
    /// A wake's few sparks a second behind a toy.
    pub fn wake(colour: [f32; 3]) -> Burst {
        Burst {
            n: 1,
            radius: 0.0015,
            speed: 0.03,
            speed_var: 0.012,
            cone: 0.9,
            life: 1.4,
            size: 1.0,
            colour,
            colour_var: 0.1,
            cool: false,
        }
    }
    /// The storm putting all 28,800 into the sea.
    pub fn storm() -> Burst {
        Burst {
            n: 1200,
            radius: 0.008,
            speed: 0.24,
            speed_var: 0.1,
            cone: 0.6,
            life: 3.6,
            size: 1.5,
            colour: [1.0, 0.55, 0.2],
            colour_var: 0.4,
            cool: true,
        }
    }
}

/// Gravity's pull back to the surface (radii a second squared).
const G: f32 = 0.22;

impl Sparks {
    /// A wall of rings round (lon, lat): its second-level systems spaced at random round each ring, started
    /// as the wall reaches them.
    pub fn rings(&mut self, lon: f32, lat: f32, w: Rings) {
        if !(lon.is_finite() && lat.is_finite()) {
            return;
        }
        let c = lat.to_radians().cos().max(0.05);
        for k in 1..=w.rings {
            let r = w.reach * k as f32 / w.rings as f32;
            let n = ((std::f32::consts::TAU * r / w.spacing).ceil() as usize).max(3);
            for _ in 0..n {
                if self.waiting.len() >= WAITING_MOST {
                    return;
                }
                self.seed = self.seed.wrapping_add(1);
                let a = std::f32::consts::PI * unit(self.seed, 21);
                let rr = r * (1.0 + 0.08 * unit(self.seed, 22));
                let (dl, da) = ((rr * a.cos()).to_degrees() / c, (rr * a.sin()).to_degrees());
                let due = self.clock + rr / w.speed;
                let mut b = w.each;
                // (the outer rings fainter: the wall dies as it goes)
                b.colour = b
                    .colour
                    .map(|x| x * (1.0 - 0.4 * k as f32 / w.rings as f32));
                self.waiting
                    .push((due, lon + dl, (lat + da).clamp(-85.0, 85.0), b));
            }
        }
    }

    pub fn burst(&mut self, lon: f32, lat: f32, b: Burst) {
        if !(lon.is_finite() && lat.is_finite()) {
            return;
        }
        let up = unit3(lon, lat);
        let east = norm(cross([0.0, 0.0, 1.0], up));
        let east = if east[0].is_finite() {
            east
        } else {
            [1.0, 0.0, 0.0]
        };
        let north = cross(up, east);
        for _ in 0..b.n {
            if self.all.len() >= MOST {
                // the oldest give way
                self.all.swap_remove(0);
            }
            self.seed = self.seed.wrapping_add(1);
            let s = self.seed;
            let (a, r) = (
                std::f32::consts::PI * unit(s, 1),
                b.radius * (0.5 + 0.5 * unit(s, 2)).sqrt(),
            );
            let p0 = [
                up[0] + r * (a.cos() * east[0] + a.sin() * north[0]),
                up[1] + r * (a.cos() * east[1] + a.sin() * north[1]),
                up[2] + r * (a.cos() * east[2] + a.sin() * north[2]),
            ];
            // within the inverted cone round the up direction
            let tilt = b.cone * (0.5 + 0.5 * unit(s, 3)).sqrt();
            let turn = std::f32::consts::PI * unit(s, 4);
            let dir = [0, 1, 2].map(|k| {
                up[k] * tilt.cos() + tilt.sin() * (turn.cos() * east[k] + turn.sin() * north[k])
            });
            let speed = (b.speed + b.speed_var * unit(s, 5)).max(0.0);
            let shade = 1.0 + b.colour_var * unit(s, 6);
            self.all.push(Spark {
                p: p0,
                v: dir.map(|d| d * speed),
                c: b.colour.map(|c| (c * shade).clamp(0.0, 1.0)),
                life: b.life * (0.75 + 0.25 * unit(s, 7)),
                age: 0.0,
                size: b.size,
                cool: b.cool,
            });
        }
    }

    /// The sparks' flight over `dt` seconds: up and back down along parabolas, the storm's green and blue cooling first.
    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        let now = self.clock;
        let due: Vec<(f32, f32, f32, Burst)> = self
            .waiting
            .iter()
            .filter(|w| w.0 <= now)
            .copied()
            .collect();
        self.waiting.retain(|w| w.0 > now);
        for (_, lon, lat, b) in due {
            self.burst(lon, lat, b);
        }
        self.all.retain_mut(|s| {
            s.age += dt;
            let r = (s.p[0] * s.p[0] + s.p[1] * s.p[1] + s.p[2] * s.p[2]).sqrt();
            let down = s.p.map(|x| -x / r.max(1e-6));
            for k in 0..3 {
                s.v[k] += down[k] * G * dt;
                s.p[k] += s.v[k] * dt;
            }
            let k = if s.cool {
                [0.5, 1.2, 1.6]
            } else {
                [0.9, 0.9, 0.9]
            };
            for (c, k) in s.c.iter_mut().zip(k) {
                *c *= (-dt * k).exp();
            }
            let r = (s.p[0] * s.p[0] + s.p[1] * s.p[1] + s.p[2] * s.p[2]).sqrt();
            s.age < s.life && r >= 0.9995
        });
    }
}
