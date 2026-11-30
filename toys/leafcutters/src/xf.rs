//! A piece laid on the glass: where its pin is and which way its paper faces, and the one instance the
//! stage draws for it.

use crate::cut::{Tile, PX};
use bytemuck::{Pod, Zeroable};

/// A placement: local points to stage points, `p = o + x * lx + y * ly` (a turn and, for a figure
/// facing left, a flip: the paper turned over).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xf {
    pub o: [f32; 2],
    pub x: [f32; 2],
    pub y: [f32; 2],
}

impl Xf {
    pub const ID: Xf = Xf {
        o: [0.0, 0.0],
        x: [1.0, 0.0],
        y: [0.0, 1.0],
    };

    /// At `o`, its x along `dir` (unit) and its y along `down` (unit).
    pub fn new(o: [f32; 2], dir: [f32; 2], down: [f32; 2]) -> Xf {
        Xf { o, x: dir, y: down }
    }

    /// A local point to the stage.
    pub fn at(&self, p: [f32; 2]) -> [f32; 2] {
        [
            self.o[0] + self.x[0] * p[0] + self.y[0] * p[1],
            self.o[1] + self.x[1] * p[0] + self.y[1] * p[1],
        ]
    }

    /// A local direction to the stage.
    pub fn dir(&self, d: [f32; 2]) -> [f32; 2] {
        [
            self.x[0] * d[0] + self.y[0] * d[1],
            self.x[1] * d[0] + self.y[1] * d[1],
        ]
    }

    /// A child pinned at local `j`, turned by `a` radians (positive turns local x toward local y).
    pub fn pin(&self, j: [f32; 2], a: f32) -> Xf {
        let (s, c) = a.sin_cos();
        Xf {
            o: self.at(j),
            x: self.dir([c, s]),
            y: self.dir([-s, c]),
        }
    }

    /// Scaled by `k` (a whole figure cut larger, or the stage's points to pixels).
    pub fn scaled(&self, k: f32) -> Xf {
        Xf {
            o: self.o,
            x: [self.x[0] * k, self.x[1] * k],
            y: [self.y[0] * k, self.y[1] * k],
        }
    }
}

/// A cut piece: its tile and the pin's place in it (pixels).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Piece {
    pub tile: Tile,
    pub pivot: [f32; 2],
}

/// What the stage draws a piece as.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Paper = 0,
    Shadow = 1,
}

/// One quad of paper (or its shadow) for the GPU.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Inst {
    /// The pin's place, pixels.
    pub pos: [f32; 2],
    /// Screen pixels a tile pixel along the tile's x and y.
    pub ax: [f32; 2],
    pub ay: [f32; 2],
    pub pivot: [f32; 2],
    pub uv: [f32; 4],
    pub size: [f32; 2],
    /// 0 paper, 1 shadow; the shadow's extra softness (pixels of the atlas).
    pub kind: f32,
    pub soft: f32,
    /// The paper's colour (straight sRGB) and how much light falls on it; a shadow's strength in a.
    pub color: [f32; 4],
}

impl Inst {
    /// The piece placed by `xf` (in points), drawn at `ppp` pixels a point.
    pub fn paper(piece: &Piece, xf: &Xf, ppp: f32, color: [f32; 4]) -> Inst {
        let k = ppp / PX;
        Inst {
            pos: [xf.o[0] * ppp, xf.o[1] * ppp],
            ax: [xf.x[0] * k, xf.x[1] * k],
            ay: [xf.y[0] * k, xf.y[1] * k],
            pivot: piece.pivot,
            uv: piece.tile.uv(),
            size: [piece.tile.w as f32, piece.tile.h as f32],
            kind: Kind::Paper as u8 as f32,
            soft: 0.0,
            color,
        }
    }

    /// Its shadow on what lies `lift` points below it, the lamp up and to the left.
    pub fn shadow(&self, lift: f32, ppp: f32, strength: f32) -> Inst {
        let mut s = *self;
        s.pos = [
            self.pos[0] + lift * 0.55 * ppp,
            self.pos[1] + lift * 0.85 * ppp,
        ];
        s.kind = Kind::Shadow as u8 as f32;
        s.soft = (lift * 0.9).min(10.0);
        s.color = [0.0, 0.0, 0.0, strength];
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_compose() {
        let a = Xf::new([10.0, 10.0], [1.0, 0.0], [0.0, 1.0]);
        let b = a.pin([5.0, 0.0], std::f32::consts::FRAC_PI_2);
        let p = b.at([1.0, 0.0]);
        assert!((p[0] - 15.0).abs() < 1e-5 && (p[1] - 11.0).abs() < 1e-5);
        // flipped paper: x to the left, y still down
        let f = Xf::new([0.0, 0.0], [-1.0, 0.0], [0.0, 1.0]);
        assert_eq!(f.at([2.0, 1.0]), [-2.0, 1.0]);
    }
}
