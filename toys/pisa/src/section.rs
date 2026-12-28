//! The ground cut open under the tower, and what the player's moves and the ground's rules do to it, all
//! in the paper: the beds pressed down into a dish under the tower's weight, deepest under the low side
//! (drawn three times deeper than they are, to be seen); water squeezed up out of the clay through the
//! century's pause, as the clay firms; the drill's rig going in under a side, the soil it draws coming
//! up and heaped on the lawn, the hollow it leaves under the foundation closing gently; and the lawn
//! heaving and cracking beside the low side as the ground there nears giving way.

use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::game::{Phase, PAUSE_S};
use crate::scenery::{BEDS, SOFT};
use crate::stage::{Shot, COLOURS};
use crate::tower::{Kind, Placed, DRILL_S, SHOW};

const SAND: [f32; 3] = [0.82, 0.58, 0.3];

impl Shot<'_> {
    /// How far a bed `d` metres down is pressed at `x` (metres south of the axis).
    fn sag(&self, x: f32, d: f32) -> f32 {
        let tw = &self.game.tower;
        let r = Kind::Ground.r();
        let amp = 3.0 * (-(d - 5.0) / 20.0).exp().min(1.0);
        let width = 1.3 * r + 0.25 * d;
        let bell = (-(x / width).powi(2)).exp();
        amp * bell * (tw.sink() + x.clamp(-r, r) * (tw.lean * SHOW).sin()).max(0.0)
    }

    /// Each bed below the first pressed down into the one under it.
    pub(crate) fn strata(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        if tw.sink() < 0.02 {
            return;
        }
        let r = Kind::Ground.r();
        let span = 3.6 * r;
        let n = 18;
        let mut q: Vec<[f32; 2]> = Vec::with_capacity(n + 4);
        for k in (1..BEDS.len()).rev() {
            let d = BEDS[k].0;
            let (top, rgb, ink) = BEDS[k - 1];
            let origin = [0.0, at.lawn + top * at.s];
            let look = Look::inked(rgb, ink, 0.0, 0.0, 40.0 + (k - 1) as f32);
            // under the soft south the clayey silt is its own sheet
            let halves: &[(f32, f32, [f32; 3])] = if k == 2 && tw.on[0] {
                &[(-span, -1.0, rgb), (-1.0, span, SOFT)]
            } else {
                &[(-span, span, rgb)]
            };
            for &(x0, x1, paint) in halves {
                q.clear();
                for i in 0..=n {
                    let x = x0 + (x1 - x0) * i as f32 / n as f32;
                    q.push(at.px([x, -d - self.sag(x, d)]));
                }
                q.push(at.px([x1, -d + 1.2]));
                q.push(at.px([x0, -d + 1.2]));
                let look = if paint == SOFT {
                    Look::inked(SOFT, Ink::Clay, 0.0, 0.0, 47.0)
                } else {
                    look
                };
                st.torn_flat(&q, origin, look, [0.0, 1.4 * at.ppp]);
            }
        }
    }

    /// Through the century's pause, the water squeezed out of the clay under the tower's weight rising
    /// through the beds and out at the lawn: the clay firms as it goes.
    pub(crate) fn water(&self, st: &mut Stand) {
        let Phase::Pause { t } = self.game.phase else {
            return;
        };
        let at = self.at;
        let fade = (t / 0.4).min((PAUSE_S - t) / 0.4).clamp(0.0, 1.0);
        let r = Kind::Ground.r();
        for k in 0..22 {
            let kf = k as f32;
            let x = (hash(kf, 1.0) - 0.5) * 5.0 * r;
            let u = (t / 1.6 + hash(kf, 2.0)).fract();
            let y = -21.0 + 21.5 * u - self.sag(x, 21.0 * (1.0 - u)) * (1.0 - u);
            let c = at.px([x + (u * 9.0 + kf).sin() * 0.4, y]);
            let rr = (0.45 + 0.2 * hash(kf, 3.0)) * at.s;
            let drop = [
                [c[0], c[1] - 1.7 * rr],
                [c[0] + 0.8 * rr, c[1] - 0.2 * rr],
                [c[0] + 0.5 * rr, c[1] + 0.7 * rr],
                [c[0] - 0.5 * rr, c[1] + 0.7 * rr],
                [c[0] - 0.8 * rr, c[1] - 0.2 * rr],
            ];
            st.flat(
                &drop,
                c,
                0.0,
                Look::plain([0.78, 0.92, 1.0], 60.0 + kf),
                fade * (0.95 - 0.5 * u),
            );
        }
    }

    /// The hollow a drill leaves under the foundation's side, closing gently.
    pub(crate) fn hollows(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let h = tw.hollow[i];
            if h < 0.02 || tw.fall.is_some() {
                continue;
            }
            let c = self.foundation().at(side * 0.75, -3.0 / 11.0 - 0.1);
            let rr = [3.8 * h.sqrt() * at.s, 1.9 * h * at.s];
            let c = at.px(c);
            st.flat(
                &ellipse(c, rr, 16, 0.0),
                c,
                0.0,
                Look::inked([0.2, 0.12, 0.09], Ink::Sand, 0.0, 0.0, 70.0 + i as f32),
                1.0,
            );
        }
    }

    /// The foundation as it stands: under the ground storey, turning with the ground.
    pub(crate) fn foundation(&self) -> Placed {
        let tw = &self.game.tower;
        Placed {
            foot: [0.0, -tw.sink()],
            angle: tw.lean * SHOW,
            kind: Kind::Ground,
        }
    }

    /// Beside the low side, the lawn heaving up and cracking as the ground under it nears giving way
    /// (the soil squeezed out sideways from under a footing pressed too hard).
    pub(crate) fn heave(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        if tw.storeys.is_empty() || tw.lean.abs() < 0.004 {
            return;
        }
        let side = tw.lean.signum();
        let d = tw.danger();
        let h = 3.2 * d * d;
        if h < 0.08 {
            return;
        }
        let r = Kind::Ground.r();
        let n = 14;
        let mut q: Vec<[f32; 2]> = Vec::with_capacity(n + 3);
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let x = side * (r + 0.5 + 12.0 * u);
            let y = h * (std::f32::consts::PI * u).sin().powf(1.5) * (1.0 - 0.4 * u);
            q.push(at.px([x, y]));
        }
        q.push(at.px([side * (r + 12.5), -1.0]));
        q.push(at.px([side * (r + 0.5), -1.0]));
        st.piece(
            &q,
            [0.0, at.lawn],
            0.0,
            Look::inked([0.3, 0.62, 0.28], Ink::Grass, 0.0, 0.0, 43.0),
        );
        if d > 0.35 {
            let len = (d - 0.35) * 9.0;
            for k in 0..3 {
                let kf = k as f32;
                let a = at.px([side * (r + 1.0 + 1.5 * kf), -0.5]);
                let b = at.px([
                    side * (r + 1.0 + 1.5 * kf + len * 0.4),
                    -0.5 - len * (0.7 - 0.15 * kf),
                ]);
                st.flat(
                    &bar(a, b, 0.35 * at.s),
                    a,
                    0.0,
                    Look::plain([0.12, 0.08, 0.06], 75.0 + kf),
                    0.9,
                );
            }
        }
    }

    /// The drills under each side: the rig standing where one went in, the auger boring in under the
    /// foundation while it works, its man at the crank, the soil coming up and heaped on the lawn.
    pub(crate) fn drills(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        let r = Kind::Ground.r();
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let heap = (tw.drawn[i] as f32).min(12.0);
            if heap <= 0.0 {
                continue;
            }
            let mouth = [side * (r + 6.5), 0.0];
            let pile = [side * (r + 13.0), 0.0];
            let c = at.px(pile);
            let rr = [(2.6 + 0.8 * heap) * at.s, (1.0 + 0.32 * heap) * at.s];
            let mound: Vec<[f32; 2]> = ellipse(c, rr, 18, std::f32::consts::PI)
                .into_iter()
                .filter(|q| q[1] <= c[1] + 0.5)
                .collect();
            st.torn(
                &mound,
                c,
                0.0,
                Look::inked(SAND, Ink::Sand, 0.0, 0.0, 80.0 + i as f32),
                [0.0, -1.4 * at.ppp],
            );
            let d = tw.drills[i];
            let p = if d.left > 0.0 {
                1.0 - d.left / DRILL_S
            } else {
                1.0
            };
            let go = (p / 0.3).min(1.0) - ((p - 0.8).max(0.0) / 0.2);
            let tip = self.foundation().at(side * 0.75, -3.0 / 11.0 - 0.1);
            let dir = [tip[0] - mouth[0], tip[1] - mouth[1]];
            let len = dir[0].hypot(dir[1]).max(1e-3);
            let u = [dir[0] / len, dir[1] / len];
            let top = [mouth[0] - u[0] * 4.0, mouth[1] - u[1] * 4.0];
            self.rig(st, at.px(mouth), at.px(top), side, i);
            if d.left <= 0.0 {
                continue;
            }
            let end = [mouth[0] + dir[0] * go, mouth[1] + dir[1] * go];
            let (a, b) = (at.px(top), at.px(end));
            // the auger's flight: bands slanted across it, run along as it turns
            let sd = [b[0] - a[0], b[1] - a[1]];
            let sl = sd[0].hypot(sd[1]).max(1e-3);
            let turn = (-sd[0] / sl).atan2(sd[1] / sl) + 0.45;
            let pitch = 0.9 * at.s;
            let run = (self.t * 5.0 * pitch).rem_euclid(pitch);
            let origin = [a[0] + sd[0] / sl * run, a[1] + sd[1] / sl * run];
            st.piece(
                &bar(a, b, 1.9 * at.s),
                origin,
                turn,
                Look::inked([0.4, 0.38, 0.42], Ink::Bands, pitch / at.ppp, 0.0, 84.0),
            );
            self.crumbs(st, at.px(mouth), c, i);
        }
    }

    /// The rig over a bore: a tripod of poles, and while it works, its man at the crank in this round's
    /// colour.
    fn rig(&self, st: &mut Stand, mouth: [f32; 2], top: [f32; 2], side: f32, i: usize) {
        let at = self.at;
        let wood = Look::inked([0.55, 0.34, 0.16], Ink::Grain, 0.0, 0.0, 85.0 + i as f32);
        let apex = [top[0], top[1] - 3.0 * at.s];
        for k in [-1.0f32, 1.0] {
            let foot = [mouth[0] + k * 2.6 * at.s, mouth[1]];
            st.piece(&bar(foot, apex, 0.45 * at.s), apex, 0.0, wood);
        }
        st.flat(
            &bar(apex, top, 0.15 * at.s),
            apex,
            0.0,
            Look::plain([0.3, 0.2, 0.12], 87.0),
            1.0,
        );
        let working = self.game.tower.drills[i].left > 0.0;
        let a = if working { self.t * 8.0 } else { 0.0 };
        let handle = [
            top[0] + a.cos() * 1.3 * at.s,
            top[1] + a.sin() * 0.55 * at.s,
        ];
        st.piece(&bar(top, handle, 0.4 * at.s), top, 0.0, wood);
        // the man at the crank, a step out from the bore
        let p = at.ppp * 1.15;
        let (x, y) = (mouth[0] + side * 3.6 * at.s, at.lawn + 4.0 * p);
        let colour = COLOURS[self.game.colour as usize % 4];
        let body = [
            [x - 5.0 * p, y],
            [x - 3.0 * p, y - 16.0 * p],
            [x + 3.0 * p, y - 16.0 * p],
            [x + 5.0 * p, y],
        ];
        st.piece(
            &body,
            body[0],
            0.0,
            Look::inked(colour, Ink::Dots, 2.6, 0.0, 88.0),
        );
        let head = [x, y - 20.0 * p];
        st.piece(
            &ellipse(head, [3.4 * p, 3.8 * p], 10, 0.0),
            head,
            0.0,
            Look::plain([0.95, 0.76, 0.62], 89.0),
        );
        let hat = [
            [x - 5.0 * p, y - 22.0 * p],
            [x + 5.0 * p, y - 22.0 * p],
            [x, y - 28.0 * p],
        ];
        st.piece(&hat, head, 0.0, Look::plain([0.14, 0.1, 0.2], 90.5));
        let sh = [x - side * 2.0 * p, y - 13.0 * p];
        let reach = if working {
            handle
        } else {
            [sh[0] - side * 3.0 * p, sh[1] + 9.0 * p]
        };
        st.piece(&bar(sh, reach, 2.2 * p), sh, 0.0, Look::plain(colour, 91.0));
    }

    /// The soil the auger brings up, thrown by the shovelful onto the heap.
    fn crumbs(&self, st: &mut Stand, from: [f32; 2], to: [f32; 2], i: usize) {
        let at = self.at;
        for k in 0..7 {
            let kf = k as f32;
            let u = (self.t * 1.4 + kf / 7.0).fract();
            let x = from[0] + (to[0] - from[0]) * u;
            let y = from[1] + (to[1] - from[1]) * u - 4.0 * at.s * 4.0 * u * (1.0 - u);
            let rr = (0.4 + 0.25 * hash(kf, 8.0)) * at.s;
            let q: Vec<[f32; 2]> = (0..5)
                .map(|j| {
                    let a = std::f32::consts::TAU * j as f32 / 5.0 + kf;
                    let rj = rr * (0.7 + 0.5 * hash(kf, j as f32));
                    [x + rj * a.cos(), y + rj * a.sin()]
                })
                .collect();
            st.piece(
                &q,
                [x, y],
                0.0,
                Look::inked(SAND, Ink::Sand, 0.0, 0.0, 92.0 + kf + 8.0 * i as f32),
            );
        }
    }
}
