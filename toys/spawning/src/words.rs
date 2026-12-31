//! The toy's words: its demo's line, its rules, its switches' names, the style's credit and the museum card
//! (every fact in them is in SOURCES.md), and the dawn's count of the night's larvae.

use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Corals spawning at Heron Island. Hold, then let go.";

pub const RULES: [&str; 3] = [
    "Heron Island's corals, a few nights after the November full moon. The rules are above.",
    "Why all in the same hour? An egg needs another colony's sperm, and the fish can't eat it all.",
    "Hold until your colony's bundles show. Let go when the reef does. Drag along the surface to push the floating eggs together.",
];

/// The rules as switches: the reef spawns together; it waits for the dark; an egg needs another colony's
/// sperm; the fish fill up.
pub const SWITCHES: [&str; 4] = [
    "Spawn together",
    "Wait for the dark",
    "Need another colony",
    "Fish fill up",
];

pub const STYLE: info::Style = info::Style {
    name: "the light paintings at the Avalon Ballroom",
    maker: "Bill Ham",
    place: "San Francisco",
    year: 1966,
};

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Light paintings",
            "Bill Ham, the Avalon Ballroom, San Francisco, 1966",
            "Coloured liquids on an overhead projector, moved by his own hands while the band played.",
        ).at(-122.42, 37.77)
        .see("Read about Bill Ham", "https://billhamlights.com/?p=81"),
        Exhibit::sound(
            "Light Sound Dimension",
            "Bill Ham, Fred Marshall and Jerry Granelli, San Francisco, 1967",
            "His light and their experimental jazz, a bass and drums, in one show.",
        ).at(-122.42, 37.77)
        .see("Read about Fred Marshall", "https://encyclopediaofarkansas.net/entries/fred-calvin-marshall-3759"),
        Exhibit::real(
            "Mass coral spawning",
            "The Great Barrier Reef, first described in 1984",
            "Colonies release bundles of eggs and sperm after dark. The bundles float up and open, and eggs meet another colony's sperm.",
        ).here()
        .see("Read the explainer", "https://theconversation.com/explainer-mass-coral-spawning-a-wonder-of-the-natural-world-87253"),
        Exhibit::real(
            "Waiting for moonrise",
            "Lin, Takahashi, Mulla and Nozawa, PNAS, 2021",
            "After the full moon the moon rises about 48 minutes later each night. The corals they studied spawned in the dark before it.",
        ).at(121.61, 25.04)
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC8403928"),
        Exhibit::place(
            "Heron Island, Queensland",
            "Five to seven nights after the November full moon",
            "The research station on the island watches for it each year, after dark.",
        )
        .see(
            "Read about the spawning at Heron Island",
            "https://news.uq.edu.au/2014-03-03-colourful-coral-spawning-event-captured-film",
        ),
    ]
}

/// The dawn's line: the night's larvae from the reader's colony (and, with friends, from theirs), and the
/// best night so far.
pub fn dawn(mine: Option<u32>, friends: Option<(u32, usize)>, reef: u32, best: u32) -> String {
    match (mine, friends) {
        (Some(n), Some((f, k))) => {
            let whose = if k > 1 {
                "your friends'"
            } else {
                "your friend's"
            };
            format!(
                "{} larvae by dawn: {n} from your colony, {f} from {whose}.",
                n + f
            )
        }
        (Some(n), None) if n >= best && n > 0 => {
            format!("{n} larvae from your colony tonight, your best.")
        }
        (Some(n), None) => format!("{n} larvae from your colony tonight. Your best is {best}."),
        (None, _) => format!("The reef made {reef} larvae tonight. Yours kept its bundles."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dawn_names_each_part() {
        assert_eq!(
            dawn(Some(120), Some((80, 1)), 900, 0),
            "200 larvae by dawn: 120 from your colony, 80 from your friend's."
        );
        assert!(dawn(Some(5), Some((6, 2)), 0, 0).contains("your friends'"));
        assert!(dawn(None, Some((6, 1)), 40, 0).starts_with("The reef made 40"));
    }
}
