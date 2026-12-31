//! Where everything sits on this screen, in points: the swarm on its mount in the middle of the table, and
//! at each seat's edge that player's things, upright for them: the landing board along the edge with its
//! fifteen places (the quorum, counted by the scouts standing on it), the nest box above it, and beside the
//! box the three combs a match is played for.

use crate::game::{self, Seats};
use crate::hive::{QUORUM, SITES};

/// A seat's things at its edge: upright for the player there.
#[derive(Clone, Debug)]
pub struct Nest {
    /// the box's middle
    pub at: [f64; 2],
    /// toward the middle of the table (the box's top), and the player's right
    pub up: [f64; 2],
    pub right: [f64; 2],
    /// the box's width and height
    pub w: f64,
    pub h: f64,
    /// its entrance, low on the front
    pub door: [f64; 2],
    /// the landing board's fifteen places, in groups of five, and how far apart they are
    pub slots: [[f64; 2]; QUORUM],
    pub slot: f64,
    /// the board's two ends
    pub board: [[f64; 2]; 2],
    /// the three combs' middles, and a comb's radius
    pub combs: [[f64; 2]; 3],
    pub comb: f64,
    /// the seat's own stretch of the screen's edge (its two ends)
    pub shore: [[f64; 2]; 2],
}

impl Nest {
    /// A point in the box's frame (x right, y up, points from its middle) on the screen.
    pub fn at(&self, x: f64, y: f64) -> [f64; 2] {
        [
            self.at[0] + self.right[0] * x + self.up[0] * y,
            self.at[1] + self.right[1] * x + self.up[1] * y,
        ]
    }
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub size: [f64; 2],
    /// the swarm's middle and radius
    pub c: [f64; 2],
    pub r: f64,
    /// a bee's length
    pub bee: f64,
    pub nests: Vec<Nest>,
}

/// A point `x` along and `y` in from the seat's edge middle.
fn frame(base: [f64; 2], r: [f64; 2], u: [f64; 2], x: f64, y: f64) -> [f64; 2] {
    [base[0] + r[0] * x + u[0] * y, base[1] + r[1] * x + u[1] * y]
}

impl Layout {
    pub fn new(size: [f64; 2], seats: &Seats) -> Layout {
        let [w, h] = size;
        let m = w.min(h).max(100.0);
        let c = [w * 0.5, h * 0.5];
        let r = m * 0.22;
        let bee = (m * 0.05).clamp(16.0, 40.0);
        let bw = (m * 0.15).clamp(52.0, 170.0);
        let bh = bw * 1.05;
        let nests = (0..SITES.min(seats.len()))
            .map(|i| {
                let s = seats.seat(i);
                let (u, rt) = (game::up(s), game::right(s));
                let base = game::edge_middle(s);
                let along = s.size()[0];
                // the board: fifteen places in a row along the edge, a little gap between each five
                // (clear of the corners, where the info mark and the screen's rounding are)
                // (at least 26 points, so a phone's long sides get boards to count, not rails)
                let slot = (bee * 1.05)
                    .max(26.0)
                    .min((along - 120.0).max(along * 0.5) / 16.0);
                let by = game::clear(s.edge) + 14.0 + slot * 0.62;
                let slots: [[f64; 2]; QUORUM] = std::array::from_fn(|k| {
                    let x = slot * (k as f64 + 0.5 + 0.5 * (k / 5) as f64) - slot * 8.0;
                    frame(base, rt, u, x, by)
                });
                let board = [
                    frame(base, rt, u, -slot * 8.2, by),
                    frame(base, rt, u, slot * 8.2, by),
                ];
                // on a long screen the boxes on its long sides slide toward their player's left, one each
                // way round the swarm (a pinwheel), so they aren't pressed against it
                let long_side = along > 0.0 && {
                    let d = (base[0] - c[0]).hypot(base[1] - c[1]);
                    d < m * 0.5 + 1.0 && w.max(h) > m * 1.25
                };
                let push = if long_side {
                    -((w.max(h) - m) * 0.3).min(along * 0.5 - bw * 0.7)
                } else {
                    0.0
                };
                let y0 = by + slot * 0.62 + bh * 0.5 + 4.0;
                let at = frame(base, rt, u, push, y0);
                let door = frame(base, rt, u, push, y0 - bh * 0.3);
                // the combs: in a row beside the box, to the side with more room
                let comb = (bw * 0.27).max(15.0);
                let sgn = if push < 0.0 { 1.0 } else { -1.0 };
                let combs = std::array::from_fn(|k| {
                    let x = push + sgn * (bw * 0.5 + comb * (1.4 + 2.45 * k as f64));
                    frame(base, rt, u, x, by + slot * 0.62 + comb * 1.25)
                });
                let shore = [
                    frame(base, rt, u, -along * 0.5, 0.0),
                    frame(base, rt, u, along * 0.5, 0.0),
                ];
                Nest {
                    at,
                    up: u,
                    right: rt,
                    w: bw,
                    h: bh,
                    door,
                    slots,
                    slot,
                    board,
                    combs,
                    comb,
                    shore,
                }
            })
            .collect();
        Layout {
            size,
            c,
            r,
            bee,
            nests,
        }
    }

