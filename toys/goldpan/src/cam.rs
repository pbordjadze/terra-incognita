//! The camera that took the reel's photographs: for most of a pan it looks down over the panner's hands
//! at the whole pan and the bank, but when the gold shows in the bottom the cameraman closes in on it,
//! then follows it down to the scale for the weighing, and draws back as the next scoop goes in. Every
//! mark of a card goes through it, so a close shot is painted sharp (the print's grain, `card.wgsl`,
//! stays the print's own: a closer photograph on the same paper).

use crate::round::{Stage, FILL_S};
use crate::scene::Place;
use toy_kit::paint::Painter;

/// The painter, seen through the camera: `z` its closeness (1 the whole scene) and `at` the sheet's point
/// in the middle of the view.
pub struct Cam {
    pub pt: Painter,
    z: f32,
    at: [f32; 2],
    mid: [f32; 2],
}

impl Cam {
    pub fn new(pt: Painter) -> Cam {
        Cam {
            pt,
            z: 1.0,
            at: [0.0; 2],
            mid: [0.0; 2],
        }
    }

    /// Points the camera for a card of `stage`, `t` seconds into it.
    pub fn aim(&mut self, place: Place, stage: Stage, t: f64) {
        let [w, h] = place.size;
        let whole = (1.0, [w * 0.5, h * 0.5]);
        let pan = (1.55, [place.c[0], place.c[1] + place.r * 0.05]);
        let scale = (1.62, [w * 0.5, h * 0.74]);
        let ease = |x: f64| {
            let x = x.clamp(0.0, 1.0) as f32;
            x * x * (3.0 - 2.0 * x)
        };
        let mix = |a: (f32, [f32; 2]), b: (f32, [f32; 2]), k: f32| {
            (
                a.0 + (b.0 - a.0) * k,
                [
                    a.1[0] + (b.1[0] - a.1[0]) * k,
                    a.1[1] + (b.1[1] - a.1[1]) * k,
                ],
            )
        };
        let (z, at) = match stage {
            Stage::Panning { .. } | Stage::Waiting { .. } => whole,
            Stage::Tail { .. } => mix(whole, pan, ease(t / 0.9)),
            Stage::Weigh { .. } => mix(pan, scale, ease((t - 0.25) / 1.3)),
            Stage::Fill { .. } => mix(scale, whole, ease(t / (FILL_S * 0.8))),
        };
        // (never past the sheet's edge)
        let (hw, hh) = (w * 0.5 / z, h * 0.5 / z);
        self.z = z;
        self.at = [at[0].clamp(hw, w - hw), at[1].clamp(hh, h - hh)];
        self.mid = [w * 0.5, h * 0.5];
    }

    fn p(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.at[0]) * self.z + self.mid[0],
            (p[1] - self.at[1]) * self.z + self.mid[1],
        ]
    }

    pub fn disc(&mut self, c: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        let c = self.p(c);
        self.pt.disc(c, r * self.z, soft * self.z, color);
    }
    pub fn ring(&mut self, c: [f32; 2], r: f32, width: f32, soft: f32, color: [f32; 4]) {
        let c = self.p(c);
        let z = self.z;
        self.pt.ring(c, r * z, width * z, soft * z, color);
    }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        let (a, b) = (self.p(a), self.p(b));
        self.pt.line(a, b, r * self.z, soft * self.z, color);
    }
    pub fn glow(&mut self, a: [f32; 2], b: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        let (a, b) = (self.p(a), self.p(b));
        self.pt.glow(a, b, r * self.z, soft * self.z, color);
    }
}
