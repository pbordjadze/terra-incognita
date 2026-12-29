//! What the toy says (in the narrator's voice; SOURCES.md holds every fact), and what it keeps.

use crate::dune::{Dune, Mark, PLAYERS};
use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "A beetle drinking fog. Tilt to stand it on its head, or drag up.";

pub const RULES_TEXT: [&str; 4] = [
    "Before dawn at Gobabeb, in the Namib, fog blows in and a beetle climbs a dune to meet it.",
    "How does it drink? It stands on its head into the wind, about 23 degrees. Fog gathers on its back and runs to its mouth.",
    "Too steep in a gust and it tumbles. The fog lifts a few hours after sunrise.",
    "The rules are above. Tilt the phone to tip it, or drag up. Pass it on: each beetle is kept, as full as it drank.",
];

pub fn style() -> info::Style {
    info::Style {
        name: "puppets moved a frame at a time, as in The Lion and the Song",
        maker: "Břetislav Pojar, with puppets by Zdeněk Seydl",
        place: "Prague",
        year: 1959,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Lion and the Song",
            "Břetislav Pojar, puppets by Zdeněk Seydl, Prague, 1959",
            "Puppets in a desert oasis, moved by hand a little between photographs. It won the first Annecy festival's Grand Prix.",
        )
        .see("Read about it", "https://www.kviff.com/en/programme/film/11/3061-the-lion-and-the-song"),
        Exhibit::sound(
            "The accordion",
            "Drawn for the toy; the film's score is Wiliam Bukový's",
            "Bellows drive air across strips of brass or steel. The sound follows the bellows: pressed harder, louder.",
        )
        .see("Read about the accordion", "https://en.wikipedia.org/wiki/Accordion"),
        Exhibit::real(
            "The fog-basking beetle",
            "Onymacris unguicularis, the Namib",
            "In fog it climbs a dune and stands head down at about 23 degrees. Drops gather on its back and run to its mouth.",
        )
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC2918599"),
        Exhibit::place(
            "Gobabeb, Namibia",
            "Fog mornings, from late in the night to a few hours after sunrise",
            "The research station stands where the sand sea meets the gravel plains, by the dry bed of the Kuiseb.",
        )
        .see("Read about Gobabeb", "https://gobabeb.org/"),
    ]
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    marks: Vec<(usize, f64)>,
    next: usize,
    on: [bool; 3],
}

/// The players' beetles and the switches, as a string.
pub fn save(d: &Dune) -> String {
    let marks = d
        .marks
        .iter()
        .flatten()
        .map(|m| (m.player, m.drank))
        .collect();
    serde_json::to_string(&Kept {
        marks,
        next: d.next,
        on: d.on,
    })
    .unwrap_or_default()
}

/// Puts back what `save` kept; anything that isn't a beetle is left out.
pub fn restore(d: &mut Dune, saved: &str) {
    let Ok(k) = serde_json::from_str::<Kept>(saved) else {
        return;
    };
    d.on = k.on;
    d.clear_marks();
    d.next = k.next % PLAYERS;
    for (player, drank) in k.marks.into_iter().take(PLAYERS) {
        if player < PLAYERS && drank.is_finite() && (0.0..200.0).contains(&drank) {
            d.marks[player] = Some(Mark { player, drank });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beetles_kept_come_back_and_garbage_is_left_out() {
        let mut d = Dune::new(5);
        d.marks[2] = Some(Mark {
            player: 2,
            drank: 21.5,
        });
        d.next = 3;
        d.on[1] = false;
        let kept = save(&d);
        let mut e = Dune::new(6);
        restore(&mut e, &kept);
        assert_eq!(e.marks, d.marks);
        assert_eq!(e.next, 3);
        assert!(!e.on[1]);
        for junk in [
            "",
            "{",
            "null",
            r#"{"marks":[[9,1.0],[1,1e300]],"next":99,"on":[true,true,true]}"#,
        ] {
            restore(&mut e, junk);
        }
        assert!(e.next < PLAYERS);
        assert!(e.marks.iter().flatten().all(|m| m.drank < 200.0));
    }
}
