//! The blocks the page is printed from, cut here as shapes: each block one channel of the layer, as each
//! of Hokusai's books was printed from one block for its black lines (the key block) and one for each
//! flat tint, grey and pale flesh (the Hokusai Manga's three colours). What a block holds is where its
//! colour lands; the printing (`print.wgsl`) inks each, lays the paper on it a little out of register, and
//! rubs it with the baren.
//!
//! Every shape is drawn in a seat's own frame (`Frame`): `u` across from the middle of the player's edge
//! to their right, `v` from their edge inward, in points, so each player's drum and bachi face them.

use toy_kit::paint::Painter;
use toy_kit::seats::Seat;

/// The blocks: the key block's black lines, the grey tint, the pale flesh tint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Key,
    Grey,
    Flesh,
}

impl Block {
    fn colour(self, amount: f32) -> [f32; 4] {
        let a = amount.clamp(0.0, 1.0);
        match self {
            Block::Key => [a, 0.0, 0.0, 1.0],
            Block::Grey => [0.0, a, 0.0, 1.0],
            Block::Flesh => [0.0, 0.0, a, 1.0],
        }
    }
}

/// A seat's frame on the screen, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// the middle of the player's edge (px)
    pub o: [f64; 2],
    /// the player's right and their inward, as screen directions
    pub right: [f64; 2],
    pub up: [f64; 2],
    /// pixels a point
    pub ppp: f64,
    /// the seat's size in its own frame: across and deep (points)
    pub size: [f64; 2],
}

impl Frame {
    pub fn of(seat: &Seat, ppp: f64) -> Frame {
        let size = seat.size();
        let a = seat.to_screen([0.0, 0.0]);
        let b = seat.to_screen([size[0], 0.0]);
        let c = seat.to_screen([0.0, size[1]]);
        let norm = |d: [f64; 2]| {
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
            [d[0] / l, d[1] / l]
        };
        let right = norm([b[0] - a[0], b[1] - a[1]]);
        let up = norm([c[0] - a[0], c[1] - a[1]]);
        let o = [(a[0] + b[0]) * 0.5 * ppp, (a[1] + b[1]) * 0.5 * ppp];
        Frame {
            o,
            right,
            up,
            ppp,
            size,
        }
    }

    /// A point of the frame (points) on the screen (px).
    pub fn px(&self, q: [f64; 2]) -> [f32; 2] {
        let s = self.ppp;
        [
            (self.o[0] + (self.right[0] * q[0] + self.up[0] * q[1]) * s) as f32,
            (self.o[1] + (self.right[1] * q[0] + self.up[1] * q[1]) * s) as f32,
        ]
    }

    /// A screen point (points) in the frame (points).
    pub fn local(&self, p: [f64; 2]) -> [f64; 2] {
        let d = [p[0] - self.o[0] / self.ppp, p[1] - self.o[1] / self.ppp];
        [
            d[0] * self.right[0] + d[1] * self.right[1],
            d[0] * self.up[0] + d[1] * self.up[1],
        ]
    }
}

/// The cutter: shapes into the blocks, in a frame's points.
pub struct Cut<'a> {
    pub p: &'a mut Painter,
    pub f: Frame,
}

