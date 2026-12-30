//! The small drawn pieces: the herring of the ball, the ones spilling through its gap, the stunned ones
//! spinning down until they are eaten, the ones the boil throws out of the water, and the fjord's wintering
//! school far below; the bubbles the orcas blow; the gulls on the water (one for every few fish eaten: the
//! round's count, kept in the scene); spray where a tail hits the surface; and the marks of what someone
//! just did: strokes round a flash, a star where a tail struck, filled the striker's way.
//!
//! Every piece is a function of the shared world and the shared clock (`Sea`, the keeper's), never of this
//! phone's own randomness, so two phones in one room show the same fish in the same places.

use crate::look::Cam;
use crate::sea::{self, Phase, Sea};
use std::f64::consts::TAU;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sprite {
    /// centre (px), half length and half height (px)
    pub at: [f32; 4],
    /// angle on the screen, kind, depth (0..1), glint
    pub k: [f32; 4],
    pub col: [f32; 4],
    /// kind's own: side (how broadside), fade, wing, world height
    pub x: [f32; 4],
}

pub const FISH: f32 = 0.0;
pub const BUBBLE: f32 = 1.0;
pub const GULL: f32 = 2.0;
pub const SPRAY: f32 = 3.0;
pub const RAYS: f32 = 4.0;
pub const FLYING: f32 = 5.0;
pub const STAR: f32 = 6.0;

/// The most pieces a frame draws.
pub const MOST: usize = 1400;

/// A number from a seed, the same everywhere: 0..1.
pub fn hash(n: u32) -> f64 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x as f64) / (u32::MAX as f64)
}

/// The pieces of this frame, laid out on the CPU (the vector reused).
pub struct Pieces {
    pub opaque: Vec<Sprite>,
    pub air: Vec<Sprite>,
}

impl Default for Pieces {
    fn default() -> Self {
        Pieces {
            opaque: Vec::with_capacity(MOST),
            air: Vec::with_capacity(MOST / 2),
        }
    }
}

/// Where the light comes from, across the screen (radians): up to the left.
const LAMP: f64 = 2.4;

impl Pieces {
    pub fn clear(&mut self) {
        self.opaque.clear();
        self.air.clear();
    }

    fn push(&mut self, s: Sprite, air: bool) {
        let v = if air { &mut self.air } else { &mut self.opaque };
        if v.len() < if air { MOST / 2 } else { MOST } {
            v.push(s);
        }
    }

    /// A herring at `p` heading `dir` (world), `spin` turning it about its length.
    fn fish(&mut self, cam: &Cam, p: [f64; 3], dir: [f64; 3], spin: f64, fade: f64) {
        let (at, sk, depth) = cam.screen(p);
        let v = Cam::view_of(dir);
        let across = (v[0] * v[0] + v[1] * v[1]).sqrt();
        // seen end on it is short; broadside, its full length (drawn 0.55 m long, larger than life)
        let len = 0.28 * sk * (0.25 + 0.75 * across);
        let ang = (-v[1]).atan2(v[0]);
        // its side shows as paper when it turns to the light
        let face = (ang - LAMP).cos() * spin.cos();
        let glint = face.abs().powi(6);
        self.push(
            Sprite {
                at: [
                    at[0] as f32,
                    at[1] as f32,
                    len.max(1.0) as f32,
                    (len * 0.3).max(0.6) as f32,
                ],
                k: [ang as f32, FISH, depth as f32, glint as f32],
                col: [0.72, 0.76, 0.78, 1.0],
                x: [across as f32, fade as f32, spin.sin() as f32, p[1] as f32],
            },
            false,
        );
    }

