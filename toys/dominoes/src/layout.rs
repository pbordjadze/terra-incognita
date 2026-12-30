//! Where everything sits on the table, in screen points: the four seats (`toy_kit::seats`, a phone flat
//! on a table), each seat's tiles along its edge, the board in the middle, and the line of play snaking
//! across it. The line grows from the middle both ways along the board's long rows and turns at its
//! edges, one arm toward each end of the board, the doubles laid across as they are on a real table.

use crate::game::{End, Laid, SEATS};
use toy_kit::seats::{Edge, Seat, Seats};

/// How far from the right the bottom row keeps clear of the info mark (points).
const CORNER: f64 = 50.0;
/// How far in from the left the bottom row starts, past the edge where a swipe goes back (points).
const EDGE: f64 = 18.0;

/// A tile's place: its middle, the unit axis from its first half to its second, its short side (points),
/// and the numbers on its halves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub c: [f64; 2],
    pub axis: [f64; 2],
    pub w: f64,
    pub first: u8,
    pub second: u8,
}

impl Place {
    /// The corners' box (min x, min y, max x, max y).
    fn bounds(&self) -> [f64; 4] {
        let (hx, hy) = (
            (self.axis[0] * self.w).abs() + (self.axis[1] * self.w * 0.5).abs(),
            (self.axis[1] * self.w).abs() + (self.axis[0] * self.w * 0.5).abs(),
        );
        [
            self.c[0] - hx,
            self.c[1] - hy,
            self.c[0] + hx,
            self.c[1] + hy,
        ]
    }
    pub fn contains(&self, p: [f64; 2], pad: f64) -> bool {
        let d = [p[0] - self.c[0], p[1] - self.c[1]];
        let along = d[0] * self.axis[0] + d[1] * self.axis[1];
        let across = -d[0] * self.axis[1] + d[1] * self.axis[0];
        along.abs() <= self.w + pad && across.abs() <= self.w * 0.5 + pad
    }
}

/// The table laid out for a screen.
#[derive(Clone, Debug)]
pub struct Table {
    pub size: [f64; 2],
    pub seats: Seats,
    /// each seat's tile short side, and how deep its strip along the edge is
    pub tile: [f64; SEATS],
    pub depth: [f64; SEATS],
    /// how far in from its edge a seat's tiles stand
    pub inset: [f64; SEATS],
    /// how far in from its edge a seat's chalk marks sit (their middles)
    pub chalk: [f64; SEATS],
    /// the board: x, y, w, h
    pub board: [f64; 4],
    /// the short side of the sleeping tiles, and where their band is (x, y, w, h)
    pub pile: [f64; 5],
}

impl Table {
    pub fn new(size: [f64; 2]) -> Table {
        let size = [size[0].max(40.0), size[1].max(40.0)];
        let seats = Seats::facing(SEATS, size);
        let short = size[0].min(size[1]);
        let hw = (short * 0.082).clamp(8.0, 46.0);
        let upright = size[1] >= size[0];
        let mut tile = [hw; SEATS];
        let mut depth = [0.0; SEATS];
        let mut inset = [0.0; SEATS];
        let mut chalk = [0.0; SEATS];
        for (i, s) in seats.iter().enumerate() {
            let along_long = matches!(s.edge, Edge::Left | Edge::Right) == upright;
            if along_long {
                tile[i] = hw * 0.8;
            }
            // the bottom seat stands clear of the home bar; the top one clear of the camera's island and,
            // smaller, of the corners' buttons; every seat clear of the rounded corners
            inset[i] = match s.edge {
                Edge::Bottom if upright => hw * 0.62,
                Edge::Top if upright => {
                    tile[i] = hw * 0.72;
                    hw * 1.25
                }
                // the left edge is where a swipe goes back: its tiles start past it
                Edge::Left => (hw * 0.3).max(EDGE),
                _ => hw * 0.3,
            };
            // the tiles, then the players' resting hands, then the chalk; along the long sides the chalk
            // comes in close behind the tiles, so the line of play has the table's width
            if along_long {
                chalk[i] = inset[i] + tile[i] * 2.0 + hw * 0.42;
                depth[i] = chalk[i] + hw * 0.4;
            } else {
                chalk[i] = inset[i] + tile[i] * 2.95;
                depth[i] = inset[i] + tile[i] * 2.0 + hw * 1.45;
            }
        }
        let mut edges = [0.0f64; 4]; // left, top, right, bottom
        for (i, s) in seats.iter().enumerate() {
            let k = match s.edge {
                Edge::Left => 0,
                Edge::Top => 1,
                Edge::Right => 2,
                Edge::Bottom => 3,
            };
            edges[k] = edges[k].max(depth[i]);
        }
        // the sleeping tiles lie in a band along the board's bottom edge, at its right
        let pile = hw * 0.95;
        edges[3] += pile;
        let board = [
            edges[0],
            edges[1],
            (size[0] - edges[0] - edges[2]).max(10.0),
            (size[1] - edges[1] - edges[3]).max(10.0),
        ];
        let pile = [hw * 0.4, board[0], board[1] + board[3], board[2], pile];
        Table {
            size,
            seats,
            tile,
            depth,
            inset,
            chalk,
            board,
            pile,
        }
    }

