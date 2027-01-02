//! The museum card's four wall labels (`Toy::museum`): every link fetched on December 28, 2026.

use toy_kit::info::Exhibit;

pub fn labels() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Physics of Sorrow",
            "Theodore Ushev, National Film Board of Canada, Montreal, 2019",
            "Hot beeswax and pigment painted fast on a heated plate, melted with a heat gun and painted again for the next frame.",
        ).at(-73.57, 45.50)
        .see("Watch it at the NFB", "https://www.nfb.ca/film/physics-of-sorrow/"),
        Exhibit::sound(
            "Every sound its own thing",
            "Olivier Calvert's sound design, NFB, 2019",
            "Made sounds, close and real, under the film's records. Here each howl is made live, on the phone of the wolf that howls it.",
        ).at(-73.57, 45.50)
        .see("Read the film's credits", "https://mediaspace.nfb.ca/epk/the-physics-of-sorrow/"),
        Exhibit::real(
            "The chorus howl",
            "F. H. Harrington, Minnesota, 1989",
            "A pair of wolves sounded no different from a big pack with pups. Their bending howls may make a few sound like many.",
        ).at(-92.0, 47.9)
        .see(
            "Read the study",
            "https://bioacoustics.info/article/chorus-howling-wolves-acoustic-structure-pack-size-and-beau-geste-effect",
        ),
        Exhibit::place(
            "Algonquin Provincial Park, Ontario",
            "Highway 60, an August night",
            "The public howls ran from 1963 until 2022. The wolves are still there: a still night by a lake, and listen.",
        )
        .see("Read the howls' history", "https://algonquinpark.on.ca/visit/programs/wolf-howls.php"),
    ]
}