    /// The ball and the fish leaving it.
    pub fn school(&mut self, cam: &Cam, s: &Sea, now: f64) {
        let r = s.radius();
        let hh = s.half_height();
        let yb = s.depth(now);
        let n = s.school.max(0.0) as u32;
        let resting = if s.phase == Phase::Rest {
            sea::smooth((now - s.ended) / sea::REST)
        } else {
            0.0
        };
        let boil = s.boiling(now);
        for i in 0..(sea::SCHOOL as u32) {
            if i >= n {
                break;
            }
            let h1 = hash(i * 3 + 1);
            let h2 = hash(i * 3 + 2);
            let h3 = hash(i * 3 + 3);
            let az = h1 * TAU + now * (0.16 + 0.12 * h3 + 0.2 * s.dense);
            let el = (2.0 * h2 - 1.0).asin();
            let rad = h3.cbrt() * (0.96 + resting * 0.8);
            let wob = 0.25 * (now * 1.7 + i as f64).sin();
            let mut p = [
                (r * rad * el.cos() + wob) * az.cos(),
                yb + hh * rad * el.sin() + wob * 0.5,
                (r * rad * el.cos() + wob) * az.sin(),
            ];
            // the ball at the surface can go no higher
            p[1] = p[1].min(-0.2 - 0.3 * h2);
            let mut dir = [-az.sin(), 0.08 * (now + h1 * 9.0).sin(), az.cos()];
            let mut fade = 1.0;
            // fish near the gap spill out through it
            let off = sea::wrap(az - s.gap);
            if s.leak > 0.05 && off.abs() < 0.7 && h2 > 0.45 {
                let ph = (now * 0.22 + h1 * 7.0).fract();
                let out = ph * 16.0 * s.leak;
                let ca = s.gap.cos();
                let sa = s.gap.sin();
                p[0] += ca * out;
                p[2] += sa * out;
                p[1] -= out * 0.35 * h3;
                dir = [ca, -0.2, sa];
                fade = 1.0 - ph * ph;
            }
            // the boil throws some out of the water
            if boil > 0.0 && i % 4 == 0 {
                let ph = (now / 0.9 + h1).fract();
                let jump = (ph * std::f64::consts::PI).sin();
                if jump > 0.0 && h3 > 0.5 {
                    p[1] = jump * 2.6 * boil - 0.1;
                    dir = [az.cos() * 0.4, 1.0 - 2.0 * ph, az.sin() * 0.4];
                }
            }
            self.fish(cam, p, dir, (now * 3.0 + h2 * 9.0).sin() * 0.6, fade);
        }
    }

    /// The stunned fish of each slap, drifting out and down, spinning, until each is eaten.
    pub fn stunned(&mut self, cam: &Cam, s: &Sea, now: f64) {
        let r = s.radius();
        let yb = s.depth(now);
        for (k, eaten) in s.stunned(now) {
            let age = now - k.t;
            let (ca, sa) = (k.a.cos(), k.a.sin());
            for j in eaten..k.n {
                let h = hash(k.id.wrapping_mul(31).wrapping_add(j));
                let h2 = hash(k.id.wrapping_mul(57).wrapping_add(j * 7 + 3));
                let spread = (h - 0.5) * 1.4;
                let (cb, sb) = ((k.a + spread * 0.4).cos(), (k.a + spread * 0.4).sin());
                let out = r + 0.4 + 2.2 * (1.0 - (-age * 1.4).exp()) * (0.5 + h2);
                let p = [
                    cb * out + ca * 0.0,
                    yb + (h2 - 0.5) * 2.5 - 0.35 * age,
                    sb * out + sa * 0.0,
                ];
                let spin = age * (5.0 + 4.0 * h);
                self.fish(cam, p, [-sb, 0.3 * spin.sin(), cb], spin, 1.0);
            }
            // a puff of scales where each was taken
            if eaten > 0 {
                let since = age - sea::EAT_AFTER - (eaten - 1) as f64 * sea::EAT_EVERY;
                if (0.0..0.35).contains(&since) {
                    let p = [ca * (r + 1.2), yb, sa * (r + 1.2)];
                    self.rays(
                        cam,
                        p,
                        0.7 + since * 2.0,
                        1.0 - since / 0.35,
                        since / 0.35,
                        k.id,
                    );
                }
            }
        }
    }

