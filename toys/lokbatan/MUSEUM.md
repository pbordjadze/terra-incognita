# Lökbatan's museum card

Ready to paste into `impl Toy for Lokbatan` (`src/lib.rs`) once `Toy::museum` is on main (PR 78). Every
link was fetched on November 30, 2026, and each is on the host of the body that holds or studies the thing:
Azerbaijan's state portal, UNESCO, a journal's open copy in PubMed Central, Azerbaijan's State Tourism
Agency. No stream of the 1933 films exists anywhere I could find (the archive catalogue entry offers
licensing, not viewing), so the look's link is to read about them.

```rust
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Lökbatan and Oil Symphony",
                "Azfilm, Baku, 1933",
                "Technical animation for two oil documentaries, on a stand brought from Moscow: cut paper, shot in black and white.",
            )
            .see("Read about it at Azerbaijan.az", "https://azerbaijan.az/en/information/505"),
            Exhibit::sound(
                "The tar, kamancha and naghara",
                "Azerbaijani mugham, on a sound-on-film track of the 1930s",
                "Each bubble rings as its open cavity does, and a tar answers on the nearest note of Shur.",
            )
            .see("Read about the tar at UNESCO", "https://ich.unesco.org/en/RL/craftsmanship-and-performance-art-of-the-tar-a-long-necked-string-musical-instrument-00671"),
            Exhibit::real(
                "Bubble ascent and rupture in mud volcanoes",
                "Rudolph, Manga, Hantz and others, Royal Society Open Science, 2024",
                "A bubble in thick mud swells into a dome, tears in many places at once and falls back as threads.",
            )
            .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC11289644/"),
            Exhibit::place(
                "The mud volcanoes of Absheron and Gobustan",
                "Year round; Lökbatan erupts every few years",
                "Lökbatan is 15 km south-west of Baku; the Ghilinj volcanoes have a visitor centre and walkways.",
            )
            .see("Plan a visit with Azerbaijan's tourism agency", "https://tourism.gov.az/en/news/president-lham-aliyev-attended-inauguration-of-mud-volcanoes-tourism-complex"),
        ]
    }
```

Fetched and what each page says (for the reviewer):

- `azerbaijan.az/en/information/505` (Azerbaijan's state portal, "Animation films"): the studio "lazım olan texniki
  avadanlıqları Moskvadan alıb gətirmişdir" and used technical animation in *Lökbatan* and *Oil Symphony*
  (dir. B. Pumpyansky). The English page carries the same text.
- UNESCO's Intangible Heritage list: "The Tar is a long-necked plucked lute, traditionally crafted and
  performed in communities throughout Azerbaijan" (inscribed 2012).
- PMC11289644: Rudolph et al. 2024, *R. Soc. Open Sci.* 11: 231555, open access.
- tourism.gov.az: the Mud Volcanoes Tourism Complex, Absheron district, at the Ghilinj mud volcano ("eight
  mounds forming two parallel ridges"), with an information centre, exhibition hall and observation deck.
  Lökbatan itself has no visitor centre (Wikipedia: 15 km from Baku; UNESCO tentative list since 1998,
  whc.unesco.org/en/tentativelists/1176, which refused this session's fetch with a 403 and is not linked).
