//! The room each beetle keeps on the bark, so that no two puppets share the picture: how near one may
//! walk to another, and where a flyer may land.

use super::{reach, Wood, REACH};
use crate::beetle::Act;

impl Wood {
    /// The room beetle `i` keeps from beetle `j` along the bark: how far each reaches toward the other (its
    /// antlers if it faces that way, else its back), and a little more, so no two puppets share the picture.
    pub(super) fn room(&self, i: usize, j: usize) -> f64 {
        let (a, b) = (&self.beetles[i], &self.beetles[j]);
        reach(a, b.x) + reach(b, a.x) + 0.3
    }

    /// Whether beetle `i` at `x` would be inside the room of another on the bark that it's nearer to than
    /// it is now.
    pub(super) fn blocked(&self, i: usize, x: f64) -> bool {
        let now = self.beetles[i].x;
        (0..self.beetles.len()).any(|j| {
            let Some(at) = self.place(j) else {
                return false;
            };
            j != i && (x - at).abs() < self.room(i, j) && (x - at).abs() < (now - at).abs()
        })
    }

    /// Where beetle `j` is (or is about to be) on the bark, if it's there or landing.
    pub(super) fn place(&self, j: usize) -> Option<f64> {
        let o = &self.beetles[j];
        match o.act {
            Act::Fly { to, land: true, .. } => Some(to[0]),
            _ if o.on_bark() => Some(o.x),
            _ => None,
        }
    }

    /// The nearest place to `x` on the bark where beetle `i` can land without landing on anyone, if any; it
    /// keeps well clear of a pair that's fighting, which sways and lifts.
    pub(super) fn clear(&self, i: usize, x: f64) -> Option<f64> {
        let free = |c: f64| {
            (0..self.beetles.len()).all(|j| {
                let fighting = matches!(
                    self.beetles[j].act,
                    Act::Square { .. } | Act::Grapple { .. } | Act::Lift { .. }
                );
                let margin = if fighting { 3.5 } else { 0.5 };
                j == i
                    || self
                        .place(j)
                        .is_none_or(|at| (c - at).abs() >= self.room(i, j) + margin)
            })
        };
        for k in 0..40 {
            let d = 0.5 * (k / 2) as f64 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let c = (x + d).clamp(-REACH, REACH);
            if free(c) {
                return Some(c);
            }
        }
        None
    }
}
