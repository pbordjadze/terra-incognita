//! What stands still around the race, painted over a little each phase as Giersz's backgrounds were (one
//! board: the hills are repainted with everything else, so they too are never quite the same): the light
//! sky of a northern summer night, the hills (looking in up Skjerstadfjorden on the flood, out to the
//! islands and the open sea on the ebb), the shores of the strait, and the moon that runs the tide.

use crate::brush::{hash, mix, vary, Hand, Tool};
use crate::flow::shore;
use crate::view::Camera;

const SKY_LOW: [f32; 3] = [0.95, 0.86, 0.60];
const SKY_MID: [f32; 3] = [0.80, 0.70, 0.66];
const SKY_HIGH: [f32; 3] = [0.50, 0.55, 0.66];
const HILL_LIT: [f32; 3] = [0.46, 0.40, 0.52];
const HILL_SHADE: [f32; 3] = [0.20, 0.20, 0.32];
const SNOW: [f32; 3] = [0.93, 0.91, 0.86];
const SPRUCE: [f32; 3] = [0.09, 0.15, 0.10];
const ROCK: [f32; 3] = [0.34, 0.28, 0.21];
const WRACK: [f32; 3] = [0.42, 0.33, 0.14];
const BARK: [f32; 3] = [0.86, 0.84, 0.78];
const LEAF: [f32; 3] = [0.30, 0.40, 0.19];
pub const MOON: [f32; 3] = [0.99, 0.95, 0.80];

/// The banks' colour for a stroke (`h` 0..1 picks which), `edge` metres back from the water: rock and
/// wrack at the waterline, then birch and spruce up the slope.
pub fn bank(h: f32, edge: f64) -> [f32; 3] {
    if edge < 5.0 {
        mix(ROCK, WRACK, h)
    } else if h < 0.2 {
        ROCK
    } else if h < 0.55 {
        mix(LEAF, SPRUCE, h)
    } else {
        SPRUCE
    }
}

/// Which way we look: in up the fjord (the flood) or out to sea (the ebb).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Facing {
    Fjord,
    Sea,
}

/// The sky's colour at a height of the sky band (0 the horizon, 1 the top).
pub fn sky_at(u: f32) -> [f32; 3] {
    if u < 0.4 {
        mix(SKY_LOW, SKY_MID, u / 0.4)
    } else {
        mix(SKY_MID, SKY_HIGH, (u - 0.4) / 0.6)
    }
}

/// Smooth noise along a line, -1..1.
fn noise(x: f64, seed: u32) -> f64 {
    let i = x.floor();
    let f = x - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash(i as i64 as u32, seed) as f64;
    let b = hash((i as i64 + 1) as u32, seed) as f64;
    (a + (b - a) * s) * 2.0 - 1.0
}

/// A ragged mountain line: ridged noise (sharp crests, broken shoulders), `sharp` how pointed.
fn crags(u: f64, scale: f64, seed: u32, sharp: f64) -> f64 {
    let mut h = 0.0;
    let mut amp = 1.0;
    let mut f = scale;
    let mut sum = 0.0;
    for o in 0..5u32 {
        let r = 1.0 - noise(u * f, seed + o).abs();
        h += amp * r.powf(1.0 + sharp);
        sum += amp;
        amp *= 0.5;
        f *= 2.1;
    }
    h / sum
}

/// Heaps of land along the skyline: each (middle, half-width, height), a soft-shouldered bump.
fn heaps(u: f64, list: &[(f64, f64, f64)]) -> f64 {
    list.iter()
        .map(|&(c, s, a)| a * (1.0 - ((u - c) / s).powi(2)).max(0.0).powf(0.55))
        .fold(0.0, f64::max)
}

