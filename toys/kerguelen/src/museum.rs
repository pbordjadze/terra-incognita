//! The museum card's wall labels: the Animographe, the studio's sound, the bloom, and the islands.

use toy_kit::info::Exhibit;

pub fn labels() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Les Shadoks",
            "Jacques Rouxel, on Jean Dejoux's Animographe, ORTF, Paris, 1968",
            "Drawn in line on 70 mm strips, a few drawings a second, each melting into the next through polarising filters.",
        ).at(2.35, 48.86)
        .see(
            "Read about the Animographe",
            "https://fr.wikipedia.org/wiki/Animographe",
        ),
        Exhibit::sound(
            "The Shadoks' music",
            "Robert Cohen-Solal, Groupe de Recherches Musicales, Paris, 1968",
            "Made on tape in the ORTF's research studio: bloops and gurgles, shimmers and swirls.",
        ).at(2.35, 48.86)
        .see(
            "Read about the Shadoks",
            "https://thequietus.com/culture/art/les-shadoks-jacques-rouxel-shadokorama-jacques-rouxel-et-les-shadoks-chateau-dannecy-review/",
        ),
        Exhibit::real(
            "The Kerguelen bloom",
            "KEOPS, Kerguelen Plateau, 2005",
            "Over the plateau the tides stir iron up from the sea floor; downstream of the islands, their rivers and glaciers bring it. It blooms in November.",
        ).here()
        .see(
            "Read the satellite study",
            "https://www.obs-vlfr.fr/proof/ftpfree/keops/life_prj/dsr2/published_version/mongin.pdf",
        ),
        Exhibit::place(
            "The Kerguelen Islands",
            "French Southern and Antarctic Lands",
            "No one lives there for good. Four times a year a supply ship sails from La Réunion, sometimes with a few passengers.",
        )
        .see(
            "Read the TAAF's notes for travellers",
            "https://taaf.fr/content/uploads/2019/09/Conseils-aux-Voyageurs-document-information-OP3-2017.pdf",
        ),
    ]
}
