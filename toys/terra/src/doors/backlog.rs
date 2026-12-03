//! The post-launch backlog: toys finished and checked but held back from 1.0, in the order they are to be
//! released (toys/README.md, "The backlog"). Terra links them only with `--features backlog` (its Cargo.toml), which no build
//! that ships turns on, so they are on no phone and not on the web; CI checks each toy on its own and Terra
//! with them, and the lints hold them to every rule a light on the globe is held to (switches, sound, museum).
//!
//! Releasing one is toys/README.md's "The backlog": its `Door` moves into places.rs, and its crate stops
//! being optional.

use super::Door;
use crate::rooms;

/// The backlog's lights, in release order.
pub fn doors() -> Vec<Door> {
    vec![
        Door {
            id: "lemmings",
            name: "Lemmings",
            place: "Finse, Norway",
            line: "Under the snow, a warm dark. Who counts them?",
            at: [lemmings::PLACE.0, lemmings::PLACE.1],
            tint: [0.70, 0.85, 1.0],
            degree: 1,
            open: rooms::open::<lemmings::Lemmings>,
        },
        Door {
            id: "boobies",
            name: "Boobies",
            place: "Galápagos, Ecuador",
            line: "He dances on blue feet. Blue enough?",
            at: [boobies::PLACE.0, boobies::PLACE.1],
            tint: [0.36, 0.66, 0.90],
            degree: 2,
            open: rooms::open::<boobies::Boobies>,
        },
        Door {
            id: "kungu",
            name: "Kungu",
            place: "Lake Victoria, Uganda",
            line: "Smoke over the lake that isn't.",
            at: [kungu::PLACE.0, kungu::PLACE.1],
            tint: [0.82, 0.80, 0.74],
            degree: 6,
            open: rooms::open::<kungu::Kungu>,
        },
        Door {
            id: "bridge",
            name: "The Wobbly Bridge",
            place: "London, England",
            line: "Each walker sways a little. And all together?",
            at: [bridge::PLACE.0, bridge::PLACE.1],
            tint: [0.66, 0.56, 0.86],
            degree: 3,
            open: rooms::open::<bridge::Bridge>,
        },
        Door {
            id: "dallol",
            name: "Dallol",
            place: "Afar, Ethiopia",
            line: "Acid springs; salt turning to rust.",
            at: [dallol::PLACE.0, dallol::PLACE.1],
            tint: [0.92, 0.86, 0.30],
            degree: 3,
            open: rooms::open::<dallol::Dallol>,
        },
        Door {
            id: "jindo",
            name: "Jindo",
            place: "South Jeolla, South Korea",
            line: "A road the sea gives back for an hour.",
            at: [jindo::PLACE.0, jindo::PLACE.1],
            tint: [0.55, 0.95, 0.55],
            degree: 4,
            open: rooms::open::<jindo::Jindo>,
        },
        Door {
            id: "tonlesap",
            name: "Tonlé Sap",
            place: "Phnom Penh, Cambodia",
            line: "A river that runs backward. Which way now?",
            at: [tonlesap::PLACE.0, tonlesap::PLACE.1],
            tint: [0.62, 0.78, 0.55],
            degree: 5,
            open: rooms::open::<tonlesap::TonleSap>,
        },
        Door {
            id: "stagbeetles",
            name: "Stag Beetles",
            place: "Kaunas, Lithuania",
            line: "Stag beetles wrestling over an oak's sap.",
            at: [stagbeetles::PLACE.0, stagbeetles::PLACE.1],
            tint: [0.78, 0.62, 0.42],
            degree: 0,
            open: rooms::open::<stagbeetles::StagBeetles>,
        },
    ]
}
