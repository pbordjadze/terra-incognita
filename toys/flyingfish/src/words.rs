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
        "Off Speightstown, Barbados, a flying fish skims on its tail to take off, then glides on its fins, about 50 m at a time.",
        "Why fly? A dolphinfish hunts it from below, a frigatebird from above, and the bird will not wet its wings.",
        "The rules are above.",
        "Hold to skim, let go to glide. Hold as it comes down and it flies on, further from a crest.",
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
            "Begun in Havana in 1959 by a few animators with little equipment, drawing on Cuba's posters and political cartoons.",
        )
        .see(
            "Read about Cuban animation",
            "https://cinemawithoutborders.com/the-history-of-cuban-animation-from-icaic-cartoons-to-a-distinct-national-art/",
        ),
        Exhibit::sound(
            "Son cubano",
            "Havana, early 20th century",
            "Claves on the clave, bongos, a tres, a güiro. Here the güiro's ridges are the tail's beats.",
        )
        .see("Read about son", "https://en.wikipedia.org/wiki/Son_cubano"),
        Exhibit::real(
            "Flying fish",
            "Exocoetidae, the warm oceans",
            "Glides of about 50 m, up to 400 m on the lift at the waves' edges. Frigatebirds hunt them in the air.",
        )
        .see("Read about them", "https://en.wikipedia.org/wiki/Flying_fish"),
        Exhibit::place(
            "Speightstown, Barbados",
            "The island's west coast, St Peter",
            "Barbados is called the land of the flying fish. Watch for them off the bow of any boat going out.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Speightstown"),
    ]
}
