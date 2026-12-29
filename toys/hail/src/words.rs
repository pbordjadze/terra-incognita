//! What the toy says (in the narrator's voice; SOURCES.md holds every fact), and what it keeps.

use crate::storm::{Mark, Ring, Rings, Storm, PLAYERS, RINGS};
use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "A hailstone over Kericho's tea. Tilt to steer it, or drag.";

pub const RULES_TEXT: [&str; 4] = [
    "Kericho's tea grows under thunderstorms on more than 200 days a year, and nine in ten carry hail.",
    "A stone stays up while the updraft rises faster than it falls. Bigger stones fall faster, and the wind blows them out.",
    "It grows only in the cloud's wet middle; too high, it starves. Wet cloud freezes on clear, colder cloud white.",
    "The rules are above. Tilt to steer your stone, or drag. Pass it on: each stone is kept in its player's colour.",
];

pub fn style() -> info::Style {
    info::Style {
        name: "cut-outs on batik, as in Shiku's Song",
        maker: "Moses Wanjuki and Tony Sankale",
        place: "UNESCO's Africa Animated, Nairobi",
        year: 2004,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Shiku's Song",
            "Moses Wanjuki and Tony Sankale, Africa Animated, Nairobi, 2004",
            "Paper cut-outs moved over a batik: cotton dyed bath by bath, wax keeping each colour from the next.",
        )
        .see("Read about it", "https://bizcommunity.co.ke/Article/111/17/29001.html"),
        Exhibit::sound(
            "The Kipsigis bowl lyre",
            "Kepkoske Arap Chepkwony, recorded by Hugh Tracey, Kericho, 1950",
            "Six strings: the right hand strums, the left mutes or opens them, and the body is flipped on two and four.",
        )
        .see("Listen at the International Library of African Music", "https://digitalarchives.ru.ac.za/s/ilam/item/72981"),
        Exhibit::real(
            "Hail",
            "Thunderstorms everywhere; few places more often than Kericho",
            "A stone falls when the updraft can no longer hold it. Its clear and cloudy layers are the cloud it grew in.",
        )
        .see("Read NOAA's guide to hail", "https://www.nssl.noaa.gov/education/svrwx101/hail/"),
        Exhibit::place(
            "Kericho, Kenya",
            "Afternoons, in any month",
            "Mornings are mostly clear. By two the clouds over the hills have grown, and they move west over the tea.",
        )
        .see("Read about Kericho", "https://en.wikipedia.org/wiki/Kericho"),
    ]
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    marks: Vec<(usize, Vec<Ring>)>,
    #[serde(default)]
    seeds: Vec<u32>,
    next: usize,
    on: [bool; 3],
}

/// The players' stones and the switches, as a string.
pub fn save(s: &Storm) -> String {
    let marks = s
        .marks
        .iter()
        .flatten()
        .map(|m| (m.player, m.rings.all().to_vec()))
        .collect();
    let seeds = s.marks.iter().flatten().map(|m| m.seed).collect();
    serde_json::to_string(&Kept {
        marks,
        seeds,
        next: s.next,
        on: s.on,
    })
    .unwrap_or_default()
}

/// Puts back what `save` kept; anything that isn't a stone is left out.
pub fn restore(s: &mut Storm, saved: &str) {
    let Ok(k) = serde_json::from_str::<Kept>(saved) else {
        return;
    };
    s.on = k.on;
    s.clear_marks();
    s.next = k.next % PLAYERS;
    for (i, (player, rings)) in k.marks.into_iter().take(PLAYERS).enumerate() {
        let seed = k.seeds.get(i).copied().unwrap_or(i as u32);
        if player >= PLAYERS || rings.is_empty() {
            continue;
        }
        let mut r = Rings {
            n: 0,
            ..Default::default()
        };
        let mut last = 0.0f32;
        for ring in rings.into_iter().take(RINGS) {
            if !(ring.r.is_finite() && ring.r > last && ring.r < 50.0) {
                break;
            }
            last = ring.r;
            r.ring[r.n] = ring;
            r.n += 1;
        }
        if r.n > 0 {
            s.marks[player] = Some(Mark {
                player,
                rings: r,
                seed,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stones_kept_come_back_and_garbage_is_left_out() {
        let mut s = Storm::new(5);
        s.marks[2] = Some(Mark {
            player: 2,
            rings: Rings::default(),
            seed: 4,
        });
        s.next = 3;
        s.on[1] = false;
        let kept = save(&s);
        let mut t = Storm::new(6);
        restore(&mut t, &kept);
        assert_eq!(t.marks, s.marks);
        assert_eq!(t.next, 3);
        assert!(!t.on[1]);
        for junk in [
            "",
            "{",
            "null",
            r#"{"marks":[[9,[]]],"next":99,"on":[true,true,true]}"#,
        ] {
            restore(&mut t, junk);
        }
        assert!(t.next < PLAYERS);
    }
}
