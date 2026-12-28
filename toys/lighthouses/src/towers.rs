//! The two towers and Tévennec, cut from stone-painted paper; their light, which only adds to what is
//! under it (a halo that swells in fog, Ar-Men's beam sweeping round, La Vieille's sectors on the
//! water); and the horns' blasts, rings of tissue spreading over the sea.

use crate::cut::{ellipse, hash, mix, Kind, Look, Stand};
use crate::scene::Shot;
use crate::sea::{Keep, AR_MEN, AT, LIGHTS, SECTORS, SECTOR_EDGES, SQUASH, TEVENNEC, VIEILLE};

/// Each tower's height (eye-heights) and its width at the foot and the top (plane units).
const TALL: [f32; LIGHTS] = [1.22, 1.12];
const WIDE: [[f32; 2]; LIGHTS] = [[0.085, 0.058], [0.07, 0.064]];

pub const WARM: [f32; 3] = [1.0, 0.9, 0.66];
const RED: [f32; 3] = [1.0, 0.22, 0.16];
const GREEN: [f32; 3] = [0.25, 1.0, 0.5];

impl Shot<'_> {
    /// Where light `i`'s lamp is (px).
    pub fn lantern(&self, i: usize) -> [f32; 2] {
        let a = AT[i];
        self.at.px(a[0], a[1], TALL[i] + 0.06)
    }

    /// The tower's foot and top in pixels, for touches: (centre x, top y, bottom y, half width).
    pub fn tower_box(&self, i: usize) -> [f32; 4] {
        let a = AT[i];
        let foot = self.at.px(a[0], a[1], -0.05);
        let top = self.at.px(a[0], a[1], TALL[i] + 0.18);
        let hw = WIDE[i][0] * self.at.xs * self.at.s(a[1]);
        [foot[0], top[1], foot[1], hw]
    }

    pub fn tower(&self, st: &mut Stand, i: usize) {
        let at = &self.at;
        let p = &self.p;
        let [x, d] = AT[i];
        let s = at.xs * at.s(d);
        let u = at.unit(d);
        let foot = at.px(x, d, 0.02);
        let top_y = at.px(x, d, TALL[i])[1];
        let (wb, wt) = (WIDE[i][0] * s, WIDE[i][1] * s);
        let stone = if i == AR_MEN {
            p.lit(p.at([0.4, 0.4, 0.42], [0.78, 0.76, 0.72]))
        } else {
            p.lit(p.at([0.36, 0.35, 0.34], [0.7, 0.66, 0.6]))
        };
        let body = [
            [foot[0] - wb, foot[1]],
            [foot[0] - wt, top_y],
            [foot[0] + wt, top_y],
            [foot[0] + wb, foot[1]],
        ];
        st.piece(
            &body,
            foot,
            Look::of(Kind::Stone, stone, 1.0, 200.0 + i as f32),
        );
        let dark = p.lit(p.at([0.08, 0.08, 0.09], [0.2, 0.2, 0.22]));
        // the gallery (La Vieille's on corbels, crenellated) and the lantern's dome
        let gw = wt * if i == VIEILLE { 1.45 } else { 1.3 };
        let gh = u * 0.05;
        let gallery = [
            [foot[0] - gw, top_y],
            [foot[0] - gw, top_y - gh],
            [foot[0] + gw, top_y - gh],
            [foot[0] + gw, top_y],
        ];
        st.piece(
            &gallery,
            foot,
            Look::of(Kind::Stone, stone, 1.0, 210.0 + i as f32),
        );
        if i == VIEILLE {
            for k in 0..5 {
                let fx = foot[0] - gw + (k as f32 + 0.25) / 5.0 * 2.0 * gw;
                let tooth = [
                    [fx, top_y - gh],
                    [fx, top_y - gh * 1.6],
                    [fx + gw * 0.2, top_y - gh * 1.6],
                    [fx + gw * 0.2, top_y - gh],
                ];
                st.flat(
                    &tooth,
                    foot,
                    Look::of(Kind::Stone, stone, 1.0, 220.0 + k as f32),
                );
            }
        }
        let lw = wt * 0.8;
        let lb = top_y - gh;
        let lt = lb - u * 0.13;
        let bright = self.w.bright(i);
        let glass = mix(p.lit([0.1, 0.1, 0.12]), WARM, bright.max(0.12));
        let lantern = [
            [foot[0] - lw, lb],
            [foot[0] - lw, lt],
            [foot[0] + lw, lt],
            [foot[0] + lw, lb],
        ];
        st.flat(&lantern, foot, Look::paper(glass, 230.0 + i as f32));
        let dome = ellipse(
            [foot[0], lt],
            [lw * 1.1, u * 0.05],
            14,
            std::f32::consts::PI,
        );
        let dome: Vec<[f32; 2]> = dome.into_iter().filter(|q| q[1] <= lt + 0.5).collect();
        st.piece(&dome, foot, Look::paper(dark, 240.0 + i as f32));
        self.keeper(st, i, foot, top_y, wt, u);
    }

    /// The keeper's window (lit while someone keeps the light), and the slit where the clockwork's
    /// weight hangs: high when wound, sinking as it runs down.
    fn keeper(&self, st: &mut Stand, i: usize, foot: [f32; 2], top_y: f32, wt: f32, u: f32) {
        let l = &self.w.lights[i];
        let p = &self.p;
        let height = foot[1] - top_y;
        let wy = top_y + height * 0.22;
        let (ww, wh) = (wt * 0.32, u * 0.05);
        let kept = l.kept != Keep::Itself || self.view.mine == Some(i);
        let pane = if kept {
            mix([0.95, 0.66, 0.3], [0.9, 0.85, 0.7], p.day)
        } else {
            p.lit([0.07, 0.07, 0.09])
        };
        let win = [
            [foot[0] - ww, wy + wh],
            [foot[0] - ww, wy],
            [foot[0] + ww, wy],
            [foot[0] + ww, wy + wh],
        ];
        st.flat(&win, foot, Look::paper(pane, 250.0 + i as f32));
        if kept {
            let c = [foot[0], wy + wh * 0.5];
            let r = u * 0.09;
            st.fan(
                c,
                &ellipse(c, [r, r], 12, 0.0),
                Look::of(Kind::Glow, [1.0, 0.7, 0.35], 0.35 * (1.0 - p.day), 3.0),
            );
        }
        // the slit, and the weight in it (on a light this phone may wind)
        if self.view.mine != Some(i) && l.kept != Keep::Itself {
            return;
        }
        let (sx, sw) = (foot[0] - wt * 0.45, (wt * 0.09).max(self.at.pt(1.0)));
        let (s0, s1) = (top_y + height * 0.38, top_y + height * 0.92);
        let slit = [[sx - sw, s1], [sx - sw, s0], [sx + sw, s0], [sx + sw, s1]];
        st.flat(&slit, foot, Look::paper(p.lit([0.16, 0.15, 0.17]), 260.0));
        let wy = s1 - (s1 - s0) * l.wound.clamp(0.0, 1.0);
        let low = l.wound < 0.2;
        let lead = if low && (self.drawing / 4) % 2 == 0 {
            [0.95, 0.5, 0.3]
        } else if l.winding {
            [0.98, 0.92, 0.7]
        } else {
            p.lit([0.78, 0.72, 0.6])
        };
        let wh = (s1 - s0) * 0.16;
        let weight = [
            [sx - sw, wy],
            [sx - sw, wy - wh],
            [sx + sw, wy - wh],
            [sx + sw, wy],
        ];
        st.flat(&weight, foot, Look::paper(lead, 261.0));
    }

    pub fn tevennec(&self, st: &mut Stand) {
        let at = &self.at;
        let p = &self.p;
        let [x, d] = TEVENNEC;
        let c = at.px(x, d, 0.0);
        let u = at.unit(d);
        let s = at.xs * at.s(d);
        let rock = p.lit(p.at([0.08, 0.08, 0.1], [0.3, 0.29, 0.28]));
        let pts = [
            [c[0] - s * 0.07, c[1]],
            [c[0] - s * 0.04, c[1] - u * 0.12],
            [c[0] + s * 0.02, c[1] - u * 0.16],
            [c[0] + s * 0.07, c[1]],
        ];
        st.piece(&pts, c, Look::of(Kind::Stone, rock, 1.0, 300.0));
        let wall = p.lit(p.at([0.4, 0.4, 0.42], [0.82, 0.8, 0.76]));
        let b = [c[0], c[1] - u * 0.14];
        let house = [
            [b[0] - s * 0.025, b[1]],
            [b[0] - s * 0.025, b[1] - u * 0.07],
            [b[0] + s * 0.025, b[1] - u * 0.07],
            [b[0] + s * 0.025, b[1]],
        ];
        st.piece(&house, b, Look::paper(wall, 301.0));
        let tw = s * 0.008;
        let tower = [
            [b[0] - tw, b[1] - u * 0.07],
            [b[0] - tw, b[1] - u * 0.13],
            [b[0] + tw, b[1] - u * 0.13],
            [b[0] + tw, b[1] - u * 0.07],
        ];
        st.piece(&tower, b, Look::paper(wall, 302.0));
    }

    /// The lamps' light, over everything: a halo that grows in fog, and Ar-Men's turning beam.
    pub fn lamps(&self, st: &mut Stand) {
        let at = &self.at;
        for i in 0..LIGHTS {
            let b = self.w.bright(i);
            let c = self.lantern(i);
            let [x, d] = AT[i];
            let u = at.unit(d);
            let fog = self.w.fog(x, d - 0.04).min(2.0);
            if i == AR_MEN {
                self.beam(st, c, u, fog);
            }
            if b < 0.01 {
                continue;
            }
            let core = u * 0.06;
            st.fan(
                c,
                &ellipse(c, [core, core], 14, 0.0),
                Look::of(Kind::Glow, [1.0, 0.97, 0.88], 1.2 * b, 1.0),
            );
            let halo = u * (0.45 + 0.6 * fog);
            let a = b * (0.45 + 0.25 * fog);
            st.fan(
                c,
                &ellipse(c, [halo, halo], 22, 0.0),
                Look::of(Kind::Glow, WARM, a, 2.0),
            );
        }
        let tb = self.w.bright(2);
        if tb > 0.01 {
            let [x, d] = TEVENNEC;
            let c = at.px(x, d, 0.32);
            let r = at.unit(d) * 0.12;
            st.fan(
                c,
                &ellipse(c, [r, r], 12, 0.0),
                Look::of(Kind::Glow, WARM, 0.8 * tb, 4.0),
            );
        }
    }

    /// Ar-Men's lens turning: each flash is a beam swinging past the eye, seen as it sweeps through the
    /// haze, broad and short as it points this way, long to either side.
    fn beam(&self, st: &mut Stand, c: [f32; 2], u: f32, fog: f32) {
        let l = &self.w.lights[AR_MEN];
        if l.wound < 0.01 || !self.w.on[crate::sea::CHARACTER] {
            return;
        }
        let night = 1.0 - self.p.day;
        let p = self.w.t.rem_euclid(20.0);
        let near = [0.5f32, 2.8, 5.1]
            .iter()
            .map(|&f| (p - f + 10.0).rem_euclid(20.0) - 10.0)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(9.0);
        if near.abs() > 1.6 {
            return;
        }
        let swing = (near / 1.6).clamp(-1.0, 1.0);
        let side = swing * std::f32::consts::FRAC_PI_2;
        let len = self.at.w * (0.15 + 0.85 * side.sin().abs());
        let dir = [side.sin(), -0.06];
        let tip = [c[0] + dir[0] * len, c[1] + dir[1] * len];
        let half = u * (0.1 + 0.3 * side.cos());
        let rim = [
            [tip[0], tip[1] - half],
            [tip[0] + dir[0] * half * 0.3, tip[1]],
            [tip[0], tip[1] + half],
            [c[0], c[1] + u * 0.02],
            [c[0], c[1] - u * 0.02],
        ];
        let a = (0.75 + 0.5 * fog.min(1.0)) * night * (1.0 - swing.abs()).powf(0.3);
        st.fan(c, &rim, Look::of(Kind::Glow, WARM, a, 5.0));
    }

    /// La Vieille's sectors lying on the water, red to the west, white over the Raz, green to the east
    /// (all white, that rule off), and each lamp's path of light on the sea towards the eye.
    pub fn glows_on_water(&self, st: &mut Stand) {
        let at = &self.at;
        let b = self.w.bright(VIEILLE);
        let [lx, ld] = AT[VIEILLE];
        let apex = at.px(lx, ld, 0.0);
        let near = -0.14;
        let edge_x = |a: f32| lx + a.tan() * (ld - near) * SQUASH;
        let wedge = |st: &mut Stand, a0: f32, a1: f32, rgb: [f32; 3], alpha: f32| {
            let n = 6;
            let rim: Vec<[f32; 2]> = (0..=n)
                .map(|k| at.px(edge_x(a0 + (a1 - a0) * k as f32 / n as f32), near, 0.0))
                .chain(std::iter::once(apex))
                .collect();
            st.fan(apex, &rim, Look::of(Kind::Glow, rgb, alpha, 6.0));
        };
        if b > 0.01 {
            let [e0, e1] = SECTOR_EDGES;
            let a = 0.07 * b;
            if self.w.on[SECTORS] {
                wedge(st, -1.45, e0, RED, a * 1.3);
                wedge(st, e0, e1, WARM, a);
                wedge(st, e1, 1.2, GREEN, a * 1.2);
            } else {
                wedge(st, -1.45, 1.2, WARM, a);
            }
        }
        for i in 0..LIGHTS {
            let b = self.w.bright(i);
            if b < 0.02 {
                continue;
            }
            let [x, d] = AT[i];
            let foot = at.px(x, d, 0.0);
            let w0 = at.unit(d) * 0.03;
            let bottom = at.px(x * 0.8, d - 0.22, 0.0);
            let rim = [
                [foot[0] - w0, foot[1]],
                [bottom[0] - w0 * 3.0, bottom[1]],
                [bottom[0] + w0 * 3.0, bottom[1]],
                [foot[0] + w0, foot[1]],
            ];
            let c = [foot[0], foot[1] + 1.0];
            st.fan(c, &rim, Look::of(Kind::Glow, WARM, 0.2 * b, 7.0 + i as f32));
        }
    }

    /// The horns' blasts: rings of tissue spreading over the water from the tower, fading as they go.
    pub fn rings(&self, st: &mut Stand) {
        let at = &self.at;
        let reach = self.w.reach();
        for r in &self.w.rings {
            let rad = r.radius();
            let far = reach * (0.35 + 0.65 * r.power);
            let fade = (1.0 - rad / far.max(0.01)).clamp(0.0, 1.0);
            if fade <= 0.0 {
                continue;
            }
            let [x, d] = AT[r.light];
            let n = 40;
            let width = 0.025 + 0.02 * r.power;
            let ring = |rr: f32| -> Vec<[f32; 2]> {
                (0..n)
                    .map(|k| {
                        let a = std::f32::consts::TAU * k as f32 / n as f32;
                        at.px(x + rr * a.cos(), d + rr * a.sin() / 1.6, 0.0)
                    })
                    .collect()
            };
            let inner = ring((rad - width).max(0.0));
            let outer = ring(rad + width);
            let tone = self.p.at([0.7, 0.74, 0.82], [0.95, 0.95, 0.95]);
            let a = 0.5 * fade * fade.sqrt() * (0.5 + 0.5 * r.power);
            st.band(
                &inner,
                &outer,
                Look::of(Kind::Tissue, tone, a, 400.0 + hash(r.age, 1.0)),
            );
        }
    }
}
