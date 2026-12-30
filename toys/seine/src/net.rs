//! What the phones say to each other, each a small JSON text (`toy_kit::together`):
//!
//! - `{"k":"s","g":{..}}`: the keeper's haul (game.rs), four times a second and at each change of phase;
//! - `{"k":"p","n":3,"b":17,"q":2}`: a pull, as it happens: the net's number, the beat it was for and
//!   what it was worth (2 on the song, 1 near, 0 slack), judged on the puller's own phone by its own clock
//!   (which follows the keeper's), so the line's lag costs no one a beat;
//! - `{"k":"r","t":true,"e":false}`: a switch turned on a follower's phone (the room's rules are the
//!   keeper's, sent back in its haul).
//!
//! Everything read is checked: a text that isn't one of these, or has a number out of its range, is dropped.

use crate::game::Game;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "s")]
    State { g: Game },
    #[serde(rename = "p")]
    Pull { n: u32, b: i32, q: u8 },
    #[serde(rename = "r")]
    Rules { t: bool, e: bool },
}

impl Msg {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A message from a friend, if it is one and sane.
    pub fn read(text: &str) -> Option<Msg> {
        if text.len() > toy_kit::together::MOST_TEXT {
            return None;
        }
        let m: Msg = serde_json::from_str(text).ok()?;
        match m {
            Msg::State { g } => g.checked().map(|g| Msg::State { g }),
            Msg::Pull { n, b, q } => {
                ((0..=2000).contains(&b) && q <= 2).then_some(Msg::Pull { n, b, q })
            }
            m @ Msg::Rules { .. } => Some(m),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_is_dropped() {
        for t in [
            "",
            "{",
            "null",
            r#"{"k":"p","n":1,"b":-5,"q":1}"#,
            r#"{"k":"p","n":1,"b":5,"q":9}"#,
            r#"{"k":"p","n":1,"b":5}"#,
            r#"{"k":"s","g":{"n":1}}"#,
            r#"{"k":"zz"}"#,
        ] {
            assert!(Msg::read(t).is_none(), "{t}");
        }
        assert!(Msg::read(r#"{"k":"p","n":1,"b":5,"q":2}"#).is_some());
        let mut g = Game::opening();
        g.p[0] = 7.0;
        assert!(Msg::read(&Msg::State { g }.text()).is_none());
    }

    #[test]
    fn a_state_goes_and_comes_back() {
        let g = Game::opening();
        let s = Msg::State { g: g.clone() }.text();
        assert!(s.len() < 400, "{}", s.len());
        assert_eq!(Msg::read(&s), Some(Msg::State { g }));
    }
}
