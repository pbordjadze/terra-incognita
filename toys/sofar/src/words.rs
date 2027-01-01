//! The toy's words: its sheet's rules, its switches, its style and its museum (every link fetched first;
//! SOURCES.md quotes what each label rests on).

use toy_kit::info::{self, Exhibit};

/// The rules the sheet can switch off: the two halves of the channel, and the ships' noise.
pub const RULES: [&str; 3] = [
    "Cold slows sound",
    "Pressure speeds sound",
    "Ships drown the calls",
];

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Two fin whales, far apart off Bermuda. How do they find each other?",
        "By the delay. An answer's delay is its distance, drawn as a ring. Call from two places, and the rings cross where the other whale was.",
        "Tap to call. Hold to swim, drag to turn. The rules are above: what if the deep weren't cold?",
    ])
}

pub const DEMO: &str = "Fin whales off Bermuda. Tap to call, hold to swim.";

pub fn style() -> info::Style {
    info::Style {
        name: "The Photography of Sound Waves",
        maker: "R. W. Wood",
        place: "Madison, Wisconsin",
        year: 1900,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Photography of Sound Waves",
            "R. W. Wood, University of Wisconsin, 1900",
            "A spark cracks, and a second spark lights it a moment later through a big lens and a knife edge. The crack's wave shows as a ring of light and shade.",
        ).at(-89.40, 43.07)
        .see(
            "Read his article",
            "https://en.wikisource.org/wiki/Popular_Science_Monthly/Volume_57/August_1900/The_Photography_of_Sound_Waves",
        ),
        Exhibit::sound(
            "The siren",
            "Charles Cagniard de la Tour, 1819",
            "A disc of holes turning over a jet of air. The faster it turns, the higher it sings. Let it run down and the note falls, like a whale's call.",
        ).at(2.35, 48.86)
        .see("Read about the siren", "https://en.wikipedia.org/wiki/Siren_(alarm)"),
        Exhibit::real(
            "The SOFAR channel",
            "Maurice Ewing and J. Lamar Worzel, 1944",
            "A hydrophone hung deep from the Saluda heard small charges set off up to 900 miles away. Each ended so sharply no one could miss it.",
        ).at(-70.67, 41.52)
        .see(
            "Read the history",
            "https://dosits.org/science/movement/sofar-channel/history-of-the-sofar-channel/",
        ),
        Exhibit::place(
            "Bermuda",
            "the North Atlantic",
            "In autumn, hydrophones hear fin whales heading south past Bermuda, from Labrador and Newfoundland toward the West Indies.",
        )
        .see(
            "Read NOAA's page on fin whales",
            "https://www.fisheries.noaa.gov/species/fin-whale",
        ),
    ]
}
