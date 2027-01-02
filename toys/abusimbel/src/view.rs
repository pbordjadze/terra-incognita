//! Where we stand and what we see: a visitor in the passage into the sanctuary, among the crowd, looking in
//! along the axis at the four gods on their bench, 14 m ahead. The camera is a pinhole on the axis; a point
//! of the temple (`sun.rs`'s metres) goes to the screen in pixels, and a pixel back to the wall, floor or
//! ceiling it shows (`surface`), for the light's matte. The lens stretches what it sees upward (`SY`), as a
//! cartoon draws everything tall: the gods fill most of the frame's height, and the light's matte, cut through
//! the same lens, lands where they are drawn.

use crate::sun::{BACK, ROOMS};

/// The rooms we can see: the passage we stand in and the sanctuary beyond it.
const PASSAGE: usize = 6;
const SANCTUARY: usize = 7;

/// The eye: on the axis, a tall visitor's height, a little way into the passage.
pub const EYE: [f64; 3] = [0.0, 2.4, 46.2];

/// How much taller than wide the lens draws things.
pub const SY: f64 = 1.75;

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// pixels per unit of x/z (the lens), and the screen's centre of view
    pub f: f64,
    pub c: [f64; 2],
    pub size: [f64; 2],
    /// pixels a point
    pub ppp: f64,
}

impl View {
    pub fn new(size: [u32; 2], ppp: f64) -> View {
        let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
        // the four gods fill a phone's width; on a wide screen the lens keeps to the height
        let f = 3.03 * w.min(0.5 * h);
        View {
            f,
            c: [w * 0.5, h * 0.16],
            size: [w, h],
            ppp,
        }
    }

    /// A point of the temple on the screen (px), or None behind the eye.
    pub fn px(&self, p: [f64; 3]) -> Option<[f32; 2]> {
        let dz = p[2] - EYE[2];
        if dz < 0.05 {
            return None;
        }
        let k = self.f / dz;
        Some([
            (self.c[0] + p[0] * k) as f32,
            (self.c[1] - (p[1] - EYE[1]) * k * SY) as f32,
        ])
    }

    /// Like `px`, for points known to be in front (clamped to just ahead of the eye).
    pub fn at(&self, p: [f64; 3]) -> [f32; 2] {
        self.px([p[0], p[1], p[2].max(EYE[2] + 0.05)])
            .unwrap_or([0.0, 0.0])
    }

    /// Pixels a metre across at depth z (up, it is `SY` times this).
    pub fn scale(&self, z: f64) -> f64 {
        self.f / (z - EYE[2]).max(0.05)
    }

    /// The temple point a pixel shows (the passage's and the sanctuary's walls, floor, ceiling and back
    /// wall), and which way that surface faces: 0 floor, 1 ceiling, 2 left wall, 3 right wall, 4 back wall.
    pub fn surface(&self, q: [f64; 2]) -> ([f64; 3], u8) {
        let d = [
            (q[0] - self.c[0]) / self.f,
            -(q[1] - self.c[1]) / (self.f * SY),
            1.0,
        ];
        let mut o = EYE;
        for (i, r) in [(PASSAGE, ROOMS[PASSAGE]), (SANCTUARY, ROOMS[SANCTUARY])] {
            let end = if i == SANCTUARY { BACK } else { r.z1 };
            let mut t = end - o[2];
            let mut kind = 4u8;
            if d[0].abs() > 1e-9 {
                let tw = (d[0].signum() * r.hw - o[0]) / d[0];
                if tw < t {
                    t = tw;
                    kind = if d[0] < 0.0 { 2 } else { 3 };
                }
            }
            if d[1] < 0.0 {
                let tf = -o[1] / d[1];
                if tf < t {
                    t = tf;
                    kind = 0;
                }
            } else if d[1] > 0.0 {
                let tc = (r.h - o[1]) / d[1];
                if tc < t {
                    t = tc;
                    kind = 1;
                }
            }
            let p = [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + t];
            if kind != 4 || i == SANCTUARY {
                return (p, kind);
            }
            // at the passage's end: through into the sanctuary, or onto the wall around the doorway
            let s = ROOMS[SANCTUARY];
            if p[0].abs() > s.hw || p[1] > s.h {
                return (p, 4);
            }
            o = p;
        }
        (o, 4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_centre_looks_at_the_back_wall() {
        let v = View::new([1179, 2556], 3.0);
        let (p, k) = v.surface([v.c[0], v.c[1]]);
        assert_eq!(k, 4);
        assert!((p[2] - BACK).abs() < 1e-9);
        let (p, k) = v.surface([v.c[0], v.size[1] - 1.0]);
        assert_eq!(k, 0);
        assert!(p[2] > super::EYE[2] && p[2] < BACK);
        // round trip
        let q = v.at(p);
        assert!((q[1] as f64 - (v.size[1] - 1.0)).abs() < 0.5);
    }
}
