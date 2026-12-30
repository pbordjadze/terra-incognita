//! The phone's lean as the toy reads it: the sideways part of which way is down, measured from how the phone
//! was held (the level), and turned into the flume's control. Shared with `examples/plan.rs`, so a plan it
//! writes plays in the toy exactly as it played there.

/// The lean (the sine of the roll from the level) that sets the flume steepest.
pub const FULL_LEAN: f64 = 0.17;
/// A lean smaller than this is a hand's tremble; one larger than `CLAIM` takes the flume for a round.
pub const TREMBLE: f64 = 0.03;
pub const CLAIM: f64 = 0.07;

#[derive(Clone, Copy, Debug, Default)]
pub struct Level {
    pub neutral: Option<f64>,
    /// Until when (toy s) the level follows the phone quickly, as at a round handed over.
    pub quick_until: f64,
}

impl Level {
    /// The lean now (`now` the downhill's sideways part), the level following the phone as it is held
    /// while nobody plays and for a second after a hand-over, then slowly, a player shifting on the sofa.
    pub fn lean(&mut self, now: f64, t: f64, dt: f64, free: bool) -> f64 {
        let n = *self.neutral.get_or_insert(now);
        let tau = if t < self.quick_until || free {
            0.8
        } else {
            25.0
        };
        let n = n + (now - n) * (1.0 - (-dt / tau).exp());
        self.neutral = Some(n);
        now - n
    }

    /// The level taken again from the phone as it is next read, following it quickly for a second.
    pub fn retake(&mut self, t: f64) {
        self.neutral = None;
        self.quick_until = t + 1.0;
    }
}

/// A lean as the flume's control (-1 .. 1, 0 within a tremble) and whether it is a player's move.
pub fn control(l: f64) -> (f64, bool) {
    if !l.is_finite() || l.abs() <= TREMBLE {
        return (0.0, false);
    }
    let l = l.signum() * (l.abs() - TREMBLE * 0.5);
    ((l / FULL_LEAN).clamp(-1.0, 1.0), l.abs() > CLAIM)
}

/// The lean that gives a control (the inverse of `control`, for writing plans).
pub fn lean_for(u: f64) -> f64 {
    if u == 0.0 {
        0.0
    } else {
        u * FULL_LEAN + u.signum() * TREMBLE * 0.5
    }
}
