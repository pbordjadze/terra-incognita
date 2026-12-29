//! A fighting kite's line (manja): its points from the flier's hand to the kite, and the wear the other
//! line's glass has left along it, in bins measured from the kite (`sky.rs` lays and rubs it).

use crate::sky::{BIN, BINS};

/// A line: its points from the hand to the kite, and the wear along it.
#[derive(Clone)]
pub struct Line {
    pub pts: [[f64; 2]; SEG + 1],
    /// Cumulative length from the hand at each point.
    pub(crate) len: [f64; SEG + 1],
    pub wear: [f32; BINS],
    /// Where on the line (from the kite) the crossing was last frame.
    pub at: Option<f64>,
    /// Where the glass is biting a slack line: no fresh line comes through a slack one, so it wears there.
    pub(crate) pin: Option<f64>,
    /// How fast line is slipping through the crossing (points a second).
    pub slip: f64,
}

/// The line's stretches.
pub const SEG: usize = 14;

impl Line {
    pub(crate) fn new() -> Line {
        Line {
            pts: [[0.0; 2]; SEG + 1],
            len: [0.0; SEG + 1],
            wear: [0.0; BINS],
            at: None,
            pin: None,
            slip: 0.0,
        }
    }
    pub fn length(&self) -> f64 {
        self.len[SEG]
    }
    /// The worst wear on the line (0..1, parted at 1).
    pub fn worst(&self) -> f32 {
        self.wear.iter().copied().fold(0.0, f32::max)
    }
    /// The wear at the crossing now.
    pub fn here(&self) -> f32 {
        self.at.map_or(0.0, |s| self.wear[bin(s)])
    }
    /// Lays the line hooked on the other: from `hand` to the hook, then on to `kite`, each stretch
    /// bowed a little toward `side`; the hook is its middle point.
    pub(crate) fn lay_via(
        &mut self,
        hand: [f64; 2],
        hook: [f64; 2],
        kite: [f64; 2],
        bow: f64,
        side: [f64; 2],
    ) {
        let h = SEG / 2;
        let mut acc = 0.0;
        for i in 0..=SEG {
            let (a, b, u) = if i <= h {
                (hand, hook, i as f64 / h as f64)
            } else {
                (hook, kite, (i - h) as f64 / (SEG - h) as f64)
            };
            let sag = 4.0 * u * (1.0 - u) * bow * 0.5;
            let p = [
                a[0] + (b[0] - a[0]) * u + side[0] * sag,
                a[1] + (b[1] - a[1]) * u + side[1] * sag,
            ];
            if i > 0 {
                let q = self.pts[i - 1];
                acc += (p[0] - q[0]).hypot(p[1] - q[1]);
            }
            self.pts[i] = p;
            self.len[i] = acc;
        }
    }

    /// Lays the line from `hand` to `kite`, bowed by `bow` points toward `side` (a unit vector).
    pub(crate) fn lay(&mut self, hand: [f64; 2], kite: [f64; 2], bow: f64, side: [f64; 2]) {
        let mid = [(hand[0] + kite[0]) * 0.5, (hand[1] + kite[1]) * 0.5];
        let c = [mid[0] + side[0] * bow * 2.0, mid[1] + side[1] * bow * 2.0];
        let mut acc = 0.0;
        for i in 0..=SEG {
            let u = i as f64 / SEG as f64;
            let (a, b, d) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u);
            let p = [
                a * hand[0] + b * c[0] + d * kite[0],
                a * hand[1] + b * c[1] + d * kite[1],
            ];
            if i > 0 {
                let q = self.pts[i - 1];
                acc += (p[0] - q[0]).hypot(p[1] - q[1]);
            }
            self.pts[i] = p;
            self.len[i] = acc;
        }
    }
}

pub(crate) fn bin(s: f64) -> usize {
    ((s / BIN).max(0.0) as usize).min(BINS - 1)
}

/// Where two segments cross: the share along each, if they do.
pub(crate) fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<(f64, f64)> {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-9 {
        return None;
    }
    let q = [c[0] - a[0], c[1] - a[1]];
    let t = (q[0] * s[1] - q[1] * s[0]) / den;
    let u = (q[0] * r[1] - q[1] * r[0]) / den;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some((t, u))
}