    pub fn seat(&self, i: usize) -> &Seat {
        self.seats.seat(i)
    }

    /// Where sleeping tile `k` of `n` lies (two rows, from the band's right end).
    pub fn sleeping(&self, k: usize, n: usize) -> Place {
        let [w, x, y, bw, bh] = self.pile;
        let cols = n.div_ceil(2).max(1);
        let (col, row) = (k / 2, k % 2);
        let pitch = (w * 2.15).min(bw / cols as f64);
        let cx = x + bw - w * 1.1 - (cols - 1 - col.min(cols - 1)) as f64 * pitch;
        let cy = y + bh * 0.5 + (row as f64 - 0.5) * w * 1.1;
        // pushed together by hand, not ruled: each a little askew
        let j = ((k as f64 * 0.618_034).fract() - 0.5) * 0.22;
        Place {
            c: [cx, cy],
            axis: [j.cos(), j.sin()],
            w,
            first: 0,
            second: 0,
        }
    }

    /// The seat whose strip along its edge holds a screen point.
    pub fn strip_at(&self, p: [f64; 2]) -> Option<usize> {
        (0..SEATS).find(|&i| {
            let s = self.seat(i);
            let q = s.to_local(p);
            let across = s.size()[0];
            q[1] >= -1.0 && q[1] <= self.depth[i] && q[0] >= 0.0 && q[0] <= across
        })
    }

    /// The seat nearest a screen point (its edge the closest).
    pub fn nearest(&self, p: [f64; 2]) -> usize {
        let d = |i: usize| {
            let s = self.seat(i);
            let q = s.to_local(p);
            let across = s.size()[0];
            let off = if q[0] < 0.0 {
                -q[0]
            } else if q[0] > across {
                q[0] - across
            } else {
                0.0
            };
            q[1].max(0.0) + off
        };
        (0..SEATS)
            .min_by(|&a, &b| d(a).total_cmp(&d(b)))
            .unwrap_or(0)
    }

    /// Where tile `k` of `n` in seat `i`'s hand stands (its long side toward the middle, its first half
    /// nearer the player), lifted by `lift` points.
    pub fn in_hand(&self, i: usize, k: usize, n: usize, lift: f64) -> Place {
        let s = self.seat(i);
        let w = self.tile[i];
        let gap = w * 0.1;
        let across = s.size()[0];
        // the bottom row stops short of the info mark in the bottom right corner
        let (lo, hi) = if s.edge == Edge::Bottom {
            (EDGE, across - CORNER)
        } else {
            (across * 0.04, across * 0.96)
        };
        let pitch = (w + gap).min((hi - lo) / n.max(1) as f64);
        let mid = if s.edge == Edge::Bottom {
            (across * 0.5).min(hi - (n as f64 * 0.5) * pitch)
        } else {
            across * 0.5
        };
        let x = mid + (k as f64 - (n as f64 - 1.0) * 0.5) * pitch;
        // on a narrow phone a full hand's tiles are a little smaller, never overlapping
        let w = w.min(pitch / 1.06);
        let y = self.inset[i] + w + lift;
        let c = s.to_screen([x, y]);
        let up = s.edge.up();
        Place {
            c,
            // the first half is the one nearer the player's edge
            axis: up,
            w,
            first: 0,
            second: 0,
        }
    }

