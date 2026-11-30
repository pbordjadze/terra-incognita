//! Eiders: the ducks that feed in the race, diving for mussels in the stream (visitbodo, SOURCES.md). A
//! tap brings a few down onto the water; they ride the current as anything afloat does, turned at half the
//! water's spin where they sit and drawn in toward a whirlpool's eye, paddling slowly out of the jet
//! toward the still water; one caught in an eye dives and comes up again down the stream.

use crate::brush::{hash, vary, Hand};
use crate::flow::{Flow, HALF};
use crate::view::Camera;

/// A drake's white, a duck's brown, and the drake's black.
const WHITE: [f32; 3] = [0.95, 0.94, 0.88];
const BROWN: [f32; 3] = [0.45, 0.32, 0.20];
const BLACK: [f32; 3] = [0.06, 0.06, 0.07];
const NAPE: [f32; 3] = [0.62, 0.78, 0.55];
/// An eider is about 60 cm long; drawn no smaller than this many points near the bridge and, toward the
/// horizon, `FAR_LEAST`, or from the bridge it would be a speck (near the bridge that is about five times
/// its size).
const LEAST: f64 = 42.0;
const FAR_LEAST: f64 = 22.0;
const MOST: usize = 12;

#[derive(Clone, Copy, Debug)]
pub struct Eider {
    pub x: f64,
    pub y: f64,
    heading: f64,
    /// seconds since it came down (it lands over the first half second)
    age: f64,
    /// seconds left under water
    under: f64,
    drake: bool,
    id: u32,
}

#[derive(Default)]
pub struct Birds {
    pub eiders: Vec<Eider>,
    next: u32,
    /// events for the sound: landings, and dives
    pub landed: u32,
    pub dived: u32,
}

impl Birds {
    /// A few come down around a point of the sea.
    pub fn land(&mut self, at: [f64; 2]) {
        let n = 3 + (hash(self.next, 1) * 2.0) as u32;
        for i in 0..n {
            let id = self.next.wrapping_add(i);
            if self.eiders.len() >= MOST {
                self.eiders.remove(0);
            }
            let a = hash(id, 2) as f64 * std::f64::consts::TAU;
            let d = 1.5 + hash(id, 3) as f64 * 3.0;
            self.eiders.push(Eider {
                x: at[0] + a.cos() * d,
                y: at[1] + a.sin() * d,
                heading: hash(id, 4) as f64 * std::f64::consts::TAU,
                age: -(i as f64) * 0.12,
                under: 0.0,
                drake: i % 2 == 0,
                id,
            });
        }
        self.next = self.next.wrapping_add(n);
        self.landed += 1;
    }

    pub fn update(&mut self, flow: &Flow, dt: f64) {
        let mut dived = 0;
        for e in &mut self.eiders {
            e.age += dt;
            if e.age < 0.0 {
                continue;
            }
            if e.under > 0.0 {
                e.under -= dt;
                // swimming down the stream under the water
                let v = flow.velocity(e.x, e.y);
                e.x += v[0] * dt * 0.8;
                e.y += v[1] * dt * 0.8;
                continue;
            }
            let v = flow.velocity(e.x, e.y);
            // the water's spin where it sits: half its vorticity turns a floating thing
            let h = 1.0;
            let a = flow.velocity(e.x + h, e.y);
            let b = flow.velocity(e.x, e.y + h);
            let vort = (a[1] - v[1]) / h - (b[0] - v[0]) / h;
            e.heading += 0.5 * vort * dt;
            // drawn in toward an eye; caught in a deep one, it dives
            let mut pull = [0.0; 2];
            for w in &flow.vortices {
                let dx = e.x - w.x;
                let dy = e.y - w.y;
                let d = (dx * dx + dy * dy).sqrt();
                if d < 3.0 * w.r && d > 1e-3 {
                    let s = 0.15 * w.swirl() * (1.0 - d / (3.0 * w.r));
                    pull[0] -= dx / d * s;
                    pull[1] -= dy / d * s;
                    if d < 0.7 * w.r && w.dip() > 1.8 && flow.on[crate::flow::DIP] {
                        e.under = 2.0 + hash(e.id, e.age as u32) as f64 * 2.5;
                    }
                }
            }
            if e.under > 0.0 {
                dived += 1;
            }
            // and paddles out of the jet, slowly
            let out = if e.x.abs() < HALF + 30.0 {
                e.x.signum() * 0.6
            } else {
                0.0
            };
            e.x += (v[0] + pull[0] + out) * dt;
            e.y += (v[1] + pull[1]) * dt;
        }
        self.dived += dived;
        self.eiders
            .retain(|e| e.y < 1800.0 && e.y > -40.0 && e.x.is_finite() && e.y.is_finite());
    }

