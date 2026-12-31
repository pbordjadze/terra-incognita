//! Rounds, seats and the circle's shape, on the kit's shared pieces (`toy_kit::rounds`, `toy_kit::seats`).
//! The kecak is cooperative: the whole table plays one result (`Play::Together`). A round is one passage
//! of the chant, forty seconds at most; it is held when the fire reaches the top, and three held in a row is
//! the match. A passage that runs out its time is lost, and the match ends there.
//!
//! The six seats are the kit's six round the screen's edges; each seat's arc of the circle is the part of
//! the ring of men that lies in that seat's part of the screen, so a finger lands in the arc it sees as its
//! own. Every place here is in points, as the fingers are.

use std::f64::consts::TAU;
pub use toy_kit::rounds::{Event, Match, Outcome, Play, Rules, Stage};
pub use toy_kit::seats::Seats;

/// The circle is cut into six parts, one a seat: up to six people round a table.
pub const SEATS: usize = 6;
/// The men of one arc's front row: one for each pulse of the cycle, from its player's left.
pub const MEN: usize = 8;
/// The longest a passage runs (s) before the leader stops it.
pub const PASSAGE: f64 = 40.0;
/// The end of a passage: the whole circle's arms up, then the cut-off (s).
pub const END: f64 = 2.2;
/// The end of the match held: the arms stay up longer, the fire at its greatest and every lamp blazing,
/// before the cut-off (s).
pub const WON_END: f64 = 3.6;
/// The men lying back after it (s), before the next passage starts by itself.
pub const REST: f64 = 2.4;
/// Passages held in a row for the match.
pub const HELD: u32 = 3;
/// How long the match's end stands before the circle sits up and chants on alone (s).
pub const AFTER: f64 = 8.5;

/// The match's shape: the whole table together, three held in a row, no count-in (the touch that starts
/// a passage is its first call).
pub fn rules() -> Rules {
    Rules {
        players: SEATS,
        play: Play::Together,
        first_to: HELD,
        countdown: 0.0,
        point_pause: END + REST,
        won_pause: WON_END + 1.0,
    }
}

/// The ring of men on the screen: an ellipse filling it (a circle on a square screen), and each seat's
/// arc of it, as a range of the ellipse's angle.
#[derive(Clone, Debug)]
pub struct Ring {
    /// the centre and the semi-axes (points)
    pub centre: [f64; 2],
    pub axes: [f64; 2],
    /// each seat's arc: from its player's left to their right (the angle may run either way)
    pub arcs: [[f64; 2]; SEATS],
}

/// The ring's size on the screen, a fraction of each side.
const FILL: f64 = 0.37;
/// Each seat's strip of plastic, outside the men: its inner edge (a fraction of the ring), its outer edge at
/// least, and the least it is across in points, so a thumb covers no more than it (the ring is drawn in on
/// a narrow screen to make the room).
pub const STRIP: [f64; 2] = [1.06, 1.32];
const STRIP_PT: f64 = 62.0;
/// The space kept between a strip and the screen's edge (points).
const MARGIN: f64 = 3.0;

impl Ring {
    pub fn new(seats: &Seats, size: [f64; 2]) -> Ring {
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        let fit = |side: f64| (side * FILL).min((side * 0.5 - MARGIN - STRIP_PT) / STRIP[0]);
        let mut r = Ring {
            centre: [w * 0.5, h * 0.5],
            axes: [fit(w).max(w * 0.2), fit(h).max(h * 0.2)],
            arcs: [[0.0; 2]; SEATS],
        };
        r.arcs = r.find_arcs(seats);
        r
    }

    /// A point of the ring scaled by `s` (1 the front row) at angle `a`.
    pub fn at(&self, a: f64, s: f64) -> [f64; 2] {
        [
            self.centre[0] + a.cos() * self.axes[0] * s,
            self.centre[1] + a.sin() * self.axes[1] * s,
        ]
    }

    /// The strip's inner and outer edges at angle `a`, as fractions of the ring there.
    pub fn strip(&self, a: f64) -> [f64; 2] {
        let r = (a.cos() * self.axes[0])
            .hypot(a.sin() * self.axes[1])
            .max(1.0);
        [STRIP[0], STRIP[1].max(STRIP[0] + STRIP_PT / r)]
    }

    /// The row the counts are drawn on at angle `a`: the strip's middle.
    pub fn row(&self, a: f64) -> f64 {
        let [i, o] = self.strip(a);
        0.5 * (i + o)
    }

    /// The angle along seat `i`'s arc at `u` (0 its player's left end, 1 its right).
    pub fn along(&self, i: usize, u: f64) -> f64 {
        let [a, b] = self.arcs[i.min(SEATS - 1)];
        a + (b - a) * u
    }

    /// Where man `k` of seat `i`'s front row sits (the angle), evenly along its arc.
    pub fn man(&self, i: usize, k: usize) -> f64 {
        self.along(i, (k as f64 + 0.5) / MEN as f64)
    }

    /// Each seat's arc: the run of the ring that lies in its part of the screen, sampled round the ring,
    /// ordered from the player's left (their seat's own x). A seat the ring misses keeps a sixth of it.
    fn find_arcs(&self, seats: &Seats) -> [[f64; 2]; SEATS] {
        const N: usize = 720;
        let owner: Vec<Option<usize>> = (0..N)
            .map(|k| seats.at(self.at(TAU * k as f64 / N as f64, 1.0)))
            .collect();
        let mut arcs = [[0.0; 2]; SEATS];
        for (i, arc) in arcs.iter_mut().enumerate() {
            // the run starts where the sample before isn't this seat's
            let start = (0..N).find(|&k| owner[k] == Some(i) && owner[(k + N - 1) % N] != Some(i));
            let Some(start) = start else {
                let a = TAU * (0.25 - i as f64 / SEATS as f64);
                *arc = [a - TAU / 12.0, a + TAU / 12.0];
                continue;
            };
            let len = (0..N)
                .take_while(|&j| owner[(start + j) % N] == Some(i))
                .count();
            let a0 = TAU * start as f64 / N as f64;
            let a1 = TAU * (start + len) as f64 / N as f64;
            let seat = seats.seat(i);
            let (x0, x1) = (
                seat.to_local(self.at(a0, 1.0))[0],
                seat.to_local(self.at(a1, 1.0))[0],
            );
            *arc = if x0 <= x1 { [a0, a1] } else { [a1, a0] };
        }
        arcs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seat_has_its_arc_and_its_men_are_in_it() {
        for size in [
            [393.0, 852.0],
            [1032.0, 1376.0],
            [1376.0, 1032.0],
            [500.0, 500.0],
        ] {
            let seats = Seats::facing(SEATS, size);
            let ring = Ring::new(&seats, size);
            for i in 0..SEATS {
                for k in 0..MEN {
                    let p = ring.at(ring.man(i, k), 1.0);
                    assert_eq!(seats.at(p), Some(i), "{size:?} seat {i} man {k}");
                }
                // left to right for its player
                let s = seats.seat(i);
                let x0 = s.to_local(ring.at(ring.man(i, 0), 1.0))[0];
                let x7 = s.to_local(ring.at(ring.man(i, MEN - 1), 1.0))[0];
                assert!(x0 < x7, "{size:?} seat {i}");
            }
        }
    }
}
