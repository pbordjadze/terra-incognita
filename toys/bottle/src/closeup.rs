//! The find, as an event: before any chart, the iris opens on the sea itself, close, filling the frame: the
//! held sky and the same net of pen lines the chart's sea is drawn in, seen from just above the water
//! (`camera.wgsl`), and on the cel the friend's bottle, drawn by hand (`glass.rs`), riding the swells. The
//! swells' crest lines are a cycle of sixteen drawings, as the film's sea is, each drawn again by hand (so they
//! boil a little), rows of them in perspective, the far ones small; the faces in shade hatched; white ink where
//! the crests break and where the water closes over the bottle's side.

use crate::curve::{self, Nib};
use crate::glass::{self, Glass};
use crate::note::Stroke;
use crate::stage::CYCLE;
use toy_kit::paint::Painter;

/// The sea's white in the close view (the camera's held background below the horizon is the same).
pub const SEA: f32 = 0.90;
const INK: [f32; 4] = [0.07, 0.07, 0.07, 1.0];
const TAU: f32 = std::f32::consts::TAU;

/// The close view on the screen: its centre and half size (pixels), and its horizon's height.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub center: [f32; 2],
    pub half: [f32; 2],
    pub horizon: f32,
}

impl Frame {
    pub fn new(size: [f64; 2]) -> Frame {
        let (w, h) = (size[0] as f32, size[1] as f32);
        Frame {
            center: [w * 0.5, h * 0.5],
            half: [w * 0.5, h * 0.5],
            horizon: h * 0.38,
        }
    }
    /// How long the bottle is drawn (pixels).
    pub fn bottle_len(&self) -> f32 {
        (self.half[0] * 1.55).min(self.half[1] * 0.9)
    }
}

/// A row of swells: where it lies (0 at the horizon, 1 at the frame's foot), its height and length (of the
/// frame's height and width), how many times it rolls through the cycle, and the pen's weight.
struct Row {
    at: f32,
    high: f32,
    long: f32,
    rolls: f32,
    pen: f32,
}

const ROWS: [Row; 5] = [
    Row {
        at: 0.04,
        high: 0.004,
        long: 0.12,
        rolls: 2.0,
        pen: 0.45,
    },
    Row {
        at: 0.12,
        high: 0.009,
        long: 0.2,
        rolls: 1.0,
        pen: 0.6,
    },
    Row {
        at: 0.26,
        high: 0.018,
        long: 0.35,
        rolls: 1.0,
        pen: 0.85,
    },
    Row {
        at: 0.5,
        high: 0.035,
        long: 0.8,
        rolls: 1.0,
        pen: 1.25,
    },
    Row {
        at: 0.86,
        high: 0.05,
        long: 1.2,
        rolls: 1.0,
        pen: 1.7,
    },
];
/// The row the bottle rides.
const RIDE: usize = 3;

fn hash(a: f32, b: f32) -> f32 {
    ((a * 127.1 + b * 311.7).sin() * 43_758.547).fract().abs()
}

/// The crest line's height at x (pixels) for row `r` in drawing `d`: a swell steeper at its top than its trough.
fn crest(f: &Frame, r: usize, d: f32, x: f32) -> f32 {
    let row = &ROWS[r];
    let (w, h) = (f.half[0] * 2.0, f.half[1] * 2.0);
    let bottom = f.center[1] + f.half[1];
    let y0 = f.horizon + (bottom - f.horizon) * row.at;
    let th =
        TAU * ((x - f.center[0]) / (w * row.long) - row.rolls * d / CYCLE as f32) + r as f32 * 1.3;
    let th2 = TAU * ((x - f.center[0]) / (w * row.long * 1.9) - row.rolls * d / CYCLE as f32)
        + r as f32 * 2.1;
    let shape = th.cos() + 0.28 * (2.0 * th).cos() - 0.08 * (3.0 * th).cos() + 0.4 * th2.cos();
    y0 - h * row.high * shape * 0.75
}

/// Where the bottle rides: its middle, and the tilt of the water under it.
pub fn riding(f: &Frame, d: f32) -> ([f32; 2], f32) {
    let x = f.center[0];
    let y = crest(f, RIDE, d, x);
    let dx = f.half[0] * 0.04;
    let slope = (crest(f, RIDE, d, x + dx) - crest(f, RIDE, d, x - dx)) / (2.0 * dx);
    ([x, y], slope.atan())
}

