//! The hand after a finger of three lifts.

use super::{Hand, HandState};
use crate::model::Camera;

impl Hand {
    /// What the hand is once a finger of a three-finger touch has lifted (`done`: its swipe already asked for
    /// Home). The swipe is measured from the three fingers' mean, so the fingers left can't keep it: one left
    /// a long way from that mean would read its next small move as a swipe. Before Home, one finger left is a
    /// finger down and two a pinch, from where they are now; after it, the rest of the touch is still the
    /// swipe's, done, from the mean of those left.
    pub(super) fn after_three(&self, cam: &Camera, done: bool) -> HandState {
        let mut left: Vec<_> = self.fingers.iter().map(|(id, p)| (*id, *p)).collect();
        left.sort_by_key(|(id, _)| *id);
        match (done, left.as_slice()) {
            (_, []) => HandState::Idle,
            (false, [(id, [x0, y0])]) => HandState::Down {
                id: *id,
                x0: *x0,
                y0: *y0,
            },
            (false, [(a, _), (b, _)]) => HandState::Pinch {
                a: *a,
                b: *b,
                zoom0: cam.zoom,
                scale: 1.0,
            },
            _ => {
                let (x0, y0) = self.mean();
                HandState::Three { x0, y0, done }
            }
        }
    }
}

#[cfg(test)]
#[path = "three_tests.rs"]
mod tests;