/// The skyline's two layers over the horizon, as fractions of the sky's height: the far mountains and
/// the nearer, darker land in front of them.
fn layers(facing: Facing, u: f64) -> [f64; 2] {
    match facing {
        // in up Skjerstadfjorden: massifs of every height with ragged crests, snow on the tops; the
        // fjord's way between lower shores in front
        Facing::Fjord => {
            let mass = heaps(
                u,
                &[
                    (-0.08, 0.3, 0.55),
                    (0.2, 0.24, 0.9),
                    (0.45, 0.2, 0.5),
                    (0.68, 0.26, 1.0),
                    (1.0, 0.25, 0.7),
                ],
            );
            let far = mass * (0.62 + 0.5 * crags(u, 9.0, 11, 0.7));
            let near = heaps(u, &[(0.0, 0.32, 0.3), (1.02, 0.36, 0.27)])
                * (0.75 + 0.3 * crags(u, 13.0, 17, 0.2));
            [far, near]
        }
        // out over Saltfjorden: Børvasstindan's two rows of partly pointed peaks on the fjord's south
        // side, to the left; low islands in the mouth; the north shore's rounder hills to the right
        Facing::Sea => {
            let tinder = heaps(u, &[(0.06, 0.26, 0.95), (0.3, 0.16, 0.75)])
                * (0.5 + 0.6 * crags(u, 13.0, 23, 1.0));
            let north = heaps(u, &[(0.8, 0.24, 0.42), (1.02, 0.16, 0.52)])
                * (0.75 + 0.3 * crags(u, 6.0, 29, 0.3));
            let isles = heaps(
                u,
                &[(0.5, 0.05, 0.07), (0.6, 0.035, 0.05), (0.68, 0.06, 0.1)],
            );
            let near = heaps(u, &[(-0.02, 0.12, 0.2), (0.93, 0.14, 0.16)])
                * (0.75 + 0.25 * crags(u, 11.0, 31, 0.2));
            [tinder.max(north).max(isles), near]
        }
    }
}

/// The hills' height over the horizon (points) at a point across the screen.
fn ridge(facing: Facing, x: f64, w: f64, hz: f64) -> f64 {
    let [far, near] = layers(facing, x / w);
    far.max(near) * hz * 0.72
}

/// What still water at a point of the screen mirrors: the hills or the sky above the horizon, as far
/// above it as the point is below (points).
pub fn reflected(cam: &Camera, facing: Facing, x: f64, y: f64) -> [f32; 3] {
    let hz = cam.horizon().max(4.0);
    let up = (y - hz).max(0.0);
    let top = ridge(facing, x, cam.size[0], hz);
    if up < top {
        mix(HILL_SHADE, HILL_LIT, 0.35)
    } else {
        sky_at((up / hz).min(1.0) as f32)
    }
}

/// Paints this phase's share (`quota`, 0..1) of the still things.
pub fn paint(hand: &mut Hand, cam: &Camera, facing: Facing, quota: f32, phase: u32) {
    let hz = cam.horizon().max(4.0);
    let w = cam.size[0];
    sky(hand, w, hz, quota, phase);
    hills(hand, w, hz, facing, quota, phase);
    shores(hand, cam, quota, phase);
}

fn sky(hand: &mut Hand, w: f64, hz: f64, quota: f32, phase: u32) {
    let n = ((w * hz) / 500.0).clamp(20.0, 400.0) as u32;
    for i in 0..n {
        if hash(i, phase.wrapping_mul(3)) > quota {
            continue;
        }
        let g = phase / 7;
        let x = hash(i, g) as f64 * (w + 80.0) - 40.0;
        let y = hash(i ^ 0x33, g) as f64 * hz;
        let len = 40.0 + hash(i, 5) as f64 * 90.0;
        let tilt = (hash(i, 6) as f64 - 0.5) * 0.12;
        let col = vary(sky_at((1.0 - y / hz) as f32), hash(i, g ^ 9), 0.06);
        let wd = (7.0 + hash(i, 7) * 9.0).min(hz as f32 * 0.5);
        hand.stroke(
            &[
                [x as f32, y as f32],
                [(x + len * 0.5) as f32, (y + len * tilt - 1.5) as f32],
                [(x + len) as f32, (y + len * tilt * 2.0) as f32],
            ],
            wd,
            col,
            0.9,
            0.5,
        );
    }
}

