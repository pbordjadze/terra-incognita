//! The toy's player: a man in a coat and a felt hat, seen from above across the table, sitting at his edge of
//! it, as Woodruff cut the people of Atlanta's streets: the coat left standing in ink, its folds gouged out in
//! a few strokes, the hands cleared to the paper with the fingers' gaps left in ink. He plays the side the
//! toy plays: his right hand reaches out, takes the cap and carries it, and goes back to rest. When a person
//! takes his side he gets up (slides off the edge of the sheet); when it is given back he sits down again.
//!
//! All in the board's frame of White's player (who sits past row 7, `v` > 4); Black's is the same turned half
//! round (`up` -1: every point negated).

use crate::print::{Cutter, Hand, CUT, INK};

/// Where a seated player is: his edge of the table and how big he is cut (1 on a tall phone), how far he has
/// leaned in, and his hands (the board's frame, White's way up).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// The middle of his shoulders.
    pub at: [f64; 2],
    pub scale: f64,
    pub left: [f64; 2],
    pub right: [f64; 2],
    /// How high each hand (left, right) is lifted (0 resting on the table, 1 carrying a cap).
    pub lift: [f64; 2],
}

impl Cutter<'_> {
    /// The player in `pose`, for a side whose up is `up` (+1 White's, -1 Black's), `seed` his own cuts.
    pub fn player(&mut self, pose: &Pose, up: f64, seed: u64) {
        let f = |p: [f64; 2]| [p[0] * up, p[1] * up];
        let s = pose.scale;
        let a = pose.at;
        let sl = [a[0] - 1.0 * s, a[1] + 0.05 * s];
        let sr = [a[0] + 1.0 * s, a[1] + 0.05 * s];
        // the coat across his shoulders: cleared round, then left standing
        self.line(f(sl), f(sr), 1.25 * s + 0.12, CUT);
        self.line(f(sl), f(sr), 1.25 * s, INK);
        // the arms, from the shoulders to the hands
        for (sh, hand, lift) in [
            (sl, pose.left, pose.lift[0]),
            (sr, pose.right, pose.lift[1]),
        ] {
            self.arm(f(sh), f(hand), s, lift, seed);
        }
        let mut h = Hand::new(seed);
        // the coat's folds: a few strokes out from the collar along each shoulder
        for k in 0..5 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let x = side * (0.5 + 0.12 * k as f64) * s;
            let j = 0.05 * h.signed() as f64 * s;
            self.line(
                f([a[0] + x, a[1] - 0.32 * s + j]),
                f([a[0] + x * 1.3, a[1] + 0.3 * s + j]),
                0.03 * s,
                CUT,
            );
        }
        // the collar turned down either side of the neck
        for side in [-1.0, 1.0] {
            self.line(
                f([a[0] + side * 0.45 * s, a[1] - 0.45 * s]),
                f([a[0] + side * 0.1 * s, a[1] + 0.15 * s]),
                0.04 * s,
                CUT,
            );
        }
        self.hat(f([a[0], a[1] - 0.05 * s]), s, up, &mut h);
    }

    /// A felt hat seen from above: the brim cleared light with its edge left standing, the crown inked, its
    /// crease cut front to back and its band cut round.
    fn hat(&mut self, c: [f64; 2], s: f64, up: f64, h: &mut Hand) {
        self.disc(c, 0.66 * s + 0.07, CUT);
        self.disc(c, 0.66 * s, INK);
        self.disc(c, 0.6 * s, CUT);
        // the brim's grain: short strokes left round it
        for k in 0..14 {
            let ang = k as f64 / 14.0 * std::f64::consts::TAU + 0.1 * h.signed() as f64;
            let (sn, co) = ang.sin_cos();
            let o = 0.58 * s;
            let l = (0.08 + 0.02 * h.signed() as f64) * s;
            self.line(
                [c[0] + co * o, c[1] + sn * o],
                [c[0] + co * (o - l), c[1] + sn * (o - l)],
                0.02 * s,
                INK,
            );
        }
        // the crown, a little long front to back
        let fwd = -up;
        for k in -2..=2 {
            let o = k as f64 * 0.07 * s;
            self.disc([c[0], c[1] + fwd * o], 0.36 * s, INK);
        }
        self.ring(c, 0.4 * s, 0.03 * s, CUT);
        // the lamp's light on the crown: a curved cut on its shoulder, a shorter one inside it
        for (r, n) in [(0.27, 5), (0.17, 3)] {
            for k in 0..n {
                let a = 3.5 + k as f64 * 0.24 + 0.04 * h.signed() as f64;
                let b = a + 0.24;
                let r = r * s;
                self.line(
                    [
                        c[0] + a.cos() * r * up,
                        c[1] + (a.sin() * r + fwd * 0.04 * s) * up,
                    ],
                    [
                        c[0] + b.cos() * r * up,
                        c[1] + (b.sin() * r + fwd * 0.04 * s) * up,
                    ],
                    0.03 * s,
                    CUT,
                );
            }
        }
    }

    /// An arm from the shoulder to the hand, bent at the elbow, the sleeve inked with its folds cut across it
    /// and its cuff, the hand cleared.
    fn arm(&mut self, sh: [f64; 2], hand: [f64; 2], s: f64, lift: f64, seed: u64) {
        let d = [hand[0] - sh[0], hand[1] - sh[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let u = [d[0] / len, d[1] / len];
        let n = [-u[1], u[0]];
        // the elbow out from the body (toward the shoulder's own side), less when the arm is stretched
        let out = if (sh[0] - hand[0]) * n[0] + (sh[1] - hand[1]) * n[1] > 0.0 {
            1.0
        } else {
            -1.0
        };
        let bend = (0.35 * s * (1.0 - (len / (6.0 * s)).min(1.0))).max(0.08 * s);
        let elbow = [
            sh[0] + d[0] * 0.45 + n[0] * bend * out,
            sh[1] + d[1] * 0.45 + n[1] * bend * out,
        ];
        let wrist = [hand[0] - u[0] * 0.2 * s, hand[1] - u[1] * 0.2 * s];
        let w = (0.36 + 0.04 * lift) * s;
        for (a, b) in [(sh, elbow), (elbow, wrist)] {
            self.line(a, b, w + 0.11, CUT);
        }
        for (a, b) in [(sh, elbow), (elbow, wrist)] {
            self.line(a, b, w, INK);
        }
        // the sleeve's folds: short cuts across it, closer at the elbow
        let mut h = Hand::new(seed ^ 0x31);
        let folds = ((len / (0.45 * s)) as usize).clamp(2, 14);
        for k in 1..folds {
            let f = k as f64 / folds as f64;
            let (a, b, g) = if f < 0.45 {
                (sh, elbow, f / 0.45)
            } else {
                (elbow, wrist, (f - 0.45) / 0.55)
            };
            let p = [a[0] + (b[0] - a[0]) * g, a[1] + (b[1] - a[1]) * g];
            let tilt = 0.25 * h.signed() as f64;
            let half = w * 0.32;
            self.line(
                [
                    p[0] - n[0] * half + u[0] * tilt * half,
                    p[1] - n[1] * half + u[1] * tilt * half,
                ],
                [p[0] + n[0] * half * 0.4, p[1] + n[1] * half * 0.4],
                0.025 * s,
                CUT,
            );
        }
        let cuff = [wrist[0] - u[0] * 0.06 * s, wrist[1] - u[1] * 0.06 * s];
        self.line(
            [cuff[0] - n[0] * w * 0.45, cuff[1] - n[1] * w * 0.45],
            [cuff[0] + n[0] * w * 0.45, cuff[1] + n[1] * w * 0.45],
            0.045 * s,
            CUT,
        );
        // the hand: an outline in ink, cleared inside, the fingers' gaps left standing
        let r = (0.22 + 0.03 * lift) * s;
        self.disc(hand, r + 0.05, INK);
        self.disc(hand, r, CUT);
        let mut h = Hand::new(seed ^ 0x77);
        for k in 0..3 {
            let x = (k as f64 - 1.0) * 0.1 * s;
            let tip = [hand[0] + u[0] * r + n[0] * x, hand[1] + u[1] * r + n[1] * x];
            let l = (0.1 + 0.02 * h.signed() as f64) * s;
            self.line(tip, [tip[0] - u[0] * l, tip[1] - u[1] * l], 0.03 * s, INK);
        }
        // the thumb, toward the middle of his body
        let th = [hand[0] - n[0] * r * 0.9, hand[1] - n[1] * r * 0.9];
        self.line(
            th,
            [th[0] - u[0] * 0.18 * s, th[1] - u[1] * 0.18 * s],
            0.025 * s,
            INK,
        );
    }
}
