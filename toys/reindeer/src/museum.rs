//! The museum card's wall labels: the film the look follows, the sound's machine, the swim itself, and
//! the place. Every link was fetched first (SOURCES.md).

use toy_kit::info::Exhibit;

pub fn labels() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Roald Amundsen på sydpolen",
            "Sverre Halvorsen, Fram Film, Kristiania, 1913",
            "Norway's first animated film, by his own account: a lightning sketch in chalk on a blackboard, filmed as it grew.",
        ).at(10.75, 59.91)
        .see(
            "Read about him",
            "https://snl.no/Sverre_Halvorsen_-_norsk_tegner_og_tegnefilmskaper",
        ),
        Exhibit::sound(
            "Karl Tirén's phonograph",
            "Sápmi, 1913–15",
            "He recorded over a hundred joikers on a phonograph's wax cylinders. The toy sounds like his machine, but holds no joik: only the herd, the water and the boat.",
        ).here()
        .see(
            "Read about the collection",
            "https://statensmusikverk.se/en/world-memory-karl-tirens-collection/",
        ),
        Exhibit::real(
            "Det store vårtegnet",
            "NRK Troms og Finnmark, 2009",
            "A lead reindeer is roped and led in behind a boat; the herd follows across the 600 m sound in under ten minutes.",
        ).at(18.96, 69.65)
        .see(
            "Read the report",
            "https://www.nrk.no/tromsogfinnmark/det-store-vartegnet-1.6588355",
        ),
        Exhibit::place(
            "Kvalsundet, Finnmark, Norway",
            "Between the mainland and Kvaløya, near Hammerfest",
            "The herds cross in spring when the weather allows. If you see one, keep back and quiet: a startled herd turns back.",
        )
        .see(
            "Read the herders' account",
            "https://www.nrk.no/sapmi/xl/det-umulige-prosjektet-1.13437955",
        ),
    ]
}
