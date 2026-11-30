//! What the painter looks at each phase: where the water goes on the board (`Grid`, which drags the wet
//! paint and steers the strokes) and the water's own strokes (`Water`): a thousand touches of the brush
//! that ride the current from phase to phase, each laid along the way the water goes there, long and pale
//! in the jet, short and dark in the still water, flecked with foam where the two shear past each other.

use crate::brush::{hash, mix, vary, Hand};
use crate::flow::{shore, Flow, U_MAX};
use crate::land::{bank, reflected, Facing};
use crate::view::Camera;

/// A phase lasts this long: Giersz shot one or two frames a phase, and the film runs at 24 a second, so
/// this is on twos.
pub const PHASE: f64 = 2.0 / 24.0;
/// How far the paint is dragged each phase, as a share of how far the water goes.
const DRAG: f64 = 1.0;
/// The farthest water painted, m down the stream.
pub const FAR: f64 = 2600.0;

/// What a cell of the board is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ground {
    Sky,
    Land,
    Water,
}

/// The board's flow, on a coarse grid of cells over the screen.
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    /// points per cell
    pub cell: [f64; 2],
    /// where the water at each cell's centre goes in one phase, points
    pub step: Vec<[f64; 2]>,
    /// the water's speed there, m/s
    pub speed: Vec<f64>,
    pub ground: Vec<Ground>,
    /// for the glass: the drag in board px, and the wipe
    pub gpu: Vec<[f32; 4]>,
}

impl Grid {
    pub fn new(cols: usize, rows: usize) -> Grid {
        let n = cols * rows;
        Grid {
            cols,
            rows,
            cell: [1.0, 1.0],
            step: vec![[0.0; 2]; n],
            speed: vec![0.0; n],
            ground: vec![Ground::Sky; n],
            gpu: vec![[0.0; 4]; n],
        }
    }

    /// Solves the grid for this phase: every water cell's velocity from the race, carried to the screen.
    pub fn solve(&mut self, flow: &Flow, cam: &Camera, ppp: f64) {
        self.cell = [
            cam.size[0] / self.cols as f64,
            cam.size[1] / self.rows as f64,
        ];
        for r in 0..self.rows {
            for c in 0..self.cols {
                let i = r * self.cols + c;
                let s = [
                    (c as f64 + 0.5) * self.cell[0],
                    (r as f64 + 0.5) * self.cell[1],
                ];
                let (ground, step, speed) = match cam.unproject(s, FAR) {
                    None => (Ground::Sky, [0.0; 2], 0.0),
                    Some([x, y]) if x.abs() > shore(y) => (Ground::Land, [0.0; 2], 0.0),
                    Some([x, y]) => {
                        let v = flow.velocity(x, y);
                        let dt = PHASE * DRAG;
                        let to = cam.sea(x + v[0] * dt, y + v[1] * dt);
                        let step = match to {
                            Some((p, _)) => [p[0] - s[0], p[1] - s[1]],
                            None => [0.0; 2],
                        };
                        (Ground::Water, step, (v[0] * v[0] + v[1] * v[1]).sqrt())
                    }
                };
                let step = [step[0].clamp(-60.0, 60.0), step[1].clamp(-60.0, 60.0)];
                self.ground[i] = ground;
                self.step[i] = step;
                self.speed[i] = speed;
                // the wipe: the moving water is washed off hardest, the sky and land only touched
                let wipe = match ground {
                    Ground::Sky => 0.05,
                    Ground::Land => 0.08,
                    Ground::Water => 0.07 + 0.1 * (speed / U_MAX).min(1.0),
                };
                self.gpu[i] = [
                    (step[0] * ppp) as f32,
                    (step[1] * ppp) as f32,
                    wipe as f32,
                    0.0,
                ];
            }
        }
    }

