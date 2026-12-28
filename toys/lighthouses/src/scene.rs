//! What lies on the stand for one drawing, back to front: the painted sky and sea (a backdrop in gouache,
//! as Laguionie painted his landscapes), then the cut pieces by their distance (the island, the Chaussée's
//! rocks and their surf, the towers, the Pointe du Raz, the ships) with the fog's tissue between them,
//! then the lamps' light, the horns' rings, and the night's tally.
//!
//! The sea is seen from a low boat south of the Raz: a place on the plane (`sea.rs`) is drawn in
//! perspective, nearer is lower and larger, and a tower taller than the eye stands over the horizon.

use crate::cut::{ellipse, hash, mix, Kind, Look, Stand};
use crate::sea::{World, AT, LIGHTS, NIGHT, ROCKS, TEVENNEC, TIDE};

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    /// Pixels a point.
    pub ppp: f32,
    /// The horizon's height, and where the plane's near edge (d = 0) is drawn (px).
    pub hy: f32,
    pub base: f32,
    /// Pixels a plane unit across, at the near edge.
    pub xs: f32,
}

/// How quickly things shrink into the distance.
const DEPTH: f32 = 5.0;

impl Layout {
    pub fn of(w: f32, h: f32, ppp: f32) -> Layout {
        let hy = h * 0.41;
        Layout {
            w,
            h,
            ppp,
            hy,
            base: h * 1.16,
            xs: 1.8 * w.min(0.62 * h),
        }
    }

    /// The scale at distance `d` (1 at the near edge).
    pub fn s(&self, d: f32) -> f32 {
        1.0 / (1.0 + DEPTH * d.max(-0.15))
    }

    /// A place on the plane, `up` eye-heights above the sea, in pixels.
    pub fn px(&self, x: f32, d: f32, up: f32) -> [f32; 2] {
        let s = self.s(d);
        let ex = self.base - self.hy;
        [
            self.w * 0.5 + x * self.xs * s,
            self.hy + ex * s * (1.0 - up),
        ]
    }

    /// Pixels an eye-height at distance `d`.
    pub fn unit(&self, d: f32) -> f32 {
        (self.base - self.hy) * self.s(d)
    }

    /// Points to pixels.
    pub fn pt(&self, v: f32) -> f32 {
        v * self.ppp
    }

    /// The plane place under a point on the screen (px), on the sea.
    pub fn unproject(&self, p: [f32; 2]) -> [f32; 2] {
        let ex = self.base - self.hy;
        let s = ((p[1] - self.hy) / ex).max(0.02);
        let d = (1.0 / s - 1.0) / DEPTH;
        [(p[0] - self.w * 0.5) / (self.xs * s), d]
    }
}

/// The palette: the night's, warming to the dawn's.
pub struct Paints {
    pub day: f32,
    /// How lit the cut pieces are (low at night).
    pub lum: f32,
}

impl Paints {
    pub fn of(w: &World) -> Paints {
        let day = w.day();
        Paints {
            day,
            lum: 0.5 + 0.5 * day,
        }
    }
    pub fn lit(&self, c: [f32; 3]) -> [f32; 3] {
        [c[0] * self.lum, c[1] * self.lum, c[2] * self.lum]
    }
    pub fn at(&self, night: [f32; 3], dawn: [f32; 3]) -> [f32; 3] {
        mix(night, dawn, self.day)
    }
}

/// Who keeps which light, as this phone sees it.
#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    /// The light this phone keeps, if it keeps one alone (with friends, its seat's).
    pub mine: Option<usize>,
    /// Reduce Motion: the swell and the clouds stand still.
    pub steady: bool,
}

pub struct Shot<'a> {
    pub w: &'a World,
    pub at: Layout,
    pub drawing: i64,
    pub view: View,
    pub p: Paints,
}

/// Something laid by its distance.
#[derive(Clone, Copy)]
enum Item {
    Island,
    Point,
    Tevennec,
    Rock(usize),
    Light(usize),
    Ship(usize),
    Bank(usize),
}

