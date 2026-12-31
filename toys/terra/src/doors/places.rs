//! Where Terra's lights are: one line for each toy it holds.

use super::Door;
use crate::rooms;

/// Every toy Terra holds, one entry each. A new toy: its crate in Cargo.toml, its entry here (its name, where
/// it is and one line for its postcard, where it opens, its colour, its note, its museum card: `<toy>::museum`,
/// every label of which says where it comes from), and its name in
/// tools/toys/terra/manifest.py. That is all: every light is the same plain light of its colour.
pub fn doors() -> Vec<Door> {
    let mut all = globes();
    all.extend(scenes());
    all.extend(ground_scenes());
    all.extend(homages());
    all.extend(far_places());
    all.extend(senses());
    all.extend(earth_and_people());
    all.extend(sky_and_water());
    all.extend(small_and_night());
    all.extend(night_homages());
    all.extend(cold_places());
    all.extend(caucasus_and_iran());
    all.extend(tropics());
    all.extend(africa_and_the_hum());
    all.extend(deserts_and_rain());
    all.extend(fire_and_reef());
    all.extend(gifts());
    all.extend(reflex_games());
    // (a study of the Earth crowded, for the headless check only: `crowd.rs`)
    let study = super::crowd::doors(&all[1]);
    all.extend(study);
    all.extend(lakes_and_ice());
    all.extend(herds_and_falls());
    all.extend(rain_and_sea());
    all.extend(trees_and_ice());
    all
}

/// The toys with a globe of their own.
fn globes() -> Vec<Door> {
    vec![Door {
        id: "fireflies",
        name: "Elkmont",
        place: "Great Smoky Mountains, Tennessee",
        line: "Fireflies that flash together, all at once.",
        at: [elkmont::PLACE.0, elkmont::PLACE.1],
        tint: [0.62, 0.92, 0.36],
        degree: 6,
        open: rooms::open::<elkmont::Elkmont>,
        museum: elkmont::museum,
    }]
}

/// The scenes' lights.
fn scenes() -> Vec<Door> {
    vec![
        Door {
            id: "murmuration",
            name: "Murmuration",
            place: "Somerset Levels, England",
            line: "Starlings at dusk, thousands turning as one.",
            at: [murmuration::PLACE.0, murmuration::PLACE.1],
            tint: [0.93, 0.58, 0.42],
            degree: 4,
            open: rooms::open::<murmuration::Murmuration>,
            museum: murmuration::museum::labels,
        },
        Door {
            id: "meander",
            name: "Meander",
            place: "Río Beni, Bolivia",
            line: "A river that wanders, and cuts off its own bends.",
            at: [-67.03, -12.97],
            tint: [0.30, 0.52, 0.62],
            degree: 7,
            open: rooms::open::<meander::Meander>,
            museum: meander::museum::labels,
        },
        Door {
            id: "throats",
            name: "Throats",
            place: "Near Los Banos, California",
            line: "Lizards playing rock, paper, scissors with their colours.",
            at: [-120.85, 37.06],
            tint: [0.93, 0.62, 0.30],
            degree: 5,
            open: rooms::open::<throats::Throats>,
            museum: throats::museum,
        },
        Door {
            id: "bats",
            name: "Bats",
            place: "Bracken Cave, Texas",
            line: "Millions of bats leaving the cave at dusk.",
            at: [-98.35, 29.69],
            tint: [0.94, 0.56, 0.36],
            degree: 1,
            open: rooms::open::<bats::Bats>,
            museum: bats::museum,
        },
        Door {
            id: "huddle",
            name: "Huddle",
            place: "Atka Bay, Antarctica",
            line: "Emperor penguins sharing the warmth in a winter wind.",
            at: [-8.25, -70.65],
            tint: [0.72, 0.78, 0.98],
            degree: 8,
            open: rooms::open::<huddle::Huddle>,
            museum: huddle::museum,
        },
        Door {
            id: "wave",
            name: "The Wave",
            place: "Estadio Azteca, Mexico City",
            line: "A Mexican wave, if enough people stand.",
            at: [-99.15, 19.30],
            tint: [1.0, 0.86, 0.62],
            degree: -1,
            open: rooms::open::<wave::Wave>,
            museum: wave::museum,
        },
        Door {
            id: "frost",
            name: "Frost",
            place: "Oymyakon, Siberia",
            line: "Frost growing on a cabin window at fifty below.",
            at: [142.79, 63.46],
            tint: [0.22, 0.42, 0.78],
            degree: 9,
            open: rooms::open::<frost::Frost>,
            museum: frost::museum::labels,
        },
    ]
}