    /// Where a flight between the swarm and box `site` is at `k` (0 at the swarm, 1 at the door), on its
    /// own `lane`, and which way it heads.
    pub fn flight(&self, site: usize, k: f64, lane: f64) -> ([f64; 2], [f64; 2]) {
        let n = &self.nests[site % self.nests.len()];
        let d = [n.door[0] - self.c[0], n.door[1] - self.c[1]];
        let len = d[0].hypot(d[1]).max(1.0);
        let dir = [d[0] / len, d[1] / len];
        let a = [
            self.c[0] + dir[0] * self.r * 0.8,
            self.c[1] + dir[1] * self.r * 0.8,
        ];
        let b = n.door;
        let side = [-dir[1], dir[0]];
        let bow = lane * (len - self.r) * 0.3;
        let m = [
            (a[0] + b[0]) * 0.5 + side[0] * bow,
            (a[1] + b[1]) * 0.5 + side[1] * bow,
        ];
        let k = k.clamp(0.0, 1.0);
        let j = 1.0 - k;
        let p = [
            j * j * a[0] + 2.0 * j * k * m[0] + k * k * b[0],
            j * j * a[1] + 2.0 * j * k * m[1] + k * k * b[1],
        ];
        let t = [
            2.0 * j * (m[0] - a[0]) + 2.0 * k * (b[0] - m[0]),
            2.0 * j * (m[1] - a[1]) + 2.0 * k * (b[1] - m[1]),
        ];
        let tl = t[0].hypot(t[1]).max(1e-6);
        (p, [t[0] / tl, t[1] / tl])
    }

    /// The way from the swarm to box `site`'s door (a unit vector).
    pub fn toward(&self, site: usize) -> [f64; 2] {
        let n = &self.nests[site % self.nests.len()];
        let d = [n.door[0] - self.c[0], n.door[1] - self.c[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        [d[0] / len, d[1] / len]
    }

    /// A place on the swarm's face (angle, 0..1 out) on the screen.
    pub fn on_swarm(&self, at: [f64; 2]) -> [f64; 2] {
        [
            self.c[0] + at[0].cos() * at[1] * self.r,
            self.c[1] + at[0].sin() * at[1] * self.r * 0.92,
        ]
    }

    /// Whether `p` is on the swarm (or just round it).
    pub fn over_swarm(&self, p: [f64; 2]) -> bool {
        (p[0] - self.c[0]).hypot(p[1] - self.c[1]) < self.r * 1.15
    }

    /// The seat whose side of the swarm `p` is on: the box it is most toward.
    pub fn side_of_swarm(&self, p: [f64; 2]) -> usize {
        let d = [p[0] - self.c[0], p[1] - self.c[1]];
        (0..self.nests.len())
            .max_by(|&a, &b| {
                let ta = self.toward(a);
                let tb = self.toward(b);
                (ta[0] * d[0] + ta[1] * d[1]).total_cmp(&(tb[0] * d[0] + tb[1] * d[1]))
            })
            .unwrap_or(0)
    }
}
