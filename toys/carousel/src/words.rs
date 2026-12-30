//! The toy's words: its demo's line, its rules, its switches' names, the style's credit and the museum card.
//! Every fact here is in SOURCES.md.

use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Orcas herding herring. Drag to circle, tap to slap.";

pub const RULES: [&str; 4] = [
    "Circle the ball",
    "Flash white bellies",
    "Blow bubbles",
    "Slap with the tail",
];

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Orcas in Kaldfjorden, by Tromsø. How do you catch one herring in a crowd?",
        "Make the crowd tighter: circle it, flash a white belly, blow bubbles, then slap the ball with your tail.",
        "The rules are above: which one, switched off, lets the ball go?",
        "Drag to circle. Tap to flash; tap the ball to slap. A friend's orca is drawn its own way.",
    ])
}

pub const STYLE: info::Style = info::Style {
    name: "Kapten Grogg skall fiska",
    maker: "Victor Bergdahl",
    place: "Sweden",
    year: 1921,
};

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Kapten Grogg skall fiska",
            "Victor Bergdahl, Sweden, 1921",
            "He drew his figures on paper, used cut-outs, laid cut-out overlays in front, and in one film shot the background in a pass of its own.",
        )
        .see(
            "Read about his films",
            "https://cartoonresearch.com/index.php/victor-bergdahl-kapten-grogg-and-other-strange-creatures/",
        ),
        Exhibit::sound(
            "The harmonium",
            "A reed organ, as Östlind & Almqvist built them in Sweden",
            "Treadled bellows push wind past thin metal reeds; each stop chooses which ranks speak.",
        )
        .see("Read about the reed organ", "https://en.wikipedia.org/wiki/Pump_organ"),
        Exhibit::real(
            "Cooperatively feeding killer whales in northern Norway",
            "Tiu Similä and Fernando Ugarte, Canadian Journal of Zoology, 1993",
            "They called it the carousel method: herding herring into a tight ball by the surface, slapping its edge, eating the stunned fish one by one.",
        )
        .see("Read about carousel feeding", "https://en.wikipedia.org/wiki/Carousel_feeding"),
        Exhibit::place(
            "Kaldfjorden, Kvaløya, Tromsø",
            "Troms, Norway, in winter",
            "Six years running the herring crowded in here, with humpbacks and orcas after them; in late 2017 no large schools came.",
        )
        .see(
            "Read the Fram Centre's account",
            "https://framsenteret.no/herring-impacts-on-north-norwegian-fjord-ecosystems/",
        ),
    ]
}
