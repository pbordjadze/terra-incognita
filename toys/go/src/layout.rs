//! Where everything lies on the table, in points: the board in the middle, as long as a Japanese board
//! is (its lines 22 mm apart across and 23.7 mm along, so it looks square from the player's seat:
//! `SOURCES.md`), and each player's bowl, lid, incense and pass place by their own edge, laid out in
//! their own frame (`toy_kit::seats`) so the top player's things face them.

use toy_kit::seats::{Seat, Seats};

/// Line spacing across and along (mm), and the margin from the outer line to the board's edge (mm).
pub const ACROSS_MM: f64 = 22.0;
pub const ALONG_MM: f64 = 23.7;
pub const MARGIN_MM: f64 = 14.0;
/// A stone's diameter (mm): 22.5 on the standard board.
pub const STONE_MM: f64 = 22.5;

/// One seat's things, in screen points.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub bowl: [f64; 2],
    pub lid: [f64; 2],
    /// The incense burner (the computer's strength, lit while it plays this side).
    pub incense: [f64; 2],
    /// Where the other player's pass is laid: a stone handed onto the rim of this player's lid.
    pub pass: [f64; 2],
    /// The bowls' radius.
    pub r: f64,
    /// The angle that turns a thing upright for this player.
    pub angle: f64,
    /// The shoulder a computer's arm reaches from.
    pub shoulder: [f64; 2],
    /// This player's "up" (toward the board) on the screen.
    pub up: [f64; 2],
    /// The tally between the bowls and the board: where its first counter lies, the step from one
    /// counter to the next along a row, and from one row to the next (toward the player). White's komi
    /// counters (six and a half) are the first seven of his.
    pub tally0: [f64; 2],
    pub tally_along: [f64; 2],
    pub tally_row: [f64; 2],
    /// How wide a row may be and how far apart rows are (points), and a counter's radius at its widest.
    pub tally_width: f64,
    pub tally_gap: f64,
    pub komi_r: f64,
}

impl Place {
    /// How a tally of `n` counters is laid: counters a row (in fives), and the step between them.
    pub fn tally_shape(&self, n: usize) -> (usize, f64) {
        let rows = 2;
        let per_row = n.div_ceil(rows).div_ceil(5).max(2) * 5;
        // a fifth of a step between each five
        let span = per_row as f64 + (per_row / 5 - 1) as f64 * 0.4;
        let step = (self.komi_r * 2.4)
            .min(self.tally_width / span)
            .min(self.tally_gap);
        (per_row, step)
    }

    /// Where the `i`th of `n` counters of this player's tally lies (screen points).
    pub fn tally(&self, i: usize, n: usize) -> [f64; 2] {
        let (per_row, step) = self.tally_shape(n);
        let (row, col) = (i / per_row, i % per_row);
        let along = (col as f64 + (col / 5) as f64 * 0.4) * step;
        let down = row as f64 * step;
        [
            self.tally0[0] + self.tally_along[0] * along + self.tally_row[0] * down,
            self.tally0[1] + self.tally_along[1] * along + self.tally_row[1] * down,
        ]
    }

    /// A tally counter's radius, for a tally of `n`.
    pub fn tally_r(&self, n: usize) -> f64 {
        self.tally_shape(n).1 / 2.4
    }

    /// White's komi counters, where they lie while the game is played.
    pub fn komi_at(&self, i: usize) -> [f64; 2] {
        self.tally(i, KOMI_TALLY)
    }
}

/// The tally the komi counters are laid for while the game is played (and the count's, when smaller).
pub const KOMI_TALLY: usize = 20;

#[derive(Clone, Debug)]
pub struct Layout {
    pub size: [f64; 2],
    pub lines: usize,
    /// The board's centre, and its half width (across) and half length (along), points.
    pub centre: [f64; 2],
    pub half: [f64; 2],
    /// Points per millimetre of the real board.
    pub k: f64,
    /// The grid's spacing on the screen (x, y), points.
    pub step: [f64; 2],
    /// The grid's spacing in Black's frame: across his edge, and along toward White.
    pub grid: [f64; 2],
    /// Black's seat (the board's points are laid in its frame).
    pub black: Seat,
    pub stone_r: f64,
    pub seats: [Place; 2],
    /// The three small boards that choose the size (9, 13, 19), by Black's seat.
    pub sizes: [[f64; 2]; 3],
    pub size_r: f64,
    /// The phone is on its side: the seats are the left and right.
    pub sideways: bool,
}

