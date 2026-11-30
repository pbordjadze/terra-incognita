# The Shaking Minarets: museum card

Ready to paste once `Toy::museum` (PR 78) is on `main`: the four wings, look, sound, real and place. Every URL was fetched on November 30, 2026. No legitimate
stream of *Molla Nasreddin* is known, so its link is "read about it"; nothing of an original is bundled.

```rust
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Molla Nasreddin",
                "Esfandiar Ahmadieh, Tehran, 1957",
                "Iran's first animated film: pencil drawings on white paper, shot one at a time on a 16 mm Cine-Kodak Special.",
            )
            .see(
                "Read about it at Cinema Iranica",
                "https://cinema.iranicaonline.org/article/unsuccessful-efforts-historical-assessment-of-iranian-animation-2-2/",
            ),
            Exhibit::sound(
                "Golha",
                "Davud Pirnia, Radio Tehran, 1956–79",
                "Persian classical music made for the radio; here a santur in Avaz-e Esfahan on a 16 mm optical track.",
            )
            .see("Visit the Golha archive", "https://www.golha.co.uk/"),
            Exhibit::real(
                "On the Vibration Mechanism of Menar-Jonban",
                "N. and M. Hosseinzadeh, IIEES, Tehran, 2012",
                "Accelerometers on both towers: about 2 Hz and 5% damping, and a third of the sway crosses the roof.",
            )
            .see(
                "Read the paper",
                "https://www.iitk.ac.in/nicee/wcee/article/WCEE2012_2856.pdf",
            ),
            Exhibit::place(
                "Monar Jonban, Isfahan, Iran",
                "On the western side of the city, among tall pines",
                "Only the caretaker climbs the towers now; he shakes one for visitors at set times through the day.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Monar_Jonban"),
        ]
    }
```