impl<'a> Shot<'a> {
    pub fn new(w: &'a World, at: Layout, drawing: i64, view: View) -> Shot<'a> {
        Shot {
            w,
            at,
            drawing,
            view,
            p: Paints::of(w),
        }
    }

    /// The time the pieces were placed for (the swell and the clouds move with it).
    pub fn clock(&self) -> f32 {
        if self.view.steady {
            0.0
        } else {
            self.drawing as f32 / crate::camera::HZ as f32
        }
    }

    pub fn lay(&self, st: &mut Stand) {
        st.clear();
        self.sky(st);
        self.sea(st);
        self.moon_road(st);
        self.glows_on_water(st);
        self.race(st);
        let mut items: Vec<(f32, Item)> = Vec::with_capacity(48);
        items.push((0.64, Item::Island));
        items.push((0.47, Item::Point));
        items.push((TEVENNEC[1], Item::Tevennec));
        for (i, r) in ROCKS.iter().enumerate().take(9) {
            items.push((r[1], Item::Rock(i)));
        }
        for i in 0..LIGHTS {
            items.push((AT[i][1] - 0.005, Item::Light(i)));
        }
        for (i, s) in self.w.ships.iter().enumerate() {
            items.push((s.d, Item::Ship(i)));
        }
        for (i, b) in self.w.banks.iter().enumerate() {
            items.push((b.d - b.rd * 0.3, Item::Bank(i)));
        }
        items.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, it) in items {
            match it {
                Item::Island => self.island(st),
                Item::Point => self.point(st),
                Item::Tevennec => self.tevennec(st),
                Item::Rock(i) => self.rock(st, i),
                Item::Light(i) => self.tower(st, i),
                Item::Ship(i) => self.ship(st, i),
                Item::Bank(i) => self.bank(st, i),
            }
        }
        self.lamps(st);
        self.rings(st);
        self.tally(st);
    }

    fn sky(&self, st: &mut Stand) {
        let at = &self.at;
        let p = &self.p;
        let top = p.at([0.035, 0.05, 0.13], [0.5, 0.6, 0.78]);
        let low = p.at([0.12, 0.16, 0.29], [0.96, 0.8, 0.68]);
        let q = [
            [0.0, 0.0],
            [at.w, 0.0],
            [at.w, at.hy + 2.0],
            [0.0, at.hy + 2.0],
        ];
        st.wash(q, [top, top, low, low], Look::of(Kind::Sky, top, 1.0, 1.0));
        // stars: pricks in the backdrop, lit from behind, fading at dawn
        let night = 1.0 - p.day;
        if night > 0.02 {
            for k in 0..46 {
                let kf = k as f32;
                let x = hash(kf, 1.0) * at.w;
                let y = hash(kf, 2.0).powf(1.4) * at.hy * 0.85;
                let r = at.pt(0.9 + 1.6 * hash(kf, 3.0));
                let tw = 0.7 + 0.3 * (self.clock() * (1.0 + hash(kf, 4.0)) + kf).sin();
                let g = Look::of(Kind::Glow, [0.9, 0.92, 1.0], 0.55 * night * tw, kf);
                st.fan([x, y], &ellipse([x, y], [r, r], 8, 0.0), g);
            }
        }
        // the moon, a crescent of cut paper
        let m = [at.w * 0.78, at.hy * 0.22];
        let r = at.pt(15.0);
        let moon = mix([0.92, 0.88, 0.7], [0.98, 0.96, 0.9], p.day);
        st.fan(
            m,
            &ellipse(m, [r * 3.0, r * 3.0], 20, 0.0),
            Look::of(Kind::Glow, [0.5, 0.55, 0.7], 0.25 * night, 2.0),
        );
        // a crescent cut in one piece: the outer edge a half circle, the inner a half ellipse
        let mut cres = Vec::with_capacity(34);
        for k in 0..=16 {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / 16.0;
            cres.push([m[0] + r * a.cos(), m[1] + r * a.sin()]);
        }
        for k in 1..16 {
            let a = std::f32::consts::FRAC_PI_2 - std::f32::consts::PI * k as f32 / 16.0;
            cres.push([m[0] + r * 0.35 * a.cos(), m[1] + r * a.sin()]);
        }
        st.piece(&cres, m, Look::paper(moon, 7.0));
        // long clouds, cut from a paler paper, lumpy along the top, flat below, drifting
        for k in 0..4 {
            let kf = k as f32;
            let y = at.hy * (0.3 + 0.17 * kf) + at.pt(6.0) * hash(kf, 9.0);
            let len = at.w * (0.45 + 0.35 * hash(kf, 5.0));
            let drift = self.clock() * 0.004 * (1.0 + kf * 0.3);
            let x0 = ((hash(kf, 6.0) * 1.6 + drift).fract() * 1.6 - 0.5) * at.w;
            let th = at.pt(9.0 + 8.0 * hash(kf, 7.0));
            let cloud = p.at([0.11, 0.14, 0.27], [0.84, 0.74, 0.76]);
            let n = 12;
            let mut pts = Vec::with_capacity(n + 3);
            for j in 0..=n {
                let f = j as f32 / n as f32;
                let hump = (f * std::f32::consts::PI).sin().max(0.0).powf(0.7);
                let lump = 0.65 + 0.35 * (f * 9.0 + kf * 2.0).sin().abs();
                pts.push([x0 + len * f, y - th * hump * lump]);
            }
            pts.push([x0 + len * 0.85, y + th * 0.25]);
            pts.push([x0 + len * 0.15, y + th * 0.25]);
            st.piece(&pts, [x0, y], Look::paper(cloud, 20.0 + kf));
        }
    }