/// The scenes whose rule runs on the ground (and Pando's grove), split from `scenes` to keep each short.
fn ground_scenes() -> Vec<Door> {
    vec![
        Door {
            id: "catatumbo",
            name: "Catatumbo",
            place: "Lake Maracaibo, Venezuela",
            line: "Lightning, almost every night, in the same place.",
            at: [catatumbo::PLACE.0, catatumbo::PLACE.1],
            tint: [0.70, 0.62, 1.0],
            degree: 1,
            open: rooms::open::<catatumbo::Catatumbo>,
            museum: catatumbo::museum,
        },
        Door {
            id: "bubblers",
            name: "Bubblers",
            place: "Phuket, Thailand",
            line: "Crabs drawing starbursts of sand at low tide.",
            at: [bubblers::PLACE.0, bubblers::PLACE.1],
            tint: [0.90, 0.80, 0.62],
            degree: 8,
            open: rooms::open::<bubblers::Bubblers>,
            museum: bubblers::museum,
        },
        Door {
            id: "bore",
            name: "The Silver Dragon",
            place: "Yanguan, Qiantang River, China",
            line: "The tide comes up the river as one wave.",
            at: [bore::PLACE.0, bore::PLACE.1],
            tint: [0.82, 0.86, 0.90],
            degree: -1,
            open: rooms::open::<bore::Bore>,
            museum: bore::museum,
        },
        Door {
            id: "pando",
            name: "Pando",
            place: "Fish Lake, Utah",
            line: "Forty thousand trunks, and one tree.",
            at: [pando::PLACE.0, pando::PLACE.1],
            tint: [0.96, 0.70, 0.18],
            degree: 4,
            open: rooms::open::<pando::Pando>,
            museum: pando::museum,
        },
        Door {
            id: "hoh",
            name: "Hoh",
            place: "Hoh Rain Forest, Washington",
            line: "Trees that grow in rows along fallen logs.",
            at: [hoh::PLACE.0, hoh::PLACE.1],
            tint: [0.52, 0.80, 0.40],
            degree: 6,
            open: rooms::open::<hoh::Hoh>,
            museum: hoh::museum,
        },
        Door {
            id: "scramble",
            name: "The Scramble",
            place: "Shibuya Crossing, Tokyo",
            line: "Crowds from every corner sort themselves into lanes.",
            at: [scramble::PLACE.0, scramble::PLACE.1],
            tint: [0.88, 0.32, 0.24],
            degree: 3,
            open: rooms::open::<scramble::Scramble>,
            museum: scramble::museum,
        },
        Door {
            id: "monarchs",
            name: "The Monarchs",
            place: "El Rosario, Michoacán, Mexico",
            line: "Millions of monarchs in the firs, waiting for the sun.",
            at: [monarchs::PLACE.0, monarchs::PLACE.1],
            tint: [0.98, 0.55, 0.12],
            degree: 3,
            open: rooms::open::<monarchs::Monarchs>,
            museum: monarchs::museum,
        },
    ]
}

