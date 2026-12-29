//! Torn paper: the pieces a cut-out animator tears rather than cuts, as the stones' layers are. A piece is
//! a lumpy round (a few slow bulges, the same for every layer of one stone, so its layers nest, as a
//! hailstone's lobes grow outward ring on ring), its edge torn a little unevenly, and torn paper shows a
//! pale fringe of fibres where it tore. Each piece is laid as a disc and a fan of round-ended strokes out
//! to its edge, so its outline is the tear's, not a compass's.

use std::f32::consts::TAU;
use toy_kit::paint::Painter;

/// A number in 0..1 for an integer (a hash: the same piece tears the same way every drawing).
pub fn hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// The bulges of one stone (or thing): their phases and how deep the tear's nicks go.
#[derive(Clone, Copy)]
pub struct Lumps {
    ph: [f32; 3],
    seed: u32,
}

impl Lumps {
    pub fn of(seed: u32) -> Lumps {
        Lumps {
            ph: [
                hash(seed) * TAU,
                hash(seed ^ 0x51) * TAU,
                hash(seed ^ 0xa3) * TAU,
            ],
            seed,
        }
    }
    /// The bulge at angle `a`, -1..1.
    pub fn at(&self, a: f32) -> f32 {
        0.55 * (3.0 * a + self.ph[0]).cos()
            + 0.30 * (5.0 * a + self.ph[1]).cos()
            + 0.15 * (7.0 * a + self.ph[2]).cos()
    }
}

/// A piece to tear: its centre and radius (pixels), how lumpy (a share of its radius), squashed across
/// or down (1, 1 round), how soft its edge (pixels), and which tear (each layer its own).
#[derive(Clone, Copy)]
pub struct Piece {
    pub c: [f32; 2],
    pub r: f32,
    pub lumpy: f32,
    pub squash: [f32; 2],
    pub soft: f32,
    pub tear: u32,
}

impl Piece {
    pub fn round(c: [f32; 2], r: f32, lumpy: f32, tear: u32) -> Piece {
        Piece {
            c,
            r,
            lumpy,
            squash: [1.0, 1.0],
            soft: 0.8,
            tear,
        }
    }
    /// The same piece moved by `o` and grown by `dr` (pixels): its shadow, its fringe.
    pub fn moved(&self, o: [f32; 2], dr: f32, soft: f32) -> Piece {
        Piece {
            c: [self.c[0] + o[0], self.c[1] + o[1]],
            r: self.r + dr,
            soft,
            ..*self
        }
    }
    /// Where its edge is at angle `a` (pixels from its centre, across and down).
    pub fn edge(&self, lumps: &Lumps, a: f32) -> [f32; 2] {
        let r = self.r * (1.0 + self.lumpy * lumps.at(a));
        [a.cos() * r * self.squash[0], a.sin() * r * self.squash[1]]
    }
}

/// Lays `piece`, in `color`, torn to `lumps`.
pub fn tear(p: &mut Painter, lumps: &Lumps, piece: &Piece, color: [f32; 4]) {
    let r = piece.r;
    if r <= 0.3 {
        return;
    }
    let squash = piece.squash[0].min(piece.squash[1]);
    let n = ((r / 2.2) as usize).clamp(12, 48);
    p.disc(
        piece.c,
        r * (1.0 - piece.lumpy) * 0.62 * squash,
        piece.soft,
        color,
    );
    let c = piece.c;
    for j in 0..n {
        let a = j as f32 / n as f32 * TAU;
        let nick =
            1.0 + 0.05 * (hash(lumps.seed ^ piece.tear.wrapping_mul(977) ^ (j as u32 * 131)) - 0.5);
        let e = piece.edge(lumps, a);
        let e = [e[0] * nick, e[1] * nick];
        let len = (e[0] * e[0] + e[1] * e[1]).sqrt().max(0.01);
        let rb = (TAU * len / n as f32 * 0.9).clamp(0.6, len * 0.45);
        let k_out = ((len - rb) / len).max(0.45);
        p.line(
            [c[0] + e[0] * 0.45, c[1] + e[1] * 0.45],
            [c[0] + e[0] * k_out, c[1] + e[1] * k_out],
            rb,
            piece.soft,
            color,
        );
    }
}

/// A piece laid on what is under it: its shadow, its torn fringe, then itself.
pub fn lay(p: &mut Painter, lumps: &Lumps, piece: &Piece, color: [f32; 4], shadow: f32) {
    let a = color[3];
    let sh = shadow;
    if sh > 0.0 {
        tear(
            p,
            lumps,
            &piece.moved([sh, sh * 1.4], 0.3, sh * 1.6),
            [0.0, 0.0, 0.05, 0.26 * a],
        );
    }
    let fringe = (piece.r * 0.035).clamp(0.6, 2.4);
    tear(
        p,
        lumps,
        &piece.moved([0.0, 0.0], fringe, piece.soft + fringe * 0.8),
        [0.99, 0.98, 0.95, 0.9 * a],
    );
    tear(p, lumps, piece, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stones_layers_nest_however_it_bulges() {
        let l = Lumps::of(7);
        for i in 0..64 {
            let a = i as f32 / 64.0 * TAU;
            let inner = Piece::round([0.0, 0.0], 10.0, 0.08, 0).edge(&l, a);
            let outer = Piece::round([0.0, 0.0], 12.0, 0.1, 1).edge(&l, a);
            assert!(inner[0].hypot(inner[1]) < outer[0].hypot(outer[1]));
        }
        assert!((0..100).all(|i| (0.0..1.0).contains(&hash(i))));
    }
}
