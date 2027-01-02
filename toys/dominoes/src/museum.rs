//! The words: the rules page and the museum's labels (SOURCES.md has every quotation they rest on).

use toy_kit::info::{self, Exhibit};

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Dominoes on a Havana street table: the double-nine set, two pairs, partners facing.",
        "Match a number at an open end; doubles lie across. Can't go? Knock where the fist knocks. The pair out first, or with the fewest spots when no one can go, scores the other pair's spots. First to 100.",
        "The rules are above.",
        "Touch your edge to sit. Drag a tile to an open end.",
    ])
}

pub fn exhibits() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "¡Vampiros en La Habana!",
            "Juan Padrón, ICAIC, Havana, 1985",
            "Hand-drawn cels, inked and painted flat, made before computers came to the studio. Its lights flickered when welders nearby pulled the power.",
        )
        .see(
            "Read the study",
            "https://repository.uantwerpen.be/docman/irua/e196a5/133315.pdf",
        )
        .at(-82.38, 23.13),
        Exhibit::sound(
            "Son",
            "Havana's sextets and septets, 1920s and 30s",
            "Tres, clave and bass, and from the 1930s a trumpet. Here it comes from a radio across the street, on the film's optical track.",
        )
        .see(
            "Read about it",
            "https://www.pbs.org/buenavista/music/a_son.html",
        )
        .at(-82.38, 23.13),
        Exhibit::real(
            "Cuban dominoes",
            "Dominó de parejas, as pagat.com sets it out",
            "Double-nine, ten tiles each and fifteen left sleeping. The winners score every pip left in their opponents' hands; first pair to 100.",
        )
        .see("Read the rules", "https://www.pagat.com/tile/wdom/cuban.html")
        .here(),
        Exhibit::place(
            "Centro Habana, Havana, Cuba",
            "The street tables, any afternoon",
            "Havana plays double-nine; Santiago, in the east, plays double-six. Stand by a table and wait for the slam of the last tile.",
        )
        .see("Read about it", "https://thecubanhistory.com/?p=98143"),
    ]
}
