//! The fourteen pieces as things on the table: each one's place in the game (waiting, on a route square,
//! borne off), where it is drawn now, how high it is lifted, and its way across the board when it moves
//! (slid through each square, as a hand pushes a piece along a route, so a move can be counted).

use crate::game::{Pos, HOME, PIECES};
use crate::layout::Layout;

/// One piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    /// Its route square: 0 waiting, 1 to 14 on the board, 15 borne off.
    pub sq: u8,
    /// When it came home (the order of the home stack).
    pub came: u32,
    /// Where it is drawn (table points) and how high (points).
    pub at: [f64; 2],
    pub lift: f64,
    /// Glowing as one that may move (0 to 1).
    pub glow: f64,
}

/// A piece on its way: slid along the route through every square's middle, eased off and set down, the
/// way a hand pushes a piece along the board so the squares can be counted.
#[derive(Clone, Debug, PartialEq)]
pub struct Travel {
    pub side: usize,
    pub id: usize,
    pub path: Vec<[f64; 2]>,
    /// Seconds in.
    pub t: f64,
    /// Squares a second at full speed (a square is `square` points).
    pub speed: f64,
    pub square: f64,
    /// The path's points passed so far (for a pluck at each square).
    pub reached: usize,
}

impl Travel {
    /// The path's length (points) up to each of its points.
    fn run(&self, i: usize) -> f64 {
        self.path
            .windows(2)
            .take(i)
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
            .sum()
    }
    /// Seconds the whole slide takes: a moment to start and stop, then the squares at the hand's pace.
    pub fn length(&self) -> f64 {
        let n = self.path.len().saturating_sub(1);
        0.12 + self.run(n) / (self.square.max(1.0) * self.speed.max(0.1))
    }
    pub fn done(&self) -> bool {
        self.t >= self.length()
    }
    /// How far along (points), eased in and out.
    fn along(&self) -> f64 {
        let k = (self.t / self.length()).clamp(0.0, 1.0);
        let e = k * k * (3.0 - 2.0 * k);
        e * self.run(self.path.len().saturating_sub(1))
    }
    /// The path's points passed by now.
    pub fn passed(&self) -> usize {
        let d = self.along();
        (1..self.path.len())
            .take_while(|&i| self.run(i) <= d + 1e-6)
            .count()
    }
    /// Where it is now, and how high (0 to about 1, more on a long flight).
    pub fn now(&self) -> ([f64; 2], f64) {
        let n = self.path.len();
        if n < 2 {
            return (self.path.first().copied().unwrap_or([0.0, 0.0]), 0.0);
        }
        let mut d = self.along();
        let k = (self.t / self.length()).clamp(0.0, 1.0);
        let total = self.run(n - 1);
        let up =
            (k * std::f64::consts::PI).sin() * (0.35 + 0.1 * total / self.square.max(1.0)).min(1.6);
        for w in self.path.windows(2) {
            let seg = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            if d <= seg || seg <= 0.0 && d <= 0.0 {
                let f = if seg > 0.0 { d / seg } else { 1.0 };
                return (
                    [
                        w[0][0] + (w[1][0] - w[0][0]) * f,
                        w[0][1] + (w[1][1] - w[0][1]) * f,
                    ],
                    up,
                );
            }
            d -= seg;
        }
        (self.path[n - 1], up)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pieces {
    pub p: [[Piece; PIECES as usize]; 2],
    arrivals: u32,
}

impl Pieces {
    /// Every piece waiting, drawn where it waits.
    pub fn new(l: &Layout) -> Pieces {
        let blank = Piece {
            sq: 0,
            came: 0,
            at: [0.0, 0.0],
            lift: 0.0,
            glow: 0.0,
        };
        let mut s = Pieces {
            p: [[blank; PIECES as usize]; 2],
            arrivals: 0,
        };
        s.snap(l);
        s
    }

    /// The pieces put where a position has them (each piece keeping its place where it can: a restore).
    pub fn from_pos(pos: &Pos, l: &Layout) -> Pieces {
        let mut s = Pieces::new(l);
        for side in 0..2 {
            let mut k = 0;
            for sq in 1..=14u8 {
                if pos.has(side, sq) && k < PIECES as usize {
                    s.p[side][k].sq = sq;
                    k += 1;
                }
            }
            for _ in 0..pos.home[side] {
                if k < PIECES as usize {
                    s.arrivals += 1;
                    s.p[side][k].sq = HOME;
                    s.p[side][k].came = s.arrivals;
                    k += 1;
                }
            }
        }
        s.snap(l);
        s
    }

    /// The piece of `side` on route square `sq` (for 0, the top of the waiting stack).
    pub fn on(&self, side: usize, sq: u8) -> Option<usize> {
        if sq == 0 {
            return (0..PIECES as usize)
                .rev()
                .find(|&i| self.p[side][i].sq == 0);
        }
        (0..PIECES as usize).find(|&i| self.p[side][i].sq == sq)
    }

    /// Where a piece rests: its square, or its place in a stack.
    pub fn rest(&self, l: &Layout, side: usize, id: usize) -> [f64; 2] {
        let pc = self.p[side][id];
        match pc.sq {
            0 => {
                let k = (0..id).filter(|&i| self.p[side][i].sq == 0).count();
                l.waiting(side, k)
            }
            HOME => {
                let k = (0..PIECES as usize)
                    .filter(|&i| self.p[side][i].sq == HOME && self.p[side][i].came < pc.came)
                    .count();
                l.home(side, k)
            }
            sq => l.square(side, sq),
        }
    }

    /// Every piece at once where it rests (a resize, a restore).
    pub fn snap(&mut self, l: &Layout) {
        for side in 0..2 {
            for id in 0..PIECES as usize {
                self.p[side][id].at = self.rest(l, side, id);
                self.p[side][id].lift = 0.0;
            }
        }
    }

    /// The piece moves to a square (or home).
    pub fn place(&mut self, side: usize, id: usize, sq: u8) {
        if sq == HOME {
            self.arrivals += 1;
            self.p[side][id].came = self.arrivals;
        }
        self.p[side][id].sq = sq;
    }

    /// A piece's height in its stack (0 the bottom), for drawing the stack's upper pieces a little higher.
    pub fn stacked(&self, side: usize, id: usize) -> usize {
        let pc = self.p[side][id];
        match pc.sq {
            0 => (0..id).filter(|&i| self.p[side][i].sq == 0).count(),
            HOME => (0..PIECES as usize)
                .filter(|&i| self.p[side][i].sq == HOME && self.p[side][i].came < pc.came)
                .count(),
            _ => 0,
        }
    }

    /// The way a piece goes from route square `from` to `to` for its side: through every square between.
    pub fn path(&self, l: &Layout, side: usize, id: usize, from: u8, to: u8) -> Vec<[f64; 2]> {
        let mut path = vec![self.p[side][id].at];
        for sq in from + 1..to.min(15) {
            if sq >= 1 {
                path.push(l.square(side, sq));
            }
        }
        if to == HOME {
            // off the end of the route and down into the home stack
            let k = (0..PIECES as usize)
                .filter(|&i| self.p[side][i].sq == HOME)
                .count();
            path.push(l.home(side, k));
        } else {
            path.push(l.square(side, to));
        }
        path
    }

    /// Where a piece moving to `to` comes to rest: the square, or the top of the home stack.
    pub fn dest(&self, l: &Layout, side: usize, to: u8) -> [f64; 2] {
        if to == HOME {
            let k = (0..PIECES as usize)
                .filter(|&i| self.p[side][i].sq == HOME)
                .count();
            l.home(side, k)
        } else {
            l.square(side, to)
        }
    }

    /// Eases every piece not being carried toward where it rests (`dt` seconds), and lowers it.
    pub fn ease(&mut self, l: &Layout, dt: f64, held: &[Option<(usize, usize)>]) {
        let k = 1.0 - (-dt * 9.0).exp();
        for side in 0..2 {
            for id in 0..PIECES as usize {
                if held.contains(&Some((side, id))) {
                    continue;
                }
                let r = self.rest(l, side, id);
                let pc = &mut self.p[side][id];
                let d = [r[0] - pc.at[0], r[1] - pc.at[1]];
                let far = d[0].hypot(d[1]);
                pc.at[0] += d[0] * k;
                pc.at[1] += d[1] * k;
                // a piece flying home (knocked off) arcs up over the board
                let want = (far / l.s).min(2.5) * l.s * 0.5;
                pc.lift += (want - pc.lift) * k;
                if !(pc.at[0].is_finite() && pc.at[1].is_finite() && pc.lift.is_finite()) {
                    pc.at = r;
                    pc.lift = 0.0;
                }
            }
        }
    }

    /// The piece nearest a table point within `reach` points, of `side`, if any.
    pub fn near(&self, side: usize, q: [f64; 2], reach: f64) -> Option<usize> {
        (0..PIECES as usize)
            .map(|i| {
                let a = self.p[side][i].at;
                (i, (a[0] - q[0]).hypot(a[1] - q[1]))
            })
            .filter(|&(_, d)| d < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toy_kit::seats::Edge;

    #[test]
    fn a_position_puts_each_piece_somewhere_once() {
        let l = Layout::new([390.0, 844.0], Edge::Bottom);
        let mut pos = Pos::start();
        pos.on[0] = (1 << 3) | (1 << 9);
        pos.waiting[0] = 3;
        pos.home[0] = 2;
        let s = Pieces::from_pos(&pos, &l);
        let on: Vec<u8> = s.p[0].iter().map(|p| p.sq).collect();
        assert_eq!(on.iter().filter(|&&q| q == 0).count(), 3);
        assert_eq!(on.iter().filter(|&&q| q == HOME).count(), 2);
        assert!(on.contains(&3) && on.contains(&9));
        assert_eq!(s.on(0, 9).map(|i| s.p[0][i].sq), Some(9));
    }

    #[test]
    fn a_travel_hops_through_every_square() {
        let l = Layout::new([390.0, 844.0], Edge::Bottom);
        let mut s = Pieces::new(&l);
        s.place(0, 6, 4);
        s.snap(&l);
        let path = s.path(&l, 0, 6, 4, 8);
        assert_eq!(path.len(), 5);
        let mut t = Travel {
            side: 0,
            id: 6,
            path,
            t: 0.0,
            speed: 6.0,
            square: l.s,
            reached: 0,
        };
        t.t = 0.3;
        assert!(!t.done());
        // it slides on smoothly: a frame later it has moved, but less than a square
        let (a, _) = t.now();
        t.t += 1.0 / 60.0;
        let (b, _) = t.now();
        let step = (b[0] - a[0]).hypot(b[1] - a[1]);
        assert!(step > 0.1 && step < l.s * 0.5, "{step}");
        t.t = t.length();
        assert!(t.done());
        let (at, up) = t.now();
        let end = l.square(0, 8);
        assert!((at[0] - end[0]).abs() < 1e-6 && (at[1] - end[1]).abs() < 1e-6);
        assert!(up.abs() < 1e-6);
    }
}
