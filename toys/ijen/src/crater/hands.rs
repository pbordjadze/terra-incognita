//! What a finger does to the crater: a tap opens a vent or breaks set sulfur.

use super::*;

impl Crater {
    /// The cell under a point (fractions of the picture), if inside.
    pub fn cell(u: f32, v: f32) -> Option<(usize, usize)> {
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return None;
        }
        Some(((u * NX as f32) as usize, (v * NY as f32) as usize))
    }

    /// How much set sulfur lies about a point (cells near it, the most).
    pub fn crust_near(&self, u: f32, v: f32) -> f32 {
        let Some((i, j)) = Crater::cell(u, v) else {
            return 0.0;
        };
        let mut m: f32 = 0.0;
        for dj in -1i32..=1 {
            for di in -1i32..=1 {
                let (ii, jj) = (i as i32 + di, j as i32 + dj);
                if ii >= 0 && jj >= 0 && (ii as usize) < NX && (jj as usize) < NY {
                    m = m.max(self.crust[idx(ii as usize, jj as usize)]);
                }
            }
        }
        m
    }

    /// A tap: on set sulfur it breaks it; elsewhere it opens a vent on the rock nearest. Returns true for a
    /// break.
    pub fn tap(&mut self, u: f32, v: f32) -> bool {
        if !u.is_finite() || !v.is_finite() {
            return false;
        }
        let u = u.clamp(0.02, 0.98);
        if region(u, v) == Region::Rock && self.crust_near(u, v) > 0.35 {
            self.break_at(u, v);
            return true;
        }
        // on the rock, between the rim's foot and a little above the shore
        let top = rim(u) + 0.12;
        let bottom = shore(u) - 0.08;
        let v = v.clamp(top, bottom);
        self.open_at(u, v);
        false
    }

    fn open_at(&mut self, u: f32, v: f32) {
        let (x, y) = (u * NX as f32, v * NY as f32);
        // a vent already there just blows harder
        if let Some(vt) = self
            .vents
            .iter_mut()
            .find(|vt| !vt.closing && (vt.x - x).hypot(vt.y - y) < 3.0)
        {
            vt.burst = (vt.burst + 2.0).min(4.0);
            self.heard.opened += 1;
            return;
        }
        let live = self.vents.iter().filter(|v| !v.closing).count();
        if live >= MAX_VENTS {
            // the oldest a finger opened closes (or else the oldest)
            let k = self
                .vents
                .iter()
                .position(|v| v.new && !v.closing)
                .or_else(|| self.vents.iter().position(|v| !v.closing));
            if let Some(k) = k {
                self.vents[k].closing = true;
            }
        }
        if self.vents.len() >= MAX_VENTS + 4 {
            self.vents.remove(0);
        }
        let rate = 0.7 + 0.3 * self.rand();
        // breathing in, at first
        let phase = 1.3 + 0.3 * self.rand();
        self.vents.push(Vent {
            x,
            y,
            rate,
            burst: 2.6,
            age: 0.0,
            open: 0.0,
            closing: false,
            new: true,
            phase,
        });
        // what was set over it is lifted off
        if let Some((i, j)) = Crater::cell(u, v) {
            self.crust[idx(i, j)] *= 0.3;
        }
        self.heard.opened += 1;
    }

    fn break_at(&mut self, u: f32, v: f32) {
        let (x, y) = (u * NX as f32, v * NY as f32);
        let mut broken = 0.0;
        for dj in -3i32..=3 {
            for di in -3i32..=3 {
                let (ii, jj) = (x as i32 + di, y as i32 + dj);
                if ii < 0 || jj < 0 || ii as usize >= NX || jj as usize >= NY {
                    continue;
                }
                let d = ((di * di + dj * dj) as f32).sqrt();
                if d > 3.2 {
                    continue;
                }
                let c = idx(ii as usize, jj as usize);
                let take = self.crust[c] * (1.0 - d / 4.0).clamp(0.2, 0.9);
                self.crust[c] -= take;
                broken += take;
            }
        }
        let n = ((broken * 4.0) as usize).clamp(8, 24);
        for _ in 0..n {
            if self.chips.len() >= MAX_CHIPS {
                break;
            }
            let (a, b, c) = (self.rand(), self.rand(), self.rand());
            let ang = std::f32::consts::PI * (1.1 + 0.8 * a);
            let sp = 10.0 + 18.0 * b;
            self.chips.push(Chip {
                x: x + (b - 0.5) * 3.0,
                y: y + (c - 0.5) * 2.0,
                vx: ang.cos() * sp,
                vy: ang.sin() * sp,
                age: 0.0,
                life: 0.5 + 0.5 * c,
                size: 0.5 + 0.7 * a,
            });
        }
        self.heard.broke += 1;
    }

    /// The most set sulfur's place (fractions), to tap it.
    pub fn most_crust(&self) -> Option<(f32, f32)> {
        let mut best = (0.4, None);
        for j in 0..NY {
            for i in 0..NX {
                // (the cheap tests first: the region's edges are sines)
                let c = self.crust[idx(i, j)];
                if c <= best.0 || self.liquid[idx(i, j)] >= 0.05 {
                    continue;
                }
                let (u, v) = uv(i, j);
                if region(u, v) == Region::Rock && (0.1..0.9).contains(&u) {
                    best = (c, Some((u, v)));
                }
            }
        }
        best.1
    }
}