/// The scenes made in homage to the owner's other apps: Mosquito Bay, after Paint by Moonlight (in its colours,
/// and the moon its rule).
fn homages() -> Vec<Door> {
    vec![Door {
        id: "biobay",
        name: "Mosquito Bay",
        place: "Vieques, Puerto Rico",
        line: "Water that glows blue wherever it is stirred.",
        at: [biobay::PLACE.0, biobay::PLACE.1],
        tint: [0.42, 0.78, 1.0],
        degree: 10,
        open: rooms::open::<biobay::MosquitoBay>,
        museum: biobay::museum,
    }]
}

/// The toys made for the map's empty stretches (Nov 17): South Asia and southern Africa.
fn far_places() -> Vec<Door> {
    vec![
        Door {
            id: "shimmering",
            name: "Shimmering",
            place: "Chitwan, Nepal",
            line: "Giant honeybees ripple a wave to chase off a hornet.",
            at: [shimmering::PLACE.0, shimmering::PLACE.1],
            tint: [0.95, 0.70, 0.25],
            degree: 7,
            open: rooms::open::<shimmering::Shimmering>,
            museum: shimmering::museum,
        },
        Door {
            id: "sardines",
            name: "The Sardine Run",
            place: "Port St Johns, Wild Coast, South Africa",
            line: "A ball of sardines, and dolphins and gannets closing in.",
            at: [sardines::PLACE.0, sardines::PLACE.1],
            tint: [0.98, 0.76, 0.42],
            degree: 3,
            open: rooms::open::<sardines::Sardines>,
            museum: sardines::museum,
        },
    ]
}

/// The toys built on one thing the phone feels (Nov 18): the compass, the tilt, a shake.
fn senses() -> Vec<Door> {
    vec![
        Door {
            id: "marsh",
            name: "Magnet Marsh",
            place: "Woods Hole, Massachusetts",
            line: "Bacteria that steer by the Earth's magnetic field.",
            at: [marsh::PLACE.0, marsh::PLACE.1],
            tint: [0.62, 0.82, 1.0],
            degree: 5,
            open: rooms::open::<marsh::MagnetMarsh>,
            museum: marsh::museum,
        },
        Door {
            id: "delta",
            name: "The Delta",
            place: "Okavango Delta, Botswana",
            line: "A flood on land so flat a tilt decides its way.",
            at: [delta::PLACE.0, delta::PLACE.1],
            tint: [0.36, 0.62, 0.30],
            degree: 1,
            open: rooms::open::<delta::Delta>,
            museum: delta::museum,
        },
        Door {
            id: "quake",
            name: "The Quake",
            place: "Los Angeles, California",
            line: "Hold to tear a fault under the city: longer, bigger.",
            at: [quake::PLACE.0, quake::PLACE.1],
            tint: [0.25, 0.88, 0.60],
            degree: 2,
            open: rooms::open::<quake::Quake>,
            museum: quake::museum,
        },
    ]
}

/// Night toys after Paint by Moonlight (Nov 30).
fn night_homages() -> Vec<Door> {
    vec![
        Door {
            id: "moonbow",
            name: "Moonbow",
            place: "Victoria Falls, Zambia",
            line: "A rainbow by moonlight, white until you hold.",
            at: [moonbow::PLACE.0, moonbow::PLACE.1],
            tint: [0.86, 0.84, 0.96],
            degree: 3,
            open: rooms::open::<moonbow::Moonbow>,
            museum: moonbow::museum,
        },
        Door {
            id: "victoria",
            name: "Victoria",
            place: "Lago Janauari, Amazonas, Brazil",
            line: "Giant lilies open white, then pink, for their beetles.",
            at: [victoria::PLACE.0, victoria::PLACE.1],
            tint: [0.96, 0.78, 0.86],
            degree: 4,
            open: rooms::open::<victoria::Victoria>,
            museum: victoria::museum,
        },
        Door {
            id: "grunion",
            name: "Grunion Run",
            place: "Cabrillo Beach, California",
            line: "Silver fish spawn on the sand after the full-moon tide.",
            at: [grunion::PLACE.0, grunion::PLACE.1],
            tint: [0.78, 0.82, 0.90],
            degree: 0,
            open: rooms::open::<grunion::Grunion>,
            museum: grunion::museum,
        },
        Door {
            id: "hatchlings",
            name: "Hatchlings",
            place: "Tortuguero, Costa Rica",
            line: "Baby turtles crawl to the brightest sky.",
            at: [hatchlings::PLACE.0, hatchlings::PLACE.1],
            tint: [0.79, 0.64, 0.29],
            degree: 1,
            open: rooms::open::<hatchlings::Hatchlings>,
            museum: hatchlings::museum,
        },
    ]
}

