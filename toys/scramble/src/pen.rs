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

    /// A stroke as `line`, but opaque, its ink thinned toward the paper by `thin` (0 none, 1 all): where
    /// two such strokes overlap the ink does not lie twice, so a trail's joins do not bead.
    pub fn thinned(&self, p: &mut Painter, a: V2, b: V2, pen: usize, thin: f32, wide: f32) {
        let k = self.ppp;
        let c = INKS[pen];
        let t = thin.clamp(0.0, 1.0);
        let mix = [
            c[0] + (PAPER[0] - c[0]) * t,
            c[1] + (PAPER[1] - c[1]) * t,
            c[2] + (PAPER[2] - c[2]) * t,
        ];
        p.shapes_over.push(Shape {
            a: [a[0] * k, a[1] * k],
            b: [b[0] * k, b[1] * k],
            r: self.w * wide * 0.5,
            ring: 0.0,
            soft: 0.75,
            _pad: 0.0,
            color: self.colour(mix, 1.0),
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

    /// A quadrilateral filled as a plotter fills: its outline, then strokes across it `gap` points apart,
    /// parallel to its first side.
    pub fn hatch(&self, p: &mut Painter, q: [V2; 4], gap: f32, pen: usize, ink: f32) {
        self.path(p, &q, true, pen, ink);
        let side = |a: V2, b: V2| (a[0] - b[0]).hypot(a[1] - b[1]);
        let across = side(q[0], q[3]).max(side(q[1], q[2]));
        let n = (across / gap.max(0.1)).floor() as usize;
        for i in 1..n.min(40) {
            let k = i as f32 / n as f32;
            let a = [
                q[0][0] + (q[3][0] - q[0][0]) * k,
                q[0][1] + (q[3][1] - q[0][1]) * k,
            ];
            let b = [
                q[1][0] + (q[2][0] - q[1][0]) * k,
                q[1][1] + (q[2][1] - q[1][1]) * k,
            ];
            self.line(p, a, b, pen, ink, 1.0);
        }
    }
}
