//! The painter's hand: strokes laid as segments for the glass (glass.rs), in board pixels. A stroke is a
//! line of points the brush follows, its width swelling where it's pressed and lifting at its ends, loaded
//! with a colour, picking up the wet paint it passes over.

use crate::glass::{Seg, MAX_SEGS};

/// A brush's kind (glass.wgsl).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Brush,
    Knife,
    Dab,
    /// a dry brush pulled through the wet paint, carrying it along (its colour only tints)
    Smear,
}

pub struct Hand {
    pub segs: Vec<Seg>,
    /// board px per point
    pub ppp: f32,
    seed: u32,
}

/// A hash of two numbers to 0..1.
pub fn hash(a: u32, b: u32) -> f32 {
    let mut v = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x27D4_EB2F;
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    v = v.wrapping_mul(0x297A_2D39);
    v ^= v >> 15;
    (v & 0xFF_FFFF) as f32 / 16_777_216.0
}

impl Hand {
    pub fn new(ppp: f32) -> Hand {
        Hand {
            segs: Vec::with_capacity(MAX_SEGS),
            ppp,
            seed: 1,
        }
    }

    pub fn clear(&mut self) {
        self.segs.clear();
    }

    pub fn full(&self) -> bool {
        self.segs.len() + 32 >= MAX_SEGS
    }

    /// A stroke along `pts` (points), `width` (points, its full width at its fullest), its paint, how
    /// loaded the brush is (0..1: a dry brush breaks up sooner), and how much of the wet paint under it
    /// it drags along (0..1).
    pub fn stroke(
        &mut self,
        pts: &[[f32; 2]],
        width: f32,
        color: [f32; 3],
        load: f32,
        pickup: f32,
    ) {
        self.lay(pts, width, color, load, pickup, Tool::Brush);
    }

    pub fn lay(
        &mut self,
        pts: &[[f32; 2]],
        width: f32,
        color: [f32; 3],
        load: f32,
        pickup: f32,
        tool: Tool,
    ) {
        if pts.len() < 2 || self.full() || width.is_nan() || width <= 0.05 {
            return;
        }
        let k = self.ppp;
        let mut total = 0.0;
        for w in pts.windows(2) {
            total += ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt() * k;
        }
        if !total.is_finite() {
            return;
        }
        self.seed = self.seed.wrapping_add(1);
        let seed = hash(self.seed, pts.len() as u32) * 97.0;
        let n = pts.len() - 1;
        let half = width * 0.5 * k;
        // pressed down after it lands, lifting off at the end
        let press = |u: f32| half * (0.55 + 0.45 * (std::f32::consts::PI * (0.12 + 0.8 * u)).sin());
        let mut run = 0.0;
        for i in 0..n {
            let a = [pts[i][0] * k, pts[i][1] * k];
            let b = [pts[i + 1][0] * k, pts[i + 1][1] * k];
            let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            let (ua, ub) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            self.segs.push(Seg {
                ab: [a[0], a[1], b[0], b[1]],
                ws: [press(ua), press(ub), run, run + l],
                color: [color[0], color[1], color[2], load],
                p: [seed, total.max(1.0), pickup, tool_kind(tool)],
            });
            run += l;
        }
    }

    /// The wet paint on the board pulled along `pts` (points), `width` wide, `drag` how far (0..1), the
    /// stroke's `tint` mixed in by `tint` (0..1).
    pub fn smear(&mut self, pts: &[[f32; 2]], width: f32, tint: [f32; 3], drag: f32, amount: f32) {
        self.lay(pts, width, tint, drag, amount, Tool::Smear);
    }

    /// A round dab of the brush's tip at `c` (points), `r` its radius.
    pub fn dab(&mut self, c: [f32; 2], r: f32, color: [f32; 3], pickup: f32) {
        self.lay(
            &[[c[0] - r * 0.3, c[1]], [c[0] + r * 0.3, c[1]]],
            r * 2.0,
            color,
            1.0,
            pickup,
            Tool::Dab,
        );
    }
}

fn tool_kind(t: Tool) -> f32 {
    match t {
        Tool::Brush => 0.0,
        Tool::Knife => 1.0,
        Tool::Dab => 2.0,
        Tool::Smear => 3.0,
    }
}

/// Colours mixed on the palette.
pub fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A colour a little off, as mixed again for each stroke.
pub fn vary(c: [f32; 3], h: f32, amount: f32) -> [f32; 3] {
    let d = (h - 0.5) * amount;
    [
        (c[0] + d * 1.1).clamp(0.0, 1.0),
        (c[1] + d).clamp(0.0, 1.0),
        (c[2] + d * 0.9).clamp(0.0, 1.0),
    ]
}
