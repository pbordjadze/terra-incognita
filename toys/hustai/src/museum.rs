//! The museum card's wall labels: the film the look follows, the sound's voice, the real thing, the place.
//! Every link was fetched first (`SOURCES.md`).

use toy_kit::info::Exhibit;

pub fn labels() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Two Friends (Хоёр найз)",
            "Ts. Zandraa, Mongol Kino, Ulaanbaatar, 1962–63",
            "Mongolia's first animated film. Figures sculpted in clay, moved by hand, photographed a frame at a time.",
        ).at(106.92, 47.92)
        .see("Read about it at Montsame", "https://montsame.mn/mn/read/211565"),
        Exhibit::sound(
            "The morin khuur",
            "The horse-head fiddle of the Mongolian steppe",
            "Two strings of horsehair under a horsehair bow. Here it plays the stallion's gallop on a film's sound track.",
        ).at(106.92, 47.92)
        .see(
            "Read UNESCO's page",
            "https://ich.unesco.org/en/RL/traditional-music-of-the-morin-khuur-00068",
        ),
        Exhibit::real(
            "Wolves at Hustai",
            "Foundation for the Preservation and Protection of the Przewalski Horse",
            "Foals are most at risk in their first week. The stallion and mares stand round them in a ring.",
        ).here()
        .see(
            "Read the foundation's page",
            "https://przewalskihorse.nl/unique-but-why/wolves/",
        ),
        Exhibit::place(
            "Hustai National Park, Mongolia",
            "About 100 km west of Ulaanbaatar",
            "Sixteen takhi came home here on 5 June 1992. More than 330 live here now.",
        )
        .see("Visit the park's site", "https://www.hustai.mn/"),
    ]
}
