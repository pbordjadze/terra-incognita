//! What lies on the stand for one drawing: the pieces of paper, from the card at the back to the
//! clots in the air, laid in that order (`cut::Stand`). The picture is the period's block diagram: the
//! cones and the salse on the plain, the hill of Lökbatan and its new derricks behind, and the ground
//! cut away in front to show the pipe of mud the gas comes up (a technical animation's whole purpose
//! was to show what a camera can't). The section is drawn not to scale: the real pipe goes down
//! kilometres.

use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::mud::{self, Kind, Mud};
use std::f32::consts::{PI, TAU};

/// Where things fall on the screen, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// Pixels a metre, at the cone.
    pub ppm: f32,
    /// The cone's axis, and the plain's line at its foot.
    pub cx: f32,
    pub base: f32,
    /// Where the ground is cut away (the block's front edge), and the far edge of the plain.
    pub face: f32,
    pub horizon: f32,
}

/// The plain's foreshortening: a metre toward the reader is this much of a metre down the screen.
const FORE: f32 = 0.33;
/// How far the plain runs toward the reader before the block is cut away (m).
const DEPTH: f32 = 3.2;

impl Layout {
    pub fn of(w: f32, h: f32, ppp: f32) -> Layout {
        let s = w.min(h * 0.56);
        let ppm = s / 3.9;
        let base = h * 0.53;
        Layout {
            w,
            h,
            ppp,
            ppm,
            cx: w * 0.5,
            base,
            face: base + DEPTH * FORE * ppm,
            horizon: base - 1.2 * ppm,
        }
    }

    /// A point `x` metres across, `y` up and `z` toward the reader from the cone's foot.
    pub fn px(&self, x: f32, y: f32, z: f32) -> [f32; 2] {
        [
            self.cx + x * self.ppm,
            self.base + z * FORE * self.ppm - y * self.ppm,
        ]
    }

    /// The section's depth (0 the cut's top, 1 its foot) as a screen height.
    pub fn deep(&self, d: f32) -> f32 {
        self.face + d * (self.h - self.face)
    }

    /// The vents' places on screen.
    pub fn vent(&self, m: &Mud, i: usize) -> [f32; 2] {
        let v = &m.vents[i];
        match v.kind {
            Kind::Salse => self.px(v.x, 0.0, POOL_Z),
            Kind::Gryphon => self.px(v.x, v.y, 0.0),
        }
    }
}

/// How far in front of the cone's foot the salse lies (m).
pub const POOL_Z: f32 = 1.75;

/// The tones of the papers on the stand (0 black, 1 white card).
mod tone {
    pub const CARD: f32 = 0.95;
    pub const CLOUD: f32 = 0.96;
    pub const HILL: f32 = 0.78;
    pub const PLAIN: f32 = 0.76;
    pub const CONE: f32 = 0.6;
    pub const MUD_WET: f32 = 0.2;
    pub const MUD_DRY: f32 = 0.7;
    pub const POOL: f32 = 0.34;
    pub const DOME: f32 = 0.5;
    pub const INK: f32 = 0.06;
}

pub struct Shot<'a> {
    pub mud: &'a Mud,
    pub at: Layout,
    /// The drawing's number (a piece swapped for its next cut-out each drawing: the flame).
    pub drawing: i64,
    /// The shake's offset this drawing, in pixels.
    pub jolt: [f32; 2],
}

