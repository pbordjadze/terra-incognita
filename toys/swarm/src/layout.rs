//! Where everything sits on this screen, in points: the swarm on its mount in the middle of the table, a
//! nest box at each edge facing the player there, and the air between.

use crate::game::Seats;
use crate::hive::SITES;

/// A box at one edge: upright for the player at that edge.
#[derive(Clone, Copy, Debug)]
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

impl Layout {
    pub fn new(size: [f64; 2], seats: &Seats) -> Layout {
        let [w, h] = size;
        let m = w.min(h).max(100.0);
        let c = [w * 0.5, h * 0.5];
        let r = m * 0.24;
        let bw = (m * 0.19).clamp(60.0, 200.0);
        let bh = bw * 1.1;
        // what each edge must keep clear: the status bar and the info mark at the top, the home bar at the
        // bottom, the system's back swipe on the left
        let clear = [26.0, 10.0, 58.0, 18.0];
        let nests = (0..SITES.min(seats.len()))
            .map(|i| {
                let s = &seats.seats[i];
                let d = bh * 0.62 + 10.0 + clear[i];
                // on a long screen the boxes on its long sides slide along them toward their player's
                // left, one each way round the swarm (a pinwheel), so they aren't pressed against it
                let long_side = (i % 2 == 1 && h > w * 1.25) || (i % 2 == 0 && w > h * 1.25);
                let push = if long_side {
                    -((w.max(h) - m) * 0.32).min(w.max(h) * 0.25)
                } else {
                    0.0
                };
                let at = seats.to_screen(i, [push, d]);
                let (up, right) = (s.up(), s.right());
                let door = [at[0] - up[0] * bh * 0.3, at[1] - up[1] * bh * 0.3];
                Nest {
                    at,
                    up,
                    right,
                    w: bw,
                    h: bh,
                    door,
                }
            })
            .collect();
        Layout {
            size,
            c,
            r,
            bee: (m * 0.05).clamp(16.0, 40.0),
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
}
