//! The hand that paints one picture on the disc, as the phenakistiscope's pictures were made: drawn in a
//! fine ink line, then coloured by hand in transparent washes (Plateau painted his own first discs; the
//! printed ones of 1833 were lithographs coloured by hand). Two things of that process are kept:
//!
//! - the colour is laid after the line, by eye, so each wash sits a little off its line (the colourist's
//!   misregistration), and differently on every picture: the drawings boil when the disc spins;
//! - each figure is bent along its ring and drawn slimmer across than it stands, as the slits show them
//!   ("a bit slimmer and slightly curved").
//!
//! Everything is placed in disc coordinates: an angle round the disc and a radius (a fraction of it);
//! a figure's own frame is `u` across (its right as you look at its back from outside the circle) and `v`
//! up toward the fire, in its own height.

use std::f64::consts::TAU;
use toy_kit::paint::Painter;

/// The watercolours of the 1830s colourist's box (straight RGB).
pub const INK: [f32; 3] = [0.09, 0.065, 0.055];
pub const SEPIA: [f32; 3] = [0.40, 0.24, 0.13];
pub const SIENNA: [f32; 3] = [0.58, 0.29, 0.15];
pub const UMBER: [f32; 3] = [0.30, 0.18, 0.10];
pub const VERMILION: [f32; 3] = [0.90, 0.28, 0.12];
pub const GAMBOGE: [f32; 3] = [0.96, 0.74, 0.16];
pub const CARMINE: [f32; 3] = [0.70, 0.08, 0.20];
pub const PRUSSIAN: [f32; 3] = [0.07, 0.19, 0.38];
pub const INDIGO: [f32; 3] = [0.11, 0.12, 0.26];
/// Chinese white, for the cloth's white checks and the crests (the card itself is left bare elsewhere).
pub const WHITE: [f32; 3] = [0.95, 0.93, 0.86];

/// A small seeded random source: a picture is the same painting however often it's drawn.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// Where a figure stands: the angle of its place (radians, y down), the radius of its seat (fraction of
/// the disc) and its height (fraction of the disc).
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub angle: f64,
    pub r: f64,
    pub s: f64,
}

/// How much narrower across than tall the slits show a figure.
pub const SLIM: f64 = 0.86;

pub struct Hand<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    /// the disc's centre and radius (px), pixels a point
    pub centre: [f64; 2],
    pub radius: f64,
    pub ppp: f64,
    /// the colourist's offset for what is being coloured now (px)
    off: [f64; 2],
}

impl<'a> Hand<'a> {
    pub fn new(
        painter: &'a mut Painter,
        centre: [f64; 2],
        radius: f64,
        ppp: f64,
        seed: u64,
    ) -> Hand<'a> {
        Hand {
            painter,
            rng: Rng::new(seed),
            centre,
            radius,
            ppp,
            off: [0.0, 0.0],
        }
    }

    /// A point on the disc at `angle` and radius `r` (fraction), in pixels.
    pub fn polar(&self, angle: f64, r: f64) -> [f32; 2] {
        [
            (self.centre[0] + angle.cos() * r * self.radius) as f32,
            (self.centre[1] + angle.sin() * r * self.radius) as f32,
        ]
    }

    /// A point of a figure's own frame on the disc: bent along its ring, slimmed across.
    pub fn at(&self, f: Figure, u: f64, v: f64) -> [f32; 2] {
        let rho = (f.r - v * f.s).max(0.02);
        let a = f.angle - u * f.s * SLIM / rho;
        self.polar(a, rho)
    }

    /// Pixels for a length in disc fractions.
    pub fn px(&self, l: f64) -> f32 {
        (l * self.radius) as f32
    }

    /// The colourist moves on to a new patch: a fresh small offset from the line, up to `reach` px.
    pub fn misregister(&mut self, reach: f64) {
        let a = self.rng.unit() * TAU;
        let d = reach * self.ppp * (0.4 + 0.6 * self.rng.unit());
        self.off = [a.cos() * d, a.sin() * d];
    }

    fn shift(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] + self.off[0] as f32, p[1] + self.off[1] as f32]
    }

    /// The ink line's softness (px): a lithograph's line is crisp, with a little crayon tooth.
    fn edge(&self) -> f32 {
        (0.7 * self.ppp.sqrt()) as f32
    }

    /// An inked stroke of half-width `w` px from `a` to `b`, its pressure a little uneven.
    pub fn ink(&mut self, a: [f32; 2], b: [f32; 2], w: f32, dark: f32) {
        let press = 0.8 + 0.2 * self.rng.unit() as f32;
        let e = self.edge();
        self.painter.line(
            a,
            b,
            w,
            e,
            [INK[0], INK[1], INK[2], (dark * press).min(1.0)],
        );
    }

    /// A transparent wash of `colour` over the capsule `a`..`b` of half-width `w` px, laid off its line.
    pub fn wash(&mut self, a: [f32; 2], b: [f32; 2], w: f32, colour: [f32; 3], alpha: f32) {
        let e = self.edge() * 1.4;
        let (a, b) = (self.shift(a), self.shift(b));
        self.painter.line(
            a,
            b,
            w,
            e,
            [colour[0], colour[1], colour[2], alpha.clamp(0.0, 1.0)],
        );
    }

    /// A wash over a disc.
    pub fn blot(&mut self, c: [f32; 2], r: f32, colour: [f32; 3], alpha: f32) {
        let c = self.shift(c);
        let e = self.edge() * 1.4;
        self.painter.disc(
            c,
            r,
            e,
            [colour[0], colour[1], colour[2], alpha.clamp(0.0, 1.0)],
        );
    }

    /// A very soft wide wash (a sky, the firelight on the floor): the brush loaded and dragged wet.
    pub fn flood(&mut self, c: [f32; 2], r: f32, soft: f32, colour: [f32; 3], alpha: f32) {
        self.painter.disc(
            c,
            r,
            soft,
            [colour[0], colour[1], colour[2], alpha.clamp(0.0, 1.0)],
        );
    }

    /// A band of wash round the disc between radii, in `n` brush strokes.
    pub fn band(&mut self, r0: f64, r1: f64, from: f64, to: f64, colour: [f32; 3], alpha: f32) {
        let r = 0.5 * (r0 + r1);
        let w = self.px(0.5 * (r1 - r0));
        let n = (((to - from).abs() * r * self.radius) / (w as f64 * 1.2))
            .ceil()
            .clamp(1.0, 400.0) as usize;
        for k in 0..n {
            let a0 = from + (to - from) * k as f64 / n as f64;
            let a1 = from + (to - from) * (k + 1) as f64 / n as f64;
            let (p, q) = (self.polar(a0, r), self.polar(a1, r));
            self.painter.line(
                p,
                q,
                w,
                self.edge() * 2.0,
                [colour[0], colour[1], colour[2], alpha],
            );
        }
    }

    /// An inked ring round the disc at radius `r`, ruled by hand in short pieces.
    pub fn ring(&mut self, r: f64, w: f32, dark: f32) {
        let n = 180;
        for k in 0..n {
            let a0 = TAU * k as f64 / n as f64;
            let a1 = TAU * (k + 1) as f64 / n as f64;
            let rr = r + self.rng.signed() * 0.0006;
            let (p, q) = (self.polar(a0, rr), self.polar(a1, rr));
            self.ink(p, q, w, dark);
        }
    }
}