fn hills(hand: &mut Hand, w: f64, hz: f64, facing: Facing, quota: f32, phase: u32) {
    let tall = hz * 0.72;
    for layer in 0..2usize {
        let at = |x: f64| layers(facing, x / w)[layer] * tall;
        // the body: broad loaded strokes pulled down the fall of the slopes, a few to a mountain
        let step = 13.0;
        let n = (w / step) as u32 + 3;
        for i in 0..n {
            let id = i + layer as u32 * 1000;
            if hash(id ^ 0x1234, phase) > quota * 1.3 {
                continue;
            }
            let x = (i as f64 - 1.0) * step + (hash(id, phase / 5) as f64 - 0.5) * step;
            let top = at(x);
            if top < 1.0 {
                continue;
            }
            let slope = (at(x + 4.0) - at(x - 4.0)) / 8.0;
            let lit = (0.5 + slope * 1.2).clamp(0.0, 1.0) as f32;
            let base = mix(HILL_SHADE, HILL_LIT, lit);
            let col = if layer == 0 {
                mix(base, SKY_MID, 0.2)
            } else {
                mix(base, SPRUCE, 0.45)
            };
            let col = vary(col, hash(id, (phase / 5) ^ 5), 0.07);
            let y0 = hz - top;
            // down the fall line, away from the crest
            let fall = -slope.signum() * (0.25 + 0.5 * slope.abs().min(1.2));
            let len = top + 2.0;
            hand.stroke(
                &[
                    [x as f32, (y0 + 1.0) as f32],
                    [(x + fall * len * 0.5) as f32, (y0 + len * 0.5) as f32],
                    [(x + fall * len) as f32, (hz + 1.5) as f32],
                ],
                (step * 2.0) as f32,
                col,
                0.95,
                0.55,
            );
        }
        // the crest: pulled along the skyline in a few long strokes
        let seg = 46.0;
        let m = (w / seg) as u32 + 2;
        for i in 0..m {
            let id = i + layer as u32 * 500 + 77;
            if hash(id, phase) > quota * 1.5 {
                continue;
            }
            let x0 = (i as f64 - 0.5) * seg;
            let pts: Vec<[f32; 2]> = (0..6)
                .map(|j| {
                    let x = x0 + seg * 1.1 * j as f64 / 5.0;
                    [x as f32, (hz - at(x) + 2.5) as f32]
                })
                .collect();
            let col = if layer == 0 {
                mix(HILL_LIT, SKY_MID, 0.25)
            } else {
                mix(HILL_SHADE, SPRUCE, 0.4)
            };
            hand.stroke(&pts, 7.0, vary(col, hash(id, phase / 5), 0.05), 0.9, 0.5);
        }
        if layer == 1 {
            continue;
        }
        snow(hand, &at, w, hz, tall, quota, phase);
    }
    // the strait's far end: a dark line of shore under the hills
    let m = (w / 9.0) as u32 + 1;
    for i in 0..m {
        if hash(i ^ 0x777, phase) > quota * 1.5 {
            continue;
        }
        let x = i as f64 * 9.0;
        let y = hz + 0.8 + hash(i, phase) as f64 * 1.2;
        hand.stroke(
            &[
                [x as f32 - 6.0, y as f32],
                [x as f32 + 10.0, y as f32 + 0.4],
            ],
            3.2,
            mix(SPRUCE, HILL_SHADE, 0.4),
            0.9,
            0.2,
        );
    }
}

/// The knife: snow and light scraped on across the high lit faces of the far range.
fn snow(
    hand: &mut Hand,
    at: &dyn Fn(f64) -> f64,
    w: f64,
    hz: f64,
    tall: f64,
    quota: f32,
    phase: u32,
) {
    for i in 0..7u32 {
        if hash(i ^ 0x5A, phase) > quota * 1.6 {
            continue;
        }
        let x = hash(i, phase / 9) as f64 * w;
        let top = at(x);
        if top < tall * 0.45 {
            continue;
        }
        let y = hz - top + top * (0.02 + 0.08 * hash(i, 3) as f64);
        let lx = 5.0 + 7.0 * hash(i, 4) as f64;
        let tilt = if at(x + 3.0) > at(x - 3.0) { 0.6 } else { -0.6 };
        hand.lay(
            &[
                [(x - lx * 0.5) as f32, (y - lx * tilt * 0.5) as f32],
                [(x + lx * 0.5) as f32, (y + lx * tilt * 0.5) as f32],
            ],
            4.0 + 3.0 * hash(i, 5),
            vary(SNOW, hash(i, phase), 0.04),
            1.0,
            0.25,
            Tool::Knife,
        );
    }
}