impl Shot<'_> {
    pub fn lay(&self, st: &mut Stand) {
        let at = &self.at;
        let key = (at.w as u64) << 40 ^ (at.h as u64) << 16 ^ (self.drawing / 36) as u64;
        st.still(key, |st| {
            self.sky(st);
            self.hill(st);
            self.plain(st);
            crate::section::ground(self, st);
        });
        self.cone(st);
        self.flows_on(st, false);
        self.crater(st);
        // the little gryphon stands out in front of the big one's right flank
        self.kid(st);
        self.flows_on(st, true);
        self.vent_mud(st, 1);
        self.spots(st);
        self.pool(st);
        self.section(st);
        self.flame(st);
        self.flying(st);
    }

    fn j(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] + self.jolt[0], p[1] + self.jolt[1]]
    }

    fn sky(&self, st: &mut Stand) {
        let at = &self.at;
        let card = [[0.0, 0.0], [at.w, 0.0], [at.w, at.h], [0.0, at.h]];
        st.flat(&card, [0.0, 0.0], 0.0, Look::plain(tone::CARD, 1.0), 1.0);
        // three clouds cut from white paper, pushed a step along now and then
        let step = (self.drawing / 36) as f32;
        for k in 0..3 {
            let kf = k as f32;
            let x = (0.15 + 0.38 * kf + 0.004 * step * (1.0 + 0.4 * kf)).fract() * (at.w * 1.4)
                - 0.2 * at.w;
            let y = at.horizon * (0.6 - 0.21 * kf);
            let r = at.ppm * (0.7 + 0.2 * kf);
            let mut out = Vec::with_capacity(40);
            for i in 0..36 {
                let a = PI + PI * i as f32 / 35.0;
                let lump = 1.0 + 0.22 * (a * 5.0 + kf * 2.0).sin().abs();
                out.push([x + 1.8 * r * a.cos(), y + 0.7 * r * lump * a.sin()]);
            }
            st.piece(
                &out,
                [x, y],
                0.0,
                Look::inked(tone::CLOUD, Ink::Lines, 0.25, 20.0 + kf),
            );
        }
    }

    /// The hill of Lökbatan behind, and the derricks of its new field (the 1933 film's subject).
    fn hill(&self, st: &mut Stand) {
        let at = &self.at;
        let mut out = vec![[-10.0, at.base]];
        for i in 0..=40 {
            let u = i as f32 / 40.0;
            let x = u * at.w;
            let rise = (1.0 - ((u - 0.33) / 0.42).powi(2)).max(0.0);
            let y = at.horizon - at.ppm * (0.2 + 0.85 * rise + 0.05 * (u * 31.0).sin());
            out.push([x, y]);
        }
        out.push([at.w + 10.0, at.base]);
        st.piece(
            &out,
            [0.0, at.horizon],
            0.0,
            Look::inked(tone::HILL, Ink::Lines, 0.18, 30.0),
        );
        for (k, &(u, tall)) in [
            (0.08, 1.0),
            (0.2, 0.8),
            (0.63, 1.1),
            (0.79, 0.85),
            (0.93, 0.95),
        ]
        .iter()
        .enumerate()
        {
            let x = u * at.w;
            let rise = (1.0 - ((u - 0.33) / 0.42).powi(2)).max(0.0);
            let foot = at.horizon - at.ppm * (0.2 + 0.85 * rise) + 2.0 * at.ppp;
            self.derrick(st, [x, foot], tall * at.ppm * 0.85, k as f32);
        }
    }

    /// A derrick: two legs, its braces and its crown, strips of black paper.
    fn derrick(&self, st: &mut Stand, foot: [f32; 2], tall: f32, k: f32) {
        let half = tall * 0.17;
        let top = [foot[0], foot[1] - tall];
        let lw = (0.9 * self.at.ppp).max(1.5);
        let ink = Look::plain(tone::INK + 0.04, 40.0 + k);
        let leg = |s: f32| [foot[0] + s * half, foot[1]];
        let at_h = |s: f32, u: f32| {
            [
                leg(s)[0] + (top[0] + s * half * 0.18 - leg(s)[0]) * u,
                foot[1] - tall * u,
            ]
        };
        st.piece(&bar(leg(-1.0), at_h(-1.0, 1.0), lw * 1.4), foot, 0.0, ink);
        st.piece(&bar(leg(1.0), at_h(1.0, 1.0), lw * 1.4), foot, 0.0, ink);
        for i in 0..5 {
            let (u0, u1) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
            st.flat(&bar(at_h(-1.0, u0), at_h(1.0, u1), lw), foot, 0.0, ink, 1.0);
            st.flat(&bar(at_h(1.0, u0), at_h(-1.0, u1), lw), foot, 0.0, ink, 1.0);
        }
        let crown = [
            [top[0] - half * 0.35, top[1]],
            [top[0] + half * 0.35, top[1]],
            [top[0] + half * 0.25, top[1] - tall * 0.05],
            [top[0] - half * 0.25, top[1] - tall * 0.05],
        ];
        st.piece(&crown, top, 0.0, ink);
    }

    fn plain(&self, st: &mut Stand) {
        let at = &self.at;
        let p = [
            [-10.0, at.horizon + 0.25 * at.ppm],
            [at.w + 10.0, at.horizon + 0.15 * at.ppm],
            [at.w + 10.0, at.face],
            [-10.0, at.face],
        ];
        st.piece(
            &p,
            [0.0, 0.0],
            0.0,
            Look::inked(tone::PLAIN, Ink::Sand, 0.35, 50.0),
        );
    }

    fn cone_outline(&self, x0: f32, h: f32, b: f32, crater: f32) -> Vec<[f32; 2]> {
        let at = &self.at;
        let mut out = Vec::with_capacity(48);
        let n = 14;
        // up the left flank, a little concave the way spills build it
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let x = -b + (b - crater) * u;
            let y = h * (u + 0.12 * (u * PI).sin() * (1.0 - u)) * 0.98;
            out.push(at.px(x0 + x, y.min(h), 0.0));
        }
        out.push(at.px(x0 - crater * 0.5, h - 0.05, 0.0));
        out.push(at.px(x0 + crater * 0.5, h - 0.05, 0.0));
        for i in 0..=n {
            let u = 1.0 - i as f32 / n as f32;
            let x = b - (b - crater) * u;
            let y = h * (u + 0.12 * (u * PI).sin() * (1.0 - u)) * 0.98;
            out.push(at.px(x0 + x, y.min(h), 0.0));
        }
        out
    }

    fn cone(&self, st: &mut Stand) {
        let at = &self.at;
        let o: Vec<[f32; 2]> = self
            .cone_outline(0.0, mud::CONE_H, mud::CONE_B, mud::CRATER)
            .iter()
            .map(|&p| self.j(p))
            .collect();
        let foot = at.px(0.0, 0.0, 0.0);
        st.piece(
            &o,
            foot,
            0.0,
            Look::inked(tone::CONE, Ink::Lines, 0.35, 60.0),
        );
        // the side away from the lamps, cut from a darker sheet and laid over
        let peak = self.j(at.px(0.0, mud::CONE_H - 0.05, 0.0));
        let mut shade: Vec<[f32; 2]> = o
            .iter()
            .copied()
            .filter(|p| p[0] >= peak[0] + 1.0)
            .collect();
        shade.insert(0, peak);
        shade.push(self.j([peak[0] + 0.25 * at.ppm, foot[1]]));
        st.flat(
            &shade,
            foot,
            0.0,
            Look::inked(tone::CONE - 0.17, Ink::Lines, 0.6, 62.0),
            1.0,
        );
    }

    fn kid(&self, st: &mut Stand) {
        let o: Vec<[f32; 2]> = self
            .cone_outline(mud::KID_X, mud::KID_H, mud::KID_B, 0.12)
            .iter()
            .map(|&p| self.j(p))
            .collect();
        let at = &self.at;
        st.piece(
            &o,
            at.px(mud::KID_X, 0.0, 0.0),
            0.0,
            Look::inked(tone::CONE - 0.08, Ink::Cracks, 0.5, 61.0),
        );
    }

    /// The mud standing in a gryphon's crater, and its dome if one is gathering.
    fn vent_mud(&self, st: &mut Stand, i: usize) {
        let at = &self.at;
        let v = &self.mud.vents[i];
        let c = self.j(at.vent(self.mud, i));
        let r = v.r * at.ppm;
        // the crater's lip, a paler ring of drying mud round the brimming pool
        st.piece(
            &ellipse([c[0], c[1] + 0.02 * at.ppm], [r * 1.22, r * 0.42], 22, 0.2),
            c,
            0.0,
            Look::inked(tone::MUD_DRY - 0.05, Ink::Cracks, 0.4, 75.0 + i as f32),
        );
        st.flat(
            &ellipse(c, [r, r * 0.3], 20, 0.0),
            c,
            0.0,
            Look::inked(tone::MUD_WET, Ink::Wet, 0.6, 70.0 + i as f32),
            1.0,
        );
        let dc = [c[0] + v.spot * at.ppm, c[1]];
        self.dome(st, dc, v.dome * at.ppm, i);
        self.bursts(st, i, c);
    }

    fn crater(&self, st: &mut Stand) {
        self.vent_mud(st, 0);
    }

    /// A dome of mud skin over gathered gas: a half-round cut from glossy grey paper; the drawing
    /// swaps it for the next size up as it grows (replacement pieces, one size every few points).
    fn dome(&self, st: &mut Stand, c: [f32; 2], r: f32, i: usize) {
        let step = 2.5 * self.at.ppp;
        let r = (1.25 * r / step).round() * step;
        if r < 2.0 * self.at.ppp {
            return;
        }
        let mut out = Vec::with_capacity(26);
        for k in 0..=22 {
            let a = PI + PI * k as f32 / 22.0;
            out.push([c[0] + r * a.cos(), c[1] + r * 0.92 * a.sin()]);
        }
        let seed = 80.0 + i as f32 * 7.0 + (r / step).floor();
        st.piece(&out, c, 0.0, Look::inked(tone::DOME, Ink::Wet, 0.8, seed));
        // the wet skin's shine: a crescent of white paper toward the lamps
        let mut shine = Vec::with_capacity(16);
        for k in 0..=7 {
            let a = PI + 0.25 * PI + 0.45 * PI * k as f32 / 7.0;
            shine.push([c[0] + 0.8 * r * a.cos(), c[1] + 0.74 * r * a.sin()]);
        }
        for k in (0..=7).rev() {
            let a = PI + 0.3 * PI + 0.35 * PI * k as f32 / 7.0;
            shine.push([c[0] + 0.62 * r * a.cos(), c[1] + 0.6 * r * a.sin()]);
        }
        st.flat(&shine, c, 0.0, Look::plain(0.93, seed + 0.5), 0.9);
    }

    /// A torn dome: first the skin with holes in it, then its threads falling back, then a splash.
    fn bursts(&self, st: &mut Stand, i: usize, c: [f32; 2]) {
        let at = &self.at;
        for b in self.mud.bursts.iter().filter(|b| b.vent == i) {
            let r = 1.25 * b.r * at.ppm;
            let c = [c[0] + b.spot * at.ppm, c[1]];
            let look = Look::plain(tone::DOME + 0.12, b.seed);
            let phase = (b.age / 0.14) as usize;
            let threads = 7 + (b.r * 30.0) as usize;
            for k in 0..threads.min(18) {
                let a = PI
                    + PI * (k as f32 + 0.5) / threads as f32
                    + 0.2 * (hash(b.seed, k as f32) - 0.5);
                let w = (2.0 + 2.4 * hash(b.seed + 1.0, k as f32)) * at.ppp;
                let (p, q) = match phase {
                    0 => {
                        // the skin still round, torn into strips between its holes
                        let a1 = a + 0.5 * PI / threads as f32;
                        (
                            [c[0] + r * a.cos(), c[1] + r * a.sin()],
                            [c[0] + r * a1.cos(), c[1] + r * a1.sin()],
                        )
                    }
                    1 => {
                        // threads, sagging outward and down
                        let rr = r * (1.0 + 0.4 * b.age);
                        let tip = [
                            c[0] + rr * a.cos() * 1.2,
                            c[1] + rr * a.sin() * 0.6 + 0.5 * r * b.age / 0.28,
                        ];
                        ([c[0] + 0.3 * r * a.cos(), c[1] + 0.2 * r * a.sin()], tip)
                    }
                    _ => {
                        // fallen back: a low splash of beads at the rim
                        let x = c[0] + r * 1.1 * a.cos();
                        (
                            [x, c[1] - 0.15 * r],
                            [x + 0.2 * r * a.cos(), c[1] - 0.05 * r],
                        )
                    }
                };
                st.piece(&bar(p, q, w), c, a, look);
            }
        }
    }

    /// The tongues of mud down the flanks: the little gryphon's (`small`) or the big one's.
    fn flows_on(&self, st: &mut Stand, small: bool) {
        for f in self
            .mud
            .flows
            .iter()
            .filter(|f| (f.seed >= 1000.0) == small)
        {
            if f.len < 0.05 {
                continue;
            }
            let outline = self.tongue(f);
            let wet = f.wet;
            let tone = tone::MUD_DRY + (tone::MUD_WET - tone::MUD_DRY) * wet.powf(0.6);
            let (ink, inked) = if wet > 0.35 {
                (Ink::Wet, 0.4 + 0.5 * wet)
            } else {
                (Ink::Cracks, 0.55 * (1.0 - wet))
            };
            let origin = outline[0];
            st.piece(&outline, origin, 0.0, Look::inked(tone, ink, inked, f.seed));
        }
    }

    /// A tongue's outline: down its flank from the crater's lip, out over the plain, a round snout.
    fn tongue(&self, f: &mud::Flow) -> Vec<[f32; 2]> {
        let at = &self.at;
        let small = f.seed >= 1000.0;
        let (x0, h, b, cr) = if small {
            (mud::KID_X, mud::KID_H, mud::KID_B, 0.12)
        } else {
            (0.0, mud::CONE_H, mud::CONE_B, mud::CRATER)
        };
        let lip = [x0 + f.side * cr * (0.2 + 0.6 * f.at.abs()), h - 0.07];
        // down the cone's face toward the reader, to a foot somewhere across it, then out on the plain
        let foot_x = x0 + f.side * b * (0.12 + 0.62 * f.at.abs());
        let flank = (foot_x - lip[0]).hypot(h) * 1.1;
        let n = 16;
        let mut mids = Vec::with_capacity(n + 1);
        let mut halves = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let s = f.len * i as f32 / n as f32;
            let (x, y, z) = if s < flank {
                let u = s / flank;
                (
                    lip[0] + (foot_x - lip[0]) * u,
                    lip[1] * (1.0 - u),
                    0.25 * u * (b - (foot_x - x0).abs()),
                )
            } else {
                let o = s - flank;
                // out toward the reader, then turned aside along the block's front edge
                let z = 0.25 * (b - (foot_x - x0).abs()) + 0.9 * o;
                let over = (z - (DEPTH - 1.05)).max(0.0);
                (foot_x + f.side * (0.35 * o + over), 0.0, z - over)
            };
            let x = x + 0.14 * (s * 2.3 + f.seed).sin() * s.min(1.0);
            let wob = 0.1 * (s * 3.1 + f.seed).sin();
            let lobe = 1.0 + 0.5 * ((s - f.len + 0.6) / 0.6).clamp(0.0, 1.0);
            let half = f.width * 0.5 * (0.4 + 0.6 * (s / 1.6).min(1.0)) * (1.0 + wob) * lobe;
            mids.push(at.px(x, y, z));
            halves.push(half * at.ppm);
        }
        let mut left = Vec::with_capacity(n + 8);
        let mut right = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let (p, q) = (mids[i.saturating_sub(1)], mids[(i + 1).min(n)]);
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            let l = dx.hypot(dy).max(1e-3);
            let nrm = [-dy / l * halves[i], dx / l * halves[i]];
            left.push([mids[i][0] + nrm[0], mids[i][1] + nrm[1]]);
            right.push([mids[i][0] - nrm[0], mids[i][1] - nrm[1]]);
        }
        // the snout: a half round ahead of the last point
        let (p, q) = (mids[n - 1], mids[n]);
        let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-3);
        let d = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
        let nv = [-d[1], d[0]];
        let r = halves[n];
        for k in 1..6 {
            let a = PI * k as f32 / 6.0;
            let (ca, sa) = (a.cos(), a.sin());
            left.push([
                q[0] + r * (ca * nv[0] + sa * d[0]),
                q[1] + r * (ca * nv[1] + sa * d[1]),
            ]);
        }
        left.extend(right.into_iter().rev());
        left.into_iter().map(|p| self.j(p)).collect()
    }

    /// Where clots landed: flat stains on the sheet below, fading as they dry.
    fn spots(&self, st: &mut Stand) {
        let at = &self.at;
        for d in &self.mud.drops {
            let Some(age) = d.landed else { continue };
            let life = if d.block { 26.0 } else { 14.0 };
            let fade = (1.0 - age / life).clamp(0.0, 1.0);
            let z = if d.front {
                0.3 + hash(d.seed, 2.0) * 0.6
            } else {
                0.0
            };
            let c = self.j(at.px(d.p[0], d.p[1], z));
            let r = d.r * at.ppm * if d.block { 1.0 } else { 1.6 };
            let look = Look::inked(
                tone::MUD_WET + 0.12 * (1.0 - fade),
                Ink::Breccia,
                if d.block { 0.5 } else { 0.0 },
                d.seed,
            );
            if d.block {
                st.piece(&self.block(c, r, d.seed, 0.0), c, 0.0, look);
            } else {
                st.flat(
                    &ellipse(c, [r, r * 0.45], 9, d.seed),
                    c,
                    0.0,
                    look,
                    0.85 * fade,
                );
            }
        }
    }

    fn block(&self, c: [f32; 2], r: f32, seed: f32, turn: f32) -> Vec<[f32; 2]> {
        (0..6)
            .map(|k| {
                let a = turn + TAU * (k as f32 + 0.4 * hash(seed, k as f32)) / 6.0;
                let rr = r * (0.7 + 0.5 * hash(seed + 3.0, k as f32));
                [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
            })
            .collect()
    }

    /// The salse: a pool of thinner mud on the plain, its crust, its rings and its small domes.
    fn pool(&self, st: &mut Stand) {
        let at = &self.at;
        let c = self.j(at.vent(self.mud, 2));
        let r = mud::POOL_R * at.ppm;
        let crust = ellipse(c, [r * 1.22, r * 1.22 * FORE * 1.05], 30, 0.3);
        st.piece(
            &crust,
            c,
            0.0,
            Look::inked(tone::MUD_DRY - 0.06, Ink::Cracks, 0.45, 90.0),
        );
        st.flat(
            &ellipse(c, [r, r * FORE], 30, 0.0),
            c,
            0.0,
            Look::inked(tone::POOL, Ink::Wet, 0.7, 91.0),
            1.0,
        );
        for ring in self.mud.rings.iter().filter(|g| g.age >= 0.0) {
            let fade = (1.0 - ring.age / 1.8).clamp(0.0, 1.0);
            let rc = [c[0] + (ring.x - mud::POOL_X) * at.ppm, c[1]];
            let rr = (ring.r * at.ppm).min(r * 0.98);
            let n = 22;
            for k in 0..n {
                let a0 = TAU * k as f32 / n as f32;
                let a1 = a0 + TAU * 0.72 / n as f32;
                let p = |a: f32| [rc[0] + rr * a.cos(), rc[1] + rr * FORE * a.sin()];
                st.flat(
                    &bar(p(a0), p(a1), 2.2 * at.ppp),
                    rc,
                    0.0,
                    Look::plain(tone::MUD_DRY, 92.0),
                    0.8 * fade,
                );
            }
        }
        let v = &self.mud.vents[2];
        let dc = [c[0] + v.spot * at.ppm, c[1]];
        self.dome(st, dc, v.dome * at.ppm, 2);
        self.bursts(st, 2, c);
    }

    fn flame(&self, st: &mut Stand) {
        crate::fire::flame(self, st);
    }

    fn section(&self, st: &mut Stand) {
        crate::section::lay(self, st);
    }

    /// Clots and blocks in the air.
    fn flying(&self, st: &mut Stand) {
        let at = &self.at;
        for d in self.mud.drops.iter().filter(|d| d.landed.is_none()) {
            let z = if d.front {
                0.3 + hash(d.seed, 2.0) * 0.6
            } else {
                0.0
            };
            let c = at.px(d.p[0], d.p[1], z);
            let r = d.r * at.ppm;
            if d.block {
                let turn = d.seed + self.mud.t * (2.0 + hash(d.seed, 5.0) * 5.0);
                let look = Look::inked(tone::MUD_WET + 0.08, Ink::Breccia, 0.6, d.seed);
                st.piece(&self.block(c, r, d.seed, turn), c, turn, look);
            } else {
                let stretch = 1.0 + 0.05 * d.v[1].abs();
                st.piece(
                    &ellipse(c, [r, r * stretch], 8, d.seed),
                    c,
                    0.0,
                    Look::plain(tone::MUD_WET, d.seed),
                );
            }
        }
    }
}

