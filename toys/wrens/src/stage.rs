//! Who sits where on the sheet, and how each wren is posed. Each part has two perches (the first nearer
//! the middle). A person who sings a part (you, or a friend on their phone) sits on its first perch, cut
//! clean through; while the wild bird still sings that part (a friend come in but not yet singing), it
//! sits beside them under its tissue, and when they take the part it is lifted off the sheet. A friend who
//! leaves is lifted off, and the wild bird laid back in its place: every coming and going is seen.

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
    pub mine: bool,
    /// the one lifted off as this one came, and how far on it still is
    pub old: Option<Occ>,
    pub old_mine: bool,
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
    fn want(d: &Duet) -> [(Option<Occ>, bool); 4] {
        let mut want = [(None, false); 4];
        for (p, part) in [Part::She, Part::He].into_iter().enumerate() {
            let mut people = [None::<Option<u8>>; 2];
            let mut n = 0;
            if d.here.is_empty() {
                if d.cast.me == Some(part) {
                    people[0] = Some(None);
                    n = 1;
                }
            } else {
                for s in d.here.iter().copied().filter(|s| Part::of_seat(*s) == part) {
                    if n < 2 {
                        people[n] = Some(Some(s));
                        n += 1;
                    }
                }
            }
            let mine = |s: Option<u8>| s.is_none() || s == d.me;
            let bird = d.cast.bird(part);
            want[p * 2] = match people[0] {
                Some(s) => (Some(Occ::Person(s)), mine(s)),
                None => (Some(Occ::Bird), false),
            };
            want[p * 2 + 1] = match people[1] {
                Some(s) => (Some(Occ::Person(s)), mine(s)),
                None if n > 0 && bird => (Some(Occ::Bird), false),
                None => (None, false),
            };
        }
        want
    }

    /// Seats the wrens, laying them in and lifting them off over `dt`.
    pub fn seat(&mut self, d: &Duet, dt: f64) {
        for (place, (who, mine)) in self.places.iter_mut().zip(Self::want(d)) {
            if place.who != who {
                if place.who.is_some() && place.here > 0.05 {
                    place.old = place.who;
                    place.old_mine = place.mine;
                    place.out = place.here;
                }
                place.who = who;
                place.here = 0.0;
            }
            place.mine = mine;
            let goal = if place.who.is_some() { 1.0 } else { 0.0 };
            place.here += (goal - place.here) * (1.0 - (-dt / 0.35).exp());
            if (goal - place.here).abs() < 0.002 {
                place.here = goal;
            }
            place.out *= (-dt / 0.25).exp();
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

    /// The pose of `occ` on a perch of `part` at local time `t`.
    pub fn pose(&self, part: usize, occ: Occ, mine: bool, here: f64, t: f64) -> Pose {
        let kind = usize::from(occ != Occ::Bird);
        let (at, dur) = self.voiced[part.min(1)][kind];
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
            mine,
            person: occ != Occ::Bird,
            here,
        }
    }
}
