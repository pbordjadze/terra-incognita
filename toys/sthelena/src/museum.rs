//! St Helena's museum card (`Toy::museum`): where its look, its sound, the real thing and the place come
//! from, with links to the originals (each fetched; SOURCES.md quotes them).

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Grand Panorama of a Whaling Voyage 'Round the World",
            "Benjamin Russell and Caleb Purrington, New Bedford, 1848",
            "Water-based paint on cotton sheeting, 1,275 feet long, wound past the audience on spools. It went as far as St Helena; that section is lost.",
        ).at(-70.93, 41.64)
        .see(
            "See its last surviving section",
            "https://artsandculture.google.com/asset/sQFgw2XONDNnXg",
        ),
        Exhibit::sound(
            "The moving panorama's hall",
            "Panorama shows, 1840s",
            "A narrator explained the scenes as they passed and music played, with sound effects made beside the stage.",
        ).at(-70.93, 41.64)
        .see(
            "Read about moving panoramas",
            "https://en.wikipedia.org/wiki/Moving_panorama",
        ),
        Exhibit::real(
            "Whale sharks at St Helena",
            "Perry and others, Frontiers in Marine Science, 2020",
            "About a hundred at once, December to May, peaking in January. Most likely a mating ground; they fed on tuna eggs at the surface.",
        ).here()
        .see(
            "Read the study",
            "https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2020.576343/full",
        ),
        Exhibit::place(
            "James Bay, Jamestown, St Helena",
            "January and February",
            "Snorkel with an accredited local operator. Keep 3 m from a shark and 4 m from its tail.",
        )
        .see(
            "Read the island's guidance",
            "https://www.sainthelena.gov.sh/whale-sharks-st-helena/",
        ),
    ]
}
