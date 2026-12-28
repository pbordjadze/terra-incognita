//! The phone's tilt toward and away from the reader as the burner and the vent, measured from how the
//! phone is held (people hold it 30–45° back, not flat). The level is taken when a round starts, once the
//! phone has settled (it may be mid-handover), and follows the hand slowly after; a phone picked up off a
//! table, put down or handed on (far off the level and then still) has its level taken again, and a tilt
//! pinned at full for long is let go in seconds, so a stale level can't hold the burner or the vent all
//! morning.

/// How far the phone tilts from the level for the burner or the vent to be full (degrees), and how much
/// is a hand's tremble.
const FULL: f64 = 10.0;
const DEAD: f64 = 2.5;
/// How slowly the level follows the phone (seconds).
const EASE: f64 = 40.0;
/// A phone this far from the level and still this long was picked up, put down or handed on, not tilted
/// by someone flying (full is `DEAD + FULL`): the level is taken again.
const RETAKE: f64 = 28.0;
const RETAKE_STILL: f64 = 0.8;
/// Turning slower than this (degrees a second) the phone is still; a round's level is taken once it has
/// been still this long, or after `CAPTURE_BY` seconds whatever it is doing.
const STILL_RATE: f64 = 6.0;
const CAPTURE_STILL: f64 = 0.3;
const CAPTURE_BY: f64 = 1.5;
/// Held at full burn or full vent this long, the phone is more likely resting at a new angle than flown:
/// the level then follows it in seconds.
const PINNED: f64 = 10.0;
const PINNED_EASE: f64 = 3.0;
/// A tilt this far is someone flying.
const PLAYS: f64 = 5.0;

/// The phone's tilt toward or away from the reader (degrees): 0 flat on its back, 90 upright.
pub fn pitch(g: [f64; 3]) -> Option<f64> {
    let p = (-g[1]).atan2(-g[2]).to_degrees();
    p.is_finite().then_some(p)
}

/// An angle's difference brought into -180..180 (a phone turned past face down doesn't jump a turn).
pub fn turn(d: f64) -> f64 {
    (d + 180.0).rem_euclid(360.0) - 180.0
}

/// What the tilt asks for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ask {
    pub burn: f64,
    pub vent: f64,
    /// Tilted far enough that someone is flying.
    pub flying: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Tilt {
    pub pitch: Option<f64>,
    level: Option<f64>,
    /// The level is still to be taken (and how long it has waited).
    capture: Option<f64>,
    /// How fast the phone is turning (degrees a second, smoothed), how long it has been still, and how
    /// long the tilt has been at full.
    rate: f64,
    still: f64,
    pinned: f64,
}

impl Tilt {
    /// A round begins: its level is taken once the phone settles.
    pub fn start(&mut self) {
        self.capture = Some(0.0);
        self.still = 0.0;
    }

