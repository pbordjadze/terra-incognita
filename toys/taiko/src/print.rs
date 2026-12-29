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

    /// A line `width` points across, round at its ends.
    pub fn line(&mut self, b: Block, a: [f64; 2], c: [f64; 2], width: f64, amount: f32) {
        let (pa, pc) = (self.f.px(a), self.f.px(c));
        let r = self.w(width * 0.5);
        self.p.glow(pa, pc, r, 0.7, b.colour(amount));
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

    pub fn ring(&mut self, b: Block, c: [f64; 2], r: f64, width: f64, amount: f32) {
        let pc = self.f.px(c);
        self.p
            .glow_ring(pc, self.w(r), self.w(width), 0.7, b.colour(amount));
    }

    /// An arc of a ring from angle `a0` to `a1` (radians, in the frame), as short strokes.
    pub fn arc(
        &mut self,
        b: Block,
        c: [f64; 2],
        r: f64,
        a0: f64,
        a1: f64,
        width: f64,
        amount: f32,
    ) {
        let n = ((a1 - a0).abs() * r / 6.0).ceil().clamp(2.0, 48.0) as usize;
        let at = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
        for i in 0..n {
            let t0 = a0 + (a1 - a0) * i as f64 / n as f64;
            let t1 = a0 + (a1 - a0) * (i + 1) as f64 / n as f64;
            self.line(b, at(t0), at(t1), width, amount);
        }
    }
}
