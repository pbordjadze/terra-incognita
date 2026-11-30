//! The clouds and the fog, as Norstein made fog: sheets of tracing paper on the glass (SOURCES.md › The
//! style). Bands of fog on the far glass are slid sideways a little each drawing, at different speeds and in
//! different directions, so the air seems to move round the ridges. The clouds come up out of the valley
//! riding the updraft on the face, pour over the lip and stream away over the plateau; as each comes over
//! the top it is lifted toward the camera, so it covers more and veils what is under it more. A near wisp or
//! two crosses the front glass. Pieces are torn, never cut, and their layers overlap so the cores are whiter.

use crate::air::{self, noise, Rng};
use crate::cuts::{outline, Cuts, Look, PAPER};
use crate::stand::View;
use crate::water;

#[derive(Clone, Copy)]
struct Cloud {
    /// world position (m) on the cloud glass, its size (m), lift (0 on the glass, 1 against the next)
    p: [f32; 2],
    size: f32,
    lift: f32,
    seed: f32,
    /// the parts torn for it: offsets (fractions of size) and scales
    parts: [[f32; 3]; 3],
}

#[derive(Clone, Copy)]
struct Band {
    /// height (fraction of the screen), slide (px a second at a strength of 1), position (px)
    y: f32,
    speed: f32,
    x: f32,
    seed: f32,
}

pub struct Sky {
    clouds: Vec<Cloud>,
    bands: [Band; 4],
    wisps: [Band; 2],
    /// the valley's cloud the wall sinks into, slow, low on the front glass
    low: [Band; 4],
    rng: Rng,
    owed: f32,
    pub on_updraft: bool,
}

const MAX_CLOUDS: usize = 10;

impl Sky {
    pub fn new(seed: u32) -> Sky {
        let mut rng = Rng(seed | 1);
        let band = |rng: &mut Rng, y: f32, speed: f32| Band {
            y,
            speed,
            x: rng.f() * 400.0,
            seed: rng.f() * 50.0,
        };
        let bands = [
            band(&mut rng, 0.43, 9.0),
            band(&mut rng, 0.52, -6.0),
            band(&mut rng, 0.17, 12.0),
            band(&mut rng, 0.28, -4.0),
        ];
        let wisps = [band(&mut rng, 0.22, 40.0), band(&mut rng, 0.34, 55.0)];
        let low = [
            band(&mut rng, 0.86, 7.0),
            band(&mut rng, 0.95, -5.0),
            band(&mut rng, 0.78, 4.0),
            band(&mut rng, 1.02, -3.0),
        ];
        let mut s = Sky {
            clouds: Vec::with_capacity(MAX_CLOUDS),
            bands,
            wisps,
            low,
            rng,
            owed: 0.0,
            on_updraft: true,
        };
        // the sky already full of cloud at the first frame: run it a while
        for _ in 0..(40 * 30) {
            s.step(1.0 / 30.0, 1.0, 0.0);
        }
        s
    }

    fn spawn(&mut self) {
        let r = &mut self.rng;
        let size = 5.0 + 6.0 * r.f();
        let mut parts = [[0.0; 3]; 3];
        for p in parts.iter_mut() {
            *p = [r.s() * 0.45, r.s() * 0.25, 0.6 + 0.5 * r.f()];
        }
        // from the valley under the face, or (without the updraft) drifting in from the left
        let p = if self.on_updraft {
            [-12.0 + 10.0 * r.f(), water::BELOW - size]
        } else {
            [water::LEFT - size, -30.0 + 50.0 * r.f()]
        };
        self.clouds.push(Cloud {
            p,
            size,
            lift: 0.0,
            seed: r.f() * 100.0,
            parts,
        });
    }

