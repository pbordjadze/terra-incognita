//! What the toy says (in the narrator's voice; SOURCES.md holds every fact), and what it keeps.

use crate::round::{Game, Mark, PLAYERS};
use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Mayflies on the Test. Flick back, then forward. Or flick a finger.";

pub const RULES_TEXT: [&str; 4] = [
    "The mayfly hatch on the River Test at Stockbridge. Trout rise to what the current brings.",
    "Flick back, wait for the line to straighten, flick forward: harder casts farther. Land the fly just above a rise.",
    "Why does a trout refuse a fly? Drag: faster water pulls the line and the fly skates. A line landing on a trout scares it.",
    "When it takes, wait a breath, then flick to strike. The rules are above. Pass the phone on: each trout is kept.",
];

pub fn style() -> info::Style {
    info::Style {
        name: "paint on lit glass, as in The Old Man and the Sea",
        maker: "Aleksandr Petrov",
        place: "Pascal Blais Studio, Montreal",
        year: 1999,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Old Man and the Sea",
            "Aleksandr Petrov, Montreal, 1999",
            "Slow-drying oil on sheets of glass, moved with his fingertips between frames: more than 29,000 of them.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/The_Old_Man_and_the_Sea_(1999_film)"),
        Exhibit::sound(
            "The musical glasses",
            "Gluck, in London, 1746",
            "Twenty-six goblets filled with spring water. A moistened finger round the rim makes each one sing.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Glass_harp"),
        Exhibit::real(
            "Drag",
            "G. E. M. Skues, Minor Tactics of the Chalk Stream",
            "\"Of all trials of the chalk-stream angler, perhaps drag is the worst.\" Trout let a dragging fly sail past.",
        )
        .see("Read Skues", "https://www.gutenberg.org/ebooks/76776"),
        Exhibit::place(
            "The River Test, Stockbridge",
            "Hampshire; the mayfly from mid-May",
            "A chalk stream, gin clear. The Houghton Club has fished it from Stockbridge since 1822.",
        )
        .see("Read about the Test", "https://en.wikipedia.org/wiki/River_Test"),
    ]
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    marks: Vec<Mark>,
    next: usize,
}

/// The anglers' trout, as a string.
pub fn save(g: &Game) -> String {
    serde_json::to_string(&Kept {
        marks: g.marks.iter().flatten().copied().collect(),
        next: g.next,
    })
    .unwrap_or_default()
}

/// Puts back what `save` kept; anything that isn't a trout or a blank is left out.
pub fn restore(g: &mut Game, saved: &str) {
    let Ok(k) = serde_json::from_str::<Kept>(saved) else {
        return;
    };
    g.clear_marks();
    g.next = k.next % PLAYERS;
    for m in k.marks.into_iter().take(PLAYERS) {
        let fine = m
            .size
            .is_none_or(|s| s.is_finite() && (0.1..=1.0).contains(&s));
        if m.player < PLAYERS && fine {
            g.marks[m.player] = Some(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trout_kept_come_back_and_garbage_is_left_out() {
        let mut g = Game::new(1);
        g.marks[2] = Some(Mark {
            player: 2,
            size: Some(0.41),
        });
        g.marks[0] = Some(Mark {
            player: 0,
            size: None,
        });
        g.next = 3;
        let kept = save(&g);
        let mut h = Game::new(2);
        restore(&mut h, &kept);
        assert_eq!(h.marks, g.marks);
        assert_eq!(h.next, 3);
        for junk in [
            "",
            "{",
            "null",
            r#"{"marks":[{"player":9,"size":0.3},{"player":1,"size":1e309}],"next":99}"#,
        ] {
            restore(&mut h, junk);
        }
        assert!(h.next < PLAYERS);
        assert!(h.marks.iter().flatten().all(|m| m.player < PLAYERS));
    }
}
