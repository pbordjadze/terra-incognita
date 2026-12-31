//! Every word the toy says: its demo's line, its rules, its style's credit and its museum card.

use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Face the wolves: drag to turn your horns, tap to charge.";

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Muskoxen on Dovrefjell, in winter. No wolves hunt this herd; in Arctic Canada, where they do, the adults ring the calves, horns out.",
        "Yours wears a knitted collar. Drag to turn its horns; tap a wolf to charge.",
        "The rules are above. What happens to the calves if the ring stays open?",
    ])
}

pub fn style() -> info::Style {
    info::Style {
        name: "En dukkedrøm",
        maker: "Ivo Caprino",
        place: "Norway",
        year: 1950,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "En dukkedrøm (A Doll's Dream)",
            "Ivo Caprino, Norway, 1950",
            "Norway's first 35 mm colour film. His first puppets moved in front of the running camera, on strings from a keyboard played like an accordion.",
        ).at(10.75, 59.91)
        .see("Read about Caprino", "https://snl.no/Ivo_Caprino"),
        Exhibit::sound(
            "The Hardanger fiddle",
            "Hardanger, Norway, the oldest known from 1651",
            "Four strings are bowed; the strings under them ring in sympathy. Here it plays the herd, and an accordion a friend.",
        ).at(6.15, 60.37)
        .see("Read about it", "https://en.wikipedia.org/wiki/Hardanger_fiddle"),
        Exhibit::real(
            "Muskox: circle defense",
            "U.S. National Park Service, Gates of the Arctic",
            "Against a pack they form a tight circle facing out, calves inside. Now and then one charges, and quickly rejoins the others.",
        ).at(-153.30, 67.78)
        .see(
            "Read the page",
            "https://www.nps.gov/gaar/learn/nature/muskox-circle-defense.htm",
        ),
        Exhibit::place(
            "Dovrefjell, Norway",
            "Oppdal, Dovre and Lesja",
            "Over 200 muskoxen, from animals set out in 1947 to 1953. Keep your distance, and back away calmly.",
        )
        .see(
            "Read the Norwegian Environment Agency",
            "https://www.miljodirektoratet.no/ansvarsomrader/arter-naturtyper/fremmede-arter/moskus/",
        ),
    ]
}
