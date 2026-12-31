//! The man with the hammer: a visitor in a bowler hat and a dark coat, up on a boulder in the middle of the
//! field, playing the ringers round him in short phrases as Dr. John J. Ott played the rocks of Stony
//! Garden for the Buckwampun Historical Society in June 1890. He rests when you play and starts again
//! when you stop. Now and then he climbs to another boulder with other ringers round it.

use crate::field::{Field, Rng};

/// A boulder he can stand on, and the ringers in his reach from it.
#[derive(Clone, Debug)]
pub struct Stand {
    pub rock: usize,
    pub reach: Vec<usize>,
}

/// A note of his phrase: when (s into it), which rock, how hard.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beat {
    pub at: f64,
    pub rock: usize,
    pub vel: f32,
}

/// The longest phrase.
const MOST: usize = 12;

pub struct Player {
    pub stands: Vec<Stand>,
    pub on: usize,
    phrase: [Beat; MOST],
    len: usize,
    /// the next beat to play, and when the phrase began (sim s)
    next: usize,
    began: f64,
    /// phrases played from this stand
    played: u32,
    /// he waits until then (sim s): a rest between phrases, or quiet while you play
    pub wait_until: f64,
    rng: Rng,
    /// the swing: the rock he is about to strike (or just struck) and when the stroke lands
    pub aim: Option<usize>,
    pub lands: f64,
    /// when the stroke before landed (a quick run keeps the hammer up between strokes)
    pub prev: f64,
    /// climbing: from which stand, since when (s)
    pub climb: Option<(usize, f64)>,
}

/// How long a stroke takes from the hammer raised to the stone (s).
pub const STROKE: f64 = 0.22;
/// How far a man on a boulder can reach with a hammer (m, from his feet).
const REACH: f32 = 2.1;

impl Player {
    pub fn new(field: &Field) -> Player {
        let mut stands = Vec::new();
        // boulders in the middle distance, in view on any screen, with several ringers round them
        for (i, r) in field.rocks.iter().enumerate() {
            // (from a little left of the middle to the right: the near left is left clear for your own strokes)
            let x = r.c[0] / r.c[2];
            if !(8.5..12.5).contains(&r.c[2]) || !(-0.1..0.2).contains(&x) || r.r[1] < 0.25 {
                continue;
            }
            let reach: Vec<usize> = field
                .rocks
                .iter()
                .enumerate()
                .filter(|&(j, q)| {
                    j != i && q.ringer && {
                        let dx = q.c[0] - r.c[0];
                        let dz = q.c[2] - r.c[2];
                        (dx * dx + dz * dz).sqrt() < REACH + q.r[0].max(q.r[2]) * 0.5
                    }
                })
                .map(|(j, _)| j)
                .collect();
            let mut pitches: Vec<i32> =
                reach.iter().map(|&j| field.rocks[j].tuned as i32).collect();
            pitches.sort_unstable();
            pitches.dedup();
            if pitches.len() >= 2 {
                stands.push(Stand { rock: i, reach });
            }
        }
        // the three that hold the most notes (and, among those, stand highest, so he is seen)
        stands.sort_by(|a, b| {
            let h = |s: &Stand| s.reach.len() as f32 + field.rocks[s.rock].r[1];
            h(b).total_cmp(&h(a))
        });
        // three, a few metres apart, so a climb is seen
        let mut apart: Vec<Stand> = Vec::new();
        for st in stands {
            let c = field.rocks[st.rock].c;
            let far = apart.iter().all(|a| {
                let d = field.rocks[a.rock].c;
                (c[0] - d[0]).hypot(c[2] - d[2]) > 1.8
            });
            if far && apart.len() < 3 {
                apart.push(st);
            }
        }
        let mut stands = apart;
        if stands.is_empty() {
            stands.push(Stand {
                rock: 0,
                reach: Vec::new(),
            });
        }
        Player {
            stands,
            on: 0,
            phrase: [Beat::default(); MOST],
            len: 0,
            next: 0,
            began: 0.0,
            played: 0,
            wait_until: 0.6,
            rng: Rng(0x0077_1890),
            aim: None,
            lands: -10.0,
            prev: -10.0,
            climb: None,
        }
    }

    pub fn stand(&self) -> &Stand {
        &self.stands[self.on.min(self.stands.len() - 1)]
    }

