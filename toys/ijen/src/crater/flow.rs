//! The crater's molten sulfur and its vents (`Crater`'s steps, split from `crater.rs` by what they do).

use super::*;

/// What a step of the flows adds up.
#[derive(Default)]
struct Sums {
    burning: f32,
    set: f32,
    quench: f32,
}

impl Crater {
    pub(super) fn vents_step(&mut self, dt: f32) {
        for v in &mut self.vents {
            v.age += dt;
            v.burst *= (-dt / 2.2).exp();
            if v.closing {
                v.open = (v.open - dt / 3.0).max(0.0);
            } else {
                v.open = (v.open + dt / 0.25).min(1.0);
            }
        }
        self.vents.retain(|v| !(v.closing && v.open <= 0.0));
        // now and then a vent flares by itself, as the gas comes in surges
        for k in 0..self.vents.len() {
            if self.rand() < 0.05 * dt && self.vents[k].open > 0.9 {
                let r = self.rand();
                self.vents[k].burst += 1.0 + 1.4 * r;
                self.heard.flared += 1;
            }
        }
        // each vent gives molten sulfur and gas
        for k in 0..self.vents.len() {
            let v = self.vents[k];
            let (i, j) = (v.x as usize, v.y as usize);
            if i >= NX || j >= NY {
                continue;
            }
            self.vent_gives(&v, i, j, dt);
            self.mound(v.strength(), i, j, dt);
            if self.on[0] && self.licks.len() < MAX_LICKS {
                self.jet(&v, dt);
            }
        }
    }

    /// A vent's molten sulfur and its gas.
    fn vent_gives(&mut self, v: &Vent, i: usize, j: usize, dt: f32) {
        let s = v.strength();
        let c = idx(i, j.min(NY - 1));
        let add = 2.2 * s * dt;
        let l = self.liquid[c];
        self.temp[c] = (self.temp[c] * l + VENT_T * add) / (l + add).max(1e-6);
        self.liquid[c] = l + add;
        for (di, dj, w) in [(0i32, -1i32, 0.6f32), (-1, -1, 0.2), (1, -1, 0.2)] {
            let (ii, jj) = (i as i32 + di, j as i32 + dj);
            if ii >= 0 && jj >= 0 && (ii as usize) < NX {
                self.plume[idx(ii as usize, jj as usize)] += 110.0 * s * w * dt;
            }
        }
    }

    /// Sulfur condensing from the gas round a vent: a yellow mound, built up to a height.
    fn mound(&mut self, s: f32, i: usize, j: usize, dt: f32) {
        for dj in -2i32..=4 {
            for di in -4i32..=4 {
                let (ii, jj) = (i as i32 + di, j as i32 + dj);
                let r2 = (di * di) as f32 + ((dj - 1) * (dj - 1)) as f32 * 1.5;
                if ii < 0 || jj < 0 || ii as usize >= NX || jj as usize >= NY || r2 > 17.0 {
                    continue;
                }
                let k = idx(ii as usize, jj as usize);
                let cap = 1.0 - r2 / 22.0;
                if self.crust[k] < cap {
                    self.crust[k] += 0.3 * s * dt;
                    self.crust_age[k] = self.crust_age[k].min(20.0);
                }
            }
        }
    }

    /// The jet's flame: tongues rising from the vent.
    fn jet(&mut self, v: &Vent, dt: f32) {
        let s = v.strength();
        let n = (s * 28.0 * dt + self.rand()) as usize;
        for _ in 0..n {
            let a = self.rand();
            let b = self.rand();
            let c = self.rand();
            // each tongue from one of the vent's cracks, not all from its centre
            let crack = (self.rand() - 0.5) * (self.rand() + 0.3) * 2.4;
            self.licks.push(Lick {
                x: v.x + crack,
                y: v.y - 1.5 - 2.0 * b * s.min(2.0),
                vx: (b - 0.5) * 4.0,
                vy: -(6.0 + 9.0 * c) * (0.6 + 0.4 * s.min(2.0)),
                age: 0.0,
                life: 0.3 + 0.45 * a * (0.6 + 0.4 * s.min(2.5)),
                size: 1.0 + 0.8 * b + 0.4 * v.burst.min(2.0),
                jet: 1.0,
            });
        }
    }

    /// The molten sulfur: each cell gives some of its liquid to its lower neighbours, as freely as its
    /// heat lets it; it cools, burns while hot and sets.
    pub(super) fn flow_step(&mut self, dt: f32) {
        self.flow.iter_mut().for_each(|x| *x = 0.0);
        self.flow_t.iter_mut().for_each(|x| *x = 0.0);
        for j in 0..NY {
            for i in 0..NX {
                self.spread(i, j);
            }
        }
        self.fire.clear();
        let mut sum = Sums::default();
        for c in 0..NX * NY {
            self.settle(c, dt, &mut sum);
        }
        // set sulfur ages; the old is carried off a little at a time, as the miners carry it
        for (a, c) in self.crust_age.iter_mut().zip(self.crust.iter_mut()) {
            *a = (*a + dt).min(99.0);
            if *a > 25.0 && *c > 0.0 {
                *c = (*c - 0.002 * dt).max(0.0);
            }
        }
        let fade = (-dt / 2.5).exp();
        self.bleed.iter_mut().for_each(|b| *b *= fade);
        self.burning = sum.burning;
        self.heard.set += sum.set;
        self.heard.quenched += sum.quench;
        if self.on[0] {
            self.flow_flames(dt);
        }
    }

