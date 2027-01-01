//! The keeper's hand, seen at once: under each finger a small torn disc of the paper the horns are cut
//! from (the colour of whoever keeps the light it works), pressed onto the stand as the finger comes down.
//! Held, a ring of ratchet teeth turns round it while the clockwork winds; dragged, it leaves a few
//! smaller scraps behind it along the way; lifted, it shrinks away in a few drawings. The stand is laid
//! again as a finger comes down or lifts, so the picture answers a touch in the drawing it is made in.

use crate::cut::{hash, Look, Stand};
use crate::scene::Shot;
use crate::sea::LIGHTS;

/// Fingers at once, and the scraps a drag leaves behind it.
const MARKS: usize = 6;
const TRAIL: usize = 4;
/// How long a lifted mark takes to go, and how often a drag drops a scrap (seconds).
const FADE: f64 = 0.3;
const DROP: f64 = 1.0 / 12.0;
/// A press longer than this winds (lib.rs's `HOLD_S`).
const WINDS: f64 = 0.28;

#[derive(Clone, Copy, Debug)]
struct Mark {
    id: u64,
    light: usize,
    /// Where (px), and the scraps behind it, newest first.
    at: [f32; 2],
    trail: [[f32; 2]; TRAIL],
    trailing: usize,
    dropped_t: f64,
    down_t: f64,
    up_t: Option<f64>,
}

#[derive(Default)]
pub struct Touches {
    marks: Vec<Mark>,
}

impl Touches {
    pub fn new() -> Touches {
        Touches {
            marks: Vec::with_capacity(MARKS),
        }
    }

    /// A finger came down at `at` (px) on light `light`.
    pub fn down(&mut self, id: u64, at: [f32; 2], light: usize, t: f64) {
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        if self.marks.len() >= MARKS {
            // the oldest lifted one gives way; with none lifted, the new finger goes unmarked
            let Some(k) = self.marks.iter().position(|m| m.up_t.is_some()) else {
                return;
            };
            self.marks.remove(k);
        }
        self.marks.push(Mark {
            id,
            light: light.min(LIGHTS - 1),
            at,
            trail: [at; TRAIL],
            trailing: 0,
            dropped_t: t,
            down_t: t,
            up_t: None,
        });
    }

    /// A finger moved: its mark goes with it, dropping a scrap now and then.
    pub fn moved(&mut self, id: u64, at: [f32; 2], t: f64) {
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        let Some(m) = self
            .marks
            .iter_mut()
            .find(|m| m.id == id && m.up_t.is_none())
        else {
            return;
        };
        let far = (at[0] - m.at[0]).hypot(at[1] - m.at[1]);
        if t - m.dropped_t >= DROP && far > 1.0 {
            m.trail.rotate_right(1);
            m.trail[0] = m.at;
            m.trailing = (m.trailing + 1).min(TRAIL);
            m.dropped_t = t;
        }
        m.at = at;
    }

    pub fn up(&mut self, id: u64, t: f64) {
        for m in self
            .marks
            .iter_mut()
            .filter(|m| m.id == id && m.up_t.is_none())
        {
            m.up_t = Some(t);
        }
    }

    /// Drops the marks that have gone.
    pub fn age(&mut self, t: f64) {
        self.marks
            .retain(|m| m.up_t.is_none_or(|u| t - u < FADE && t >= u - 1.0));
    }

    pub fn lay(&self, shot: &Shot, st: &mut Stand, t: f64) {
        for m in &self.marks {
            let gone = m.up_t.map_or(0.0, |u| ((t - u) / FADE).clamp(0.0, 1.0)) as f32;
            let held = (t - m.down_t).max(0.0);
            // pressed in: a little larger in the first drawings, then settled
            let press = 1.0 + 0.18 * (1.0 - (held / 0.15).min(1.0)) as f32;
            let r = shot.at.pt(11.0) * press * (1.0 - 0.7 * gone);
            let rgb = shot.strips(m.light);
            let seed = 600.0 + (m.id % 97) as f32 * 3.0;
            let look = Look {
                alpha: 1.0 - gone,
                ..Look::paper(rgb, seed)
            };
            for k in 0..m.trailing {
                let s = r * (0.55 - 0.1 * k as f32);
                let q = m.trail[k];
                st.piece(&torn(q, s, seed + 1.0 + k as f32), q, look);
            }
            if m.up_t.is_none() && held > WINDS {
                st.piece(&teeth(m.at, r, held as f32, seed), m.at, look);
            }
            st.piece(&torn(m.at, r, seed), m.at, look);
        }
    }
}

/// A disc torn by hand: nine corners, each a little in or out.
fn torn(c: [f32; 2], r: f32, seed: f32) -> [[f32; 2]; 9] {
    std::array::from_fn(|j| {
        let a = std::f32::consts::TAU * (j as f32 + 0.3 * hash(seed, j as f32)) / 9.0;
        let rr = r * (0.86 + 0.24 * hash(seed + 2.0, j as f32));
        [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
    })
}

/// The ratchet's wheel round a held mark: eight teeth on a rim, turning as it winds.
fn teeth(c: [f32; 2], r: f32, held: f32, seed: f32) -> [[f32; 2]; 32] {
    let turn = held * 2.4 + seed;
    std::array::from_fn(|j| {
        let tooth = j / 4;
        let a = std::f32::consts::TAU * (tooth as f32 + [0.0, 0.15, 0.5, 0.65][j % 4]) / 8.0 + turn;
        let rr = r * if matches!(j % 4, 1 | 2) { 2.05 } else { 1.6 };
        [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_stay_few_and_go() {
        let mut t = Touches::new();
        for i in 0..40 {
            t.down(i, [10.0, 10.0], 9, 0.0);
            t.moved(i, [f32::NAN, 3.0], 0.1);
            t.up(i, 0.2);
        }
        assert!(t.marks.len() <= MARKS);
        t.age(5.0);
        assert!(t.marks.is_empty());
    }
}
