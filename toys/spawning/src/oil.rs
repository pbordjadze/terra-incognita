//! The oil in the dish: drops of oil floating in the dyed water, as in a liquid light show's clock glass.
//! Oil and water don't mix, and the oil's surface tension holds each drop round: a drop is a disc that the
//! water's flow carries, that rises slowly (oil is lighter), that presses against its neighbours without
//! mixing with them (a meniscus between them), and that runs into one with a neighbour it is pushed deep into.
//! Each is dyed (cyan, magenta, yellow), so the colours are cells that push each other about.
//!
//! Drops are kept as a list (`Blob`) and laid onto two grids for the shader each frame (`splat`): `geo`, the
//! signed distance (cells) to the nearest drop's edge, to the next nearest, and the drop's thickness there
//! (its lens); `ink`, the drops' dye there and how much of it.

use crate::dye::{NX, NY};

/// The most drops in the dish at once (past it, a new one runs into its nearest neighbour).
pub const MOST: usize = 150;
/// The most oil in the dish (cells²): past it the hand draws a little off every drop.
const MOST_AREA: f32 = (NX * NY) as f32 * 0.16;
/// How fast a drop of three cells' radius rises (cells a second), and how hard the bundles push it aside.
const BUOY: f32 = 1.2;
const SHOVE: f32 = 2.2;
/// The largest drop (cells' radius).
const BIGGEST: f32 = 9.5;
/// Drops pressed this close (a fraction of their radii together) run into one.
const JOIN: f32 = 0.66;
/// How often two drops just touching run together (seconds).
const FUSE_S: f32 = 0.3;
/// How far from a drop its distance is written (cells past its edge).
const REACH: f32 = 2.0;

#[derive(Clone, Copy, Debug)]
pub struct Blob {
    /// where (cells) and how big (cells' radius), and the size it is growing or shrinking to
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub grow: f32,
    /// its dye: cyan, magenta, yellow
    pub tint: [f32; 3],
    pub age: f32,
    pub phase: f32,
}

pub struct Oil {
    pub blobs: Vec<Blob>,
    /// a cell's distance to the nearest drop's edge (cells, inside positive), to the next nearest's, and the
    /// nearest's thickness there (0..1)
    pub geo: Vec<[f32; 4]>,
    /// the drops' dye at a cell, summed by weight, and the weight
    pub ink: Vec<[f32; 4]>,
    /// the dawn: the hand wipes the oil away, drop by drop
    pub wiping: bool,
    poured: u32,
    /// seconds since two touching drops last ran together
    since_join: f32,
}

impl Default for Oil {
    fn default() -> Oil {
        Oil::new()
    }
}

fn mix_tint(a: [f32; 3], wa: f32, b: [f32; 3], wb: f32) -> [f32; 3] {
    let w = (wa + wb).max(1e-6);
    [
        (a[0] * wa + b[0] * wb) / w,
        (a[1] * wa + b[1] * wb) / w,
        (a[2] * wa + b[2] * wb) / w,
    ]
}

