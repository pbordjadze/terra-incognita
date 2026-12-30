//! The reader's push as the bank shows it, and a phone that follows the keeper's herd.
//!
//! Pushing on at the lip (`surge`): the animals just behind the reader's press after it (`plain`), the dust
//! goes up (lib.rs), and the crocodile nearest the lane turns its head toward it (`crocs_look`).
//!
//! Following (`follow`, set by `world.rs` while a keeper is heard): each of the keeper's animals, as its
//! world says, is put to this phone's animal of the same number (`apply`): the same state, and where it is
//! eased in over a moment (`nudge`), or put there at once when it is far off. So two phones show one herd.

use super::*;

/// How long the keeper's correction takes to ease in (s), and past how far an animal is put there at once.
const EASE: f64 = 0.45;
const SNAP: f64 = 9.0;

impl Herd {
    /// The reader's animal, if it is pushing on at the lip, and the surge eased toward it.
    pub(super) fn pushing_at(&mut self, dt: f64) -> Option<[f64; 2]> {
        let me = self.me().map(|i| self.b[i]);
        let on = me.filter(|a| a.hold && a.state == State::Plain && a.z < Z_LIP + 6.0);
        let (want, k) = if on.is_some() { (1.0, 0.5) } else { (0.0, 1.2) };
        self.surge += (want - self.surge) * (dt / k).min(1.0);
        if self.surge < 0.02 {
            return None;
        }
        me.filter(|a| a.state == State::Plain).map(|a| [a.x, a.z])
    }

    /// The keeper's corrections, eased in.
    pub(super) fn nudged(&mut self, dt: f64) {
        let k = (dt / EASE).min(1.0);
        for a in &mut self.b {
            if a.nudge == [0.0; 2] {
                continue;
            }
            if matches!(a.state, State::Down | State::Under | State::Gone) {
                a.nudge = [0.0; 2];
                continue;
            }
            let (dx, dz) = (a.nudge[0] * k, a.nudge[1] * k);
            a.x += dx;
            a.z += dz;
            a.nudge[0] -= dx;
            a.nudge[1] -= dz;
            if a.state == State::Plain {
                a.z = a.z.max(lip_for(a));
                a.y = far_ground(a.x, a.z);
            }
            if a.nudge[0].abs() + a.nudge[1].abs() < 1e-3 {
                a.nudge = [0.0; 2];
            }
        }
    }

    /// One of the keeper's animals, as its world says: its state and where it is. Never the reader's own.
    pub fn apply(&mut self, i: usize, s: State, x: f64, z: f64) {
        let Some(a) = self.b.get(i).copied() else {
            return;
        };
        if a.who == Who::Me || a.state == State::Under {
            return;
        }
        let order = |s: State| s as u8;
        match (a.state, s) {
            (l, k) if l == k => {}
            // it went down the bank there: here too, from where it stands
            (State::Plain, State::Down | State::Swim) => {
                self.b[i].x = x;
                self.go_down(i);
                return;
            }
            // still on its way down here: it lands, then is eased
            (State::Down, _) => return,
            (_, State::Under) => {
                self.b[i].enter(State::Under);
                self.events.push(Event::Take { x: a.x, z: a.z });
                return;
            }
            (_, State::Gone) => {
                self.b[i].enter(State::Gone);
                return;
            }
            // further on there (it climbed out, walked off), or come round again at the back: as it is there
            (l, k) if order(k) > order(l) || k == State::Plain || l == State::Gone => {
                let b = &mut self.b[i];
                b.enter(k);
                b.x = x;
                b.z = z;
                b.nudge = [0.0; 2];
                b.y = match k {
                    State::Plain => far_ground(x, z),
                    State::Climb | State::Away => H_NEAR,
                    _ => 0.0,
                };
                if k == State::Plain {
                    b.vz = -1.0;
                    b.vx = 0.0;
                }
                return;
            }
            _ => return,
        }
        let b = &mut self.b[i];
        let (dx, dz) = (x - b.x, z - b.z);
        if dx.hypot(dz) > SNAP {
            b.x = x;
            b.z = z;
            b.nudge = [0.0; 2];
        } else {
            b.nudge = [dx, dz];
        }
    }

    /// The crocodiles as the keeper's world last said, eased toward; under while it says so.
    pub(super) fn crocs_follow(&mut self, dt: f64) {
        let k = (dt / 0.8).min(1.0);
        for c in &mut self.crocs {
            c.wander += dt;
            let Some([x, z, face]) = c.seen else {
                continue;
            };
            if c.under > 0.0 {
                c.x = x;
                c.z = z;
                c.face = face;
                continue;
            }
            let px = c.x;
            c.x += (x - c.x) * k;
            c.z += (z - c.z) * k;
            c.vx = (c.x - px) / dt.max(1e-3);
            c.face += wrap(face - c.face) * k;
        }
    }

