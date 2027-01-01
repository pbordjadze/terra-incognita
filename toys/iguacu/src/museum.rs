//! Iguaçu's museum card (`Toy::museum`): where its look, its sound, the real thing and the place come from,
//! with links to the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Piconzé",
            "Ypê Nakashima, Telstar, São Paulo, 1972",
            "Brazil's first colour animated feature. Its backgrounds were cut from magazines and newspapers, with gouache sky and ground.",
        ).at(-46.63, -23.55)
        .see("Read about it", "https://pt.wikipedia.org/wiki/Piconz%C3%A9"),
        Exhibit::sound(
            "The Paraguayan harp",
            "Paraguay's national instrument",
            "Diatonic, plucked with long fingernails, the thumb running up the high strings. One of its classic pieces is called Cascada.",
        ).at(-57.58, -25.26)
        .see("Read about it", "https://en.wikipedia.org/wiki/Paraguayan_harp"),
        Exhibit::real(
            "Great dusky swift",
            "Cypseloides senex",
            "It roosts and nests on wet cliffs beside and behind waterfalls, and is known for flying through the falls at Iguaçu.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Great_dusky_swift"),
        Exhibit::place(
            "Iguaçu Falls",
            "Brazil and Argentina; both sides are national parks",
            "Up to 82 m high and 2.7 km long. Watch in the late afternoon, when the swifts come back.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Iguazu_Falls"),
    ]
}
