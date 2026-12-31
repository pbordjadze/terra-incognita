//! The lights of the toys friends play together by link (`toy_kit::together`), each on their own phone: a
//! group of its own, split from places.rs to keep each file short.

use super::Door;
use crate::rooms;

/// Toys friends play together by link, each on their own phone.
pub(super) fn together() -> Vec<Door> {
    vec![
        Door {
            id: "lighthouses",
            name: "Lighthouses",
            place: "Raz de Sein, Brittany",
            line: "Two lights to keep through a night of fog.",
            at: [lighthouses::PLACE.0, lighthouses::PLACE.1],
            tint: [0.98, 0.86, 0.52],
            degree: 1,
            open: rooms::open::<lighthouses::Lighthouses>,
        },
        Door {
            id: "tides",
            name: "Tides",
            place: "Mont-Saint-Michel, Normandy",
            line: "Cross the sands before the sea comes in.",
            at: [tides::PLACE.0, tides::PLACE.1],
            tint: [0.62, 0.78, 0.86],
            degree: 3,
            open: rooms::open::<tides::Tides>,
        },
        Door {
            id: "pteroptyx",
            name: "Pteroptyx",
            place: "Kuala Selangor, Malaysia",
            line: "Fireflies keeping time along a river.",
            at: [pteroptyx::PLACE.0, pteroptyx::PLACE.1],
            tint: [0.78, 0.98, 0.40],
            degree: 5,
            open: rooms::open::<pteroptyx::Pteroptyx>,
        },
        Door {
            id: "wrens",
            name: "The Wrens",
            place: "Yanayacu, Ecuador",
            line: "Two wrens singing one song.",
            at: [wrens::PLACE.0, wrens::PLACE.1],
            tint: [0.90, 0.62, 0.40],
            degree: 7,
            open: rooms::open::<wrens::Wrens>,
        },
        Door {
            id: "silbo",
            name: "Silbo",
            place: "La Gomera, Canary Islands",
            line: "Spanish, whistled across a ravine.",
            at: [silbo::PLACE.0, silbo::PLACE.1],
            tint: [0.96, 0.80, 0.60],
            degree: 2,
            open: rooms::open::<silbo::Silbo>,
        },
        Door {
            id: "tungara",
            name: "Túngara",
            place: "Gamboa, Panama",
            line: "Frogs calling at night, and the bat that listens.",
            at: [tungara::PLACE.0, tungara::PLACE.1],
            tint: [0.60, 0.90, 0.66],
            degree: 4,
            open: rooms::open::<tungara::Tungara>,
        },
        Door {
            id: "spawning",
            name: "Spawning",
            place: "Heron Island, Great Barrier Reef",
            line: "A whole reef letting go at once.",
            at: [spawning::PLACE.0, spawning::PLACE.1],
            tint: [0.98, 0.56, 0.66],
            degree: 6,
            open: rooms::open::<spawning::Spawning>,
        },
        Door {
            id: "sofar",
            name: "Sofar",
            place: "Bermuda, the deep Atlantic",
            line: "Two whales finding each other across the deep.",
            at: [sofar::PLACE.0, sofar::PLACE.1],
            tint: [0.74, 0.82, 0.94],
            degree: 8,
            open: rooms::open::<sofar::Sofar>,
        },
    ]
}
