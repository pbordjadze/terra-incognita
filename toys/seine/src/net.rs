//! What the phones say to each other, each a small JSON text (`toy_kit::together`):
//!
//! - `{"k":"s","g":{..}}`: the keeper's haul (game.rs) with its clock, who holds the ropes and the last
//!   pulls' marks, four times a second and at once when a beat is counted or someone comes or goes;
//! - `{"k":"p","n":3,"b":17,"q":2,"t":81.5}`: a pull, as it happens: the net's number, the beat it was for,
//!   what it was worth (2 on the song, 1 near, 0 slack, 3 nothing to haul) and when, judged on the puller's
//!   own phone by the shared clock, so the line's lag costs no one a beat; the keeper puts its mark in the
//!   haul at that time, so every phone shows it in the same frames;
//! - `{"k":"r","t":true,"e":false}`: a switch turned on a follower's phone (the room's rules are the
//!   keeper's, sent back in its haul).
//! - `{"k":"a","s":1,"t":12.5}` and `{"k":"e","s":1,"t":12.5,"c":80.2}`: a follower asks the time by its own
//!   clock, and the keeper answers with its shared clock; half the way there and back says how far behind
//!   the keeper's words arrive, so a follower's shared clock is the keeper's whatever the line's lag.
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
    Pull { n: u32, b: i32, q: u8, t: f64 },
    #[serde(rename = "r")]
    Rules { t: bool, e: bool },
    #[serde(rename = "a")]
    Ask { s: u8, t: f64 },
    #[serde(rename = "e")]
    Echo { s: u8, t: f64, c: f64 },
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
            Msg::Pull { n, b, q, t } => ((0..=2000).contains(&b) && q <= 3 && t.is_finite())
                .then_some(Msg::Pull { n, b, q, t }),
            m @ Msg::Rules { .. } => Some(m),
            Msg::Ask { s, t } => (t.is_finite() && s < 8).then_some(Msg::Ask { s, t }),
            Msg::Echo { s, t, c } => {
                (t.is_finite() && c.is_finite() && s < 8).then_some(Msg::Echo { s, t, c })
            }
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
            r#"{"k":"p","n":1,"b":-5,"q":1,"t":1.0}"#,
            r#"{"k":"p","n":1,"b":5,"q":9,"t":1.0}"#,
            r#"{"k":"p","n":1,"b":5}"#,
            r#"{"k":"s","g":{"n":1}}"#,
            r#"{"k":"zz"}"#,
        ] {
            assert!(Msg::read(t).is_none(), "{t}");
        }
        assert!(Msg::read(r#"{"k":"p","n":1,"b":5,"q":2,"t":1.5}"#).is_some());
        let mut g = Game::opening();
        g.p[0] = 7.0;
        assert!(Msg::read(&Msg::State { g }.text()).is_none());
    }

    #[test]
    fn a_state_goes_and_comes_back() {
        let mut g = Game::opening();
        g.at = 86_400.123_456_789;
        for k in 0..crate::game::MARKS {
            g.mark((k % 4) as u8, 2, 86_400.0 + k as f64 * 0.111_111_1);
        }
        g.q = Some(crate::game::Due {
            k: 99,
            gain: [0.123_456_7; 2],
            slack: [0.765_432_1; 2],
        });
        let s = Msg::State { g: g.clone() }.text();
        assert!(s.len() < toy_kit::together::MOST_TEXT, "{}", s.len());
        assert_eq!(Msg::read(&s), Some(Msg::State { g }));
    }
}
