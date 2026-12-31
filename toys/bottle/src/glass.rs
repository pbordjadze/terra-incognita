//! The friend's bottle drawn close, by hand, as a pen-and-ink illustrator draws glass: the dark glass laid in
//! a wash, modelled with hatching that runs round the body as the eye follows a cylinder (a second layer
//! crossing it down the shadowed side); the light a few ruled strokes left white; the rolled note seen
//! through the glass, tied with a string; the cork's grain stippled. Every line but the ruled ones is drawn
//! again each drawing, a little off where the last put it.

use crate::curve::{self, Nib};
use crate::note::Stroke;
use crate::pen::PROFILE;
use toy_kit::paint::Painter;

/// The bottle on the page: where its middle is, how long it is (base to lip), its turn, the drawing's number,
/// and how strong (0..1).
pub struct Glass<'a> {
    pub p: [f32; 2],
    pub len: f32,
    pub angle: f32,
    pub drawing: u32,
    pub alpha: f32,
    pub ppp: f32,
    /// the marks on the rolled note inside (the paper's points), glimpsed through the glass
    pub marks: &'a [Stroke],
}

const INK: f32 = 0.08;

impl Glass<'_> {
    /// A point `along` its length from the middle and `side` across it (of the length); +side is in shade.
    fn at(&self, along: f32, side: f32) -> [f32; 2] {
        let (s, c) = self.angle.sin_cos();
        let (u, v) = (along * self.len, side * self.len);
        [self.p[0] + s * u + c * v, self.p[1] - c * u + s * v]
    }
    fn grey(&self, g: f32, a: f32) -> [f32; 4] {
        [g, g, g, a * self.alpha]
    }
    fn nib(&self, weight: f32, g: f32, a: f32) -> Nib {
        Nib {
            weight: weight * self.len,
            ink: self.grey(g, a),
            soft: 0.7,
            boil: 0.5 * self.ppp,
        }
    }
}

/// The note's marks on the roll: the paper's width along it, its height round the near half of it, the ink
/// laid by the dip pen (`dip.rs`) from the same points as on the note, grey through the paper's back.
fn marks(pt: &mut Painter, g: &Glass, along: (f32, f32), round: f32) {
    let o = g.at(along.0, -round);
    let ax = g.at(along.1, -round);
    let ay = g.at(along.0, round);
    let unit = 1.0 / 255.0;
    let sheet = crate::dip::Sheet {
        origin: o,
        x: [(ax[0] - o[0]) * unit, (ax[1] - o[1]) * unit],
        y: [(ay[0] - o[0]) * unit, (ay[1] - o[1]) * unit],
        dark: 0.14,
        paper: 0.84,
        alpha: g.alpha,
        drawing: g.drawing,
    };
    let mut pen = crate::dip::Pen::new();
    for (i, s) in g.marks.iter().enumerate() {
        pen.stroke(pt, &sheet, &s.points, s.leg, 0.0, f32::MAX, i as u32);
    }
}

/// A few strokes of writing glimpsed on the roll, when the note's own marks are not known.
fn scribble(pt: &mut Painter, g: &Glass, work: &mut Vec<[f32; 2]>) {
    for k in 0..5 {
        let a = -0.33 + 0.075 * k as f32;
        let w = 0.02 * (1.0 + curve::wobble(k, 9, 0) * 0.5);
        stroke(
            pt,
            g,
            &[
                [a, -0.03],
                [a + w, -0.01],
                [a + 0.01, 0.015],
                [a + w * 1.5, 0.03],
            ],
            g.nib(0.0022, 0.35, 0.7),
            40 + k,
            work,
        );
    }
}

/// The glass's half-width at `along` (of the length).
fn half(along: f32) -> f32 {
    let mut last = PROFILE[0];
    for &(a, w) in PROFILE.iter() {
        if along <= a {
            let f = ((along - last.0) / (a - last.0).max(1e-4)).clamp(0.0, 1.0);
            return last.1 + (w - last.1) * f;
        }
        last = (a, w);
    }
    last.1
}

/// A line through points in the bottle's own terms (along, side), inked with `nib` as stroke `id`.
fn stroke(
    pt: &mut Painter,
    g: &Glass,
    pts: &[[f32; 2]],
    nib: Nib,
    id: u32,
    work: &mut Vec<[f32; 2]>,
) {
    let mut px: Vec<[f32; 2]> = Vec::with_capacity(pts.len());
    px.extend(pts.iter().map(|q| g.at(q[0], q[1])));
    curve::ink(pt, &px, nib, f32::MAX, id, g.drawing, &[], work);
}

/// The bottle drawn close by hand.
pub fn draw(pt: &mut Painter, g: &Glass) {
    let mut work = Vec::with_capacity(32);
    wash(pt, g);
    note(pt, g, &mut work);
    hatch(pt, g, &mut work);
    light(pt, g);
    contour(pt, g, &mut work);
    cork(pt, g, &mut work);
}

