//! The camera that rides behind the rider, and points on the run in the world (east, north, up, m).

use crate::run::{Course, FLOOR};

pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt();
    if l > 1e-9 {
        mul(a, 1.0 / l)
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// The run's own directions at `s`: along it (downhill), across it to the right, and up.
pub fn frame(c: &Course, s: f64) -> ([f64; 3], [f64; 3]) {
    let (_, h) = c.centre(s);
    let fall = c.fall(s);
    let run = (1.0 - fall * fall).max(0.0).sqrt();
    let along = [-h.sin() * run, h.cos() * run, -fall];
    let right = [h.cos(), h.sin(), 0.0];
    (along, right)
}

/// The point `u` m across the run at `s` (+ right), `h` m above its floor.
pub fn on_run(c: &Course, s: f64, u: f64, h: f64) -> [f64; 3] {
    let (p, _) = c.centre(s);
    let (_, right) = frame(c, s);
    add(add(p, mul(right, u)), [0.0, 0.0, h])
}

/// The ice's surface at `u` across: its height.
pub fn ice(c: &Course, s: f64, u: f64) -> f64 {
    c.section(s, u).0
}

/// Where a bank's lip is across the run (m, + right).
pub fn lip(c: &Course, s: f64, side: usize) -> f64 {
    let b = c.banks(s);
    let sign = if side == 1 { 1.0 } else { -1.0 };
    sign * (FLOOR + b[side])
}

/// A pinhole camera: where it is, which way it looks, and the sheet it draws on (px).
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub pos: [f64; 3],
    pub fwd: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub focal: f64,
    pub centre: [f64; 2],
}

impl Eye {
    /// From `pos` looking at `at`, turned `roll` radians about its line of sight, onto a sheet of `size` px.
    pub fn look(pos: [f64; 3], at: [f64; 3], roll: f64, size: [f64; 2]) -> Eye {
        let fwd = norm(sub(at, pos));
        let r0 = norm(cross(fwd, [0.0, 0.0, 1.0]));
        let u0 = cross(r0, fwd);
        let (c, s) = (roll.cos(), roll.sin());
        let right = add(mul(r0, c), mul(u0, s));
        let up = add(mul(u0, c), mul(r0, -s));
        Eye {
            pos,
            fwd,
            right,
            up,
            focal: size[0] * 1.5,
            centre: [size[0] * 0.5, size[1] * 0.42],
        }
    }

    /// The same eye with a wider (`k` < 1) or narrower lens.
    pub fn lens(mut self, k: f64) -> Eye {
        self.focal *= k;
        self
    }

    /// Part way (`k`, 0..1) from `a` to `b`: the camera moved and turned between them, level.
    pub fn between(a: &Eye, b: &Eye, k: f64) -> Eye {
        let k = k.clamp(0.0, 1.0);
        let pos = add(a.pos, mul(sub(b.pos, a.pos), k));
        let fwd = norm(add(mul(a.fwd, 1.0 - k), mul(b.fwd, k)));
        let mut e = Eye::look(
            pos,
            add(pos, fwd),
            0.0,
            [a.centre[0] * 2.0, a.centre[1] / 0.42],
        );
        e.focal = a.focal + (b.focal - a.focal) * k;
        e
    }

    /// A point on the sheet and how far ahead it is (m), if it is ahead of the eye.
    pub fn see(&self, p: [f64; 3]) -> Option<([f32; 2], f64)> {
        let d = sub(p, self.pos);
        let z = dot(d, self.fwd);
        if z < 0.15 {
            return None;
        }
        let x = self.centre[0] + self.focal * dot(d, self.right) / z;
        let y = self.centre[1] - self.focal * dot(d, self.up) / z;
        if !(x.is_finite() && y.is_finite()) || x.abs() > 1e5 || y.abs() > 1e5 {
            return None;
        }
        Some(([x as f32, y as f32], z))
    }

    /// How many px a metre is at `z` m ahead.
    pub fn px(&self, z: f64) -> f32 {
        (self.focal / z.max(0.15)) as f32
    }

    /// Where the horizon crosses the middle of the sheet (px), and where straight ahead along the ground
    /// meets it: the point the brushed lines run to.
    pub fn vanishing(&self) -> [f32; 2] {
        let flat = norm([self.fwd[0], self.fwd[1], 0.0]);
        let far = add(self.pos, mul(flat, 1e5));
        self.see(far)
            .map(|(p, _)| p)
            .unwrap_or([self.centre[0] as f32, 0.0])
    }
}
