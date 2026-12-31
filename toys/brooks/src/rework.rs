//! The still parts of the scene worked over again every frame, as Gratz works the whole surface between
//! exposures and never only what moves: the sky dragged along by the wind in short strokes, the far
//! ridge's violet pulled up into the sky and the sky down into it, the spruce's dark pushed into the
//! ridge and the alders' green into the dark; and one place at a time worked harder, a finger circling
//! in it for a second or two; and a gust crossing the far bank, each spruce it reaches pressed again
//! bent over. The painter lays the scene back over all of it a little each frame, so
//! nothing drifts away from the place, but no two frames of it are the same.

use crate::board::{all_trees, press_tree, ridge, Tree, BANK, RIDGE, TREES};
use crate::canvas::{Canvas, Rng, NX};

/// How far the still parts are laid back toward the scene each frame.
const SETTLE: f32 = 0.11;
/// The rows worked (above the lip bear's back).
const TOP: f32 = BANK - 6.0;
/// Short strokes a frame.
const STROKES: usize = 46;
/// How far a gust bends a spruce's top over (cells), and how long one takes to cross the view (s).
const BEND: f32 = 4.5;
const GUST: f32 = 5.0;

pub struct Rework {
    rng: Rng,
    /// the place worked harder now, and the frames left there
    spot: [f32; 2],
    left: u32,
    trees: Vec<Tree>,
}

impl Default for Rework {
    fn default() -> Self {
        Self::new()
    }
}

impl Rework {
    pub fn new() -> Rework {
        Rework {
            rng: Rng::new(1992),
            spot: [70.0, RIDGE],
            left: 0,
            trees: all_trees(),
        }
    }

    /// One frame's going-over of the still parts, `t` seconds in.
    pub fn frame(&mut self, c: &mut Canvas, t: f32) {
        c.repaint_rows(0, TOP as usize, SETTLE);
        // a gust crossing the far bank from the left: the spruce it reaches pressed again bent over,
        // the ones it has left settling back (laid back with the rest)
        let front = ((t / GUST).fract() * 1.6 - 0.3) * NX as f32;
        for tree in &self.trees {
            let d = (tree.x - front) / 50.0;
            let gust = (-d * d).exp();
            if gust > 0.08 {
                let sway = BEND * gust * (1.0 + 0.3 * (t * 7.0 + tree.x).sin());
                press_tree(c, tree, sway, 0.85);
            }
        }
        let r = &mut self.rng;
        for _ in 0..STROKES {
            let x = r.range(0.0, NX as f32);
            let pick = r.unit();
            let (at, d) = if pick < 0.35 {
                // across the ridge's top, up or down
                let y = ridge(x) + r.range(-3.0, 5.0);
                let up = if r.unit() < 0.5 { -1.0 } else { 1.0 };
                ([x, y], [r.range(-2.0, 2.0), up * r.range(4.0, 8.0)])
            } else if pick < 0.7 {
                // the forest: the dark pushed up into the ridge, or a tier dragged along its sweep
                let y = r.range(RIDGE + 8.0, TOP - 4.0);
                let a = r.range(-2.6, -0.5);
                ([x, y], [a.cos() * 6.0, a.sin() * 6.0])
            } else {
                // the sky, dragged on by the wind
                let y = r.range(2.0, RIDGE - 12.0);
                ([x, y], [r.range(6.0, 12.0), r.range(-1.0, 1.0)])
            };
            let rad = r.range(2.0, 3.6);
            c.smear(at, [at[0] + d[0] * 1.4, at[1] + d[1] * 1.4], rad, 0.7);
        }
        // the place worked harder: a finger circling, the colours there turned into each other
        if self.left == 0 {
            let x = r.range(12.0, NX as f32 - 12.0);
            let y = if r.unit() < 0.6 {
                ridge(x) + r.range(-6.0, 10.0)
            } else {
                r.range(TREES - 30.0, TOP - 10.0)
            };
            self.spot = [x, y];
            self.left = 12 + (r.unit() * 14.0) as u32;
        }
        self.left -= 1;
        let turn = self.left as f32 * 0.9;
        for k in 0..5 {
            let a = turn + k as f32 * 1.25;
            let o = 4.0 + k as f32 * 1.6;
            let p = [self.spot[0] + a.cos() * o, self.spot[1] + a.sin() * o * 0.7];
            let q = [
                self.spot[0] + (a + 0.9).cos() * (o + 2.0),
                self.spot[1] + (a + 0.9).sin() * (o + 2.0) * 0.7,
            ];
            c.smear(p, q, 2.4, 0.7);
        }
    }
}
