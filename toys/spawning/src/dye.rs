//! The dish on the projector: two liquids between clock glasses, as a liquid light show's were. Water dyed
//! with food colouring (`water`: cyan, magenta and yellow dye a cell, and the milk of the sperm), and drops
//! of oil in it (`oil`: how much oil a cell, and the dye dissolved in it, cyan, magenta and yellow). Oil and
//! water don't mix: where the oil is, it pushes the water and its dye aside (`water.wgsl`), and the oil's
//! surface tension holds it in cells with a hard edge (`Dye::step` keeps its amount near none or whole).
//!
//! Both are coarse grids on the CPU, carried each frame along one slow stirring flow: the lamp's heat in
//! overturning eddies, the wind along the surface, a hand's swirls where a finger drags, and the rising
//! bundles shouldering the oil aside. The oil is light and rises slowly; under the surface it pools into
//! the slick. Above the surface is the sky's own glass (`water.wgsl`), which no flow reaches.

/// Cells across and down, a liquid each (the field is both side by side: water, then oil).
pub const NX: usize = 48;
pub const NY: usize = 104;
/// The most swirls a hand keeps going at once, and how long one lasts (seconds).
const SWIRLS: usize = 10;
const SWIRL_S: f32 = 4.5;
/// How fast oil rises (cells a second) and how hard the bundles push it aside.
const BUOY: f32 = 1.7;
const SHOVE: f32 = 2.4;
/// The most oil in the dish (cells' worth): about a tenth of the water.
const MOST_OIL: f32 = (NX * NY) as f32 / 10.0;

/// A hand's swirl: where (cells), how strong (cells a second at its edge) and how old.
#[derive(Clone, Copy, Debug)]
pub struct Swirl {
    pub x: f32,
    pub y: f32,
    pub spin: f32,
    pub age: f32,
}

pub struct Dye {
    pub water: Vec<[f32; 4]>,
    pub oil: Vec<[f32; 4]>,
    /// both, row by row, for the field (`cells`)
    both: Vec<[f32; 4]>,
    spare_w: Vec<[f32; 4]>,
    spare_o: Vec<[f32; 4]>,
    /// bundles rising a cell this frame (counted, then blurred once)
    crowd: Vec<f32>,
    spare_c: Vec<f32>,
    pub swirls: Vec<Swirl>,
    cols: Vec<[f32; 5]>,
    rows: Vec<[f32; 4]>,
    /// the oil in the dish (cells' worth), as of the last step and the pours since
    oil_total: f32,
    t: f32,
    /// the dawn: the hand wipes the oil away
    pub wiping: bool,
}

impl Default for Dye {
    fn default() -> Dye {
        Dye::new()
    }
}