    /// The flow at a point of the screen (bilinear), points a phase, and the speed (m/s).
    pub fn at(&self, p: [f64; 2]) -> ([f64; 2], f64) {
        let gx = (p[0] / self.cell[0] - 0.5).clamp(0.0, self.cols as f64 - 1.001);
        let gy = (p[1] / self.cell[1] - 0.5).clamp(0.0, self.rows as f64 - 1.001);
        if !gx.is_finite() || !gy.is_finite() {
            return ([0.0; 2], 0.0);
        }
        let (c, r) = (gx as usize, gy as usize);
        let (fx, fy) = (gx - c as f64, gy - r as f64);
        let i = r * self.cols + c;
        let j = (i + 1).min(self.step.len() - 1);
        let k = (i + self.cols).min(self.step.len() - 1);
        let l = (k + 1).min(self.step.len() - 1);
        let w = [
            (1.0 - fx) * (1.0 - fy),
            fx * (1.0 - fy),
            (1.0 - fx) * fy,
            fx * fy,
        ];
        let mut s = [0.0; 2];
        let mut v = 0.0;
        for (q, wq) in [i, j, k, l].into_iter().zip(w) {
            s[0] += self.step[q][0] * wq;
            s[1] += self.step[q][1] * wq;
            v += self.speed[q] * wq;
        }
        (s, v)
    }

    /// How much the speed changes across a point (m/s over a cell): high on the shear.
    pub fn shear(&self, p: [f64; 2]) -> f64 {
        let (_, a) = self.at([p[0] - self.cell[0], p[1]]);
        let (_, b) = self.at([p[0] + self.cell[0], p[1]]);
        (a - b).abs()
    }
}

struct Touch {
    p: [f64; 2],
    age: u32,
    life: u32,
    id: u32,
}

/// The water's touches of the brush.
pub struct Water {
    touches: Vec<Touch>,
    next: u32,
}

/// The palette of the water (Giersz's dark grounds, thick light on them): deep, jet, foam.
pub const DEEP: [f32; 3] = [0.05, 0.11, 0.13];
const STILL: [f32; 3] = [0.07, 0.14, 0.17];
const JET: [f32; 3] = [0.29, 0.48, 0.46];
const JET_LIGHT: [f32; 3] = [0.70, 0.80, 0.74];
pub const FOAM: [f32; 3] = [0.92, 0.92, 0.86];

impl Water {
    pub fn new() -> Water {
        Water {
            touches: Vec::new(),
            next: 1,
        }
    }

    /// The touches ride the water one phase; spent ones are laid again somewhere on the water.
    pub fn ride(&mut self, grid: &Grid, cam: &Camera, count: usize, phase: u32) {
        let hz = cam.horizon();
        for t in &mut self.touches {
            let (s, _) = grid.at(t.p);
            t.p[0] += s[0];
            t.p[1] += s[1];
            t.age += 1;
        }
        self.touches.retain(|t| {
            t.age < t.life
                && t.p[0] > -20.0
                && t.p[0] < cam.size[0] + 20.0
                && t.p[1] > hz
                && t.p[1] < cam.size[1] + 20.0
        });
        let mut tries = 0;
        while self.touches.len() < count && tries < count * 3 {
            tries += 1;
            let id = self.next;
            self.next = self.next.wrapping_add(1);
            // anywhere on the water, as many on the far water as the near (the board is painted evenly)
            let p = [
                hash(id, phase) as f64 * cam.size[0],
                hz + 1.0 + hash(id ^ 0x55, phase) as f64 * (cam.size[1] - hz),
            ];
            if cam
                .unproject(p, FAR)
                .is_some_and(|[x, y]| x.abs() <= shore(y))
            {
                self.touches.push(Touch {
                    p,
                    age: (hash(id, 3) * 6.0) as u32,
                    life: 6 + (hash(id, 4) * 10.0) as u32,
                    id,
                });
            }
        }
    }