    /// The crocodile nearest the lane turns its head toward the reader pushing on at the lip, and back.
    pub(super) fn crocs_look(&mut self, dt: f64) {
        let lane = [GULLY, Z_FOOT];
        let near = (0..self.crocs.len())
            .filter(|&k| self.crocs[k].under <= 0.0)
            .min_by(|&a, &b| {
                let d = |c: &Croc| (c.x - lane[0]).hypot(c.z - lane[1]);
                d(&self.crocs[a]).total_cmp(&d(&self.crocs[b]))
            });
        for (k, c) in self.crocs.iter_mut().enumerate() {
            let want = if Some(k) == near { self.surge } else { 0.0 };
            let rate = if want > c.look { 1.4 } else { 0.4 };
            c.look += (want - c.look) * (dt * rate).min(1.0);
        }
    }
}

impl Herd {
    /// Someone of a lower seat has the reader's animal: the reader takes the nearest free gnu on the bank
    /// instead (not `avoid`, nor any in `taken`), finger and all, its light fading in.
    pub fn move_me(&mut self, taken: &[usize], avoid: usize) {
        let Some(me) = self.me() else {
            return;
        };
        let (x, z, hold) = (self.b[me].x, self.b[me].z, self.b[me].hold);
        let pick = (0..self.b.len())
            .filter(|&j| j != avoid && !taken.contains(&j))
            .filter(|&j| {
                let a = &self.b[j];
                a.who == Who::Wild && a.kind == Kind::Gnu && a.state == State::Plain
            })
            .min_by(|&a, &b| {
                let d = |j: usize| (self.b[j].x - x).hypot(self.b[j].z - z);
                d(a).total_cmp(&d(b))
            });
        if let Some(n) = pick {
            self.b[me].who = Who::Wild;
            self.b[me].hold = false;
            self.b[n].who = Who::Me;
            self.b[n].hold = hold;
            self.b[n].rim = 0.0;
            self.b[n].nerve = self.b[me].nerve.min(0.5);
        }
    }

    /// No keeper heard any more: this phone's herd leads its own again (a crocodile the keeper had under
    /// comes up in a few seconds).
    pub fn lead(&mut self) {
        for c in &mut self.crocs {
            c.seen = None;
            c.under = c.under.min(6.0);
        }
    }
}

impl Croc {
    /// Which way its head points: its body's way, turned toward the lane as far as it looks.
    pub fn head_face(&self) -> f64 {
        let to = (Z_FOOT - self.z).atan2(GULLY - self.x);
        let turn = wrap(to - self.face).clamp(-0.9, 0.9);
        self.face + turn * self.look
    }
}

/// Where a beast on the far bank heads: on toward the lip, and along it to the gully while the herd is
/// going; the ones just behind the reader's, pushed on, press after it (and gather their nerve). (x, z).
pub(super) fn heading(
    a: &mut Beast,
    crossing: bool,
    near: f64,
    (pushing, behind): (Option<[f64; 2]>, f64),
    r1: f64,
    dt: f64,
) -> (f64, f64) {
    // where it heads: on toward the lip, and along it to the gully while the herd is going
    let toward = if a.hold || crossing {
        1.6
    } else {
        0.45 * a.bold
    } + 1.6 * behind;
    // the reader's, pushed on, edges right to the lip
    let lip = lip_for(a);
    let mut want_z = -(a.z - (lip + 0.05)).clamp(0.0, 1.0) * toward;
    if a.z > Z_LIP + 10.0 {
        want_z = -1.3;
    }
    if a.nerve < 0.0 {
        // shied back: it steps away from the edge a while
        want_z = 0.6;
    }
    let funnel = if crossing || a.hold { 0.9 } else { 0.0 };
    let mut want_x = (GULLY - a.x).clamp(-1.0, 1.0) * funnel * near.max(0.25) + 0.25 * r1;
    if let (Some(p), true) = (pushing, behind > 0.0) {
        want_x += (p[0] - a.x).clamp(-1.0, 1.0) * 0.7 * behind;
        a.nerve += dt * 0.12 * behind;
    }
    if a.x.abs() > REACH {
        want_x = -a.x.signum() * 0.5;
    }
    (want_x, want_z)
}

/// How far a beast is just behind the reader's pushing animal at `p` (1 close behind, 0 out of reach).
pub(super) fn behind_of(a: &Beast, p: [f64; 2]) -> f64 {
    if a.who != Who::Wild {
        return 0.0;
    }
    let (dx, dz) = ((a.x - p[0]).abs(), a.z - p[1]);
    if !(-0.3..9.0).contains(&dz) || dx > 5.5 {
        return 0.0;
    }
    (1.0 - dz.max(0.0) / 9.0) * (1.0 - dx / 5.5)
}

/// How near the lip a beast on the far bank may stand: the reader's, pushed on, right at its edge.
pub fn lip_for(a: &Beast) -> f64 {
    if a.who == Who::Me && a.hold {
        Z_LIP + 0.02
    } else {
        Z_LIP + 0.3
    }
}
