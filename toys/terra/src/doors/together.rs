//! The lights of the toys played with friends by link: those played together (`toy_kit::together`), each on
//! their own phone, and those left for a friend (`toy_kit::gift`); groups of their own, split from places.rs to
//! keep each file short.

use super::Door;
use crate::rooms;

/// Toys friends play together by link, each on their own phone: two groups of eight, to keep each short.
pub(super) fn together() -> Vec<Door> {
    let mut all = together_first();
    all.extend(together_second());
    all
}

/// The first eight (Dec 29-30, 2026): lighthouses, a tide, fireflies, wrens, a whistle, frogs, a reef and
/// whales.
fn together_first() -> Vec<Door> {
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
            museum: lighthouses::museum,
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
            museum: tides::museum,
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
            museum: pteroptyx::museum,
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
            museum: wrens::museum,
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
            museum: silbo::museum,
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
            museum: tungara::museum,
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
            museum: spawning::words::museum,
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
            museum: sofar::words::museum,
        },
    ]
}

/// The second eight (Dec 30-31, 2026): a honeyguide, a herd, a relay, a telegraph, a pod, a colony, a
/// net and a barn.
fn together_second() -> Vec<Door> {
    vec![
        Door {
            id: "honeyguide",
            name: "The Honeyguide",
            place: "Niassa Reserve, Mozambique",
            line: "A bird that leads you to the honey.",
            at: [honeyguide::PLACE.0, honeyguide::PLACE.1],
            tint: [0.96, 0.74, 0.30],
            degree: 1,
            open: rooms::open::<honeyguide::Honeyguide>,
            museum: honeyguide::museum,
        },
        Door {
            id: "muskox",
            name: "The Muskoxen",
            place: "Dovrefjell, Norway",
            line: "A ring of horns against the wolves.",
            at: [muskox::PLACE.0, muskox::PLACE.1],
            tint: [0.80, 0.70, 0.58],
            degree: 3,
            open: rooms::open::<muskox::Muskox>,
            museum: muskox::words::museum,
        },
        Door {
            id: "chasqui",
            name: "Chasqui",
            place: "The Inca road, Cusco to Quito",
            line: "Run the message on, hut to hut.",
            at: [chasqui::PLACE.0, chasqui::PLACE.1],
            tint: [0.94, 0.50, 0.36],
            degree: 5,
            open: rooms::open::<chasqui::Chasqui>,
            museum: chasqui::museum,
        },
        Door {
            id: "chappe",
            name: "The Line",
            place: "Montmartre, Paris",
            line: "Pass the signal tower to tower, Lille to Paris.",
            at: [chappe::PLACE.0, chappe::PLACE.1],
            tint: [0.70, 0.74, 0.96],
            degree: 7,
            open: rooms::open::<chappe::Chappe>,
            museum: chappe::museum::museum,
        },
        Door {
            id: "carousel",
            name: "Carousel",
            place: "Kaldfjorden, Tromsø",
            line: "Orcas herding herring into a ball.",
            at: [carousel::PLACE.0, carousel::PLACE.1],
            tint: [0.86, 0.90, 0.98],
            degree: 2,
            open: rooms::open::<carousel::Carousel>,
            museum: carousel::words::museum,
        },
        Door {
            id: "weavers",
            name: "The Weavers",
            place: "Kgalagadi, Northern Cape",
            line: "One great nest, thatched to keep the night out.",
            at: [weavers::PLACE.0, weavers::PLACE.1],
            tint: [0.90, 0.80, 0.46],
            degree: 4,
            open: rooms::open::<weavers::Weavers>,
            museum: weavers::museum,
        },
        Door {
            id: "seine",
            name: "Seine",
            place: "Keta, Ghana",
            line: "Haul the net in to the song.",
            at: [seine::PLACE.0, seine::PLACE.1],
            tint: [0.40, 0.78, 0.88],
            degree: 6,
            open: rooms::open::<seine::Seine>,
            museum: seine::words::museum,
        },
        Door {
            id: "barnraising",
            name: "Barn Raising",
            place: "Lancaster County, Pennsylvania",
            line: "Raise a barn's frame by many hands.",
            at: [barnraising::PLACE.0, barnraising::PLACE.1],
            tint: [0.90, 0.38, 0.40],
            degree: 8,
            open: rooms::open::<barnraising::Barn>,
            museum: barnraising::words::museum,
        },
    ]
}

/// Toys you leave for a friend: the gift rides in the link.
pub(super) fn gifts() -> Vec<Door> {
    vec![
        Door {
            id: "bottle",
            name: "The Bottle",
            place: "The North Atlantic",
            line: "A bottle drifting for the real days.",
            at: [bottle::PLACE.0, bottle::PLACE.1],
            tint: [0.80, 0.86, 0.92],
            degree: 3,
            museum: bottle::museum,
            open: rooms::open::<bottle::Bottle>,
        },
        Door {
            id: "barrel",
            name: "The Barrel Post",
            place: "Floreana, Galápagos",
            line: "Leave a card; a passing ship takes it.",
            at: [barrel::PLACE.0, barrel::PLACE.1],
            tint: [0.88, 0.64, 0.40],
            degree: 3,
            museum: barrel::museum,
            open: rooms::open::<barrel::Barrel>,
        },
        Door {
            id: "cairn",
            name: "Cairn",
            place: "Cairn Gorm, Scotland",
            line: "Add a stone to the cairn for a friend.",
            at: [cairn::PLACE.0, cairn::PLACE.1],
            tint: [0.70, 0.60, 0.50],
            degree: 5,
            museum: cairn::museum,
            open: rooms::open::<cairn::Cairn>,
        },
    ]
}

