//! The bay: the chop's crests chalked in again each exposure, longer and harder as it blows (the two tabular
//! bergs aground in it are on the board, `scene.rs`); and the anemometer's cups, cut from card, on their mast, turned as fast as the wind turns real cups (which, filmed a frame at a time, they outrun).

use crate::cards::{Cards, Piece};
use crate::chalk::Chalk;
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

/// The bergs: centre, width, height (the reflection goes as far again below).
pub const BERGS: [([f64; 2], f64, f64); 2] = [([2.9, -7.1], 3.0, 0.85), ([-3.3, -8.2], 2.0, 0.55)];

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

    /// The chop, chalked in again for each exposure (the hand's chalk boils from one to the next): short
    /// crests, longer and harder pressed the harder the wind.
    pub fn draw_bay(&self, chalk: &mut Chalk, u: impl Fn([f64; 2]) -> f64) {
        for c in &self.crests {
            let w = u(c.p).min(40.0);
            let len = 0.18 + 0.022 * w;
            let lift = 0.02 + 0.004 * w;
            let bob = 0.5 + 0.5 * (self.clock * 2.3 + c.seed * 30.0).sin();
            let d = CREST_LINE;
            let at = |t: f64, up: f64| [c.p[0] + d[0] * len * t, c.p[1] + d[1] * len * t + up];
            let peak = lift * (0.6 + 0.4 * bob);
            chalk.press = 0.45 + 0.012 * w;
            chalk.stroke(
                &[at(-0.5, 0.0), at(-0.1, peak), at(0.5, -0.01)],
                1.3 + 0.04 * w,
            );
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
    BERGS.iter().any(|&(c, w, h)| {
        (p[0] - c[0]).abs() < w * 0.6 && p[1] - c[1] < h * 0.75 && c[1] - p[1] < h * 1.6
    })
}
