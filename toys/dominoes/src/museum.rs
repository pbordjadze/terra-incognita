//! The words: the rules page and the museum's labels (SOURCES.md has every quotation they rest on).

use toy_kit::info::{self, Exhibit};

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Dominoes on a street table in Havana, where most play double-nine, two pairs facing across the table.",
        "Match an open end; doubles lie across. Can't go? Knock. The last tile is slammed down, and the winners score the pips left in their opponents' hands. First to 100.",
        "The rules are above.",
        "Touch your edge to sit down; the table plays every empty seat. Drag a tile to an open end.",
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
        ),
        Exhibit::sound(
            "Son",
            "Havana's sextets and septets, 1920s and 30s",
            "Tres, clave and bass, and from the 1930s a trumpet. Here it comes from a radio across the street, on the film's optical track.",
        )
        .see(
            "Read about it",
            "https://www.pbs.org/buenavista/music/a_son.html",
        ),
        Exhibit::real(
            "Cuban dominoes",
            "Dominó de parejas, as pagat.com sets it out",
            "Double-nine, ten tiles each and fifteen left sleeping. The winners score every pip left in their opponents' hands; first pair to 100.",
        )
        .see("Read the rules", "https://www.pagat.com/tile/wdom/cuban.html"),
        Exhibit::place(
            "Centro Habana, Havana, Cuba",
            "The street tables, any afternoon",
            "Havana plays double-nine; Santiago, in the east, plays double-six. Stand by a table and wait for the slam of the last tile.",
        )
        .see("Read about it", "https://thecubanhistory.com/?p=98143"),
    ]
}
