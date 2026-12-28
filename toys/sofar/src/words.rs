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
        "Two fin whales, far apart in the deep Atlantic off Bermuda. How do they find each other?",
        "By the wait. Sound crosses the deep sea at about 1.5 km a second, held in a channel about a kilometre down. An answer's wait draws a ring of its distance; where rings cross, the other whale is.",
        "Tap to call. Hold to swim, and drag to turn. Play together and a friend is the other whale. The rules are above.",
    ])
}

pub const DEMO: &str = "Fin whales off Bermuda. Tap to call, hold to swim.";

pub fn style() -> info::Style {
    info::Style {
        name: "L'Idée",
        maker: "Berthold Bartosch",
        place: "Paris",
        year: 1932,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "L'Idée",
            "Berthold Bartosch, Paris, 1932",
            "Cut-out card and drawings on up to four plates of glass, lit from beneath and blurred with soap. Two years' work, in a room over a theatre.",
        )
        .see("Read about the film", "https://en.wikipedia.org/wiki/The_Idea_(1932_film)"),
        Exhibit::sound(
            "The ondes Martenot",
            "Maurice Martenot, 1928; Arthur Honegger's score for L'Idée, 1934",
            "A ring slid along a wire, and a speaker strung for all twelve semitones of an octave. One of the first electronic instruments in film.",
        )
        .see("Read about the instrument", "https://en.wikipedia.org/wiki/Ondes_Martenot"),
        Exhibit::real(
            "The SOFAR channel",
            "Maurice Ewing and J. Lamar Worzel, 1944",
            "A hydrophone hung deep from the Saluda heard small charges set off up to 900 miles away. Each ended so sharply no one could miss it.",
        )
        .see(
            "Read the history",
            "https://dosits.org/science/movement/sofar-channel/history-of-the-sofar-channel/",
        ),
        Exhibit::place(
            "Bermuda",
            "the North Atlantic",
            "Humpbacks pass in March and April, on their way north. Keep 100 metres from any whale, and never chase one.",
        )
        .see(
            "Read Bermuda's whale-watching advice",
            "https://www.gov.bm/news/whale-watching-advisory",
        ),
    ]
}
