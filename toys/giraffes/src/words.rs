//! The toy's words: the demo's line, the rules, the style's credit and the museum's labels.

use crate::Giraffes;
use toy_kit::info::{self, Exhibit, Stroke};

pub fn demo(g: &Giraffes) -> Option<info::Demo> {
    let a = g.anchors_named();
    let at = |n: &str| {
        a.iter()
            .find(|x| x.0 == n)
            .map(|x| x.1)
            .unwrap_or([200.0, 400.0])
    };
    Some(info::Demo::new(
        "Two of you, one at each end. Lean left, then swipe right to swing.",
        vec![
            Stroke::drag(0.3, 0.5, at("near"), at("near-away")),
            Stroke::drag(0.9, 0.35, at("near-away"), at("near-toward")),
            Stroke::drag(0.4, 0.6, at("far"), at("far-away")),
            Stroke::drag(1.1, 0.35, at("far-away"), at("far-toward")),
        ],
    ))
}

pub fn style() -> info::Style {
    info::Style {
        name: "Tingatinga painting",
        maker: "Edward Saidi Tingatinga",
        place: "Dar es Salaam",
        year: 1968,
    }
}

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "Two giraffe bulls necking on the Maasai Mara. The rules are above.",
        "Your giraffe is on your left. Slide left to lean back, then swipe right to swing at the other's neck. Alone, the other bull fights for itself.",
        "Each blow fills a red diamond on the flank of the bull it hits (a weak one, part of one); three and it walks away. First to three rounds wins.",
        "Stand still to brace. Lean away as the other swings and its blow glances off; lean too long, or miss, and you're open.",
    ])
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Tingatinga painting",
            "Edward Saidi Tingatinga, Dar es Salaam, 1968",
            "Bicycle enamel on hardboard, cheap and glossy, laid on in layers of unmixed colour.",
        ).at(39.28, -6.79)
        .see(
            "Read about Tingatinga painting",
            "https://en.wikipedia.org/wiki/Tingatinga_(painting)",
        ),
        Exhibit::sound(
            "Muziki wa dansi",
            "The dance bands of Dar es Salaam, 1960s–70s",
            "Electric guitars and electric bass, each band with a style named after a dance of its own.",
        ).at(39.28, -6.79)
        .see(
            "Read about muziki wa dansi",
            "https://en.wikipedia.org/wiki/Muziki_wa_dansi",
        ),
        Exhibit::real(
            "Necking",
            "Giraffe bulls",
            "Bulls spread their front legs and swing their necks. A blow's power is the skull's weight and the swing's arc.",
        ).here()
        .see(
            "Read about necking",
            "https://en.wikipedia.org/wiki/Giraffe",
        ),
        Exhibit::place(
            "Maasai Mara National Reserve, Kenya",
            "Narok County, beside Tanzania's Serengeti",
            "Acacias stand in clumps in its south-east. Look for two bulls with their front legs spread, swinging their necks.",
        )
        .see(
            "Read about the Maasai Mara",
            "https://en.wikipedia.org/wiki/Maasai_Mara",
        ),
    ]
}
