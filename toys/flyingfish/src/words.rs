//! Every line the reader sees: the demo's, the rules', the style's credit and the museum's labels.

use toy_kit::info::{self, Exhibit, Stroke};

pub fn demo(at: [f64; 2]) -> Option<info::Demo> {
    let strokes = vec![
        Stroke::hold(0.4, 0.9, at),
        Stroke::hold(2.5, 0.7, at),
        Stroke::hold(4.3, 0.7, at),
    ];
    Some(info::Demo::new(
        "Hold to skim, let go to fly, hold again as it comes down.",
        strokes,
    ))
}

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Off Speightstown, Barbados, a flying fish skims on its tail to take off, then glides on its fins, about 50 m at a time. It can skim only for a moment: held on the water, it tires.",
        "Why fly? A dolphinfish hunts it from below, a frigatebird from above, and the bird will not wet its wings.",
        "Hold to skim, let go to fly. Hold as it comes down and it flies on, faster if its tail lands on a wave's white crest.",
        "The bird folds its wings before it dives. Hold, and the fish drops to the water, where the bird will not follow.",
        "Each float passed hangs a red pennant above. The empty ones up to the gold flag are your best to beat; a boat flying that flag waits at the spot, and past it the pennants hang gold.",
        "The rules are above.",
    ])
}

pub fn style() -> info::Style {
    info::Style {
        name: "El Maná",
        maker: "Jesús de Armas",
        place: "ICAIC, Havana",
        year: 1960,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "El Maná",
            "Jesús de Armas, ICAIC, Havana, 1960",
            "ICAIC's animation department, founded in 1959; its first films took their look from Cuban posters and political cartoons.",
        ).at(-82.38, 23.13)
        .see(
            "Read about Cuban animation",
            "https://cinemawithoutborders.com/the-history-of-cuban-animation-from-icaic-cartoons-to-a-distinct-national-art/",
        ),
        Exhibit::sound(
            "Son cubano",
            "Havana, early 20th century",
            "Claves, bongos, a tres, a güiro. Here each ridge of the güiro is one beat of the fish's tail.",
        ).at(-82.38, 23.13)
        .see("Read about son", "https://en.wikipedia.org/wiki/Son_cubano"),
        Exhibit::real(
            "Flying fish",
            "Exocoetidae, the warm oceans",
            "Glides of about 50 m, up to 400 m on the lift at the waves' edges. Frigatebirds hunt them in the air.",
        ).here()
        .see("Read about them", "https://en.wikipedia.org/wiki/Flying_fish"),
        Exhibit::place(
            "Speightstown, Barbados",
            "The island's west coast, St Peter",
            "Barbados is known as the land of the flying fish, and made it a national symbol. The fish was not asked.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Speightstown"),
    ]
}