/// Batch two (Nov 30, 2026): the earth, plants and people.
fn earth_and_people() -> Vec<Door> {
    vec![
        Door {
            id: "strokkur",
            name: "Strokkur",
            place: "Geysir, Iceland",
            line: "A geyser that boils over again and again.",
            at: [strokkur::PLACE.0, strokkur::PLACE.1],
            tint: [0.36, 0.78, 0.86],
            degree: 4,
            open: rooms::open::<strokkur::Strokkur>,
            museum: strokkur::museum,
        },
        Door {
            id: "flytrap",
            name: "Flytraps",
            place: "Green Swamp, North Carolina",
            line: "Touch a trap's hairs twice and it snaps.",
            at: [flytrap::PLACE.0, flytrap::PLACE.1],
            tint: [0.80, 0.22, 0.24],
            degree: 7,
            open: rooms::open::<flytrap::Flytrap>,
            museum: flytrap::museum::labels,
        },
        Door {
            id: "lanterns",
            name: "Sky Lanterns",
            place: "Pingxi, Taiwan",
            line: "Hold a lantern until the hot air lifts it.",
            at: [lanterns::PLACE.0, lanterns::PLACE.1],
            tint: [0.98, 0.70, 0.30],
            degree: 9,
            open: rooms::open::<lanterns::Lanterns>,
            museum: lanterns::museum,
        },
        Door {
            id: "acquaalta",
            name: "Acqua Alta",
            place: "Piazza San Marco, Venice",
            line: "Hold to blow the sirocco and the sea comes in.",
            at: [acquaalta::PLACE.0, acquaalta::PLACE.1],
            tint: [0.30, 0.42, 0.85],
            degree: 1,
            open: rooms::open::<acquaalta::Acqua>,
            museum: acquaalta::museum,
        },
    ]
}

/// Sky, water and animals (Nov 30): an aurora, a maelstrom, a mayfly swarm, a roll cloud.
fn sky_and_water() -> Vec<Door> {
    vec![
        Door {
            id: "aurora",
            name: "The Lights",
            place: "Yellowknife, Northwest Territories",
            line: "Northern lights in a substorm; swipe up for solar wind.",
            at: [aurora::PLACE.0, aurora::PLACE.1],
            tint: [0.36, 1.0, 0.63],
            degree: 9,
            open: rooms::open::<aurora::Aurora>,
            museum: aurora::museum,
        },
        Door {
            id: "maelstrom",
            name: "Saltstraumen",
            place: "Saltstraumen, near Bodø, Norway",
            line: "The strongest tidal current rolls up into whirlpools.",
            at: [maelstrom::PLACE.0, maelstrom::PLACE.1],
            tint: [0.55, 0.78, 0.74],
            degree: 3,
            open: rooms::open::<maelstrom::Maelstrom>,
            museum: maelstrom::museum,
        },
        Door {
            id: "mayflies",
            name: "Tisza Blooming",
            place: "Nagykörű, Hungary",
            line: "One June evening, a river blooms and dies.",
            at: [mayflies::PLACE.0, mayflies::PLACE.1],
            tint: [0.95, 0.93, 0.88],
            degree: 6,
            open: rooms::open::<mayflies::Mayflies>,
            museum: mayflies::museum,
        },
        Door {
            id: "rollcloud",
            name: "Morning Glory",
            place: "Burketown, Queensland",
            line: "A roll cloud a thousand km long; fly a glider on its lift.",
            at: [rollcloud::PLACE.0, rollcloud::PLACE.1],
            tint: [0.95, 0.71, 0.55],
            degree: 0,
            open: rooms::open::<rollcloud::RollCloud>,
            museum: rollcloud::museum,
        },
    ]
}

