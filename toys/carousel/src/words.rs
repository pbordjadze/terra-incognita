//! The toy's words: its demo's line, its rules, its switches' names, the style's credit and the museum card.
//! Every fact here is in SOURCES.md.

use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Orcas herding herring. Drag to circle the ball, tap it to slap.";

pub const RULES: [&str; 4] = [
    "Circle the ball",
    "Flash white bellies",
    "Blow bubbles",
    "Slap with the flukes",
];

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Orcas in Kaldfjorden, by Tromsø, in the polar night. How do you catch one herring in a crowd?",
        "Make the crowd tighter. Circling, flashing white bellies and blowing bubbles, they herd it into a ball by the surface, slap its edge and eat the stunned fish one by one.",
        "Drag to swim your orca round the ball. Tap to flash, tap the ball to slap. Each friend swims one, lit in their colour. The gulls count the catch.",
        "The rules are above: which one, switched off, lets the ball go?",
    ])
}

pub const STYLE: info::Style = info::Style {
    name: "Veslefrikk med fela",
    maker: "Ivo Caprino",
    place: "Snarøya, Oslo",
    year: 1952,
};

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Veslefrikk med fela",
            "Ivo Caprino, puppets by Ingeborg Gude, Oslo, 1952",
            "Puppets moved in real time before the camera, by strings from a keyboard played like an accordion. Shot in Gevacolor.",
        )
        .see("Read about Caprino", "https://snl.no/Ivo_Caprino"),
        Exhibit::sound(
            "The fiddle of the tale",
            "Veslefrikk med fela, music by Gunnar Sønstevold, 1952",
            "A boy's fiddle that sets everyone who hears it dancing. Here each orca calls on a fiddle of its own.",
        )
        .see(
            "Read about the film",
            "https://no.wikipedia.org/wiki/Veslefrikk_med_fela_(film)",
        ),
        Exhibit::real(
            "Cooperatively feeding killer whales in northern Norway",
            "Tiu Similä and Fernando Ugarte, Canadian Journal of Zoology, 1993",
            "They named it the carousel: the whales herd herring into a tight ball by the surface, stun it with their flukes, and eat the stunned fish one by one.",
        )
        .see("Read the paper", "https://doi.org/10.1139/z93-210"),
        Exhibit::place(
            "Kaldfjorden, Kvaløya, Tromsø",
            "Troms, Norway, in the polar night",
            "Herring wintered here six years running, until 2017, with humpbacks and orcas after them.",
        )
        .see(
            "Read the Fram Centre's account",
            "https://framsenteret.no/herring-impacts-on-north-norwegian-fjord-ecosystems/",
        ),
    ]
}