/// The dark glass in a flat wash of grey, the note's paper over it where it shows through.
fn wash(pt: &mut Painter, g: &Glass) {
    // laid across the glass in close strokes, so the wash keeps the glass's own outline, its base flat
    let n = 120;
    let glass = g.grey(0.50, 1.0);
    let r = 0.97 / n as f32 * 0.8;
    for k in 0..=n {
        let a = -0.5 + r + (0.965 - 2.0 * r) * k as f32 / n as f32;
        let w = (half(a) - r).max(0.0) * 0.98;
        pt.line(g.at(a, -w), g.at(a, w), r * g.len, 0.8, glass);
    }
}

/// The rolled note inside: a pale roll, its edge spiralling at the end, the string round it, and the marks on it
/// glimpsed through the paper; the glass's own grey glazed back over it.
fn note(pt: &mut Painter, g: &Glass, work: &mut Vec<[f32; 2]>) {
    let (a0, a1, mid, r) = (-0.40, 0.06, 0.0, 0.058);
    pt.line(
        g.at(a0, mid),
        g.at(a1, mid),
        r * g.len,
        0.8,
        g.grey(0.84, 1.0),
    );
    // what is written on it, glimpsed: the note's own marks by the same pen, wrapped round the roll
    if g.marks.is_empty() {
        scribble(pt, g, work);
    } else {
        marks(pt, g, (a0 + 0.03, a1 - 0.02), r * 0.85);
    }
    // the roll's two sides and its curled end
    for (side, id) in [(-r, 1u32), (r, 2)] {
        stroke(
            pt,
            g,
            &[[a0, side], [-0.17, side * 1.02], [a1, side * 0.98]],
            g.nib(0.0035, INK, 0.85),
            id,
            work,
        );
    }
    stroke(
        pt,
        g,
        &[
            [a1, -r],
            [a1 + 0.018, -r * 0.3],
            [a1 + 0.012, r * 0.6],
            [a1 - 0.004, r * 0.8],
            [a1 - 0.01, 0.0],
            [a1 + 0.004, -r * 0.3],
        ],
        g.nib(0.0032, INK, 0.85),
        3,
        work,
    );
    stroke(
        pt,
        g,
        &[[a0, -r], [a0 - 0.012, 0.0], [a0, r]],
        g.nib(0.003, INK, 0.8),
        4,
        work,
    );
    // the string, twice round, its ends loose
    for (k, a) in [-0.155f32, -0.14].iter().enumerate() {
        stroke(
            pt,
            g,
            &[[*a, -r * 1.05], [a + 0.006, 0.0], [*a, r * 1.05]],
            g.nib(0.004, 0.15, 0.95),
            5 + k as u32,
            work,
        );
    }
    stroke(
        pt,
        g,
        &[[-0.145, r * 1.05], [-0.12, r * 1.6], [-0.09, r * 1.7]],
        g.nib(0.0025, 0.15, 0.9),
        7,
        work,
    );
    // the glass in front of it
    pt.line(
        g.at(a0, mid),
        g.at(a1, mid),
        r * g.len,
        0.8,
        g.grey(0.45, 0.22),
    );
}

/// Hatching round the body, as a pen follows a cylinder, from the shadowed edge most of the way across; a second
/// layer crossing it down the shadow; a little on the neck.
fn hatch(pt: &mut Painter, g: &Glass, work: &mut Vec<[f32; 2]>) {
    let mut id = 100;
    let mut a = -0.47;
    while a < 0.06 {
        let w = half(a) * 0.96;
        let reach = 0.55 + 0.35 * (0.5 + 0.5 * curve::wobble(id, 1, 0));
        let v0 = w;
        let v1 = w - 2.0 * w * reach;
        // the arc bows toward the base, as rings on a cylinder seen a little from above
        let pts = [
            [a, v0],
            [a - 0.012, (v0 * 2.0 + v1) / 3.0],
            [a - 0.014, (v0 + v1 * 2.0) / 3.0],
            [a - 0.006, v1],
        ];
        stroke(pt, g, &pts, g.nib(0.0021, INK, 0.75), id, work);
        a += 0.026;
        id += 1;
    }
    // the second layer, down the shadow
    let mut a = -0.46;
    while a < 0.02 {
        let w = half(a);
        stroke(
            pt,
            g,
            &[[a, w * 0.98], [a + 0.025, w * 0.6], [a + 0.05, w * 0.25]],
            g.nib(0.0018, INK, 0.6),
            id,
            work,
        );
        a += 0.022;
        id += 1;
    }
    // the shoulder and the neck
    let mut a = 0.07;
    while a < 0.41 {
        let w = half(a) * 0.95;
        stroke(
            pt,
            g,
            &[[a, w], [a - 0.006, 0.0], [a - 0.002, -w * 0.4]],
            g.nib(0.0018, INK, 0.75),
            id,
            work,
        );
        a += 0.022;
        id += 1;
    }
}

