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
        )
        // Yokohama, where the studio was
        .at(139.64, 35.44),
        Exhibit::sound(
            "Hand talk",
            "Slate and shell stones on a kaya board",
            "A firm stone set late off the finger clicks loud; a quiet one is slid into place. The manner of a move says something.",
        )
        .see("Read about the stones and boards", "https://en.wikipedia.org/wiki/Go_equipment")
        .here(),
        Exhibit::real(
            "The Japanese Rules of Go",
            "Nihon Ki-in and Kansai Ki-in, 1989",
            "Two passes stop the game; the players agree which stones are dead; territory and prisoners decide it.",
        )
        .see(
            "Read the rules in English",
            "https://www.cs.cmu.edu/~wjh/go/rules/Japanese.html",
        )
        // the Nihon Ki-in, Ichigaya, Tokyo
        .at(139.74, 35.69),
        Exhibit::place(
            "Jakkō-ji, Kyoto",
            "Niōmon-dōri, Sakyō-ku",
            "Honinbo Sansa, first head of Japan's first go house, lived in its sub-temple, the Honinbo, and is buried here.",
        )
        .see(
            "Read about Honinbo Sansa (in Japanese)",
            "https://kotobank.jp/word/%E6%9C%AC%E5%9B%A0%E5%9D%8A%E7%AE%97%E7%A0%82-15010",
        ),
    ]
}
