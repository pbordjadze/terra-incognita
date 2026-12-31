//! The toy's words: the demo's line and gesture, the rules, the style's credit and the museum's labels.

use crate::Steelpan;
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::Toy;

pub fn demo(toy: &Steelpan) -> Option<Demo> {
    let a = toy.anchors();
    let at = |name: &str| a.iter().find(|(n, _)| n == name).map(|(_, p)| *p);
    let (c5, g5, d5, g4) = (at("C5")?, at("G5")?, at("D5")?, at("G4")?);
    let beat = crate::music::BEAT;
    Some(Demo::new(
        "A tenor pan. Tap a note, hold to roll, drag to strum.",
        vec![
            Stroke::tap(0.4, c5),
            Stroke::tap(0.4 + beat, g5),
            Stroke::tap(0.4 + 2.0 * beat, d5),
            Stroke::hold(0.4 + 3.0 * beat, 1.2, g4),
        ],
    ))
}

pub fn rules() -> Rules {
    Rules::lines(&[
        "A tenor pan in a Laventille panyard, Port of Spain. Why do its neighbours never clash?",
        "They go round in fifths, and each dent is tuned to ring its octave and the fifth above that too.",
        "Tap a note, hold to roll, drag to strum; the band follows you. Tap the old car brake drum on the floor below the pan (the band's iron) for a Panorama round: strike each note as its paint drop lands.",
        "The rules are above.",
    ])
}

pub fn style() -> Style {
    Style {
        name: "Pianissimo",
        maker: "Carmen D'Avino",
        place: "New York",
        year: 1963,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Pianissimo",
            "Carmen D'Avino, New York, 1963",
            "A player piano shot a frame at a time, painted between shots. Each key takes a colour as it plays.",
        ).at(-73.99, 40.73)
        .see(
            "Read about it in Time",
            "https://time.com/archive/6872579/cinema-in-the-year-of-our-ford/",
        ),
        Exhibit::sound(
            "Panorama",
            "Port of Spain, every Carnival since 1963",
            "Steelbands play one arranged calypso against each other. Anthony Williams arranged the first winner.",
        ).here()
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Panorama_(music_competition)",
        ),
        Exhibit::real(
            "Vibrational Modes and Sound Spectra of Bass Steelpans",
            "Thomas Rossing and Uwe Hansen, 2001",
            "Each note's second mode is tuned an octave up and its third an octave and a fifth, which gives the pan its clear ring.",
        ).at(-88.75, 41.93)
        .see(
            "Read the paper",
            "https://acoustics.org/pressroom/httpdocs/141st/rossing2.html",
        ),
        Exhibit::place(
            "Laventille, Port of Spain",
            "Trinidad and Tobago",
            "Where the steelpan was born, and the first home of the Desperadoes. Panyards rehearse at night before Carnival.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Laventille"),
    ]
}
