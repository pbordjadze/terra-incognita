//! What the toy says (in the narrator's voice; SOURCES.md holds every fact), and what it keeps.

use crate::flume::{Flume, Mark, BUNDLES, PLAYERS};
use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Sōmen down a bamboo flume. Tilt it steeper or flatter, or drag.";

pub const RULES_TEXT: [&str; 3] = [
    "At Takachiho, since 1955, sōmen noodles have run down split bamboo in cold spring water, and you catch them with chopsticks.",
    "Steeper runs faster. Who gets the noodles? Whoever they pass slowly enough: too fast, they slip through every pair.",
    "The rules are above. Tilt the phone, or drag: rush each bundle past the others, slow it for the guest holding up a bowl. Pass it on: each tray is kept.",
];

pub fn style() -> info::Style {
    info::Style {
        name: "black-and-white cels painted in colour, as in Kumo to Chūrippu",
        maker: "Kenzō Masaoka",
        place: "Shochiku Dōga Kenkyūsho",
        year: 1943,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Kumo to Chūrippu (The Spider and the Tulip)",
            "Kenzō Masaoka, Shochiku Dōga Kenkyūsho, 1943",
            "Sixteen minutes on cels, not the cut paper usual then. Black and white, yet the cels were painted in colour, for smoother greys.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Kumo_to_Tulip"),
        Exhibit::sound(
            "Its music, recorded first",
            "Ryūtarō Hirota and the Shochiku orchestra, 1943",
            "Sung through as a musical, the score made before the drawings and the drawings timed to it.",
        )
        .see("Read about Masaoka", "https://animation.filmarchives.jp/en/writer19.html"),
        Exhibit::real(
            "Nagashi-sōmen",
            "Flowing noodles, a summer dish",
            "Before refrigerators, Takachiho cooled its boiled noodles in a waterfall. Bamboo gutters made a meal of it.",
        )
        .see("Read Japan's tourism agency", "https://www.mlit.go.jp/tagengo-db/en/H30-01360.html"),
        Exhibit::place(
            "Takachiho Gorge, Miyazaki",
            "Chiho no Ie, by the gorge, since 1955",
            "Walls of columned rock 80 metres high, Manai Falls dropping 17 metres into the river. Chiho no Ie's four gutters run with water from Tamadare Falls.",
        )
        .see("Read about the gorge", "https://takachiho-kanko.info/en/"),
    ]
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    marks: Vec<Mark>,
    next: usize,
    on: [bool; 3],
}

/// The players' trays and the switches, as a string.
pub fn save(f: &Flume) -> String {
    serde_json::to_string(&Kept {
        marks: f.marks.iter().flatten().copied().collect(),
        next: f.next,
        on: f.on,
    })
    .unwrap_or_default()
}

/// Puts back what `save` kept; anything that isn't a tray is left out.
pub fn restore(f: &mut Flume, saved: &str) {
    let Ok(k) = serde_json::from_str::<Kept>(saved) else {
        return;
    };
    f.on = k.on;
    f.clear_marks();
    f.next = k.next % PLAYERS;
    for m in k.marks.into_iter().take(PLAYERS) {
        if m.player >= PLAYERS {
            continue;
        }
        let mut fills = [0.0f32; BUNDLES];
        for (o, i) in fills.iter_mut().zip(m.fills) {
            *o = if i.is_finite() {
                i.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        f.marks[m.player] = Some(Mark {
            player: m.player,
            fills,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trays_kept_come_back_and_garbage_is_left_out() {
        let mut f = Flume::new(5);
        f.marks[2] = Some(Mark {
            player: 2,
            fills: [0.5, 1.0, 0.0, 0.25, 0.75],
        });
        f.next = 3;
        f.on[1] = false;
        let kept = save(&f);
        let mut g = Flume::new(6);
        restore(&mut g, &kept);
        assert_eq!(g.marks, f.marks);
        assert_eq!(g.next, 3);
        assert!(!g.on[1]);
        for junk in [
            "",
            "{",
            "null",
            r#"{"marks":[{"player":9,"fills":[1,1,1,1,1]}],"next":99,"on":[true,true,true]}"#,
        ] {
            restore(&mut g, junk);
        }
        assert!(g.next < PLAYERS);
    }
}