    /// Where tile `k` of `n` stands in a hand held standing on edge (the toy's players', or a person's
    /// among others): its middle, the direction along the row, and its width. They stand close, side by
    /// side, in front of the player.
    pub fn standing(&self, i: usize, k: usize, n: usize) -> ([f64; 2], [f64; 2], f64) {
        let s = self.seat(i);
        let w = self.tile[i] * 0.78;
        let pitch = w * 1.04;
        let across = s.size()[0];
        let x = across * 0.5 + (k as f64 - (n as f64 - 1.0) * 0.5) * pitch;
        let y = self.inset[i] + self.tile[i] * 1.95;
        let up = s.edge.up();
        (s.to_screen([x, y]), [-up[1], up[0]], w)
    }

    /// How far in from its edge a seat's player sits.
    pub fn base(&self, i: usize) -> f64 {
        self.inset[i] - self.tile[0].max(self.tile[i]) * 0.3
    }

    /// Where a seat's chalk marks go: `n` places along its edge, past its tiles.
    pub fn marks(&self, i: usize, n: u32) -> Vec<toy_kit::rounds::Tally> {
        let s = self.seat(i);
        // past the tiles and the hands that rest by them
        toy_kit::rounds::tally(s, 0, n, self.chalk[i], self.tile[i] * 0.55)
    }

    /// The board's tile short side, before a long line makes it smaller.
    fn board_tile(&self) -> f64 {
        let [_, _, w, h] = self.board;
        let (long, short) = (w.max(h), w.min(h));
        (short / 7.0).min(long / 12.0).min(self.tile[0] * 0.85)
    }

    /// The line of play's places, the first tile in the board's middle.
    pub fn line(&self, line: &[Laid]) -> Vec<Place> {
        self.line_w(line).0
    }

    /// The line's places, and the tiles' size it fits at.
    fn line_w(&self, line: &[Laid]) -> (Vec<Place>, f64) {
        let mut w = self.board_tile();
        for _ in 0..12 {
            if let Some(v) = snake(line, self.board, w) {
                return (v, w);
            }
            w *= 0.9;
        }
        (snake_unbounded(line, self.board, w), w)
    }

    /// Where a tile would go if laid on `end` now: on the line as it lies, at its tiles' size (once laid,
    /// the longer line may be centred again or drawn smaller).
    pub fn ghost(&self, line: &[Laid], laid: Laid) -> Place {
        let (now, w) = self.line_w(line);
        let mut l: Vec<Laid> = line.to_vec();
        l.push(laid);
        let v = snake_unbounded(&l, self.board, w);
        let mut g = v[v.len() - 1];
        if let (Some(a), Some(b)) = (now.first(), v.first()) {
            g.c = add(g.c, [a.c[0] - b.c[0], a.c[1] - b.c[1]], 1.0);
        }
        g
    }
}

/// One arm of the line: where its open end is (on the line's centre), which way it goes, and which way
/// it turns at the board's edge (+1 down the board, -1 up).
#[derive(Clone, Copy)]
struct Arm {
    c: [f64; 2],
    d: [f64; 2],
    turn: f64,
    /// the arm's last tile is a double laid across (it reaches out a whole tile either side)
    across: bool,
}

fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

/// The line laid in a board (None if it doesn't fit at this size): laid from the middle, then moved so
/// that what it covers sits in the middle of the board (one arm may have run on further than the other).
fn snake(line: &[Laid], board: [f64; 4], w: f64) -> Option<Vec<Place>> {
    let mut v = snake_unbounded(line, board, w);
    let pad = w * 0.05;
    let [x, y, bw, bh] = board;
    let mut bb = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in &v {
        let b = p.bounds();
        bb = [
            bb[0].min(b[0]),
            bb[1].min(b[1]),
            bb[2].max(b[2]),
            bb[3].max(b[3]),
        ];
    }
    if v.is_empty() || bb[2] - bb[0] > bw + 2.0 * pad || bb[3] - bb[1] > bh + 2.0 * pad {
        return v.is_empty().then_some(v);
    }
    let shift = [
        x + bw * 0.5 - (bb[0] + bb[2]) * 0.5,
        y + bh * 0.5 - (bb[1] + bb[3]) * 0.5,
    ];
    for p in &mut v {
        p.c = add(p.c, shift, 1.0);
    }
    Some(v)
}

