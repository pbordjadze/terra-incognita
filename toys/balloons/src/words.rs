//! The toy's words: its demo line, its rules, its style's credit and its museum card (SOURCES.md holds
//! every fact they use).

use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Grab the key: tilt forward to burn, or hold.";

pub fn rules() -> info::Rules {
    info::Rules::new(
        &[
            "October dawns at Albuquerque: cold air drains south down the valley, and above it the wind blows north. Pilots call it the box.",
            "How does a balloon steer? By height alone. Hot air takes seconds to lift it, so burn early. The rules are above.",
            "Tilt the phone forward to burn, back to vent. Or hold to burn, and drag down to vent. Then pass the phone: each colour's flight stays.",
        ],
        "",
    )
}

pub fn style() -> info::Style {
    info::Style {
        name: "Moonbird",
        maker: "John and Faith Hubley",
        place: "New York",
        year: 1959,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Moonbird",
            "John and Faith Hubley, New York, 1959",
            "Coloured in wax crayon and black ink, which runs off the wax; artwork double-exposed to show through.",
        )
        .see(
            "See their films on the Criterion Channel",
            "https://www.criterionchannel.com/six-films-by-faith-and-john-hubley",
        ),
        Exhibit::sound(
            "The Hole",
            "Dizzy Gillespie and George Mathews, for John and Faith Hubley, 1962",
            "Their talk was improvised and taped, then animated. It won the Academy Award.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/The_Hole_(1962_film)",
        ),
        Exhibit::real(
            "The Albuquerque box",
            "The Rio Grande valley, New Mexico",
            "On clear nights cold air drains south under an inversion; above it the wind blows north. Thermals end it by late morning.",
        )
        .see(
            "Read it in Physics Today",
            "https://physicstoday.aip.org/quick-study/ballooning-in-albuquerque-whats-so-special",
        ),
        Exhibit::place(
            "Balloon Fiesta Park, Albuquerque",
            "Nine days in early October, at dawn",
            "Hundreds of balloons go up in two waves from about 7 am; the key grab has run since 1978.",
        )
        .see("Plan a visit with the Balloon Fiesta", "https://www.balloonfiesta.com/"),
    ]
}
