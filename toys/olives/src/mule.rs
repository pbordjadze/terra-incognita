//! The mule in the cart's shafts, on its cel as everything else: each part a flat-painted shape inked
//! round with the tracer's pen (`Cel::fill`, `Cel::trace`), the far legs a shade darker; it walks when
//! the cart rolls on to the next tree, its legs swinging in pairs and its head nodding.

use crate::cels::{Cel, INK};

const COAT: [f32; 3] = [0.45, 0.37, 0.30];
const COAT_FAR: [f32; 3] = [0.34, 0.27, 0.22];
const MUZZLE: [f32; 3] = [0.70, 0.62, 0.51];
const MANE: [f32; 3] = [0.20, 0.15, 0.12];
const LEATHER: [f32; 3] = [0.36, 0.19, 0.10];
const BRASS: [f32; 3] = [0.82, 0.66, 0.30];

/// Turn an outline clockwise on the screen (the pen's weight reads which side is the shadow's).
fn clockwise(pts: &mut [[f32; 2]]) {
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        a += p[0] * q[1] - q[0] * p[1];
    }
    if a < 0.0 {
        pts.reverse();
    }
}

impl Cel<'_> {
    /// A shape painted flat and inked round.
    pub fn shape(&mut self, pts: &mut [[f32; 2]], col: [f32; 3]) {
        clockwise(pts);
        self.fill(pts, col);
        self.trace(pts, true, 1.0);
    }

    /// The mule, `o` (px) the ground under its middle, `s` px a metre, facing right; `stride` how far
    /// it has walked (m), `walking` 0..1.
    pub fn mule(&mut self, o: [f32; 2], s: f32, stride: f32, walking: f32) {
        let p = |x: f32, y: f32| [o[0] + x * s, o[1] - y * s];
        let ph = stride / 0.55 * std::f32::consts::PI;
        let swing = |k: f32| (ph + k).sin() * 0.22 * walking;
        let nod = (ph * 2.0).sin() * 0.025 * walking;
        // a leg from the hip or shoulder at (x, 0.62), swung by `a` (radians), its hoof at the bottom
        let leg = |cel: &mut Self, x: f32, a: f32, col: [f32; 3]| {
            let top = [x, 0.66];
            let foot = [x + a.sin() * 0.6, 0.66 - a.cos() * 0.62];
            let knee = [0.5 * (top[0] + foot[0]) + 0.02, 0.5 * (top[1] + foot[1])];
            let mut pts = [
                p(top[0] - 0.07, top[1]),
                p(top[0] + 0.07, top[1]),
                p(knee[0] + 0.035, knee[1]),
                p(foot[0] + 0.035, foot[1] + 0.06),
                p(foot[0] - 0.035, foot[1] + 0.06),
                p(knee[0] - 0.04, knee[1]),
            ];
            cel.shape(&mut pts, col);
            let mut hoof = [
                p(foot[0] - 0.045, foot[1] + 0.07),
                p(foot[0] + 0.05, foot[1] + 0.07),
                p(foot[0] + 0.06, foot[1]),
                p(foot[0] - 0.045, foot[1]),
            ];
            cel.shape(&mut hoof, MANE);
        };
        leg(self, -0.34, swing(0.0), COAT_FAR);
        leg(self, 0.33, swing(std::f32::consts::PI), COAT_FAR);
        // the tail, swishing a little
        let tail = [
            p(-0.5, 0.84),
            p(-0.6 - 0.03 * swing(1.0), 0.55),
            p(-0.6, 0.38),
        ];
        self.trace(&tail, false, 2.4);
        self.pen(tail[1], tail[2], 2.2, MANE);
        // the body: a barrel, its belly sagging a little
        let mut body = [[0.0; 2]; 28];
        for (i, q) in body.iter_mut().enumerate() {
            let a = std::f32::consts::TAU * i as f32 / 28.0;
            let sag = if a.sin() < 0.0 { 1.0 } else { 1.12 };
            *q = p(a.cos() * 0.52, 0.76 - a.sin() * 0.21 * sag);
        }
        self.shape(&mut body, COAT);
        leg(self, -0.3, swing(std::f32::consts::PI), COAT);
        leg(self, 0.37, swing(0.0), COAT);
        // the neck and head, held forward, nodding as it walks
        let mut neck = [
            p(0.3, 0.9),
            p(0.5, 1.18 + nod),
            p(0.64, 1.14 + nod),
            p(0.52, 0.72),
        ];
        self.shape(&mut neck, COAT);
        for (dx, tip) in [(0.0, -0.06), (0.09, 0.02)] {
            let mut ear = [
                p(0.53 + dx, 1.22 + nod),
                p(0.5 + dx + tip, 1.55 + nod),
                p(0.6 + dx, 1.24 + nod),
            ];
            self.shape(&mut ear, COAT);
        }
        let mut head = [
            p(0.5, 1.2 + nod),
            p(0.64, 1.26 + nod),
            p(0.93, 1.0 + nod),
            p(0.95, 0.9 + nod),
            p(0.85, 0.86 + nod),
            p(0.56, 1.02 + nod),
        ];
        self.shape(&mut head, COAT);
        let mut muzzle = [
            p(0.82, 1.03 + nod),
            p(0.93, 0.99 + nod),
            p(0.94, 0.91 + nod),
            p(0.85, 0.88 + nod),
            p(0.78, 0.95 + nod),
        ];
        self.shape(&mut muzzle, MUZZLE);
        self.pen(p(0.42, 1.04), p(0.56, 1.2 + nod), 2.6, MANE);
        let eye = p(0.7, 1.1 + nod);
        self.p
            .disc(eye, s * 0.018, 0.7, [INK[0], INK[1], INK[2], 1.0]);
        // the collar and the belly band, leather; the hames' brass
        self.ink_line(p(0.36, 1.0), p(0.53, 0.72), s * 0.045);
        self.paint_line(p(0.36, 1.0), p(0.53, 0.72), s * 0.045, LEATHER);
        self.paint_disc(p(0.4, 0.96), s * 0.02, BRASS);
        self.ink_line(p(0.02, 0.96), p(0.05, 0.56), s * 0.025);
        self.paint_line(p(0.02, 0.96), p(0.05, 0.56), s * 0.025, LEATHER);
    }
}