fn snake_unbounded(line: &[Laid], board: [f64; 4], w: f64) -> Vec<Place> {
    let [bx, by, bw, bh] = board;
    // rows run across the board's short side, one beside another down its length, so the line spreads
    // over the table rather than standing as a strip down its middle
    let (along, rows) = if bw < bh {
        ([1.0, 0.0], [0.0, 1.0])
    } else {
        ([0.0, 1.0], [1.0, 0.0])
    };
    let mid = [bx + bw * 0.5, by + bh * 0.5];
    let (lo, hi) = if bw < bh {
        (bx, bx + bw)
    } else {
        (by, by + bh)
    };
    let proj = |p: [f64; 2]| p[0] * along[0] + p[1] * along[1];
    let mut out = Vec::with_capacity(line.len());
    let Some(first) = line.first() else {
        return out;
    };
    let fd = first.tile.double();
    let half = if fd { w * 0.5 } else { w };
    out.push(Place {
        c: mid,
        axis: if fd { rows } else { along },
        w,
        first: first.inner,
        second: first.outer,
    });
    let mut arms = [
        Arm {
            c: add(mid, along, -half),
            d: [-along[0], -along[1]],
            turn: -1.0,
            across: fd,
        },
        Arm {
            c: add(mid, along, half),
            d: along,
            turn: 1.0,
            across: fd,
        },
    ];
    for l in &line[1..] {
        let a = &mut arms[if l.arm == End::A { 0 } else { 1 }];
        let cross = l.tile.double();
        let len = if cross { w } else { w * 2.0 };
        // past the board's edge along the row: turn the corner (one tile across the rows), then come back
        let tip = proj(add(a.c, a.d, len + w * 0.1));
        let on_row = proj(a.d).abs() > 0.5;
        if on_row && (tip > hi || tip < lo) {
            let back = [-a.d[0], -a.d[1]];
            let down = [rows[0] * a.turn, rows[1] * a.turn];
            // (round a double laid across, which reaches a whole tile out from the row)
            let off = if a.across { w } else { w * 0.5 };
            let c = add(add(a.c, a.d, -w * 0.5), down, off);
            out.push(Place {
                c: add(c, down, w),
                axis: down,
                w,
                first: l.inner,
                second: l.outer,
            });
            let end = add(c, down, w * 2.0);
            a.c = add(add(end, down, -w * 0.5), back, w * 0.5);
            a.d = back;
            a.across = false;
            continue;
        }
        if cross {
            let c = add(a.c, a.d, w * 0.5);
            out.push(Place {
                c,
                axis: [-a.d[1], a.d[0]],
                w,
                first: l.inner,
                second: l.outer,
            });
            a.c = add(a.c, a.d, w);
            a.across = true;
        } else {
            out.push(Place {
                c: add(a.c, a.d, w),
                axis: a.d,
                w,
                first: l.inner,
                second: l.outer,
            });
            a.c = add(a.c, a.d, w * 2.0);
            a.across = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Rng, Variant};

    fn overlap(a: &Place, b: &Place) -> bool {
        // separating axis on the two rectangles, shrunk a hair
        let corners = |p: &Place| {
            let n = [-p.axis[1], p.axis[0]];
            let (l, s) = (p.w * 0.98, p.w * 0.49);
            [
                add(add(p.c, p.axis, l), n, s),
                add(add(p.c, p.axis, l), n, -s),
                add(add(p.c, p.axis, -l), n, s),
                add(add(p.c, p.axis, -l), n, -s),
            ]
        };
        let (ca, cb) = (corners(a), corners(b));
        for p in [a, b] {
            for ax in [p.axis, [-p.axis[1], p.axis[0]]] {
                let pr = |c: &[[f64; 2]; 4]| {
                    let v: Vec<f64> = c.iter().map(|q| q[0] * ax[0] + q[1] * ax[1]).collect();
                    (
                        v.iter().cloned().fold(f64::MAX, f64::min),
                        v.iter().cloned().fold(f64::MIN, f64::max),
                    )
                };
                let (a0, a1) = pr(&ca);
                let (b0, b1) = pr(&cb);
                if a1 <= b0 || b1 <= a0 {
                    return false;
                }
            }
        }
        true
    }

    #[test]
    fn long_lines_stay_on_the_board_without_overlapping() {
        for size in [
            [390.0, 844.0],
            [844.0, 390.0],
            [1024.0, 1366.0],
            [320.0, 568.0],
        ] {
            let t = Table::new(size);
            for seed in 0..40 {
                let mut g = Game::new(Variant::default(), seed);
                let mut r = Rng(seed);
                while !g.hand.over() {
                    let m = g.hand.moves();
                    g.hand.play(m[r.below(m.len())]);
                }
                let v = t.line(&g.hand.line);
                assert_eq!(v.len(), g.hand.line.len());
                let [x, y, w, h] = t.board;
                for p in &v {
                    let b = p.bounds();
                    assert!(b[0] >= x - 2.0 && b[2] <= x + w + 2.0, "{size:?} {b:?}");
                    assert!(b[1] >= y - 2.0 && b[3] <= y + h + 2.0, "{size:?} {b:?}");
                }
                for i in 0..v.len() {
                    for j in i + 1..v.len() {
                        assert!(
                            !overlap(&v[i], &v[j]),
                            "{size:?} seed {seed}: {i} and {j}: {:?} {:?} {:?} {:?}",
                            v[i],
                            v[j],
                            g.hand.line[i],
                            g.hand.line[j]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_ghost_lies_beside_the_line_never_on_it() {
        use crate::game::{End, Laid, Move};
        for size in [[390.0, 844.0], [844.0, 390.0]] {
            let t = Table::new(size);
            for seed in 0..30 {
                let mut g = Game::new(Variant::default(), seed);
                let mut r = Rng(seed);
                while !g.hand.over() {
                    let v = t.line(&g.hand.line);
                    for m in g.hand.moves() {
                        let Move::Play(tile, end) = m else { continue };
                        let Some(ends) = g.hand.ends else { continue };
                        let n = ends[usize::from(end == End::B)];
                        let laid = Laid {
                            tile,
                            arm: end,
                            inner: n,
                            outer: if tile.0 == n { tile.1 } else { tile.0 },
                            by: 0,
                        };
                        let gh = t.ghost(&g.hand.line, laid);
                        for (i, p) in v.iter().enumerate() {
                            assert!(
                                !overlap(&gh, p),
                                "{size:?} seed {seed}: on tile {i}: {gh:?} {p:?}"
                            );
                        }
                    }
                    let m = g.hand.moves();
                    g.hand.play(m[r.below(m.len())]);
                }
            }
        }
    }

    #[test]
    fn every_point_has_a_nearest_seat_and_strips_are_at_the_edges() {
        let t = Table::new([390.0, 844.0]);
        assert_eq!(t.nearest([195.0, 830.0]), 0);
        assert_eq!(t.nearest([380.0, 420.0]), 1);
        assert_eq!(t.nearest([195.0, 10.0]), 2);
        assert_eq!(t.nearest([10.0, 420.0]), 3);
        assert_eq!(t.strip_at([195.0, 800.0]), Some(0));
        assert_eq!(t.strip_at([195.0, 420.0]), None);
    }

    #[test]
    fn a_hand_keeps_off_the_info_mark_and_the_left_edge() {
        for size in [
            [320.0, 568.0],
            [390.0, 844.0],
            [430.0, 932.0],
            [1024.0, 768.0],
        ] {
            let t = Table::new(size);
            let at = |e: Edge| (0..SEATS).find(|&i| t.seat(i).edge == e);
            for n in 1..=10 {
                for k in 0..n {
                    if let Some(i) = at(Edge::Bottom) {
                        let p = t.in_hand(i, k, n, 0.0);
                        assert!(
                            p.c[0] + p.w * 0.5 <= size[0] - CORNER + 0.5,
                            "{size:?} {k}/{n}"
                        );
                        assert!(p.c[0] - p.w * 0.5 >= EDGE - 0.5, "{size:?} {k}/{n}");
                    }
                    if let Some(i) = at(Edge::Left) {
                        let q = t.in_hand(i, k, n, 0.0);
                        assert!(q.c[0] - q.w >= EDGE - 0.5, "{size:?} left {k}/{n}");
                    }
                }
            }
        }
    }
}