/// Games people play, at home where they are played.
pub(super) fn games() -> Vec<Door> {
    let mut all = first_games();
    all.extend(more_games());
    all
}

/// The first games to come, in the order they came.
fn first_games() -> Vec<Door> {
    vec![
        Door {
            id: "go",
            name: "Go",
            place: "Jakkō-ji, Kyoto",
            line: "Slate and shell on kaya, cut from paper and moved by hand.",
            at: [go::PLACE.0, go::PLACE.1],
            tint: [0.90, 0.78, 0.52],
            degree: 5,
            museum: go::museum,
            open: rooms::open::<go::Go>,
        },
        Door {
            id: "shogi",
            name: "Shogi",
            place: "Janjan Yokocho, Osaka",
            line: "Taken pieces fight again, for whoever took them.",
            at: [shogi::PLACE.0, shogi::PLACE.1],
            tint: [0.94, 0.62, 0.30],
            degree: 2,
            museum: shogi::museum,
            open: rooms::open::<shogi::Shogi>,
        },
        Door {
            id: "carrom",
            name: "Carrom",
            place: "Cherian Nagar Carrom Club, Chennai",
            line: "Flick the striker. Pocket your nine, then cover the queen.",
            at: [carrom::PLACE.0, carrom::PLACE.1],
            tint: [0.96, 0.36, 0.52],
            degree: 4,
            museum: carrom::museum,
            open: rooms::open::<carrom::Carrom>,
        },
        Door {
            id: "beigoma",
            name: "Beigoma",
            place: "Beigoma museum, Kawaguchi",
            line: "Wind the cord and throw. Knock their top off the canvas.",
            at: [beigoma::PLACE.0, beigoma::PLACE.1],
            tint: [0.86, 0.60, 0.32],
            degree: 2,
            museum: beigoma::museum,
            open: rooms::open::<beigoma::Beigoma>,
        },
        Door {
            id: "chess",
            name: "Chess at Uig",
            place: "Uig, Isle of Lewis",
            line: "The Lewis chessmen, back on a board by the sea.",
            at: [chess::PLACE.0, chess::PLACE.1],
            tint: [0.93, 0.86, 0.70],
            degree: 1,
            museum: chess::museum,
            open: rooms::open::<chess::Chess>,
        },
        Door {
            id: "nardi",
            name: "Nardi",
            place: "Old Tbilisi, Georgia",
            line: "Dice in the box, under the tavern lamp.",
            at: [nardi::PLACE.0, nardi::PLACE.1],
            tint: [0.88, 0.32, 0.22],
            degree: 5,
            museum: nardi::museum,
            open: rooms::open::<nardi::Nardi>,
        },
    ]
}

/// The games that came after them.
fn more_games() -> Vec<Door> {
    vec![
        Door {
            id: "oware",
            name: "Oware",
            place: "Kumasi, Ghana",
            line: "Seeds sown round the houses, printed on the cloth.",
            at: [oware::PLACE.0, oware::PLACE.1],
            tint: [0.80, 0.52, 0.28],
            degree: 3,
            museum: oware::museum,
            open: rooms::open::<oware::Oware>,
        },
        Door {
            id: "xiangqi",
            name: "Xiangqi",
            place: "Temple of Heaven, Beijing",
            line: "Hide figures behind the lamp, in the Long Corridor.",
            at: [xiangqi::PLACE.0, xiangqi::PLACE.1],
            tint: [0.96, 0.70, 0.34],
            degree: 8,
            museum: xiangqi::museum,
            open: rooms::open::<xiangqi::Xiangqi>,
        },
        Door {
            id: "ur",
            name: "The Royal Game of Ur",
            place: "the Royal Cemetery, Ur",
            line: "Shell and lapis; the score rolled out in wet clay by a seal.",
            at: [ur::PLACE.0, ur::PLACE.1],
            tint: [0.92, 0.72, 0.46],
            degree: 5,
            museum: ur::museum,
            open: rooms::open::<ur::Ur>,
        },
        Door {
            id: "checkers",
            name: "Checkers",
            place: "Vine City, Atlanta",
            line: "Soda caps slapped on plywood, cut in linoleum.",
            at: [checkers::PLACE.0, checkers::PLACE.1],
            tint: [0.93, 0.89, 0.80],
            degree: 2,
            museum: checkers::museum,
            open: rooms::open::<checkers::Checkers>,
        },
        Door {
            id: "dominoes",
            name: "Dominoes",
            place: "Centro Habana, Havana",
            line: "Dominoes on a street table.",
            at: [dominoes::PLACE.0, dominoes::PLACE.1],
            tint: [0.96, 0.62, 0.30],
            degree: 3,
            museum: dominoes::museum::exhibits,
            open: rooms::open::<dominoes::Dominoes>,
        },
        Door {
            id: "terni",
            name: "Three in a Row",
            place: "Basilica Julia, Rome",
            line: "A game cut into the marble steps.",
            at: [terni::PLACE.0, terni::PLACE.1],
            tint: [0.86, 0.82, 0.72],
            degree: 5,
            museum: terni::museum,
            open: rooms::open::<terni::Terni>,
        },
    ]
}
