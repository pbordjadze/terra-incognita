//! The pen on paper: the note's marks inked as a dip pen lays them (a Gillott nib in black drawing ink, as McCay
//! drew), swelling where the hand slowed and pressed, thinning where it ran, tapering where it set down and
//! lifted, the ink feathering a little into the paper; and the bottle drawn as a drawing, not a sign: dark glass
//! with its highlights left white, the rolled note seen through it, the cork hatched.

use crate::ink::Card;
use crate::note::Stroke;
use toy_kit::paint::Painter;

/// The ink of the newest marks, and how much an older throw's marks have faded (grey levels).
const INK: f32 = 0.07;
const FADED: f32 = 0.11;

/// The pen's half-width for each segment of a stroke of points (pixels), from how fast the hand went.
fn widths(pts: &[[f32; 2]], base: f32, out: &mut Vec<f32>) {
    out.clear();
    let n = pts.len().saturating_sub(1);
    let mut w = base;
    for i in 0..n {
        let (a, b) = (pts[i], pts[i + 1]);
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let speed = (l / (base * 4.0)).clamp(0.3, 3.0);
        let target = base * (1.45 - 0.32 * speed).clamp(0.45, 1.45);
        w = w * 0.55 + target * 0.45;
        let ends = ((i + 1).min(n - i) as f32 / 3.0).min(1.0);
        out.push(w * if n >= 3 { 0.4 + 0.6 * ends } else { 1.0 });
    }
}

/// The note's marks in ink on the paper, as far as `ink` of their length has been drawn (all of it: f32::MAX);
/// older throws' marks a little faded. Returns the length there is to draw.
pub fn note(
    pt: &mut Painter,
    card: &Card,
    strokes: &[Stroke],
    legs: usize,
    ink: f32,
    open: f32,
    ppp: f32,
) -> f32 {
    let mut left = ink;
    let mut all = 0.0;
    let base = 1.7 * ppp;
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(256);
    let mut ws: Vec<f32> = Vec::with_capacity(256);
    for s in strokes.iter().filter(|s| !s.points.is_empty()) {
        let age = legs.saturating_sub(1 + s.leg as usize) as f32;
        let g = (INK + FADED * age).min(0.45);
        let c = [g, g, g, 0.93 * open];
        let feather = [g, g, g, 0.12 * open];
        pts.clear();
        pts.extend(s.points.iter().map(|p| card.px(*p)));
        if pts.len() == 1 && left > 0.0 {
            // a dot: the nib set down, a little blot
            pt.disc(pts[0], base * 1.5, 0.8, c);
            pt.disc(pts[0], base * 2.1, 1.2, feather);
        }
        widths(&pts, base, &mut ws);
        for (i, w) in ws.iter().enumerate() {
            let (a, b) = (pts[i], pts[i + 1]);
            let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            all += l;
            if left > 0.0 {
                let f = (left / l.max(1e-3)).min(1.0);
                let e = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
                pt.line(a, e, w * 1.5, 1.4, feather);
                pt.line(a, e, *w, 0.7, c);
                left -= l;
            }
        }
        // where the nib set down, a touch more ink
        if pts.len() > 1 && ink > 0.0 {
            pt.disc(pts[0], ws.first().copied().unwrap_or(base) * 1.15, 0.7, c);
        }
        all += 1.0;
        left -= 1.0;
    }
    all
}

/// The glass's half-width along its length (of the length, base to lip): the body, the shoulder, the neck, the
/// lip.
const PROFILE: [(f32, f32); 10] = [
    (-0.50, 0.135),
    (-0.47, 0.150),
    (0.02, 0.150),
    (0.09, 0.135),
    (0.15, 0.095),
    (0.20, 0.060),
    (0.41, 0.055),
    (0.42, 0.072),
    (0.46, 0.072),
    (0.47, 0.052),
];

/// A bottle being drawn: where, how big, turned how far, in what greys.
struct Drawing {
    p: [f32; 2],
    len: f32,
    sc: (f32, f32),
    filled: bool,
    ink: f32,
    light: f32,
    alpha: f32,
}