    fn sea(&self, st: &mut Stand) {
        let at = &self.at;
        let p = &self.p;
        let far = p.at([0.09, 0.13, 0.22], [0.62, 0.66, 0.72]);
        let near = p.at([0.03, 0.06, 0.12], [0.28, 0.38, 0.48]);
        let q = [[0.0, at.hy], [at.w, at.hy], [at.w, at.h], [0.0, at.h]];
        st.wash(
            q,
            [far, far, near, near],
            Look::of(Kind::Sea, far, 1.0, 3.0),
        );
        // bands of painted paper laid over one another, each with a cut swell along its top
        let t = self.clock();
        let bands = 11;
        for k in 0..bands {
            let kf = k as f32;
            let d = 1.5 * (1.0 - kf / bands as f32).powf(1.6) - 0.08;
            let y0 = at.px(0.0, d, 0.0)[1];
            let amp = at.unit(d) * 0.035;
            let wave = at.w / (2.5 + 5.0 * (1.0 - kf / bands as f32));
            let ph = t * (0.4 + 0.07 * kf) + kf * 1.7;
            let mut pts = Vec::with_capacity(48);
            let n = 40;
            for i in 0..=n {
                let x = at.w * (i as f32 / n as f32) * 1.04 - at.w * 0.02;
                let y = y0
                    - amp * ((x / wave + ph).sin() * 0.7 + (x / wave * 2.3 - ph * 1.3).sin() * 0.3);
                pts.push([x, y]);
            }
            pts.push([at.w * 1.02, at.h + 4.0]);
            pts.push([-at.w * 0.02, at.h + 4.0]);
            let tone = (kf / bands as f32) * 0.8 + 0.1 * hash(kf, 2.0);
            let mut c = mix(far, near, tone);
            if k % 2 == 1 {
                c = [c[0] * 0.92, c[1] * 1.04, c[2] * 1.02];
            }
            st.flat(&pts, [0.0, y0], Look::of(Kind::Sea, c, 1.0, 30.0 + kf));
            // a few cut crests riding the band
            let crest = p.at([0.32, 0.38, 0.46], [0.9, 0.92, 0.94]);
            for j in 0..3 {
                let jf = j as f32;
                let cx = ((hash(kf, jf + 10.0) + t * 0.01 * (1.0 + jf)).fract()) * at.w;
                let cy = y0
                    - amp
                        * ((cx / wave + ph).sin() * 0.7 + (cx / wave * 2.3 - ph * 1.3).sin() * 0.3);
                let len = at.unit(d) * 0.22 * (0.6 + hash(kf, jf));
                let thk = (at.unit(d) * 0.012).max(at.pt(0.8));
                let pts = [
                    [cx - len * 0.5, cy + thk],
                    [cx, cy - thk * 0.4],
                    [cx + len * 0.5, cy + thk * 0.6],
                    [cx, cy + thk * 1.4],
                ];
                st.flat(&pts, [cx, cy], Look::paper(crest, 40.0 + kf + jf));
            }
        }
    }

