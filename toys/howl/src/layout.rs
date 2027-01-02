//! Where things stand in the picture, the same for the gouache ground (ground.wgsl reads these numbers) and
//! the wax figures painted over it: the far shore's waterline, the granite ridge the pack stands on, the
//! road where the crowd waits (a row of heads along the foot of the picture), the moon, the far shore where
//! the pack across comes out to listen, and the band of sky the howls' ribbons climb into. A television's
//! picture is wide; a phone's alone is tall, with the same night stacked up.

/// The pigments the room's wolves are told apart by (each phone's wolf its own, as numbered), chosen from
/// an encaustic painter's box (each ground into the wax as Ushev's are, so a touch dulled and warm) and kept
/// apart on an umber ground, straight RGB.
pub const PIGMENTS: [[f32; 3]; 15] = [
    [0.98, 0.78, 0.16], // cadmium yellow
    [0.93, 0.30, 0.18], // vermilion
    [0.30, 0.55, 0.98], // cobalt blue
    [0.22, 0.80, 0.58], // viridian
    [0.97, 0.52, 0.70], // rose madder
    [0.98, 0.56, 0.14], // cadmium orange
    [0.56, 0.86, 0.98], // cerulean
    [0.70, 0.48, 0.96], // dioxazine violet
    [0.66, 0.86, 0.30], // sap green
    [0.99, 0.92, 0.62], // Naples yellow
    [0.86, 0.18, 0.36], // alizarin crimson
    [0.28, 0.86, 0.86], // turquoise
    [0.82, 0.48, 0.28], // burnt sienna
    [0.92, 0.96, 0.36], // lemon yellow
    [0.96, 0.70, 0.52], // flesh ochre
];
/// The place's own wolves' voices, the far pack's and the naturalist's.
pub const BONE: [f32; 3] = [0.86, 0.78, 0.60];
pub const FAR_BLUE: [f32; 3] = [0.78, 0.82, 0.80];
pub const HUMAN: [f32; 3] = [0.93, 0.80, 0.58];
/// The figures' own wax: the dark they are blocked in (bone black and burnt umber), the half-light (raw
/// umber and ochre) and the light laid on last (cream: bleached wax, zinc white and Naples yellow).
pub const UMBER: [f32; 3] = [0.075, 0.050, 0.035];
pub const HALF: [f32; 3] = [0.34, 0.25, 0.15];
pub const CREAM: [f32; 3] = [0.93, 0.86, 0.68];

