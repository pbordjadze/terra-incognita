//! More of Terra's lights, split from places.rs by the same rule (one line for each toy it holds): lakes and
//! ice, herds and falls, rain and sea, trees and ice, and the quick reflex games.

use super::Door;
use crate::rooms;

/// Lakes, ice and the far south, where the globe had no light.
pub(super) fn lakes_and_ice() -> Vec<Door> {
    vec![
        Door {
            id: "flamingos",
            name: "Flamingos",
            place: "Lake Bogoria, Kenya",
            line: "A million flamingos, marching.",
            at: [flamingos::PLACE.0, flamingos::PLACE.1],
            tint: [0.96, 0.46, 0.58],
            degree: 1,
            open: rooms::open::<flamingos::Flamingos>,
            museum: flamingos::museum,
        },
        Door {
            id: "kerguelen",
            name: "Kerguelen",
            place: "Kerguelen Islands",
            line: "Iron in the sea, and a bloom.",
            at: [kerguelen::PLACE.0, kerguelen::PLACE.1],
            tint: [0.42, 0.82, 0.46],
            degree: 4,
            open: rooms::open::<kerguelen::Kerguelen>,
            museum: kerguelen::museum::labels,
        },
        Door {
            id: "denison",
            name: "The Home of the Blizzard",
            place: "Cape Denison, Antarctica",
            line: "The windiest place at sea level.",
            at: [denison::PLACE.0, denison::PLACE.1],
            tint: [0.80, 0.88, 0.98],
            degree: 7,
            open: rooms::open::<denison::Denison>,
            museum: denison::museum,
        },
        Door {
            id: "peritomoreno",
            name: "Perito Moreno",
            place: "Lago Argentino, Patagonia",
            line: "A glacier dams a lake, then breaks.",
            at: [peritomoreno::PLACE.0, peritomoreno::PLACE.1],
            tint: [0.48, 0.76, 0.96],
            degree: 2,
            open: rooms::open::<peritomoreno::PeritoMoreno>,
            museum: peritomoreno::museum,
        },
        Door {
            id: "bruny",
            name: "The Neck",
            place: "Bruny Island, Tasmania",
            line: "Penguins come ashore in the dark.",
            at: [bruny::PLACE.0, bruny::PLACE.1],
            tint: [0.90, 0.62, 0.78],
            degree: 6,
            open: rooms::open::<bruny::Bruny>,
            museum: bruny::museum,
        },
    ]
}

/// Herds, falls, swells and the sun, across the north and the open sea.
pub(super) fn herds_and_falls() -> Vec<Door> {
    vec![
        Door {
            id: "brooks",
            name: "Brooks Falls",
            place: "Katmai, Alaska",
            line: "Salmon leap. Bears wait.",
            at: [brooks::PLACE.0, brooks::PLACE.1],
            tint: [0.92, 0.40, 0.30],
            degree: 3,
            open: rooms::open::<brooks::Brooks>,
            museum: brooks::museum,
        },
        Door {
            id: "hustai",
            name: "Hustai",
            place: "Hustai National Park, Mongolia",
            line: "Wild horses ring their foals.",
            at: [hustai::PLACE.0, hustai::PLACE.1],
            tint: [0.88, 0.70, 0.40],
            degree: 5,
            open: rooms::open::<hustai::Hustai>,
            museum: hustai::museum::labels,
        },
        Door {
            id: "taymyr",
            name: "Taymyr",
            place: "Taymyr Peninsula, Siberia",
            line: "Reindeer swim the river.",
            at: [taymyr::PLACE.0, taymyr::PLACE.1],
            tint: [0.86, 0.86, 0.80],
            degree: 8,
            open: rooms::open::<taymyr::Taymyr>,
            museum: taymyr::museum::exhibits,
        },
        Door {
            id: "abusimbel",
            name: "Abu Simbel",
            place: "Abu Simbel, Egypt",
            line: "The sun reaches the gods.",
            at: [abusimbel::PLACE.0, abusimbel::PLACE.1],
            tint: [0.98, 0.78, 0.36],
            degree: 0,
            open: rooms::open::<abusimbel::AbuSimbel>,
            museum: abusimbel::museum,
        },
        Door {
            id: "stickchart",
            name: "Stick Chart",
            place: "Marshall Islands",
            line: "Swells bend round an island.",
            at: [stickchart::PLACE.0, stickchart::PLACE.1],
            tint: [0.40, 0.70, 0.92],
            degree: 9,
            open: rooms::open::<stickchart::StickChart>,
            museum: stickchart::museum,
        },
    ]
}

