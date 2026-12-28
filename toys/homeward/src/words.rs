//! The toy's words: the rules page and the museum's labels (SOURCES.md holds what each rests on).

use toy_kit::info::{self, Exhibit};

pub fn rules() -> info::Rules {
    info::Rules::new(
        &[
            "On the salt pan by Maharès, in Tunisia, a desert ant wanders far from its nest for food. Nothing on the salt marks the way.",
            "How does it get home? It counts its steps and keeps its bearing by the sky, then runs straight back and searches in loops where it ends.",
            "The rules are above. Before it runs, point the way home: turn the phone, or drag. Then pass the phone; each sign is a player's guess.",
        ],
        "",
    )
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "La rentrée des classes",
            "Mongi Sancho, Tunis, 1965",
            "Tunisia's first animated film, made in a club of young film-makers: objects moved by hand between frames.",
        )
        .see(
            "Read about it",
            "https://blog.animationstudies.org/animations-uncharted-territories-and-the-archive-issue-the-tunisian-case/",
        ),
        Exhibit::sound(
            "The 'ud 'arbi and the naqqarat",
            "The Tunisian ensemble at the Cairo congress, 1932",
            "A four-stringed Tunisian lute and a pair of small kettledrums, both in the ensemble that played malouf.",
        )
        .see(
            "Read about it",
            "https://archivi.dar.unibo.it/files/muspe/wwcat/period/ma/index/number7/davis/dav_03.html",
        ),
        Exhibit::real(
            "Path integration",
            "Cataglyphis fortis, the salt pans of Tunisia",
            "Out on winding routes often more than 100 m, home in a straight line: a sky compass for the way, a step count for the distance.",
        )
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC2651142/"),
        Exhibit::place(
            "Maharès, Tunisia",
            "The salt flats near the coast, south of Sfax",
            "The ants hunt alone in the summer heat, when the salt is up to 60°C, for insects the heat has killed.",
        )
        .see("Read about Maharès", "https://en.wikipedia.org/wiki/Mahares"),
    ]
}