fn sample(c: &[[f32; 4]], x: f32, y: f32) -> [f32; 4] {
    let x = x.clamp(0.0, (NX - 1) as f32);
    let y = y.clamp(0.0, (NY - 1) as f32);
    let i = (x as usize).min(NX - 2);
    let j = (y as usize).min(NY - 2);
    let fx = x - i as f32;
    let fy = y - j as f32;
    let a = c[j * NX + i];
    let b = c[j * NX + i + 1];
    let d = c[(j + 1) * NX + i];
    let e = c[(j + 1) * NX + i + 1];
    let mut o = [0.0; 4];
    for k in 0..4 {
        o[k] = (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (d[k] * (1.0 - fx) + e[k] * fx) * fy;
    }
    o
}

/// The surface's row (cells from the top).
fn surface_row() -> f32 {
    crate::water::SURFACE * NY as f32
}

impl Dye {
    pub fn new() -> Dye {
        let n = NX * NY;
        let mut d = Dye {
            water: vec![[0.0; 4]; n],
            oil: vec![[0.0; 4]; n],
            both: vec![[0.0; 4]; 2 * n],
            spare_w: vec![[0.0; 4]; n],
            spare_o: vec![[0.0; 4]; n],
            crowd: vec![0.0; n],
            spare_c: vec![0.0; n],
            swirls: Vec::with_capacity(SWIRLS),
            cols: vec![[0.0; 5]; NX],
            rows: vec![[0.0; 4]; NY],
            oil_total: 0.0,
            t: 0.0,
            wiping: false,
        };
        for j in 0..NY {
            for i in 0..NX {
                d.water[j * NX + i] = target(j as f32 / NY as f32, 1.0);
            }
        }
        d
    }

    /// Both liquids side by side, row by row (the field's grid is `2 NX` across).
    pub fn cells(&mut self) -> &[[f32; 4]] {
        for j in 0..NY {
            let row = j * 2 * NX;
            self.both[row..row + NX].copy_from_slice(&self.water[j * NX..(j + 1) * NX]);
            self.both[row + NX..row + 2 * NX].copy_from_slice(&self.oil[j * NX..(j + 1) * NX]);
        }
        &self.both
    }

    /// The eddies' sines for this step, a column's and a row's (so no cell needs its own).
    fn tables(&mut self) {
        use std::f32::consts::TAU;
        let t = self.t;
        for (i, c) in self.cols.iter_mut().enumerate() {
            let u = (i as f32 + 0.5) / NX as f32;
            let a = TAU * (u * 1.3 + t * 0.011);
            let cu = TAU * (u * 2.7 + t * 0.017);
            let lift = -0.45 * (-((u - 0.5) * (u - 0.5)) / 0.03).exp();
            *c = [a.sin(), a.cos(), cu.sin(), cu.cos(), lift];
        }
        for (j, r) in self.rows.iter_mut().enumerate() {
            let v = (j as f32 + 0.5) / NY as f32;
            let b = TAU * (v * 2.1 - t * 0.007);
            let cv = TAU * v * 1.4;
            *r = [b.sin(), b.cos(), cv.sin(), cv.cos()];
        }
    }

    /// The stirring flow at a cell (cells a second): a few slow overturning eddies, the lamp's heat lifting
    /// the middle, the wind along the surface, and the hand's swirls.
    fn flow(&self, i: usize, j: usize, wind: f32) -> (f32, f32) {
        use std::f32::consts::TAU;
        let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
        let [sa, ca, scu, ccu, lift] = self.cols[i];
        let [sb, cb, scv, ccv] = self.rows[j];
        // c = cu − cv
        let cc = ccu * ccv + scu * scv;
        // ψ = sin a · sin b + 0.45 sin c; u = ∂ψ/∂y, v = −∂ψ/∂x (in cells)
        let dpsi_dv = sa * cb * TAU * 2.1 + 0.45 * cc * -TAU * 1.4;
        let dpsi_du = ca * sb * TAU * 1.3 + 0.45 * cc * TAU * 2.7;
        let k = 0.12;
        let near = (y - surface_row()).max(0.0);
        let surf = (1.0 - near / 8.0).max(0.0);
        let mut fx = dpsi_dv * k + wind * NX as f32 * surf;
        let mut fy = -dpsi_du * k * (NY as f32 / NX as f32) * 0.5 + lift;
        for s in &self.swirls {
            let (dx, dy) = (x - s.x, y - s.y);
            let q = dx * dx + dy * dy;
            let fade = (1.0 - s.age / SWIRL_S).max(0.0);
            // a vortex with a soft core, five cells across, thinning as it ages and with distance
            let far = 1.0 / (1.0 + q / 400.0);
            let w = s.spin * fade * 5.0 / (q + 25.0) * far * far;
            fx += -dy * w;
            fy += dx * w;
        }
        (fx, fy)
    }

    /// Counts a rising bundle at a place (fractions of the screen), for the push it gives the oil.
    pub fn crowd_at(&mut self, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        let i = (x * NX as f32) as i32;
        let j = (y * NY as f32) as i32;
        if i >= 0 && j >= 0 && (i as usize) < NX && (j as usize) < NY {
            self.crowd[j as usize * NX + i as usize] += 1.0;
        }
    }

    /// A hand's swirl at a place (fractions of the screen), `spin` its strength (a drag's speed across).
    pub fn swirl(&mut self, x: f32, y: f32, spin: f32) {
        if !x.is_finite() || !y.is_finite() || !spin.is_finite() {
            return;
        }
        if self.swirls.len() >= SWIRLS {
            self.swirls.remove(0);
        }
        self.swirls.push(Swirl {
            x: x.clamp(0.0, 1.0) * NX as f32,
            y: y.clamp(crate::water::SURFACE, 1.0) * NY as f32,
            spin: spin.clamp(-30.0, 30.0),
            age: 0.0,
        });
    }

    /// The crowd of bundles blurred once, then forgotten for the next frame's count.
    fn blur_crowd(&mut self) {
        for j in 0..NY {
            for i in 0..NX {
                let mut s = 0.0;
                for (di, dj) in [(0i32, 0i32), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (a, b) = (i as i32 + di, j as i32 + dj);
                    if a >= 0 && b >= 0 && (a as usize) < NX && (b as usize) < NY {
                        s += self.crowd[b as usize * NX + a as usize];
                    }
                }
                self.spare_c[j * NX + i] = (s * 0.2).min(6.0);
            }
        }
        std::mem::swap(&mut self.crowd, &mut self.spare_c);
    }

    fn crowd(&self, i: i32, j: i32) -> f32 {
        let i = i.clamp(0, NX as i32 - 1) as usize;
        let j = j.clamp(0, NY as i32 - 1) as usize;
        self.crowd[j * NX + i]
    }

    /// One step: `sun` the twilight left, `wind` the surface's drift (fractions a second).
    pub fn step(&mut self, dt: f32, sun: f32, wind: f32, motion: bool) {
        let dt = dt.clamp(0.0, 0.1);
        if motion {
            self.t += dt;
            for s in self.swirls.iter_mut() {
                s.age += dt;
            }
            self.swirls.retain(|s| s.age < SWIRL_S);
        }
        self.blur_crowd();
        self.tables();
        let before: f32 = self.oil.iter().map(|o| o[0]).sum();
        let top = surface_row();
        for j in 0..NY {
            for i in 0..NX {
                let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
                let (u, v) = if motion {
                    self.flow(i, j, wind)
                } else {
                    (0.0, 0.0)
                };
                let c = sample(&self.water, x - 0.5 - u * dt, y - 0.5 - v * dt);
                self.spare_w[j * NX + i] = self.settle(c, j, sun, dt);
                // the oil: the same flow, rising, shouldered aside by the bundles, held under the surface
                let (pi, pj) = (i as i32, j as i32);
                let gx = self.crowd(pi + 1, pj) - self.crowd(pi - 1, pj);
                let gy = self.crowd(pi, pj + 1) - self.crowd(pi, pj - 1);
                let rise = if motion {
                    BUOY * ((y - top) / 3.0).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let ou = u - gx * SHOVE;
                let ov = v - rise - gy * SHOVE;
                let oy = (y - 0.5 - ov * dt).max(top - 0.5);
                let o = sample(&self.oil, x - 0.5 - ou * dt, oy);
                self.spare_o[j * NX + i] = self.hold(o, dt);
            }
        }
        std::mem::swap(&mut self.water, &mut self.spare_w);
        std::mem::swap(&mut self.oil, &mut self.spare_o);
        if !self.wiping {
            self.keep_oil(before);
        }
        self.oil_total = self.oil.iter().map(|o| o[0]).sum();
        for c in self.crowd.iter_mut() {
            *c = 0.0;
        }
    }

    /// Oil is not lost to the grid's blurring: what thin threads of it gave up goes back into the drops.
    fn keep_oil(&mut self, before: f32) {
        let after: f32 = self.oil.iter().map(|o| o[0]).sum();
        if after <= 1e-3 || !before.is_finite() {
            return;
        }
        let k = (before / after).clamp(1.0, 1.04);
        for o in self.oil.iter_mut().filter(|o| o[0] > 0.45) {
            let a = (o[0] * k).min(1.3);
            let s = a / o[0];
            for v in o.iter_mut() {
                *v = (*v * s).min(4.0);
            }
        }
    }

    /// The water's dye at row `j` eased toward the night's (the reef's colours linger, thinning slowly).
    fn settle(&self, mut c: [f32; 4], j: usize, sun: f32, dt: f32) -> [f32; 4] {
        let goal = target(j as f32 / NY as f32, sun);
        let relax = [0.12, 0.2, 0.2, 0.0];
        let fade = [0.0, 0.0, 0.0, 0.08];
        for k in 0..4 {
            // (the yellow thins fastest, so the sunset's leavings don't brown the night)
            let rate = if c[k] > goal[k] && k < 3 {
                [0.04, 0.04, 0.2][k]
            } else {
                relax[k]
            };
            c[k] += (goal[k] - c[k]) * (rate * dt).min(1.0);
            c[k] *= 1.0 - fade[k] * dt;
            c[k] = crate::fin(c[k]).clamp(0.0, 4.0);
        }
        c
    }

    /// The oil's surface tension: a cell's oil drawn toward none or whole, so the drops keep a hard edge as
    /// they are carried; its dye kept in step with it. At dawn the hand wipes it thin.
    fn hold(&self, mut o: [f32; 4], dt: f32) -> [f32; 4] {
        let a = crate::fin(o[0]).clamp(0.0, 1.4);
        let (pull, wipe) = if self.wiping {
            (0.0, 1.0 - 0.9 * dt)
        } else {
            (a * (1.0 - a.min(1.0)) * (a - 0.45) * 12.0, 1.0)
        };
        let b = ((a + pull * dt) * wipe).clamp(0.0, 1.4);
        let keep = if a > 1e-4 { b / a } else { 0.0 };
        o[0] = b;
        for v in o.iter_mut().skip(1) {
            *v = crate::fin(*v * keep).clamp(0.0, 4.0);
        }
        o
    }

    /// Adds water dye `k` (0 cyan, 1 magenta, 2 yellow, 3 milk) around a place (fractions of the screen),
    /// `r` cells across.
    pub fn stain(&mut self, x: f32, y: f32, k: usize, amount: f32, r: f32) {
        if k > 3 {
            return;
        }
        let mut add = [0.0; 4];
        add[k] = amount;
        each_near(x, y, r, |i, q| {
            let c = &mut self.water[i];
            for (v, a) in c.iter_mut().zip(add) {
                *v = (*v + a * q).min(4.0);
            }
        });
    }

    /// Adds water dyed a tint (cyan, magenta, yellow) around a place: poured in, it takes the place of the
    /// water there, so the blue thins where a colour without it goes.
    pub fn tint(&mut self, x: f32, y: f32, tint: [f32; 3], amount: f32, r: f32) {
        let thin = (1.0 - tint[0]).clamp(0.0, 1.0) * 0.6;
        each_near(x, y, r, |i, q| {
            let c = &mut self.water[i];
            let a = (amount * q).min(1.0);
            c[0] *= 1.0 - thin * a;
            for k in 0..3 {
                c[k] = (c[k] + tint[k] * a).min(4.0);
            }
        });
    }

    /// Lays a drop of oil, dyed `tint` (cyan, magenta, yellow), around a place: `r` cells across. A dish
    /// holds only so much (`MOST_OIL`): past it, nothing more is poured.
    pub fn pour(&mut self, x: f32, y: f32, tint: [f32; 3], amount: f32, r: f32) {
        if self.oil_total > MOST_OIL {
            return;
        }
        let mut poured = 0.0;
        each_near(x, y, r, |i, q| {
            let o = &mut self.oil[i];
            let add = (amount * q).min(1.3 - o[0]).max(0.0);
            o[0] += add;
            poured += add;
            for k in 0..3 {
                o[k + 1] = (o[k + 1] + tint[k] * add).min(4.0);
            }
        });
        self.oil_total += poured;
    }

    /// The dye of the oil around a cell (its tint a unit of oil) and how much oil is there.
    pub fn oil_at(&self, x: f32, y: f32) -> (f32, [f32; 3]) {
        let o = sample(&self.oil, x * NX as f32 - 0.5, y * NY as f32 - 0.5);
        let a = o[0].max(1e-3);
        (o[0], [o[1] / a, o[2] / a, o[3] / a])
    }
}

/// Each cell near a place (fractions of the screen), within `r` cells, with its weight (a soft disc, hard
/// enough at the middle for oil to come out a whole drop).
fn each_near(x: f32, y: f32, r: f32, mut f: impl FnMut(usize, f32)) {
    if !x.is_finite() || !y.is_finite() || !r.is_finite() || r <= 0.0 {
        return;
    }
    let (cx, cy) = (x * NX as f32, y * NY as f32);
    let r = r.min(12.0);
    let reach = r.ceil() as i32 + 1;
    for dj in -reach..=reach {
        for di in -reach..=reach {
            let i = cx as i32 + di;
            let j = cy as i32 + dj;
            if i < 0 || j < 0 || i >= NX as i32 || j >= NY as i32 {
                continue;
            }
            let q = ((i as f32 + 0.5 - cx).powi(2) + (j as f32 + 0.5 - cy).powi(2)) / (r * r);
            if q < 1.6 {
                f(j as usize * NX + i as usize, (-q * q).exp());
            }
        }
    }
}

/// What the water's dyes tend to at depth `y` (0 the top, 1 the bottom) with the twilight `sun` left: the
/// night's deep blue (cyan with some magenta, more with depth), and at dusk the sunset's light let down near
/// the surface (magenta and yellow, the cyan thinned there so the two stay clean).
fn target(y: f32, sun: f32) -> [f32; 4] {
    let s = crate::water::SURFACE;
    let d = ((y - s) / (1.0 - s)).clamp(0.0, 1.0);
    let night = 1.0 - sun;
    let near = (1.0 - d / 0.45).max(0.0);
    let warm = sun * near * near;
    // (the sunset goes as a sunset does: the yellow first, then the rose, then the blue of the night)
    let cyan = (0.75 + 0.65 * d + 0.35 * night) * (1.0 - 0.92 * warm.sqrt());
    let magenta = 0.36 + 0.14 * d + 0.75 * warm.powf(0.7);
    let yellow = 0.03 + 1.1 * warm * warm;
    [cyan, magenta, yellow, 0.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_bounded_and_finite() {
        let mut d = Dye::new();
        for n in 0..2000 {
            d.stain(0.5, 0.2, n % 4, 3.0, 2.0);
            d.pour(0.4, 0.7, [0.0, 1.2, 0.2], 1.0, 3.0);
            d.crowd_at(0.4, 0.6);
            if n % 50 == 0 {
                d.swirl(0.5, 0.5, 20.0);
            }
            d.step(1.0 / 30.0, (1.0 - n as f32 / 300.0).max(0.0), 0.05, true);
        }
        let fine = |c: &[[f32; 4]]| {
            c.iter()
                .all(|c| c.iter().all(|v| v.is_finite() && (0.0..=4.0).contains(v)))
        };
        assert!(fine(&d.water) && fine(&d.oil));
        assert_eq!(d.cells().len(), 2 * NX * NY);
    }

    #[test]
    fn oil_keeps_to_drops_and_rises() {
        let mut d = Dye::new();
        d.pour(0.5, 0.7, [0.0, 1.0, 0.0], 1.0, 3.0);
        let before = d.oil.iter().map(|o| o[0]).sum::<f32>();
        for _ in 0..300 {
            d.step(1.0 / 30.0, 0.0, 0.0, true);
        }
        let after = d.oil.iter().map(|o| o[0]).sum::<f32>();
        // (most of it still there, and most of it in whole drops, not smeared thin)
        assert!(after > before * 0.7, "{before} {after}");
        let whole: f32 = d.oil.iter().map(|o| o[0]).filter(|a| *a >= 0.75).sum();
        assert!(whole > 0.6 * after, "{whole} {after}");
        // it rose: its middle is higher than where it was laid
        let (mut s, mut w) = (0.0, 0.0);
        for (k, o) in d.oil.iter().enumerate() {
            s += (k / NX) as f32 * o[0];
            w += o[0];
        }
        assert!(s / w < 0.7 * NY as f32 - 2.0, "{}", s / w);
    }
}
