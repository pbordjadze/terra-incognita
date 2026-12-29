//! Seats: one screen shared by several people at once, each touching their own part of it (a duel on one
//! phone, a party round an iPad on a table). [`Seats::facing`] lays the seats out round the screen's edges,
//! each facing its own edge, so a toy can draw each player's things the right way up for them; a finger
//! belongs to the seat it came down in until it lifts ([`Seats::finger`]), wherever it wanders.
//!
//! Every place here is in points, as the toy's fingers are. A seat's own frame ([`Seat::to_local`]) has its
//! x across from that player's left hand and its y from their edge inward, so "toward the middle" is +y for
//! everyone.

use crate::{Phase, PointerEvent};
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};

/// The edge of the screen a player sits at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Edge {
    Bottom,
    Top,
    Left,
    Right,
}

impl Edge {
    /// How far (radians, clockwise on the screen) something drawn upright for the screen turns to be upright
    /// for the player at this edge: 0 at the bottom, π at the top, π/2 at the left, -π/2 at the right.
    pub fn angle(self) -> f64 {
        match self {
            Edge::Bottom => 0.0,
            Edge::Top => PI,
            Edge::Left => FRAC_PI_2,
            Edge::Right => -FRAC_PI_2,
        }
    }

    /// The player's "up" (toward the middle) as a screen direction, y down.
    pub fn up(self) -> [f64; 2] {
        let a = self.angle();
        [a.sin(), -a.cos()]
    }
}

/// One player's part of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub edge: Edge,
    /// Its part of the screen: x, y, width, height (points).
    pub rect: [f64; 4],
}

impl Seat {
    /// The seat's size in its own frame: across (along its edge) and deep (from its edge inward), points.
    pub fn size(&self) -> [f64; 2] {
        let [_, _, w, h] = self.rect;
        match self.edge {
            Edge::Bottom | Edge::Top => [w, h],
            Edge::Left | Edge::Right => [h, w],
        }
    }

    /// A point in the seat's own frame (x from the player's left, y from their edge inward, points) on the
    /// screen.
    pub fn to_screen(&self, q: [f64; 2]) -> [f64; 2] {
        let [x, y, w, h] = self.rect;
        match self.edge {
            Edge::Bottom => [x + q[0], y + h - q[1]],
            Edge::Top => [x + w - q[0], y + q[1]],
            Edge::Left => [x + q[1], y + q[0]],
            Edge::Right => [x + w - q[1], y + h - q[0]],
        }
    }

    /// A screen point in the seat's own frame (the inverse of [`Seat::to_screen`]; a point outside the seat
    /// comes out past 0 or its size).
    pub fn to_local(&self, p: [f64; 2]) -> [f64; 2] {
        let [x, y, w, h] = self.rect;
        match self.edge {
            Edge::Bottom => [p[0] - x, y + h - p[1]],
            Edge::Top => [x + w - p[0], p[1] - y],
            Edge::Left => [p[1] - y, p[0] - x],
            Edge::Right => [y + h - p[1], x + w - p[0]],
        }
    }

    /// The angle a thing drawn upright turns to face this player ([`Edge::angle`]).
    pub fn angle(&self) -> f64 {
        self.edge.angle()
    }

    /// The seat's middle on the screen.
    pub fn middle(&self) -> [f64; 2] {
        let [x, y, w, h] = self.rect;
        [x + w * 0.5, y + h * 0.5]
    }

    /// Whether a screen point is in the seat (its left and top edges in, its right and bottom out, so seats
    /// that share an edge never both hold a point).
    pub fn contains(&self, p: [f64; 2]) -> bool {
        let [x, y, w, h] = self.rect;
        p[0] >= x && p[0] < x + w && p[1] >= y && p[1] < y + h
    }
}

/// The most seats one screen is laid out for.
pub const MOST: usize = 6;

/// The seats round one screen, and which seat each finger down belongs to.
#[derive(Clone, Debug)]
pub struct Seats {
    seats: Vec<Seat>,
    size: [f64; 2],
    fingers: HashMap<u64, usize>,
}

impl Seats {
    /// `n` seats (1 to [`MOST`]; more or fewer are held to it) round a screen `size` points: one is the
    /// whole screen; two face each other across the middle, on the short edges (the bottom and top of a phone
    /// held upright, its left and right on its side); three to six go round the edges, the most along the
    /// long ones, as people sit round a phone flat on a table.
    pub fn facing(n: usize, size: [f64; 2]) -> Seats {
        let mut s = Seats {
            seats: Vec::new(),
            size,
            fingers: HashMap::new(),
        };
        s.lay(n.clamp(1, MOST));
        s
    }

    /// How many seats.
    pub fn len(&self) -> usize {
        self.seats.len()
    }

    /// Never: there is always a seat.
    pub fn is_empty(&self) -> bool {
        self.seats.is_empty()
    }

    /// Seat `i` (held to the last).
    pub fn seat(&self, i: usize) -> &Seat {
        &self.seats[i.min(self.seats.len() - 1)]
    }

    pub fn iter(&self) -> impl Iterator<Item = &Seat> {
        self.seats.iter()
    }

    /// The screen was resized: the same seats, laid out again.
    pub fn resize(&mut self, size: [f64; 2]) {
        self.size = size;
        self.lay(self.seats.len());
    }

    /// Someone sat down or got up: `n` seats now. Fingers down in a seat that has gone belong to no one.
    pub fn set_count(&mut self, n: usize) {
        let n = n.clamp(1, MOST);
        self.lay(n);
        self.fingers.retain(|_, s| *s < n);
    }

