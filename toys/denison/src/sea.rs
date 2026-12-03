//! The bay's cut-outs: the chop's crests, strips of card slid down the wind between exposures and drawn
//! longer and higher as it blows harder; two tabular bergs aground in the bay; and the anemometer's cups
//! on their mast, turned as fast as the wind turns real cups (which, filmed a frame at a time, they outrun).

use crate::cards::{Cards, Piece};
use crate::scene::{self, FALL};
use crate::wind::Rng;
use std::f64::consts::TAU;

const CRESTS: usize = 36;
/// The way a crest's line runs on the board (across the wind, foreshortened on the water).
const CREST_LINE: [f64; 2] = [0.932, 0.362];

#[derive(Clone, Copy, Debug)]
struct Crest {
    p: [f64; 2],
    seed: f64,
}

pub struct Sea {
    crests: Vec<Crest>,
    rng: Rng,
    /// the cups' turn (rad), and how fast they turn (rad/s)
    pub cups: f64,
    pub spin: f64,
    clock: f64,
}

impl Default for Sea {
    fn default() -> Sea {
        let mut rng = Rng::new(77);
        let crests = (0..CRESTS)
            .map(|_| Crest {
                p: Sea::spot(&mut rng, true),
                seed: rng.unit(),
            })
            .collect();
        Sea {
            crests,
            rng,
            cups: 0.0,
            spin: 0.0,
            clock: 0.0,
        }
    }
}

/// The bergs: centre, width, height.
const BERGS: [([f64; 2], f64, f64); 2] = [([3.0, -7.4], 2.3, 1.25), ([-3.4, -8.3], 1.5, 0.8)];

impl Sea {
    /// Somewhere on the bay for a crest (anywhere, or near the shore where the wind brings new ones in).
    fn spot(rng: &mut Rng, anywhere: bool) -> [f64; 2] {
        for _ in 0..12 {
            let x = rng.signed() * 13.0 - if anywhere { 0.0 } else { 3.0 };
            let top = scene::shore(x) - 0.35;
            let y = if anywhere {
                top - rng.unit() * 7.0
            } else {
                top - rng.unit() * 1.2
            };
            if !in_berg([x, y]) {
                return [x, y];
            }
        }
        [0.0, -7.0]
    }

    /// `u(p)`: the wind at a point; `cape`: the wind on the mast (m/s).
    pub fn run(&mut self, u: impl Fn([f64; 2]) -> f64, cape: f64, dt: f64) {
        self.clock += dt;
        for i in 0..self.crests.len() {
            let c = self.crests[i];
            let w = u(c.p);
            // wind waves run slower than the wind: a few metres a second for a short fetch's chop
            let v = 0.2 + 0.028 * w;
            let p = [c.p[0] + FALL[0] * v * dt, c.p[1] + FALL[1] * v * dt];
            self.crests[i].p = if p[1] < -12.0 || p[0] > 14.0 || in_berg(p) {
                Sea::spot(&mut self.rng, false)
            } else {
                p
            };
        }
        // Robinson's cups turn at about a third of the wind's speed, on arms about 15 cm long
        let target = cape / 3.0 / 0.15;
        self.spin += (target - self.spin) * (dt * 1.5).min(1.0);
        self.cups = (self.cups + self.spin * dt).rem_euclid(TAU);
    }

    pub fn draw_bay(&self, cards: &mut Cards, u: impl Fn([f64; 2]) -> f64) {
        for (k, &(c, w, h)) in BERGS.iter().enumerate() {
            let bob = 0.025 * (self.clock * (0.7 + 0.2 * k as f64) + k as f64).sin();
            let cy = c[1] + bob;
            let x = c[0];
            cards.slab(
                &[
                    (cy + h * 0.5, x - w * 0.3, x + w * 0.12),
                    (cy + h * 0.44, x - w * 0.42, x + w * 0.3),
                    (cy + h * 0.38, x - w * 0.46, x + w * 0.44),
                    (cy + h * 0.1, x - w * 0.5, x + w * 0.49),
                    (cy - h * 0.3, x - w * 0.47, x + w * 0.52),
                    (cy - h * 0.5, x - w * 0.44, x + w * 0.5),
                ],
                1.0,
            );
            // the berg's layers, pencilled on the card
            let lines: Vec<Piece> = (1..3)
                .map(|i| {
                    let y = cy + h * 0.5 - h * (0.3 + 0.2 * i as f64);
                    Piece::new([x - w * 0.42, y], [x + w * 0.4, y - 0.02], 0.007).dark(0.62)
                })
                .collect();
            cards.figure(&lines, &[], 0.8);
        }
        for c in &self.crests {
            let w = u(c.p);
            let len = 0.22 + 0.028 * w.min(40.0);
            let r = 0.022 + 0.0016 * w.min(40.0);
            let lift = 0.04 + 0.006 * w.min(40.0);
            let bob = 0.5 + 0.5 * (self.clock * 2.3 + c.seed * 30.0).sin();
            let d = CREST_LINE;
            let at = |t: f64, up: f64| [c.p[0] + d[0] * len * t, c.p[1] + d[1] * len * t + up];
            let peak = lift * (0.6 + 0.4 * bob);
            let pieces = [
                Piece::new(at(-0.5, 0.0), at(-0.1, peak), r),
                Piece::new(at(-0.1, peak), at(0.25, peak * 0.7), r),
                Piece::new(at(0.25, peak * 0.7), at(0.5, 0.0), r * 0.8),
            ];
            cards.figure(&pieces, &[], 1.0);
        }
    }

    /// The anemometer's head: three cups on their arms round a hub, seen a little from above.
    pub fn draw_cups(&self, cards: &mut Cards) {
        let top = scene::MAST_TOP;
        let mut pieces = Vec::new();
        let mut cups = Vec::new();
        for i in 0..3 {
            let a = self.cups + i as f64 * TAU / 3.0;
            let p = [top[0] + 0.36 * a.cos(), top[1] + 0.07 + 0.11 * a.sin()];
            pieces.push(Piece::new(top, p, 0.016));
            // a cup: its mouth faces along its turn, so it shows dark when it turns toward you
            let mouth = (a + 1.2).sin();
            cups.push(Piece::new(p, p, 0.075));
            cups.push(
                Piece::new(
                    [p[0] + 0.025 * mouth, p[1]],
                    [p[0] + 0.025 * mouth, p[1]],
                    0.045,
                )
                .dark(0.35 + 0.4 * (1.0 - mouth.abs())),
            );
        }
        pieces.push(Piece::new(top, [top[0], top[1] + 0.12], 0.035));
        pieces.extend(cups);
        cards.figure(&pieces, &[top], 1.0);
    }
}

fn in_berg(p: [f64; 2]) -> bool {
    BERGS
        .iter()
        .any(|&(c, w, h)| (p[0] - c[0]).abs() < w * 0.6 && (p[1] - c[1]).abs() < h * 0.75)
}
