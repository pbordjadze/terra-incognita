//! The toy's words (the narrator's voice), its style's credit and its museum card. Every fact is in
//! SOURCES.md.

use toy_kit::info;

pub const DEMO: &str = "Birds wake with the dawn. Tap the land to set yours.";

pub const RULES_TEXT: [&str; 3] = [
    "Birds sing as first light reaches them, so a band of song runs west round the Earth with the dawn.",
    "Who starts it? The birds with the biggest eyes, who see in the least light.",
    // (only a build with the world open says others share the Earth)
    if toy_kit::together::WORLD {
        "Tap the land to set your bird; it sings when the dawn reaches it. Everyone with this open shares one Earth. Drag to turn it. The rules are above."
    } else {
        "Tap the land to set your bird; it sings when the dawn reaches it. Drag to turn it. The rules are above."
    },
];

pub fn style() -> info::Style {
    info::Style {
        name: "Kinemacolor",
        maker: "George Albert Smith",
        place: "Southwick, Sussex",
        year: 1906,
    }
}

pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Kinemacolor",
            "George Albert Smith, 1906, shown by Charles Urban from 1908",
            "Black-and-white film, shot and shown through a turning red and green filter. Whatever moves splits into the two colours.",
        )
        .see(
            "See the models in Bradford",
            "https://collection.sciencemuseumgroup.org.uk/objects/co18503/two-models-demonstrating-urban-smith-kinemacolor-system",
        )
        .at(-0.17, 50.83),
        Exhibit::sound(
            "The first recorded birdsong",
            "Ludwig Koch, a white-rumped shama, 1889",
            "A child's phonograph and one bird. Every song here comes to you through that kind of horn.",
        )
        .see(
            "Read about Ludwig Koch",
            "https://en.wikipedia.org/wiki/Ludwig_Koch_(sound_recordist)",
        )
        .at(8.68, 50.11),
        Exhibit::real(
            "Eye size and the dawn chorus",
            "Thomas and others, Proceedings of the Royal Society B, 2002",
            "Songbirds with bigger eyes start singing in less light, so earlier.",
        )
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC1690967")
        .at(-2.59, 51.45),
        Exhibit::place(
            "Selborne, Hampshire",
            "Gilbert White's House and gardens",
            "The village where Gilbert White watched its birds for The Natural History of Selborne. His house and gardens are a museum now.",
        )
        .see("Plan a visit", "https://gilbertwhiteshouse.org.uk/"),
    ]
}
