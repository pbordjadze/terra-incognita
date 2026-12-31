//! The museum card's wall labels (every link fetched on December 28, 2026; nothing of an original is
//! bundled).

use toy_kit::info::Exhibit;

pub fn labels() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Madagascar, carnet de voyage",
            "Bastien Dubois, Sacrebleu, 2009",
            "A travel diary whose pages turn and whose drawings come to life: ink and watercolour sketches on a moving 3-D camera.",
        ).at(2.35, 48.86)
        .see(
            "Read about it",
            "https://premiersplans.org/en/film/madagascar-carnet-de-voyage",
        ),
        Exhibit::sound(
            "The valiha",
            "Madagascar's tube zither",
            "Strings along a bamboo tube, once strips of its own skin, now often bicycle brake cable. Here each thread she lays sounds as one, its note set by its length.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Valiha"),
        Exhibit::real(
            "How did the spider cross the river?",
            "Gregorič, Agnarsson, Blackledge and Kuntner, 2011",
            "They watched 90 webs built over the water. She lets silk out on the wind until it catches; a line that fails, she reels in, eats and casts again.",
        ).at(14.51, 46.05)
        .see(
            "Read the paper",
            "https://pmc.ncbi.nlm.nih.gov/articles/PMC3202572/",
        ),
        Exhibit::place(
            "Andasibe-Mantadia National Park, Madagascar",
            "About 150 km east of Antananarivo",
            "Rainforest from 800 to 1260 m. A local guide is required; look for webs over the rivers in the late afternoon.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Andasibe-Mantadia_National_Park",
        ),
    ]
}