    /// The tide race through the Raz: streaks of broken white running with the stream.
    fn race(&self, st: &mut Stand) {
        if !self.w.on[TIDE] {
            return;
        }
        let at = &self.at;
        let flow = self.w.current(0.24, 0.5);
        let strength = (flow.abs() / 0.04).min(1.0);
        if strength < 0.05 {
            return;
        }
        let white = self.p.at([0.5, 0.56, 0.64], [0.92, 0.94, 0.96]);
        let t = self.w.t;
        for k in 0..28 {
            let kf = k as f32;
            let d = 0.34 + 0.32 * hash(kf, 1.0);
            let run = (hash(kf, 2.0) + t * flow * 1.8).rem_euclid(1.0);
            let x = -0.04 + 0.6 * run;
            let fade = (run * (1.0 - run) * 4.0).min(1.0) * strength;
            let c = at.px(x, d, 0.0);
            let u = at.unit(d);
            let len = u * (0.22 + 0.2 * hash(kf, 3.0));
            let th = (u * 0.016).max(at.pt(0.9));
            let pts = [
                [c[0] - len * 0.5, c[1]],
                [c[0], c[1] - th],
                [c[0] + len * 0.5, c[1] + th * 0.3],
                [c[0], c[1] + th],
            ];
            st.flat(
                &pts,
                c,
                Look::of(Kind::Gouache, white, 0.8 * fade, 60.0 + kf),
            );
        }
    }

    fn island(&self, st: &mut Stand) {
        let at = &self.at;
        let land = self.p.lit(self.p.at([0.17, 0.19, 0.21], [0.46, 0.46, 0.4]));
        let d = 0.64;
        let mut pts = Vec::with_capacity(24);
        let n = 16;
        for i in 0..=n {
            let f = i as f32 / n as f32;
            let x = -0.3 + 0.36 * f;
            let up = 0.06 + 0.05 * (f * 3.1).sin().abs() + 0.02 * hash(f, 2.0);
            pts.push(at.px(x, d, up));
        }
        pts.push(at.px(0.06, d, -0.02));
        pts.push(at.px(-0.3, d, -0.02));
        st.piece(&pts, at.px(-0.3, d, 0.0), Look::paper(land, 50.0));
        // the island's houses, white and low, and its church tower
        let wall = self
            .p
            .lit(self.p.at([0.42, 0.42, 0.44], [0.88, 0.86, 0.82]));
        let u = at.unit(d);
        for k in 0..7 {
            let kf = k as f32;
            let x = -0.08 + 0.1 * kf / 7.0 + 0.012 * hash(kf, 4.0);
            let b = at.px(x, d, 0.08);
            let (hw, hh) = (u * 0.025, u * (0.03 + 0.015 * hash(kf, 5.0)));
            let pts = [
                [b[0] - hw, b[1]],
                [b[0] - hw, b[1] - hh],
                [b[0], b[1] - hh - hw * 0.7],
                [b[0] + hw, b[1] - hh],
                [b[0] + hw, b[1]],
            ];
            st.piece(&pts, b, Look::paper(wall, 70.0 + kf));
        }
        let b = at.px(-0.1, d, 0.08);
        let (hw, hh) = (u * 0.012, u * 0.12);
        let spire = [
            [b[0] - hw, b[1]],
            [b[0] - hw, b[1] - hh],
            [b[0], b[1] - hh * 1.35],
            [b[0] + hw, b[1] - hh],
            [b[0] + hw, b[1]],
        ];
        st.piece(&spire, b, Look::paper(wall, 79.0));
    }

