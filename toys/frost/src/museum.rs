//! Frost's museum card (`Toy::museum`): where its look and the real thing come from, with links to
//! the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Metadata",
            "Peter Foldès, National Research Council of Canada, 1971",
            "Drawings fed to an early computer, which made the frames between them.",
        )
        .see("Watch it at the NFB", "https://www.nfb.ca/film/metadata_en/"),
        Exhibit::sound(
            "The Moog ladder filter",
            "Robert Moog, R. A. Moog Co., Trumansburg, New York, 1966",
            "Four stages of paired transistors and capacitors, a ladder, cut a tone's highs where a voltage sets.",
        )
        .see("Read the patent at Google Patents", "https://patents.google.com/patent/US3475623A/en"),
        Exhibit::real(
            "Snow crystal growth",
            "Clifford Reiter, 2005",
            "Ice grows from vapour onto ice already there; damp air grows long ferns, drier air stubbier stars.",
        )
        .see("Read the study", "https://webbox.lafayette.edu/~reiterc/abstracts/mv_2005a.html"),
        Exhibit::place(
            "Oymyakon, Yakutia, Russia",
            "Winter nights, near −50 °C",
            "Remote and hard to reach; any single-pane window on a freezing night grows frost ferns too.",
        )
        .see("See window frost at SnowCrystals.com", "https://www.its.caltech.edu/~atomic/snowcrystals/frost/frost.htm"),
    ]
}
