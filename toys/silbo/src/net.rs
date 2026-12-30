//! What the phones say to each other, each a small JSON text (`toy_kit::together`):
//!
//! - `{"k":"s","g":{..}}`: the keeper's game (game.rs), three times a second and at each change;
//! - `{"k":"p","n":7,"i":40,"v":[512,530,-1,..]}`: the whistler's line as it is whistled, a fifth of a
//!   second at a time: turn `n`, from sample `i` (25 a second), heights 0..1000 or -1 for silence;
//! - `{"k":"b","n":7}` the whistler began; `{"k":"d","n":7,"len":1.9}` it ended (repeated until the keeper's
//!   game shows it);
//! - `{"k":"g","n":7,"c":2}`: a guess, card 0..2 (repeated until the keeper's game shows it).
//!
//! Everything read is checked: a text that isn't one of these, or has a number out of its range, is dropped.

use crate::game::Game;
use crate::words::{MAX, SILENT};
use serde::{Deserialize, Serialize};

/// The line's samples a second on the wire (every other of the track's).
pub const WIRE_RATE: usize = 25;
/// The most samples in one message.
pub const MOST_POINTS: usize = 16;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "s")]
    State { g: Game },
    #[serde(rename = "p")]
    Points { n: u32, i: u16, v: Vec<i16> },
    #[serde(rename = "b")]
    Begin { n: u32 },
    #[serde(rename = "d")]
    Done { n: u32, len: f64 },
    #[serde(rename = "g")]
    Guess { n: u32, c: u8 },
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
            Msg::Points { n, i, v } => {
                let ok = v.len() <= MOST_POINTS
                    && (i as usize) + v.len() <= MAX / 2
                    && v.iter().all(|x| *x == -1 || (0..=1000).contains(x));
                ok.then_some(Msg::Points { n, i, v })
            }
            Msg::Done { n, len } => (len.is_finite()
                && (0.0..=crate::game::LONGEST).contains(&len))
            .then_some(Msg::Done { n, len }),
            Msg::Guess { n, c } => (c < 3).then_some(Msg::Guess { n, c }),
            m @ Msg::Begin { .. } => Some(m),
        }
    }
}

/// A track's samples `from..to` (track rate) as the wire's, starting at wire sample `from / 2`.
pub fn points(track: &[f32], from: usize, to: usize) -> Vec<i16> {
    (from..to.min(track.len()))
        .step_by(2)
        .map(|k| {
            let v = track[k];
            if v < 0.0 {
                -1
            } else {
                (v.clamp(0.0, 1.0) * 1000.0).round() as i16
            }
        })
        .collect()
}

/// Wire samples into a track (each fills two of the track's), from wire sample `i`.
pub fn put(track: &mut [f32], i: usize, v: &[i16]) -> usize {
    let mut top = 0;
    for (k, x) in v.iter().enumerate() {
        let at = (i + k) * 2;
        let h = if *x < 0 {
            SILENT
        } else {
            f32::from(*x) / 1000.0
        };
        for j in at..(at + 2).min(track.len()) {
            track[j] = h;
            top = j + 1;
        }
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_is_dropped() {
        for t in [
            "",
            "{",
            r#"{"k":"p","n":1,"i":9999,"v":[1]}"#,
            r#"{"k":"p","n":1,"i":0,"v":[5000]}"#,
            r#"{"k":"g","n":1,"c":9}"#,
            r#"{"k":"d","n":1,"len":1e300}"#,
            r#"{"k":"zz"}"#,
        ] {
            assert!(Msg::read(t).is_none(), "{t}");
        }
        assert!(Msg::read(r#"{"k":"g","n":1,"c":2}"#).is_some());
    }

    #[test]
    fn a_line_goes_over_the_wire_and_back() {
        let line = crate::words::line("cabra", crate::words::Rules::default());
        let mut back = vec![SILENT; MAX];
        let mut i = 0;
        while i < line.len() {
            let to = (i + MOST_POINTS * 2).min(line.len());
            let v = points(&line, i, to);
            let m = Msg::Points {
                n: 3,
                i: (i / 2) as u16,
                v,
            };
            let Some(Msg::Points { i: wi, v, .. }) = Msg::read(&m.text()) else {
                panic!("refused its own")
            };
            put(&mut back, wi as usize, &v);
            i = to;
        }
        for k in (0..line.len()).step_by(2) {
            assert!((line[k] - back[k]).abs() < 0.002 || (line[k] < 0.0 && back[k] < 0.0));
        }
        let s = Msg::State { g: Game::new(1) }.text();
        assert!(matches!(Msg::read(&s), Some(Msg::State { .. })));
    }
}
