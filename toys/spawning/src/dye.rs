//! The dyes in the projector's dish: water coloured with food colouring, swirled by the lamp's heat and
//! a hand, and what each colour is here: blue for the depth and the night, rose and amber for the sunset's
//! light on the water near the surface, rose again where the reef's spawn colours it, and white where the
//! sperm clouds the surface. A coarse grid on the CPU (`Field`), advected each frame along a slow stirring
//! flow; the water's shader (`water.wgsl`) filters the lamp's light through it.

pub const NX: usize = 36;
pub const NY: usize = 78;

pub struct Dye {
    pub cells: Vec<[f32; 4]>,
    spare: Vec<[f32; 4]>,
    t: f32,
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

impl Dye {
    pub fn new() -> Dye {
        let mut d = Dye {
            cells: vec![[0.0; 4]; NX * NY],
            spare: vec![[0.0; 4]; NX * NY],
            t: 0.0,
        };
        for j in 0..NY {
            for i in 0..NX {
                d.cells[j * NX + i] = d.target(j as f32 / NY as f32, 1.0);
            }
        }
        d
    }

    /// What each dye tends to at depth `y` (0 the top, 1 the bottom) with the twilight `sun` left.
    fn target(&self, y: f32, sun: f32) -> [f32; 4] {
        let night = 1.0 - sun;
        let near = (1.0 - y / 0.6).max(0.0);
        let blue = (0.55 + 0.85 * y + 0.95 * night - sun * 0.75 * near).max(0.05);
        let rose = 0.12 + 0.22 * night * (1.0 - y) + sun * 1.0 * near * near;
        let top = (1.0 - y / 0.36).max(0.0);
        let amber = sun * 1.4 * top * top;
        [blue, rose, amber, 0.0]
    }

    /// The stirring flow at a cell (cells a second): a few slow overturning eddies, the lamp's heat lifting
    /// the middle, and the wind along the surface.
    fn flow(&self, x: f32, y: f32, wind: f32) -> (f32, f32) {
        let t = self.t;
        let (u, v) = (x / NX as f32, y / NY as f32);
        let a = std::f32::consts::TAU * (u * 1.3 + t * 0.011);
        let b = std::f32::consts::TAU * (v * 2.1 - t * 0.007);
        let c = std::f32::consts::TAU * (u * 2.7 - v * 1.4 + t * 0.017);
        // ψ = sin a · sin b · 1.0 + 0.45 sin c; u = ∂ψ/∂y, v = −∂ψ/∂x (in cells)
        let dpsi_dv = a.sin() * b.cos() * std::f32::consts::TAU * 2.1
            + 0.45 * c.cos() * -std::f32::consts::TAU * 1.4;
        let dpsi_du = a.cos() * b.sin() * std::f32::consts::TAU * 1.3
            + 0.45 * c.cos() * std::f32::consts::TAU * 2.7;
        let k = 0.085;
        let lift = -0.35 * (-((u - 0.5) * (u - 0.5)) / 0.03).exp();
        let surf = (1.0 - v / 0.2).max(0.0);
        (
            dpsi_dv * k + wind * NX as f32 * surf,
            -dpsi_du * k * (NY as f32 / NX as f32) * 0.5 + lift,
        )
    }

    /// One step: `sun` the twilight left, `wind` the surface's drift (fractions a second).
    pub fn step(&mut self, dt: f32, sun: f32, wind: f32, motion: bool) {
        let dt = dt.clamp(0.0, 0.1);
        if motion {
            self.t += dt;
        }
        let relax = [0.12, 0.25, 0.3, 0.0];
        let fade = [0.0, 0.0, 0.0, 0.08];
        for j in 0..NY {
            for i in 0..NX {
                let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
                let (u, v) = if motion {
                    self.flow(x, y, wind)
                } else {
                    (0.0, 0.0)
                };
                let mut c = sample(&self.cells, x - 0.5 - u * dt, y - 0.5 - v * dt);
                let goal = self.target(j as f32 / NY as f32, sun);
                for k in 0..4 {
                    // (the spawn's rose lingers: it thins slowly back to the sunset's)
                    let rate = if (k == 1 || k == 2) && c[k] > goal[k] {
                        0.05
                    } else {
                        relax[k]
                    };
                    c[k] += (goal[k] - c[k]) * (rate * dt).min(1.0);
                    c[k] *= 1.0 - fade[k] * dt;
                    c[k] = crate::fin(c[k]).clamp(0.0, 4.0);
                }
                self.spare[j * NX + i] = c;
            }
        }
        std::mem::swap(&mut self.cells, &mut self.spare);
    }

    /// Adds dye `k` around a place (fractions of the screen), `r` cells across.
    pub fn stain(&mut self, x: f32, y: f32, k: usize, amount: f32, r: f32) {
        if !x.is_finite() || !y.is_finite() || !amount.is_finite() || k > 3 {
            return;
        }
        let (cx, cy) = (x * NX as f32, y * NY as f32);
        let reach = r.ceil() as i32 + 1;
        for dj in -reach..=reach {
            for di in -reach..=reach {
                let i = cx as i32 + di;
                let j = cy as i32 + dj;
                if i < 0 || j < 0 || i >= NX as i32 || j >= NY as i32 {
                    continue;
                }
                let q = ((i as f32 + 0.5 - cx).powi(2) + (j as f32 + 0.5 - cy).powi(2)) / (r * r);
                let c = &mut self.cells[j as usize * NX + i as usize][k];
                *c = (*c + amount * (-q).exp()).min(4.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_bounded_and_finite() {
        let mut d = Dye::new();
        for n in 0..2000 {
            d.stain(0.5, 0.2, n % 4, 3.0, 2.0);
            d.step(1.0 / 30.0, (1.0 - n as f32 / 300.0).max(0.0), 0.05, true);
        }
        assert!(d
            .cells
            .iter()
            .all(|c| c.iter().all(|v| v.is_finite() && (0.0..=4.0).contains(v))));
    }
}