    /// Strokes standing out round a point: a flash's gleam, a puff where a fish was taken.
    pub fn rays(&mut self, cam: &Cam, p: [f64; 3], radius: f64, a: f64, grow: f64, seed: u32) {
        let (at, sk, depth) = cam.screen(p);
        let rr = (radius * sk) as f32;
        self.push(
            Sprite {
                at: [at[0] as f32, at[1] as f32, rr, rr],
                k: [0.0, RAYS, depth as f32 - 0.02, 0.0],
                col: [
                    hash(seed) as f32,
                    grow.clamp(0.0, 1.0) as f32,
                    0.0,
                    a.clamp(0.0, 1.0) as f32,
                ],
                x: [0.0, 1.0, 0.0, p[1] as f32],
            },
            true,
        );
    }

    /// The star a cartoonist draws where a blow lands, filled the way the striker's orca is (`look::fill_of`).
    pub fn star(&mut self, cam: &Cam, p: [f64; 3], radius: f64, fill: f32, a: f64, seed: u32) {
        let (at, sk, depth) = cam.screen(p);
        let rr = (radius * sk) as f32;
        self.push(
            Sprite {
                at: [at[0] as f32, at[1] as f32, rr, rr],
                k: [0.0, STAR, depth as f32 - 0.03, 0.0],
                col: [
                    fill,
                    hash(seed) as f32,
                    seed as f32 % 97.0,
                    a.clamp(0.0, 1.0) as f32,
                ],
                x: [0.0, 1.0, 0.0, p[1] as f32],
            },
            true,
        );
    }

    /// The fjord's wintering school, below the ball in the lower part of the picture: herring in slow
    /// level streams, the rest of the millions the ball was cut from.
    pub fn deep(&mut self, cam: &Cam, s: &Sea, now: f64) {
        let below = s.depth(now) - s.half_height() - 5.0;
        let top = cam.depth_at(0.6).min(below);
        let bot = cam.depth_at(0.97);
        let span = (top - bot).max(2.0);
        let half = cam.w * 0.5 / cam.k + 4.0;
        for i in 0..420u32 {
            let h1 = hash(i * 5 + 900);
            let h2 = hash(i * 5 + 901);
            let h3 = hash(i * 5 + 902);
            // streams: each fish's row, the rows going opposite ways
            let row = (h2 * 9.0).floor();
            let dir = if (row as u32).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let x =
                ((h1 * 2.0 * half + dir * now * (0.7 + 0.3 * h3)).rem_euclid(2.0 * half)) - half;
            let y = top - (row + 0.3 + 0.5 * h3) / 9.0 * span + 0.25 * (now * 0.7 + h1 * 9.0).sin();
            let z = (h3 - 0.5) * 6.0;
            self.fish(
                cam,
                [x, y, z],
                [dir, 0.0, 0.05 * dir],
                (now + h1 * 7.0).sin() * 0.4,
                1.0,
            );
        }
    }

    /// Bubbles blown by an orca as it flashed: glass beads rising from where it was.
    pub fn bubbles(&mut self, cam: &Cam, s: &Sea, slot: usize, at: [f64; 3], now: f64) {
        let o = s.orcas[slot];
        let age = now - o.flash;
        if !(0.0..4.5).contains(&age) {
            return;
        }
        for b in 0..22u32 {
            let born = b as f64 * 0.05;
            let life = age - born;
            if life < 0.0 {
                continue;
            }
            let h = hash(b * 13 + slot as u32 * 101 + (o.flash * 10.0) as u32);
            // where the orca was when it blew this one
            let back = -o.w * (age - born);
            let (a, rr) = (o.a + back, o.r - 0.4);
            let rise = life * (1.1 + 0.9 * h);
            let wob = 0.3 * (life * 6.0 + h * 9.0).sin();
            let y = at[1] + 0.6 + rise;
            if y > 0.0 {
                continue;
            }
            let p = [rr * a.cos() + wob, y, rr * a.sin() + (h - 0.5) * 1.5];
            let (px, sk, depth) = cam.screen(p);
            let size = (0.07 + 0.16 * h) * (1.0 + 0.12 * life) * sk;
            let fade = (1.0 - life / 4.0).clamp(0.0, 1.0);
            self.push(
                Sprite {
                    at: [px[0] as f32, px[1] as f32, size as f32, size as f32],
                    k: [0.0, BUBBLE, depth as f32, 0.0],
                    col: [0.0, 0.0, 0.0, fade as f32],
                    x: [0.0, fade as f32, 0.0, y as f32],
                },
                true,
            );
        }
    }

