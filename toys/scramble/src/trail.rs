//! A crosser's trail: the last few seconds of where its pen has been, a point every `STEP` metres, each
//! with the time it was set down. Ink older than `LASTS` is gone, stroke by stroke from the tail, so what
//! is on the paper is always the crossing now, never every crossing laid over the last.

use crate::site::V2;

/// How many points a trail keeps.
pub const CAP: usize = 48;
/// How far a crosser goes between points (m), and the reader's walker (it keeps a longer trail).
pub const STEP: f32 = 0.45;
pub const STEP_YOURS: f32 = 0.9;
/// How long a crosser's ink lasts (s), and the reader's.
pub const LASTS: f32 = 5.0;
pub const LASTS_YOURS: f32 = 30.0;

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub at: V2,
    pub t: f32,
}

#[derive(Clone, Debug)]
pub struct Trail {
    pts: [Point; CAP],
    head: u8,
    n: u8,
}

impl Default for Trail {
    fn default() -> Trail {
        Trail {
            pts: [Point {
                at: [0.0; 2],
                t: -1e9,
            }; CAP],
            head: 0,
            n: 0,
        }
    }
}

impl Trail {
    pub fn clear(&mut self) {
        self.n = 0;
    }

    pub fn push(&mut self, p: Point) {
        self.head = ((self.head as usize + 1) % CAP) as u8;
        self.pts[self.head as usize] = p;
        self.n = (self.n as usize + 1).min(CAP) as u8;
    }

    /// The newest point, if any.
    pub fn last(&self) -> Option<Point> {
        (self.n > 0).then(|| self.pts[self.head as usize])
    }

    /// The points newest first, as long as they are younger than `lasts` at `now`.
    pub fn recent(&self, now: f32, lasts: f32) -> impl Iterator<Item = Point> + '_ {
        (0..self.n as usize)
            .map(move |k| self.pts[(self.head as usize + CAP - k) % CAP])
            .take_while(move |p| now - p.t < lasts)
    }

    /// Sets every point's time back by `by` seconds (the clocks are set back together).
    pub fn shift(&mut self, by: f32) {
        self.pts.iter_mut().for_each(|p| p.t -= by);
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
}
