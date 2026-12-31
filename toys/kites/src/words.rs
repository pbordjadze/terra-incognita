//! The toy's words: its demo line, rules, style credit and museum card.

use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Two of you, a half each. Catch their line and keep yours moving.";

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Uttarayan, January 14, over Ahmedabad's old city: every roof flies kites, on lines coated with glass.",
        "Where two lines catch, they saw at each other. Which one parts? The one held still: line let out or pulled in slides fresh glass through the catch.",
        "The rules are above.",
        "Two of you, a half each: your thumb flies your kite. Sweep it across their line, then keep yours moving. Lift your thumb and your line hangs slack, and goes. First to three.",
        "A long fight brings the evening wind: it throws both kites together, and the more worn line goes.",
    ])
}

pub fn style() -> info::Style {
    info::Style {
        name: "Ek Anek Aur Ekta",
        maker: "Bhimsain, the Films Division",
        place: "Bombay",
        year: 1974,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Ek Anek Aur Ekta",
            "Bhimsain and Vijaya Mulay, Films Division, Bombay, 1974",
            "Drawn, inked and painted on cels over painted backgrounds, a cartoon unit a Disney animator trained, shot a frame at a time.",
        ).at(72.88, 19.08)
        .see("Read about it", "https://en.wikipedia.org/wiki/Ek_Anek_Aur_Ekta"),
        Exhibit::sound(
            "The film's score",
            "Vasant Desai, Bombay, 1974",
            "Its music was Vasant Desai's. Here, a dholak's keherwa, the spools and the glass, and the roofs' shout, on one optical track.",
        ).at(72.88, 19.08)
        .see("Read about him", "https://en.wikipedia.org/wiki/Vasant_Desai"),
        Exhibit::real(
            "Fighter kites",
            "Manja: cotton line coated with crushed glass and rice glue",
            "In a release fight both fliers let out line until one is cut. The winner calls out kai po chhe.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Fighter_kite"),
        Exhibit::place(
            "Uttarayan, Ahmedabad, Gujarat",
            "January 14 and 15, on the terraces of the old city's pols",
            "The fighting heats up after lunch. Stay on the roof into the night, when kites lit with candles go up.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/International_Kite_Festival_in_Gujarat_%E2%80%93_Uttarayan",
        ),
    ]
}