    /// Spray thrown up where a tail hit the surface.
    pub fn spray(&mut self, cam: &Cam, x: f64, z: f64, age: f64, seed: u32, big: f64) {
        if !(0.0..1.4).contains(&age) {
            return;
        }
        for j in 0..(10.0 + 18.0 * big) as u32 {
            let h = hash(seed * 77 + j);
            let h2 = hash(seed * 91 + j * 5);
            let v = 3.0 + 5.0 * h * (0.6 + big);
            let ang = (h2 - 0.5) * 2.2;
            let y = v * age * ang.cos() - 4.9 * age * age;
            if y < -0.1 {
                continue;
            }
            let p = [x + v * age * ang.sin() * 0.5, y, z + (h - 0.5) * 2.0];
            let (px, sk, depth) = cam.screen(p);
            let size = (0.1 + 0.18 * h2) * sk;
            let fade = (1.0 - age / 1.4) as f32;
            self.push(
                Sprite {
                    at: [px[0] as f32, px[1] as f32, size as f32, size as f32],
                    k: [0.0, SPRAY, depth as f32, 0.0],
                    col: [0.92, 0.95, 1.0, fade],
                    x: [0.0, fade, 0.0, y as f32],
                },
                true,
            );
        }
    }

    /// The gulls: the round's tally sitting on the water, the last round's flying off as a new school
    /// comes, and, over the boil, a few wheeling down to it.
    pub fn gulls(&mut self, cam: &Cam, s: &Sea, now: f64) {
        let sitting = s.gulls();
        for g in 0..sitting {
            let p = gull_place(g);
            self.gull(cam, p, 0.0, false, g);
        }
        let since = now - s.t0;
        if s.phase == Phase::Herd && since < 5.0 {
            for g in 0..s.last_gulls {
                let base = gull_place(g);
                let u = since / 5.0;
                let p = [
                    base[0] + u * 30.0 * (hash(g + 900) - 0.3),
                    base[1] + u * u * 22.0,
                    base[2] + u * 10.0,
                ];
                self.gull(cam, p, now * 9.0 + g as f64, true, g);
            }
        }
        let boil = s.boiling(now);
        if boil > 0.0 {
            for g in 0..7u32 {
                let h = hash(g + 500);
                let a = now * (0.6 + 0.3 * h) + h * TAU;
                let p = [
                    6.0 * a.cos(),
                    2.5 + 4.0 * h + 1.5 * (now * 1.3 + h * 5.0).sin() + (1.0 - boil) * 12.0,
                    3.0 + 5.0 * a.sin(),
                ];
                self.gull(cam, p, now * 7.0 + g as f64, true, g);
            }
        }
    }

    fn gull(&mut self, cam: &Cam, p: [f64; 3], wing: f64, flying: bool, seed: u32) {
        let (px, sk, depth) = cam.screen(p);
        let size = 0.8 * sk;
        let face = if hash(seed + 71) > 0.5 { 1.0 } else { -1.0 };
        self.push(
            Sprite {
                at: [px[0] as f32, px[1] as f32, size as f32, size as f32],
                k: [0.0, if flying { FLYING } else { GULL }, depth as f32, face],
                col: [0.93, 0.92, 0.88, 1.0],
                x: [0.0, 1.0, wing.sin() as f32, p[1] as f32],
            },
            false,
        );
    }
}

/// Where the round's `g`th gull sits: along the water beyond the ring, near ones first.
fn gull_place(g: u32) -> [f64; 3] {
    let h = hash(g + 300);
    let h2 = hash(g + 700);
    [
        (h - 0.5) * 22.0,
        0.0,
        -2.0 + h2 * 10.0 + (g / 8) as f64 * 1.2,
    ]
}
