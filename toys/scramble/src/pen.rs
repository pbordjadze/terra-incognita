//! The plotter's pens: liquid ink in a pen a few tenths of a millimetre wide, drawn on paper in straight
//! strokes, each a pen-down, a move, a pen-up. A stroke here is one of the painter's capsules of the pen's
//! width with an edge as hard as a pixel, its ink a little short of opaque so that where strokes cross
//! the ink lies twice and darkens, as it does on paper.

use crate::site::V2;
use toy_kit::paint::{Painter, Shape};

/// The paper and the inks (sRGB): black, the red and the blue (the crossers' two ways).
pub const PAPER: [f32; 3] = [0.952, 0.933, 0.886];
pub const INKS: [[f32; 3]; 3] = [[0.74, 0.17, 0.13], [0.12, 0.25, 0.58], [0.10, 0.10, 0.13]];
pub const BLACK: usize = 2;
/// The pen's width (points): about 0.3 mm on a print some 25 cm wide, the width of a phone.
pub const WIDTH: f32 = 0.45;

fn lin(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The pens for one drawing: widths in pixels, colours as the target wants them.
#[derive(Clone, Copy)]
pub struct Pens {
    /// pixels a point
    pub ppp: f32,
    pub w: f32,
    srgb: bool,
}

impl Pens {
    pub fn new(ppp: f32, srgb: bool) -> Pens {
        Pens {
            ppp,
            w: WIDTH * ppp,
            srgb,
        }
    }

    /// A colour (sRGB, straight) as the target takes it, premultiplied by `a`.
    pub fn colour(&self, c: [f32; 3], a: f32) -> [f32; 4] {
        let c = if self.srgb {
            [lin(c[0]), lin(c[1]), lin(c[2])]
        } else {
            c
        };
        [c[0] * a, c[1] * a, c[2] * a, a]
    }

    pub fn paper(&self) -> [f32; 4] {
        self.colour(PAPER, 1.0)
    }

    /// A stroke as `line`, but opaque: where two such strokes overlap the ink does not lie twice, so a
    /// trail's joins do not bead.
    pub fn solid(&self, p: &mut Painter, a: V2, b: V2, pen: usize, wide: f32) {
        let k = self.ppp;
        p.shapes_over.push(Shape {
            a: [a[0] * k, a[1] * k],
            b: [b[0] * k, b[1] * k],
            r: self.w * wide * 0.5,
            ring: 0.0,
            soft: 0.75,
            _pad: 0.0,
            color: self.colour(INKS[pen], 1.0),
        });
    }

    /// A stroke from `a` to `b` (points) in ink `pen`, `a` its ink (0..1), `wide` times the pen's width.
    pub fn line(&self, p: &mut Painter, a: V2, b: V2, pen: usize, ink: f32, wide: f32) {
        let k = self.ppp;
        p.shapes_over.push(Shape {
            a: [a[0] * k, a[1] * k],
            b: [b[0] * k, b[1] * k],
            r: self.w * wide * 0.5,
            ring: 0.0,
            soft: 0.75,
            _pad: 0.0,
            color: self.colour(INKS[pen], ink),
        });
    }

    /// A stroke through the points, closed if `closed`.
    pub fn path(&self, p: &mut Painter, pts: &[V2], closed: bool, pen: usize, ink: f32) {
        for w in pts.windows(2) {
            self.line(p, w[0], w[1], pen, ink, 1.0);
        }
        if closed && pts.len() > 2 {
            self.line(p, pts[pts.len() - 1], pts[0], pen, ink, 1.0);
        }
    }

    /// A circle drawn with the pen (centre and radius in points).
    pub fn circle(&self, p: &mut Painter, c: V2, r: f32, pen: usize, ink: f32) {
        let k = self.ppp;
        p.shapes_over.push(Shape {
            a: [c[0] * k, c[1] * k],
            b: [c[0] * k, c[1] * k],
            r: r * k,
            ring: self.w,
            soft: 0.75,
            _pad: 0.0,
            color: self.colour(INKS[pen], ink),
        });
    }

    /// Ink laid solid: a capsule from `a` to `b` of radius `r` (points), in pen `pen`.
    pub fn fill(&self, p: &mut Painter, a: V2, b: V2, r: f32, pen: usize) {
        let k = self.ppp;
        p.shapes_over.push(Shape {
            a: [a[0] * k, a[1] * k],
            b: [b[0] * k, b[1] * k],
            r: r * k,
            ring: 0.0,
            soft: 0.75,
            _pad: 0.0,
            color: self.colour(INKS[pen], 1.0),
        });
    }

    /// Paper laid over what was drawn before: a capsule from `a` to `b` of radius `r` (points).
    pub fn blank(&self, p: &mut Painter, a: V2, b: V2, r: f32) {
        let k = self.ppp;
        p.shapes_over.push(Shape {
            a: [a[0] * k, a[1] * k],
            b: [b[0] * k, b[1] * k],
            r: r * k,
            ring: 0.0,
            soft: 0.75,
            _pad: 0.0,
            color: self.paper(),
        });
    }
}
