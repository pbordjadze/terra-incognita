//! One exposure: the light the open shutter lets onto the plate, as marks of brightness (a white subject's
//! share of the sun) in screen pixels. The plate (`plate.rs`) adds every exposure's marks together and
//! develops the sum: so a thing that stands still is laid down again and again and burns in, and a thing
//! that moves leaves one faint image for each opening of the disc.

use crate::lake::View;

/// One mark: the segment `a`..`b` thickened by `r` (a disc when they meet), a ring of width `ring` when
/// above zero, its edge's softness (px), and its light.
#[derive(Clone, Copy)]
pub struct Mark {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub ring: f32,
    pub soft: f32,
    pub lum: f32,
}

/// The marks of the exposures since the plate last saw them, and this exposure's weight: every fifth
/// slot in Marey's disc was cut wider, so every fifth image is the stronger.
pub struct Shot<'a> {
    pub marks: &'a mut Vec<Mark>,
    pub w: f32,
}

/// How bright the halation is beside a strong mark: light through the glass, back off its far face.
const HALATION: f32 = 0.03;

impl Shot<'_> {
    pub fn on_screen(&self, p: [f32; 2], v: &View, pad: f32) -> bool {
        p[0] > -pad && p[0] < v.w + pad && p[1] > -pad && p[1] < v.hgt + pad
    }

    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, soft: f32, lum: f32) {
        if lum.abs() < 1e-5
            || !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite())
        {
            return;
        }
        self.marks.push(Mark {
            a,
            b,
            r,
            ring: 0.0,
            soft: soft.max(0.6),
            lum: lum * self.w,
        });
    }

    pub fn disc(&mut self, c: [f32; 2], r: f32, soft: f32, lum: f32) {
        self.line(c, c, r, soft, lum);
    }

    pub fn ring(&mut self, c: [f32; 2], r: f32, width: f32, soft: f32, lum: f32) {
        if !(c[0].is_finite() && c[1].is_finite()) {
            return;
        }
        self.marks.push(Mark {
            a: c,
            b: c,
            r,
            ring: width,
            soft: soft.max(0.6),
            lum: lum * self.w,
        });
    }

    /// A bright subject's halo on the glass plate (no backing against halation in the 1880s).
    pub fn halo(&mut self, c: [f32; 2], r: f32, lum: f32) {
        self.line(c, c, r * 0.5, r, lum * HALATION);
    }

    /// A flat disc seen at a slant (a bubble in the ice): a soft filled ellipse, `blur` px softer for the
    /// ice it is seen through, its rim a little brighter.
    pub fn ellipse(&mut self, c: [f32; 2], rx: f32, ry: f32, lum: f32, blur: f32) {
        let ry = ry.min(rx);
        let half = (rx - ry).max(0.0);
        self.line(
            [c[0] - half, c[1]],
            [c[0] + half, c[1]],
            ry * 0.8,
            ry * 0.12 + blur,
            lum,
        );
        if rx > 4.0 {
            self.ring(c, rx * 0.92, (0.12 * ry).max(0.6), blur.max(0.8), lum * 0.9);
        }
    }
}