pub fn pigment(number: u8) -> [f32; 3] {
    if number == 0 {
        BONE
    } else {
        PIGMENTS[(number as usize - 1) % PIGMENTS.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub wide: bool,
    /// the far shore's waterline (y), the near shore where the crowd stands (y)
    pub shore: f32,
    pub near: f32,
    /// the ridge: its ends (x), its foot in the water (y) and its height at most (px)
    pub rx0: f32,
    pub rx1: f32,
    pub rbase: f32,
    pub rh: f32,
    /// the moon (x, y, r)
    pub moon: [f32; 3],
    /// where the pack across stands on the far shore when it comes out (x of its middle, y of its feet)
    pub far: [f32; 2],
    /// a wolf's length (px)
    pub wolf: f32,
    /// the sky band a howl's pitch is painted in: y at pitch 0 and at pitch 1
    pub low: f32,
    pub high: f32,
    /// the ribbons' speed across (px a second)
    pub speed: f32,
    /// how long a howl's ribbon takes to climb from the muzzle to its note (s): longer on a tall glass, so
    /// it sweeps up rather than standing straight
    pub climb: f32,
}

impl Layout {
    pub fn new(w: f32, h: f32) -> Layout {
        let (w, h) = (w.max(1.0), h.max(1.0));
        if w >= h {
            Layout {
                w,
                h,
                wide: true,
                shore: 0.52 * h,
                near: 0.895 * h,
                rx0: -0.02 * w,
                rx1: 0.58 * w,
                rbase: 0.76 * h,
                rh: 0.19 * h,
                moon: [0.66 * w, 0.16 * h, 0.042 * h],
                far: [0.83 * w, 0.585 * h],
                wolf: 0.20 * h,
                low: 0.42 * h,
                high: 0.07 * h,
                speed: 0.11 * w,
                climb: 1.5,
            }
        } else {
            Layout {
                w,
                h,
                wide: false,
                shore: 0.50 * h,
                near: 0.915 * h,
                rx0: -0.04 * w,
                rx1: 0.92 * w,
                rbase: 0.70 * h,
                rh: 0.12 * h,
                moon: [0.62 * w, 0.13 * h, 0.07 * w],
                far: [0.78 * w, 0.512 * h],
                wolf: 0.24 * w,
                low: 0.45 * h,
                high: 0.09 * h,
                speed: 0.15 * w,
                climb: 2.8,
            }
        }
    }

    /// The ridge's top at `x` (y), or None off its ends. ground.wgsl's `ridge_top` is the same.
    pub fn ridge_top(&self, x: f32) -> Option<f32> {
        let u = (x - self.rx0) / (self.rx1 - self.rx0);
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        Some(self.rbase - self.rh * hump(u))
    }

    /// A pitch's height in the sky.
    pub fn pitch_y(&self, p: f32) -> f32 {
        self.low + (self.high - self.low) * p.clamp(0.0, 1.0)
    }

    /// Where a wolf stands at `spot` 0..1 along the ridge, and how big (nearer, lower, a little bigger in
    /// the second row).
    pub fn stand(&self, spot: f32, row: u8) -> ([f32; 2], f32) {
        let u = 0.16 + 0.62 * spot.clamp(-0.3, 1.2);
        let x = self.rx0 + (self.rx1 - self.rx0) * u;
        let top = self.ridge_top(x).unwrap_or(self.rbase);
        let (dy, k) = if row == 1 {
            (0.22 * self.wolf, 1.08)
        } else {
            (0.03 * self.wolf, 1.0)
        };
        ([x, top + dy], self.wolf * k)
    }

    /// Where a phone's own wolf stands when it is alone (and how big): on the point's near slope, whole and
    /// in front of and below the place's pack, a little bigger for being nearer.
    pub fn own(&self) -> ([f32; 2], f32) {
        let len = 1.25 * self.wolf;
        let x = 0.12 * self.w + 0.65 * len;
        let top = self.ridge_top(x).unwrap_or(self.rbase);
        ([x, (top + 0.6 * len).min(self.rbase - 0.012 * self.h)], len)
    }

    /// The numbers ground.wgsl takes (its `u.p0`, `u.p1`, `u.p2`, `u.p3`).
    pub fn uniform(&self) -> [f32; 16] {
        [
            self.shore,
            self.near,
            self.rx0,
            self.rx1,
            self.rbase,
            self.rh,
            self.wolf,
            if self.wide { 1.0 } else { 0.0 },
            self.moon[0],
            self.moon[1],
            self.moon[2],
            self.far[0],
            self.far[1],
            0.0,
            0.0,
            0.0,
        ]
    }
}

/// The ridge's profile 0..1 along it: a granite point running out from the wooded shore on the left and
/// down into the water.
pub fn hump(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    (1.0 - u).powf(0.55) * (0.75 + 0.25 * (std::f32::consts::PI * u * 1.3).sin())
        + 0.025 * (13.0 * u).sin() * (1.0 - u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pack_stands_on_the_ridge_in_both_shapes() {
        for (w, h) in [
            (1920.0, 1080.0),
            (1179.0, 2556.0),
            (3840.0, 2160.0),
            (2048.0, 1536.0),
        ] {
            let l = Layout::new(w, h);
            for i in 0..=10 {
                let (p, s) = l.stand(i as f32 / 10.0, (i % 2) as u8);
                assert!(
                    p[0] > 0.0 && p[0] < w && p[1] > l.shore && p[1] < l.near,
                    "{w}x{h}: {p:?}"
                );
                assert!(s > 10.0);
            }
            assert!(l.pitch_y(1.0) < l.pitch_y(0.0) && l.pitch_y(0.0) < l.shore);
        }
    }
}