    /// Lays this phase's touch of each: along the water's way where it moves, across it (ripples) where
    /// it is still, light where it runs fast, foam on the shear.
    pub fn paint(&self, hand: &mut Hand, grid: &Grid, cam: &Camera, facing: Facing, phase: u32) {
        let hz = cam.horizon();
        let depth = (cam.size[1] - hz).max(1.0);
        for t in &self.touches {
            let Some(w) = cam.unproject(t.p, FAR) else {
                continue;
            };
            let Some((_, k)) = cam.sea(w[0], w[1]) else {
                continue;
            };
            let (s, speed) = grid.at(t.p);
            let h = hash(t.id, phase);
            // the race against the still water: a hard edge between them
            let fast = smooth((speed / U_MAX) as f32, 0.3, 0.65);
            // the still water is glassy: fewer marks on it
            if fast < 0.2 && hash(t.id, 23) > 0.55 {
                continue;
            }
            // near the horizon the sea mirrors the sky; looking down it is dark (Fresnel)
            let up = ((t.p[1] - hz) / depth) as f32;
            let sheen = fresnel(up);
            // broad flat marks, a few of them much broader; glassy ones long and thin
            let broad = 1.0 + 0.8 * hash(t.id, 21) as f64;
            let width = (k * (2.0 + 2.8 * fast as f64) * broad).clamp(5.0, 44.0) as f32;
            let mut col = mix(STILL, JET, fast);
            if h < 0.1 + 0.35 * fast {
                col = mix(col, JET_LIGHT, 0.3 + 0.7 * fast);
            }
            col = mix(
                col,
                reflected(cam, facing, t.p[0], t.p[1]),
                sheen * (1.0 - 0.8 * fast),
            );
            if fast < 0.5 && h > 0.9 {
                col = mix(col, DEEP, 0.7);
            }
            let shear = grid.shear(t.p) / U_MAX;
            let foam =
                hash(t.id ^ 77, phase) < (shear * 3.0 - 0.15) as f32 || (fast > 0.6 && h > 0.82);
            if foam {
                col = FOAM;
            }
            // foam is flecked on, pulled along the race, not laid in bars
            let width = if foam { width * 0.4 } else { width };
            let col = vary(col, hash(t.id, 9), 0.06);
            let pts = streak(grid, t.p, s, width as f64, hash(t.id, 22), fast);
            // the race's paint laid fresh and loaded; the still water's worked wet into what is there
            let width = if fast < 0.2 { width * 0.6 } else { width };
            hand.stroke(&pts, width, col, 0.7 + 0.3 * h, 0.55 - 0.35 * fast);
        }
    }
}

/// The ground of the water: broad strokes laid cell by cell over the whole sea (a share of them each phase,
/// `quota`), along the water's way, in the water's own tone there, so no board shows through but where
/// the rag has just been.
pub fn ground(hand: &mut Hand, grid: &Grid, cam: &Camera, facing: Facing, quota: f32, phase: u32) {
    let hz = cam.horizon();
    let depth = (cam.size[1] - hz).max(1.0);
    let size = grid.cell[0].max(grid.cell[1]);
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            let i = r * grid.cols + c;
            let id = i as u32;
            if hash(id, phase ^ 0xD00D) > quota {
                continue;
            }
            let p = [
                (c as f64 + hash(id, phase) as f64) * grid.cell[0],
                (r as f64 + hash(id ^ 9, phase) as f64) * grid.cell[1],
            ];
            if p[1] < hz + 1.0 || grid.ground[i] == Ground::Sky {
                continue;
            }
            if grid.ground[i] == Ground::Land {
                // the banks: broad strokes of rock and wood up the slope
                if let Some([x, y]) = cam.unproject(p, 1e5) {
                    let edge = x.abs() - shore(y);
                    let col = vary(bank(hash(id, phase / 7), edge), hash(id, phase ^ 4), 0.05);
                    let l = size * (0.8 + hash(id, 6) as f64);
                    let lean = (hash(id, 7) as f64 - 0.5) * l * 0.6;
                    hand.stroke(
                        &[
                            [(p[0] - lean) as f32, (p[1] + l * 0.5) as f32],
                            [(p[0] + lean) as f32, (p[1] - l * 0.5) as f32],
                        ],
                        (size * 1.1) as f32,
                        col,
                        0.95,
                        0.5,
                    );
                }
                continue;
            }
            let (s, speed) = grid.at(p);
            let fast = smooth((speed / U_MAX) as f32, 0.3, 0.65);
            let up = ((p[1] - hz) / depth) as f32;
            let sheen = fresnel(up);
            let mut col = mix(mix(DEEP, STILL, 0.6), JET, fast);
            col = mix(
                col,
                reflected(cam, facing, p[0], p[1]),
                sheen * (1.0 - 0.6 * fast),
            );
            let col = vary(col, hash(id, phase ^ 3), 0.06);
            let l = (s[0] * s[0] + s[1] * s[1]).sqrt();
            let (dx, dy) = if l > 0.3 {
                (s[0] / l, s[1] / l)
            } else {
                (1.0, 0.0)
            };
            // far off, the strokes lie flat along the horizon whatever the water does
            let flat = (1.0 - up * 3.0).clamp(0.0, 1.0) as f64;
            let (dx, dy) = ((dx * (1.0 - flat) + flat).max(-1.0), dy * (1.0 - flat));
            let n = (dx * dx + dy * dy).sqrt().max(1e-6);
            let (dx, dy) = (dx / n, dy / n);
            let len = size * (1.6 + hash(id, 5) as f64);
            let w = size * (0.9 + 0.5 * up as f64);
            hand.stroke(
                &[
                    [
                        (p[0] - dx * len * 0.5) as f32,
                        (p[1] - dy * len * 0.5) as f32,
                    ],
                    [p[0] as f32, p[1] as f32],
                    [
                        (p[0] + dx * len * 0.5) as f32,
                        (p[1] + dy * len * 0.5) as f32,
                    ],
                ],
                w as f32,
                col,
                0.95,
                0.55,
            );
        }
    }
}

