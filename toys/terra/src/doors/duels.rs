//! The two-player duels' lights (Dec 2026): two people on one phone, a half each.

use super::Door;
use crate::rooms;

/// The first five duels.
pub(super) fn first() -> Vec<Door> {
    vec![
        Door {
            id: "kites",
            name: "Kites",
            place: "Ahmedabad, India",
            line: "Kite lines coated in glass, sawing at each other.",
            at: [kites::PLACE.0, kites::PLACE.1],
            tint: [0.98, 0.52, 0.30],
            degree: 2,
            open: rooms::open::<kites::Kites>,
            museum: kites::words::museum,
        },
        Door {
            id: "bowers",
            name: "Bowers",
            place: "Bunya Mountains, Australia",
            line: "Bowerbirds, stealing each other's blue.",
            at: [bowers::PLACE.0, bowers::PLACE.1],
            tint: [0.32, 0.46, 0.96],
            degree: 5,
            open: rooms::open::<bowers::Bowers>,
            museum: bowers::museum,
        },
        Door {
            id: "rut",
            name: "The Rut",
            place: "Rùm, Scotland",
            line: "Two stags roar, then lock antlers.",
            at: [rut::PLACE.0, rut::PLACE.1],
            tint: [0.78, 0.38, 0.26],
            degree: 0,
            open: rooms::open::<rut::Rut>,
            museum: rut::museum,
        },
        Door {
            id: "lyrebirds",
            name: "Lyrebirds",
            place: "Sherbrooke Forest, Australia",
            line: "A bird that sings every other bird's song.",
            at: [lyrebirds::PLACE.0, lyrebirds::PLACE.1],
            tint: [0.74, 0.62, 0.46],
            degree: 7,
            open: rooms::open::<lyrebirds::Lyrebirds>,
            museum: lyrebirds::museum,
        },
        Door {
            id: "dungbeetles",
            name: "Dung Beetles",
            place: "Vryburg, South Africa",
            line: "Beetles rolling straight by the Milky Way.",
            at: [dungbeetles::PLACE.0, dungbeetles::PLACE.1],
            tint: [0.86, 0.80, 0.56],
            degree: 3,
            open: rooms::open::<dungbeetles::DungBeetles>,
            museum: dungbeetles::museum,
        },
    ]
}

/// The second five duels.
pub(super) fn second() -> Vec<Door> {
    vec![
        Door {
            id: "otters",
            name: "Otters",
            place: "Elkhorn Slough, California",
            line: "Otters cracking shells on their chests.",
            at: [otters::PLACE.0, otters::PLACE.1],
            tint: [0.60, 0.48, 0.36],
            degree: 6,
            open: rooms::open::<otters::Otters>,
            museum: otters::museum,
        },
        Door {
            id: "rams",
            name: "Rams",
            place: "Ram Mountain, Alberta",
            line: "Bighorns meeting head on.",
            at: [rams::PLACE.0, rams::PLACE.1],
            tint: [0.82, 0.70, 0.52],
            degree: 1,
            open: rooms::open::<rams::Rams>,
            museum: rams::museum::labels,
        },
        Door {
            id: "sheepdogs",
            name: "Sheepdogs",
            place: "Bala, Wales",
            line: "Dogs sending a flock into the pen.",
            at: [sheepdogs::PLACE.0, sheepdogs::PLACE.1],
            tint: [0.92, 0.92, 0.86],
            degree: 4,
            open: rooms::open::<sheepdogs::Sheepdogs>,
            museum: sheepdogs::museum,
        },
        Door {
            id: "giraffes",
            name: "Necking",
            place: "Maasai Mara, Kenya",
            line: "Giraffe bulls swinging their necks.",
            at: [giraffes::PLACE.0, giraffes::PLACE.1],
            tint: [0.97, 0.76, 0.12],
            degree: 8,
            open: rooms::open::<giraffes::Giraffes>,
            museum: giraffes::museum,
        },
        Door {
            id: "mudskippers",
            name: "Mudskippers",
            place: "Kuala Selangor, Malaysia",
            line: "Fish leaping to hold the mud.",
            at: [mudskippers::PLACE.0, mudskippers::PLACE.1],
            tint: [0.56, 0.66, 0.52],
            degree: 9,
            open: rooms::open::<mudskippers::Mudskippers>,
            museum: mudskippers::museum,
        },
    ]
}
