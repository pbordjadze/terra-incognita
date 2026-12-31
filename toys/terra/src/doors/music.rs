//! Terra's music lights: instruments, played where they are played (places.rs calls these groups).

use super::Door;
use crate::rooms;

/// Struck and plucked (Dec 29–30): a gamelan, taiko, a steelpan, the bells of Zeng, two mbiras, the ringing rocks.
pub fn instruments() -> Vec<Door> {
    vec![
        Door {
            id: "gamelan",
            name: "The Gamelan",
            place: "Yogyakarta, Java",
            line: "The gong comes round, and every stroke is yours.",
            at: [gamelan::PLACE.0, gamelan::PLACE.1],
            tint: [0.84, 0.58, 0.26],
            degree: 1,
            open: rooms::open::<gamelan::Gamelan>,
            museum: gamelan::museum,
        },
        Door {
            id: "taiko",
            name: "Taiko",
            place: "Ogi, Sado Island, Japan",
            line: "The big drum calls a bar. Answer it.",
            at: [taiko::PLACE.0, taiko::PLACE.1],
            tint: [0.66, 0.44, 0.90],
            degree: 3,
            open: rooms::open::<taiko::Taiko>,
            museum: taiko::museum,
        },
        Door {
            id: "steelpan",
            name: "Steelpan",
            place: "Laventille, Port of Spain",
            line: "An oil drum, hammered until it sings.",
            at: [steelpan::PLACE.0, steelpan::PLACE.1],
            tint: [0.98, 0.82, 0.30],
            degree: 5,
            open: rooms::open::<steelpan::Steelpan>,
            museum: steelpan::museum,
        },
        Door {
            id: "bianzhong",
            name: "Bianzhong",
            place: "Wuhan, Hubei, China",
            line: "Bronze bells that each ring two notes.",
            at: [bianzhong::PLACE.0, bianzhong::PLACE.1],
            tint: [0.40, 0.74, 0.60],
            degree: 7,
            open: rooms::open::<bianzhong::Bianzhong>,
            museum: bianzhong::museum::exhibits,
        },
        Door {
            id: "nyunga",
            name: "Nyunga Nyunga",
            place: "Mutare, Zimbabwe",
            line: "Two mbiras, and one tune neither plays alone.",
            at: [nyunga::PLACE.0, nyunga::PLACE.1],
            tint: [0.82, 0.38, 0.30],
            degree: 6,
            open: rooms::open::<nyunga::Nyunga>,
            museum: nyunga::museum,
        },
        Door {
            id: "ringingrocks",
            name: "The Ringing Rocks",
            place: "Upper Black Eddy, Pennsylvania",
            line: "A field of boulders, and some of them ring like bells.",
            at: [ringingrocks::PLACE.0, ringingrocks::PLACE.1],
            tint: [0.96, 0.86, 0.40],
            degree: 8,
            open: rooms::open::<ringingrocks::RingingRocks>,
            museum: ringingrocks::museum,
        },
    ]
}

/// Blown, sung and drummed on water (Dec 30): the Sea Organ, the women's water music of Gaua, Tuvan throat
/// singing, the Königssee's echo.
pub fn voices_and_water() -> Vec<Door> {
    vec![
        Door {
            id: "seaorgan",
            name: "The Sea Organ",
            place: "Zadar, Croatia",
            line: "Marble steps the sea plays like an organ.",
            at: [seaorgan::PLACE.0, seaorgan::PLACE.1],
            tint: [0.30, 0.78, 0.66],
            degree: 2,
            open: rooms::open::<seaorgan::SeaOrgan>,
            museum: seaorgan::museum,
        },
        Door {
            id: "waterdrum",
            name: "Water Music",
            place: "Gaua, Banks Islands, Vanuatu",
            line: "Four women drum on the water. Take a part.",
            at: [waterdrum::PLACE.0, waterdrum::PLACE.1],
            tint: [0.42, 0.60, 0.98],
            degree: 4,
            open: rooms::open::<waterdrum::Waterdrum>,
            museum: waterdrum::museum,
        },
        Door {
            id: "khoomei",
            name: "Khoomei",
            place: "Kyzyl, Tuva",
            line: "One voice, two notes: a drone and a whistle over it.",
            at: [khoomei::PLACE.0, khoomei::PLACE.1],
            tint: [0.90, 0.52, 0.30],
            degree: 9,
            open: rooms::open::<khoomei::Khoomei>,
            museum: khoomei::museum,
        },
        Door {
            id: "echowand",
            name: "The Echowand",
            place: "Königssee, Bavaria",
            line: "Play the horn to the cliff, and the cliff plays it back.",
            at: [echowand::PLACE.0, echowand::PLACE.1],
            tint: [0.88, 0.46, 0.68],
            degree: 0,
            open: rooms::open::<echowand::Echowand>,
            museum: echowand::museum,
        },
    ]
}
