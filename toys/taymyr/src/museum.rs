//! The museum card's labels (toy-kit museum.rs). Every link was fetched first (SOURCES.md).

use toy_kit::info::Exhibit;

pub fn exhibits() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Samoyed Boy",
            "Nikolai and Olga Khodataev, Valentina and Zinaida Brumberg, Sovkino, Moscow, 1928",
            "White figures and black ground, drawn after Nenets drawings and engraving on bone.",
        )
        .see(
            "Read Caroline Damiens on the film",
            "https://slovo.episciences.org/5231",
        ),
        Exhibit::sound(
            "The film's sound version",
            "Leonid Polovinkin, 1931",
            "Silent in 1928, given a score on its optical track in 1931. Here the track carries the herd.",
        )
        .see(
            "Read about the film",
            "https://ru.wikipedia.org/wiki/%D0%A1%D0%B0%D0%BC%D0%BE%D0%B5%D0%B4%D1%81%D0%BA%D0%B8%D0%B9_%D0%BC%D0%B0%D0%BB%D1%8C%D1%87%D0%B8%D0%BA",
        ),
        Exhibit::real(
            "Reindeer at the river crossings",
            "Leonid Baskin, Rangifer, 2003",
            "Once a leader starts across, the rest follow it, whatever waits on the far side.",
        )
        .see(
            "Read Baskin's paper",
            "https://septentrio.uit.no/index.php/rangifer/article/view/1653",
        ),
        Exhibit::place(
            "The Kheta near Katyryk, Taymyr, Russia",
            "August and September",
            "A crossing said to be 3,200 years old. The herd's path south passes Khatanga.",
        )
        .see(
            "Read WWF on the Taymyr herd",
            "https://arcticwwf.org/newsroom/stories/climate-change-continues-to-devastate-taimyr-reindeer-in-russia/",
        ),
    ]
}
