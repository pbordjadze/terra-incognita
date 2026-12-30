//! What the reader's hand asks of the pot: from the phone's tilt (tip it to the right to pour, stand it
//! up to lift the pot), or from a finger (hold to pour, the pot's spout follows the finger up and down,
//! a drag to the right tips it further). A finger always wins while it is down.
//!
//! The tilt is read from how the phone was held when it last came to rest at a round's start: until it
//! settles nothing is read (a phone being handed over or picked up off a table steers nothing), then the
//! level follows the hand quickly for a second while it trembles, then slowly (someone shifting on a sofa).

/// The sideways lean (sine) that tips the pot right over, and the lean that starts it: small enough for
/// someone on a sofa.
const TIP_FULL: f64 = 0.32;
const TIP_DEAD: f64 = 0.035;
/// The pitch (radians, the phone stood up from where it was held) that lifts the pot all the way, and
/// the height (cm) the spout is held at the level.
const LIFT_FULL: f64 = 0.45;
const LEVEL_HEIGHT: f32 = 12.0;
/// How still (g, the gravity's wander) the phone must be, and for how long (s), to have settled.
const STILL: f64 = 0.03;
const STILL_FOR: f64 = 0.35;
/// The level's ease: quick for its first second, then slow (s).
const QUICK: f64 = 0.5;
const SLOW: f64 = 25.0;
/// A lean or a lift past this is someone playing.
pub const PLAYING: f64 = 0.07;
/// The tip a finger pours at, and how far right (points) it drags to tip right over.
const FINGER_TIP: f32 = 0.82;
const FINGER_DRAG: f64 = 120.0;

#[derive(Default)]
pub struct Tilt {
    level: Option<[f64; 3]>,
    /// the gravity smoothed, and how long it has been still
    calm: Option<[f64; 3]>,
    still_for: f64,
    since_level: f64,
    /// what the tilt asks now: a lean (sine) and a lift (radians) from the level
    pub lean: f64,
    pub lift: f64,
}

fn pitch(g: [f64; 3]) -> f64 {
    // 0 with the phone upright, a quarter turn lying face up
    (-g[2]).atan2(-g[1])
}

fn wrap(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    (a + std::f64::consts::PI).rem_euclid(t) - std::f64::consts::PI
}

impl Tilt {
    /// Forget the level: it is taken afresh when the phone next comes to rest.
    pub fn reset(&mut self) {
        self.level = None;
        self.still_for = 0.0;
        self.lean = 0.0;
        self.lift = 0.0;
    }

    /// Reads the gravity. `idle`: no one is pouring now (a glass waits, or the host pours his own), so a
    /// phone come to rest in a new way is taken as the new level (handed over, laid back on a sofa).
    pub fn read(&mut self, g: Option<[f64; 3]>, dt: f64, idle: bool) {
        let Some(g) = g.filter(|g| g.iter().all(|v| v.is_finite())) else {
            self.lean = 0.0;
            self.lift = 0.0;
            return;
        };
        let calm = self.calm.get_or_insert(g);
        let k = (dt / 0.25).min(1.0);
        let mut wander: f64 = 0.0;
        for i in 0..3 {
            calm[i] += (g[i] - calm[i]) * k;
            wander = wander.max((g[i] - calm[i]).abs());
        }
        self.still_for = if wander < STILL {
            self.still_for + dt
        } else {
            0.0
        };
        let Some(level) = self.level.as_mut() else {
            if self.still_for > STILL_FOR {
                self.level = Some(g);
                self.since_level = 0.0;
            }
            self.lean = 0.0;
            self.lift = 0.0;
            return;
        };
        self.since_level += dt;
        if idle && self.still_for > 1.0 && self.since_level > 1.0 {
            let moved = (g[0] - level[0])
                .abs()
                .max(wrap(pitch(*level) - pitch(g)).abs());
            if moved > PLAYING * 0.5 && g[0] - level[0] <= PLAYING {
                *level = g;
                self.since_level = 0.0;
            }
        }
        let lean = g[0] - level[0];
        let lift = wrap(pitch(*level) - pitch(g));
        // quick only while it is a tremble, so a first deliberate tilt isn't eaten
        let quick = self.since_level < 1.0 && lean.abs() < PLAYING && lift.abs() < PLAYING;
        let tau = if quick { QUICK } else { SLOW };
        let e = (dt / tau).min(1.0);
        for i in 0..3 {
            level[i] += (g[i] - level[i]) * e;
        }
        self.lean = lean;
        self.lift = lift;
    }

    /// Whether the phone is being moved on purpose.
    pub fn playing(&self) -> bool {
        self.lean > PLAYING || self.lift > PLAYING
    }

    /// The tip (0..1) and the spout's height (cm) the tilt asks for.
    pub fn ask(&self) -> (f32, f32) {
        let tip = ((self.lean - TIP_DEAD) / (TIP_FULL - TIP_DEAD)).clamp(0.0, 1.0) as f32;
        let up = (self.lift / LIFT_FULL).clamp(-0.2, 1.0) as f32;
        let span = crate::pour::H_MAX - LEVEL_HEIGHT;
        (tip, LEVEL_HEIGHT + span * up.max(0.0) + 36.0 * up.min(0.0))
    }
}

/// A finger on the glass: its id, where it went down (points), where it is.
#[derive(Clone, Copy, Debug)]
pub struct Finger {
    pub id: u64,
    pub down: [f64; 2],
    pub at: [f64; 2],
    /// how long it has been down (s): the pour comes on over a moment
    pub held: f64,
}

impl Finger {
    /// The tip it asks for: a steady pour, more as it drags right.
    pub fn tip(&self) -> f32 {
        let ramp = (self.held / 0.2).min(1.0) as f32;
        let drag = ((self.at[0] - self.down[0]) / FINGER_DRAG) as f32;
        ((FINGER_TIP + 0.18 * drag) * ramp).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_read_until_the_phone_settles_then_a_tip_pours() {
        let mut t = Tilt::default();
        let held = [0.0, -0.8, -0.6];
        // being handed over: the gravity swinging
        for i in 0..60 {
            let s = (i as f64 * 0.4).sin() * 0.3;
            t.read(Some([s, -0.8, -0.6]), 1.0 / 60.0, true);
            assert_eq!(t.ask().0, 0.0);
        }
        for _ in 0..60 {
            t.read(Some(held), 1.0 / 60.0, true);
        }
        assert_eq!(t.ask().0, 0.0);
        // tipped right by about 15 degrees
        for _ in 0..30 {
            t.read(Some([0.25, -0.77, -0.58]), 1.0 / 60.0, false);
        }
        assert!(t.ask().0 > 0.6, "{:?}", t.ask());
        // stood up: the pot goes higher
        let (_, low) = t.ask();
        for _ in 0..30 {
            t.read(Some([0.25, -0.95, -0.2]), 1.0 / 60.0, false);
        }
        assert!(t.ask().1 > low + 20.0, "{:?}", t.ask());
    }
}
