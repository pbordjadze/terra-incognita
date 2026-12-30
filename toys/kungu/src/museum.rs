//! The museum card: the film the look follows, the music the sound borrows its scale from, the study of the
//! lake flies, and the place. Every link fetched first (SOURCES.md).

use toy_kit::info::Exhibit;

pub fn exhibits() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "How a Mosquito Operates",
            "Winsor McCay, New York, 1912",
            "Six thousand drawings on translucent rice paper, the background redrawn on every one, so it wavers.",
        )
        .see(
            "Watch it at the Internet Archive",
            "https://archive.org/details/WinsorMcCay1912HowAMosquitoOperates",
        ),
        Exhibit::sound(
            "Baganda music",
            "The amadinda, the royal court of Buganda",
            "Twelve logs in five near-equal steps to the octave, two players interlocking. Here a cinema's upright is tuned to it.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Baganda_music"),
        Exhibit::real(
            "Lake flies in Lake Victoria",
            "J. Okedi, Makerere University, 1992",
            "Midges and phantom midges whose swarms keep time with the moon; caught at night with kerosene lamps.",
        )
        .see(
            "Read the study",
            "https://www.cambridge.org/core/journals/international-journal-of-tropical-insect-science/article/lake-flies-in-lake-victoria-their-biomass-and-potential-for-use-in-animal-feeds/006AD8D17284DE446884BE76AA1846F2",
        ),
        Exhibit::place(
            "Bukakata, Masaka, Uganda",
            "On Lake Victoria's western shore",
            "The ferry to Kalangala leaves from here every day. Watch the water a few days after a new moon.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Bukakata"),
    ]
}
