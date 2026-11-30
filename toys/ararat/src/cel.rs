//! The cloud cel, drawn anew for every drawing as Sahakyants' were (twelve drawings a second, shot on twos):
//! the animator's drawing is the air's streamlines followed through the mountain's waves (`Air::follow`);
//! the inker traces its outline and the streamlines inside it onto the front of the cel in ink, by hand, so
//! the line boils a little from drawing to drawing (`Inked`); the painter fills the back of the cel in flat
//! gouache, one colour a plate (`paint.wgsl`, from the grid `texels`). The wind's streaks are drawn on the
//! same cel: a streak that reaches a cloud turns into the cloud's own inner line, and comes out of its far
//! side a streak again, as one of his shapes flows into another.

use crate::air::{self, Air, Columns, ZG_HI, ZG_LO};

/// The grid the cel is painted from: columns across the screen, rows down the sky.
pub const NX: usize = 120;
pub const NZ: usize = 176;
/// Cloud water (km of lift past condensing) where the paint starts and the ink line runs.
pub const EDGE: f32 = 0.02;
/// How fast a streak travels across the picture, as a multiple of the real wind: a time-lapse.
pub const LAPSE: f32 = 160.0;
const STREAKS: usize = 54;
/// The most breaths in the air at once.
const MAX_PUFFS: usize = 24;

/// Where things are on the screen: Masis' summit `x_m` px from the left, `spx` px a km across, heights
/// `vex` times taller than they are wide (as a long lens and the eye make Ararat from Yerevan), the plain
/// at `y_plain` px.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub x_m: f32,
    pub spx: f32,
    pub vex: f32,
    pub y_plain: f32,
    pub ppp: f32,
}

impl View {
    pub fn new(w: f32, h: f32, ppp: f32) -> View {
        let vex = 4.7;
        // as much of the plain as the width shows, but never so much that the sky's plates leave the top
        let spx = (w / 34.0).min(h * 0.74 / ((ZG_HI - 1.4 - air::ZB) * vex));
        View {
            w,
            h,
            x_m: w * 0.66,
            spx,
            vex,
            y_plain: h * 0.795,
            ppp,
        }
    }
    pub fn px(&self, s: f32, z: f32) -> [f32; 2] {
        [
            self.x_m - s * self.spx,
            self.y_plain - (z - air::ZB) * self.spx * self.vex,
        ]
    }
    /// From the screen back to the air: (s km downwind, height km).
    pub fn air(&self, p: [f32; 2]) -> (f32, f32) {
        (
            (self.x_m - p[0]) / self.spx,
            air::ZB + (self.y_plain - p[1]) / (self.spx * self.vex),
        )
    }
    pub fn col_s(&self, i: usize) -> f32 {
        let x = (i as f32 + 0.5) * self.w / NX as f32;
        (self.x_m - x) / self.spx
    }
}

/// A streak of wind: the streamline it rides (its height upwind), where its head is (km downwind) and its
/// length (km).
#[derive(Clone, Copy)]
struct Streak {
    z0: f32,
    s: f32,
    len: f32,
}

/// A breath: a curl of vapour where the finger held, unwinding into the wind.
#[derive(Clone, Copy)]
pub struct Puff {
    /// where it is downwind (km) and the upwind height of the streamline it rides (km)
    pub s: f32,
    pub z0: f32,
    pub age: f32,
    pub strength: f32,
}

/// One line on the cel: from, to, half-width px, and its colour (straight RGBA).
#[derive(Clone, Copy)]
pub struct Stroke {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub c: [f32; 4],
}

/// The cel: the streamlines as last followed, the grid painted from them, the wind's streaks, the breaths.
pub struct Cel {
    pub view: View,
    ss: Vec<f32>,
    cols: Columns,
    zs: Vec<f32>,
    ls: Vec<f32>,
    pub texels: Vec<[f32; 4]>,
    streaks: Vec<Streak>,
    pub puffs: Vec<Puff>,
    seed: u32,
    /// what this drawing condensed and evaporated (for the sound): the forming edges' and the evaporating
    /// edges' cloud water, summed
    pub forming: f32,
    pub drying: f32,
    /// how far the wind has carried the air since the toy opened (km): the phase the cloud's texture and
    /// the inner lines move with
    pub travel: f32,
}