impl Drawing {
    /// A point `along` its length from the middle and `side` across it (of the length).
    fn at(&self, along: f32, side: f32) -> [f32; 2] {
        let (s, c) = self.sc;
        let (u, v) = (along * self.len, side * self.len);
        [self.p[0] + s * u + c * v, self.p[1] - c * u + s * v]
    }
    fn grey(&self, g: f32) -> [f32; 4] {
        [g, g, g, self.alpha]
    }
    fn pen(&self) -> f32 {
        (self.len * 0.011).max(0.7)
    }
}

/// A bottle drawn in ink: at `p` (its middle, pixels), `len` from base to cork, at `angle` (radians from upright,
/// clockwise). `filled`: dark glass with its highlights left white, as a silhouette on the sea; otherwise the
/// glass drawn in outline and hatched, as a drawing on paper. `ink` and `light` are the ink's and the ground's
/// grey; `alpha` the drawing's strength.
#[allow(clippy::too_many_arguments)] // a drawing's place, size, turn, kind, two greys and strength
pub fn bottle(
    pt: &mut Painter,
    p: [f32; 2],
    len: f32,
    angle: f32,
    filled: bool,
    ink: f32,
    light: f32,
    alpha: f32,
) {
    let d = Drawing {
        p,
        len,
        sc: angle.sin_cos(),
        filled,
        ink,
        light,
        alpha,
    };
    glass(pt, &d);
    inside(pt, &d);
    shade(pt, &d);
    cork_of(pt, &d);
}

/// The glass: filled, if it is, and its contour round both sides and the base, heavier on the shadowed side.
fn glass(pt: &mut Painter, d: &Drawing) {
    let (dark, pen, len) = (d.grey(d.ink), d.pen(), d.len);
    if d.filled {
        pt.line(d.at(-0.36, 0.0), d.at(0.02, 0.0), len * 0.148, 0.8, dark);
        for k in 0..5 {
            let f = k as f32 / 4.0;
            pt.disc(
                d.at(0.02 + 0.18 * f, 0.0),
                len * (0.148 - 0.09 * f),
                0.8,
                dark,
            );
        }
        pt.line(d.at(0.2, 0.0), d.at(0.42, 0.0), len * 0.055, 0.8, dark);
        pt.line(d.at(0.42, 0.0), d.at(0.46, 0.0), len * 0.07, 0.8, dark);
    }
    for side in [-1.0f32, 1.0] {
        let w = if side > 0.0 { 1.6 } else { 0.8 };
        for k in 1..PROFILE.len() {
            let (a0, w0) = PROFILE[k - 1];
            let (a1, w1) = PROFILE[k];
            pt.line(d.at(a0, side * w0), d.at(a1, side * w1), pen * w, 0.6, dark);
        }
    }
    pt.line(d.at(-0.50, -0.135), d.at(-0.505, 0.0), pen * 1.1, 0.6, dark);
    pt.line(d.at(-0.505, 0.0), d.at(-0.50, 0.135), pen * 1.3, 0.6, dark);
}

/// The rolled note seen through the glass: a little cylinder of paper, tied.
fn inside(pt: &mut Painter, d: &Drawing) {
    let (dark, pen) = (d.grey(d.ink), d.pen());
    let paper = d.grey(d.light * 0.85 + d.ink * 0.15);
    let (edge, end, tie) = if d.filled {
        (d.grey(d.ink * 0.4 + d.light * 0.6), paper, dark)
    } else {
        (dark, dark, dark)
    };
    if d.filled {
        pt.line(d.at(-0.33, 0.01), d.at(0.0, 0.01), d.len * 0.05, 0.7, paper);
    }
    for side in [-0.05f32, 0.07] {
        pt.line(d.at(-0.33, side), d.at(0.0, side), pen * 0.7, 0.6, edge);
    }
    pt.line(d.at(0.0, -0.05), d.at(0.01, 0.07), pen * 0.8, 0.6, end);
    pt.line(d.at(-0.17, -0.055), d.at(-0.16, 0.075), pen * 1.0, 0.6, tie);
}

