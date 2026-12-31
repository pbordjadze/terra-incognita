//! The museum card's wall labels (`Toy::museum`): the look, the sound, the real thing and the place.

use toy_kit::info::Exhibit;

pub fn labels() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Stereoptical Process",
            "Max Fleischer, Fleischer Studios, New York; US patent 2,054,414, 1936",
            "Painted cards stood at depth behind the cel, on a platform that pivots a step a frame. Coloured light wheels turn dusk to moonlight.",
        ).at(-73.99, 40.76)
        .see("Read the patent", "https://patents.google.com/patent/US2054414A/en"),
        Exhibit::sound(
            "The snowy tree cricket's song",
            "Thomas J. Walker, Singing Insects of North America",
            "A pure tone near 2.8 kHz, in chirps of five or eight pulses. Listen to it warm, cool and cold.",
        ).at(-82.35, 29.65)
        .see("Listen to the recordings", "https://sina.orthsoc.org/585a.htm"),
        Exhibit::real(
            "The Cricket as a Thermometer",
            "A. E. Dolbear, The American Naturalist, November 1897",
            "He heard a whole field chirp as one, and found the rate set by the temperature: 80 a minute at 60 °F, 120 at 70 °F.",
        ).here()
        .see("Read his page", "https://archive.org/details/jstor-2453256"),
        Exhibit::place(
            "Tufts, Medford, Massachusetts",
            "July to October, on a warm night",
            "Dolbear taught physics here from 1874. Find the shrubs and vines at a field's edge, count 15 seconds of chirps and add 40.",
        )
        .see("Read about Dolbear at Tufts", "https://dl.tufts.edu/teiviewer/parent/f1881x54h/chapter/D00047"),
    ]
}