/// Batch four (Nov 30): things under a lens and lights at night.
fn small_and_night() -> Vec<Door> {
    vec![
        Door {
            id: "waterbears",
            name: "Water Bears",
            place: "Sapporo, Japan",
            line: "Dry the moss and they curl up; water wakes them.",
            at: [waterbears::PLACE.0, waterbears::PLACE.1],
            tint: [0.88, 0.86, 0.78],
            degree: 4,
            open: rooms::open::<waterbears::WaterBears>,
            museum: waterbears::museum,
        },
        Door {
            id: "glowworms",
            name: "Waitomo",
            place: "Waitomo Caves, New Zealand",
            line: "A cave roof of glowworms that go dark at a sound.",
            at: [glowworms::PLACE.0, glowworms::PLACE.1],
            tint: [0.30, 0.85, 0.85],
            degree: 6,
            open: rooms::open::<glowworms::Waitomo>,
            museum: glowworms::museum,
        },
        Door {
            id: "pillars",
            name: "Light Pillars",
            place: "Hakodate, Japan",
            line: "Ice crystals stand columns of light over squid boats.",
            at: [pillars::PLACE.0, pillars::PLACE.1],
            tint: [0.80, 0.84, 0.95],
            degree: 1,
            open: rooms::open::<pillars::LightPillars>,
            museum: pillars::museum,
        },
        Door {
            id: "skyglow",
            name: "Dark Sky",
            place: "Flagstaff, Arizona",
            line: "Put the town's lights out and the Milky Way comes back.",
            at: [skyglow::PLACE.0, skyglow::PLACE.1],
            tint: [0.95, 0.66, 0.30],
            degree: 3,
            open: rooms::open::<skyglow::Skyglow>,
            museum: skyglow::museum,
        },
    ]
}

/// Cold and high places (Nov 30).
fn cold_places() -> Vec<Door> {
    vec![
        Door {
            id: "singingice",
            name: "Singing Ice",
            place: "Lake Baikal, Siberia",
            line: "Black ice that sings when a stone skips.",
            at: [singingice::PLACE.0, singingice::PLACE.1],
            tint: [0.78, 0.86, 0.95],
            degree: 4,
            open: rooms::open::<singingice::SingingIce>,
            museum: singingice::museum,
        },
        Door {
            id: "brocken",
            name: "The Brocken Spectre",
            place: "The Brocken, Harz, Germany",
            line: "Your shadow, a giant in the mist, with a glory round its head.",
            at: [brocken::PLACE.0, brocken::PLACE.1],
            tint: [0.95, 0.80, 0.55],
            degree: 3,
            open: rooms::open::<brocken::Brocken>,
            museum: brocken::museum,
        },
        Door {
            id: "uyuni",
            name: "Uyuni",
            place: "Salar de Uyuni, Bolivia",
            line: "A salt flat after rain: the largest mirror on Earth.",
            at: [uyuni::PLACE.0, uyuni::PLACE.1],
            tint: [0.55, 0.72, 1.0],
            degree: 7,
            open: rooms::open::<uyuni::Uyuni>,
            museum: uyuni::museum,
        },
        Door {
            id: "calving",
            name: "Calving",
            place: "Ilulissat Icefjord, Greenland",
            line: "The fastest glacier on Earth, breaking into the sea.",
            at: [calving::PLACE.0, calving::PLACE.1],
            tint: [0.85, 0.93, 1.0],
            degree: 0,
            open: rooms::open::<calving::Calving>,
            museum: calving::museum,
        },
    ]
}