impl Cut<'_> {
    fn w(&self, pt: f64) -> f32 {
        (pt * self.f.ppp) as f32
    }

    /// A line `width` points across, round at its ends. In the key block it is cut as the carver followed
    /// the drawing's brush line (`knife`); a tint's edge is the block's plain edge.
    pub fn line(&mut self, b: Block, a: [f64; 2], c: [f64; 2], width: f64, amount: f32) {
        if b == Block::Key {
            self.knife(a, c, width, amount);
        } else {
            self.straight(b, a, c, width, amount);
        }
    }

    fn straight(&mut self, b: Block, a: [f64; 2], c: [f64; 2], width: f64, amount: f32) {
        let (pa, pc) = (self.f.px(a), self.f.px(c));
        let r = self.w(width * 0.5);
        self.p.glow(pa, pc, r, 0.7, b.colour(amount));
    }

    /// A key-block line as the carver left it from Hokusai's brush drawing: its weight swelling and
    /// thinning along its length as the brush's pressure did, a slight waver, and the ink pooled where the
    /// brush came down and lifted (a fuller end). Its wobble is fixed by where it lies, so a line that
    /// doesn't move is cut the same way each impression.
    fn knife(&mut self, a: [f64; 2], c: [f64; 2], width: f64, amount: f32) {
        let d = [c[0] - a[0], c[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let seed = hash(a[0] * 0.37 + c[1] * 0.11, a[1] * 0.29 - c[0] * 0.07);
        if len < 4.0 {
            let w = width * (0.9 + 0.25 * seed);
            self.straight(Block::Key, a, c, w, amount);
            return;
        }
        let n = (len / 4.0).ceil().clamp(2.0, 40.0) as usize;
        let nrm = [-d[1] / len, d[0] / len];
        let at = |k: f64| {
            // the waver: a slow sway across the line, a fraction of its weight
            let sway = (wave(seed * 17.0 + k * len / 23.0) - 0.5) * width * 0.55;
            [
                a[0] + d[0] * k + nrm[0] * sway,
                a[1] + d[1] * k + nrm[1] * sway,
            ]
        };
        for i in 0..n {
            let (k0, k1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
            let km = (k0 + k1) * 0.5;
            // the brush's pressure along the line, and its fuller ends
            let press = 0.48 + 0.92 * wave(seed * 31.0 + km * len / 15.0);
            let ends = if km < 0.12 || km > 0.88 { 1.3 } else { 1.0 };
            self.straight(Block::Key, at(k0), at(k1), width * press * ends, amount);
        }
    }

    /// A line that swells in the middle, as a brush line cut into the block does (thin, full, thin).
    pub fn brush(&mut self, b: Block, a: [f64; 2], c: [f64; 2], width: f64, amount: f32) {
        let n = 5;
        for i in 0..n {
            let t0 = i as f64 / n as f64;
            let t1 = (i + 1) as f64 / n as f64;
            let tm = (t0 + t1) * 0.5;
            let w = width * (0.45 + 0.55 * (std::f64::consts::PI * tm).sin());
            let p0 = [a[0] + (c[0] - a[0]) * t0, a[1] + (c[1] - a[1]) * t0];
            let p1 = [a[0] + (c[0] - a[0]) * t1, a[1] + (c[1] - a[1]) * t1];
            self.line(b, p0, p1, w, amount);
        }
    }

    pub fn disc(&mut self, b: Block, c: [f64; 2], r: f64, amount: f32) {
        let pc = self.f.px(c);
        let rr = self.w(r);
        self.p.glow(pc, pc, rr, 0.7, b.colour(amount));
    }

    /// A soft-edged disc (a tint wiped off toward its edge, as a printer's bokashi).
    pub fn wash(&mut self, b: Block, c: [f64; 2], r: f64, soft: f64, amount: f32) {
        let pc = self.f.px(c);
        self.p
            .glow(pc, pc, self.w(r), self.w(soft), b.colour(amount));
    }

    /// A ring. In the key block it is a brush's circle, cut: swelling where the brush pressed, thinner
    /// where it ran on, its two ends overlapping a little where the stroke closed.
    pub fn ring(&mut self, b: Block, c: [f64; 2], r: f64, width: f64, amount: f32) {
        if b == Block::Key && r > 3.0 {
            let seed = hash(c[0] * 0.13 + r, c[1] * 0.17 - r * 0.5);
            let start = seed * std::f64::consts::TAU;
            let n = (r * std::f64::consts::TAU / 5.0).ceil().clamp(10.0, 120.0) as usize;
            let at = |k: f64| {
                let a = start + k * std::f64::consts::TAU * 1.03;
                let rr = r + (wave(seed * 9.0 + k * 5.0) - 0.5) * width * 0.4;
                [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
            };
            for i in 0..n {
                let (k0, k1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
                let km = (k0 + k1) * 0.5;
                // pressed down at the start, running thinner, pressed again where it closes
                let press =
                    0.6 + 0.45 * (1.0 - km * 2.2).max(0.0) + 0.5 * wave(seed * 23.0 + km * 7.0);
                self.straight(Block::Key, at(k0), at(k1), width * press, amount);
            }
            return;
        }
        let pc = self.f.px(c);
        self.p
            .glow_ring(pc, self.w(r), self.w(width), 0.7, b.colour(amount));
    }

    /// An arc of a ring over the angles `[a0, a1]` (radians, in the frame), as short strokes.
    pub fn arc(
        &mut self,
        b: Block,
        c: [f64; 2],
        r: f64,
        [a0, a1]: [f64; 2],
        width: f64,
        amount: f32,
    ) {
        let n = ((a1 - a0).abs() * r / 6.0).ceil().clamp(2.0, 48.0) as usize;
        let at = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
        let seed = hash(c[0] * 0.21 + r, c[1] * 0.19 + a0);
        for i in 0..n {
            let t0 = a0 + (a1 - a0) * i as f64 / n as f64;
            let t1 = a0 + (a1 - a0) * (i + 1) as f64 / n as f64;
            // a key line's weight swells and thins along the arc, as one brush stroke's
            let w = if b == Block::Key {
                width * (0.6 + 0.7 * wave(seed * 13.0 + (i as f64 + 0.5) / n as f64 * 4.0))
            } else {
                width
            };
            self.straight(b, at(t0), at(t1), w, amount);
        }
    }
}

/// A number 0..1 from a place, the same each time.
fn hash(x: f64, y: f64) -> f64 {
    let h = (x * 127.1 + y * 311.7).sin() * 43758.545;
    h - h.floor()
}

/// A smooth wave 0..1 along `x`, never quite repeating (two incommensurate sines).
fn wave(x: f64) -> f64 {
    0.5 + 0.3 * (x * 1.7).sin() + 0.2 * (x * 0.61 + 1.3).sin()
}
