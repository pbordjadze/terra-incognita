//! The reader's hand: the stone waiting at the cairn's foot picked up, carried under the finger (a second
//! finger turns it), and let go, set down on what is under it or let fall; and where on the cairn's top a
//! stone is best set (for the plans and the demo).

use crate::stones::{self, Meta, Who};
use crate::{physics, sound, Cairn};
use toy_kit::{Ctx, Phase, PointerEvent};

/// The next stone, waiting at the cairn's foot in front: where it lies (m) and its turn.
pub const WAIT: physics::V2 = [-1.15, -0.42];
/// How far above the finger a lifted stone hangs (points), so the finger doesn't hide it.
pub const LIFT: f64 = 60.0;
/// how far over its nest the demo and the plans let a stone go (m)
pub const DROP: f64 = 0.14;

/// A stone in the hand.
pub struct Hand {
    pub id: u64,
    pub seed: u16,
    pub at: physics::V2,
    pub a: f64,
    pub v: physics::V2,
    pub last: (f64, physics::V2),
    /// a second finger turning it: its id and the angle of the line between the fingers
    pub twist: Option<(u64, f64, [f64; 2])>,
    pub finger: [f64; 2],
}

impl Cairn {
    /// The best place on the cairn's top to set the waiting stone (for the plans and the demo's finger): of
    /// the hollows a stone lowered there and slid downhill comes to (as a hand settles one), the highest
    /// near the middle. Its middle there. (Kept until the cairn or the stone changes.)
    pub(crate) fn nest(&self) -> physics::V2 {
        let key = self
            .heap
            .loose()
            .map(|i| self.heap.world.bodies[i].p)
            .fold(self.next as f64, |k, p| {
                k * 1.000_1 + p[0] * 3.1 + p[1] * 7.7
            });
        if let Some((k, p)) = self.nest.get() {
            // (while stones move, the last answer stands)
            let moving = self.heap.loose().any(|i| !self.heap.world.bodies[i].asleep);
            if k == key || moving {
                return p;
            }
        }
        let (shape, _) = stones::stone(self.next);
        let mut found: Vec<(f64, physics::V2)> = (0..13)
            .filter_map(|k| {
                let x = -0.6 + 0.1 * k as f64;
                let b = stones::settle(&self.heap.world, shape, x, flat_down(self.next))?;
                Some((b.p[1] - 0.5 * b.p[0].abs() - 2.0 * (b.p[0] - x).abs(), b.p))
            })
            .collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        // the highest place a stone let go just over it stays, and knocks nothing off: tried
        let best = found
            .iter()
            .find(|(_, p)| self.stays(*p))
            .or(found.first())
            .map_or([0.0, stones::CORE_TALL + 0.2], |f| f.1);
        self.nest.set(Some((key, best)));
        best
    }

    /// Whether the next stone, let go `DROP` over `p`, comes to rest within a hand's breadth
    /// of it with nothing near it moved.
    fn stays(&self, p: physics::V2) -> bool {
        let mut w = self.heap.world.clone();
        w.retain(|b| b.fixed || (b.p[0] - p[0]).abs() < 0.9);
        let before: Vec<physics::V2> = w.bodies.iter().map(|b| b.p).collect();
        let mine = w.add(stones::body(
            self.next,
            [p[0], p[1] + DROP],
            flat_down(self.next),
        ));
        // (in the wind now, as `physics` pushes the stones in the open)
        let wind = if self.on[crate::words::WIND] {
            0.8 * self.wind_now()
        } else {
            0.0
        };
        for _ in 0..300 {
            for b in w.bodies.iter_mut().filter(|b| !b.fixed) {
                crate::heap::push(b, wind, false);
            }
            w.step();
        }
        let moved = w.bodies[..mine]
            .iter()
            .zip(&before)
            .filter(|(_, q)| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.45)
            .any(|(b, q)| (b.p[0] - q[0]).hypot(b.p[1] - q[1]) > 0.06);
        let m = w.bodies[mine].p;
        !moved && (m[0] - p[0]).hypot(m[1] - p[1]) < 0.08
    }

