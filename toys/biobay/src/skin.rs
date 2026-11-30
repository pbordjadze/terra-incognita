//! The Lumigraph's rubber skin (Oskar Fischinger, US patent 2,707,103, filed Los Angeles, 1 September 1950):
//! a taut sheet in a frame, lit only by beams from slits along its four edges that run almost parallel to it,
//! so in a dark room nothing shows until something pushes the skin forward into the light. Each slit's beam
//! passes a colour wheel whose filter arms are banded at different distances from the axis, which lays the
//! beam in thin superposed layers of different colours just off the skin: how far a bump stands decides
//! which colours it catches, and a second player turns the wheels by ropes to change them.
//!
//! Here the bay's light is the hand behind the skin: where the dinoflagellates flash, the skin is pushed
//! forward, and the skin, an elastic sheet, carries each push out into a cone (`step`). What the beams then
//! reach is worked out as the instrument does it: a beam from one edge, skimming the skin, is stopped by any
//! bump nearer its slit that stands higher (`shade`, a sweep from each edge). The shader (`bay.wgsl`) lights
//! what each beam reaches, by the layer the skin stands in and how squarely it faces that slit.

use crate::bay::CELL;

/// The skin's stiffness against being pushed (per cm², a screened Poisson's): the smaller, the wider a
/// push spreads into its cone.
const STIFF: f32 = 0.55;
/// How far (cm) the bay's light pushes the skin, at most; and the light that pushes it halfway.
const PUSH_CM: f32 = 2.6;
const PUSH_HALF: f32 = 4.0;
/// Light fainter than this (a fish's wake, a few cells' sparks) barely moves the rubber.
const PUSH_FROM: f32 = 0.12;
/// The rubber's spring and damping as it follows the push: a soft overshoot, settling in a few tenths.
const SPRING: f32 = 140.0;
const DAMP: f32 = 13.0;
/// The beams leave their slits sloping toward the skin by this much a centimetre, so a bump's shadow ends.
const SLOPE: f32 = 0.035;
/// Jacobi sweeps a step: the skin finds its shape over a few frames, as rubber would.
const SWEEPS: usize = 4;

/// The four slits, in the order the shader takes them: left, right, top, bottom.
pub const SLITS: usize = 4;

pub struct Skin {
    pub gw: usize,
    pub gh: usize,
    /// how far each cell stands forward (cm), and how fast it is moving
    pub h: Vec<f32>,
    v: Vec<f32>,
    /// the shape the push asks for
    rest: Vec<f32>,
    push: Vec<f32>,
    /// how much of each slit's beam reaches each cell (0..1), slit by slit
    pub lit: [Vec<f32>; SLITS],
    scratch: Vec<f32>,
}

impl Skin {
    pub fn new(gw: usize, gh: usize) -> Skin {
        let n = gw * gh;
        Skin {
            gw,
            gh,
            h: vec![0.0; n],
            v: vec![0.0; n],
            rest: vec![0.0; n],
            push: vec![0.0; n],
            lit: std::array::from_fn(|_| vec![0.0; n]),
            scratch: vec![0.0; n],
        }
    }

    /// The bay's light (per cell) pushes the skin, and so do the fish, each a body (head, tail, cm) and how
    /// hard it presses (cm, its speed's); the skin settles toward them and is shaded.
    pub fn step(&mut self, light: &[f32], bodies: &[([f32; 2], [f32; 2], f32)], dt: f32) {
        let (gw, gh) = (self.gw, self.gh);
        for (p, l) in self.push.iter_mut().zip(light) {
            let l = (l - PUSH_FROM).max(0.0);
            *p = PUSH_CM * l / (l + PUSH_HALF);
        }
        for &(head, tail, depth) in bodies {
            self.press_body(head, tail, depth);
        }
        // the shape the pushes ask for: a pushed point holds its height, the rubber between is stretched
        // flat, held to the frame (screened Poisson: h = (sum of four neighbours + 4 k p) / (4 + k))
        let k = STIFF * CELL * CELL;
        for _ in 0..SWEEPS {
            self.scratch.copy_from_slice(&self.rest);
            let s = &self.scratch;
            for gy in 0..gh {
                for gx in 0..gw {
                    let i = gy * gw + gx;
                    let at = |x: usize, y: usize| s[y * gw + x];
                    let l = if gx > 0 { at(gx - 1, gy) } else { 0.0 };
                    let r = if gx + 1 < gw { at(gx + 1, gy) } else { 0.0 };
                    let u = if gy > 0 { at(gx, gy - 1) } else { 0.0 };
                    let d = if gy + 1 < gh { at(gx, gy + 1) } else { 0.0 };
                    let spread = (l + r + u + d + k * self.push[i] * 4.0) / (4.0 + k);
                    // a hand holds the skin at least as far forward as it pushes
                    self.rest[i] = spread.max(self.push[i]);
                }
            }
        }
        // the rubber follows, with a little overshoot
        let dt = dt.min(1.0 / 30.0);
        for i in 0..self.h.len() {
            let a = SPRING * (self.rest[i] - self.h[i]) - DAMP * self.v[i];
            self.v[i] += a * dt;
            self.h[i] = (self.h[i] + self.v[i] * dt).max(0.0);
        }
        self.shade();
    }

