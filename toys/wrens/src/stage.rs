//! Who sits where on the sheet, and how each wren is posed. Each part has one wren on its perch (and a
//! second perch, further out, for a second person of that sex: two sing in unison). A person in the room
//! takes their part's perch as they come, the wild bird lifted off as they are laid in, cut clean through;
//! until they sing, the part's phrases still come from that perch, so a part never has two wrens. A friend
//! who leaves is lifted off, and the wild bird laid back in its place: every coming and going is one swap,
//! seen.

use crate::duet::{Duet, Sing};
use crate::song::{Part, Who};
use crate::wren::Pose;

/// Who is on a perch: the wild bird, or a person (a seat; None for you alone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occ {
    Bird,
    Person(Option<u8>),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub who: Option<Occ>,
    pub here: f64,
    /// the one lifted off as this one came, and how far on it still is
    pub old: Option<Occ>,
    pub out: f64,
}

/// The four perches (hers first, hers behind, his first, his behind), and when each kind of singer last
/// began a phrase.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub places: [Place; 4],
    /// per part, per kind (0 the wild bird, 1 a person): when its last phrase began (local s), how long
    voiced: [[(f64, f64); 2]; 2],
}

impl Default for Stage {
    fn default() -> Stage {
        Stage {
            places: [Place::default(); 4],
            voiced: [[(-10.0, 0.0); 2]; 2],
        }
    }
}

impl Stage {
    /// Who should sit where now.
    fn want(d: &Duet) -> [Option<Occ>; 4] {
        let mut want = [None; 4];
        for (p, part) in [Part::She, Part::He].into_iter().enumerate() {
            let mut people = [None::<Option<u8>>; 2];
            let mut n = 0;
            if d.here.is_empty() {
                if d.cast.me == Some(part) {
                    people[0] = Some(None);
                }
            } else {
                for s in d.here.iter().copied().filter(|s| Part::of_seat(*s) == part) {
                    if n < 2 {
                        people[n] = Some(Some(s));
                        n += 1;
                    }
                }
            }
            want[p * 2] = Some(people[0].map_or(Occ::Bird, Occ::Person));
            want[p * 2 + 1] = people[1].map(Occ::Person);
        }
        want
    }

    /// Seats the wrens, laying them in and lifting them off over `dt`.
    pub fn seat(&mut self, d: &Duet, dt: f64) {
        for (place, who) in self.places.iter_mut().zip(Self::want(d)) {
            if place.who != who {
                if place.who.is_some() && place.here > 0.05 {
                    place.old = place.who;
                    place.out = place.here;
                }
                place.who = who;
                place.here = 0.0;
            }
            let goal = if place.who.is_some() { 1.0 } else { 0.0 };
            place.here += (goal - place.here) * (1.0 - (-dt / 0.35).exp());
            if (goal - place.here).abs() < 0.002 {
                place.here = goal;
            }
            place.out *= (-dt / 0.4).exp();
            if place.out < 0.01 {
                place.out = 0.0;
                place.old = None;
            }
        }
    }

    /// Puts every wren straight on its perch (as it opens).
    pub fn settle(&mut self, d: &Duet) {
        self.seat(d, 0.0);
        for p in &mut self.places {
            p.here = if p.who.is_some() { 1.0 } else { 0.0 };
            p.old = None;
            p.out = 0.0;
        }
    }

    /// A phrase sounding now, at local time `t`.
    pub fn voiced(&mut self, s: &Sing, t: f64) {
        let kind = usize::from(s.who != Who::Bird);
        self.voiced[s.part.i()][kind] = (t, s.dur);
    }

    /// The pose of `occ` on a perch of `part` at local time `t`: it sings its part's latest phrase,
    /// whoever's voice (one wren a part).
    pub fn pose(&self, part: usize, occ: Occ, here: f64, t: f64) -> Pose {
        let [a, b] = self.voiced[part.min(1)];
        let (at, dur) = if a.0 >= b.0 { a } else { b };
        let since = t - at;
        let sing = if since >= 0.0 && since < dur + 0.06 {
            (since / 0.03).min(1.0) * ((dur + 0.06 - since) / 0.06).min(1.0)
        } else {
            0.0
        };
        Pose {
            sing,
            since,
            dur,
            part: part.min(1),
            person: occ != Occ::Bird,
            here,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_wren_a_part_whoever_is_here() {
        let mut d = Duet::new(0.0);
        for here in [vec![], vec![0], vec![0, 1], vec![1], vec![0, 1, 2, 3]] {
            d.here = here.clone();
            let w = Stage::want(&d);
            // each part's first perch is always taken; the second only by a second person of that part
            assert!(w[0].is_some() && w[2].is_some());
            for (second, part) in [(w[1], Part::She), (w[3], Part::He)] {
                let people = here.iter().filter(|s| Part::of_seat(**s) == part).count();
                assert_eq!(second.is_some(), people >= 2, "{here:?}");
                assert_ne!(second, Some(Occ::Bird));
            }
        }
    }
}
