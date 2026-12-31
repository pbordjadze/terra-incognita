//! What Terra says on its own: the demo on the Earth, once, on a first launch (each toy's own take its place
//! while it is open), and the taglines, one at a time at the top of the Earth whenever it is left alone.

use toy_kit::info::{Demo, Stroke};

/// A fingertip touches the light at `at`, and its card comes up.
pub fn earth_demo(at: [f64; 2]) -> Demo {
    Demo::new(
        "Each light is a toy. Which one first?",
        vec![Stroke::tap(0.6, at)],
    )
}

/// The taglines (the owner, Dec 3 2026: "maybe they rotate"; "A simulation" is the one the store and the web
/// page keep). Each fits the frame's one quiet line at the top (`Toy::title`).
pub const TAGLINES: &[&str] = &[
    "A simulation",
    "A yes and app",
    "An atlas that sings",
    "Here be dragons",
    "Everything here happens somewhere",
    "Real places, drawn the old way",
    "Touch anything and it answers",
    "Alive like old machines",
    "A toy box the shape of the Earth",
    "Not a game, not homework",
    "The Earth, with the sound on",
    "Go outside after",
    "You know you wanna be her",
];

/// Left alone this long (seconds) after a touch, the Earth shows a tagline (it starts turning at 4 s).
pub const TAGLINE_AFTER: f64 = 6.0;

/// Which tagline is up: each launch starts somewhere new, and each time the Earth is left alone again the
/// next one comes up.
#[derive(Default)]
pub struct Taglines {
    next: Option<usize>,
    up: Option<usize>,
    /// How many times a line has come up since launch.
    pub shown: u32,
}

impl Taglines {
    /// Each frame on the Earth: whether it is left alone now, and the wall clock (seconds; the first call
    /// picks the launch's first line from it, after the web shell has set its clock).
    pub fn step(&mut self, alone: bool, clock: f64) {
        let next = *self
            .next
            .get_or_insert((clock.max(0.0) as u64 % TAGLINES.len() as u64) as usize);
        match (alone, self.up) {
            (true, None) => {
                self.up = Some(next);
                self.shown += 1;
                self.next = Some((next + 1) % TAGLINES.len());
            }
            (false, Some(_)) => self.up = None,
            _ => {}
        }
    }

    /// The line up now, if any.
    pub fn now(&self) -> Option<&'static str> {
        self.up.map(|i| TAGLINES[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_time_alone_brings_the_next_line_and_a_touch_takes_it_down() {
        let mut t = Taglines::default();
        t.step(true, 1.0);
        assert_eq!(t.now(), Some(TAGLINES[1]));
        t.step(true, 99.0);
        assert_eq!(
            t.now(),
            Some(TAGLINES[1]),
            "a line stays while the Earth is left alone"
        );
        t.step(false, 99.0);
        assert_eq!(t.now(), None);
        t.step(true, 99.0);
        assert_eq!(t.now(), Some(TAGLINES[2]));
        let mut seen = std::collections::HashSet::new();
        for _ in 0..TAGLINES.len() {
            t.step(false, 0.0);
            t.step(true, 0.0);
            seen.insert(t.now().unwrap());
        }
        assert_eq!(seen.len(), TAGLINES.len(), "every line comes round");
    }

    #[test]
    fn every_line_fits_the_one_quiet_line_and_none_repeats() {
        let lines: std::collections::HashSet<_> = TAGLINES.iter().collect();
        assert_eq!(lines.len(), TAGLINES.len());
        for l in TAGLINES {
            // the frames shrink a long line a little, then wrap it to two (never cut short): `walk_sizes.py`'s
            // tagline check sets each at every size; this cap keeps one well inside two lines on the narrowest
            assert!(
                l.chars().count() <= 34,
                "{l} is too long for the title's one line"
            );
            assert!(!l.ends_with('.'), "{l}: the lines carry no full stop");
        }
        assert!(TAGLINES.contains(&"A yes and app") && TAGLINES.contains(&"A simulation"));
    }
}
