//! The far bank: more berembang trees further down the river, small with distance, each with its own
//! fireflies keeping a rhythm of its own. They are the river beyond the few trees you play with, and they
//! answer it: once your trees flash as one, the flashes are seen from tree to tree down the bank, and the
//! far trees fall into the same beat one after another outward from the middle, so the whole riverbank
//! ends the night flashing as one. Each night won lights more of them.
//!
//! A far tree is cheaper than a near one: one clock for the tree and its few dozen fireflies spread a
//! little round it (`spread`: wide while it keeps its own time, narrow once it has joined), rather than a
//! clock each. The far trees, how many, and the wave's pace are invented (SOURCES.md).

use crate::det;
use crate::river::{toward, wrap, River, Rng, FLASH_S, PERIOD, WATER};

/// Far trees in one stretch of bank (they repeat along the river every `SPAN`).
pub const FAR_TREES: usize = 64;
/// Fireflies drawn on each.
pub const FAR_DOTS: usize = 40;
/// The stretch of bank (world units) the far trees cover before they repeat.
const SPAN: f32 = 2.8;
/// The far bank moves past at this fraction of the near trees' pace (it is further off).
pub const PARALLAX: f32 = 0.35;
/// How many far trees have fireflies on the first night, and how many more each night won adds.
const LIT_FIRST: usize = 24;
const LIT_A_STAR: usize = 5;
/// How fast the beat spreads down the bank once the near river is one (world units a second), and how
/// soon the first far trees take it up (s).
const WAVE: f32 = 0.32;
const WAVE_FROM: f32 = 0.6;

#[derive(Clone, Copy, Debug)]
pub struct Far {
    /// Where along the stretch (0..SPAN), its crown's half-width and height (world units).
    pub x: f32,
    pub w: f32,
    pub h: f32,
    /// Its clock, its pace, and how widely its fireflies' clocks are spread round it (0 all at once).
    pub phase: f32,
    pub rate: f32,
    pub spread: f32,
    /// Its order among the far trees for lighting: the `n` lowest have fireflies.
    pub rank: u8,
    pub seed: u64,
}

pub struct Bank {
    pub trees: Vec<Far>,
    /// The river's mean clock last step, and its pace as it has been seen to run (turns a second).
    pub(crate) last_mean: f32,
    pub(crate) pace: f32,
    /// Each firefly's place in its crown (-1..1 each way) and how far its clock stands from the tree's
    /// (-1..1, times the tree's spread): the same for every far tree, turned by its seed when drawn.
    pub dots: [([f32; 2], f32); FAR_DOTS],
}

impl Default for Bank {
    fn default() -> Bank {
        let mut rng = Rng(0xfa7_ba4c);
        let mut order: Vec<u8> = (0..FAR_TREES as u8).collect();
        for i in (1..order.len()).rev() {
            let j = (rng.f() * (i + 1) as f32) as usize % (i + 1);
            order.swap(i, j);
        }
        let trees = (0..FAR_TREES)
            .map(|i| {
                let w = 0.012 + 0.016 * rng.f();
                Far {
                    x: (i as f32 + 0.5 + rng.s() * 0.3) * SPAN / FAR_TREES as f32,
                    w,
                    h: w * (1.0 + 0.7 * rng.f()),
                    phase: rng.f(),
                    rate: 1.0 / PERIOD * (1.0 + rng.s() * 0.012),
                    spread: 0.14,
                    rank: order[i],
                    seed: rng.bits(),
                }
            })
            .collect();
        let dots = std::array::from_fn(|_| {
            let a = rng.f() * std::f32::consts::TAU;
            let r = rng.f().sqrt();
            ([a.cos() * r, a.sin() * r], rng.s())
        });
        Bank {
            trees,
            last_mean: 0.0,
            pace: 1.0 / PERIOD,
            dots,
        }
    }
}

impl Bank {
    /// Where far tree `i` stands across the glass now (world x), the boat having come `travel`.
    pub fn x_of(&self, i: usize, travel: f32) -> f32 {
        let x = self.trees[i].x - travel * PARALLAX + 0.2;
        x - (x / SPAN).floor() * SPAN - 0.2
    }

