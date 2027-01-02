//! What the toy says: its rules, its switches, its museum card, the share sheet's words and the line it
//! sets at the top when a friend's cairn has come.

use toy_kit::info::{self, Exhibit};

/// The switches, in order: friction, the snow, the wind, the lichen.
pub const SWITCHES: [&str; 4] = [
    "Friction holds the stones",
    "Snow lies in its season",
    "The wind blows",
    "Lichen grows with the years",
];
pub const FRICTION: usize = 0;
pub const SNOW: usize = 1;
pub const WIND: usize = 2;
pub const LICHEN: usize = 3;

pub const DEMO: &str = "A cairn on Cairn Gorm. Drag a stone onto it and let go.";

pub const SHARE: &str = "A stone on your cairn, on Cairn Gorm";

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Walkers on Cairn Gorm, in the Highlands, each add a stone to the summit's cairn.",
        "What keeps a stone up? Only its weight, over what it rests on, and friction. Lay it badly and it rolls off.",
        "The rules are above.",
        "Drag a stone onto the cairn and let go. Then touch the arrow to pass the cairn on: your friend finds it as the days since have left it.",
    ])
}

pub fn style() -> info::Style {
    info::Style {
        name: "the calotype",
        maker: "Hill & Adamson",
        place: "Edinburgh",
        year: 1843,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Calotypes",
            "D. O. Hill and Robert Adamson, Rock House, Edinburgh, 1843–47",
            "Paper negatives, touched up in pencil and ink, printed in the sun on salted paper: rich browns, toward red or purple.",
        )
        .at(-3.18, 55.95)
        .see(
            "Read how they were made",
            "https://www.gla.ac.uk/myglasgow/library/files/special/ha/text/calotype.html",
        ),
        Exhibit::sound(
            "The Aeolian harp",
            "A household instrument of the Romantic years",
            "Strings tuned alike in a box in an opened window. The wind sounds only their overtones, higher as it blows harder.",
        )
        .here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Aeolian_harp"),
        Exhibit::real(
            "Cuiridh mi clach 'ad chàrn",
            "Alexander Nicolson, A Collection of Gaelic Proverbs, Edinburgh, 1881",
            "\"I'll add a stone to your cairn\": said of cairns raised in respect. Every passer-by owed the cairn a stone.",
        )
        .at(-3.19, 55.95)
        .see(
            "Read the book",
            "https://archive.org/details/collectionofgael04maci",
        ),
        Exhibit::place(
            "Cairn Gorm, the Cairngorms, Scotland",
            "1,245 m, its cairn beside a weather station",
            "Looking north-west past the station, down over the corries to Loch Morlich. Walk up from the ski area, not the funicular.",
        )
        .here()
        .see("Read about the hill", "https://en.wikipedia.org/wiki/Cairn_Gorm"),
    ]
}

/// The line at the top once a friend's cairn has come: how long ago its last stone was laid.
pub fn left_for_you(days: f64) -> String {
    let d = days.max(0.0);
    let when = if d < 1.0 {
        "today".to_string()
    } else if d < 2.0 {
        "yesterday".to_string()
    } else if d < 14.0 {
        format!("{} days ago", d.floor())
    } else if d < 60.0 {
        format!("{} weeks ago", (d / 7.0).floor())
    } else if d < 730.0 {
        format!("{} months ago", (d / 30.44).floor())
    } else {
        format!("{} years ago", (d / 365.25).floor())
    };
    format!("A stone left for you {when}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_keep_to_their_lengths() {
        assert!(DEMO.chars().count() <= 72);
        assert!(SHARE.chars().count() < 60);
        let r = rules().text();
        assert!(
            r.split_whitespace().count() <= 85,
            "{}",
            r.split_whitespace().count()
        );
        for e in museum() {
            assert!(!format!("{e:?}").contains('!'));
        }
        assert_eq!(left_for_you(3.4), "A stone left for you 3 days ago");
    }
}