const INK: [f32; 4] = [0.16, 0.07, 0.27, 1.0];
const STREAK: [f32; 4] = [1.0, 0.97, 0.86, 0.9];

impl Cel {
    pub fn new(view: View) -> Cel {
        let mut c = Cel {
            view,
            ss: Vec::new(),
            cols: Columns::default(),
            zs: Vec::new(),
            ls: Vec::new(),
            texels: vec![[0.0; 4]; NX * NZ],
            streaks: Vec::with_capacity(STREAKS),
            puffs: Vec::new(),
            seed: 0xA4A7,
            forming: 0.0,
            drying: 0.0,
            travel: 0.0,
        };
        c.lay_streaks();
        c
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn span(&self) -> (f32, f32) {
        (self.view.col_s(NX - 1) - 1.0, self.view.col_s(0) + 1.0)
    }

    /// The streaks, strewn across the picture as if the wind had been blowing a while.
    fn lay_streaks(&mut self) {
        let (s0, s1) = self.span();
        self.streaks.clear();
        for _ in 0..STREAKS {
            let z0 = air::Z0_LO + 0.5 + self.rand() * (air::Z0_HI - air::Z0_LO - 1.0);
            let s = s0 + self.rand() * (s1 - s0 + 6.0);
            let len = 2.0 + self.rand() * 3.5;
            self.streaks.push(Streak { z0, s, len });
        }
    }

    pub fn resize(&mut self, view: View) {
        self.view = view;
        self.lay_streaks();
        self.puffs.clear();
    }

    /// The wind moves the streaks and the breaths on (`u` m/s), over `dt` seconds.
    pub fn blow(&mut self, u: f32, dt: f32) {
        let ds = u * LAPSE / 1000.0 * dt;
        self.travel = (self.travel + ds) % 4096.0;
        let (s0, s1) = self.span();
        for i in 0..self.streaks.len() {
            self.streaks[i].s += ds;
            if self.streaks[i].s - self.streaks[i].len > s1 {
                // a new streak comes in from upwind, on a new streamline
                let z0 = air::Z0_LO + 0.5 + self.rand() * (air::Z0_HI - air::Z0_LO - 1.0);
                let back = self.rand() * 3.0;
                self.streaks[i] = Streak {
                    z0,
                    s: s0 - back,
                    len: 2.0 + self.rand() * 3.5,
                };
            }
        }
        for i in 0..self.puffs.len() {
            let p = self.puffs[i];
            // a breath that reaches a plate on its streamline is taken into it, and goes quickly
            let r = ((p.z0 - air::Z0_LO) / air::DZ0).round().max(0.0) as usize;
            let joined = self.water(r, p.s) > EDGE * 2.0 && p.age > 0.5;
            let q = &mut self.puffs[i];
            q.age += if joined { dt * 4.0 } else { dt };
            q.s += ds * (q.age / 1.5).min(1.0);
        }
        self.puffs.retain(|p| p.age < 4.0);
        // the oldest go, however many came since the last frame
        if self.puffs.len() > MAX_PUFFS {
            self.puffs.drain(..self.puffs.len() - MAX_PUFFS);
        }
    }

    /// The animator's drawing: every streamline followed across the screen, and the grid painted from it.
    pub fn follow(&mut self, air: &Air) {
        let rows = air::rows();
        self.ss.clear();
        self.ss.extend((0..NX).rev().map(|i| self.view.col_s(i)));
        air.columns(&self.ss, &mut self.cols);
        self.zs.resize(rows * NX, 0.0);
        self.ls.resize(rows * NX, 0.0);
        for r in 0..rows {
            let (z, l) = (
                &mut self.zs[r * NX..(r + 1) * NX],
                &mut self.ls[r * NX..(r + 1) * NX],
            );
            air.follow(r, &self.cols, z, l);
        }
        self.measure();
        self.fray();
        self.raster();
    }

    /// The forming and evaporating edges' water, for the sound: what condenses as a streamline enters a
    /// cloud and what evaporates as it leaves.
    fn measure(&mut self) {
        let (mut f, mut d) = (0.0, 0.0);
        for r in 0..air::rows() {
            let l = &self.ls[r * NX..(r + 1) * NX];
            for w in l.windows(2) {
                let g = w[1] - w[0];
                if g > 0.0 {
                    f += g;
                } else {
                    d -= g;
                }
            }
        }
        self.forming = f;
        self.drying = d;
    }

    /// The downwind edge of each plate frays as its water evaporates: past a plate's thickest point the
    /// cloud breaks into shreds that ride the wind away and thin out, so the dying edge is always moving
    /// while the plate itself stands. (The forming edge stays clean: condensing is quick.)
    fn fray(&mut self) {
        for r in 0..air::rows() {
            let z0 = air::row_z0(r);
            let mut peak = 0.0f32;
            for c in 0..NX {
                let i = r * NX + c;
                let l = self.ls[i];
                if l <= 1e-4 {
                    peak = 0.0;
                    continue;
                }
                peak = peak.max(l);
                let tail = 1.0 - l / peak;
                if tail > 0.02 {
                    let n = noise((self.ss[c] - self.travel) / 0.55, z0 / 0.22);
                    let keep = smooth(0.32, 0.62, n);
                    self.ls[i] = l * (1.0 - tail.min(1.0).sqrt() * (1.0 - keep));
                }
            }
        }
    }

    /// The streamlines laid onto the grid: each pair of neighbouring streamlines fills the cells between
    /// them with their cloud water, and the upwind height of the air there (which plate it is).
    fn raster(&mut self) {
        self.texels.fill([0.0; 4]);
        let dz = (ZG_HI - ZG_LO) / NZ as f32;
        for c in 0..NX {
            // ss runs downwind (right to left); screen column NX-1-c
            let col = NX - 1 - c;
            for r in 0..air::rows() - 1 {
                let (za, zb) = (self.zs[r * NX + c], self.zs[(r + 1) * NX + c]);
                let (la, lb) = (self.ls[r * NX + c], self.ls[(r + 1) * NX + c]);
                if la <= 0.0 && lb <= 0.0 {
                    continue;
                }
                let (lo, hi) = (za.min(zb), za.max(zb).max(za.min(zb) + 1e-4));
                let j0 = ((ZG_HI - hi) / dz).floor().max(0.0) as usize;
                let j1 = (((ZG_HI - lo) / dz).ceil() as usize).min(NZ);
                for j in j0..j1 {
                    let z = ZG_HI - (j as f32 + 0.5) * dz;
                    if z < lo - dz * 0.5 || z > hi + dz * 0.5 {
                        continue;
                    }
                    let u = ((z - za) / (zb - za + 1e-6)).clamp(0.0, 1.0);
                    let l = la + (lb - la) * u;
                    let t = &mut self.texels[j * NX + col];
                    if l > t[0] {
                        *t = [l, air::row_z0(r) + air::DZ0 * u, 0.0, 1.0];
                    }
                }
            }
        }
        self.soften();
    }

    /// The water softened across neighbouring cells, twice over, so the inker follows a smooth edge and not
    /// the grid's steps (a pencil rough cleaned up before inking).
    fn soften(&mut self) {
        for _ in 0..2 {
            for j in 0..NZ {
                let row = &mut self.texels[j * NX..(j + 1) * NX];
                let mut prev = row[0][0];
                for i in 0..NX {
                    let here = row[i][0];
                    let next = if i + 1 < NX { row[i + 1][0] } else { here };
                    row[i][0] = 0.25 * prev + 0.5 * here + 0.25 * next;
                    prev = here;
                }
            }
            for i in 0..NX {
                let mut prev = self.texels[i][0];
                for j in 0..NZ {
                    let here = self.texels[j * NX + i][0];
                    let next = if j + 1 < NZ {
                        self.texels[(j + 1) * NX + i][0]
                    } else {
                        here
                    };
                    self.texels[j * NX + i][0] = 0.25 * prev + 0.5 * here + 0.25 * next;
                    prev = here;
                }
            }
            // the cells the softening reached take their plate (the upwind height) from a neighbour
            for j in 0..NZ {
                for i in 0..NX {
                    let n = j * NX + i;
                    if self.texels[n][0] <= 0.0 || self.texels[n][1] > 0.0 {
                        continue;
                    }
                    let near = [(0, -1), (0, 1), (-1, 0), (1, 0)]
                        .iter()
                        .find_map(|(di, dj)| {
                            let (a, b) = (i as i64 + di, j as i64 + dj);
                            let ok = a >= 0 && b >= 0 && (a as usize) < NX && (b as usize) < NZ;
                            let g = if ok {
                                self.texels[b as usize * NX + a as usize][1]
                            } else {
                                0.0
                            };
                            (g > 0.0).then_some(g)
                        });
                    if let Some(g) = near {
                        self.texels[n][1] = g;
                        self.texels[n][3] = 1.0;
                    }
                }
            }
        }
    }

    /// The cloud water along streamline `r` at `s` km downwind (the nearest column).
    fn water(&self, r: usize, s: f32) -> f32 {
        let (s0, s1) = (self.ss[0], self.ss[NX - 1]);
        if s < s0 || s > s1 || r >= air::rows() {
            return 0.0;
        }
        let i = ((s - s0) / (s1 - s0) * (NX - 1) as f32).round() as usize;
        self.ls[r * NX + i.min(NX - 1)]
    }

    /// The inker's work for drawing `d`: the plates' outlines, the streamlines inside them, the streaks and
    /// the breaths, into `out`.
    pub fn ink(&self, air: &Air, d: i64, out: &mut Vec<Stroke>) {
        out.clear();
        let k = self.view.ppp;
        self.outlines(d, out);
        // inside the plates: the lines between stacked plates, solid, and the streamlines through each plate,
        // dashed, the dashes riding the wind: the air seen passing through a cloud that stays where it is
        for r in 2..air::rows() - 1 {
            let gap = air.gap(r);
            if !gap && r % 6 != 0 {
                continue;
            }
            for c in 0..NX - 1 {
                let i = r * NX + c;
                let dash = ((self.ss[c] - self.travel) / 0.7 + r as f32 * 0.37).rem_euclid(1.0);
                if (gap || dash < 0.55) && self.ls[i] > EDGE * 3.0 && self.ls[i + 1] > EDGE * 3.0 {
                    let a = self.view.px(self.ss[c], self.zs[i]);
                    let b = self.view.px(self.ss[c + 1], self.zs[i + 1]);
                    let (w, al) = if gap { (0.85, 0.85) } else { (0.55, 0.4) };
                    out.push(Stroke {
                        a: boil(a, d, k),
                        b: boil(b, d, k),
                        r: w * k,
                        c: [INK[0], INK[1], INK[2], al],
                    });
                }
            }
        }
        self.streaks(air, d, out);
        self.breaths(air, d, out);
    }

    /// The plates' outlines: marching squares on the grid at the paint's edge.
    fn outlines(&self, d: i64, out: &mut Vec<Stroke>) {
        let k = self.view.ppp;
        let dz = (ZG_HI - ZG_LO) / NZ as f32;
        let at = |i: f32, j: f32| -> [f32; 2] {
            let x = (i + 0.5) * self.view.w / NX as f32;
            let z = ZG_HI - (j + 0.5) * dz;
            boil(
                [
                    x,
                    self.view.y_plain - (z - air::ZB) * self.view.spx * self.view.vex,
                ],
                d,
                k,
            )
        };
        let v = |i: usize, j: usize| self.texels[j * NX + i][0] - EDGE;
        for j in 0..NZ - 1 {
            for i in 0..NX - 1 {
                let q = [v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)];
                let case = q
                    .iter()
                    .enumerate()
                    .fold(0, |m, (n, x)| m | (usize::from(*x > 0.0) << n));
                if case == 0 || case == 15 {
                    continue;
                }
                let (fi, fj) = (i as f32, j as f32);
                let cut = |a: f32, b: f32| a / (a - b);
                let e = [
                    at(fi + cut(q[0], q[1]), fj),
                    at(fi + 1.0, fj + cut(q[1], q[2])),
                    at(fi + 1.0 - cut(q[2], q[3]), fj + 1.0),
                    at(fi, fj + 1.0 - cut(q[3], q[0])),
                ];
                for &(a, b) in pairs(case) {
                    out.push(Stroke {
                        a: e[a],
                        b: e[b],
                        r: 1.15 * k,
                        c: INK,
                    });
                }
            }
        }
    }

