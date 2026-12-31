//! The toy's words: the demo's line, the rules, the museum's labels.

use toy_kit::info::Exhibit;

pub const DEMO: &str = "A taiko lesson. Strike the centre or the rim, as the sensei did.";

pub const RULES_TEXT: [&str; 4] = [
    "At Ogi, on Sado Island, who keeps the time? The shime, playing the ji, while the sensei calls a bar on the big drum.",
    "You answer it the next bar. Each clean answer adds a stroke; three gone wrong and the lesson ends.",
    "Tap the centre for don, the rim for ka. A friend across the table can keep the ji.",
    "The rules are above.",
];

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Odori hitori geiko",
            "Katsushika Hokusai, Edo, 1815",
            "A dance lesson drawn as numbered steps, read from the right, cut in cherry blocks and printed for anyone to learn alone.",
        ).at(139.77, 35.68)
        .see("Read about it", "https://intojapanwaraku.com/rock/art-rock/1627/"),
        Exhibit::sound(
            "Kodo",
            "Kodo, Sado Island, since 1981",
            "Kumi-daiko: many drums played as one ensemble. Here each drum's voice is made from the ways its heads vibrate, struck where you touch.",
        ).here()
        .see("Visit Kodo", "https://www.kodo.or.jp/en/"),
        Exhibit::real(
            "Acoustics of percussion instruments",
            "Thomas D. Rossing, Acoustical Science and Technology, 2001",
            "An ō-daiko's two heads ring its lowest note as a pair, about 202 and 227 Hz when the air is dry, lower when it is humid.",
        ).at(-88.75, 41.93)
        .see(
            "Read the paper",
            "https://www.jstage.jst.go.jp/article/ast/22/3/22_3_177/_article",
        ),
        Exhibit::place(
            "Ogi, Sado Island, Japan",
            "Kodo's home, and the Earth Celebration every August",
            "At Tatakokan in Ogi you can strike the drums yourself. It closes for the winter.",
        )
        .see("Visit Tatakokan", "https://tatakokan.jp/en/"),
    ]
}
