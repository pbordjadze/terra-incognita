//! The museum card's labels (`Toy::museum`): the look, the sound, the real game, the place. Every link
//! was fetched before it was written here (`SOURCES.md`).

use toy_kit::info::Exhibit;

pub fn exhibits() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Tako no hone (Octopus Bones)",
            "Yasuji Murata, Yokohama Cinema Shōkai, 1927",
            "Figures drawn in pen and brush, cut out, and moved a little between exposures over a painted ground.",
        )
        .see(
            "Read MoMA's 1976 programme",
            "https://www.moma.org/docs/press_archives/5461/releases/MOMA_1976_0121_104.pdf",
        ),
        Exhibit::sound(
            "Hand talk",
            "Slate and shell stones on a kaya board",
            "A firm stone set late off the finger clicks loud; a quiet one is slid into place. The manner of a move says something.",
        )
        .see("Read about the stones and boards", "https://en.wikipedia.org/wiki/Go_equipment"),
        Exhibit::real(
            "The Japanese Rules of Go",
            "Nihon Ki-in and Kansai Ki-in, 1989",
            "Two passes stop the game; the players agree which stones are dead; territory and prisoners decide it.",
        )
        .see(
            "Read the rules in English",
            "https://www.cs.cmu.edu/~wjh/go/rules/Japanese.html",
        ),
        Exhibit::place(
            "Jakkō-ji, Kyoto",
            "Niōmon-dōri, Sakyō-ku",
            "Honinbo Sansa lived in its sub-temple Honinbo and lies in its grounds. The temple keeps a go board and go verse.",
        )
        .see(
            "Read about Honinbo Sansa",
            "https://en.wikipedia.org/wiki/Hon%27inb%C5%8D_Sansa",
        ),
    ]
}
