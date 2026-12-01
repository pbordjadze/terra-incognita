//! Pozemok: the dry snow the wind drives low over the black ice in little wisps, never settling on ice
//! this smooth. Each wisp is white, so the plate keeps one faint image of it at every opening of the disc:
//! dotted threads across the dark field, all leaning one way, the wind made visible.

use crate::lake::{Rng, View};
use crate::shot::Shot;

const N: usize = 46;

pub struct Snow {
    wisps: Vec<[f32; 3]>,
    rng: Rng,
    t: f32,
}

impl Snow {
    pub fn new(seed: u32) -> Snow {
        let mut rng = Rng(seed | 1);
        let wisps = (0..N)
            .map(|_| {
                let z = 4.0 + 50.0 * rng.f().powi(2);
                [rng.range(-0.8, 0.8) * (z + 4.0), z, rng.f()]
            })
            .collect();
        Snow { wisps, rng, t: 0.0 }
    }

    /// The wind's push now (m/s, along x and z): from the left and a little toward the camera, in gusts.
    fn wind(&self) -> [f32; 2] {
        let gust = 0.55 + 0.45 * (self.t * 0.37).sin() * (self.t * 0.13 + 1.0).sin();
        [3.2 * gust, -0.7 * gust]
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        let w = self.wind();
        for p in self.wisps.iter_mut() {
            let k = 0.6 + 0.8 * p[2];
            p[0] += w[0] * k * dt;
            p[1] += w[1] * k * dt;
            let half = 0.85 * (p[1] + 4.0);
            if p[0] > half || p[1] < 2.5 {
                let z = 4.0 + 50.0 * self.rng.f().powi(2);
                *p = [-0.85 * (z + 4.0), z, self.rng.f()];
            }
        }
    }

    pub fn expose(&self, s: &mut Shot, v: &View) {
        let w = self.wind();
        for (i, p) in self.wisps.iter().enumerate() {
            let Some((c, z)) = v.project([p[0], 0.04, p[1]]) else {
                continue;
            };
            // a wisp is a little drawn out along the wind
            let len = 0.12 + 0.1 * p[2];
            let Some((b, _)) = v.project([p[0] - w[0] * len * 0.3, 0.04, p[1] - w[1] * len * 0.3])
            else {
                continue;
            };
            let r = v.px(0.03 + 0.03 * p[2], z).max(0.6 * v.ppp);
            let lum = 0.13 * (1.0 - z / 70.0).max(0.0) * (0.6 + 0.8 * crate::lake::h(i as u32));
            s.line(c, b, r, r * 0.8, lum);
        }
    }
}
