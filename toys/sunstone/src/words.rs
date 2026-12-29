//! The toy's words: the rules page and the museum's labels (SOURCES.md holds what each rests on).

use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Turn to match the stone's two dots. Or drag.";

pub fn rules() -> info::Rules {
    info::Rules::new(
        &[
            "Under cloud, Norse ships may have found the sun with Iceland spar: its two dots match only along the sun's line. The rules are above.",
            "Turn the phone, or drag, till they match; the ship turns west. The swell drifts it, so match again. Land by the cairn; pass it on.",
        ],
        "",
    )
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Diagonal-Symphonie",
            "Viking Eggeling and Erna Niemeyer, Berlin, 1924",
            "Paper cut-outs and tin foil on black sheets, photographed a frame at a time. Its figures grow and go a piece at a time.",
        )
        .see("Read about it on Wikipedia", "https://en.wikipedia.org/wiki/Symphonie_Diagonale"),
        Exhibit::sound(
            "The Elektrophon",
            "Jörg Mager, Berlin, 1921",
            "Two valve oscillators beating together. A handle turned over a semicircular plate glides the tone.",
        )
        .see(
            "Read about it",
            "https://120years.net/the-electrophon-spharaphon-partiturophon-and-the-kaleidophon1921-1930",
        ),
        Exhibit::real(
            "Navigating by the sky's polarisation",
            "Száz and Horváth, Royal Society Open Science, 2018",
            "A thousand simulated crossings, Norway to Greenland. Navigators who found the sun every three hours or less nearly all arrived.",
        )
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC5936938/"),
        Exhibit::place(
            "Norway to Greenland",
            "The sailing directions in Landnámabók, Hauksbók",
            "Keep north of Shetland, south of the Faroes with their mountains half up, and so far south of Iceland you see only its birds.",
        )
        .see(
            "Read the directions",
            "https://www.viking.no/the-viking-travels/the-vikings-at-sea/how-to-sail-from-norway-to-greenland/",
        ),
    ]
}
