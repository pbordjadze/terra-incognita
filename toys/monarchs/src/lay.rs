//! The grove laid down in pencil marks, cel by cel, the way the drawing is built up stroke by stroke: a
//! pale hatched sky, the far firs in the mist, the slope, the stream, the middle firs, the near trunks and
//! their boughs. Each mark follows its form: down the bark, out and down along the needles, across the
//! water. Laid once; the shader moves each mark a little at every drawing, so the line boils.

use crate::grove::{Bough, Grove, FAR, H, MID, NEAR, W};
use crate::mark::{vary, Mark, Pencil};
use crate::rng::Rng;

/// The pencils (colour in shade, in sun, pressure, boil).
const SKY: Pencil = Pencil::new([0.80, 0.86, 0.91], [0.98, 0.94, 0.80], 0.42, 2.4);
const MIST: Pencil = Pencil::new([0.66, 0.73, 0.75], [0.86, 0.85, 0.70], 0.55, 2.0);
const FAR_FIR: Pencil = Pencil::new([0.52, 0.62, 0.62], [0.74, 0.76, 0.56], 0.62, 1.6);
const SLOPE: Pencil = Pencil::new([0.62, 0.62, 0.56], [0.88, 0.80, 0.58], 0.5, 2.0);
const FLOOR: Pencil = Pencil::new([0.46, 0.42, 0.35], [0.80, 0.68, 0.45], 0.7, 1.8);
const LITTER: Pencil = Pencil::new([0.33, 0.26, 0.20], [0.62, 0.45, 0.25], 0.8, 1.2);
const WATER: Pencil = Pencil::new([0.62, 0.70, 0.74], [0.93, 0.93, 0.84], 0.5, 1.6);
const DEEP: Pencil = Pencil::new([0.46, 0.54, 0.60], [0.66, 0.70, 0.68], 0.6, 1.2);
const MID_NEEDLE: Pencil = Pencil::new([0.24, 0.37, 0.34], [0.54, 0.60, 0.30], 0.75, 1.2);
const MID_BARK: Pencil = Pencil::new([0.33, 0.28, 0.25], [0.58, 0.46, 0.32], 0.8, 0.8);
const BARK: Pencil = Pencil::new([0.22, 0.18, 0.16], [0.56, 0.44, 0.30], 0.85, 1.0);
const BARK_LIGHT: Pencil = Pencil::new([0.52, 0.42, 0.32], [0.90, 0.70, 0.42], 0.7, 1.0);
const NEEDLE: Pencil = Pencil::new([0.12, 0.23, 0.19], [0.40, 0.50, 0.22], 0.85, 0.9);
const NEEDLE_TIP: Pencil = Pencil::new([0.27, 0.40, 0.35], [0.66, 0.70, 0.34], 0.75, 0.9);
const TWIG: Pencil = Pencil::new([0.20, 0.15, 0.12], [0.45, 0.33, 0.22], 0.9, 0.5);

/// The marks, and where each cel's begin and end.
pub struct Laid {
    pub marks: Vec<Mark>,
    pub cels: [std::ops::Range<u32>; 3],
}

/// The parts of the drawing, in the order laid, each a slice of `Toy::warm`.
pub const PARTS: usize = 17;

pub struct Layer {
    rng: Rng,
    cels: [Vec<Mark>; 3],
    n: u32,
}

impl Layer {
    pub fn new(seed: u32) -> Layer {
        Layer {
            rng: Rng::new(seed),
            cels: [Vec::new(), Vec::new(), Vec::new()],
            n: 0,
        }
    }

    fn put(
        &mut self,
        cel: u8,
        pen: &Pencil,
        p: [f32; 2],
        a: f32,
        size: [f32; 2],
        b: Option<(usize, f32)>,
    ) {
        let [len, w] = size;
        self.n = self.n.wrapping_add(1);
        let seed = crate::rng::hash(self.n);
        let mut pen = *pen;
        pen.shade = vary(pen.shade, seed, 0.035);
        pen.lit = vary(pen.lit, seed ^ 7, 0.035);
        let m = pen.mark(p, a, len, w, seed, b);
        self.cels[cel as usize].push(m);
    }

    /// Lays part `k` of the drawing.
    pub fn part(&mut self, g: &Grove, k: usize) {
        match k {
            0 => self.sky(),
            1..=8 => self.far(g, k - 1),
            9 => self.mist(),
            10 => self.floor(g),
            11..=14 => self.middle(g, k - 11),
            15 => self.trunks(g),
            _ => self.boughs(g),
        }
    }