impl Default for Water {
    fn default() -> Self {
        Water::new()
    }
}

/// 0 below `a`, 1 above `b`, smoothly between.
fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The moon's path on the still water: broken level strokes of its light under it, down from the
/// horizon, broken up where the race runs.
pub fn moon_path(hand: &mut Hand, grid: &Grid, cam: &Camera, mx: f64, moon: [f32; 3], phase: u32) {
    let hz = cam.horizon();
    let depth = (cam.size[1] - hz).max(1.0);
    for i in 0..40u32 {
        let u = hash(i, phase) as f64;
        let y = hz + 2.0 + u * u * depth * 0.6;
        let x = mx + (hash(i ^ 3, phase) as f64 - 0.5) * (8.0 + u * 70.0);
        if cam
            .unproject([x, y], FAR)
            .is_none_or(|[wx, wy]| wx.abs() > shore(wy))
        {
            continue;
        }
        let (_, speed) = grid.at([x, y]);
        if speed > 0.4 * U_MAX && hash(i, 5) > 0.2 {
            continue;
        }
        let l = 5.0 + 14.0 * (1.0 - u) + 10.0 * hash(i, 6) as f64;
        let w = (2.0 + 5.0 * u) as f32;
        hand.stroke(
            &[
                [(x - l * 0.5) as f32, y as f32],
                [(x + l * 0.5) as f32, y as f32],
            ],
            w,
            mix(moon, STILL, (0.15 + 0.6 * u) as f32),
            0.8,
            0.2,
        );
    }
}

/// How much of the sky the water mirrors at a height of the sea on the screen (0 the horizon, 1 the
/// foot): nearly all of it at a grazing look, little looking down (Fresnel, for water).
fn fresnel(up: f32) -> f32 {
    let g = (1.0 - up).clamp(0.0, 1.0);
    0.04 + 0.86 * g.powi(6)
}

/// A stroke's path from `p`: along the water's way, a few phases' worth, bending as it bends; across the
/// board in a short ripple where the water hardly moves.
fn streak(grid: &Grid, p: [f64; 2], s: [f64; 2], width: f64, h: f32, fast: f32) -> Vec<[f32; 2]> {
    let len = (s[0] * s[0] + s[1] * s[1]).sqrt();
    let mut pts = Vec::with_capacity(5);
    if len < width * 0.25 && fast < 0.3 {
        // still water: long level glassy strokes
        let l = width * (3.0 + h as f64 * 6.0);
        let tilt = (h as f64 - 0.5) * 0.3;
        pts.push([(p[0] - l * 0.5) as f32, (p[1] - l * tilt * 0.5) as f32]);
        pts.push([(p[0] + l * 0.5) as f32, (p[1] + l * tilt * 0.5) as f32]);
        return pts;
    }
    // from a short dab to a long pull: one to ten widths, at most many phases of travel
    let want = width * (1.0 + 2.5 * fast as f64 + 9.0 * (h as f64).powi(2));
    let reach = (want / len.max(0.5)).clamp(1.5, 18.0);
    let n = 4;
    let mut q = p;
    pts.push([q[0] as f32, q[1] as f32]);
    for _ in 0..n {
        let (d, _) = grid.at(q);
        let dl = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let stepl = (len * reach).max(width * (1.0 + 3.0 * fast as f64)) / n as f64;
        q = [q[0] + d[0] / dl * stepl, q[1] + d[1] / dl * stepl];
        pts.push([q[0] as f32, q[1] as f32]);
    }
    pts
}
