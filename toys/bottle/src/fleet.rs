//! The bottles on the sea: the sea's own, thrown by the toy every 36 days for the last year from where
//! Albert I threw his floats, the same for everyone; the reader's own; and a friend's,
//! opened from a link. Each is drifted from each of its throws for the real time since (`drift.rs`), a slice at a
//! time; a newly thrown one shows its next eight weeks as faint ghosts.

use crate::drift::{Drift, End, Rules, Sea, MOST_DAYS};
use crate::note::{Leg, Note, Stroke};

const DAY: f64 = 86_400.0;
/// The sea's own bottles: one thrown every this many days, from this day (2026-01-01), for the last `KEEP` days:
/// about ten afloat at once, enough that the sea is not empty, few enough that a reader's own bottle leads.
const EVERY: f64 = 36.0;
const KEEP: f64 = 365.0;
const FROM: f64 = 1_767_225_600.0;
/// The reader's own bottles kept on the sea at once.
const MINE: usize = 5;
/// The ghosts: how many futures, how far ahead (days).
pub const GHOSTS: usize = 5;
pub const GHOST_DAYS: f64 = 56.0;

/// Where the sea's own are thrown: along the longest of Albert I's lines of floats, 1887's, "from the Azores to
/// the Grand Banks of Newfoundland" (the Scottish Geographical Magazine, 1892). Hatteras is left to the reader.
const SITES: [[(f64, f64); 2]; 1] = [[(-31.2, 39.5), (-50.0, 45.0)]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// the sea's own, by its number in the schedule
    Own(i64),
    Mine,
    Friend,
}

pub struct Bottle {
    pub kind: Kind,
    pub note: Note,
    /// a drift for each throw, the last to now
    pub legs: Vec<Drift>,
    /// a seed of its own for how it bobs
    pub bob: f64,
}

impl Bottle {
    fn new(kind: Kind, note: Note, sea: &Sea, rules: Rules) -> Option<Bottle> {
        let mut legs = Vec::with_capacity(note.legs.len());
        let mut fixed = note.clone();
        for (i, l) in note.legs.iter().enumerate() {
            let (lon, lat) = sea.seaward(l.lon, l.lat, 80.0)?;
            fixed.legs[i].lon = lon;
            fixed.legs[i].lat = lat;
            legs.push(Drift::new(lon, lat, l.t, seed_of(l), rules));
        }
        let bob = (seed_of(&fixed.legs[0]) % 1000) as f64 * 0.0063;
        Some(Bottle {
            kind,
            note: fixed,
            legs,
            bob,
        })
    }

    /// Where it is at a time.
    pub fn at(&self, now: f64) -> (f64, f64) {
        self.legs.last().map_or((0.0, 0.0), |d| d.place(now))
    }

    pub fn last(&self) -> &Drift {
        self.legs.last().expect("a bottle has a throw")
    }

    pub fn ashore(&self) -> bool {
        matches!(self.last().end, End::Ashore(_))
    }

    /// Steps its drifts on toward `now`, at most `budget` steps; how many it took.
    fn work(&mut self, sea: &Sea, now: f64, budget: u32) -> u32 {
        let mut used = 0;
        let n = self.legs.len();
        for i in 0..n {
            let until = if i + 1 < n {
                self.note.legs[i + 1].t
            } else {
                now
            };
            let d = &mut self.legs[i];
            let goal = d.steps_to(until);
            used += d.advance(sea, goal, budget - used);
            if used >= budget {
                break;
            }
        }
        used
    }

    fn done(&self, now: f64) -> bool {
        let n = self.legs.len();
        self.legs.iter().enumerate().all(|(i, d)| {
            let until = if i + 1 < n {
                self.note.legs[i + 1].t
            } else {
                now
            };
            d.done_to(until)
        })
    }
}

/// A throw's seed: from its place and minute, so a friend's bottle drifts as the thrower's did.
pub fn seed_of(l: &Leg) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in [
        (l.lon * 1e4).round() as i64 as u64,
        (l.lat * 1e4).round() as i64 as u64,
        (l.t / 60.0).round() as u64,
    ] {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        h ^= h >> 29;
    }
    h
}

/// The little ship the sea's own bottles carry, drawn in a few strokes: a schooner like the Hirondelle.
pub fn ship() -> Vec<Stroke> {
    let s = |pts: &[(u8, u8)]| Stroke {
        leg: 0,
        points: pts.iter().map(|&(x, y)| [x, y]).collect(),
    };
    vec![
        s(&[(36, 160), (62, 184), (176, 186), (214, 160)]),
        s(&[(36, 160), (120, 163), (214, 160)]),
        s(&[(98, 162), (98, 56)]),
        s(&[(148, 161), (148, 44)]),
        s(&[(96, 62), (60, 150), (96, 152), (96, 62)]),
        s(&[(146, 50), (108, 150), (146, 152), (146, 50)]),
        s(&[(150, 50), (232, 154), (156, 154)]),
        s(&[(212, 161), (240, 152)]),
        s(&[(148, 44), (170, 38), (148, 34)]),
        s(&[
            (18, 204),
            (52, 196),
            (88, 206),
            (124, 197),
            (160, 205),
            (198, 196),
            (238, 204),
        ]),
        s(&[(70, 222), (100, 216), (132, 223), (166, 216)]),
    ]
}

