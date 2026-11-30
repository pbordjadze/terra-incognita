# Batumi: museum card

Batumi's "Where this comes from", ready to paste as `toys/batumi/src/museum.rs` once the kit's `Exhibit`
(with `Exhibit::place`) is on `main`, with `fn museum(&self) -> Vec<Exhibit> { museum::labels() }` in
`lib.rs`. Every link was fetched on 30 November 2026 (SOURCES.md quotes each page). *Argonauts* has no
stream on an archive's own site (the copies that circulate are uploads), so its link is "read about it".

```rust
//! Batumi's museum card (`Toy::museum`): where its look, its sound, the real thing and the place come from,
//! with links to the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Argonauts",
            "Vladimir Mudzhiri and Lado Gudiashvili, Georgian State Film, Tbilisi, 1936",
            "Georgia's first animated film: airbrushed backgrounds behind inked, hand-painted cels.",
        )
        .see("Read about it", "https://www.omc.obta.al.uw.edu.pl/myth-survey/item/60"),
        Exhibit::sound(
            "Georgian polyphonic singing",
            "Guria and Adjara, western Georgia",
            "Three improvised voices in Georgia's own tuning; the krimanchuli yodels a fifth above the others.",
        )
        .see("Read about it at UNESCO", "https://ich.unesco.org/en/RL/georgian-polyphonic-singing-00008"),
        Exhibit::real(
            "Batumi Raptor Count",
            "Wehrmann and others, ZooKeys, 2019",
            "Over a million raptors are counted each autumn where the Black Sea meets the Lesser Caucasus.",
        )
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC6477827/"),
        Exhibit::place(
            "Sakhalvasho, Adjara, Georgia",
            "Mid-August to mid-October; the peak is in September",
            "The count's hilltop above Batumi; on its biggest days over 100,000 honey buzzards pass.",
        )
        .see("Plan a visit", "https://georgia.travel/birdwatching-fall-in-sakhalvasho-ajara"),
    ]
}
```
