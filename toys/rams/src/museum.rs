//! The museum card's wall labels: the film whose making the look follows, the sound's voice, the real
//! thing, and the place.

use toy_kit::info::Exhibit;

pub fn labels() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Wild Life",
            "Amanda Forbis and Wendy Tilby, NFB, Calgary, 2011",
            "Animated on the computer, then every frame printed on paper, painted over by hand in gouache and scanned back in.",
        ).at(-114.07, 51.05)
        .see("Read about it at the NFB", "https://www.nfb.ca/film/wild_life/"),
        Exhibit::sound(
            "Foley",
            "Named for Jack Foley, Universal, from 1914",
            "Sounds made by hand for the picture: coconut shells cut in half for hooves, a pit of gravel to walk them on.",
        ).at(-118.35, 34.14)
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Foley_(filmmaking)",
        ),
        Exhibit::real(
            "Age-dependent sexual selection in bighorn rams",
            "Coltman, Festa-Bianchet, Jorgenson and Strobeck, 2002",
            "From the Ram Mountain rams: which fathered the lambs, by age and horn length. The big-horned old rams did best.",
        ).here()
        .see(
            "Read the paper",
            "https://pmc.ncbi.nlm.nih.gov/articles/PMC1690873",
        ),
        Exhibit::place(
            "Ram Mountain, Alberta",
            "About 30 km east of the Rockies, near Nordegg",
            "Its rams are studied, not shown. Bighorns clash in late autumn across Alberta's mountains: listen for the crack.",
        )
        .see(
            "Read about it",
            "https://phys.org/news/2022-09-female-bighorn-sheep-smaller-horns.html",
        ),
    ]
}
