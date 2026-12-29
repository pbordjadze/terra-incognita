//! The find, as an event: before any chart, a close view framed on its board as the Lusitania's insets are
//! (the lifeboats, the ship's side), the friend's bottle large in it, riding up and down on the swells. The
//! swells are a cycle of sixteen drawings, as the film's sea is, each drawn again by hand (its points jittered by
//! the drawing's number, so they boil a little), rows of them in perspective, the far ones small; each row is
//! filled with the sea's white below its crest line, so the nearer hide the farther and the water hides the
//! bottle's foot; the faces in shade hatched; flecks of white ink where the crests break.

use crate::pen;
use crate::stage::CYCLE;
use toy_kit::paint::Painter;

/// The sea's white in the close view (the camera's held background below the horizon is the same).
pub const SEA: f32 = 0.90;
const INK: [f32; 4] = [0.07, 0.07, 0.07, 1.0];
const TAU: f32 = std::f32::consts::TAU;

/// The inset's frame on the screen: centre and half size (pixels), and its horizon's height.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub center: [f32; 2],
    pub half: [f32; 2],
    pub horizon: f32,
}

impl Frame {
    pub fn new(size: [f64; 2]) -> Frame {
        let (w, h) = (size[0] as f32, size[1] as f32);
        let hw = (w * 0.45).min(h * 0.4);
        let hh = (hw * 0.82).min(h * 0.4);
        let center = [w * 0.5, h * 0.44];
        Frame {
            center,
            half: [hw, hh],
            horizon: center[1] - hh * 0.38,
        }
    }
    pub fn uniform(&self) -> [f32; 4] {
        [self.center[0], self.center[1], self.half[0], self.half[1]]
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

const ROWS: [Row; 4] = [
    Row {
        at: 0.08,
        high: 0.015,
        long: 0.15,
        rolls: 2.0,
        pen: 0.5,
    },
    Row {
        at: 0.22,
        high: 0.03,
        long: 0.25,
        rolls: 1.0,
        pen: 0.7,
    },
    Row {
        at: 0.42,
        high: 0.06,
        long: 0.45,
        rolls: 1.0,
        pen: 1.0,
    },
    Row {
        at: 0.68,
        high: 0.12,
        long: 1.0,
        rolls: 1.0,
        pen: 1.4,
    },
];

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
    let y = crest(f, 3, d, x);
    let dx = f.half[0] * 0.04;
    let slope = (crest(f, 3, d, x + dx) - crest(f, 3, d, x - dx)) / (2.0 * dx);
    ([x, y], slope.atan())
}

/// The close view's cel for drawing `d` (0..CYCLE), the bottle `rise` (0..1, how far it has come up into view).
pub fn draw(pt: &mut Painter, f: &Frame, d: f32, rise: f32, ppp: f32) {
    let left = f.center[0] - f.half[0];
    let right = f.center[0] + f.half[0];
    let bottom = f.center[1] + f.half[1];
    let n = 64;
    let step = (right - left) / n as f32;
    let sea = [SEA, SEA, SEA, 1.0];
    let white = [0.97, 0.97, 0.97, 1.0];
    for r in 0..ROWS.len() {
        if r == 3 {
            let (p, slope) = riding(f, d);
            let len = f.half[1] * 0.95;
            let sink = len * (-0.1 + 0.6 * (1.0 - rise));
            let angle = 1.0 + slope * 0.5 + 0.08 * (TAU * d / CYCLE as f32).sin();
            pen::bottle(pt, [p[0], p[1] + sink], len, angle, true, 0.05, 0.94, 1.0);
        }
        let row = &ROWS[r];
        let mut pts = [[0.0f32; 2]; 65];
        for (i, q) in pts.iter_mut().enumerate() {
            let x = left + step * i as f32;
            // this drawing's hand: each point a little off where the last drawing put it
            let j = (hash(i as f32 + r as f32 * 70.0, d) - 0.5) * 1.6 * ppp * row.pen;
            *q = [x, crest(f, r, d, x) + j];
        }
        // the water below the crest, filled to the foot so it hides what lies behind
        for q in &pts {
            pt.line(
                [q[0], q[1] + 1.5 * ppp],
                [q[0], bottom],
                step * 0.62,
                0.5,
                sea,
            );
        }
        // the crest line, the pen pressing harder toward each crest
        for i in 0..n {
            let (a, b) = (pts[i], pts[i + 1]);
            let up = ((crest(f, r, d, a[0]) - f.horizon) / (bottom - f.horizon)).clamp(0.0, 1.0);
            let lift = hash(i as f32 * 0.37 + r as f32, 5.0) > 0.97;
            if lift {
                continue;
            }
            let w = ppp * row.pen * (0.55 + 0.7 * (1.0 - up).powf(0.5) * 0.6);
            pt.line(a, b, w, 0.7, INK);
        }
        // the faces in shade drawn in short strokes along the swell, as a pen models a wave; white flecks where
        // the near crests break
        for i in (1..n - 1).step_by(2) {
            let (a, b) = (pts[i], pts[i + 1]);
            let h = hash(i as f32 * 1.3 + r as f32 * 9.0, d);
            if b[1] > a[1] && h > 0.35 {
                let deep =
                    f.half[1] * 2.0 * row.high * (0.25 + 0.5 * hash(i as f32, r as f32 + 0.5));
                let run = step * (1.0 + 1.6 * h);
                let c = [a[0], a[1] + deep];
                let e = [a[0] + run, b[1] + deep + (b[1] - a[1]) * 0.6];
                let m = [(c[0] + e[0]) * 0.5, (c[1] + e[1]) * 0.5 - 1.0 * ppp];
                let w = 0.45 * ppp * row.pen;
                pt.line(c, m, w, 0.6, [0.2, 0.2, 0.2, 0.85]);
                pt.line(m, e, w * 0.7, 0.6, [0.2, 0.2, 0.2, 0.85]);
            } else if r >= 2 && b[1] < a[1] && h > 0.7 {
                pt.disc([a[0], a[1] - 1.5 * ppp], 0.8 * ppp * row.pen, 0.6, white);
            }
        }
    }
    // the ripple round the bottle where it meets the water
    let (p, _) = riding(f, d);
    for k in 0..3 {
        let side = k as f32 - 1.0;
        let x = p[0] + side * f.half[0] * 0.12;
        let y = crest(f, 3, d, x) + 2.0 * ppp;
        pt.line(
            [x - 9.0 * ppp, y],
            [x + 9.0 * ppp, y + side * ppp],
            1.1 * ppp,
            0.6,
            white,
        );
    }
}