    pub fn done(self) -> Laid {
        let mut marks = Vec::new();
        let mut cels: [std::ops::Range<u32>; 3] = [0..0, 0..0, 0..0];
        for (i, c) in self.cels.into_iter().enumerate() {
            let a = marks.len() as u32;
            marks.extend(c);
            cels[i] = a..marks.len() as u32;
        }
        Laid { marks, cels }
    }

    fn sky(&mut self) {
        let n = (W * 690.0 * 0.06) as usize;
        for _ in 0..n {
            let p = [
                self.rng.range(-20.0, W + 20.0),
                self.rng.range(-20.0, 690.0),
            ];
            let a = -0.95 + self.rng.gauss() * 0.12;
            let mut pen = SKY;
            // bluer above, greyer toward the slope
            let u = p[1] / 690.0;
            pen.shade = [0.78 + 0.06 * u, 0.85 + 0.02 * u, 0.92 - 0.04 * u];
            let r0 = self.rng.range(5.0, 9.0);
            self.put(FAR, &pen, p, a, [r0, 0.85], None);
        }
    }

    /// The far firs, an eighth of them (`eighth` 0..8).
    fn far(&mut self, g: &Grove, eighth: usize) {
        for f in g.firs.iter().skip(eighth).step_by(8) {
            let n = (f.hw * (f.base - f.top) * 0.13) as usize;
            for _ in 0..n {
                let u = self.rng.f().sqrt();
                let y = f.top + (f.base - f.top) * u;
                // tiers: each a skirt, wider at its foot
                let tier = ((y - f.top) / 22.0).fract();
                let half = f.hw * u * (0.7 + 0.3 * tier);
                let side = if self.rng.f() < 0.5 { -1.0 } else { 1.0 };
                let x = f.x + side * half * self.rng.f().powf(0.7);
                let a = std::f32::consts::FRAC_PI_2 - side * self.rng.range(0.9, 1.3);
                let r0 = self.rng.range(4.0, 7.0);
                self.put(FAR, &FAR_FIR, [x, y], a, [r0, 0.8], None);
            }
        }
    }

    /// The mist on the slope beyond.
    fn mist(&mut self) {
        for _ in 0..2600 {
            let p = [
                self.rng.range(-20.0, W + 20.0),
                self.rng.range(590.0, 712.0),
            ];
            let a = self.rng.gauss() * 0.15;
            let r0 = self.rng.range(6.0, 11.0);
            self.put(FAR, &MIST, p, a, [r0, 0.9], None);
        }
    }

    fn floor(&mut self, g: &Grove) {
        let area = W * (H + 20.0 - g.floor);
        for _ in 0..(area * 0.12) as usize {
            let p = [
                self.rng.range(-20.0, W + 20.0),
                self.rng.range(g.floor, H + 20.0),
            ];
            let near = (p[1] - g.floor) / (H - g.floor);
            let a = self.rng.gauss() * 0.22;
            let mut pen = if p[1] < g.floor + 30.0 { SLOPE } else { FLOOR };
            pen.press *= 0.8 + 0.3 * near;
            let r0 = self.rng.range(4.0, 8.0);
            self.put(
                MID,
                &pen,
                p,
                a,
                [r0 * (0.7 + 0.5 * near), 0.8 + 0.4 * near],
                None,
            );
        }
        for _ in 0..(area * 0.03) as usize {
            let p = [
                self.rng.range(-20.0, W + 20.0),
                self.rng.range(g.floor + 20.0, H + 20.0),
            ];
            let a = self.rng.range(-1.2, 1.2);
            let r0 = self.rng.range(2.0, 4.0);
            self.put(MID, &LITTER, p, a, [r0, 0.45], None);
        }
        // the stream: across, light on its ripples
        for _ in 0..3200 {
            let x = self.rng.range(-20.0, W + 20.0);
            let off = self.rng.gauss() * 4.5;
            let y = g.stream_at(x) + off;
            let a = ((g.stream_at(x + 1.0) - g.stream_at(x - 1.0)) * 0.5).atan()
                + self.rng.gauss() * 0.06;
            let pen = if off.abs() > 6.0 { DEEP } else { WATER };
            let r0 = self.rng.range(4.0, 8.0);
            self.put(MID, &pen, [x, y], a, [r0, 0.75], None);
        }
    }

