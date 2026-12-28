//! Every word the toy shows: the demo's line, the rules, the style's credit and the museum's labels.

use toy_kit::info::{Exhibit, Style};

pub const DEMO: &str = "Bali's rice terraces. Drag down the leaves to plant together.";

pub const RULES: [&str; 4] = [
    "The terraces of Jatiluwih, in Bali, drink from one canal, and the fields upstream drink first.",
    "Who keeps the pests down? Neighbours who plant together: after their harvest, the pests have no rice to go to.",
    "Plant everyone at once, though, and the water runs out before the bottom. The rules are above.",
    "Tap a leaf to plant it. Drag down several to plant them together.",
];

pub const STYLE: Style = Style {
    name: "prasi",
    maker: "a lontar book's maker",
    place: "Gianyar, Bali",
    year: 1958,
};

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Prasi",
            "A lontar book from Gianyar, Bali, before 1958",
            "Pictures cut into boiled palm leaf with a small knife, rubbed with burnt candlenut, then wiped so only the cuts stay black.",
        )
        .see(
            "See the book at the Penn Museum",
            "https://collections.penn.museum/collections/object/78593",
        ),
        Exhibit::sound(
            "Genggong and kulkul",
            "Bali",
            "A jaw harp cut from palm-leaf stem, its notes the harmonics of one tone, and a hollow wooden drum that calls people together.",
        )
        .see(
            "Read about the genggong",
            "https://en.wikipedia.org/wiki/Genggong",
        ),
        Exhibit::real(
            "Niche construction on Bali",
            "J. Stephen Lansing and Karyn M. Fox, 2011, after Lansing and Kremer, 1993",
            "A model of 172 subaks on two rivers. Planting together starves the pests, until the water runs short.",
        )
        .see(
            "Read the paper",
            "https://pmc.ncbi.nlm.nih.gov/articles/PMC3048997",
        ),
        Exhibit::place(
            "Jatiluwih, Tabanan, Bali",
            "On the slopes of Batukaru, a World Heritage site since 2012",
            "Walk the paths between the terraces in the wet season and listen for the water and the frogs.",
        )
        .see(
            "Read about the subak",
            "https://en.wikipedia.org/wiki/Subak_(irrigation)",
        ),
    ]
}