/// The tones, for the section and the fire to share.
pub use tone::{CONE as CONE_TONE, INK, MUD_DRY, MUD_WET};

#[cfg(test)]
mod cost {
    use super::*;

    /// What laying one drawing costs on the CPU, at rest and at the height of an eruption (`--nocapture`
    /// prints it; it fails only past 8 ms, about half a phone's frame, here in a test build).
    #[test]
    fn laying_a_drawing_is_cheap() {
        let mut m = Mud::new(5);
        let at = Layout::of(1179.0, 2556.0, 3.0);
        let mut st = Stand::new(3.0);
        let time = |m: &Mud, st: &mut Stand| {
            let t0 = std::time::Instant::now();
            for d in 0..20 {
                Shot {
                    mud: m,
                    at,
                    drawing: d,
                    jolt: [0.0; 2],
                }
                .lay(st);
            }
            t0.elapsed().as_secs_f64() * 1000.0 / 20.0
        };
        let rest = time(&m, &mut st);
        m.hold(0, true);
        for _ in 0..(60.0 * (mud::ERUPT_HOLD + 3.0)) as usize {
            m.step(1.0 / 60.0);
        }
        let fire = time(&m, &mut st);
        eprintln!(
            "lay: rest {rest:.2} ms, eruption {fire:.2} ms, {} corners",
            st.verts.len()
        );
        assert!(fire < 8.0);
    }
}
