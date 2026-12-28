//! The finger: a tap drops your toy where it touches the sea, a drag turns the globe (and flings it on), two
//! fingers pinch the eye nearer or farther.

use crate::look::{Camera, HOME};
use toy_kit::{Phase, PointerEvent};

/// A finger that moves no farther than this (points) and lifts within `TAP_S` is a tap.
const TAP_PT: f64 = 10.0;
const TAP_S: f64 = 0.45;
pub const NEAR: f32 = 1.6;
pub const FAR: f32 = 4.6;

struct Finger {
    id: u64,
    at: [f64; 2],
    last: [f64; 2],
    t0: f64,
    last_t: f64,
    moved: bool,
}

#[derive(Default)]
pub struct Hand {
    fingers: Vec<Finger>,
    /// the globe turning on after a fling (degrees a second, east and north)
    pub spin: [f32; 2],
    vel: [f32; 2],
    span: Option<f64>,
}

/// What the finger did that the toy acts on.
pub enum Did {
    Tap([f32; 2]),
    Nothing,
}

impl Hand {
    pub fn busy(&self) -> bool {
        !self.fingers.is_empty()
    }

    fn spread(&self) -> Option<f64> {
        (self.fingers.len() >= 2).then(|| {
            let (a, b) = (self.fingers[0].last, self.fingers[1].last);
            (a[0] - b[0]).hypot(a[1] - b[1]).max(1.0)
        })
    }

    pub fn pointer(&mut self, cam: &mut Camera, radius: f32, e: PointerEvent) -> Did {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite() && e.t.is_finite()) {
            return Did::Nothing;
        }
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= 10 || self.fingers.iter().any(|f| f.id == e.id) {
                    return Did::Nothing;
                }
                self.spin = [0.0; 2];
                self.vel = [0.0; 2];
                self.fingers.push(Finger {
                    id: e.id,
                    at: p,
                    last: p,
                    t0: e.t,
                    last_t: e.t,
                    moved: false,
                });
                if self.fingers.len() >= 2 {
                    for f in &mut self.fingers {
                        f.moved = true;
                    }
                    self.span = self.spread();
                }
                Did::Nothing
            }
            Phase::Move => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return Did::Nothing;
                };
                let f = &mut self.fingers[i];
                let d = [p[0] - f.last[0], p[1] - f.last[1]];
                let dt = (e.t - f.last_t).max(1e-3);
                (f.last, f.last_t) = (p, e.t);
                if !f.moved && (p[0] - f.at[0]).hypot(p[1] - f.at[1]) > TAP_PT {
                    f.moved = true;
                }
                if self.fingers.len() >= 2 {
                    if let (Some(s0), Some(s1)) = (self.span, self.spread()) {
                        cam.dist = (cam.dist * (s0 / s1) as f32).clamp(NEAR, FAR);
                        self.span = Some(s1);
                    }
                    return Did::Nothing;
                }
                if !self.fingers[0].moved {
                    return Did::Nothing;
                }
                // the place under the finger stays under it, near enough: a point's worth of the globe's radius
                let k = (180.0 / std::f32::consts::PI) / radius.max(20.0) * (cam.dist - 1.0)
                    / (HOME - 1.0);
                let dl = -d[0] as f32 * k / cam.lat.to_radians().cos().max(0.3);
                let da = d[1] as f32 * k;
                cam.lon = (cam.lon + dl + 540.0).rem_euclid(360.0) - 180.0;
                cam.lat = (cam.lat + da).clamp(-75.0, 80.0);
                let a = (dt / 0.06).min(1.0) as f32;
                self.vel = [
                    self.vel[0] + (dl / dt as f32 - self.vel[0]) * a,
                    self.vel[1] + (da / dt as f32 - self.vel[1]) * a,
                ];
                Did::Nothing
            }
            _ => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return Did::Nothing;
                };
                let f = self.fingers.remove(i);
                self.span = self.spread();
                if !f.moved && e.t - f.t0 < TAP_S && e.phase == Phase::Up {
                    return Did::Tap([p[0] as f32, p[1] as f32]);
                }
                if f.moved && self.fingers.is_empty() && e.t - f.last_t < 0.08 {
                    self.spin = self.vel.map(|v| {
                        if v.is_finite() {
                            v.clamp(-120.0, 120.0)
                        } else {
                            0.0
                        }
                    });
                }
                Did::Nothing
            }
        }
    }

    /// The globe running on after a fling, slowing.
    pub fn coast(&mut self, cam: &mut Camera, dt: f32) {
        if self.busy() {
            return;
        }
        cam.lon = (cam.lon + self.spin[0] * dt + 540.0).rem_euclid(360.0) - 180.0;
        cam.lat = (cam.lat + self.spin[1] * dt).clamp(-75.0, 80.0);
        let k = (-dt / 0.7).exp();
        self.spin = self.spin.map(|v| if v.abs() < 0.05 { 0.0 } else { v * k });
    }
}