    /// Where cell (i, j)'s liquid goes this step: to its lower neighbours, by how much lower.
    fn spread(&mut self, i: usize, j: usize) {
        let c = idx(i, j);
        let l = self.liquid[c];
        if l < 1e-4 {
            return;
        }
        let t = self.temp[c];
        let s = self.ground[c] + self.crust[c] + l;
        let mut drops = [(0usize, 0.0f32); 5];
        let mut n = 0;
        let mut total = 0.0;
        for (di, dj) in [(-1i32, 0i32), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            let (ii, jj) = (i as i32 + di, j as i32 + dj);
            if ii < 0 || ii as usize >= NX || jj as usize >= NY {
                continue;
            }
            let k = idx(ii as usize, jj as usize);
            let d = s - (self.ground[k] + self.crust[k] + self.liquid[k]);
            if d > 0.0 {
                drops[n] = (k, d);
                n += 1;
                total += d;
            }
        }
        if n == 0 {
            return;
        }
        let moving = (l * runs(t) * (total * 0.6).min(1.0)).min(l * 0.9);
        let mut steepest = (u16::MAX, 0.0);
        for &(k, d) in &drops[..n] {
            if d > steepest.1 {
                steepest = (k as u16, d);
            }
            let m = moving * d / total;
            self.flow[k] += m;
            self.flow_t[k] += m * t;
        }
        self.flow[c] -= moving;
        self.flow_t[c] -= moving * t;
        self.down[c] = steepest.0;
    }

    /// Cell `c` after its liquid has come and gone: quenched in the lake, or cooled, burnt and set.
    fn settle(&mut self, c: usize, dt: f32, sum: &mut Sums) {
        let l = self.liquid[c];
        let nl = (l + self.flow[c]).max(0.0);
        if nl < 1e-4 {
            self.liquid[c] = 0.0;
            self.temp[c] = AIR_T;
            return;
        }
        let heat = self.temp[c] * l + self.flow_t[c];
        let mut t = (heat / nl).clamp(AIR_T, 600.0);
        let mut l = nl;
        let (u, v) = uv(c % NX, c / NX);
        let lake = region(u, v) == Region::Lake;
        if lake && v - shore(u) < 2.5 / NY as f32 {
            // just over the shore it runs on a moment, red in the shallows, hissing and steaming as it goes
            let q = l * (1.0 - (-2.5 * dt).exp());
            sum.quench += q;
            self.bleed[c % NX] += q;
            self.plume[c] += q * 4.0;
            self.liquid[c] = l - q;
            self.temp[c] = (AIR_T + (t - AIR_T) * (-1.5 * dt).exp()).max(SETS + 90.0);
            return;
        }
        if lake {
            // into the acid lake: quenched at once, a hiss and a puff of steam
            sum.quench += l;
            self.plume[c] += l * 3.0;
            self.bleed[c % NX] += l;
            self.liquid[c] = 0.0;
            self.temp[c] = AIR_T;
            return;
        }
        let on_fire = self.on[0] && t > BURNS;
        // it cools, faster thin; burning keeps it hot while its fuel lasts
        let k = 0.075 * (1.0 + 0.3 / (l + 0.15)) * if on_fire { 0.3 } else { 1.0 };
        t = AIR_T + (t - AIR_T) * (-k * dt).exp();
        if on_fire {
            let b = l * 0.05 * dt;
            l -= b;
            sum.burning += l.min(1.5);
            if self.fire.len() < self.fire.capacity() {
                self.fire.push(c as u16);
            }
            self.plume[c] += b * 6.0;
        }
        if self.on[1] {
            if t < SETS + 3.0 {
                // it sets: the liquid becomes rock
                let s = l.min(l * 0.5 + 0.02);
                self.crust[c] += s;
                self.crust_age[c] = 0.0;
                l -= s;
                sum.set += s;
            }
        } else {
            t = t.max(SETS + 30.0);
        }
        self.liquid[c] = l;
        self.temp[c] = t;
    }

    /// The burning flow's own small flames.
    fn flow_flames(&mut self, dt: f32) {
        let n = ((self.fire.len() as f32 * 3.0 * dt + self.rand()) as usize).min(40);
        for _ in 0..n {
            if self.fire.is_empty() || self.licks.len() >= MAX_LICKS {
                break;
            }
            let pick = (self.rand() * self.fire.len() as f32) as usize % self.fire.len();
            let c = self.fire[pick] as usize;
            if self.liquid[c] <= 0.05 {
                continue;
            }
            let (a, b) = (self.rand(), self.rand());
            let l = self.liquid[c];
            self.licks.push(Lick {
                x: (c % NX) as f32 + a,
                y: (c / NX) as f32 + b,
                vx: (b - 0.5) * 2.0,
                vy: -(4.0 + 6.0 * a),
                age: 0.0,
                life: 0.3 + 0.5 * b,
                size: 1.0 + 0.9 * l.min(1.0),
                jet: 0.0,
            });
        }
    }
}
