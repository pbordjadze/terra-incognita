//! A player without hands, for the tests and the plans: one gate at a time, the garden that will dry
//! soonest first, kept open until well watered unless another is about to dry. It wins most goes, which
//! is how the tests know a go can be won; `examples/solve.rs` prints its taps as a plan's events.

use crate::sim::{Garden, Water, DRY};

/// One gate at a time: the garden that will dry soonest, kept open until well watered, unless
/// another is about to dry first.
pub fn greedy(f: &mut Water) {
    let sun = f.sun().max(0.05);
    let a = f.plan.athar;
    let ttd = |g: &Garden| (g.wet - DRY) / (g.thirst * sun) * a;
    let can = |f: &Water, i: usize| !f.gardens[i].done(f.gold) || !f.on[2];
    let open = (0..f.gardens.len()).find(|&i| f.gardens[i].open);
    let soonest = (0..f.gardens.len())
        .filter(|&i| can(f, i) && Some(i) != open)
        .min_by(|&x, &y| ttd(&f.gardens[x]).total_cmp(&ttd(&f.gardens[y])));
    match (open, soonest) {
        (Some(i), Some(j)) => {
            let (wi, tj) = (f.gardens[i].wet, ttd(&f.gardens[j]));
            if wi > 0.9 || (tj < 5.0 && wi > 0.45) {
                f.tap(i);
                if tj < 12.0 {
                    f.tap(j);
                }
            }
        }
        (None, Some(j)) if ttd(&f.gardens[j]) < 14.0 => f.tap(j),
        _ => {}
    }
}