    /// A fish under the skin, like the drumstick or the child's block Fischinger's players pushed into the
    /// light: a body from `head` to `tail`, thickest behind the head and tapering, pressing `depth` cm.
    fn press_body(&mut self, head: [f32; 2], tail: [f32; 2], depth: f32) {
        let (dx, dy) = (tail[0] - head[0], tail[1] - head[1]);
        let len2 = (dx * dx + dy * dy).max(1e-4);
        let r = 0.5 + 0.06 * len2.sqrt();
        let x0 = ((head[0].min(tail[0]) - r) / CELL).floor().max(0.0) as usize;
        let x1 = (((head[0].max(tail[0]) + r) / CELL).ceil() as usize + 1).min(self.gw);
        let y0 = ((head[1].min(tail[1]) - r) / CELL).floor().max(0.0) as usize;
        let y1 = (((head[1].max(tail[1]) + r) / CELL).ceil() as usize + 1).min(self.gh);
        for gy in y0..y1 {
            for gx in x0..x1 {
                let (px, py) = (gx as f32 * CELL - head[0], gy as f32 * CELL - head[1]);
                let u = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
                let (ex, ey) = (px - u * dx, py - u * dy);
                // a blunt head, the body tapering to a thin tail, which barely presses
                let w = r * (1.15 - 0.95 * u.sqrt());
                let k = (-(ex * ex + ey * ey) / (w * w)).exp();
                let i = gy * self.gw + gx;
                self.push[i] = self.push[i].max(depth * k * (1.0 - 0.85 * u * u.sqrt()));
            }
        }
    }

    /// Each slit's beam, swept in from its edge: a cell is reached unless a bump between it and the slit
    /// stands higher than it, less the beam's slope toward the skin over the distance between.
    fn shade(&mut self) {
        let (gw, gh) = (self.gw, self.gh);
        let drop = SLOPE * CELL;
        let reach = |h: f32, shadow: f32| ((h - shadow) / 0.3 + 1.0).clamp(0.0, 1.0);
        for gy in 0..gh {
            // from the left, then from the right
            let mut m = 0.0f32;
            for gx in 0..gw {
                let i = gy * gw + gx;
                self.lit[0][i] = reach(self.h[i], m);
                m = (m - drop).max(self.h[i]);
            }
            let mut m = 0.0f32;
            for gx in (0..gw).rev() {
                let i = gy * gw + gx;
                self.lit[1][i] = reach(self.h[i], m);
                m = (m - drop).max(self.h[i]);
            }
        }
        // a slit is not a knife edge: each row's shadow softened into its neighbours' (no stair-steps)
        soften(&mut self.lit[0], &mut self.scratch, gw, gh, gw);
        soften(&mut self.lit[1], &mut self.scratch, gw, gh, gw);
        for gx in 0..gw {
            // from the top, then from the bottom
            let mut m = 0.0f32;
            for gy in 0..gh {
                let i = gy * gw + gx;
                self.lit[2][i] = reach(self.h[i], m);
                m = (m - drop).max(self.h[i]);
            }
            let mut m = 0.0f32;
            for gy in (0..gh).rev() {
                let i = gy * gw + gx;
                self.lit[3][i] = reach(self.h[i], m);
                m = (m - drop).max(self.h[i]);
            }
        }
        self.soften_columns();
    }

    fn soften_columns(&mut self) {
        let (gw, gh) = (self.gw, self.gh);
        soften(&mut self.lit[2], &mut self.scratch, gw, gh, 1);
        soften(&mut self.lit[3], &mut self.scratch, gw, gh, 1);
    }