/// One row's crest line and its shaded face, drawn again for drawing `d`.
fn row(pt: &mut Painter, f: &Frame, r: usize, d: f32, ppp: f32, work: &mut Vec<[f32; 2]>) {
    let left = f.center[0] - f.half[0] * 1.05;
    let n = 40;
    let step = f.half[0] * 2.1 / n as f32;
    let row = &ROWS[r];
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(n + 1);
    pts.extend((0..=n).map(|i| {
        let x = left + step * i as f32;
        [x, crest(f, r, d, x)]
    }));
    // the pen lifts once or twice along a crest: the line in a few lengths
    let mut from = 0;
    let mut piece = 0u32;
    while from < n {
        let len = 9 + (hash(r as f32 * 3.0 + piece as f32, 2.0) * 14.0) as usize;
        let to = (from + len).min(n);
        // the far crests fainter, going into the haze
        let far = (row.at / 0.26).clamp(0.35, 1.0);
        let nib = Nib {
            weight: 0.8 * ppp * row.pen,
            ink: [INK[0], INK[1], INK[2], far],
            soft: 0.7,
            boil: 1.4 * ppp * row.pen,
        };
        curve::ink(
            pt,
            &pts[from..=to],
            nib,
            f32::MAX,
            r as u32 * 50 + piece,
            d as u32,
            &[],
            work,
        );
        from = to + 1 + (hash(piece as f32, r as f32) * 1.5) as usize;
        piece += 1;
    }
    // the faces in shade in short strokes along the swell, as a pen models a wave; white where the crests break
    for i in (1..n - 1).step_by(2) {
        let (a, b) = (pts[i], pts[i + 1]);
        let h = hash(i as f32 * 1.3 + r as f32 * 9.0, d);
        if b[1] > a[1] && h > 0.35 {
            let deep = f.half[1] * 2.0 * row.high * (0.25 + 0.5 * hash(i as f32, r as f32 + 0.5));
            let run = step * (1.0 + 1.6 * h);
            let c = [a[0], a[1] + deep];
            let e = [a[0] + run, b[1] + deep + (b[1] - a[1]) * 0.6];
            let m = [(c[0] + e[0]) * 0.5, (c[1] + e[1]) * 0.5 - 1.0 * ppp];
            let nib = Nib {
                weight: 0.45 * ppp * row.pen,
                ink: [0.2, 0.2, 0.2, 0.85],
                soft: 0.6,
                boil: 1.1 * ppp,
            };
            curve::ink(
                pt,
                &[c, m, e],
                nib,
                f32::MAX,
                900 + i as u32 + r as u32 * 70,
                d as u32,
                &[],
                work,
            );
        } else if r >= 2 && b[1] < a[1] && h > 0.7 {
            pt.disc([a[0], a[1] - 1.5 * ppp], 0.8 * ppp * row.pen, 0.6, WHITE);
        }
    }
}

const WHITE: [f32; 4] = [0.97, 0.97, 0.97, 1.0];

/// The sky's clouds over the wash, in pen as the film's skies are worked: banks of long level strokes, each
/// bank a few lines laid one under another and broken where the pen lifted, longer and closer toward the
/// horizon as the clouds go away; a held drawing, inked again each drawing like the rest.
fn sky(pt: &mut Painter, f: &Frame, d: f32, ppp: f32, work: &mut Vec<[f32; 2]>) {
    let w = f.half[0] * 2.0;
    let left = f.center[0] - f.half[0];
    for bank in 0..8u32 {
        let b = bank as f32;
        // how far down toward the horizon (0 at the top of the frame)
        let down = (0.08 + 0.115 * b + 0.04 * hash(b, 1.0)).min(0.93);
        let y0 = f.horizon * down;
        let x0 = left + w * (hash(b, 2.0) * 1.1 - 0.25);
        let long = w * (0.35 + 0.3 * hash(b, 3.0)) * (0.7 + 0.6 * down);
        let lines = 2 + (hash(b, 4.0) * 3.0) as u32;
        let gap = (5.0 - 3.0 * down) * ppp;
        for j in 0..lines {
            let jf = j as f32;
            let from = x0 + long * 0.12 * (hash(b, 5.0 + jf) + jf * 0.6);
            let to = x0 + long * (1.0 - 0.15 * hash(b, 9.0 + jf));
            let y = y0 + gap * jf;
            let pts: Vec<[f32; 2]> = (0..=8)
                .map(|i| {
                    let x = from + (to - from) * i as f32 / 8.0;
                    [x, y + 1.2 * ppp * (x * 0.013 + b).sin()]
                })
                .collect();
            let nib = Nib {
                weight: ppp * (0.35 + 0.35 * down),
                ink: [0.22, 0.22, 0.22, 0.9],
                soft: 0.6,
                boil: 0.9 * ppp,
            };
            let id = 1200 + bank * 8 + j;
            // where the pen lifted: one gap in most lines
            let cut = 2 + (hash(b * 3.0 + jf, 13.0) * 5.0) as usize;
            if hash(b, 17.0 + jf) > 0.3 {
                curve::ink(pt, &pts[..cut], nib, f32::MAX, id, d as u32, &[], work);
                curve::ink(
                    pt,
                    &pts[cut + 1..],
                    nib,
                    f32::MAX,
                    id + 600,
                    d as u32,
                    &[],
                    work,
                );
            } else {
                curve::ink(pt, &pts, nib, f32::MAX, id, d as u32, &[], work);
            }
        }
    }
}

