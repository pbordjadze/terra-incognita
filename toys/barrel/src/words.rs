//! The toy's words: its rules, the style it credits and its museum card.

use toy_kit::info;

pub fn rules() -> Option<info::Rules> {
    Some(info::Rules::lines(&[
        "Whalers once left letters at Post Office Bay, on Floreana; a barrel holds them now. Who carries them? The next ship bound their way, by hand.",
        "Each row of the log is a real day, dated by hand: a ship for one that called, flukes for a whale seen. A card waits for a homeward ship.",
        "The rules are above.",
        "Tap a stamp, then press it on the card; hold to press harder. Tap the barrel to leave the card for a friend.",
    ]))
}

pub fn style() -> Option<info::Style> {
    Some(info::Style {
        name: "whaling logbook stamps",
        maker: "Henry Clay Murdock, mate",
        place: "the whaleship Nassau",
        year: 1852,
    })
}

pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Art and Accounting in the Age of Whaling",
            "Adrienne Mason, Hakai Magazine, 2016",
            "Mates carved stamps of wood, bone or ivory, dipped them in ink and pressed them in the log: flukes for a whale seen, the whole whale for one killed.",
        )
        .at(-70.93, 41.64)
        .see("Read the article", "https://hakaimagazine.com/article-short/art-and-accounting-age-whaling/"),
        Exhibit::sound(
            "The ship's bell",
            "struck through every watch at sea",
            "One stroke more each half hour, struck in pairs, eight at the watch's end. A ship in the bay rings the bay's real hour.",
        )
        .here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Ship%27s_bell"),
        Exhibit::real(
            "The Galápagos Post Office",
            "John Woram",
            "In 1813 a crew found a box nailed to a post here. Homeward-bound ships read the letters' directions and took those they could carry on.",
        )
        .here()
        .see("Read the history", "https://whalesite.org/GT/TEXTS/POBARREL.htm"),
        Exhibit::place(
            "Post Office Bay, Floreana, Galápagos",
            "On the island's north shore",
            "Visitors still leave cards in the barrel without a stamp, and sort through them for ones addressed near home, to carry there by hand.",
        )
        .here()
        .see("Read about the island", "https://en.wikipedia.org/wiki/Floreana_Island"),
    ]
}
