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

    /// A flat ellipse (a bubble seen at a slant): its rim brightest, a faint fill.
    pub fn ellipse(&mut self, c: [f32; 2], rx: f32, ry: f32, lum: f32, ppp: f32) {
        if rx < 1.2 * ppp {
            self.disc(c, rx.max(0.5 * ppp), 0.7 * ppp, lum);
            return;
        }
        let n = ((rx / (1.5 * ppp)) as usize).clamp(14, 40);
        let at = |k: usize| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            [c[0] + a.cos() * rx, c[1] + a.sin() * ry]
        };
        let w = (0.35 * ry).clamp(0.4 * ppp, 1.1 * ppp);
        for k in 0..n {
            self.line(at(k), at(k + 1), w, 0.6 * ppp, lum);
        }
        self.line(
            [c[0] - rx * 0.5, c[1]],
            [c[0] + rx * 0.5, c[1]],
            ry * 0.45,
            ry * 0.5,
            lum * 0.12,
        );
    }
}
