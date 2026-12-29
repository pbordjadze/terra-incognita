//! The sticks: when a shell goes down, the swell's rays round it are drawn on the film as the PSSC
//! films drew theirs, a line of white dots running out frame by frame with an arrowhead at its tip, then
//! fading. Two rays pass either side of the island; bent toward its shallows, they cross in its lee, as
//! the curved sticks of a Marshallese chart cross behind the shell that is the island.

use crate::tank::{ray, Tank};
use toy_kit::paint::Painter;

/// Dots a second as a line runs out, and how long it stays once drawn (s).
const RUN: f32 = 34.0;
const STAY: f32 = 2.6;
const FADE: f32 = 1.0;

pub struct Trace {
    /// the dots, in grid cells
    pub dots: Vec<[f32; 2]>,
    pub born: f64,
}

impl Trace {
    fn done(&self, t: f64) -> bool {
        let n = self.dots.len() as f32;
        (t - self.born) as f32 > n / RUN + STAY + FADE
    }
}

/// The arrow a finger draws across the water to turn the swell: from where it came down to where it is
/// (grid cells), and when it began to fade (once the swell has turned).
#[derive(Clone, Copy)]
pub struct Arrow {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub fading: Option<f64>,
}

#[derive(Default)]
pub struct Chart {
    pub traces: Vec<Trace>,
    pub arrow: Option<Arrow>,
    scratch: Vec<[f32; 2]>,
}

impl Chart {
    /// Draws the two rays of a swell running at `a` that pass shell `i` on either side, starting at `t`.
    pub fn sticks(&mut self, tank: &Tank, i: usize, a: f32, t: f64, bounds: [f32; 4]) {
        let Some(s) = tank.shells.get(i) else {
            return;
        };
        let (sn, cs) = a.sin_cos();
        let reach = s.reach();
        // start upstream, just inside the picture or a few reaches back, whichever is nearer the shell
        let mut back = reach * 2.2;
        for _ in 0..40 {
            let p = [s.at[0] - cs * back, s.at[1] - sn * back];
            if p[0] > bounds[0] && p[1] > bounds[1] && p[0] < bounds[2] && p[1] < bounds[3] {
                break;
            }
            back *= 0.85;
        }
        // drop the oldest so the film never holds more than a few
        self.traces.retain(|tr| !tr.done(t));
        while self.traces.len() > 4 {
            self.traces.remove(0);
        }
        for side in [-1.0, 1.0] {
            let off = side * reach * 0.72;
            let mut from = [
                s.at[0] - cs * back - sn * off,
                s.at[1] - sn * back + cs * off,
            ];
            // a ray whose start falls outside the picture starts where its line comes into it
            let inside = |p: [f32; 2]| {
                p[0] > bounds[0] && p[1] > bounds[1] && p[0] < bounds[2] && p[1] < bounds[3]
            };
            for _ in 0..40 {
                if inside(from) {
                    break;
                }
                from = [from[0] + cs * reach * 0.1, from[1] + sn * reach * 0.1];
            }
            ray(tank, from, a, bounds, 2.0, &mut self.scratch);
            if self.scratch.len() > 2 {
                self.traces.push(Trace {
                    dots: self.scratch.clone(),
                    born: t + if side > 0.0 { 0.15 } else { 0.0 },
                });
            }
        }
    }

    /// Whether any ray is still on the film.
    pub fn showing(&self) -> bool {
        !self.traces.is_empty()
    }

    pub fn forget(&mut self, t: f64) {
        self.traces.retain(|tr| !tr.done(t));
        if self
            .arrow
            .is_some_and(|a| a.fading.is_some_and(|f| t - f > FADE as f64))
        {
            self.arrow = None;
        }
    }

    /// Paints the finger's arrow: dots from where it came down, a chevron where it is.
    fn paint_arrow(&self, p: &mut Painter, t: f64, px: &impl Fn([f32; 2]) -> [f32; 2], r: f32) {
        let Some(a) = self.arrow else {
            return;
        };
        let alpha = a
            .fading
            .map_or(1.0, |f| 1.0 - (t - f) as f32 / FADE)
            .clamp(0.0, 1.0);
        let (from, to) = (px(a.from), px(a.to));
        let d = [to[0] - from[0], to[1] - from[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l < r * 4.0 || alpha <= 0.0 {
            return;
        }
        let step = r * 3.4;
        let n = (l / step) as usize;
        for k in 0..=n {
            let u = k as f32 * step / l;
            p.disc(
                [from[0] + d[0] * u, from[1] + d[1] * u],
                r * 1.15,
                r * 0.45,
                [0.97, 0.97, 0.95, 0.95 * alpha],
            );
        }
        chevron(p, from, to, r * 1.3, alpha);
    }

    /// Paints the dots as they stand at `t`, with `px` turning grid cells into screen pixels and `r` a
    /// dot's radius (px).
    pub fn paint(&self, p: &mut Painter, t: f64, px: impl Fn([f32; 2]) -> [f32; 2], r: f32) {
        self.paint_arrow(p, t, &px, r);
        for tr in &self.traces {
            let age = (t - tr.born) as f32;
            if age < 0.0 {
                continue;
            }
            let n = tr.dots.len();
            let shown = ((age * RUN) as usize).min(n);
            let fade = (n as f32 / RUN + STAY - age) / FADE;
            let a = fade.clamp(0.0, 1.0);
            if a <= 0.0 || shown == 0 {
                continue;
            }
            for d in &tr.dots[..shown] {
                p.disc(px(*d), r, r * 0.45, [0.97, 0.97, 0.95, 0.92 * a]);
            }
            // the arrowhead at the tip, pointing along the ray, while it runs and after
            if shown >= 2 {
                chevron(p, px(tr.dots[shown - 2]), px(tr.dots[shown - 1]), r, a);
            }
        }
    }
}

/// The films' arrowhead: a chevron at `tip`, pointing away from `prev` (px).
fn chevron(p: &mut Painter, prev: [f32; 2], tip: [f32; 2], r: f32, alpha: f32) {
    let d = [tip[0] - prev[0], tip[1] - prev[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let (ux, uy) = (d[0] / l, d[1] / l);
    let size = r * 5.0;
    for side in [-1.0f32, 1.0] {
        let back = [
            tip[0] - ux * size + side * uy * size * 0.75,
            tip[1] - uy * size - side * ux * size * 0.75,
        ];
        p.line(
            tip,
            back,
            r * 1.05,
            r * 0.4,
            [0.97, 0.97, 0.95, 0.95 * alpha],
        );
    }
}