    /// The phone's gravity this frame (`dt` seconds since the last), and whether the toy is flying the
    /// morning by itself (then a phone picked up is only settling, not yet flying).
    pub fn step(&mut self, gravity: Option<[f64; 3]>, dt: f64, alone: bool) -> Ask {
        let was = self.pitch;
        self.pitch = gravity.and_then(pitch);
        let Some(p) = self.pitch else {
            return Ask::default();
        };
        if let (Some(a), true) = (was, dt > 0.0) {
            let r = turn(p - a).abs() / dt;
            self.rate += (r - self.rate) * (1.0 - (-dt / 0.15).exp());
        }
        self.still = if self.rate < STILL_RATE {
            self.still + dt
        } else {
            0.0
        };
        let n = *self.level.get_or_insert(p);
        let mut d = turn(n - p);
        if self.capture.is_none() && alone && d.abs() > RETAKE {
            // a phone picked up while the toy flies itself: where it settles is the level, and a tilt
            // from there takes the morning over
            self.capture = Some(0.0);
        }
        if let Some(c) = self.capture.as_mut() {
            *c += dt;
        }
        let settled = self.still > CAPTURE_STILL || self.capture.is_some_and(|c| c > CAPTURE_BY);
        let retake = d.abs() > RETAKE && self.still > RETAKE_STILL;
        if retake || (self.capture.is_some() && settled) {
            self.level = Some(p);
            self.capture = None;
            self.pinned = 0.0;
            d = 0.0;
        }
        if self.capture.is_some() {
            return Ask::default();
        }
        // tilting forward lays the phone flatter
        let u = ((d.abs() - DEAD).max(0.0) / FULL).min(1.0) * d.signum();
        // (once let go, it goes on letting go until the tilt is back in the hand's tremble)
        let letting_go = self.pinned > PINNED && d.abs() > DEAD;
        self.pinned = if d.abs() >= DEAD + FULL || letting_go {
            self.pinned + dt
        } else {
            0.0
        };
        let ease = if self.pinned > PINNED {
            PINNED_EASE
        } else {
            EASE
        };
        let n = self.level.unwrap_or(p);
        self.level = Some(n - turn(n - p) * (dt / ease).min(1.0));
        Ask {
            burn: u.max(0.0),
            vent: (-u).max(0.0),
            flying: d.abs() > PLAYS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gravity for a phone tilted `deg` back from flat.
    fn held(deg: f64) -> Option<[f64; 3]> {
        let r = deg.to_radians();
        Some([0.0, -r.sin(), -r.cos()])
    }

    fn run(t: &mut Tilt, deg: f64, secs: f64, alone: bool) -> Ask {
        let mut a = Ask::default();
        for _ in 0..(secs * 60.0) as usize {
            a = t.step(held(deg), 1.0 / 60.0, alone);
        }
        a
    }

    #[test]
    fn a_small_lean_forward_burns_and_back_vents() {
        let mut t = Tilt::default();
        t.start();
        run(&mut t, 45.0, 1.0, false);
        assert!(run(&mut t, 32.0, 0.5, false).burn > 0.9);
        assert!(run(&mut t, 58.0, 0.5, false).vent > 0.9);
        assert_eq!(run(&mut t, 45.0, 0.5, false).burn, 0.0);
    }

    #[test]
    fn a_phone_picked_up_off_the_table_is_level_where_it_settles() {
        let mut t = Tilt::default();
        t.start();
        run(&mut t, 0.0, 3.0, false);
        // lifted to 45 in half a second, then held
        for i in 0..30 {
            t.step(held(i as f64 * 1.5), 1.0 / 60.0, false);
        }
        let a = run(&mut t, 45.0, 1.5, false);
        assert_eq!((a.burn, a.vent), (0.0, 0.0), "{a:?}");
    }

    #[test]
    fn a_round_begun_mid_handover_takes_the_level_once_it_settles() {
        let mut t = Tilt::default();
        run(&mut t, 40.0, 2.0, false);
        t.start();
        // still swinging from one hand to the next
        for i in 0..20 {
            t.step(held(40.0 + i as f64 * 2.0), 1.0 / 60.0, false);
        }
        let a = run(&mut t, 70.0, 1.0, false);
        assert_eq!((a.burn, a.vent), (0.0, 0.0), "{a:?}");
    }

    #[test]
    fn a_slow_lift_lets_go_of_the_vent_in_seconds() {
        let mut t = Tilt::default();
        t.start();
        run(&mut t, 0.0, 1.0, false);
        // up to 20 degrees so slowly it never seems to move
        for i in 0..400 {
            t.step(held(i as f64 * 0.05), 1.0 / 60.0, false);
        }
        assert!(run(&mut t, 20.0, 15.0, false).vent < 0.2);
    }

    #[test]
    fn past_face_down_the_angle_does_not_jump_a_turn() {
        assert!((turn(179.0 - -179.0) - -2.0).abs() < 1e-9);
        let mut t = Tilt::default();
        t.start();
        run(&mut t, 179.0, 1.0, false);
        let a = run(&mut t, 181.0, 0.3, false);
        assert_eq!((a.burn, a.vent), (0.0, 0.0), "{a:?}");
    }
}
