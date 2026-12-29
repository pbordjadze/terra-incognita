//! In the water and out of it: the swim across the current, the climb up the worn ramp, the walk away
//! over the near bank, and the shoving apart that keeps them from standing in each other.

use super::*;

impl Herd {
    pub(super) fn swim(&mut self, i: usize, dt: f64) {
        let flow = if self.on[FLOW] {
            current(self.b[i].z)
        } else {
            0.0
        };
        let a = &mut self.b[i];
        let pace = match a.who {
            Who::Wild => 1.0 + 0.3 * a.bold,
            _ if a.hold => 1.6,
            // let go, a person's animal swims on easily and the current takes it further down
            _ => 0.75,
        };
        // aim upstream of the ramp, so the current carries it on to it; each a line of its own across, so
        // the swimmers spread out over the stream with water between them rather than one wedge
        let lane = ((a.seed >> 4) % 9) as f64 - 4.0;
        let spread = (a.z - Z_NEAR).clamp(0.0, 12.0) / 12.0;
        let aim = RAMP - 2.5 - 3.5 * flow + lane * 1.1 * spread;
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

    pub(super) fn climb(&mut self, i: usize, dt: f64) {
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

    pub(super) fn away(&mut self, i: usize, dt: f64) {
        let r = self.rng.s();
        let a = &mut self.b[i];
        // it runs a few seconds clear of the river, then walks on, grazing
        let run = (1.0 - a.t / 4.0).clamp(0.0, 1.0);
        let pace = 0.45 + 2.6 * run;
        // off up the bank and away along it, to one side or the other
        let side =
            if a.seed.is_multiple_of(2) { 1.0 } else { -1.0 } * (0.7 + 0.05 * (a.seed % 7) as f64);
        let (wx, wz) = (side * pace + 0.3 * r, -0.45 * pace);
        a.vx += (wx - a.vx) * (dt * 1.5).min(1.0);
        a.vz += (wz - a.vz) * (dt * 1.5).min(1.0);
        a.x += a.vx * dt;
        a.z += a.vz * dt;
        a.y = H_NEAR;
        let g = if run <= 0.0 && (a.seed >> 3).is_multiple_of(3) {
            1.0
        } else {
            0.0
        };
        a.head += (g - a.head) * (dt * 0.6).min(1.0);
        if a.z < 9.5 || a.x.abs() > 0.32 * a.z + 1.5 {
            a.enter(State::Gone);
        }
    }

    /// Bodies don't overlap: a soft push apart between neighbours on the bank and in the water.
    pub(super) fn separate(&mut self, dt: f64) {
        for c in 0..self.grid.len() {
            for k in 0..self.grid[c].len() {
                let i = self.grid[c][k] as usize;
                let (x, z) = (self.b[i].x, self.b[i].z);
                let mut push = [0.0, 0.0];
                // swimmers keep further apart than the crush on the bank: water shows between them
                let reach = if self.b[i].state == State::Swim {
                    2.3
                } else {
                    1.5
                };
                self.around(x, z, reach, |j, o| {
                    if j != i && o.state == self.b[i].state {
                        let (dx, dz) = (x - o.x, (z - o.z) * 1.6);
                        let d = dx.hypot(dz).max(0.05);
                        let k = ((reach - d) / d).max(0.0);
                        push[0] += dx * k;
                        push[1] += dz * k * 0.6;
                    }
                });
                let a = &mut self.b[i];
                a.x += push[0] * dt * 0.9;
                let lip = if a.state == State::Plain {
                    lip_for(a)
                } else {
                    Z_NEAR + 0.2
                };
                a.z = (a.z + push[1] * dt * 0.9).max(lip);
            }
        }
    }
}