fn shores(hand: &mut Hand, cam: &Camera, quota: f32, phase: u32) {
    let hz = cam.horizon();
    let w = cam.size[0];
    let n = 520u32;
    for i in 0..n {
        if hash(i ^ 0xBEEF, phase) > quota * 1.5 {
            continue;
        }
        let p = [
            hash(i, phase ^ 0xA1) as f64 * w,
            hz + hash(i, phase ^ 0xA2) as f64 * (cam.size[1] - hz),
        ];
        let Some([x, y]) = cam.unproject(p, 1e5) else {
            continue;
        };
        let edge = x.abs() - shore(y);
        if edge < 0.0 {
            continue;
        }
        let Some((_, k)) = cam.sea(x, y) else {
            continue;
        };
        let h = hash(i, phase);
        // the waterline's rock and wrack, then birch and spruce up the slope
        let (col, tall) = if edge < 6.0 {
            (mix(ROCK, WRACK, h), 0.8)
        } else if h < 0.25 {
            (ROCK, 1.2)
        } else if h < 0.55 {
            (LEAF, 3.0 + 3.0 * h as f64)
        } else {
            (SPRUCE, 3.0 + 4.0 * h as f64)
        };
        let wd = (k * 3.2).clamp(4.0, 26.0);
        if (0.25..0.55).contains(&h) && k > 1.5 {
            // a birch: its white stem under the crown
            let stem = (k * tall * 1.6).clamp(3.0, 60.0);
            hand.stroke(
                &[
                    [p[0] as f32, p[1] as f32],
                    [p[0] as f32 + 0.5, (p[1] - stem) as f32],
                ],
                (k * 0.5).clamp(1.5, 5.0) as f32,
                vary(BARK, h, 0.04),
                0.9,
                0.15,
            );
            // and its crown, a loose push of green at the top
            let c = [p[0] as f32 + 0.5, (p[1] - stem) as f32];
            hand.dab(c, (wd * 0.6) as f32, vary(LEAF, h, 0.08), 0.4);
            continue;
        }
        let top = [p[0], p[1] - (k * tall * 2.0).clamp(1.0, 50.0)];
        hand.stroke(
            &[[p[0] as f32, p[1] as f32], [top[0] as f32, top[1] as f32]],
            wd as f32,
            vary(col, h, 0.06),
            0.9,
            0.2,
        );
    }
}

/// The moon, at `x` across the sky (points), as a push of the knife and a ring of paler sky.
pub fn moon(hand: &mut Hand, cam: &Camera, x: f64, phase: u32) {
    let hz = cam.horizon().max(4.0);
    let r = (cam.size[0] * 0.032).clamp(6.0, 30.0) as f32;
    let y = (hz * 0.38) as f32;
    let x = x as f32;
    let halo = mix(SKY_MID, MOON, 0.22);
    for k in 0..6u32 {
        let a = (k as f32 + hash(k, phase)) * std::f32::consts::TAU / 6.0;
        let (c, s) = (a.cos(), a.sin());
        let rr = r * 1.55;
        hand.stroke(
            &[
                [x + c * rr, y + s * rr],
                [x + (a + 0.9).cos() * rr, y + (a + 0.9).sin() * rr],
            ],
            r * 1.1,
            halo,
            0.7,
            0.7,
        );
    }
    // the disc: one round push of the knife, and a second, paler, off to its lit side
    hand.lay(
        &[[x - r * 0.02, y], [x + r * 0.02, y]],
        r * 2.0,
        MOON,
        1.0,
        0.05,
        Tool::Knife,
    );
    hand.lay(
        &[[x - r * 0.3, y - r * 0.2], [x - r * 0.26, y - r * 0.18]],
        r * 1.1,
        mix(MOON, [1.0, 1.0, 0.95], 0.5),
        1.0,
        0.1,
        Tool::Knife,
    );
}