    fn streaks(&self, air: &Air, d: i64, out: &mut Vec<Stroke>) {
        let k = self.view.ppp;
        for st in &self.streaks {
            let r = ((st.z0 - air::Z0_LO) / air::DZ0).round() as usize;
            let mut last: Option<([f32; 2], bool)> = None;
            for n in 0..=10 {
                let u = n as f32 / 10.0;
                let s = st.s - st.len * u;
                let z = air.height(s, st.z0);
                let p = boil(self.view.px(s, z), d, k);
                let inside = self.water(r, s) > EDGE * 2.0;
                if let Some((q, was)) = last {
                    // tapered toward the tail
                    let w = (1.0 - u * 0.8) * 0.95 * k;
                    let c = if inside || was {
                        [INK[0], INK[1], INK[2], 0.55]
                    } else {
                        [STREAK[0], STREAK[1], STREAK[2], STREAK[3] * (1.0 - u * 0.6)]
                    };
                    let r = if inside || was { 0.6 * k } else { w };
                    out.push(Stroke { a: q, b: p, r, c });
                }
                last = Some((p, inside));
            }
        }
    }

    /// Each breath a small cloud riding its streamline over the waves until a plate takes it in.
    fn breaths(&self, air: &Air, d: i64, out: &mut Vec<Stroke>) {
        let k = self.view.ppp;
        // each breath a little cloud of three puffs, swelling, then thinning as the wind takes it: inked
        // all round first, then painted, so puffs that touch share one outline
        let mut discs = Vec::with_capacity(self.puffs.len() * 3);
        for p in &self.puffs {
            let grow = (p.age / 0.35).min(1.0);
            let thin = 1.0 - ((p.age - 1.2) / 2.8).clamp(0.0, 1.0);
            let r = (5.0 + 7.0 * p.strength) * k * grow * thin;
            if r < 0.8 * k {
                continue;
            }
            let c = self.view.px(p.s, air.height(p.s, p.z0));
            for (j, o) in [[-0.9f32, 0.25f32], [0.0, -0.35], [0.85, 0.2]]
                .iter()
                .enumerate()
            {
                let q = boil([c[0] + o[0] * r, c[1] + o[1] * r], d, k);
                discs.push((q, r * (0.8 + 0.15 * j as f32)));
            }
        }
        for (q, r) in &discs {
            out.push(Stroke {
                a: *q,
                b: *q,
                r: r + 1.7 * k,
                c: INK,
            });
        }
        for (q, r) in &discs {
            out.push(Stroke {
                a: *q,
                b: *q,
                r: *r,
                c: [1.0, 0.97, 0.9, 1.0],
            });
        }
    }
}

