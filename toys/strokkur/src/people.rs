//! The people at the rope, seen from behind: jointed shadow puppets of black card, as Ōfuji's figures were,
//! on the plate nearest the lens and so a little soft. They wait; when the pool bulges, phones go up; when it
//! goes, arms go up. Each joint is moved a little each frame, as a puppet is.

use crate::cut::{ell, outline, Cuts, Mat, Rng};
use crate::geyser::Stage;
use crate::scene::Camera;

const Z: f32 = -7.6;

#[derive(Clone, Copy, PartialEq)]
enum Pose {
    Rest,
    Phone,
    Cheer,
}

struct Person {
    x: f32,
    tall: f32,
    /// how far each arm is raised now (0 down .. 1 the pose)
    lift: [f32; 2],
    pose: Pose,
    want: Pose,
    lag: f32,
    clock: f32,
    phone: bool,
    seed: u32,
}

pub struct People {
    folk: Vec<Person>,
    rng: Rng,
}

impl Default for People {
    fn default() -> Self {
        Self::new()
    }
}

impl People {
    pub fn new() -> People {
        let mut rng = Rng::new(1956);
        let spots = [
            (-1.95, 1.74, true),
            (-1.05, 1.62, false),
            (0.15, 1.84, true),
            (0.78, 1.15, false),
            (2.2, 1.66, true),
        ];
        let folk = spots
            .iter()
            .enumerate()
            .map(|(k, &(x, tall, phone))| Person {
                x,
                tall,
                lift: [0.0; 2],
                pose: Pose::Rest,
                want: Pose::Rest,
                lag: rng.range(0.05, 0.6),
                clock: 0.0,
                phone,
                seed: 400 + k as u32,
            })
            .collect();
        People { folk, rng }
    }

    pub fn update(&mut self, stage: Stage, dt: f32) {
        let want = |p: &Person| match stage {
            Stage::Bulge { .. } if p.phone => Pose::Phone,
            // (a boiling spring's spit of a few metres is not cheered)
            Stage::Jet { v0, .. } if v0 < 12.0 => Pose::Rest,
            Stage::Jet { .. } if p.phone => Pose::Phone,
            Stage::Jet { .. } => Pose::Cheer,
            _ => Pose::Rest,
        };
        for p in &mut self.folk {
            let w = want(p);
            if w != p.want {
                p.want = w;
                p.clock = 0.0;
            }
            p.clock += dt;
            // they react a moment late, and put their arms down later still
            let delay = if w == Pose::Rest {
                1.2 + p.lag * 3.0
            } else {
                p.lag
            };
            if p.clock > delay {
                p.pose = p.want;
            }
            let up = if p.pose == Pose::Rest { 0.0 } else { 1.0 };
            for (k, l) in p.lift.iter_mut().enumerate() {
                let both = p.pose == Pose::Cheer || k == 1;
                let target = if both { up } else { 0.0 };
                *l += (target - *l) * (dt * 5.0).min(1.0);
            }
        }
        let _ = self.rng.f();
    }

    pub fn draw(&self, c: &mut Cuts, cam: &Camera, frame: u32) {
        let card = Mat::card().soft(2.6);
        for p in &self.folk {
            let mut rng = Rng::new(p.seed.wrapping_mul(13) ^ frame);
            let jig = |r: &mut Rng| r.s() * 0.008;
            let at = |x: f32, y: f32| cam.at([p.x + x, y, Z]);
            let s = cam.scale(Z);
            let k = p.tall / 1.75;
            // legs
            for side in [-1.0f32, 1.0] {
                let a = at(side * 0.09 * k, 0.88 * k);
                let b = at(side * 0.1 * k + jig(&mut rng), 0.0);
                let w = 0.075 * k * s;
                c.ribbon(&[a, b], &[[w, w], [w * 0.8, w * 0.8]], &card, 200.0);
            }
            // the anorak, cut as one piece with its hood
            let body = [
                at(-0.27 * k, 0.74 * k),
                at(-0.24 * k, 1.12 * k),
                at(-0.22 * k, 1.44 * k),
                at(-0.12 * k, 1.52 * k),
                at(-0.1 * k + jig(&mut rng), 1.74 * k),
                at(0.0, 1.8 * k),
                at(0.1 * k + jig(&mut rng), 1.74 * k),
                at(0.12 * k, 1.52 * k),
                at(0.22 * k, 1.44 * k),
                at(0.24 * k, 1.12 * k),
                at(0.27 * k, 0.74 * k),
            ];
            c.fan(at(0.0, 1.15 * k), &body, &card, 201.0, 0.0);
            let head = at(0.0, 1.62 * k);
            let rim = outline(head, 12, 0.0, &mut rng, 0.4, |a| {
                ell(0.14 * k * s, 0.15 * k * s, a)
            });
            c.fan(head, &rim, &card, 202.0, 0.0);
            // arms: down at the sides, or up with a phone, or both up
            for (side, lift) in [(-1.0f32, p.lift[0]), (1.0, p.lift[1])] {
                let sh = [side * 0.2 * k, 1.42 * k];
                let (el, ha) = if p.phone && p.pose != Pose::Cheer {
                    (
                        [side * (0.3 - 0.08 * lift) * k, (1.1 + 0.4 * lift) * k],
                        [side * (0.26 - 0.2 * lift) * k, (0.82 + 0.98 * lift) * k],
                    )
                } else {
                    (
                        [side * (0.27 + 0.05 * lift) * k, (1.1 + 0.62 * lift) * k],
                        [side * (0.26 + 0.12 * lift) * k, (0.82 + 1.25 * lift) * k],
                    )
                };
                let pts = [
                    at(sh[0], sh[1]),
                    at(el[0] + jig(&mut rng), el[1]),
                    at(ha[0] + jig(&mut rng), ha[1] + jig(&mut rng)),
                ];
                let w = 0.055 * k * s;
                c.ribbon(&pts, &[[w, w], [w, w], [w * 0.8, w * 0.8]], &card, 203.0);
                if p.phone && side > 0.0 && lift > 0.5 {
                    // the phone held up over the hoods
                    let q = at(ha[0], ha[1] + 0.07 * k);
                    let (hw, hh) = (0.04 * k * s, 0.075 * k * s);
                    let rim = [
                        [q[0] - hw, q[1] - hh],
                        [q[0] + hw, q[1] - hh],
                        [q[0] + hw, q[1] + hh],
                        [q[0] - hw, q[1] + hh],
                    ];
                    c.fan(q, &rim, &card, 204.0, 0.0);
                }
            }
        }
    }
}