    /// The middle firs, the `k`th of them.
    fn middle(&mut self, g: &Grove, k: usize) {
        let Some((ti, t)) = g
            .trunks
            .iter()
            .enumerate()
            .filter(|(_, t)| t.cel == MID)
            .nth(k)
        else {
            return;
        };
        {
            let n = ((t.base - t.top.max(-20.0)) * 1.6) as usize;
            for _ in 0..n {
                let y = self.rng.range(t.top.max(-20.0), t.base);
                let x = t.cx(y) + self.rng.range(-1.0, 1.0) * t.half(y);
                let a = t.along(y) + self.rng.gauss() * 0.05;
                self.put(MID, &MID_BARK, [x, y], a, [4.0, 0.55], None);
            }
        }
        for (i, b) in g.boughs.iter().enumerate().filter(|(_, b)| b.trunk == ti) {
            self.bough(i, b, &MID_NEEDLE, &MID_NEEDLE, MID, 0.42);
        }
    }

    /// The near trunks: long strokes down the bark's ridges, close at the edges where the round of the
    /// trunk turns away, open in the middle where the paper shows; the side toward the light paler.
    fn trunks(&mut self, g: &Grove) {
        for t in g.trunks.iter().filter(|t| t.cel == NEAR) {
            let n = ((t.base - t.top) * (t.hw[0] + t.hw[1]) * 0.32) as usize;
            for _ in 0..n {
                let y = self.rng.range(-30.0, H + 20.0);
                let r = self.rng.f();
                let side = if self.rng.f() < 0.55 { -1.0 } else { 1.0 };
                let u = side * r.powf(0.45);
                let x = t.cx(y) + u * t.half(y);
                let pen = if u > 0.2 && self.rng.f() < 0.7 {
                    BARK_LIGHT
                } else {
                    BARK
                };
                let mut pen = pen;
                // lighter pressure across the middle, the paper between the ridges
                pen.press *= 0.55 + 0.45 * u.abs();
                let a = t.along(y) + self.rng.gauss() * 0.04;
                let r0 = self.rng.range(6.0, 16.0);
                let w = 0.55 + 0.35 * u.abs();
                self.put(NEAR, &pen, [x, y], a, [r0, w], None);
            }
            // the bark's plates: short strokes across the trunk's round, here and there
            for _ in 0..n / 14 {
                let y = self.rng.range(-30.0, H + 20.0);
                let u = self.rng.range(-0.8, 0.6);
                let x = t.cx(y) + u * t.half(y);
                let a = t.along(y) - std::f32::consts::FRAC_PI_2 + u * 0.5;
                let r0 = self.rng.range(1.5, 3.5);
                self.put(NEAR, &BARK, [x, y], a, [r0, 0.5], None);
            }
        }
    }

    fn boughs(&mut self, g: &Grove) {
        for (i, b) in g.boughs.iter().enumerate().filter(|(_, b)| b.cel == NEAR) {
            self.bough(i, b, &NEEDLE, &NEEDLE_TIP, NEAR, 0.3);
        }
    }

    /// A bough: its twig, and the needles out and down along it, darker beneath.
    fn bough(&mut self, i: usize, b: &Bough, pen: &Pencil, tip: &Pencil, cel: u8, density: f32) {
        let k = b.scale;
        for j in 0..(b.len / (2.5 * k)) as usize {
            let s = j as f32 * 2.5 * k / b.len;
            let p = b.at(s);
            let q = b.at((s + 0.02).min(1.0));
            let a = (q[1] - p[1]).atan2(q[0] - p[0]);
            self.put(cel, &TWIG, p, a, [2.2 * k, 0.55 * k], Some((i, s)));
        }
        let n = (b.len * b.thick * density) as usize;
        for _ in 0..n {
            let s = self.rng.f().powf(0.85);
            let p = b.at(s);
            let q = b.at((s + 0.02).min(1.0));
            let ta = (q[1] - p[1]).atan2(q[0] - p[0]);
            let across = self.rng.range(-0.45, 0.55) * b.depth(s);
            let at = [p[0] - ta.sin() * across, p[1] + ta.cos() * across];
            let a = ta + b.side * self.rng.range(0.25, 1.0);
            let top = across < -0.1 * b.depth(s);
            let pen = if top || self.rng.f() < 0.25 { tip } else { pen };
            let len = self.rng.range(3.5, 6.5) * k.max(0.6);
            self.put(cel, pen, at, a, [len, 0.55 * k.max(0.7)], Some((i, s)));
        }
    }
}
