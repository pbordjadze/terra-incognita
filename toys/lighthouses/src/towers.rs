//! The two towers and Tévennec, cut from stone-painted paper, each with its horn and its keeper on the
//! gallery (`horns.rs`, `keepers.rs`); their light, which only adds to what is under it (a halo that swells
//! in fog, Ar-Men's beam sweeping round); and La Vieille's sectors and the lamps' roads, painted on the
//! water in strokes of gouache.

use crate::cut::{ellipse, hash, mix, Kind, Look, Stand};
use crate::scene::Shot;
use crate::sea::{AR_MEN, AT, LIGHTS, SECTORS, SECTOR_EDGES, SQUASH, TEVENNEC, VIEILLE};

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
        self.clockwork(st, i, foot, top_y, wt, u);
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
        let side = Self::horn_side(i);
        let mouth = [foot[0] + side * (gw + u * 0.05), top_y - gh * 0.5];
        self.horn(st, i, mouth, u);
        let g = crate::keepers::Gallery {
            cx: foot[0],
            walk: top_y - gh,
            lw,
            gw,
            u,
        };
        self.figure(st, i, &g);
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

    /// La Vieille's sectors painted on the water in broken strokes of gouache, red to the west, white over
    /// the Raz, green to the east (all white, that rule off), darkening at each eclipse; and under each lamp
    /// a road of warm strokes towards the eye. Laid afresh every other drawing, as the moon's road is.
    pub fn lit_water(&self, st: &mut Stand) {
        let night = 1.0 - self.p.day;
        if night < 0.05 {
            return;
        }
        let sea = self.p.at([0.05, 0.09, 0.16], [0.4, 0.48, 0.56]);
        let b = self.w.bright(VIEILLE);
        let [e0, e1] = SECTOR_EDGES;
        let all = [(-1.45, 1.2, WARM)];
        let three = [(-1.45, e0, RED), (e0, e1, WARM), (e1, 1.2, GREEN)];
        let sectors: &[(f32, f32, [f32; 3])] = if self.w.on[SECTORS] { &three } else { &all };
        for (si, &(a0, a1, hue)) in sectors.iter().enumerate() {
            let k = if hue == WARM { 0.16 } else { 0.55 };
            let c = mix(sea, hue, (0.12 + k * b) * night);
            self.strokes(st, si as f32, a0, a1, c);
        }
        let beat = (self.drawing / 2) as f32;
        for i in 0..LIGHTS {
            let b = self.w.bright(i);
            if b < 0.05 {
                continue;
            }
            let c = mix(sea, WARM, 0.55 * b * night);
            let [x, d] = AT[i];
            for r in 0..12 {
                let f = (r as f32 + hash(r as f32, beat + i as f32)) / 12.0;
                let dd = d - 0.01 - 0.3 * f;
                let xx = x * (1.0 - 0.2 * f);
                let q = self.at.px(xx, dd, 0.0);
                let u = self.at.unit(dd);
                let spread = u * (0.01 + 0.05 * f);
                let px = q[0] + (hash(r as f32 + 9.0, beat + i as f32) - 0.5) * 2.0 * spread;
                self.dab(
                    st,
                    [px, q[1]],
                    u * (0.05 + 0.06 * f),
                    u,
                    c,
                    160.0 + r as f32,
                );
            }
        }
    }

    /// One sector's strokes, in rows from under the light towards the eye.
    fn strokes(&self, st: &mut Stand, si: f32, a0: f32, a1: f32, c: [f32; 3]) {
        let at = &self.at;
        let [lx, ld] = AT[VIEILLE];
        let beat = (self.drawing / 2) as f32;
        const ROWS: usize = 10;
        for r in 0..ROWS {
            let f = (r as f32 + 0.5) / ROWS as f32;
            let d = ld - 0.03 - (ld - 0.16) * f;
            let edge = |a: f32| at.px(lx + a.tan() * (ld - d) * SQUASH, d, 0.0)[0];
            let (p0, p1) = (edge(a0).max(-at.pt(10.0)), edge(a1).min(at.w + at.pt(10.0)));
            let u = at.unit(d);
            let len = u * 0.1;
            if p1 - p0 < len {
                continue;
            }
            let n = ((p1 - p0) / (len * 6.0)).ceil().min(3.0) as usize;
            let y = at.px(0.0, d, 0.0)[1];
            for k in 0..n {
                let key = si * 131.0 + r as f32 * 7.0 + k as f32;
                if hash(key, beat) > 0.7 {
                    continue;
                }
                let x = p0 + (p1 - p0) * (k as f32 + hash(key, beat + 1.0)) / n as f32;
                let y = y + (hash(key, beat + 2.0) - 0.5) * u * 0.03;
                let l = len * (0.5 + hash(key, beat + 3.0));
                self.dab(st, [x, y], l, u, c, 140.0 + key);
            }
        }
    }

    /// A stroke of the brush across the water: long, thin, thicker in its middle.
    fn dab(&self, st: &mut Stand, q: [f32; 2], len: f32, u: f32, c: [f32; 3], seed: f32) {
        let th = (u * 0.0045).max(self.at.pt(0.8));
        let pts = [
            [q[0] - len, q[1] + th * 0.3],
            [q[0] - len * 0.2, q[1] - th],
            [q[0] + len, q[1]],
            [q[0] + len * 0.1, q[1] + th],
        ];
        st.flat(&pts, q, Look::of(Kind::Gouache, c, 1.0, seed));
    }
}