/// Batch eight (Nov 30): the Caucasus and Iran.
fn caucasus_and_iran() -> Vec<Door> {
    vec![
        Door {
            id: "batumi",
            name: "Batumi",
            place: "Adjara, Georgia",
            line: "A million raptors circling up warm air each autumn.",
            at: [batumi::PLACE.0, batumi::PLACE.1],
            tint: [0.86, 0.86, 0.84],
            degree: 5,
            open: rooms::open::<batumi::Batumi>,
            museum: batumi::museum::labels,
        },
        Door {
            id: "ararat",
            name: "Ararat",
            place: "Yerevan, Armenia",
            line: "Clouds that stand still while the wind blows through.",
            at: [ararat::PLACE.0, ararat::PLACE.1],
            tint: [0.98, 0.86, 0.72],
            degree: 3,
            open: rooms::open::<ararat::Ararat>,
            museum: ararat::museum,
        },
        Door {
            id: "lokbatan",
            name: "Lökbatan",
            place: "Absheron, Azerbaijan",
            line: "Mud volcanoes that burp gas, and sometimes burn.",
            at: [lokbatan::PLACE.0, lokbatan::PLACE.1],
            tint: [0.78, 0.74, 0.66],
            degree: 0,
            open: rooms::open::<lokbatan::Lokbatan>,
            museum: lokbatan::museum,
        },
        Door {
            id: "minarets",
            name: "The Shaking Minarets",
            place: "Isfahan, Iran",
            line: "Rock one minaret and the other starts to sway.",
            at: [minarets::PLACE.0, minarets::PLACE.1],
            tint: [0.40, 0.78, 0.86],
            degree: 8,
            open: rooms::open::<minarets::Minarets>,
            museum: minarets::museum,
        },
    ]
}

/// The tropics and islands (Nov 30): lava, a jellyfish lake, a monsoon cliff, a rainforest trail.
fn tropics() -> Vec<Door> {
    vec![
        Door {
            id: "pahoehoe",
            name: "Pāhoehoe",
            place: "Kalapana, Hawaiʻi",
            line: "Lava creeping to the sea in glowing toes.",
            at: [pahoehoe::PLACE.0, pahoehoe::PLACE.1],
            tint: [1.0, 0.42, 0.12],
            degree: 3,
            open: rooms::open::<pahoehoe::Pahoehoe>,
            museum: pahoehoe::museum,
        },
        Door {
            id: "jellylake",
            name: "Jellyfish Lake",
            place: "Eil Malk, Palau",
            line: "Golden jellyfish that follow the sun across a lake.",
            at: [jellylake::PLACE.0, jellylake::PLACE.1],
            tint: [0.98, 0.78, 0.30],
            degree: 8,
            open: rooms::open::<jellylake::JellyfishLake>,
            museum: jellylake::museum,
        },
        Door {
            id: "naneghat",
            name: "Naneghat",
            place: "Western Ghats, India",
            line: "A monsoon wind that blows the waterfall back up.",
            at: [naneghat::PLACE.0, naneghat::PLACE.1],
            tint: [0.80, 0.88, 0.92],
            degree: 6,
            open: rooms::open::<naneghat::Naneghat>,
            museum: naneghat::museum,
        },
        Door {
            id: "leafcutters",
            name: "Leafcutters",
            place: "La Selva, Costa Rica",
            line: "Ants carrying leaves home to the fungus they farm.",
            at: [leafcutters::PLACE.0, leafcutters::PLACE.1],
            tint: [0.45, 0.80, 0.30],
            degree: 4,
            open: rooms::open::<leafcutters::Leafcutters>,
            museum: leafcutters::museum,
        },
    ]
}

/// Batch nine: the places the globe left empty.
fn africa_and_the_hum() -> Vec<Door> {
    vec![Door {
        id: "schumann",
        name: "Schumann",
        place: "Kifuka, DR Congo",
        line: "The whole Earth, ringing like a bell.",
        at: [schumann::PLACE.0, schumann::PLACE.1],
        tint: [0.98, 0.42, 0.86],
        degree: 2,
        open: rooms::open::<schumann::Schumann>,
        museum: schumann::museum,
    }]
}

