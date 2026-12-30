//! Frost's museum card (`Toy::museum`): where its look and the real thing come from, with links to
//! the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Metadata",
            "Peter Foldès, National Research Council of Canada, 1971",
            "Drawings fed to an early computer, which made the frames in between.",
        ).at(-75.70, 45.42)
        .see("Watch it at the NFB", "https://www.nfb.ca/film/metadata_en/"),
        Exhibit::sound(
            "The Moog ladder filter",
            "Robert Moog, R. A. Moog Co., Trumansburg, New York, 1966",
            "Four stages of paired transistors and capacitors, a ladder, cut a tone's highs above a point a voltage sets.",
        ).at(-76.66, 42.54)
        .see("Read the patent at Google Patents", "https://patents.google.com/patent/US3475623A/en"),
        Exhibit::real(
            "Snow crystal growth",
            "Clifford Reiter, 2005",
            "Vapour freezes onto ice already there. Damp air grows long ferns; drier air, stubbier stars.",
        ).at(-75.21, 40.70)
        .see("Read the study", "https://webbox.lafayette.edu/~reiterc/abstracts/mv_2005a.html"),
        Exhibit::place(
            "Oymyakon, Yakutia, Russia",
            "Winter nights, near −50 °C",
            "Hard to reach. But any single-pane window grows frost ferns on a freezing night.",
        )
        .see("See window frost at SnowCrystals.com", "https://www.its.caltech.edu/~atomic/snowcrystals/frost/frost.htm"),
    ]
}