    /// Whether the beat of a river won `won` seconds ago has come down the bank to a far tree at `x`.
    pub fn reached(x: f32, won: Option<f32>) -> bool {
        won.is_some_and(|s| s > WAVE_FROM + (x - 0.5).abs() / WAVE)
    }

    /// How many far trees have fireflies, by nights won.
    pub fn lit(stars: u32) -> usize {
        (LIT_FIRST + LIT_A_STAR * stars.min(100) as usize).min(FAR_TREES)
    }

    /// Time moves `dt`: each far tree runs its own clock, and once the near river is one (or every
    /// firefly sees the whole river) it comes round to the river's beat when the wave reaches it.
    pub fn step(&mut self, dt: f32, river: &River) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let travel = river.travel();
        let won = river.won_for();
        let nudging = river.on[0];
        let everyone = !river.on[1];
        if dt > 0.0 && river.order > 0.5 {
            let seen = wrap(river.mean - self.last_mean) / dt;
            if (1.5..6.0).contains(&seen) {
                self.pace += (seen - self.pace) * (1.0 - det::exp_neg(-dt * 2.0));
            }
        }
        self.last_mean = river.mean;
        let pace = self.pace;
        for i in 0..self.trees.len() {
            let x = self.x_of(i, travel);
            let f = &mut self.trees[i];
            let reached = Bank::reached(x, won);
            let (aim_spread, pull) = if !nudging {
                (0.5, 0.0)
            } else if reached || (everyone && river.order > 0.6) {
                (0.025, 3.0)
            } else {
                (0.14, 0.0)
            };
            f.spread += (aim_spread - f.spread) * (1.0 - det::exp_neg(-dt * 1.5));
            // a tree that has joined keeps the river's pace and comes round to its beat
            f.phase = wrap(f.phase + if pull > 0.0 { pace } else { f.rate } * dt);
            if pull > 0.0 {
                let d = toward(f.phase, river.mean);
                f.phase = wrap(f.phase + d * (1.0 - det::exp_neg(-dt * pull)));
            }
        }
    }

    /// Whether far tree `i`'s firefly `k` is lit now, and how brightly (0..1).
    pub fn dot_lit(&self, i: usize, k: usize) -> f32 {
        let f = &self.trees[i];
        let (_, off) = self.dots[k];
        // each firefly's own offset, turned by the tree's seed so trees don't share a pattern
        let o = off * (1.0 + ((f.seed >> (k % 32)) & 1) as f32 * 0.3);
        let since = wrap(f.phase - o * f.spread) / f.rate;
        if since < FLASH_S {
            1.0 - since / FLASH_S * 0.5
        } else {
            0.0
        }
    }

    /// The foot of a far tree on the far bank (world), across the glass at `x`.
    pub fn foot(x: f32) -> [f32; 2] {
        [x, WATER - 0.004]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_far_bank_comes_round_once_the_river_is_one() {
        let mut river = River::new(0, 7);
        let mut bank = Bank::default();
        river.age = 20.0;
        river.won_at = Some(20.0);
        river.order = 1.0;
        for _ in 0..(60 * 12) {
            river.age += 1.0 / 60.0;
            river.mean = wrap(river.mean + 1.0 / 60.0 / PERIOD);
            bank.step(1.0 / 60.0, &river);
        }
        let travel = river.travel();
        for (i, f) in bank.trees.iter().enumerate() {
            let x = bank.x_of(i, travel);
            if (0.0..1.0).contains(&x) {
                assert!(toward(f.phase, river.mean).abs() < 0.08, "tree {i} at {x}");
                assert!(f.spread < 0.05);
            }
        }
    }

    #[test]
    fn far_trees_stay_on_the_glass_and_lit_counts_are_bounded() {
        let bank = Bank::default();
        for travel in [0.0, 1.3, 2.6, 260.0, 26_000.0] {
            for i in 0..FAR_TREES {
                let x = bank.x_of(i, travel);
                assert!(x.is_finite() && (-0.2..SPAN).contains(&x));
            }
        }
        assert_eq!(Bank::lit(0), LIT_FIRST);
        assert_eq!(Bank::lit(u32::MAX), FAR_TREES);
    }
}
