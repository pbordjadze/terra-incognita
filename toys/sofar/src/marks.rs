//! What the rings say, and who is in the sea, as the picture shows them.
//!
//! **Crossings.** Two rings of one whale's answers, measured from two places, cross at two points, and the
//! answering whale was at one of them (as the SOFAR stations found a raft's charge from the waits at two
//! listening posts). A third ring picks which, and is lit full; until there is one, the point nearer the
//! answerer is lit a little less (so each find is one spark and one column of warm air rising over it,
//! the same on every phone). The
//! answerer may have swum on since; a crossing is where it was when it answered, never where it is.
//!
//! **Who is here.** While friends are in the sea, each of their whales stands cut out at the lens's rim
//! (the same seat in the same place on every phone), sparking at its head whenever they call, as this
//! whale sparks at its own. A friend coming slides theirs in and it sparks, its crack going out as a wave
//! in their mark; a friend going leaves their whale to the sea, and theirs sparks once more and slides out.

use crate::world::{dist, Ring, Who, World, RING_S, WHALES};

/// How far apart two calls must have been for their rings' crossing to mean anything (km).
const BASE_KM: f64 = 12.0;
/// How near a third ring must pass a crossing to choose it (km).
const AGREE_KM: f64 = 40.0;
/// Rings that miss each other by this little (km) are taken to touch.
const TOUCH_KM: f64 = 40.0;

/// A crossing: where (km on the chart), whose rings, how bright (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub at: [f64; 2],
    pub who: usize,
    pub strength: f64,
}

/// A ring's light now, as the picture draws it.
pub fn ring_light(r: &Ring, now: f64) -> f64 {
    let age = now - r.born;
    let fade = (1.0 - age / RING_S).clamp(0.0, 1.0);
    let grow = (age / 0.6).clamp(0.0, 1.0);
    fade.sqrt() * grow
}

/// Where two rings cross (none, one where they barely touch, or two).
pub fn cross(a: &Ring, b: &Ring) -> Vec<[f64; 2]> {
    let d = dist(a.at, b.at);
    if !(d.is_finite() && d > 1e-6) {
        return Vec::new();
    }
    let u = [(b.at[0] - a.at[0]) / d, (b.at[1] - a.at[1]) / d];
    let along = |k: f64| [a.at[0] + u[0] * k, a.at[1] + u[1] * k];
    if d > a.r + b.r {
        // apart: they touch on the line between, if near enough
        return if d - a.r - b.r < TOUCH_KM {
            vec![along(a.r + (d - a.r - b.r) * 0.5)]
        } else {
            Vec::new()
        };
    }
    if d < (a.r - b.r).abs() {
        // one inside the other: they touch on the side the inner one leans to
        let gap = (a.r - b.r).abs() - d;
        if gap >= TOUCH_KM {
            return Vec::new();
        }
        let k = if a.r > b.r {
            a.r - gap * 0.5
        } else {
            -(a.r + gap * 0.5)
        };
        return vec![along(k)];
    }
    let x = (d * d + a.r * a.r - b.r * b.r) / (2.0 * d);
    let h = (a.r * a.r - x * x).max(0.0).sqrt();
    let m = along(x);
    vec![
        [m[0] - u[1] * h, m[1] + u[0] * h],
        [m[0] + u[1] * h, m[1] - u[0] * h],
    ]
}

