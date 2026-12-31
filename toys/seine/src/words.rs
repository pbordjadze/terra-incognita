//! The museum's wall labels (`Toy::museum`): the film the picture follows, the songs the sound follows,
//! the book the haul's rules come from, and the beach to go and see it on. Every fact is in SOURCES.md.

use toy_kit::info::Exhibit;

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Kirikou et la Sorcière",
            "Michel Ocelot, 1998, animated in Budapest and Riga",
            "Drawn by hand in a strict clear line and coloured flat. The forests are built of leaves drawn one by one, after the Douanier Rousseau.",
        ).at(19.04, 47.50)
        .see("Read about the film", "https://en.wikipedia.org/wiki/Kirikou_and_the_Sorceress"),
        Exhibit::sound(
            "The fishing songs of the Anlo",
            "Eric Debrah Otchere, African Music, 2017",
            "Songs of Anlo fishers living at Cape Coast. Here a caller sings, the crew answer on the pull, and a stick on a canoe keeps the time.",
        ).here()
        .see(
            "Read about the article",
            "https://data.africamultiple.uni-bayreuth.de/s/amira/item/31981",
        ),
        Exhibit::real(
            "Talking with Ewe Seine Fishermen and Shallot Farmers",
            "Polly Hill, African Studies Centre, Cambridge, 1986",
            "In 1963 she watched a big net hauled at Ketu: out at 7 a.m., beached at 3.15 p.m. \"Pull and rest, pull and rest.\"",
        ).here()
        .see(
            "Read the book",
            "https://www.african.cam.ac.uk/system/files/documents/talking.pdf",
        ),
        Exhibit::place(
            "The beach at Keta, Volta Region, Ghana",
            "On the sand bar between the Keta Lagoon and the sea",
            "Nets are landed on the beaches from the Volta's mouth to Lomé. Whoever helps haul is given fish.",
        )
        .see("Read about the lagoon", "https://en.wikipedia.org/wiki/Keta_Lagoon"),
    ]
}