    /// A phrase over his ringers: a walk up and down their pitches in a lilting rhythm, the last note long.
    fn compose(&mut self, field: &Field) {
        let mut reach = self.stand().reach.clone();
        reach.sort_by(|&a, &b| field.rocks[a].tuned.total_cmp(&field.rocks[b].tuned));
        self.len = 0;
        if reach.is_empty() {
            return;
        }
        let n = 6 + (self.rng.f() * 5.0) as usize;
        let mut k = (self.rng.f() * reach.len() as f32) as usize % reach.len();
        let mut t = 0.0;
        let beat = 0.27 + 0.06 * self.rng.f() as f64;
        for i in 0..n.min(MOST) {
            self.phrase[i] = Beat {
                at: t,
                rock: reach[k],
                vel: 0.55 + 0.35 * self.rng.f(),
            };
            self.len += 1;
            // a step to a neighbour pitch mostly, sometimes a leap or a repeat
            let r = self.rng.f();
            let step: i32 = if r < 0.4 {
                1
            } else if r < 0.75 {
                -1
            } else if r < 0.88 {
                2
            } else {
                0
            };
            k = (k as i32 + step).rem_euclid(reach.len() as i32) as usize;
            t += beat * if self.rng.f() < 0.3 { 2.0 } else { 1.0 };
        }
    }

    /// Runs him to `t`: returns the rock his hammer lands on now, if it does.
    pub fn run(&mut self, field: &Field, t: f64, quiet: bool) -> Option<(usize, f32)> {
        if let Some((_, since)) = self.climb {
            if t - since > 1.6 {
                self.climb = None;
            }
            return None;
        }
        if quiet {
            // someone else is playing: he finishes no phrase, rests his hammer
            self.wait_until = self.wait_until.max(t + 0.8);
            self.len = 0;
            self.aim = None;
            return None;
        }
        if t < self.wait_until {
            return None;
        }
        if self.len == 0 || self.next >= self.len {
            if self.len > 0 {
                // a phrase done: a rest, and after three a climb to another boulder
                self.len = 0;
                self.played += 1;
                self.wait_until = t + 1.6 + 2.0 * self.rng.f() as f64;
                if self.played >= 2 && self.stands.len() > 1 {
                    self.played = 0;
                    let from = self.on;
                    self.on = (self.on + 1) % self.stands.len();
                    self.climb = Some((from, t));
                    self.wait_until += 1.6;
                }
                return None;
            }
            self.compose(field);
            self.next = 0;
            self.began = t + STROKE;
        }
        let b = self.phrase[self.next];
        let mut at = self.began + b.at;
        // fallen behind (a pause, a slow stretch): the rest of the phrase moves on from now at its own pace,
        // never a burst of overdue strokes a frame apart
        if t - at > STROKE {
            self.began += t - at;
            at = t;
        }
        // raise the hammer a stroke before
        if t >= at - STROKE && self.lands != at {
            self.aim = Some(b.rock);
            self.prev = self.lands;
            self.lands = at;
        }
        if t >= at {
            self.next += 1;
            return Some((b.rock, b.vel));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn he_has_somewhere_to_stand() {
        let f = crate::field::Field::new();
        let p = super::Player::new(&f);
        assert!(p.stands.len() >= 2, "{}", p.stands.len());
        for s in &p.stands {
            assert!(s.reach.len() >= 2);
            let z = f.rocks[s.rock].c[2];
            assert!((8.5..12.5).contains(&z));
        }
    }
}

#[cfg(test)]
mod climbs {
    #[test]
    fn he_moves_on() {
        let f = crate::field::Field::new();
        let mut p = super::Player::new(&f);
        let mut t = 0.0;
        let mut moved = 0;
        let mut hits = 0;
        while t < 40.0 {
            if p.run(&f, t, false).is_some() {
                hits += 1;
            }
            if p.climb.is_some_and(|c| (c.1 - t).abs() < 1e-9) {
                moved += 1;
            }
            t += 1.0 / 60.0;
        }
        println!("stands {} hits {hits} climbs {moved}", p.stands.len());
        assert!(moved >= 1);
    }

    #[test]
    fn after_a_pause_his_phrase_goes_on_unhurried() {
        let f = crate::field::Field::new();
        let mut p = super::Player::new(&f);
        let mut t = 0.0;
        // into a phrase: two strokes struck
        let mut hits = 0;
        while hits < 2 && t < 60.0 {
            hits += usize::from(p.run(&f, t, false).is_some());
            t += 1.0 / 60.0;
        }
        assert_eq!(hits, 2);
        // five seconds away, then a frame at a time again: no two strokes closer than his own pace
        t += 5.0;
        let mut last: Option<f64> = None;
        for _ in 0..120 {
            if p.run(&f, t, false).is_some() {
                if let Some(l) = last {
                    assert!(t - l > 0.1, "two strokes {:.3} s apart", t - l);
                }
                last = Some(t);
            }
            t += 1.0 / 60.0;
        }
    }
}