    /// The field's texels, two grids side by side: on the left (height, reached from the left, from the
    /// right, from the top), on the right (reached from the bottom, the bay's light, -, -).
    pub fn texels(&self, light: &[f32], out: &mut Vec<[f32; 4]>) {
        out.clear();
        for gy in 0..self.gh {
            let row = gy * self.gw;
            out.extend(
                (row..row + self.gw)
                    .map(|i| [self.h[i], self.lit[0][i], self.lit[1][i], self.lit[2][i]]),
            );
            out.extend(
                (row..row + self.gw).map(|i| [self.lit[3][i], light[i].min(60.0), 0.0, 0.0]),
            );
        }
    }
}

/// A [1 2 1] blur of `v` (a `gw` by `gh` grid) across neighbours `stride` apart (`gw`: rows, 1: columns).
fn soften(v: &mut [f32], scratch: &mut [f32], gw: usize, gh: usize, stride: usize) {
    scratch.copy_from_slice(v);
    for gy in 0..gh {
        for gx in 0..gw {
            let i = gy * gw + gx;
            let (lo, hi) = if stride == 1 {
                (gx > 0, gx + 1 < gw)
            } else {
                (gy > 0, gy + 1 < gh)
            };
            let a = if lo { scratch[i - stride] } else { scratch[i] };
            let b = if hi { scratch[i + stride] } else { scratch[i] };
            v[i] = (a + 2.0 * scratch[i] + b) * 0.25;
        }
    }
}

/// The colour wheels, one a slit, turned by the second player's ropes: each new touch pulls the next
/// wheel round one filter, and left alone they are pulled now and then. Positions in filters (0..4, eased).
pub struct Wheels {
    pub at: [f32; SLITS],
    to: [f32; SLITS],
    next: usize,
    idle: f32,
}

/// A wheel turns one filter in about this long (a time constant, s); left alone, one is pulled this often.
const TURN_S: f32 = 0.35;
const IDLE_S: f32 = 7.0;

impl Default for Wheels {
    fn default() -> Self {
        // each wheel starts on its own filter
        Wheels {
            at: [0.0, 1.0, 2.0, 3.0],
            to: [0.0, 1.0, 2.0, 3.0],
            next: 0,
            idle: IDLE_S,
        }
    }
}

impl Wheels {
    pub fn pull(&mut self) {
        self.to[self.next] += 1.0;
        self.next = (self.next + 1) % SLITS;
        self.idle = IDLE_S;
    }
    pub fn step(&mut self, dt: f32) {
        self.idle -= dt;
        if self.idle <= 0.0 {
            self.pull();
        }
        let k = 1.0 - (-dt / TURN_S).exp();
        for (a, b) in self.at.iter_mut().zip(self.to.iter_mut()) {
            *a += (*b - *a) * k;
            // keep them small: four filters a turn
            if *a >= 4.0 && *b >= 4.0 {
                *a -= 4.0;
                *b -= 4.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_bay_leaves_the_skin_flat_and_dark() {
        let mut s = Skin::new(20, 30);
        let light = vec![0.0; 600];
        for _ in 0..30 {
            s.step(&light, &[], 1.0 / 30.0);
        }
        assert!(s.h.iter().all(|&h| h.abs() < 1e-6));
    }

    #[test]
    fn a_push_makes_a_cone_whose_far_side_is_in_shadow_from_the_left() {
        let (gw, gh) = (40, 40);
        let mut s = Skin::new(gw, gh);
        let mut light = vec![0.0; gw * gh];
        light[20 * gw + 20] = 40.0;
        for _ in 0..90 {
            s.step(&light, &[], 1.0 / 30.0);
        }
        let h = |x: usize| s.h[20 * gw + x];
        assert!(h(20) > 1.5, "the push stands forward: {}", h(20));
        assert!(
            h(17) > 0.05 && h(17) < h(19),
            "the skin around it slopes: {}",
            h(17)
        );
        // the near flank catches the left slit's beam, the far flank at the cone's foot is shadowed
        assert!(s.lit[0][20 * gw + 18] > 0.9);
        assert!(s.lit[0][20 * gw + 23] < 0.3);
        assert!(s.lit[1][20 * gw + 23] > 0.9);
    }

    #[test]
    fn a_wheel_turns_on_a_pull() {
        let mut w = Wheels::default();
        w.pull();
        for _ in 0..60 {
            w.step(1.0 / 30.0);
        }
        assert!((w.at[0] - 1.0).abs() < 0.05);
    }
}