/// The light, left white and ruled: two long strokes down the lit side, a short one on the neck, a fleck at the
/// lip.
fn light(pt: &mut Painter, g: &Glass) {
    let white = g.grey(0.96, 1.0);
    pt.line(
        g.at(-0.43, -0.112),
        g.at(-0.02, -0.112),
        0.0095 * g.len,
        0.6,
        white,
    );
    pt.line(
        g.at(-0.40, -0.088),
        g.at(-0.12, -0.088),
        0.0035 * g.len,
        0.6,
        white,
    );
    pt.line(
        g.at(0.21, -0.038),
        g.at(0.38, -0.038),
        0.006 * g.len,
        0.6,
        white,
    );
    pt.line(
        g.at(0.07, -0.118),
        g.at(0.13, -0.08),
        0.005 * g.len,
        0.6,
        white,
    );
    pt.disc(g.at(0.445, -0.045), 0.008 * g.len, 0.6, white);
}

/// The glass's edge: a curve down each side (heavier in shade), the base and its punt, the lip's two rings.
fn contour(pt: &mut Painter, g: &Glass, work: &mut Vec<[f32; 2]>) {
    for (side, weight, id) in [(-1.0f32, 0.0042, 10u32), (1.0, 0.0085, 11)] {
        let pts: Vec<[f32; 2]> = PROFILE.iter().map(|&(a, w)| [a, side * w]).collect();
        stroke(pt, g, &pts, g.nib(weight, INK, 1.0), id, work);
    }
    stroke(
        pt,
        g,
        &[
            [-0.5, -0.135],
            [-0.512, -0.06],
            [-0.512, 0.06],
            [-0.5, 0.135],
        ],
        g.nib(0.007, INK, 1.0),
        12,
        work,
    );
    stroke(
        pt,
        g,
        &[[-0.48, -0.09], [-0.468, 0.0], [-0.48, 0.09]],
        g.nib(0.003, INK, 0.7),
        13,
        work,
    );
    for (a, id) in [(0.415f32, 14u32), (0.462, 15)] {
        stroke(
            pt,
            g,
            &[[a, -0.072], [a + 0.008, 0.0], [a, 0.072]],
            g.nib(0.004, INK, 0.95),
            id,
            work,
        );
    }
}

/// The cork, a little proud of the lip, tapering out: its body in a pale wash, its edges, its top, its grain.
fn cork(pt: &mut Painter, g: &Glass, work: &mut Vec<[f32; 2]>) {
    let (a0, a1) = (0.465f32, 0.565f32);
    for k in 0..6 {
        let a = a0 + (a1 - a0) * k as f32 / 6.0;
        let b = a0 + (a1 - a0) * (k + 1) as f32 / 6.0;
        let w = (0.046 + 0.008 * (k as f32 / 6.0)) * g.len;
        pt.line(g.at(a, 0.0), g.at(b, 0.0), w, 0.7, g.grey(0.72, 1.0));
    }
    for (side, id) in [(-1.0f32, 20u32), (1.0, 21)] {
        stroke(
            pt,
            g,
            &[[a0, side * 0.046], [0.515, side * 0.05], [a1, side * 0.054]],
            g.nib(0.0045, INK, 1.0),
            id,
            work,
        );
    }
    stroke(
        pt,
        g,
        &[
            [a1, -0.054],
            [a1 + 0.012, -0.02],
            [a1 + 0.012, 0.02],
            [a1, 0.054],
            [a1 - 0.01, 0.0],
            [a1, -0.054],
        ],
        g.nib(0.004, INK, 1.0),
        22,
        work,
    );
    // the grain: stipple and short strokes, thicker on the shaded side
    for k in 0..26u32 {
        let a = a0 + 0.01 + (a1 - a0 - 0.02) * (0.5 + 0.5 * curve::wobble(k, 1, 7));
        let s = 0.045 * curve::wobble(k, 2, 7).abs().sqrt() * if k % 3 == 0 { -1.0 } else { 1.0 };
        pt.disc(g.at(a, s), 0.0028 * g.len, 0.6, g.grey(0.25, 0.9));
    }
    for k in 0..4u32 {
        let a = a0 + 0.02 + 0.022 * k as f32;
        stroke(
            pt,
            g,
            &[[a, 0.04], [a + 0.006, 0.015], [a + 0.004, -0.005]],
            g.nib(0.0022, 0.25, 0.8),
            30 + k,
            work,
        );
    }
}