    /// The seat under a screen point, if any (none for a point off the screen or not a number). The screen's
    /// own far edges are in, as is the rounding where seats meet.
    pub fn at(&self, p: [f64; 2]) -> Option<usize> {
        if !(p[0].is_finite() && p[1].is_finite()) {
            return None;
        }
        let [w, h] = [self.size[0].max(1.0), self.size[1].max(1.0)];
        if p[0] < 0.0 || p[1] < 0.0 || p[0] > w || p[1] > h {
            return None;
        }
        let q = [p[0].min(w - 1e-6), p[1].min(h - 1e-6)];
        self.seats.iter().position(|s| s.contains(q)).or_else(|| {
            // a hair between two seats' rounded edges: the nearest middle's
            (0..self.seats.len()).min_by(|&a, &b| {
                let d = |i: usize| {
                    let m = self.seats[i].middle();
                    (m[0] - q[0]).hypot(m[1] - q[1])
                };
                d(a).total_cmp(&d(b))
            })
        })
    }

    /// The seat a finger belongs to: the one it came down in, for as long as it is down, wherever it goes.
    /// A lift or cancel lets it go (and still says whose it was). A move or lift of a finger never seen
    /// down is the seat under it.
    pub fn finger(&mut self, e: &PointerEvent) -> Option<usize> {
        match e.phase {
            Phase::Down => {
                let s = self.at([e.x, e.y]);
                match s {
                    // (fingers never lifted, past any hand's, are forgotten)
                    Some(s) if self.fingers.len() < 32 || self.fingers.contains_key(&e.id) => {
                        self.fingers.insert(e.id, s)
                    }
                    _ => self.fingers.remove(&e.id),
                };
                s
            }
            Phase::Move => self
                .fingers
                .get(&e.id)
                .copied()
                .or_else(|| self.at([e.x, e.y])),
            Phase::Up | Phase::Cancel => self.fingers.remove(&e.id).or_else(|| self.at([e.x, e.y])),
        }
    }

    /// How many fingers are down in seat `i`.
    pub fn down_in(&self, i: usize) -> usize {
        self.fingers.values().filter(|&&s| s == i).count()
    }

    /// Every finger lifted at once (the toy was paused or put away).
    pub fn lift_all(&mut self) {
        self.fingers.clear();
    }

    fn lay(&mut self, n: usize) {
        let [w, h] = [self.size[0].max(1.0), self.size[1].max(1.0)];
        // laid out upright (the short edges at the bottom and top), then turned if the screen is on its side
        let upright = h >= w;
        let (sw, sh) = if upright { (w, h) } else { (h, w) };
        self.seats = layout(n)
            .iter()
            .map(|&(edge, [fx, fy, fw, fh])| {
                let r = [fx * sw, fy * sh, fw * sw, fh * sh];
                if upright {
                    Seat { edge, rect: r }
                } else {
                    turned(edge, r, sw)
                }
            })
            .collect();
    }
}

/// An upright layout's seat on a screen on its side (`upright_w` is the upright's width, the screen's height
/// now).
fn turned(edge: Edge, [x, y, w, h]: [f64; 4], upright_w: f64) -> Seat {
    // the upright screen (W wide, H tall) turned a quarter counter-clockwise: its point (x, y) lands at
    // (y, W - x) on the screen on its side (H wide, W tall), its bottom edge on the right, its top on the left
    let rect = [y, upright_w - x - w, h, w];
    let edge = match edge {
        Edge::Bottom => Edge::Right,
        Edge::Top => Edge::Left,
        Edge::Left => Edge::Bottom,
        Edge::Right => Edge::Top,
    };
    Seat { edge, rect }
}

/// The seats of an upright screen, as fractions of its width and height.
fn layout(n: usize) -> Vec<(Edge, [f64; 4])> {
    use Edge::*;
    match n {
        1 => vec![(Bottom, [0.0, 0.0, 1.0, 1.0])],
        2 => vec![(Bottom, [0.0, 0.5, 1.0, 0.5]), (Top, [0.0, 0.0, 1.0, 0.5])],
        3 => vec![
            (Bottom, [0.0, 2.0 / 3.0, 1.0, 1.0 / 3.0]),
            (Right, [0.5, 0.0, 0.5, 2.0 / 3.0]),
            (Left, [0.0, 0.0, 0.5, 2.0 / 3.0]),
        ],
        4 => vec![
            (Bottom, [0.0, 0.75, 1.0, 0.25]),
            (Right, [0.5, 0.25, 0.5, 0.5]),
            (Top, [0.0, 0.0, 1.0, 0.25]),
            (Left, [0.0, 0.25, 0.5, 0.5]),
        ],
        5 => vec![
            (Bottom, [0.0, 2.0 / 3.0, 1.0, 1.0 / 3.0]),
            (Right, [0.5, 1.0 / 3.0, 0.5, 1.0 / 3.0]),
            (Right, [0.5, 0.0, 0.5, 1.0 / 3.0]),
            (Left, [0.0, 0.0, 0.5, 1.0 / 3.0]),
            (Left, [0.0, 1.0 / 3.0, 0.5, 1.0 / 3.0]),
        ],
        _ => vec![
            (Bottom, [0.0, 0.75, 1.0, 0.25]),
            (Right, [0.5, 0.5, 0.5, 0.25]),
            (Right, [0.5, 0.25, 0.5, 0.25]),
            (Top, [0.0, 0.0, 1.0, 0.25]),
            (Left, [0.0, 0.25, 0.5, 0.25]),
            (Left, [0.0, 0.5, 0.5, 0.25]),
        ],
    }
}

#[cfg(test)]
#[path = "seats_tests.rs"]
mod tests;
