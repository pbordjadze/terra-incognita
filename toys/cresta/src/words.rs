//! The toy's words: the demo's line, the rules, the style's credit and the museum's labels (SOURCES.md
//! holds what each says).

use toy_kit::info::{Exhibit, Style};

pub const DEMO: &str = "Tilt to lean, tip back to rake. Or touch a side; the middle rakes.";

pub const RULES: [&str; 3] = [
    "The Cresta Run, St Moritz: natural ice, ridden head first from Junction, where every new rider starts. You steer by leaning and slow by dragging the rakes on your boots.",
    "Why keep a bend that throws riders out? Whoever reaches Shuttlecock too fast flies over its lip into the hay, so no one goes on too fast.",
    "The rules are above. Tilt to lean and tip the top back to rake, or touch the side to lean to and the middle to rake. Pass the phone: each rider's time stays on the board.",
];

pub const STYLE: Style = Style {
    name: "sand on a light table",
    maker: "Gisèle and Nag Ansorge",
    place: "Étagnières, near Lausanne",
    year: 1967,
};

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Sand on a light table",
            "Gisèle and Nag Ansorge, Étagnières, from 1964",
            "Black quartz sand, sieved fine, on lit glass. She moved it with a brush between frames; he framed and shot it.",
        )
        .see(
            "Read the Swiss Films portrait",
            "https://www.swissfilms.ch/upload/media/legacy/2739/922_Ansorge_fr.pdf",
        ),
        Exhibit::sound(
            "The Nagra III",
            "Stefan Kudelski, Kudelski Group, from 1958",
            "The portable tape recorder that took film sound out of the studio. The run's noises here go through tape as on one.",
        )
        .see(
            "See one at the Science Museum",
            "https://collection.sciencemuseumgroup.org.uk/objects/co8355656/nagra-iii-portable-tape-recorder-tape-recorder",
        ),
        Exhibit::real(
            "The Cresta Run",
            "St Moritz Tobogganing Club, since 1885",
            "A natural ice run, built from snow every winter. Fallers at Shuttlecock join the Shuttlecock Club.",
        )
        .see("Read about the run", "https://cresta-run.com/about-the-cresta-run"),
        Exhibit::place(
            "The Cresta Run, St Moritz to Celerina",
            "Every morning, late December to February",
            "Riders must be over 18. A beginner can book a practice session.",
        )
        .see(
            "Read the club's page for beginners",
            "https://www.cresta-run.com/beginners-on-the-cresta-run",
        ),
    ]
}
