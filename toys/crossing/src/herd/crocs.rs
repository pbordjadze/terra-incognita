//! The crocodiles: they lie downstream of the lane, each its own size and showing as much of itself as it
//! likes, drifting about their places and sinking out of sight a while now and then. They close only on the
//! herd's own swimmers (never on a person's animal, so a finger never brings one), and now and then one takes
//! an animal: it goes under and is gone; the bank may shy back from the edge.

use super::{wrap, Croc, Event, Herd, State, CROCS, Z_FOOT, Z_LIP, Z_NEAR};
use std::f64::consts::PI;

impl Herd {
    pub(super) fn crocs_run(&mut self, dt: f64) {
        for k in 0..self.crocs.len() {
            self.crocs[k].wander += dt;
            if self.crocs[k].under > 0.0 {
                self.crocs[k].under -= dt;
                continue;
            }
            // now and then it sinks and comes up again a little way off
            if self.rng.f() < dt / 28.0 {
                let r = self.rng.s();
                let c = &mut self.crocs[k];
                c.under = 5.0 + 6.0 * r.abs();
                c.x = c.home[0] + 2.5 * r;
                continue;
            }
            let c = self.crocs[k];
            let prey = self.nearest(c.x, c.z, |a| a.state == State::Swim && !a.person());
            // its place, drifting slowly up and down the stream
            let mut tx = c.home[0] + 2.0 * (c.wander * 0.07).sin();
            let mut tz = c.home[1] + 0.8 * (c.wander * 0.05).cos();
            let mut keen = 0.25;
            if let Some(p) = prey {
                let a = self.b[p];
                let d = (a.x - c.x).hypot(a.z - c.z);
                // one that sees a swimmer of the herd's own (never a person's) comes for it from well off,
                // slowly, its wake opening behind it
                if d < 11.0 {
                    tx = a.x;
                    tz = a.z;
                    keen = 0.4;
                }
                let ready = self.t - self.last_take > 45.0 && self.on[CROCS];
                if d < 1.0 && ready && self.rng.f() < dt * 0.5 {
                    self.take(k, p);
                    continue;
                }
            }
            let c = &mut self.crocs[k];
            let (dx, dz) = (tx - c.x, tz - c.z);
            let d = dx.hypot(dz).max(1e-3);
            let sp = (d * keen).min(0.6);
            c.vx = dx / d * sp;
            c.x += c.vx * dt;
            c.z = (c.z + dz / d * sp * dt).clamp(Z_NEAR + 1.0, Z_FOOT - 1.0);
            if sp > 0.05 {
                // it lies along the stream, turning only a little toward what it's after
                // and turns about only for something well off one way, never for its own small drifting to
                // and fro (it lets the stream take it back), so it never spins on the spot
                let lies = if c.face.cos() < 0.0 { PI } else { 0.0 };
                let along = match dx {
                    d if d < -3.0 => PI,
                    d if d > 3.0 => 0.0,
                    _ => lies,
                };
                let want = along + (wrap(dz.atan2(dx) - along)).clamp(-0.45, 0.45);
                c.face += wrap(want - c.face) * (dt * 1.5).min(1.0);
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
}

impl Croc {
    pub(super) fn at(home: [f64; 2], len: f64, show: f64, wander: f64) -> Croc {
        Croc {
            x: home[0],
            z: home[1],
            home,
            vx: 0.0,
            under: 0.0,
            face: PI,
            len,
            show,
            wander,
            look: 0.0,
            seen: None,
        }
    }
}
