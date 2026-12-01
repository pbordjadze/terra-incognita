# Ararat: the museum card

These are the toy's four wall labels for `Toy::museum` (PR 78's `toy_kit::info::Exhibit`, not yet on
`main`). Paste the block into `impl Toy for Ararat` once PR 78 merges. Every link was fetched on
November 30, 2026. No legitimate stream of Sahakyants' films was found (no archive, studio or national
cinema centre hosts them), so the look's link is "read about it".

```rust
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Wow, a Talking Fish!",
                "Robert Sahakyants, Armenfilm, Yerevan, 1983",
                "Drawn on cels, every drawing new, so one shape keeps turning into the next.",
            )
            .see(
                "Read about Sahakyants",
                "https://animationobsessive.substack.com/p/in-flux-with-robert-sahakyants",
            ),
            Exhibit::sound(
                "The duduk and its dam",
                "Armenia; UNESCO Intangible Heritage, 2008",
                "An apricot-wood double reed over a drone held with circular breathing.",
            )
            .see(
                "Read about the duduk at UNESCO",
                "https://ich.unesco.org/en/RL/duduk-and-its-music-00092",
            ),
            Exhibit::real(
                "Lee waves and lenticular clouds",
                "Ararat, seen from Yerevan, Armenia",
                "Stable air bounces at 2πU/N behind a peak; clouds stand at the crests as the wind blows through.",
            )
            .see(
                "Read Stull's chapter on mountain waves",
                "https://geo.libretexts.org/Bookshelves/Meteorology_and_Climate_Science/Practical_Meteorology_(Stull)/17%3A_Regional_Winds/17.7%3A_Mountain_Waves",
            ),
            Exhibit::place(
                "The Cascade, Yerevan, Armenia",
                "A clear day, when Ararat shows",
                "From the top of its 572 steps Ararat stands 65 km south, across the border in Türkiye.",
            )
            .see(
                "Read about the Cascade",
                "https://inyourpocket.com/armenia/yerevan/venues/cascade",
            ),
        ]
    }
```

Checked links:
- Animation Obsessive, "In Flux with Robert Sahakyants": an animation-history newsletter that quotes his
  2005 interview on his "huge number of transformations".
- UNESCO Intangible Cultural Heritage, "Duduk and its music" (inscribed 2008).
- LibreTexts (University of California Davis's open textbook library): Stull, *Practical Meteorology*,
  §17.7, Eq. 17.30 (λ = 2πM/N_BV).
- In Your Pocket, Yerevan, "Cascade": "the unobstructed views of Mount Ararat and central Yerevan that steal
  the show" and "the 572 steps of the Cascade". Ararat's 65 km and its place in Türkiye are from Wikipedia's
  Mount Ararat page (SOURCES.md).
