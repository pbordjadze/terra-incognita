//! The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.

pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The Birth of a Flower",
            "F. Percy Smith for Kineto, London, 1910",
            "Days of a plant, a frame at a time, shown at speed: time-lapse.",
        ).at(-0.13, 51.51)
        .see("Read the BFI's natural history films", "https://www.bfi.org.uk/lists/10-great-natural-history-films"),
        Exhibit::look(
            "Pathécolor stencil colour",
            "Pathé Frères, Vincennes, from 1905",
            "Each colour cut by hand into a stencil, frame by frame, and the dye brushed through onto the film.",
        ).at(2.44, 48.85)
        .see("See stencil-coloured frames", "https://filmcolors.org/timeline-entry/1218/"),
        Exhibit::sound(
            "The photoplayer",
            "American picture palaces, about 1910 to 1928",
            "A piano with a rack of drums, bells and whistles, pulled by cords as the film ran.",
        ).at(-122.27, 37.87)
        .see("Read about the photoplayer", "https://en.wikipedia.org/wiki/Photoplayer"),
        Exhibit::real(
            "The flytrap counts",
            "Böhm and others, Current Biology, 2016",
            "Two touches of the hairs close the trap; more set digestion going.",
        ).at(9.93, 49.79)
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC4751343/"),
        Exhibit::place(
            "Green Swamp Preserve, North Carolina",
            "The Nature Conservancy, Brunswick County",
            "Among their last wild homes. They grow nowhere but within about 120 km of Wilmington.",
        )
        .see("Visit the Green Swamp Preserve", "https://www.nature.org/en-us/get-involved/how-to-help/places-we-protect/green-swamp-preserve/"),
    ]
}
