//! Batumi's museum card (`Toy::museum`): where its look, its sound, the real thing and the place come from,
//! with links to the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Argonauts",
            "Vladimir Mudzhiri and Lado Gudiashvili, Georgian State Film, Tbilisi, 1936",
            "Georgia's first animated film. Inked, hand-painted cels move over airbrushed backgrounds.",
        ).at(44.79, 41.72)
        .see("Read about it", "https://www.omc.obta.al.uw.edu.pl/myth-survey/item/60"),
        Exhibit::sound(
            "Georgian polyphonic singing",
            "Guria and Adjara, western Georgia",
            "Three improvised voices in Georgia's own tuning. Listen for the krimanchuli, yodelling a fifth above the others.",
        ).at(42.01, 41.92)
        .see("Read about it at UNESCO", "https://ich.unesco.org/en/RL/georgian-polyphonic-singing-00008"),
        Exhibit::real(
            "Batumi Raptor Count",
            "Wehrmann and others, ZooKeys, 2019",
            "Each autumn, where the Black Sea meets the Lesser Caucasus, counters tally over a million raptors.",
        ).at(41.64, 41.65)
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC6477827/"),
        Exhibit::place(
            "Sakhalvasho, Adjara, Georgia",
            "Mid-August to mid-October; the peak is in September",
            "Climb to the count's hilltop above Batumi. On its biggest days over 100,000 honey buzzards pass.",
        )
        .see("Plan a visit", "https://georgia.travel/birdwatching-fall-in-sakhalvasho-ajara"),
    ]
}
