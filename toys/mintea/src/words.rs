//! What the toy says (in the narrator's voice; SOURCES.md holds every fact), and what it keeps.

use crate::tea::{Mark, Tea, PLAYERS};
use toy_kit::info::{self, Exhibit};

pub const DEMO: &str = "Mint tea. Tip the phone to pour, stand it up to lift. Or hold and drag up.";

pub const RULES_TEXT: [&str; 3] = [
    "In Marrakech mint tea is poured from high above the glass. Why so high?",
    "The falling stream carries air down into the tea, and the air rises as foam: the higher, the more. Poured too high and too thin, the stream breaks into beads and splashes.",
    "The rules are above. Tip the phone to pour and stand it up to pour from higher, or hold and drag up. Then pass it on: each glass keeps its place.",
];

pub fn style() -> info::Style {
    info::Style {
        name: "Ayam",
        maker: "Sofia El Khyari",
        place: "Royal College of Art, London",
        year: 2017,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Ayam",
            "Sofia El Khyari, Royal College of Art, London, 2017",
            "Three generations of Moroccan women ready the Eid tea, in cut paper, acrylic, soft pastel, ink and crayon on brown paper.",
        )
        .see("Watch it at the director's site", "https://www.sofiaelkhyari.com/ayam/"),
        Exhibit::sound(
            "Chants Gnawa et luth",
            "Recorded by Mohammed Ait Youssef, Marrakech, 1966",
            "The guembri: goat-gut strings plucked with knuckle and thumb, and metal rings on its neck that rattle as it plays.",
        )
        .see(
            "Listen at the CNRS sound archive",
            "https://archives.crem-cnrs.fr/archives/items/CNRSMH_I_1968_021_008_01",
        ),
        Exhibit::real(
            "Air carried down by a falling stream",
            "Redor, Guyot, Obligado, Matas and Cartellier, 2024",
            "A stream striking water draws air down with it, more the faster it strikes. The further it has fallen, the faster.",
        )
        .see("Read the study", "https://arxiv.org/abs/2411.05426"),
        Exhibit::place(
            "Jemaa el-Fnaa, Marrakech",
            "The square in the medina, at dusk",
            "As dark falls the square fills with food stalls, storytellers and musicians.",
        )
        .see("Read about Jemaa el-Fnaa", "https://en.wikipedia.org/wiki/Jemaa_el-Fnaa"),
    ]
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    marks: Vec<(usize, Mark)>,
    next: usize,
    on: [bool; 3],
}

/// The players' glasses and the switches, as a string.
pub fn save(t: &Tea) -> String {
    let marks = t
        .marks
        .iter()
        .enumerate()
        .filter_map(|(i, m)| m.clone().map(|m| (i, m)))
        .collect();
    serde_json::to_string(&Kept {
        marks,
        next: t.next,
        on: t.on,
    })
    .unwrap_or_default()
}

/// Puts back what `save` kept; anything that isn't a glass is left out.
pub fn restore(t: &mut Tea, saved: &str) {
    let Ok(k) = serde_json::from_str::<Kept>(saved) else {
        return;
    };
    t.on = k.on;
    t.clear_marks();
    t.next = k.next % PLAYERS;
    let cap = crate::pour::capacity();
    for (i, mut m) in k.marks.into_iter().take(PLAYERS) {
        let ok = |v: f32, hi: f32| v.is_finite() && (0.0..=hi).contains(&v);
        if i >= PLAYERS || !ok(m.tea, cap) || !ok(m.foam, cap) || !ok(m.spilled, 1.0e4) {
            continue;
        }
        m.stains
            .retain(|s| s.x.is_finite() && s.back.is_finite() && s.r.is_finite());
        m.stains.truncate(crate::pour::STAINS);
        t.marks[i] = Some(m);
    }
    if t.glass.player.is_some() {
        t.glass.player = Some(t.next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glasses_kept_come_back_and_garbage_is_left_out() {
        let mut t = Tea::new(5);
        t.marks[2] = Some(Mark {
            tea: 120.0,
            foam: 30.0,
            spilled: 2.0,
            stains: vec![],
        });
        t.next = 3;
        t.on[1] = false;
        let kept = save(&t);
        let mut u = Tea::new(6);
        restore(&mut u, &kept);
        assert_eq!(u.marks, t.marks);
        assert_eq!(u.next, 3);
        assert!(!u.on[1]);
        for junk in [
            "",
            "{",
            "null",
            r#"{"marks":[[9,{"tea":1,"foam":1,"spilled":0,"stains":[]}],[1,{"tea":1e30,"foam":1,"spilled":0,"stains":[]}]],"next":99,"on":[true,true,true]}"#,
        ] {
            restore(&mut u, junk);
        }
        assert!(u.next < PLAYERS);
        assert!(u.marks[1].is_none());
    }
}