    fn release(&mut self, ctx: &mut Ctx) {
        let Some(h) = self.hand.take() else {
            return;
        };
        // let go down in the snow in front of the cairn, it is put back where it waited
        let (shape, _) = stones::stone(h.seed);
        if h.at[1] < stones::ground(h.at[0]) + 0.5 * shape.r {
            return;
        }
        let m = Meta {
            seed: h.seed,
            day: self.day_now().clamp(0.0, u16::MAX as f64) as u16,
            who: Who::Mine,
        };
        // (a stone let go a finger's width over what is under it is set down on it; higher, it falls)
        let i = self.heap.put(m, h.at, h.a, 0.04);
        // a stone is set down, not thrown: most of the hand's speed stays with the hand
        let v = [
            (h.v[0] * 0.1).clamp(-0.15, 0.15),
            (h.v[1] * 0.1).clamp(-0.3, 0.1),
        ];
        self.heap.world.bodies[i].v = v;
        self.next = (self.rng.u64() & 0xffff) as u16;
        self.left_for_you = None;
        ctx.haptic();
    }

    pub(crate) fn down(&mut self, e: &PointerEvent) {
        let a = self.arrow_at();
        if self.hand.is_none() && self.arrow > 0.5 && (e.x - a[0]).hypot(e.y - a[1]) < 34.0 {
            self.arrow_down = Some(e.id);
        } else if let Some(h) = self.hand.as_mut() {
            if h.twist.is_none() && h.id != e.id {
                let d = [e.x - h.finger[0], e.y - h.finger[1]];
                h.twist = Some((e.id, d[1].atan2(d[0]), [e.x, e.y]));
            }
        } else {
            self.grab(e);
        }
    }

    pub(crate) fn moved(&mut self, e: &PointerEvent) {
        let w = self.layout.world([e.x, e.y - LIFT]);
        let Some(h) = self.hand.as_mut() else {
            return;
        };
        if h.id == e.id {
            let dt = (e.t - h.last.0).max(1e-3);
            let v = [(w[0] - h.last.1[0]) / dt, (w[1] - h.last.1[1]) / dt];
            h.v = [h.v[0] * 0.6 + v[0] * 0.4, h.v[1] * 0.6 + v[1] * 0.4];
            h.last = (e.t, w);
            h.at = [
                w[0].clamp(-stones::REACH, stones::REACH),
                w[1].clamp(-1.0, 3.4),
            ];
            h.finger = [e.x, e.y];
        } else if let Some((id, a0, _)) = h.twist.filter(|t| t.0 == e.id) {
            let d = [e.x - h.finger[0], e.y - h.finger[1]];
            let a1 = d[1].atan2(d[0]);
            // (screen y runs down: a turn on the glass is the other way in the world)
            h.a -= a1 - a0;
            h.twist = Some((id, a1, [e.x, e.y]));
        }
    }

    pub(crate) fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        if self.arrow_down == Some(e.id) {
            self.arrow_down = None;
            if e.phase == Phase::Up {
                self.ask = true;
                ctx.haptic();
            }
            return;
        }
        let Some(h) = self.hand.as_mut() else {
            return;
        };
        if h.twist.is_some_and(|t| t.0 == e.id) {
            h.twist = None;
        } else if h.id == e.id {
            if e.phase == Phase::Up {
                self.release(ctx);
            } else {
                self.hand = None;
            }
        }
    }

    fn grab(&mut self, e: &PointerEvent) {
        let w = self.layout.world([e.x, e.y - LIFT]);
        // the waiting stone, picked up as it lay
        let a = flat_down(self.next);
        self.hand = Some(Hand {
            id: e.id,
            seed: self.next,
            at: w,
            a,
            v: [0.0; 2],
            last: (e.t, w),
            twist: None,
            finger: [e.x, e.y],
        });
        self.sound.hit(sound::Hit {
            vel: 0.5,
            size: 0.12,
            pan: (w[0] / 2.0).clamp(-1.0, 1.0) as f32,
            grate: true,
        });
    }
}

/// The turn that sets stone `seed` down on its longest side, as a hand sets a stone on a cairn.
pub fn flat_down(seed: u16) -> f64 {
    let (shape, _) = stones::stone(seed);
    let n = shape.n;
    let long = (0..n)
        .max_by(|&i, &j| {
            let len = |k: usize| {
                let (a, b) = (shape.v[k], shape.v[(k + 1) % n]);
                (b[0] - a[0]).hypot(b[1] - a[1])
            };
            len(i).total_cmp(&len(j))
        })
        .unwrap_or(0);
    let m = shape.nrm[long];
    // (turned so that side's outward normal points straight down)
    -std::f64::consts::FRAC_PI_2 - m[1].atan2(m[0])
}
