//! What the phones say to each other when friends play (`toy_kit::together`): each reader's colony as they
//! hold and let go, where they touch the dish and swirl it, the wind they blow on the slick, and from the
//! keeper (the lowest seat) the night itself (which night, its seed and its clock) and, at dawn, the
//! night's larvae. Everything heard is checked before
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
    /// let go: how much of its bundles (0..1), and when (the night's seconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub g: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t: Option<f32>,
    /// how long a word takes: a follower's question (its own clock's seconds), and the keeper's answer
    /// (the asker's seat and its seconds, sent back at once)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub e: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<[f32; 2]>,
    /// a hand's wind on the slick (fractions of the width a second)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<f32>,
    /// a touch on the dish: where (fractions of the screen across and down)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<[f32; 2]>,
    /// a drag's swirl: where (fractions) and how hard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s: Option<[f32; 3]>,
    /// the keeper's larvae tonight, a count a colony, and the round they are of
    #[serde(skip_serializing_if = "Option::is_none")]
    pub l: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<u32>,
    /// a word of the keeper's dish (`share.rs`): its round, its step, which word, how many of drops; the
    /// drops (cells and dye, hundredths; their wobble, thousandths) and in the last word the fish
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<[u32; 4]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub o: Option<Vec<[i32; 8]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub f: Option<Vec<[i32; 7]>>,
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
        w.fine().then_some(w)
    }

    /// Whether every number it holds is finite and in range, and every list its length.
    fn fine(&self) -> bool {
        self.moves_fine() && self.keepers_fine()
    }

    /// A reader's moves: holding, letting go, wind, a touch, a swirl.
    fn moves_fine(&self) -> bool {
        let w = self;
        let unit = |v: Option<f32>| v.is_none_or(|v| v.is_finite() && (0.0..=1.0).contains(&v));
        if !unit(w.h) || !unit(w.g) {
            return false;
        }
        if w.b.is_some_and(|b| !b.is_finite() || b.abs() > 1.0) {
            return false;
        }
        let secs = |v: f32| v.is_finite() && (0.0..=10_000.0).contains(&v);
        if w.t.is_some_and(|t| !secs(t)) || w.e.is_some_and(|e| !secs(e)) {
            return false;
        }
        if w.r
            .is_some_and(|r| !secs(r[1]) || !(0.0..=7.0).contains(&r[0]) || r[0].fract() != 0.0)
        {
            return false;
        }
        let place = |x: f32, y: f32| {
            x.is_finite() && y.is_finite() && (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)
        };
        if w.p.is_some_and(|p| !place(p[0], p[1])) {
            return false;
        }
        if w.s
            .is_some_and(|s| !place(s[0], s[1]) || !s[2].is_finite() || s[2].abs() > 30.0)
        {
            return false;
        }
        true
    }

    /// The keeper's night and its larvae.
    fn keepers_fine(&self) -> bool {
        let w = self;
        if let Some(n) = w.n {
            let whole =
                |v: f64| v.is_finite() && v >= 0.0 && v <= u32::MAX as f64 && v.fract() == 0.0;
            if !whole(n[0]) || !whole(n[1]) || !n[2].is_finite() || !(0.0..=200.0).contains(&n[2]) {
                return false;
            }
        }
        if !self.dish_fine() {
            return false;
        }
        if let Some(l) = &w.l {
            if l.len() != crate::reef::COLONIES || l.iter().any(|v| *v > 10_000_000) {
                return false;
            }
        }
        true
    }

    /// A word of the keeper's dish: its parts in range, its drops and fish where a dish can hold them.
    fn dish_fine(&self) -> bool {
        let w = self;
        if let Some(q) = w.q {
            if q[3] == 0 || q[3] > crate::share::PARTS || q[2] > q[3] {
                return false;
            }
        }
        let within = |v: &[i32], lo: &[i32], hi: &[i32]| {
            v.iter()
                .zip(lo.iter().zip(hi))
                .all(|(v, (l, h))| (*l..=*h).contains(v))
        };
        let (nx, ny) = ((crate::dye::NX * 100) as i32, (crate::dye::NY * 100) as i32);
        if w.o.as_ref().is_some_and(|o| {
            o.len() > crate::share::PER_WORD
                || o.iter()
                    .any(|b| !within(b, &[0; 8], &[nx, ny, 1000, 1000, 250, 250, 250, 6284]))
        }) {
            return false;
        }
        let lo = [-10_000, -10_000, -10_000, -10_000, 0, 0, 0];
        let hi = [20_000, 20_000, 10_000, 10_000, 10_000, 6284, 10_000];
        if w.f.as_ref().is_some_and(|f| {
            f.len() != crate::water::FISH || f.iter().any(|v| !within(v, &lo, &hi))
        }) {
            return false;
        }
        true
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
            r#"{"p": [0.5, 2]}"#,
            r#"{"p": [0.5]}"#,
            r#"{"s": [0.5, 0.5, 1e9]}"#,
            r#"{"s": [-0.1, 0.5, 1]}"#,
            r#"{"t": -1}"#,
            r#"{"e": 1e9}"#,
            r#"{"r": [0.5, 2]}"#,
            r#"{"r": [1, -2]}"#,
            r#"{"q": [0, 5, 9, 8]}"#,
            r#"{"q": [0, 5, 0, 0]}"#,
            r#"{"o": [[1, 2, 3, 4, 5, 6, 7, 99999]]}"#,
            r#"{"o": [[1, 2, 3]]}"#,
            r#"{"f": [[1, 2, 3, 4, 5, 6, 7]]}"#,
        ] {
            assert_eq!(Word::read(junk), None, "{junk}");
        }
        // what isn't ours is ignored, not refused
        assert_eq!(Word::read(r#"{"x": 1}"#), Some(Word::default()));
    }
}
