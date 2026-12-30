//! What this device shows, from its part in the room (`Line::role`) and what it showed before. A phone that
//! was round a big screen never falls into the solo race: when its line ends (it left, the line was lost
//! for good, or the room was full), it stands on the bank, saying so, until its reader taps to drum alone.

use toy_kit::together::Role;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shows {
    /// the race by itself: the reader drums for the red boat
    #[default]
    Alone,
    /// the big screen: the race for the room
    Screen,
    /// a phone round the screen: a bench of a boat
    Pad,
    /// a phone whose room has ended: on the bank, until a tap
    Bank,
}

impl Shows {
    /// What to show now, for the line's role now.
    pub fn after(self, role: Role) -> Shows {
        match role {
            Role::Screen => Shows::Screen,
            Role::Pad => Shows::Pad,
            Role::Alone if matches!(self, Shows::Pad | Shows::Bank) => Shows::Bank,
            Role::Alone => Shows::Alone,
        }
    }

    /// Whether the phone's own view is drawn (its bench, or the bank).
    pub fn phone(self) -> bool {
        matches!(self, Shows::Pad | Shows::Bank)
    }
}

#[cfg(test)]
mod tests {
    use super::Shows;
    use toy_kit::together::{Ask, Line, Role, Together};

    /// Runs a line through `asks`, the shown part following its role after each.
    fn run(asks: &[Ask]) -> Vec<Shows> {
        let t = Together::room("dragonboats", 16);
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
    fn a_phone_that_leaves_stands_on_the_bank() {
        let seen = run(&[
            Ask::Join("BCDF".into()),
            Ask::Opened,
            got(r#"{"you":2,"here":[0,1,2],"screen":0}"#),
            Ask::Leave,
        ]);
        assert_eq!(seen[2], Shows::Pad);
        assert_eq!(*seen.last().unwrap(), Shows::Bank);
    }

    #[test]
    fn a_phone_refused_by_a_full_room_stands_on_the_bank() {
        let seen = run(&[
            Ask::Join("BCDF".into()),
            Ask::Opened,
            got(r#"{"full":true}"#),
        ]);
        assert_eq!(seen[0], Shows::Pad);
        assert_eq!(*seen.last().unwrap(), Shows::Bank);
    }

    #[test]
    fn a_phone_whose_line_drops_stays_a_pad() {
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
        assert_eq!(Shows::Bank.after(Role::Pad), Shows::Pad);
    }
}