/// The close view's cel for drawing `d` (0..CYCLE), the bottle `rise` (0..1, how far it has come up into view).
pub fn draw(pt: &mut Painter, f: &Frame, d: f32, rise: f32, ppp: f32, marks: &[Stroke]) {
    let mut work = Vec::with_capacity(64);
    sky(pt, f, d, ppp, &mut work);
    for r in 0..=RIDE {
        row(pt, f, r, d, ppp, &mut work);
    }
    let (p, slope) = riding(f, d);
    let len = f.bottle_len();
    let sink = len * (-0.10 + 0.14 * (1.0 - rise));
    let angle = 1.28 + slope * 0.5 + 0.06 * (TAU * d / CYCLE as f32).sin();
    // the water's surface across the bottle: its crest line, which the glass goes under
    let reach = len * 0.62;
    let dx = 3.0 * ppp;
    let x0 = p[0] - reach;
    let water = glass::Water {
        x0,
        dx,
        y: (0..=(2.0 * reach / dx) as usize)
            .map(|i| crest(f, RIDE, d, x0 + dx * i as f32))
            .collect(),
    };
    glass::draw(
        pt,
        &Glass {
            p: [p[0], p[1] + sink],
            len,
            angle,
            drawing: d as u32,
            alpha: 1.0,
            ppp,
            paper: SEA,
            marks,
            water: Some(&water),
        },
    );
    let reach = len * 0.56;
    let deep = len * 0.07 + sink.max(0.0);
    // the sea's own lines carried on over it, a few short ones, and the foam where the glass meets the water
    for k in 0..6u32 {
        let x = p[0] + reach * (curve::wobble(k, 3, 1) * 0.8);
        let y = crest(f, RIDE, d, x) + deep * (0.3 + 0.12 * k as f32);
        let w = reach * (0.25 + 0.15 * curve::wobble(k, 4, 1).abs());
        let nib = Nib {
            weight: 0.55 * ppp,
            ink: [0.25, 0.25, 0.25, 0.8],
            soft: 0.6,
            boil: 1.1 * ppp,
        };
        curve::ink(
            pt,
            &[
                [x - w, y + 2.0 * ppp],
                [x, y - 1.0 * ppp],
                [x + w, y + 1.5 * ppp],
            ],
            nib,
            f32::MAX,
            700 + k,
            d as u32,
            &[],
            &mut work,
        );
    }
    row(pt, f, RIDE, d, ppp, &mut work);
    // the water's line across the glass, unbroken where the bottle lies in it
    let water: Vec<[f32; 2]> = (0..=24)
        .map(|i| {
            let x = p[0] - reach + 2.0 * reach * i as f32 / 24.0;
            [x, crest(f, RIDE, d, x)]
        })
        .collect();
    let nib = Nib {
        weight: 0.9 * ppp * ROWS[RIDE].pen,
        ink: INK,
        soft: 0.7,
        boil: 1.0 * ppp,
    };
    curve::ink(pt, &water, nib, f32::MAX, 780, d as u32, &[], &mut work);
    for k in 0..9 {
        let x = p[0] + reach * (k as f32 / 4.0 - 1.0) * 0.95;
        let y = crest(f, RIDE, d, x) - 1.5 * ppp;
        let l = len * (0.015 + 0.025 * hash(k as f32, d));
        pt.line([x - l, y], [x + l, y - 0.5 * ppp], 0.7 * ppp, 0.6, WHITE);
    }
    row(pt, f, 4, d, ppp, &mut work);
}
