//! The museum card: the films its look follows, the sound's, the real tide and the place to walk it.

use toy_kit::info::Exhibit;

pub fn exhibits() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Hammam",
            "Florence Miailhe, France, 1991",
            "Pastel and paint on glass lit from below, wiped in part and painted again for every image.",
        ).at(2.35, 48.86)
        .see(
            "Read about Miailhe's materials",
            "https://www.cnc.fr/cinema/actualites/florence-miailhe-lart-et-les-matieres_1349326",
        ),
        Exhibit::sound(
            "Au premier dimanche d'août",
            "Florence Miailhe, 2000; music by Denis Colin",
            "The sounds of real village balls, under a clarinettist's tunes.",
        ).at(2.35, 48.86)
        .see(
            "Read about the film's sound",
            "https://www.cnc.fr/cinema/actualites/decouvrez-au-premier-dimanche-daout--le-bal-des-sons-et-des-couleurs_1343258",
        ),
        Exhibit::real(
            "The tide in the bay",
            "Mont-Saint-Michel, Normandy",
            "The flood comes in at about 1 m/s, 0.6 on the sand, over 2 in the channels. Quicksand forms where a channel has just filled.",
        ).here()
        .see(
            "Read about the bay",
            "https://fr.wikipedia.org/wiki/Baie_du_Mont-Saint-Michel",
        ),
        Exhibit::place(
            "Genêts to the Mount, on foot",
            "With a guide, at low tide",
            "Walk out from Genêts with one of the bay's guides, about 13 km there and back. Never cross alone.",
        )
        .see(
            "Find the guides at Genêts",
            "https://www.tourismebretagne.com/preparer-mon-sejour/bouger-visiter/toutes-les-activites/decouverte-de-la-baie-du-mont-saint-michel-genets-fr-2315779/",
        ),
    ]
}
