//! The museum card (toy-kit museum.rs): the look, the sound, the real thing and the place, each with a link
//! fetched before it went in.

use toy_kit::info::Exhibit;

pub fn exhibits() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The mandarin-duck lacquer box",
            "Leigudun Tomb 1, Suizhou, about 433 BCE",
            "Black lacquer, red and yellow painted on it. On its sides, players strike bells and drums.",
        ).at(113.38, 31.69)
        .see(
            "See the box at the Hubei Provincial Museum",
            "https://artsandculture.google.com/asset/%E5%BD%A9%E6%BC%86%E6%9C%A8%E9%9B%95%E9%B8%B3%E9%B8%AF%E5%BD%A2%E7%9B%92/wwGPU_ytZtLd-w",
        ),
        Exhibit::sound(
            "Two tones a bell",
            "The 65 bells of Marquis Yi of Zeng",
            "Struck at the centre a bell rings one note, at the side another, a minor or major third above.",
        ).at(113.38, 31.69)
        .see(
            "Read Rossing on the two-tone bells",
            "https://acoustics.org/pressroom/httpdocs/138th/rossing1.htm",
        ),
        Exhibit::real(
            "The bells of Marquis Yi of Zeng",
            "Three tiers, eight groups, a rack held up by six bronze warriors",
            "Found whole in 1978, every bell still on its rack. Five players struck them with mallets and poles.",
        ).at(113.38, 31.69)
        .see(
            "Read about the bells",
            "https://artsandculture.google.com/asset/the-chimes-of-zeng-hou-yi-part2/EAFVszrA5t9mRA",
        ),
        Exhibit::place(
            "Hubei Provincial Museum, Wuhan",
            "By East Lake, Wuchang",
            "The bells stand here. Replicas are played for visitors in the museum's own hall.",
        )
        .see(
            "Read about the museum",
            "https://en.wikipedia.org/wiki/Hubei_Provincial_Museum",
        ),
    ]
}
