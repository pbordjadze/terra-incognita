//! What the rings say, and who is in the sea, as the picture shows them.
//!
//! **Crossings.** Two rings of one whale's answers, measured from two places, cross at two points, and the
//! answering whale was at one of them (as the SOFAR stations found a raft's charge from the waits at two
//! listening posts). A third ring picks which: the point it passes through is lit full, the other dimmed.
//! The answerer may have swum on since; a crossing is where it was when it answered, never where it is.
//!
//! **Who is here.** Once a friend has been in the sea, a row of small cut-out whales stands in the sky: this
//! one, then every other, a friend's lit from behind by a ring in the style of their rings on the chart, the
//! sea's own dark. A friend coming in flares as they come; a friend going leaves their whale to the sea, and
//! its light goes out.

use crate::world::{dist, Ring, Who, World, RING_S, WHALES};

/// How far apart two calls must have been for their rings' crossing to mean anything (km).
const BASE_KM: f64 = 12.0;
/// How near a third ring must pass a crossing to choose it (km).
const AGREE_KM: f64 = 40.0;
/// Rings that miss each other by this little (km) are taken to touch.
const TOUCH_KM: f64 = 40.0;
/// How long a friend's whale stays in the sky's row after they leave (s).
const LINGER_S: f64 = 7.0;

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
        let chosen = pts.iter().any(agrees);
        for p in &pts {
            let k = match (chosen, agrees(p), pts.len()) {
                (true, true, _) => 1.0,
                (true, false, _) => 0.2,
                (false, _, 1) => 0.9,
                _ => 0.65,
            };
            out.push(Mark {
                at: *p,
                who,
                strength: light * k,
            });
        }
    }
    out.sort_by(|x, y| y.strength.total_cmp(&x.strength));
    out.truncate(4);
    out
}

/// The sky's row of whales: for each seat, how lit from behind (a friend's), how shown, and its flare.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seat {
    pub lit: f64,
    pub shown: f64,
    pub flare: f64,
    left: f64,
    was_friend: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Presence {
    pub seats: [Seat; WHALES],
    /// Whether a friend has been in this sea: the row shows only then.
    pub ever: bool,
}

impl Presence {
    /// One step: `news` is who came (true) and went (false) since the last.
    pub fn step(&mut self, world: &World, news: &[(usize, bool)], dt: f64) {
        let now = world.now;
        for (s, came) in news {
            if let Some(seat) = self.seats.get_mut(*s) {
                seat.flare = 1.0;
                if !*came {
                    seat.left = now;
                }
            }
        }
        for (i, seat) in self.seats.iter_mut().enumerate() {
            let w = &world.whales[i];
            let friend = w.who == Who::Friend && w.pos[0] < 9e4;
            if friend {
                self.ever = true;
            }
            if seat.was_friend && !friend && seat.left < now - 0.5 {
                seat.left = now;
            }
            seat.was_friend = friend;
            let lingers = w.here() && now - seat.left < LINGER_S && now >= seat.left;
            let shown = if i == world.me || friend || lingers {
                1.0
            } else {
                0.0
            };
            let lit = if friend { 1.0 } else { 0.0 };
            let k = (dt * 2.0).min(1.0);
            seat.shown += (shown - seat.shown) * k;
            seat.lit += (lit - seat.lit) * (dt * 1.4).min(1.0);
            seat.flare *= (-dt / 0.9).exp();
        }
        if !self.ever {
            for seat in self.seats.iter_mut() {
                seat.shown = 0.0;
            }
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
        assert!(m[0].strength > m[1].strength * 3.0);
    }

    #[test]
    fn rings_that_miss_far_do_not_cross() {
        let a = ring([0.0, 0.0], 100.0);
        let b = ring([500.0, 0.0], 100.0);
        assert!(cross(&a, &b).is_empty());
        assert!(cross(&a, &ring([0.0, 1.0], 400.0)).is_empty());
    }
}