    fn point(&self, st: &mut Stand) {
        let at = &self.at;
        let p = &self.p;
        // the Pointe du Van, far to the north, low on the horizon
        let van = p.lit(p.at([0.1, 0.12, 0.19], [0.55, 0.56, 0.6]));
        let a = at.hy;
        let pts = [
            [at.w * 0.55, a + 1.0],
            [at.w * 0.66, a - at.pt(6.0)],
            [at.w * 0.8, a - at.pt(10.0)],
            [at.w * 1.02, a - at.pt(12.0)],
            [at.w * 1.02, a + 1.0],
        ];
        st.piece(&pts, [at.w * 0.6, a], Look::paper(van, 83.0));
        // the Pointe du Raz: a ridge behind, the cliff's face in front, cut in three papers
        let back = p.lit(p.at([0.2, 0.21, 0.28], [0.6, 0.56, 0.52]));
        let face = p.lit(p.at([0.28, 0.27, 0.31], [0.55, 0.49, 0.43]));
        let lit = p.lit(p.at([0.42, 0.42, 0.48], [0.8, 0.72, 0.6]));
        let grass = p.lit(p.at([0.16, 0.23, 0.2], [0.46, 0.54, 0.36]));
        let ridge = [
            (0.64, 0.5, 0.3),
            (0.7, 0.56, 0.52),
            (0.8, 0.62, 0.64),
            (0.95, 0.68, 0.74),
            (1.15, 0.72, 0.8),
            (1.45, 0.74, 0.84),
        ];
        let o = at.px(0.66, 0.5, 0.0);
        let edge = at.w * 1.05;
        let mut far: Vec<[f32; 2]> = ridge
            .iter()
            .map(|&(x, d, up)| at.px(x - 0.02, d + 0.1, up + 0.16))
            .collect();
        far.push([edge, far[far.len() - 1][1]]);
        far.push([edge, at.px(1.0, 0.6, 0.0)[1]]);
        far.push(at.px(0.6, 0.6, 0.0));
        st.piece(&far, o, Look::paper(back, 80.0));
        let foot = at.px(0.58, 0.44, -0.03);
        let mut pts: Vec<[f32; 2]> = vec![foot, at.px(0.6, 0.46, 0.08)];
        pts.extend(ridge.iter().map(|&(x, d, up)| at.px(x, d, up)));
        pts.push([edge, pts[pts.len() - 1][1]]);
        pts.push([edge, foot[1] + at.pt(4.0)]);
        st.piece(&pts, o, Look::paper(face, 81.0));
        // the moonlit facet: the cliff's edge catching the light
        let mut facet: Vec<[f32; 2]> = vec![at.px(0.6, 0.46, 0.08)];
        facet.extend(ridge[..3].iter().map(|&(x, d, up)| at.px(x, d, up)));
        facet.push(at.px(0.83, 0.6, 0.4));
        facet.push(at.px(0.72, 0.54, 0.22));
        facet.push(at.px(0.64, 0.48, 0.02));
        st.flat(&facet, o, Look::paper(lit, 84.0));
        let mut top = Vec::with_capacity(16);
        for &(x, d, up) in &ridge {
            top.push(at.px(x, d, up + 0.02));
        }
        for &(x, d, up) in ridge.iter().rev() {
            top.push(at.px(x + 0.03, d, up - 0.06));
        }
        st.flat(&top, o, Look::paper(grass, 82.0));
    }

    /// The moon's road on the sea: glints of pale cut paper under it, more and longer towards the eye,
    /// changing from drawing to drawing.
    fn moon_road(&self, st: &mut Stand) {
        let at = &self.at;
        let night = 1.0 - self.p.day;
        if night < 0.05 {
            return;
        }
        let mx = at.w * 0.78;
        let glint = mix([0.6, 0.6, 0.55], [0.95, 0.9, 0.7], 0.5);
        let beat = (self.drawing / 2) as f32;
        for k in 0..34 {
            let kf = k as f32;
            let f = (kf + hash(kf, beat) * 0.8) / 34.0;
            let y = at.hy + (at.h - at.hy) * f * f;
            let spread = at.pt(6.0) + (at.h - at.hy) * f * f * 0.12;
            let x = mx + (hash(kf, beat + 3.0) - 0.5) * 2.0 * spread;
            let len = at.pt(3.0) + at.pt(26.0) * f * f * (0.4 + hash(kf, beat + 5.0));
            let th = at.pt(0.8) + at.pt(2.2) * f;
            let pts = [[x - len, y], [x, y - th], [x + len, y], [x, y + th * 0.6]];
            let a = 0.55 * night * (0.5 + 0.5 * hash(kf, beat + 7.0));
            st.flat(&pts, [x, y], Look::of(Kind::Gouache, glint, a, 120.0 + kf));
        }
    }