/// The inker's hand: a point moved a little, the same way along a line within one drawing (so the line
/// stays whole) and differently in the next (so it boils).
fn boil(p: [f32; 2], d: i64, k: f32) -> [f32; 2] {
    let cell = 20.0 * k;
    let (gx, gy) = ((p[0] / cell).floor(), (p[1] / cell).floor());
    let h = |a: f32, b: f32| ((a * 127.1 + b * 311.7 + d as f32 * 74.7).sin() * 43758.5).fract();
    let (fx, fy) = (p[0] / cell - gx, p[1] / cell - gy);
    // eased between the lattice's points, so the line bends smoothly and never kinks
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let lerp = |o: f32| {
        let a = h(gx + o, gy) * (1.0 - fx) + h(gx + 1.0 + o, gy) * fx;
        let b = h(gx + o, gy + 1.0) * (1.0 - fx) + h(gx + 1.0 + o, gy + 1.0) * fx;
        a * (1.0 - fy) + b * fy - 0.5
    };
    [p[0] + lerp(0.0) * 1.6 * k, p[1] + lerp(17.0) * 1.6 * k]
}

/// Marching squares: the edges (0 top, 1 right, 2 bottom, 3 left) each case's line joins.
fn pairs(case: usize) -> &'static [(usize, usize)] {
    match case {
        1 | 14 => &[(3, 0)],
        2 | 13 => &[(0, 1)],
        3 | 12 => &[(3, 1)],
        4 | 11 => &[(1, 2)],
        5 => &[(3, 0), (1, 2)],
        6 | 9 => &[(0, 2)],
        7 | 8 => &[(3, 2)],
        10 => &[(0, 1), (2, 3)],
        _ => &[],
    }
}

/// Value noise in two dimensions (0..1).
fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let h = |a: f32, b: f32| ((a * 127.1 + b * 311.7).sin() * 43758.5).fract().abs();
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = h(ix, iy) + (h(ix + 1.0, iy) - h(ix, iy)) * ux;
    let b = h(ix, iy + 1.0) + (h(ix + 1.0, iy + 1.0) - h(ix, iy + 1.0)) * ux;
    a + (b - a) * uy
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
