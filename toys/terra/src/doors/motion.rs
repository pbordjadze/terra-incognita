//! The motion games' lights: games played by moving the phone itself (tilt, turn, shake), in two groups
//! so neither list outgrows the ratchet. tools/toys/terra/register.py writes to places.rs: a new motion
//! game's entry it writes there belongs moved here.

use super::Door;
use crate::rooms;

/// Games played by moving the phone itself.
pub(super) fn motion_games() -> Vec<Door> {
    let mut all = tilt_and_turn();
    all.extend(shake_and_pour());
    all
}

/// The first eight: a pendulum, a gold pan, balloons, the Cresta, Pisa, olives, an ant, hail.
fn tilt_and_turn() -> Vec<Door> {
    vec![
        Door {
            id: "pendulum",
            name: "Foucault's Pendulum",
            place: "The Panthéon, Paris",
            line: "The Earth turns under a swinging wire.",
            at: [pendulum::PLACE.0, pendulum::PLACE.1],
            tint: [0.95, 0.78, 0.42],
            degree: 3,
            open: rooms::open::<pendulum::Pendulum>,
        },
        Door {
            id: "goldpan",
            name: "Gold Pan",
            place: "Bonanza Creek, Yukon",
            line: "Pan for gold where the rush began.",
            at: [goldpan::PLACE.0, goldpan::PLACE.1],
            tint: [0.92, 0.72, 0.30],
            degree: 5,
            open: rooms::open::<goldpan::Goldpan>,
        },
        Door {
            id: "balloons",
            name: "The Albuquerque Box",
            place: "Albuquerque, New Mexico",
            line: "Steer a balloon by height alone.",
            at: [balloons::PLACE.0, balloons::PLACE.1],
            tint: [0.95, 0.45, 0.35],
            degree: 1,
            open: rooms::open::<balloons::Balloons>,
        },
        Door {
            id: "cresta",
            name: "The Cresta Run",
            place: "St Moritz, Switzerland",
            line: "Head first down the ice. Mind Shuttlecock.",
            at: [cresta::PLACE.0, cresta::PLACE.1],
            tint: [0.80, 0.88, 0.96],
            degree: 6,
            open: rooms::open::<cresta::Cresta>,
        },
        Door {
            id: "pisa",
            name: "Pisa",
            place: "Pisa, Italy",
            line: "Build it storey by storey on soft clay.",
            at: [pisa::PLACE.0, pisa::PLACE.1],
            tint: [0.94, 0.88, 0.74],
            degree: 2,
            open: rooms::open::<pisa::Pisa>,
        },
        Door {
            id: "olives",
            name: "Olives",
            place: "Jaén, Andalusia",
            line: "Shake the tree: ripe olives let go first.",
            at: [olives::PLACE.0, olives::PLACE.1],
            tint: [0.55, 0.62, 0.30],
            degree: 4,
            open: rooms::open::<olives::Olives>,
        },
        Door {
            id: "homeward",
            name: "Homeward",
            place: "Maharès, Tunisia",
            line: "Point home before the ant runs.",
            at: [homeward::PLACE.0, homeward::PLACE.1],
            tint: [0.96, 0.90, 0.80],
            degree: 7,
            open: rooms::open::<homeward::Homeward>,
        },
        Door {
            id: "hail",
            name: "Hail",
            place: "Kericho, Kenya",
            line: "Keep your hailstone up. It grows.",
            at: [hail::PLACE.0, hail::PLACE.1],
            tint: [0.70, 0.82, 0.95],
            degree: 0,
            open: rooms::open::<hail::Hail>,
        },
    ]
}

/// Six more: a pagoda in a quake, mint tea, a fly cast, a sunstone, sōmen, a fog beetle.
fn shake_and_pour() -> Vec<Door> {
    vec![
        Door {
            id: "pagoda",
            name: "The Pagoda",
            place: "Hōryū-ji, Nara",
            line: "Five storeys, each swaying against the next.",
            at: [pagoda::PLACE.0, pagoda::PLACE.1],
            tint: [0.86, 0.22, 0.18],
            degree: 2,
            open: rooms::open::<pagoda::Pagoda>,
        },
        Door {
            id: "mintea",
            name: "Mint Tea",
            place: "Marrakech, Morocco",
            line: "Pour it high and the foam rises.",
            at: [mintea::PLACE.0, mintea::PLACE.1],
            tint: [0.55, 0.78, 0.45],
            degree: 4,
            open: rooms::open::<mintea::Mintea>,
        },
        Door {
            id: "flycast",
            name: "Duffer's Fortnight",
            place: "Stockbridge, Hampshire",
            line: "Mayfly on the Test; one trout kept.",
            at: [flycast::PLACE.0, flycast::PLACE.1],
            tint: [0.62, 0.80, 0.60],
            degree: 1,
            open: rooms::open::<flycast::Flycast>,
        },
        Door {
            id: "sunstone",
            name: "Sunstone",
            place: "The Norse route to Greenland",
            line: "Find the sun under cloud. Hold west.",
            at: [sunstone::PLACE.0, sunstone::PLACE.1],
            tint: [0.85, 0.88, 0.95],
            degree: 6,
            open: rooms::open::<sunstone::Sunstone>,
        },
        Door {
            id: "somen",
            name: "Sōmen",
            place: "Takachiho, Miyazaki",
            line: "Noodles in running water. Who gets them?",
            at: [somen::PLACE.0, somen::PLACE.1],
            tint: [0.92, 0.94, 0.88],
            degree: 3,
            open: rooms::open::<somen::Somen>,
        },
        Door {
            id: "fogbeetle",
            name: "Fog Beetle",
            place: "Gobabeb, Namib Desert",
            line: "A beetle that drinks the fog.",
            at: [fogbeetle::PLACE.0, fogbeetle::PLACE.1],
            tint: [0.90, 0.55, 0.35],
            degree: 0,
            open: rooms::open::<fogbeetle::FogBeetle>,
        },
    ]
}
