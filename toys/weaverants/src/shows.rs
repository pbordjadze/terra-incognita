//! What this device shows, from its part in the room (`Line::role`) and what it showed before; and when the
//! artist's hand shows the pull.
//!
//! A phone that was an ant round a big screen never falls into the solo nest: when its line ends (it left,
//! the line was lost for good, or the room was full), it keeps its own ant on the card, saying the room has
//! gone, until its reader touches it to pull alone.
//!
//! The hand (and alone, the YOU card) shows the pull once, until the first good pull, and after that only
//! when nobody has touched for a long while; never in the first moment, so a screen that is about to start a
//! room doesn't open on it.

use toy_kit::together::Role;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shows {
    /// the nest by itself: the colony, and a finger one more ant
    #[default]
    Alone,
    /// the big screen: the nest for the room
    Screen,
    /// a phone round the screen: one ant
    Pad,
    /// a phone whose room has gone: its ant waits, until a touch
    Left,
}

impl Shows {
    /// What to show now, for the line's role now.
    pub fn after(self, role: Role) -> Shows {
        match role {
            Role::Screen => Shows::Screen,
            Role::Pad => Shows::Pad,
            Role::Alone if matches!(self, Shows::Pad | Shows::Left) => Shows::Left,
            Role::Alone => Shows::Alone,
        }
    }

    /// Whether the phone's own view is drawn (its ant, or its ant waiting).
    pub fn phone(self) -> bool {
        matches!(self, Shows::Pad | Shows::Left)
    }
}

/// Held this long in all, a finger has pulled well: the hand stops showing.
const GOOD: f64 = 1.2;
/// After the first good pull, the hand comes back only after this long untouched.
const LONG_IDLE: f64 = 25.0;
/// Never in the first moment (a screen starting a room is still alone then).
const NOT_BEFORE: f64 = 1.5;

/// When the hand shows the pull.
#[derive(Clone, Copy, Debug)]
pub struct Hint {
    held: f64,
    last: f64,
}

impl Default for Hint {
    fn default() -> Hint {
        Hint {
            held: 0.0,
            last: f64::NEG_INFINITY,
        }
    }
}

impl Hint {
    /// The finger this step: `e` how hard it pulls, at `t`, for `dt`.
    pub fn feel(&mut self, e: f32, t: f64, dt: f64) {
        if e > 0.0 {
            if dt.is_finite() {
                self.held += dt.clamp(0.0, 0.1);
            }
            self.last = t;
        }
    }

    /// Whether the hand shows now.
    pub fn shows(&self, e: f32, t: f64) -> bool {
        e <= 0.0 && t >= NOT_BEFORE && (self.held < GOOD || t - self.last > LONG_IDLE)
    }
}

#[cfg(test)]
mod tests {
    use super::{Hint, Shows};
    use toy_kit::together::{Ask, Line, Role, Together};

    /// Runs a line through `asks`, the shown part following its role after each.
    fn run(asks: &[Ask]) -> Vec<Shows> {
        let t = Together::room("weaverants", 16);
        let mut line = Line::default();
        let mut shows = Shows::Alone;
        let mut seen = Vec::new();
        for a in asks {
            line.ask(a.clone(), Some(&t));
            line.tick(1.0, Some(&t));
            shows = shows.after(line.role());
            seen.push(shows);
        }
        seen
    }

    fn got(s: &str) -> Ask {
        Ask::Got(s.into())
    }

    #[test]
    fn a_phone_that_leaves_waits_and_never_plays_alone_by_itself() {
        let seen = run(&[
            Ask::Join("BCDF".into()),
            Ask::Opened,
            got(r#"{"you":2,"here":[0,1,2],"screen":0}"#),
            Ask::Leave,
        ]);
        assert_eq!(seen[2], Shows::Pad);
        assert_eq!(*seen.last().unwrap(), Shows::Left);
        // and stays waiting, however long, until its own touch
        assert_eq!(Shows::Left.after(Role::Alone), Shows::Left);
    }

    #[test]
    fn a_phone_refused_by_a_full_room_waits() {
        let seen = run(&[
            Ask::Join("BCDF".into()),
            Ask::Opened,
            got(r#"{"full":true}"#),
        ]);
        assert_eq!(seen[0], Shows::Pad);
        assert_eq!(*seen.last().unwrap(), Shows::Left);
    }

    #[test]
    fn a_phone_whose_line_drops_stays_an_ant() {
        let seen = run(&[
            Ask::Join("BCDF".into()),
            Ask::Opened,
            got(r#"{"you":1,"here":[0,1],"screen":0}"#),
            Ask::Closed,
        ]);
        assert!(seen.iter().all(|s| *s == Shows::Pad), "{seen:?}");
    }

    #[test]
    fn alone_and_the_screen_are_themselves() {
        assert_eq!(Shows::Alone.after(Role::Alone), Shows::Alone);
        assert_eq!(Shows::Alone.after(Role::Screen), Shows::Screen);
        assert_eq!(Shows::Screen.after(Role::Alone), Shows::Alone);
        assert_eq!(Shows::Left.after(Role::Pad), Shows::Pad);
        assert!(Shows::Left.phone() && Shows::Pad.phone() && !Shows::Alone.phone());
    }

    #[test]
    fn the_hand_shows_once_then_only_after_a_long_idle() {
        let mut h = Hint::default();
        assert!(!h.shows(0.0, 0.5), "not in the first moment");
        assert!(h.shows(0.0, 2.0));
        // a short tap doesn't count as a good pull
        h.feel(0.5, 2.0, 0.2);
        assert!(h.shows(0.0, 2.3));
        let mut t = 3.0;
        while t < 4.5 {
            h.feel(0.7, t, 1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        assert!(!h.shows(0.0, 5.0));
        assert!(!h.shows(0.0, 20.0));
        assert!(h.shows(0.0, 31.0));
        assert!(!h.shows(0.6, 31.0), "never while a finger is down");
    }
}