    pub fn paint(&self, hand: &mut Hand, cam: &Camera, phase: u32) {
        for e in &self.eiders {
            if e.age < 0.0 || e.under > 0.0 {
                continue;
            }
            let Some((c, k)) = cam.sea(e.x, e.y) else {
                continue;
            };
            // its heading on the water, foreshortened on the screen
            let squash =
                ((c[1] - cam.horizon()) / (cam.size[1] - cam.horizon())).clamp(0.25, 1.0) as f32;
            let least = FAR_LEAST + (LEAST - FAR_LEAST) * squash as f64;
            let len = (0.6 * k).max(least) as f32;
            let (hx, hy) = (e.heading.cos() as f32, e.heading.sin() as f32 * squash);
            let c = [c[0] as f32, c[1] as f32];
            let h = hash(e.id, phase);
            if e.age < 0.5 {
                // coming down: wings out, the splash under it
                let lift = (0.5 - e.age as f32) * 2.0;
                for s in [-1.0f32, 1.0] {
                    hand.stroke(
                        &[
                            [c[0], c[1] - len * lift],
                            [c[0] + s * len * 0.9, c[1] - len * (0.6 + lift)],
                        ],
                        len * 0.25,
                        if e.drake { WHITE } else { BROWN },
                        1.0,
                        0.0,
                    );
                }
                hand.dab(
                    [c[0], c[1] + len * 0.1],
                    len * 0.8 * (1.0 - lift),
                    vary(WHITE, h, 0.04),
                    0.4,
                );
                continue;
            }
            afloat(hand, e, c, len, hx, hy, h);
        }
    }
}

/// One eider afloat at `c` (points), `len` long, heading (`hx`, `hy`) on the screen.
fn afloat(hand: &mut Hand, e: &Eider, c: [f32; 2], len: f32, hx: f32, hy: f32, h: f32) {
    let tail = [c[0] - hx * len * 0.5, c[1] - hy * len * 0.5];
    let head = [c[0] + hx * len * 0.5, c[1] + hy * len * 0.5];
    let (back, belly) = if e.drake {
        (WHITE, BLACK)
    } else {
        (BROWN, vary(BROWN, 0.2, 0.2))
    };
    // its wake: a thin pale V trailing it on the water
    for s in [-1.0f32, 1.0] {
        hand.stroke(
            &[
                tail,
                [
                    tail[0] - hx * len * 0.8 - s * hy * len * 0.45,
                    tail[1] - hy * len * 0.8 + s * hx * len * 0.3,
                ],
            ],
            len * 0.07,
            vary(WHITE, h, 0.05),
            0.5,
            0.4,
        );
    }
    // its dark reflection under it, then the body riding low: the sides, then the back
    hand.stroke(
        &[
            [tail[0], tail[1] + len * 0.2],
            [head[0], head[1] + len * 0.2],
        ],
        len * 0.3,
        vary(BLACK, h, 0.03),
        1.0,
        0.3,
    );
    hand.stroke(
        &[
            [tail[0], tail[1] + len * 0.05],
            [head[0], head[1] + len * 0.05],
        ],
        len * 0.5,
        belly,
        0.85,
        0.35,
    );
    hand.stroke(
        &[
            [tail[0], tail[1] - len * 0.06],
            [c[0], c[1] - len * 0.1],
            head,
        ],
        len * 0.32,
        vary(back, h, 0.04),
        0.85,
        0.35,
    );
    // the head held up on its neck, the wedge of the bill forward
    let hd = [head[0] + hx * len * 0.1, head[1] - len * 0.34];
    hand.stroke(
        &[[head[0], head[1] - len * 0.05], hd],
        len * 0.2,
        if e.drake { WHITE } else { BROWN },
        0.9,
        0.3,
    );
    hand.dab(hd, len * 0.17, if e.drake { NAPE } else { BROWN }, 0.3);
    let side = if hx >= 0.0 { 1.0 } else { -1.0 };
    hand.stroke(
        &[hd, [hd[0] + side * len * 0.26, hd[1] + len * 0.05]],
        len * 0.09,
        if e.drake { NAPE } else { vary(BROWN, 0.1, 0.2) },
        0.9,
        0.3,
    );
    if e.drake {
        // the black cap
        hand.dab([hd[0], hd[1] - len * 0.07], len * 0.1, BLACK, 0.3);
    }
}
