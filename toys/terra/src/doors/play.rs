//! How each toy is played, as its light shows it: alone (a plain light), by two (a hairline orbit round it
//! with two beads going round), or by a group (five beads). So the toys for a friend or a party
//! are found on the Earth itself, among the others, with no list or filter (Dec 28 2026: Terra going from 50
//! toys to about 160, many of them games). A spin stopped by two fingers at once picks among them (`find.rs`).

use std::f64::consts::TAU;
use toy_kit::paint::Painter;

/// Who a toy is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Company {
    Alone,
    /// Two people: on one phone, each on their own half (the duels), on two phones by a link (played
    /// together), or one leaving it for the other (a gift).
    Two,
    /// A group: three or more on one phone (the party games), phones round a big screen (the room), or
    /// everyone who has it open at once (the world's).
    Many,
}

/// Who toy `id` is for. A game's toy adds its id here as it lands on the Earth (`tools/toys/company_check.py`
/// holds the list to what each toy's code plays with: seats, a link, a gift, a room, the world).
pub fn company(id: &str) -> Company {
    // (a crowd study's light says its own: `crowd.rs`)
    if let Some((_, _, c)) = super::crowd::study().iter().find(|s| s.0 == id) {
        return match *c {
            't' => Company::Two,
            'm' => Company::Many,
            _ => Company::Alone,
        };
    }
    match id {
        // two on one phone
        "kites" | "bowers" | "rut" | "mudskippers" | "lyrebirds" | "dungbeetles" | "otters"
        | "rams" | "sheepdogs" | "giraffes"
        // two phones, by a link
        | "lighthouses" | "tides" | "pteroptyx" | "wrens" | "silbo" | "tungara" | "sofar"
        | "spawning" | "honeyguide" | "muskox" | "chasqui" | "chappe" | "carousel" | "seine"
        | "barnraising"
        // left for a friend
        | "bottle" | "barrel" | "cairn"
        // games people play the world over
        | "chess" | "nardi" | "oware" | "xiangqi" | "go" | "ur" | "checkers" | "shogi" | "carrom" | "beigoma"
        // family games: two at a board
        | "terni" => Company::Two,
        // three or more on one phone
        "kecak" | "castells" | "ringing" | "swarm" | "fiddlers" | "applause" | "pebbles"
        | "antbridge" | "vacancy" | "laguna"
        // family games: up to four round the phone
        | "dominoes"
        // phones round one big screen
        | "howl" | "crickets" | "dragonboats" | "weaverants"
        // everyone at once
        | "cranes" | "chorus" | "weavers" | "crossing" | "floatees" => Company::Many,
        _ => Company::Alone,
    }
}

impl Company {
    /// Whether it is played with someone else.
    pub fn together(self) -> bool {
        self != Company::Alone
    }

    /// Its mark round a light at `c` (pixels) of size `r` (points; `k` pixels a point) and colour `tint`, the
    /// beads turning slowly (still under Reduce Motion); `a` its light's alpha; `chosen`, its card is up.
    #[allow(clippy::too_many_arguments)] // a drawing call: each argument is one thing it draws with
    pub fn paint(
        self,
        p: &mut Painter,
        c: [f32; 2],
        r: f64,
        k: f64,
        tint: [f32; 3],
        a: f32,
        t: f64,
        seed: usize,
        reduce_motion: bool,
        chosen: bool,
    ) {
        // (a hairline orbit of the light's colour, so it reads as a mark of the light's own and never as a
        // gathering's crown of toys, with beads on it: two for two people, five for a group)
        let (n, period) = match self {
            Company::Alone => return,
            Company::Two => (2, 10.0),
            Company::Many => (5, 16.0),
        };
        let kf = k as f32;
        let orbit = r * 1.05 * k;
        // (under the white ring of a chosen light, the beads alone: one ring round a light, not two)
        if !chosen {
            p.ring(
                c,
                orbit as f32,
                0.9 * kf,
                0.8,
                [tint[0], tint[1], tint[2], 0.75 * a],
            );
        }
        // (each light starts its turn somewhere of its own, so the Earth's marks don't all point one way)
        let start = (seed as f64 * 2.399).rem_euclid(TAU);
        let turn = if reduce_motion { 0.0 } else { TAU * t / period };
        for j in 0..n {
            let ang = start + turn + TAU * j as f64 / n as f64;
            let q = [
                c[0] + (ang.cos() * orbit) as f32,
                c[1] + (ang.sin() * orbit) as f32,
            ];
            let s = (r * 0.13 * k) as f32;
            p.disc(q, s * 2.2, s * 1.8, [1.0, 0.98, 0.92, 0.35 * a]);
            p.disc(q, s, 1.0, [1.0, 1.0, 1.0, 0.95 * a]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toy_is_played_alone_unless_named_for_its_company() {
        assert_eq!(company("murmuration"), Company::Alone);
        assert_eq!(company("kites"), Company::Two);
        assert_eq!(company("castells"), Company::Many);
        assert!(company("cranes").together() && !company("quake").together());
    }
}
