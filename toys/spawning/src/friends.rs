//! What the phones say to each other when friends play (`toy_kit::together`): each reader's colony as they
//! hold and let go, the wind they blow on the slick, and from the keeper (the lowest seat) the night itself
//! (which night, its seed and its clock) and, at dawn, the night's larvae. Everything heard is checked before
//! it is used: numbers finite and in range, lists their length; anything else is dropped.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Word {
    /// the keeper's night: its round, its seed and seconds since its sunset
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<[f64; 3]>,
    /// holding: how set the sender's colony is (0..1)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<f32>,
    /// let go: how much of its bundles (0..1)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub g: Option<f32>,
    /// a hand's wind on the slick (fractions of the width a second)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<f32>,
    /// the keeper's larvae tonight, a count a colony, and the round they are of
    #[serde(skip_serializing_if = "Option::is_none")]
    pub l: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<u32>,
}

/// The keeper's night, as heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub round: u32,
    pub seed: u32,
    pub t: f32,
}

impl Word {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A word from a friend, or None if it isn't one of ours or holds anything out of range.
    pub fn read(text: &str) -> Option<Word> {
        if text.len() > 1024 {
            return None;
        }
        let w: Word = serde_json::from_str(text).ok()?;
        let unit = |v: Option<f32>| v.is_none_or(|v| v.is_finite() && (0.0..=1.0).contains(&v));
        if !unit(w.h) || !unit(w.g) {
            return None;
        }
        if w.b.is_some_and(|b| !b.is_finite() || b.abs() > 1.0) {
            return None;
        }
        if let Some(n) = w.n {
            let whole =
                |v: f64| v.is_finite() && v >= 0.0 && v <= u32::MAX as f64 && v.fract() == 0.0;
            if !whole(n[0]) || !whole(n[1]) || !n[2].is_finite() || !(0.0..=200.0).contains(&n[2]) {
                return None;
            }
        }
        if let Some(l) = &w.l {
            if l.len() != crate::reef::COLONIES || l.iter().any(|v| *v > 10_000_000) {
                return None;
            }
        }
        Some(w)
    }

    pub fn night(&self) -> Option<Heard> {
        self.n.map(|n| Heard {
            round: n[0] as u32,
            seed: n[1] as u32,
            t: n[2] as f32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_refuses_junk() {
        let w = Word {
            n: Some([3.0, 12345.0, 7.5]),
            g: Some(0.8),
            ..Word::default()
        };
        assert_eq!(Word::read(&w.text()), Some(w.clone()));
        for junk in [
            "",
            "{",
            "null",
            "[1,2]",
            r#"{"g": 2}"#,
            r#"{"h": -0.1}"#,
            r#"{"b": 1e9}"#,
            r#"{"n": [1, 2, 1e9]}"#,
            r#"{"n": [1.5, 2, 3]}"#,
            r#"{"n": [-1, 2, 3]}"#,
            r#"{"l": [1, 2]}"#,
            r#"{"g": "x"}"#,
            r#"{"n": [1, 2]}"#,
        ] {
            assert_eq!(Word::read(junk), None, "{junk}");
        }
        // what isn't ours is ignored, not refused
        assert_eq!(Word::read(r#"{"q": 1}"#), Some(Word::default()));
    }
}