impl Layout {
    pub fn new(size: [f64; 2], lines: usize) -> Layout {
        let lines = lines.clamp(2, 19);
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        let sideways = w > h;
        // the board measured in mm, at its own number of lines
        let gaps = (lines - 1) as f64;
        let bw = gaps * ACROSS_MM + 2.0 * MARGIN_MM;
        let bl = gaps * ALONG_MM + 2.0 * MARGIN_MM;
        // across is the screen's short way when upright; when sideways the board turns with the seats
        let (short, long) = if sideways { (h, w) } else { (w, h) };
        let k = (short * 0.95 / bw).min(long * 0.66 / bl);
        let seats_all = Seats::facing(2, size);
        let half_screen = if sideways {
            [bl * k * 0.5, bw * k * 0.5]
        } else {
            [bw * k * 0.5, bl * k * 0.5]
        };
        let centre = [w * 0.5, h * 0.5];
        let step = if sideways {
            [ALONG_MM * k, ACROSS_MM * k]
        } else {
            [ACROSS_MM * k, ALONG_MM * k]
        };
        let deep = (if sideways { w } else { h } - 2.0 * half_screen[usize::from(!sideways)]) * 0.5;
        let r = (short * 0.15).min(deep * 0.36).max(8.0);
        // the band between the bowls and the board
        let band = (deep * 0.5 + r + deep) * 0.5;
        let komi_r = ((deep - deep * 0.5 - r) * 0.32).clamp(4.0, 12.0 * (short / 390.0).max(1.0));
        // the room the tally has between the bowls' tops and the board's edge, two rows of it
        let gap = ((deep - (deep * 0.5).max(r + 4.0) - r) * 0.48).max(4.0);
        let place = |s: &Seat| {
            let [across, _] = s.size();
            let y = (deep * 0.5).max(r + 4.0);
            let first = [across * 0.1, band + gap * 0.5];
            let o = s.to_screen(first);
            let unit = |d: [f64; 2]| {
                let q = s.to_screen([first[0] + d[0], first[1] + d[1]]);
                [q[0] - o[0], q[1] - o[1]]
            };
            Place {
                bowl: s.to_screen([across * 0.72, y]),
                lid: s.to_screen([across * 0.40, y]),
                incense: s.to_screen([across * 0.14, y]),
                pass: s.to_screen([across * 0.40, y + r * 0.98]),
                r,
                angle: s.angle(),
                shoulder: s.to_screen([across * 0.66, -deep * 0.9 - r]),
                up: s.edge.up(),
                tally0: o,
                tally_along: unit([1.0, 0.0]),
                tally_row: unit([0.0, -1.0]),
                tally_width: across * 0.8,
                tally_gap: gap,
                komi_r,
            }
        };
        let seats = [place(seats_all.seat(0)), place(seats_all.seat(1))];
        let black = seats_all.seat(0);
        let across = black.size()[0];
        let sr = ((deep - deep * 0.5 - r) * 0.3).clamp(6.0, 14.0 * (short / 390.0).max(1.0));
        let sizes = [0.4, 0.5, 0.6].map(|f| black.to_screen([across * f, band]));
        Layout {
            size,
            lines,
            centre,
            half: half_screen,
            k,
            step,
            stone_r: STONE_MM * k * 0.5,
            seats,
            sizes,
            size_r: sr,
            grid: [ACROSS_MM * k, ALONG_MM * k],
            black: *black,
            sideways,
        }
    }

    /// The screen point of intersection (x, y): x from Black's left, y from Black's edge (in Black's seat's
    /// own frame, so the board turns with the seats when the screen is on its side).
    pub fn point(&self, x: usize, y: usize) -> [f64; 2] {
        let n = (self.lines - 1) as f64;
        let [across, deep] = self.black.size();
        let q = [
            across * 0.5 + (x as f64 - n * 0.5) * self.grid[0],
            deep + (y as f64 - n * 0.5) * self.grid[1],
        ];
        self.black.to_screen(q)
    }