impl Oil {
    pub fn new() -> Oil {
        Oil {
            blobs: Vec::with_capacity(MOST + 1),
            geo: vec![[-REACH - 1.0, -REACH - 1.0, 0.0, 0.0]; NX * NY],
            ink: vec![[0.0; 4]; NX * NY],
            wiping: false,
            poured: 0,
            since_join: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.blobs.clear();
        self.poured = 0;
    }

    /// The oil in the dish (cells²).
    pub fn area(&self) -> f32 {
        self.blobs.iter().map(|b| b.r * b.r).sum::<f32>() * std::f32::consts::PI
    }

    /// A drop of oil dyed `tint`, `r` cells across, laid at a place (fractions of the screen); `bloom`, it
    /// opens from a speck. With the dish full of drops it runs into the nearest one instead.
    pub fn pour(&mut self, x: f32, y: f32, tint: [f32; 3], r: f32, bloom: bool) {
        if !x.is_finite() || !y.is_finite() || !r.is_finite() || tint.iter().any(|v| !v.is_finite())
        {
            return;
        }
        let (x, y) = (x.clamp(0.0, 1.0) * NX as f32, y.clamp(0.0, 1.0) * NY as f32);
        let r = r.clamp(0.4, BIGGEST);
        let tint = tint.map(|v| v.clamp(0.0, 2.5));
        if self.blobs.len() >= MOST {
            let near = self.blobs.iter_mut().min_by(|a, b| {
                let da = (a.x - x).powi(2) + (a.y - y).powi(2);
                let db = (b.x - x).powi(2) + (b.y - y).powi(2);
                da.total_cmp(&db)
            });
            if let Some(b) = near {
                b.tint = mix_tint(b.tint, b.grow * b.grow, tint, r * r);
                b.grow = (b.grow * b.grow + r * r).sqrt().min(BIGGEST);
            }
            return;
        }
        self.poured = self.poured.wrapping_add(1);
        let phase = (self.poured as f32 * 2.399_963).rem_euclid(std::f32::consts::TAU);
        self.blobs.push(Blob {
            x,
            y,
            r: if bloom { 0.4 } else { r },
            grow: r,
            tint,
            age: 0.0,
            phase,
        });
    }

    /// A finger pressed on the glass at a place (fractions): the drops under it are pushed out from it.
    pub fn press(&mut self, x: f32, y: f32, strength: f32) {
        if !x.is_finite() || !y.is_finite() || !strength.is_finite() {
            return;
        }
        let (x, y) = (x * NX as f32, y * NY as f32);
        for b in self.blobs.iter_mut() {
            let (dx, dy) = (b.x - x, b.y - y);
            let d = (dx * dx + dy * dy).sqrt().max(0.5);
            let reach = 9.0 + b.r;
            if d < reach {
                let push = strength.clamp(0.0, 4.0) * (1.0 - d / reach) * 3.0;
                b.x += dx / d * push;
                b.y += dy / d * push;
            }
        }
    }

    /// One step: each drop carried by the water's flow at it (`flow`, cells a second), shouldered by the
    /// rising bundles (`shove`, their crowd's slope), rising, held under the surface (`top`, cells), then
    /// pressed apart from its neighbours.
    pub fn step(
        &mut self,
        dt: f32,
        top: f32,
        flow: &dyn Fn(f32, f32) -> (f32, f32),
        shove: &dyn Fn(f32, f32) -> (f32, f32),
    ) {
        let dt = dt.clamp(0.0, 0.1);
        let full = self.area() > MOST_AREA;
        for b in self.blobs.iter_mut() {
            b.age += dt;
            if self.wiping {
                b.grow *= 1.0 - 0.3 * dt;
            } else if full {
                b.grow *= 1.0 - 0.04 * dt;
            }
            b.r += (b.grow - b.r) * (dt * 1.3).min(1.0);
            let (u, v) = flow(b.x, b.y);
            let (gx, gy) = shove(b.x, b.y);
            let rise =
                BUOY * (0.55 + 0.15 * b.r.min(6.0)) * ((b.y - top - b.r) / 2.0).clamp(0.0, 1.0);
            let wob = (b.age * 0.9 + b.phase).sin() * 0.35;
            b.x += (u - gx * SHOVE + wob) * dt;
            b.y += (v - rise - gy * SHOVE) * dt;
            b.x = crate::fin(b.x).clamp(b.r * 0.5, NX as f32 - b.r * 0.5);
            b.y = crate::fin(b.y).clamp(top + b.r * 0.85, NY as f32 - b.r);
        }
        self.blobs.retain(|b| b.grow > 0.3 || b.r > 0.3);
        self.part(dt);
    }

    /// Drops pressed together part to their touching, the smaller moving more; a pair pushed deep into
    /// each other runs into one (one pair a step), their dyes mixed.
    fn part(&mut self, dt: f32) {
        let n = self.blobs.len();
        let k = (dt * 5.0).min(1.0);
        let mut join: Option<(usize, usize)> = None;
        self.since_join += dt;
        // (now and then two that touch run together, as oil drops do, while they are not yet large)
        let fuse = self.since_join >= FUSE_S && !self.wiping;
        for i in 0..n {
            for j in (i + 1)..n {
                let (a, b) = (self.blobs[i], self.blobs[j]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let d = (dx * dx + dy * dy).sqrt();
                let touch = (a.r + b.r) * 0.93;
                if d >= touch {
                    continue;
                }
                let deep = d < JOIN * (a.r + b.r);
                let small = a.r.max(b.r) < 5.5 && d < 0.9 * (a.r + b.r);
                if (deep || (fuse && small)) && join.is_none() && !self.wiping {
                    join = Some((i, j));
                    continue;
                }
                let (nx, ny) = if d > 1e-4 {
                    (dx / d, dy / d)
                } else {
                    (1.0, 0.0)
                };
                let push = (touch - d) * k;
                let (wa, wb) = (a.r * a.r, b.r * b.r);
                let sa = wb / (wa + wb).max(1e-6);
                self.blobs[i].x -= nx * push * sa;
                self.blobs[i].y -= ny * push * sa;
                self.blobs[j].x += nx * push * (1.0 - sa);
                self.blobs[j].y += ny * push * (1.0 - sa);
            }
        }
        if let Some((i, j)) = join {
            self.since_join = 0.0;
            let b = self.blobs.remove(j);
            let a = &mut self.blobs[i];
            let (wa, wb) = (a.r * a.r, b.r * b.r);
            let w = (wa + wb).max(1e-6);
            a.x = (a.x * wa + b.x * wb) / w;
            a.y = (a.y * wa + b.y * wb) / w;
            a.tint = mix_tint(a.tint, wa, b.tint, wb);
            a.r = w.sqrt().min(BIGGEST);
            a.grow = (a.grow * a.grow + b.grow * b.grow).sqrt().min(BIGGEST);
        }
    }

    /// The drops laid onto the grids for the shader.
    pub fn splat(&mut self) {
        let far = -REACH - 1.0;
        self.geo.fill([far, far, 0.0, 0.0]);
        self.ink.fill([0.0; 4]);
        for b in &self.blobs {
            if b.r < 0.25 {
                continue;
            }
            let reach = b.r + REACH;
            let (i0, i1) = (
                (b.x - reach).floor().max(0.0) as usize,
                ((b.x + reach).ceil() as usize).min(NX),
            );
            let (j0, j1) = (
                (b.y - reach).floor().max(0.0) as usize,
                ((b.y + reach).ceil() as usize).min(NY),
            );
            for j in j0..j1 {
                for i in i0..i1 {
                    let (dx, dy) = (i as f32 + 0.5 - b.x, j as f32 + 0.5 - b.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    let c = (b.r - d).max(-REACH);
                    let g = &mut self.geo[j * NX + i];
                    if c > g[0] {
                        g[1] = g[0];
                        g[0] = c;
                        g[2] = (1.0 - (d / b.r).powi(2)).max(0.0).sqrt();
                    } else if c > g[1] {
                        g[1] = c;
                    }
                    let w = ((c + 1.0) * 0.5).clamp(0.0, 1.0);
                    let w = w * w * (3.0 - 2.0 * w);
                    let o = &mut self.ink[j * NX + i];
                    for k in 0..3 {
                        o[k] += b.tint[k] * w;
                    }
                    o[3] += w;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_stay_round_apart_and_bounded() {
        let mut o = Oil::new();
        for n in 0..400 {
            let f = n as f32;
            o.pour(
                (f * 0.37).fract(),
                0.3 + (f * 0.61).fract() * 0.6,
                [0.0, 1.0, 0.3],
                1.5 + (f * 0.13).fract() * 3.0,
                n % 3 == 0,
            );
            o.press(0.5, 0.5, 2.0);
            o.step(1.0 / 30.0, 21.0, &|_, _| (0.5, -0.3), &|_, _| (0.0, 0.0));
            o.splat();
        }
        assert!(o.blobs.len() <= MOST);
        assert!(o
            .blobs
            .iter()
            .all(|b| b.x.is_finite() && b.y.is_finite() && b.r <= BIGGEST && b.y >= 21.0));
        assert!(o
            .geo
            .iter()
            .chain(o.ink.iter())
            .all(|g| g.iter().all(|v| v.is_finite())));
    }

    #[test]
    fn two_drops_pressed_together_part_or_run_into_one() {
        let mut o = Oil::new();
        // (large enough that touching alone doesn't run them together)
        o.pour(0.5, 0.5, [0.0, 1.0, 0.0], 6.0, false);
        o.pour(0.5 + 9.0 / NX as f32, 0.5, [0.0, 0.0, 1.0], 6.0, false);
        for _ in 0..30 {
            o.step(1.0 / 30.0, 0.0, &|_, _| (0.0, 0.0), &|_, _| (0.0, 0.0));
        }
        let (a, b) = (o.blobs[0], o.blobs[1]);
        let d = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
        assert!(d > (a.r + b.r) * 0.85, "{d}");
        // one pushed deep into the other runs into it, its dye mixed in
        o.pour(
            a.x / NX as f32,
            a.y / NY as f32,
            [1.0, 0.0, 0.0],
            3.0,
            false,
        );
        o.step(1.0 / 30.0, 0.0, &|_, _| (0.0, 0.0), &|_, _| (0.0, 0.0));
        assert_eq!(o.blobs.len(), 2);
        assert!(o.blobs.iter().any(|b| b.tint[0] > 0.1 && b.tint[1] > 0.1));
    }
}
