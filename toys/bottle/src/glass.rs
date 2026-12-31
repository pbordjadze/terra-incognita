//! The friend's bottle drawn close, by hand, as McCay inked glass on a cel: nothing in it is a fill but the
//! paper. The dark glass is line and solid black: the shadowed side laid in black with the pen, its inner edge
//! ragged where the strokes stop; hatching that follows the glass round (each line a ring of the cylinder,
//! bowed as the eye looks a little down on it, broken where the hand lifted), crossed again down the shadow;
//! the light is bare paper the hatching leaves, its edges cut ragged by where each line ends. The rolled note
//! is seen through it, the friend's marks on it by the same dip pen (`dip.rs`); the cork stippled. Where the
//! sea closes over the glass, its lines go on under the water lighter and broken, as seen through it, and the
//! sea's own lines show through. Every line is drawn again each drawing, a little off where the last put it.

use crate::curve::{self, Nib};
use crate::note::Stroke;
use crate::pen::PROFILE;
use toy_kit::paint::Painter;

/// The water's surface across the bottle: its height (pixels) every `dx` from `x0`.
pub struct Water {
    pub x0: f32,
    pub dx: f32,
    pub y: Vec<f32>,
}

impl Water {
    /// The surface's height at `x`, carried on level past its ends.
    pub fn at(&self, x: f32) -> f32 {
        let n = self.y.len();
        if n == 0 {
            return f32::MAX;
        }
        let f = ((x - self.x0) / self.dx).clamp(0.0, (n - 1) as f32);
        let i = (f.floor() as usize).min(n.saturating_sub(2));
        let u = f - i as f32;
        let b = self.y.get(i + 1).copied().unwrap_or(self.y[i]);
        self.y[i] + (b - self.y[i]) * u
    }
}

/// The bottle on the page: where its middle is, how long it is (base to lip), its turn, the drawing's number,
/// and how strong (0..1).
pub struct Glass<'a> {
    pub p: [f32; 2],
    pub len: f32,
    pub angle: f32,
    pub drawing: u32,
    pub alpha: f32,
    pub ppp: f32,
    /// the paper's grey behind it (the cel's white where it lies)
    pub paper: f32,
    /// the marks on the rolled note inside (the paper's points), glimpsed through the glass
    pub marks: &'a [Stroke],
    /// the sea's surface, where the bottle rides in it
    pub water: Option<&'a Water>,
}