    pub fn step(&mut self, dt: f32, gust: f32, t: f32) {
        self.owed += dt * 0.55 * gust.max(0.2);
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            if self.clouds.len() < MAX_CLOUDS {
                self.spawn();
            }
        }
        let up = self.on_updraft;
        self.clouds.retain_mut(|c| {
            // a cloud moves with the air at its middle, slower than a drop does (it is the air)
            let w = air::wind(c.p, gust, t, up);
            c.p[0] += w[0] * dt * 0.45;
            c.p[1] += w[1] * dt * 0.45;
            if air::solid(c.p) {
                c.p[0] = c.p[0].min(air::face(c.p[1]) - 0.5);
            }
            // lifted toward the camera as it comes over the top
            let want = if c.p[1] > -2.0 && c.p[0] > -6.0 {
                1.0
            } else {
                0.25
            };
            c.lift += (want - c.lift) * (dt / 2.5).min(1.0);
            c.p[0] < water::RIGHT + c.size * 2.0 && c.p[1] < water::ABOVE + c.size * 2.0
        });
        for b in self.bands.iter_mut() {
            b.x += b.speed * dt * (0.5 + 0.5 * gust);
        }
        for b in self.wisps.iter_mut() {
            b.x += b.speed * dt * gust;
        }
        for b in self.low.iter_mut() {
            b.x += b.speed * dt * (0.4 + 0.6 * gust);
        }
    }

    /// Under glass 1: the fog bands, each a long strip of tracing paper slid sideways.
    pub fn bands(&self, c: &mut Cuts, v: &View, _frame: u32) {
        for (i, b) in self.bands.iter().enumerate() {
            let y = b.y * v.h;
            let len = 0.9 * v.w;
            let period = v.w + len;
            let x0 = (b.x * v.k).rem_euclid(period) - len;
            let ctr = [x0 + len * 0.5, y];
            let rim = outline(
                ctr,
                len * 0.5,
                1.0,
                0.045 * v.h / (len * 0.5),
                0.5,
                b.seed,
                90,
            );
            let look = Look::new([0.55, 0.0, 0.0, 0.9], 10.0 * v.k, PAPER, i as f32);
            c.blob(ctr, &rim, &look);
        }
    }

    /// Under glass 2: the clouds coming up the face and over.
    pub fn clouds(&self, c: &mut Cuts, v: &View, _frame: u32) {
        for cl in self.clouds.iter() {
            for (j, part) in cl.parts.iter().enumerate() {
                let q = [cl.p[0] + part[0] * cl.size, cl.p[1] + part[1] * cl.size];
                let ctr = v.at(2, q);
                // lifted nearer the camera, it covers more
                let r = cl.size * part[2] * v.s * 0.5 * (1.0 + 0.35 * cl.lift);
                let rim = outline(ctr, r, 1.5, 0.7, 0.5, cl.seed + j as f32 * 11.0, 72);
                let look = Look::new(
                    [cl.lift, 0.0, 0.0, 0.5],
                    (6.0 + 18.0 * cl.lift) * v.k,
                    PAPER,
                    cl.seed,
                );
                c.blob(ctr, &rim, &look);
            }
        }
        // the valley's cloud sea, filling the bottom of the view
        for i in 0..5 {
            let fi = i as f32;
            let x = (fi * 0.27 - 0.1) * v.w + v.cam * 0.8;
            let ctr = [x, v.h * (0.9 + 0.04 * (fi * 1.7).sin())];
            let rim = outline(ctr, 0.3 * v.w, 1.4, 0.55, 0.45, fi * 5.0, 72);
            let look = Look::new([0.8, 0.0, 0.0, 0.9], 20.0 * v.k, PAPER, 20.0 + fi);
            c.blob(ctr, &rim, &look);
        }
    }

    /// Under glass 3: a near wisp or two crossing quickly.
    pub fn mist(&self, c: &mut Cuts, v: &View, _frame: u32) {
        for (i, b) in self.wisps.iter().enumerate() {
            let len = 0.7 * v.w;
            let period = v.w * 3.0 + len;
            let x0 = (b.x * v.k).rem_euclid(period) - len;
            let ctr = [x0 + len * 0.5, b.y * v.h];
            let rim = outline(ctr, len * 0.5, 1.0, 0.25, 0.55, b.seed, 72);
            let look = Look::new([0.9, 0.0, 0.0, 0.6], 24.0 * v.k, PAPER, 30.0 + i as f32);
            c.blob(ctr, &rim, &look);
        }
        // the valley's cloud: long torn sheets over the wall's foot, two layers where they overlap
        for (i, b) in self.low.iter().enumerate() {
            let len = 1.3 * v.w;
            let period = v.w + len;
            let x0 = (b.x * v.k).rem_euclid(period) - len * 0.5;
            let look = Look::new([0.55, 0.0, 0.0, 1.0], 26.0 * v.k, PAPER, 40.0 + i as f32);
            for x in [x0, x0 - period] {
                // a sheet torn into billows: overlapping pieces along it, their tops at different heights
                for j in 0..5 {
                    let u = j as f32 / 4.0;
                    let r = len * (0.16 + 0.06 * noise(b.seed, j as f32));
                    let ctr = [
                        x + len * u - v.w * 0.15,
                        b.y * v.h + (noise(j as f32, b.seed) - 0.5) * 0.05 * v.h,
                    ];
                    let rim = outline(ctr, r, 1.0, 0.45, 0.6, b.seed + j as f32 * 3.0, 40);
                    c.blob(ctr, &rim, &look);
                }
            }
        }
    }
}