    /// How the count's two blocks are laid on the cleared board for tallies of at most `most` counters
    /// a side: counters a row (in fives), and the step between counters (points).
    pub fn block_shape(&self, most: usize) -> (usize, f64) {
        let n = (self.lines - 1) as f64;
        // the width between the outer lines, and half the board's length less a gap at the middle
        let wide = n * self.grid[0] + self.grid[0] * 0.6;
        let half = n * 0.5 * self.grid[1] + self.grid[1] * 0.3;
        let mut best = (10, 0.0);
        for per_row in [10usize, 20, 30, 40] {
            // one place more than the counters: the seal is pressed after the last
            let rows = (most + 1).div_ceil(per_row) as f64;
            let span = per_row as f64 + (per_row / 5 - 1) as f64 * 0.5;
            let step = (wide / span)
                .min(half / (rows + 0.35))
                .min(self.grid[0] * 1.3);
            if step > best.1 {
                best = (per_row, step);
            }
        }
        best
    }

    /// Where the `i`th counter of seat `seat`'s block lies at the count: the two blocks laid side by side
    /// across the middle of the cleared board, Black's rows toward Black and White's toward White, both
    /// begun from the same side of the board, so their lengths compare from either side of the table.
    pub fn block(&self, seat: usize, i: usize, most: usize) -> [f64; 2] {
        let (per_row, step) = self.block_shape(most);
        let [across, deep] = self.black.size();
        let (row, col) = (i / per_row, i % per_row);
        let span = (per_row as f64 + (per_row / 5 - 1) as f64 * 0.5 - 1.0) * step;
        let x = across * 0.5 - span * 0.5 + (col as f64 + (col / 5) as f64 * 0.5) * step;
        let off = (row as f64 + 0.5) * step + step * 0.18;
        let y = if seat == 0 { deep - off } else { deep + off };
        self.black.to_screen([x, y])
    }

    /// Where the winner's seal is pressed at the count, large, and its half-width (points): in the open
    /// wood beyond the winner's block of `n` counters, toward the winner, on the board's middle line. None
    /// when the blocks leave too little room there (the seal then goes in the place after the last counter).
    pub fn seal_spot(&self, seat: usize, n: usize, most: usize) -> Option<([f64; 2], f64)> {
        let (per_row, step) = self.block_shape(most);
        let rows = n.max(1).div_ceil(per_row) as f64;
        // the block's outer edge, and the wood's edge beyond the outer line
        let outer = rows * step + step * 0.18;
        let limit = (self.lines - 1) as f64 * 0.5 * self.grid[1] + self.grid[1] * 0.4;
        let room = limit - outer;
        let r = (room * 0.42).min(step * 1.25);
        if r < step * 0.8 {
            return None;
        }
        let off = outer + room * 0.5;
        let [across, deep] = self.black.size();
        let y = if seat == 0 { deep - off } else { deep + off };
        Some((self.black.to_screen([across * 0.5, y]), r))
    }

    /// The intersection nearest a screen point, if it is within about half a line of one.
    pub fn nearest(&self, p: [f64; 2]) -> Option<(usize, usize)> {
        let n = (self.lines - 1) as f64;
        let [across, deep] = self.black.size();
        let q = self.black.to_local(p);
        let fx = (q[0] - across * 0.5) / self.grid[0] + n * 0.5;
        let fy = (q[1] - deep) / self.grid[1] + n * 0.5;
        let (x, y) = (fx.round(), fy.round());
        let near = (fx - x).abs() < 0.7 && (fy - y).abs() < 0.7;
        (near && (0.0..=n).contains(&x) && (0.0..=n).contains(&y))
            .then_some((x as usize, y as usize))
    }

    /// Whether a screen point is on the board's wood.
    pub fn on_board(&self, p: [f64; 2]) -> bool {
        (p[0] - self.centre[0]).abs() <= self.half[0]
            && (p[1] - self.centre[1]).abs() <= self.half[1]
    }