/// Where the sea's own bottle number `i` is thrown, and when.
pub fn own_leg(i: i64) -> Leg {
    let n = SITES.len() as i64;
    let site = SITES[i.rem_euclid(n) as usize];
    // along its line, a different place each time round
    let f = ((i.div_euclid(n) as f64) * 0.618_034).rem_euclid(1.0);
    Leg {
        lon: site[0].0 + (site[1].0 - site[0].0) * f,
        lat: site[0].1 + (site[1].1 - site[0].1) * f,
        t: FROM + i as f64 * EVERY * DAY,
    }
}

pub struct Fleet {
    pub bottles: Vec<Bottle>,
    pub rules: Rules,
    /// the ghosts of the newest throw, and which bottle they are of
    pub ghosts: Vec<Drift>,
    pub ghost_of: Option<usize>,
    /// the sea's own last laid for this time (re-laid as the days move)
    laid: Option<(i64, i64)>,
}

impl Fleet {
    pub fn new() -> Fleet {
        Fleet {
            bottles: Vec::new(),
            rules: Rules::default(),
            ghosts: Vec::new(),
            ghost_of: None,
            laid: None,
        }
    }

    /// The sea's own bottles for a time: those thrown in the last `MOST_DAYS` days (kept as they are, new ones
    /// added, old ones gone; all again if the clock went back).
    pub fn lay(&mut self, sea: &Sea, now: f64) {
        let last = ((now - FROM) / (EVERY * DAY)).floor() as i64;
        let first = last - (KEEP.min(MOST_DAYS as f64) / EVERY).floor() as i64 + 1;
        if self.laid == Some((first, last)) {
            return;
        }
        let back = self.laid.is_some_and(|(_, l)| l > last);
        self.bottles.retain(|b| match b.kind {
            Kind::Own(i) => !back && i >= first && i <= last,
            _ => true,
        });
        if back {
            // the clock went back: every drift again from its throw
            self.redo();
        }
        for i in first..=last {
            if self.bottles.iter().any(|b| b.kind == Kind::Own(i)) {
                continue;
            }
            let note = Note {
                legs: vec![own_leg(i)],
                strokes: ship(),
            };
            if let Some(b) = Bottle::new(Kind::Own(i), note, sea, self.rules) {
                self.bottles.push(b);
            }
        }
        self.laid = Some((first, last));
    }

    /// Every drift again from its throw (the rules changed, or time went back).
    pub fn redo(&mut self) {
        let rules = self.rules;
        for b in &mut self.bottles {
            for d in &mut b.legs {
                *d = d.again(rules);
            }
        }
        for g in &mut self.ghosts {
            *g = g.again(rules);
        }
    }

    pub fn set_rules(&mut self, rules: Rules) {
        if rules != self.rules {
            self.rules = rules;
            self.redo();
        }
    }

    /// A bottle from a note: the reader's, or a friend's (which takes the place of the friend's before). Its
    /// index, or None if its throw can't be put to sea.
    pub fn add(&mut self, kind: Kind, note: Note, sea: &Sea) -> Option<usize> {
        let b = Bottle::new(kind, note, sea, self.rules)?;
        if kind == Kind::Friend {
            // a reader opening their own link watches their own bottle: it is the friend's now, not two of it
            let legs = &b.note.legs;
            self.bottles.retain(|o| {
                o.kind != Kind::Friend && !(o.kind == Kind::Mine && &o.note.legs == legs)
            });
        }
        if kind == Kind::Mine {
            let mine: Vec<usize> = (0..self.bottles.len())
                .filter(|&i| self.bottles[i].kind == Kind::Mine)
                .collect();
            if mine.len() >= MINE {
                self.bottles.remove(mine[0]);
            }
        }
        self.bottles.push(b);
        self.ghosts.clear();
        self.ghost_of = None;
        Some(self.bottles.len() - 1)
    }

    /// The next eight weeks of a bottle just thrown, as `GHOSTS` futures.
    pub fn ghost(&mut self, i: usize) {
        let Some(b) = self.bottles.get(i) else {
            return;
        };
        let d = b.last();
        self.ghosts = (0..GHOSTS as u64)
            .map(|k| Drift::new(d.start.0, d.start.1, d.t0, d_seed(d.t0, k), self.rules))
            .collect();
        self.ghost_of = Some(i);
    }

    pub fn remove(&mut self, i: usize) -> Option<Bottle> {
        if i >= self.bottles.len() {
            return None;
        }
        if self.ghost_of == Some(i) {
            self.ghosts.clear();
            self.ghost_of = None;
        } else if let Some(g) = self.ghost_of.as_mut() {
            if *g > i {
                *g -= 1;
            }
        }
        Some(self.bottles.remove(i))
    }

    /// Steps the drifts on toward `now`, at most `budget` steps in all: true once all are there.
    pub fn work(&mut self, sea: &Sea, now: f64, budget: u32) -> bool {
        let mut left = budget;
        for b in &mut self.bottles {
            if left == 0 {
                break;
            }
            left -= b.work(sea, now, left);
        }
        if let Some(d) = self.ghosts.first() {
            let goal = d.steps_to(d.t0 + GHOST_DAYS * DAY);
            for g in &mut self.ghosts {
                if left == 0 {
                    break;
                }
                left -= g.advance(sea, goal, left);
            }
        }
        left > 0 && self.done(now)
    }

    pub fn done(&self, now: f64) -> bool {
        self.bottles.iter().all(|b| b.done(now))
            && self
                .ghosts
                .iter()
                .all(|g| g.done_to(g.t0 + GHOST_DAYS * DAY))
    }
}

impl Default for Fleet {
    fn default() -> Self {
        Fleet::new()
    }
}

fn d_seed(t0: f64, k: u64) -> u64 {
    (t0 as u64)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(k.wrapping_mul(0x85EB_CA6B))
}