/// Rain, falls and sea, in the last empty stretches of the south.
pub(super) fn rain_and_sea() -> Vec<Door> {
    vec![
        Door {
            id: "lencois",
            name: "Lençóis",
            place: "Lençóis Maranhenses, Brazil",
            line: "Rain fills the hollows between the dunes.",
            at: [lencois::PLACE.0, lencois::PLACE.1],
            tint: [0.36, 0.70, 0.86],
            degree: 1,
            open: rooms::open::<lencois::Lencois>,
            museum: lencois::museum,
        },
        Door {
            id: "iguacu",
            name: "Iguaçu",
            place: "Iguaçu Falls, Brazil and Argentina",
            line: "Swifts fly through the falls.",
            at: [iguacu::PLACE.0, iguacu::PLACE.1],
            tint: [0.94, 0.74, 0.40],
            degree: 4,
            open: rooms::open::<iguacu::Iguacu>,
            museum: iguacu::museum::labels,
        },
        Door {
            id: "sthelena",
            name: "St Helena",
            place: "St Helena, South Atlantic",
            line: "Whale sharks, far out at sea.",
            at: [sthelena::PLACE.0, sthelena::PLACE.1],
            tint: [0.34, 0.60, 0.88],
            degree: 6,
            open: rooms::open::<sthelena::StHelena>,
            museum: sthelena::museum::labels,
        },
        Door {
            id: "madagascar",
            name: "Sifakas",
            place: "Berenty, Madagascar",
            line: "Sifakas dance across the sand.",
            at: [madagascar::PLACE.0, madagascar::PLACE.1],
            tint: [0.96, 0.90, 0.76],
            degree: 8,
            open: rooms::open::<madagascar::Madagascar>,
            museum: madagascar::museum,
        },
    ]
}

/// A tree full of goats, and a volcano's towers of ice.
pub(super) fn trees_and_ice() -> Vec<Door> {
    vec![
        Door {
            id: "argan",
            name: "Argan",
            place: "Essaouira, Morocco",
            line: "Goats high in the argan trees.",
            at: [argan::PLACE.0, argan::PLACE.1],
            tint: [0.92, 0.62, 0.30],
            degree: 3,
            open: rooms::open::<argan::Argan>,
            museum: argan::museum,
        },
        Door {
            id: "erebus",
            name: "Erebus",
            place: "Ross Island, Antarctica",
            line: "Steam builds towers of ice.",
            at: [erebus::PLACE.0, erebus::PLACE.1],
            tint: [0.56, 0.78, 0.94],
            degree: 7,
            open: rooms::open::<erebus::Erebus>,
            museum: erebus::words::museum,
        },
    ]
}

/// The one-player games of timing and aim.
pub(super) fn reflex_games() -> Vec<Door> {
    vec![
        Door {
            id: "quebrada",
            name: "La Quebrada",
            place: "Acapulco, Guerrero, Mexico",
            line: "Divers who leap before the wave has come in.",
            at: [quebrada::PLACE.0, quebrada::PLACE.1],
            tint: [0.96, 0.52, 0.40],
            degree: 5,
            museum: quebrada::museum,
            open: rooms::open::<quebrada::Quebrada>,
        },
        Door {
            id: "tigerfish",
            name: "Tigerfish",
            place: "Mapungubwe, Limpopo, South Africa",
            line: "A fish that leaps out of the lake to take a swallow.",
            at: [tigerfish::PLACE.0, tigerfish::PLACE.1],
            tint: [0.92, 0.78, 0.36],
            degree: 2,
            museum: tigerfish::museum,
            open: rooms::open::<tigerfish::Tigerfish>,
        },
        Door {
            id: "basilisk",
            name: "Basilisk",
            place: "Corcovado, Osa Peninsula, Costa Rica",
            line: "A lizard that runs across the creek on the water.",
            at: [basilisk::PLACE.0, basilisk::PLACE.1],
            tint: [0.55, 0.86, 0.42],
            degree: 3,
            museum: basilisk::museum,
            open: rooms::open::<basilisk::Basilisk>,
        },
        Door {
            id: "flyingfish",
            name: "Flying Fish",
            place: "Off Speightstown, Barbados",
            line: "A fish that leaves the sea to get away from the one below.",
            at: [flyingfish::PLACE.0, flyingfish::PLACE.1],
            tint: [0.48, 0.74, 0.98],
            degree: 6,
            museum: flyingfish::museum,
            open: rooms::open::<flyingfish::FlyingFish>,
        },
        Door {
            id: "mousing",
            name: "Mousing",
            place: "South Bohemia, Czech Republic",
            line: "A fox that hears a vole under the snow and dives for it.",
            at: [mousing::PLACE.0, mousing::PLACE.1],
            tint: [0.95, 0.60, 0.32],
            degree: 4,
            museum: mousing::museum,
            open: rooms::open::<mousing::Mousing>,
        },
        Door {
            id: "tinikling",
            name: "Tinikling",
            place: "Palo, Leyte, Philippines",
            line: "A dance between two bamboo poles that clap shut.",
            at: [tinikling::PLACE.0, tinikling::PLACE.1],
            tint: [0.88, 0.80, 0.58],
            degree: 7,
            museum: tinikling::museum,
            open: rooms::open::<tinikling::Tinikling>,
        },
    ]
}