    /// The seat whose things are at `p` (bowl, lid or incense), and which.
    pub fn thing_at(&self, p: [f64; 2]) -> Option<(usize, Thing)> {
        for (i, s) in self.seats.iter().enumerate() {
            let d = |q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
            if d(s.bowl) < s.r * 1.1 {
                return Some((i, Thing::Bowl));
            }
            if d(s.lid) < s.r * 1.1 {
                return Some((i, Thing::Lid));
            }
            if d(s.incense) < s.r * 0.6 {
                return Some((i, Thing::Incense));
            }
        }
        for (k, q) in self.sizes.iter().enumerate() {
            if (p[0] - q[0]).hypot(p[1] - q[1]) < self.size_r * 1.4 {
                return Some((0, Thing::Size(k)));
            }
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Bowl,
    Lid,
    Incense,
    Size(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_point_comes_back_to_itself() {
        for size in [
            [390.0, 844.0],
            [1024.0, 768.0],
            [768.0, 1024.0],
            [320.0, 480.0],
        ] {
            for lines in [9, 13, 19] {
                let l = Layout::new(size, lines);
                for x in 0..lines {
                    for y in 0..lines {
                        assert_eq!(l.nearest(l.point(x, y)), Some((x, y)), "{size:?} {lines}");
                        assert!(l.on_board(l.point(x, y)));
                    }
                }
            }
        }
    }

    #[test]
    fn the_board_fits_between_the_seats() {
        let l = Layout::new([390.0, 844.0], 9);
        assert!(l.half[0] * 2.0 < 390.0);
        for s in &l.seats {
            assert!(!l.on_board(s.bowl) && !l.on_board(s.lid) && !l.on_board(s.incense));
            assert!(s.bowl[1] > 0.0 && s.bowl[1] < 844.0);
        }
        // the top player's bowl is at their right: the screen's left
        assert!(l.seats[1].bowl[0] < l.seats[1].lid[0]);
        assert!(l.seats[0].bowl[0] > l.seats[0].lid[0]);
    }

    #[test]
    fn the_count_blocks_lie_on_the_board_apart() {
        for size in [
            [390.0, 844.0],
            [1024.0, 768.0],
            [768.0, 1024.0],
            [320.0, 480.0],
        ] {
            for lines in [9, 13, 19] {
                let l = Layout::new(size, lines);
                // from a close game to the most a side could hold
                for most in [8, 25, 60, lines * lines / 2] {
                    let (_, step) = l.block_shape(most);
                    let mut all = Vec::new();
                    for seat in 0..2 {
                        for i in 0..=most {
                            let p = l.block(seat, i, most);
                            assert!(l.on_board(p), "{size:?} {lines} {most}: {p:?}");
                            all.push(p);
                        }
                    }
                    for (i, a) in all.iter().enumerate() {
                        for b in &all[i + 1..] {
                            let d = (a[0] - b[0]).hypot(a[1] - b[1]);
                            assert!(d > step * 0.9, "{size:?} {lines} {most}: {d} < {step}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_winners_seal_lies_on_the_wood_clear_of_the_blocks() {
        for size in [
            [390.0, 844.0],
            [1024.0, 768.0],
            [768.0, 1024.0],
            [320.0, 480.0],
        ] {
            for lines in [9, 13, 19] {
                let l = Layout::new(size, lines);
                for most in [8, 25, 60, lines * lines / 2] {
                    let (_, step) = l.block_shape(most);
                    for seat in 0..2 {
                        let Some((c, r)) = l.seal_spot(seat, most, most) else {
                            continue;
                        };
                        assert!(r > step * 0.79, "{size:?} {lines} {most}");
                        assert!(l.on_board(c), "{size:?} {lines} {most}");
                        for s2 in 0..2 {
                            for i in 0..=most {
                                let p = l.block(s2, i, most);
                                let d = (p[0] - c[0]).abs().max((p[1] - c[1]).abs());
                                assert!(d > r + step * 0.36, "{size:?} {lines} {most} {seat}");
                            }
                        }
                    }
                }
            }
        }
    }
}