const INK: f32 = 0.06;
/// The rolled note inside: from, to (along), and its radius.
const ROLL: (f32, f32, f32) = (-0.40, 0.06, 0.062);
/// How far a ring of the glass bows toward the base (of the length).
const BOW: f32 = 0.016;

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
            weight: (weight * self.len).max(0.45 * self.ppp),
            ink: self.grey(g, a),
            soft: 0.7,
            boil: 1.1 * self.ppp,
        }
    }
    /// Under the sea's surface.
    fn wet(&self, q: [f32; 2]) -> bool {
        self.water.is_some_and(|w| q[1] > w.at(q[0]) + self.ppp)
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

/// A line through points in the bottle's own terms (along, side), inked with `nib` as stroke `id`: boiled at
/// its own points, followed round its curve, and where it goes under the water drawn on lighter and broken
/// (and some lines not at all), as glass seen through the sea.
fn stroke(pt: &mut Painter, g: &Glass, pts: &[[f32; 2]], nib: Nib, id: u32, work: &mut Work) {
    // the hand's wobble is its own size, not the line's: a short tick boils by less than a long ring
    let long: f32 = pts
        .windows(2)
        .map(|w| {
            let (a, b) = (g.at(w[0][0], w[0][1]), g.at(w[1][0], w[1][1]));
            (b[0] - a[0]).hypot(b[1] - a[1])
        })
        .sum();
    let boil = nib.boil.min(0.08 * long);
    work.px.clear();
    work.px.extend(pts.iter().enumerate().map(|(j, q)| {
        let p = g.at(q[0], q[1]);
        [
            p[0] + boil * curve::wobble(id, 2 * j as u32, g.drawing),
            p[1] + boil * curve::wobble(id, 2 * j as u32 + 1, g.drawing),
        ]
    }));
    let steady = Nib { boil: 0.0, ..nib };
    if g.water.is_none() {
        curve::ink(
            pt,
            &work.px,
            steady,
            f32::MAX,
            id,
            g.drawing,
            &[],
            &mut work.scratch,
        );
        return;
    }
    // along the curve a few pixels apart, in runs above and below the water
    work.dense.clear();
    let step = 5.0 * g.ppp;
    for i in 0..work.px.len().saturating_sub(1) {
        let (a, b) = (work.px[i], work.px[i + 1]);
        let n = (((b[0] - a[0]).hypot(b[1] - a[1]) / step).ceil() as usize).clamp(1, 40);
        let from = usize::from(i > 0);
        work.dense
            .extend((from..=n).map(|k| curve::at(&work.px, i, k as f32 / n as f32)));
    }
    let under = Nib {
        weight: (nib.weight * 0.55).max(0.4 * g.ppp),
        ink: [0.4, 0.4, 0.4, nib.ink[3] * 0.75],
        ..steady
    };
    // under the water the glass's edge is seen, and only a line here and there of its hatching
    let seen = id < 100 || curve::wobble(id, 77, 0) > 0.8;
    let mut from = 0;
    let n = work.dense.len();
    while from < n {
        let wet = g.wet(work.dense[from]);
        let mut to = from;
        while to + 1 < n && g.wet(work.dense[to + 1]) == wet {
            to += 1;
        }
        let run = &work.dense[from..=(to + 1).min(n - 1)];
        if !wet {
            curve::ink(
                pt,
                run,
                steady,
                f32::MAX,
                id,
                g.drawing,
                &[],
                &mut work.scratch,
            );
        } else if seen {
            // broken: dashes of a few places, a gap of one or two
            let mut k = 0;
            while k + 1 < run.len() {
                let len = 2 + (curve::wobble(id, 80 + k as u32, 0).abs() * 4.0) as usize;
                let end = (k + len).min(run.len() - 1);
                curve::ink(
                    pt,
                    &run[k..=end],
                    under,
                    f32::MAX,
                    id + k as u32,
                    g.drawing,
                    &[],
                    &mut work.scratch,
                );
                k = end + 1 + usize::from(curve::wobble(id, 90 + k as u32, 0) > 0.0);
            }
        }
        from = to + 1;
    }
}

/// Scratch room the drawing keeps.
struct Work {
    px: Vec<[f32; 2]>,
    dense: Vec<[f32; 2]>,
    scratch: Vec<[f32; 2]>,
}

/// The bottle drawn close by hand.
pub fn draw(pt: &mut Painter, g: &Glass) {
    let mut work = Work {
        px: Vec::with_capacity(16),
        dense: Vec::with_capacity(128),
        scratch: Vec::with_capacity(128),
    };
    paper(pt, g);
    note(pt, g, &mut work);
    shade(pt, g, &mut work);
    hatch(pt, g, &mut work);
    cross(pt, g, &mut work);
    contour(pt, g, &mut work);
    cork(pt, g, &mut work);
}

/// The cel's white laid behind the glass, so the sea's lines stop at it, except where the glass is under the
/// water and the sea shows through it.
fn paper(pt: &mut Painter, g: &Glass) {
    let n = 120;
    let white = g.grey(g.paper, 1.0);
    let r = 0.97 / n as f32 * 0.8;
    for k in 0..=n {
        let a = -0.5 + r + (0.965 - 2.0 * r) * k as f32 / n as f32;
        let w = (half(a) - r).max(0.0) * 0.98;
        if g.water.is_none() {
            pt.line(g.at(a, -w), g.at(a, w), r * g.len, 0.8, white);
            continue;
        }
        let parts = 12;
        for j in 0..parts {
            let s0 = -w + 2.0 * w * j as f32 / parts as f32;
            let s1 = -w + 2.0 * w * (j + 1) as f32 / parts as f32;
            let (a0, a1) = (g.at(a, s0), g.at(a, s1));
            if !g.wet(a0) && !g.wet(a1) {
                pt.line(a0, a1, r * g.len, 0.8, white);
            }
        }
    }
}

/// The ring of the glass at `along`, from `s0` to `s1` across it, in a few points.
fn ring(along: f32, s0: f32, s1: f32) -> [[f32; 2]; 4] {
    let w = half(along).max(1e-4);
    let mut out = [[0.0; 2]; 4];
    for (k, o) in out.iter_mut().enumerate() {
        let s = s0 + (s1 - s0) * k as f32 / 3.0;
        let e = (1.0 - (s / w).powi(2)).max(0.0).sqrt();
        *o = [along - BOW * e * (w / 0.15), s];
    }
    out
}

/// The shadowed side laid in solid black: close strokes from the edge in, each stopping at its own place so the
/// black's inner edge is ragged; down the body a thin line of light thrown back off the far side of the glass,
/// left as paper inside the black.
fn shade(pt: &mut Painter, g: &Glass, work: &mut Work) {
    let step = 0.0042f32.max(1.6 * g.ppp / g.len);
    let weight = step * 0.85;
    let mut a = -0.497;
    let mut k = 0u32;
    while a < 0.41 {
        let w = half(a) * 0.985;
        let deep = 0.26 + 0.09 * curve::wobble(k, 1, 0) + 0.04 * curve::wobble(k, 2, g.drawing);
        let inner = w * (1.0 - deep);
        let nib = g.nib(weight, INK, 1.0);
        if (-0.46..0.0).contains(&a) {
            let gap = w * (0.9 + 0.015 * curve::wobble(k, 3, 0));
            let g0 = gap + w * (0.018 + 0.012 * curve::wobble(k, 4, g.drawing));
            let g1 = gap - w * (0.018 + 0.012 * curve::wobble(k, 5, g.drawing));
            stroke(pt, g, &ring(a, w, g0), nib, 2000 + 2 * k, work);
            stroke(pt, g, &ring(a, g1, inner), nib, 2001 + 2 * k, work);
        } else {
            stroke(pt, g, &ring(a, w, inner), nib, 2000 + 2 * k, work);
        }
        // and the lit side's edge, a narrower black: thick glass seen edge on
        let rim =
            w * (0.9 + 0.03 * curve::wobble(k, 6, 0) + 0.015 * curve::wobble(k, 7, g.drawing));
        stroke(pt, g, &ring(a, -w, -rim), nib, 6000 + k, work);
        a += step;
        k += 1;
    }
}

/// Where the light falls on the glass at `along`: the bare paper's bands across it (middle, half-width, both of
/// the length), the long one down the lit side of the body, a fine one beside it, the shoulder's, the neck's.
fn lights(along: f32) -> [Option<(f32, f32)>; 2] {
    let w = half(along);
    let band = |a0: f32, a1: f32, at: f32, hw: f32| {
        let taper = ((along - a0) / 0.035).min((a1 - along) / 0.035);
        (taper > 0.0).then(|| (-w * at, w * hw * taper.min(1.0).sqrt()))
    };
    if along < 0.05 {
        [
            band(-0.44, -0.03, 0.76, 0.1),
            band(-0.40, -0.13, 0.53, 0.02),
        ]
    } else if along < 0.16 {
        let f = ((along - 0.06) / 0.08).clamp(0.0, 1.0);
        [band(0.06, 0.145, 0.78 - 0.14 * f, 0.12), None]
    } else {
        [band(0.21, 0.39, 0.62, 0.15), None]
    }
}

/// The glass round, ring after ring, from the black of the shadow across to the far edge: stopping at the
/// note where it shows, at the light's bare paper (each line's end its own, so the light's edge is ragged),
/// and where the hand lifted.
fn hatch(pt: &mut Painter, g: &Glass, work: &mut Work) {
    let step = 0.0105f32.max(3.0 * g.ppp / g.len);
    let mut a = -0.488;
    let mut id = 100u32;
    let mut cuts: Vec<(f32, f32)> = Vec::with_capacity(4);
    while a < 0.405 {
        let w = half(a) * 0.97;
        cuts.clear();
        if (ROLL.0 - 0.012..ROLL.1 + 0.02).contains(&a) {
            cuts.push((ROLL.2, -ROLL.2));
        }
        for (k, l) in lights(a).iter().flatten().enumerate() {
            let rag = |c: u32| {
                l.1 * (0.45 * curve::wobble(id, c, 0) + 0.12 * curve::wobble(id, c, g.drawing))
            };
            cuts.push((
                l.0 + l.1 + rag(10 + 2 * k as u32),
                l.0 - l.1 - rag(11 + 2 * k as u32),
            ));
        }
        cuts.sort_by(|x, y| y.0.total_cmp(&x.0));
        let mut from = w * 0.76;
        for &(top, bottom) in cuts.iter().chain(std::iter::once(&(-w * 0.9, -w))) {
            // no ticks left dangling between the light and the rim's black
            let last = bottom <= -w * 0.95;
            if top < from && !(last && from - top < 0.12 * w) {
                broken(pt, g, a, (from, top), id, work);
            }
            from = from.min(bottom);
        }
        a += step * (1.0 + 0.2 * curve::wobble(id, 1, 0));
        id += 1;
    }
}

/// One ring's run of hatching from side `s.0` to `s.1`, broken where the hand lifted (some runs once, a few
/// twice), heavier in the shade than in the light.
fn broken(pt: &mut Painter, g: &Glass, a: f32, s: (f32, f32), id: u32, work: &mut Work) {
    let span = s.0 - s.1;
    if span < 0.004 {
        return;
    }
    let mid = 0.5 * (s.0 + s.1) / half(a).max(1e-4);
    let nib = g.nib(0.0011 + 0.0007 * mid.clamp(-1.0, 1.0), INK, 0.95);
    let lifts = if span > 0.05 {
        usize::from(curve::wobble(id, 20, 0) > -0.2) + usize::from(curve::wobble(id, 21, 0) > 0.6)
    } else {
        0
    };
    let mut from = s.0;
    for k in 0..=lifts {
        let to = if k == lifts {
            s.1
        } else {
            s.0 - span * (k as f32 + 0.65 + 0.3 * curve::wobble(id, 22 + k as u32, 0))
                / (lifts + 1) as f32
        };
        if from - to > 0.003 {
            stroke(pt, g, &ring(a, from, to), nib, id * 8 + k as u32, work);
        }
        from = to - 0.006 - 0.008 * curve::wobble(id, 30 + k as u32, 0).abs();
    }
}

/// A second layer crossing the first down the shadowed half of the body, slanting toward the neck.
fn cross(pt: &mut Painter, g: &Glass, work: &mut Work) {
    let step = 0.016f32.max(4.0 * g.ppp / g.len);
    let mut a = -0.475;
    let mut id = 3000u32;
    while a < 0.07 {
        let w = half(a);
        let end = (a + 0.05).min(0.12);
        let inner = if a > ROLL.0 - 0.05 && a < ROLL.1 + 0.02 {
            ROLL.2 * 1.05
        } else {
            w * 0.25
        };
        let reach = inner.max(half(end) * 0.3) + 0.01 * curve::wobble(id, 1, 0);
        let pts = [
            [a, w * 0.78],
            [(a + end) * 0.5, (w * 0.78 + reach) * 0.5],
            [end, reach],
        ];
        stroke(pt, g, &pts, g.nib(0.0012, INK, 0.85), id, work);
        // and on the lit side, between the light and the note, the other way, to darken the glass there
        if (-0.43..-0.06).contains(&a) {
            let from = -w * (0.66 - 0.03 * curve::wobble(id, 2, 0));
            let to = -inner - 0.004 * curve::wobble(id, 3, 0).abs();
            let pts = [[a, from], [a + 0.02, (from + to) * 0.5], [a + 0.04, to]];
            stroke(pt, g, &pts, g.nib(0.001, INK, 0.85), id + 500, work);
        }
        a += step;
        id += 1;
    }
}

/// The rolled note inside: bare paper, its edge spiralling at the end, the string round it, and the friend's
/// marks on it, dark, wrapped round the near half of the roll.
fn note(pt: &mut Painter, g: &Glass, work: &mut Work) {
    let (a0, a1, r) = ROLL;
    roll_paper(pt, g);
    if g.marks.is_empty() {
        scribble(pt, g, work);
    } else {
        marks(pt, g, (a0 + 0.025, a1 - 0.015), r * 0.88);
    }
    for (side, id) in [(-r, 1u32), (r, 2)] {
        stroke(
            pt,
            g,
            &[[a0, side], [-0.17, side * 1.02], [a1, side * 0.98]],
            g.nib(0.0024, INK, 0.95),
            id,
            work,
        );
    }
    let curl = [
        [a1, -r],
        [a1 + 0.018, -r * 0.3],
        [a1 + 0.012, r * 0.6],
        [a1 - 0.004, r * 0.8],
        [a1 - 0.01, 0.0],
        [a1 + 0.004, -r * 0.3],
    ];
    stroke(pt, g, &curl, g.nib(0.0022, INK, 0.9), 3, work);
    stroke(
        pt,
        g,
        &[[a0, -r], [a0 - 0.012, 0.0], [a0, r]],
        g.nib(0.002, INK, 0.9),
        4,
        work,
    );
    // the note's own shade, a few strokes along its far side, in the same black as the glass's hatching
    for k in 0..4u32 {
        let s = r * (0.58 + 0.12 * k as f32);
        let from = a0 + 0.03 + 0.04 * curve::wobble(k, 6, 0).abs();
        stroke(
            pt,
            g,
            &[[from, s], [(from + a1) * 0.5, s * 1.01], [a1 - 0.03, s]],
            g.nib(0.0017, INK, 0.95),
            60 + k,
            work,
        );
    }
    // the string, twice round, its ends loose
    for (k, a) in [-0.155f32, -0.14].iter().enumerate() {
        stroke(
            pt,
            g,
            &[[*a, -r * 1.05], [a + 0.006, 0.0], [*a, r * 1.05]],
            g.nib(0.003, 0.12, 1.0),
            5 + k as u32,
            work,
        );
    }
    stroke(
        pt,
        g,
        &[[-0.145, r * 1.05], [-0.12, r * 1.5], [-0.09, r * 1.6]],
        g.nib(0.002, 0.12, 0.95),
        7,
        work,
    );
}

/// The roll's bare paper, laid as the glass's light is, in strokes along it: above the water whole, each
/// starting at its own place by the roll's end so the end is cut by the pen and not ruled; under the water
/// only some of them, broken and greyer, as the rest of the glass is seen through the sea.
fn roll_paper(pt: &mut Painter, g: &Glass) {
    let (a0, a1, r) = ROLL;
    let paper = g.grey((g.paper + 0.05).min(0.97), 1.0);
    let drowned = g.grey(g.paper - 0.02, 0.55);
    let parts = 14;
    let width = r * 0.2 * g.len;
    for k in 0..=6u32 {
        let s = -r * 0.85 + r * 1.7 * k as f32 / 6.0;
        let start = a0 + 0.006 + 0.012 * curve::wobble(k, 40, 0).abs();
        for j in 0..parts {
            let (u0, u1) = (j as f32 / parts as f32, (j + 1) as f32 / parts as f32);
            let (p0, p1) = (
                g.at(start + (a1 - start) * u0, s),
                g.at(start + (a1 - start) * u1, s),
            );
            if !g.wet(p0) && !g.wet(p1) {
                pt.line(p0, p1, width, 0.8, paper);
            } else if curve::wobble(k * 31 + j, 41, 0) > 0.1 {
                // a dash of it, short of the next, held from drawing to drawing
                let q = [p0[0] + (p1[0] - p0[0]) * 0.7, p0[1] + (p1[1] - p0[1]) * 0.7];
                pt.line(p0, q, width * 0.8, 0.8, drowned);
            }
        }
    }
}

/// The note's marks on the roll: the paper's width along it, its height round the near half of it, the ink
/// laid by the dip pen (`dip.rs`) from the same points as on the note, its nib as wide on the screen as the
/// glass's own hatching, so the mark is as black and crisp as the pen work round it.
fn marks(pt: &mut Painter, g: &Glass, along: (f32, f32), round: f32) {
    let o = g.at(along.0, -round);
    let ax = g.at(along.1, -round);
    let ay = g.at(along.0, round);
    let unit = 1.0 / 255.0;
    let sheet = crate::dip::Sheet {
        origin: o,
        x: [(ax[0] - o[0]) * unit, (ax[1] - o[1]) * unit],
        y: [(ay[0] - o[0]) * unit, (ay[1] - o[1]) * unit],
        dark: 0.03,
        paper: (g.paper + 0.05).min(0.97),
        alpha: g.alpha,
        drawing: g.drawing,
        bold: 3.2,
    };
    let mut pen = crate::dip::Pen::new();
    for (i, s) in g.marks.iter().enumerate() {
        pen.stroke(pt, &sheet, &s.points, s.leg, 0.0, f32::MAX, i as u32);
    }
}

/// A few strokes of writing glimpsed on the roll, when the note's own marks are not known.
fn scribble(pt: &mut Painter, g: &Glass, work: &mut Work) {
    for k in 0..5 {
        let a = -0.33 + 0.075 * k as f32;
        let w = 0.02 * (1.0 + curve::wobble(k, 9, 0) * 0.5);
        let pts = [
            [a, -0.03],
            [a + w, -0.01],
            [a + 0.01, 0.015],
            [a + w * 1.5, 0.03],
        ];
        stroke(pt, g, &pts, g.nib(0.0022, 0.2, 0.8), 40 + k, work);
    }
}

/// The glass's edge: a curve down each side (heavier in shade), the base and its punt, the lip's two rings.
fn contour(pt: &mut Painter, g: &Glass, work: &mut Work) {
    for (side, weight, id) in [(-1.0f32, 0.0036, 10u32), (1.0, 0.006, 11)] {
        let pts: Vec<[f32; 2]> = PROFILE.iter().map(|&(a, w)| [a, side * w]).collect();
        stroke(pt, g, &pts, g.nib(weight, INK, 1.0), id, work);
    }
    let base = [
        [-0.5, -0.135],
        [-0.512, -0.06],
        [-0.512, 0.06],
        [-0.5, 0.135],
    ];
    stroke(pt, g, &base, g.nib(0.0055, INK, 1.0), 12, work);
    stroke(
        pt,
        g,
        &[[-0.48, -0.09], [-0.468, 0.0], [-0.48, 0.09]],
        g.nib(0.0025, INK, 0.9),
        13,
        work,
    );
    for (a, id) in [(0.415f32, 14u32), (0.462, 15)] {
        stroke(
            pt,
            g,
            &[[a, -0.072], [a + 0.008, 0.0], [a, 0.072]],
            g.nib(0.0035, INK, 1.0),
            id,
            work,
        );
    }
}

/// The cork, a little proud of the lip, tapering out: bare paper, its edges, its top, its grain stippled and
/// thicker on the shaded side.
fn cork(pt: &mut Painter, g: &Glass, work: &mut Work) {
    let (a0, a1) = (0.465f32, 0.565f32);
    // its paper laid across it, so the cork's top stays where its line is
    let n = 14;
    let r = (a1 - a0) / n as f32 * 0.8;
    for k in 0..=n {
        let a = a0 + r + (a1 - a0 - 2.0 * r) * k as f32 / n as f32;
        let w = 0.046 + 0.008 * (a - a0) / (a1 - a0) - r;
        pt.line(
            g.at(a, -w),
            g.at(a, w),
            r * g.len,
            0.7,
            g.grey(g.paper, 1.0),
        );
    }
    for (side, id) in [(-1.0f32, 20u32), (1.0, 21)] {
        let pts = [[a0, side * 0.046], [0.515, side * 0.05], [a1, side * 0.054]];
        stroke(pt, g, &pts, g.nib(0.004, INK, 1.0), id, work);
    }
    let top = [
        [a1, -0.054],
        [a1 + 0.012, -0.02],
        [a1 + 0.012, 0.02],
        [a1, 0.054],
        [a1 - 0.01, 0.0],
        [a1, -0.054],
    ];
    stroke(pt, g, &top, g.nib(0.0035, INK, 1.0), 22, work);
    for k in 0..44u32 {
        let a = a0 + 0.01 + (a1 - a0 - 0.02) * (0.5 + 0.5 * curve::wobble(k, 1, 7));
        let s = 0.046
            * (0.5 + 0.5 * curve::wobble(k, 2, 7)).sqrt()
            * if k % 4 == 0 { -1.0 } else { 1.0 };
        pt.disc(
            g.at(a, s),
            (0.0022 * g.len).max(0.5 * g.ppp),
            0.6,
            g.grey(0.15, 0.95),
        );
    }
    for k in 0..7u32 {
        let a = a0 + 0.012 + 0.013 * k as f32;
        let pts = [[a, 0.048], [a + 0.004, 0.03], [a + 0.003, 0.012]];
        stroke(pt, g, &pts, g.nib(0.0018, INK, 0.9), 30 + k, work);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_water_is_its_crest_between_samples_and_level_past_them() {
        let w = Water {
            x0: 10.0,
            dx: 2.0,
            y: vec![100.0, 104.0, 102.0],
        };
        assert_eq!(w.at(11.0), 102.0);
        assert_eq!(w.at(0.0), 100.0);
        assert_eq!(w.at(99.0), 102.0);
        // the light leaves bare paper down the lit side of the body, and none at the base
        assert!(lights(-0.2)[0].is_some_and(|l| l.0 < 0.0 && l.1 > 0.0));
        assert!(lights(-0.49)[0].is_none());
    }
}