/// Sun, rain and drying water, in the dry heart of four continents.
fn deserts_and_rain() -> Vec<Door> {
    vec![
        Door {
            id: "gates",
            name: "The Gates",
            place: "Lalibela, Ethiopia",
            line: "The sun, stepping through its gates.",
            at: [gates::PLACE.0, gates::PLACE.1],
            tint: [0.96, 0.72, 0.34],
            degree: 0,
            museum: gates::museum,
            open: rooms::open::<gates::Gates>,
        },
        Door {
            id: "atacama",
            name: "Atacama",
            place: "Atacama Desert, Chile",
            line: "The driest desert, in flower.",
            at: [atacama::PLACE.0, atacama::PLACE.1],
            tint: [0.92, 0.46, 0.70],
            degree: 3,
            museum: atacama::museum,
            open: rooms::open::<atacama::Atacama>,
        },
        Door {
            id: "aral",
            name: "The Aral Sea",
            place: "Moynaq, Uzbekistan",
            line: "A sea, drained away.",
            at: [aral::PLACE.0, aral::PLACE.1],
            tint: [0.44, 0.74, 0.80],
            degree: 5,
            museum: aral::museum,
            open: rooms::open::<aral::Aral>,
        },
        Door {
            id: "uluru",
            name: "Uluṟu",
            place: "Uluṟu, Australia",
            line: "Rain, falling off the rock.",
            at: [uluru::PLACE.0, uluru::PLACE.1],
            tint: [0.86, 0.40, 0.24],
            degree: 7,
            museum: uluru::museum,
            open: rooms::open::<uluru::Uluru>,
        },
    ]
}

/// Fire, flood, forest and reef, in the tropics the globe left dark.
fn fire_and_reef() -> Vec<Door> {
    vec![
        Door {
            id: "floods",
            name: "The Floods",
            place: "Niamey, Niger",
            line: "The Niger, rising into the streets.",
            at: [floods::PLACE.0, floods::PLACE.1],
            tint: [0.40, 0.62, 0.92],
            degree: 2,
            museum: floods::museum,
            open: rooms::open::<floods::Floods>,
        },
        Door {
            id: "ijen",
            name: "Ijen",
            place: "Kawah Ijen, Java",
            line: "Fire that burns blue.",
            at: [ijen::PLACE.0, ijen::PLACE.1],
            tint: [0.36, 0.56, 1.00],
            degree: 4,
            museum: ijen::museum,
            open: rooms::open::<ijen::Ijen>,
        },
        Door {
            id: "paradise",
            name: "Paradise",
            place: "Tari, Papua New Guinea",
            line: "A bird of paradise, dancing.",
            at: [paradise::PLACE.0, paradise::PLACE.1],
            tint: [0.74, 0.90, 0.30],
            degree: 6,
            museum: paradise::museum,
            open: rooms::open::<paradise::Paradise>,
        },
        Door {
            id: "fakarava",
            name: "Fakarava",
            place: "Fakarava, French Polynesia",
            line: "Groupers spawn. Sharks wait.",
            at: [fakarava::PLACE.0, fakarava::PLACE.1],
            tint: [0.30, 0.86, 0.78],
            degree: 8,
            museum: fakarava::museum,
            open: rooms::open::<fakarava::Fakarava>,
        },
    ]
}

/// Toys you leave for a friend: the gift rides in the link.
fn gifts() -> Vec<Door> {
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
    ]
}

/// The one-player games of timing and aim.
fn reflex_games() -> Vec<Door> {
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
    ]
}

/// Lakes, ice and the far south, where the globe had no light.
fn lakes_and_ice() -> Vec<Door> {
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
fn herds_and_falls() -> Vec<Door> {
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
fn rain_and_sea() -> Vec<Door> {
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
fn trees_and_ice() -> Vec<Door> {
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