    fn rock(&self, st: &mut Stand, i: usize) {
        let at = &self.at;
        let r = ROCKS[i];
        let rock = self.p.lit(self.p.at([0.08, 0.08, 0.1], [0.3, 0.29, 0.28]));
        let c = at.px(r[0], r[1], 0.0);
        let u = at.unit(r[1]);
        let (rx, ry) = (r[2] * at.xs * at.s(r[1]), u * 0.06);
        let n = 9;
        let mut pts = Vec::with_capacity(n + 2);
        for k in 0..n {
            let f = k as f32 / (n - 1) as f32;
            let lump = 0.5 + 0.5 * hash(i as f32, k as f32);
            let up = (f * std::f32::consts::PI).sin() * lump;
            pts.push([c[0] - rx + 2.0 * rx * f, c[1] - ry * up]);
        }
        pts.push([c[0] + rx, c[1] + ry * 0.3]);
        pts.push([c[0] - rx, c[1] + ry * 0.3]);
        st.piece(&pts, c, Look::of(Kind::Stone, rock, 1.0, 90.0 + i as f32));
        self.surf(st, c, rx, ry, i as f32);
    }

    /// White water breaking round a rock: three cut fringes, swapped from drawing to drawing.
    pub fn surf(&self, st: &mut Stand, c: [f32; 2], rx: f32, ry: f32, seed: f32) {
        let white = self.p.at([0.55, 0.6, 0.66], [0.94, 0.95, 0.96]);
        let beat = (self.drawing / 3) as f32;
        for k in 0..3 {
            let kf = k as f32;
            let s = hash(seed + kf, beat);
            let w = rx * (0.5 + 0.7 * s);
            let x = c[0] + (hash(seed, kf + beat) - 0.5) * rx * 1.6;
            let y = c[1] + ry * 0.2;
            let h = ry * (0.25 + 0.5 * s);
            let pts = [
                [x - w, y + h * 0.4],
                [x - w * 0.5, y - h * 0.6],
                [x - w * 0.1, y - h * 0.1],
                [x + w * 0.3, y - h],
                [x + w, y + h * 0.3],
                [x, y + h * 0.8],
            ];
            st.flat(
                &pts,
                [x, y],
                Look::of(Kind::Gouache, white, 0.85, seed * 3.0 + kf),
            );
        }
    }

    fn bank(&self, st: &mut Stand, i: usize) {
        let Some(b) = self.w.banks.get(i) else {
            return;
        };
        let at = &self.at;
        let day = self.p.day;
        // a bank stands up off the sea: its foot along the near side, its top billowing over the far side
        let n = 14;
        let tall = 0.45 + 0.35 * b.thick.min(1.5);
        let mut rim = Vec::with_capacity(2 * n + 2);
        for k in 0..=n {
            let a = std::f32::consts::PI * k as f32 / n as f32;
            let (x, d) = (b.x - b.rx * a.cos(), b.d - b.rd * a.sin());
            rim.push(at.px(x, d, 0.0));
        }
        for k in 0..=n {
            let a = std::f32::consts::PI * k as f32 / n as f32;
            let (x, d) = (b.x + b.rx * a.cos(), b.d + b.rd * a.sin());
            let billow = 0.55 + 0.45 * (a.sin() * (0.8 + 0.4 * hash(b.seed, k as f32)));
            rim.push(at.px(x, d, tall * billow));
        }
        let c = at.px(b.x, b.d, tall * 0.35);
        // the fog takes the colour of the lights near it
        let mut tint = self.p.at([0.4, 0.45, 0.55], [0.92, 0.9, 0.9]);
        for l in 0..LIGHTS {
            let a = AT[l];
            let near = (-((b.x - a[0]).powi(2) + ((b.d - a[1]) * 1.6).powi(2)) / 0.15).exp();
            let glow = self.w.bright(l) * near * 0.35;
            tint = mix(tint, [0.95, 0.88, 0.7], glow);
        }
        let alpha = (0.24 + 0.24 * b.thick).min(0.68) * (1.0 - day * 0.6);
        st.fan(c, &rim, Look::of(Kind::Tissue, tint, alpha, b.seed));
    }

    /// How far into the night (for the tally's dimming as the dawn comes).
    pub fn night_frac(&self) -> f32 {
        (self.w.t / NIGHT).min(1.0)
    }
}