/// The light and the shade: on dark glass the highlights left white (a long glint down the lit side, a short
/// one on the shoulder, a fleck at the lip); drawn in outline, hatching down the shadowed side.
fn shade(pt: &mut Painter, d: &Drawing) {
    let pen = d.pen();
    if d.filled {
        let pale = d.grey(d.light);
        pt.line(
            d.at(-0.40, -0.10),
            d.at(-0.04, -0.105),
            pen * 1.4,
            0.7,
            pale,
        );
        pt.line(d.at(0.08, -0.085), d.at(0.13, -0.06), pen * 1.0, 0.7, pale);
        pt.disc(d.at(0.44, -0.035), pen * 1.0, 0.6, pale);
        return;
    }
    let hatch = d.grey(d.ink * 0.6 + d.light * 0.4);
    for k in 0..9 {
        let a = -0.46 + 0.055 * k as f32;
        pt.line(
            d.at(a, 0.075),
            d.at(a + 0.035, 0.14),
            pen * 0.55,
            0.5,
            hatch,
        );
    }
    for k in 0..4 {
        let a = 0.22 + 0.05 * k as f32;
        pt.line(d.at(a, 0.015), d.at(a + 0.025, 0.05), pen * 0.5, 0.5, hatch);
    }
}

/// The cork: a little proud of the lip, its grain hatched.
fn cork_of(pt: &mut Painter, d: &Drawing) {
    let (dark, pen) = (d.grey(d.ink), d.pen());
    let cork = d.grey(if d.filled {
        d.light * 0.62 + d.ink * 0.38
    } else {
        d.light
    });
    pt.line(d.at(0.475, 0.0), d.at(0.53, 0.0), d.len * 0.042, 0.6, cork);
    for side in [-1.0f32, 1.0] {
        pt.line(
            d.at(0.47, side * 0.045),
            d.at(0.555, side * 0.04),
            pen * 0.8,
            0.5,
            dark,
        );
    }
    pt.line(d.at(0.555, -0.04), d.at(0.555, 0.04), pen * 0.8, 0.5, dark);
    for k in 0..3 {
        let u = 0.485 + 0.022 * k as f32;
        pt.line(
            d.at(u, -0.035),
            d.at(u + 0.015, 0.035),
            pen * 0.5,
            0.5,
            dark,
        );
    }
}

/// The bottle drawn at the paper's foot (tap it to throw), lying on a few strokes of water, rocking a little.
pub fn cork(pt: &mut Painter, card: &Card, open: f32, t: f64) {
    let len = card.cork[2] * 1.35;
    let a = 1.22 + 0.07 * (t as f32 * 2.2).sin();
    let p = [card.cork[0], card.cork[1] - len * 0.06];
    let pen = (len * 0.012).max(0.8);
    let ink = [INK, INK, INK, 0.85 * open];
    // the water under it, three strokes of the pen
    for (k, (dx, dy, w)) in [
        (-0.55f32, 0.16f32, 0.5f32),
        (0.05, 0.19, 0.6),
        (0.5, 0.15, 0.35),
    ]
    .iter()
    .enumerate()
    {
        let x0 = p[0] + dx * len;
        let y0 = p[1] + dy * len;
        let n = 8;
        let mut last = [x0, y0];
        for i in 1..=n {
            let f = i as f32 / n as f32;
            let q = [
                x0 + f * w * len,
                y0 - (f * std::f32::consts::PI * 1.5 + k as f32).sin() * len * 0.025,
            ];
            let taper = 0.5 + 0.8 * (f * std::f32::consts::PI).sin();
            pt.line(last, q, pen * taper, 0.6, ink);
            last = q;
        }
    }
    bottle(pt, p, len, a, false, INK, 0.86, open);
}
