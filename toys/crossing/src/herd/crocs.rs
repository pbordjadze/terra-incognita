//! The crocodiles: they lie downstream of the lane, close on the nearest swimmer, and now and then one takes
//! an animal that isn't a person's. It goes under and is gone; the bank may shy back from the edge.

use super::{wrap, Croc, Event, Herd, State, CROCS, Z_FOOT, Z_LIP, Z_NEAR};
use std::f64::consts::PI;

impl Herd {
    pub(super) fn crocs_run(&mut self, dt: f64) {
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
                // it lies along the stream, turning only a little toward what it's after
                let along = if dx < 0.0 { std::f64::consts::PI } else { 0.0 };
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
    pub(super) fn at(home: [f64; 2]) -> Croc {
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