/// The crossings of every whale's rings now, at most four, the brightest first.
pub fn crossings(world: &World) -> Vec<Mark> {
    let now = world.now;
    let mut out = Vec::new();
    for who in 0..WHALES {
        let rs: Vec<&Ring> = world.rings.iter().filter(|r| r.who == who).collect();
        let Some(a) = rs.last() else {
            continue;
        };
        // the latest ring and the latest before it made from far enough away
        let Some(b) = rs
            .iter()
            .rev()
            .skip(1)
            .find(|b| dist(b.at, a.at) >= BASE_KM)
        else {
            continue;
        };
        let light = ring_light(a, now).min(ring_light(b, now));
        if light < 0.01 {
            continue;
        }
        let pts = cross(a, b);
        // a third ring, from somewhere else again, to choose between them
        let third = rs.iter().rev().find(|c| {
            !std::ptr::eq(**c, *a)
                && !std::ptr::eq(**c, *b)
                && dist(c.at, a.at) >= BASE_KM
                && dist(c.at, b.at) >= BASE_KM
        });
        let agrees = |p: &[f64; 2]| third.is_some_and(|c| (dist(*p, c.at) - c.r).abs() < AGREE_KM);
        // one shaft a find: the point the third ring agrees with, else the one nearer the answerer
        let near = world
            .whales
            .get(who)
            .map(|w| w.pos)
            .filter(|p| p[0].is_finite() && p[1].is_finite() && p[0].abs() < 9e4);
        let off = |p: &[f64; 2]| near.map_or(0.0, |n| dist(*p, n));
        let (p, k) = match pts.iter().find(|p| agrees(p)) {
            Some(p) => (*p, 1.0),
            None => {
                let Some(p) = pts.iter().min_by(|x, y| off(x).total_cmp(&off(y))) else {
                    continue;
                };
                (*p, 0.85)
            }
        };
        out.push(Mark {
            at: p,
            who,
            strength: light * k,
        });
    }
    out.sort_by(|x, y| y.strength.total_cmp(&x.strength));
    out.truncate(4);
    out
}

/// Each whale a friend swims at the lens's rim (this one's too, though it is drawn at its own head) while
/// friends are here: how far slid in (0..1), and the spark as it comes or goes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gap {
    pub lit: f64,
    pub flare: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Presence {
    pub gaps: [Gap; WHALES],
}

impl Presence {
    /// One step: `news` is who came (true) and went (false) since the last.
    pub fn step(&mut self, world: &World, news: &[(usize, bool)], dt: f64) {
        for (s, _) in news {
            if let Some(b) = self.gaps.get_mut(*s) {
                b.flare = 1.0;
            }
        }
        let friend = |w: &crate::world::Whale| w.who == Who::Friend && w.pos[0] < 9e4;
        let with = world.whales.iter().any(friend);
        for (i, b) in self.gaps.iter_mut().enumerate() {
            let w = &world.whales[i];
            let on = with && (i == world.me || friend(w));
            // (slid in briskly, drawn out slowly)
            let k = if on { dt * 2.5 } else { dt * 0.8 };
            b.lit += ((on as u8 as f64) - b.lit) * k.min(1.0);
            b.flare *= (-dt / 0.7).exp();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(at: [f64; 2], r: f64) -> Ring {
        Ring {
            at,
            r,
            born: 0.0,
            who: 1,
        }
    }

    #[test]
    fn two_rings_cross_where_the_whale_was() {
        let whale = [300.0, 400.0];
        let a = ring([0.0, 0.0], dist([0.0, 0.0], whale));
        let b = ring([120.0, -40.0], dist([120.0, -40.0], whale));
        let pts = cross(&a, &b);
        assert_eq!(pts.len(), 2);
        assert!(pts.iter().any(|p| dist(*p, whale) < 1.0), "{pts:?}");
    }

    #[test]
    fn a_third_ring_chooses() {
        let whale = [300.0, 400.0];
        let mut w = World::new(Vec::new());
        w.now = 5.0;
        for at in [[0.0, 0.0], [120.0, -40.0], [-90.0, 150.0]] {
            w.rings.push(ring(at, dist(at, whale)));
        }
        let m = crossings(&w);
        assert!(dist(m[0].at, whale) < 1.0, "{m:?}");
        assert_eq!(m.len(), 1, "one shaft a find: {m:?}");
    }

    #[test]
    fn rings_that_miss_far_do_not_cross() {
        let a = ring([0.0, 0.0], 100.0);
        let b = ring([500.0, 0.0], 100.0);
        assert!(cross(&a, &b).is_empty());
        assert!(cross(&a, &ring([0.0, 1.0], 400.0)).is_empty());
    }
}
