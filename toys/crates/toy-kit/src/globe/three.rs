//! The hand after a finger of three lifts.

use super::{Hand, HandState};

impl Hand {
    /// What the hand in `Three` is once one of the fingers has lifted (`lifted`: its last place). One finger left, before
    /// Home, is a finger down: measured from the three's mean it would read its next small move as a swipe.
    /// Two or more left keep the swipe, measured on from the mean of those left, so the lift's jump of the
    /// mean is no swipe and a finger lifted a little early doesn't stop one.
    pub(super) fn after_three(&self, lifted: [f64; 2]) -> HandState {
        let HandState::Three { x0, y0, done } = self.state else {
            return self.state;
        };
        let at = [x0, y0];
        let n = self.fingers.len();
        match (done, n) {
            (_, 0) => HandState::Idle,
            (false, 1) => {
                let (&id, &[x0, y0]) = self.fingers.iter().next().expect("one finger");
                HandState::Down { id, x0, y0 }
            }
            _ => {
                let (mx, my) = self.mean();
                let k = n as f64;
                let before = [
                    (mx * k + lifted[0]) / (k + 1.0),
                    (my * k + lifted[1]) / (k + 1.0),
                ];
                HandState::Three {
                    x0: at[0] + mx - before[0],
                    y0: at[1] + my - before[1],
                    done,
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "three_tests.rs"]
mod tests;
