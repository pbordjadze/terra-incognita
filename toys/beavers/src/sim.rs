//! The stream, the dam and the pond, as numbers (no pictures here). The dam is a wall of cells across the
//! valley, looked at from downstream: each cell is bank, open, bare sticks or sticks packed with mud. The
//! stream fills the pond behind it; the water leaves through every opening below its surface, as fast as
//! the depth above that opening drives it (Torricelli: the speed through a hole grows with the square root
//! of the head over it, so a gap near the bed of a deep pond drains most), and over the crest wherever the
//! crest is low. Bare sticks let water through; mud seals them. What leaves falls to the stream below, and
//! how loud it is depends on how far it falls: a gap under the tailwater leaks silently.
//!
//! The rates are a model's, sped up so that a go takes a minute or two: a real pond takes days to fill and
//! weeks to freeze over. What follows the real rules is the shape of it (`SOURCES.md`).

use crate::rng::Rng;

/// Rows of cells up the dam, and their height (m).
pub const ROWS: usize = 9;
pub const ROW_H: f64 = 0.16;
/// The most columns across the valley, and their width (m).
pub const COLS_MAX: usize = 15;
pub const COL_W: f64 = 0.40;
const G: f64 = 9.81;

/// How freely water passes each kind of cell (a discharge coefficient times the open fraction, in the
/// model's units): open air above the crest, a gap inside the stack, bare sticks, sticks with mud.
const K_AIR: f64 = 0.040;
const K_GAP: f64 = 0.004;
const K_STICK: f64 = 0.0008;
const K_MUD: f64 = 0.00002;
/// The pond's surface area grows as it rises (the valley widens up its sides): area(L) = AREA (0.3 + L).
const AREA: f64 = 0.8;
/// Water over the crest deeper than this wears the top of that column away, at this rate.
const ERODE_D: f64 = 0.07;
const ERODE_K: f64 = 9.0;

/// The rules, as their switches name them.
pub const RULES: [&str; 3] = [
    "Beavers mend what they hear",
    "Bare sticks let water through",
    "Ice closes in from the banks",
];
pub const HEAR: usize = 0;
pub const SEEP: usize = 1;
pub const FREEZE: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Bank,
    Open,
    Sticks,
    Mud,
}

impl Cell {
    pub fn code(self) -> char {
        match self {
            Cell::Bank => 'b',
            Cell::Open => 'o',
            Cell::Sticks => 's',
            Cell::Mud => 'm',
        }
    }
    pub fn from_code(c: char) -> Option<Cell> {
        Some(match c {
            'b' => Cell::Bank,
            'o' => Cell::Open,
            's' => Cell::Sticks,
            'm' => Cell::Mud,
            _ => return None,
        })
    }
}

/// What happened in a step, for the pictures and the sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// a beaver laid a stick or packed mud into a cell
    Laid { c: usize, r: usize, mud: bool },
    /// the water over the crest tore a cell away
    Torn { c: usize, r: usize },
    /// the spate arrives
    Spate,
}

/// One cell's flow and how loud it is.
#[derive(Clone, Copy, Default, Debug)]
pub struct Leak {
    pub q: f64,
    pub loud: f64,
    /// how far it falls to the water below (m)
    pub fall: f64,
}

pub struct Stream {
    pub cols: usize,
    pub cells: [[Cell; ROWS]; COLS_MAX],
    /// the left edge of column 0 (m; the valley's middle is 0)
    pub x0: f64,
    /// the pond's surface, the stream's below the dam (m above the bed)
    pub level: f64,
    pub tail: f64,
    /// the stream's flow into the pond now, and its usual flow
    pub inflow: f64,
    pub base: f64,
    /// a spate: when it peaks (s into the go), how many times the usual flow
    pub spate: Option<(f64, f64)>,
    pub leaks: [[Leak; ROWS]; COLS_MAX],
    pub out: f64,
    /// how worn each column's top is by water over it, and how many cells it has lost
    wear: [f64; COLS_MAX],
    pub torn: [u8; COLS_MAX],
    pub on: [bool; 3],
    pub events: Vec<Event>,
    spate_told: bool,
}

impl Stream {
    pub fn new(cols: usize) -> Stream {
        let cols = cols.clamp(3, COLS_MAX);
        Stream {
            cols,
            cells: [[Cell::Bank; ROWS]; COLS_MAX],
            x0: -(cols as f64) * COL_W * 0.5,
            level: 0.3,
            tail: 0.08,
            inflow: 0.0,
            base: 0.0,
            spate: None,
            leaks: [[Leak::default(); ROWS]; COLS_MAX],
            out: 0.0,
            wear: [0.0; COLS_MAX],
            torn: [0; COLS_MAX],
            on: [true; 3],
            events: Vec::with_capacity(16),
            spate_told: false,
        }
    }

    /// Lays out a dam for a go: the valley's sides as bank, a crest with its low places, the gaps inside.
    pub fn lay(&mut self, rng: &mut Rng, hard: usize, quiet: usize) {
        let n = self.cols;
        let half = n as f64 * 0.5;
        for c in 0..n {
            // the valley's cross-section: flat in the middle, its sides rising to the banks
            let u = ((c as f64 + 0.5 - half).abs() / half).clamp(0.0, 1.0);
            let bed = ((u.powf(2.2) * (ROWS as f64 + 1.0)).floor() as usize).min(ROWS);
            // the crest a little uneven, lower in one or two places the water will find
            let crest = (ROWS as f64 - 2.6 + rng.signed() * 0.9).round() as usize;
            for r in 0..ROWS {
                self.cells[c][r] = if r < bed {
                    Cell::Bank
                } else if r < crest.min(ROWS) {
                    if rng.unit() < 0.2 + 0.04 * hard as f64 {
                        Cell::Sticks
                    } else {
                        Cell::Mud
                    }
                } else {
                    Cell::Open
                };
            }
        }
        // the low notch where it spills now
        let notch = rng.below(n / 2) + n / 4;
        for r in (ROWS - 4)..ROWS {
            if self.cells[notch][r] != Cell::Bank {
                self.cells[notch][r] = Cell::Open;
            }
        }
        // gaps in the stack just under the pond: loud, they pour and splash
        for _ in 0..(2 + hard.min(3)) {
            let c = rng.below(n);
            let r = 2 + rng.below(2);
            if self.cells[c][r] != Cell::Bank && r < self.crest_row(c) {
                self.cells[c][r] = Cell::Open;
            }
        }
        // gaps at the foot, under the stream below: they drain the most and make no sound
        let mid = n / 2;
        for k in 0..quiet {
            let c =
                (mid as isize + [0isize, -2, 2, -3, 3][k % 5]).clamp(0, n as isize - 1) as usize;
            let r = self.bed_row(c);
            if r < ROWS {
                self.cells[c][r] = Cell::Open;
            }
        }
        self.wear = [0.0; COLS_MAX];
        self.torn = [0; COLS_MAX];
        self.spate_told = false;
    }

    /// The valley's bed across it at `x` (m): flat in the middle, its sides rising to the banks (the same
    /// shape `lay` gives the columns, unrounded).
    pub fn bed_at(&self, x: f64) -> f64 {
        let half = self.cols as f64 * COL_W * 0.5;
        let u = (x.abs() / half).min(1.0);
        u.powf(2.2) * (ROWS as f64 + 1.0) * ROW_H + (x.abs() - half).max(0.0) * 0.6
    }

    /// The first row of a column above its bank.
    pub fn bed_row(&self, c: usize) -> usize {
        (0..ROWS)
            .find(|&r| self.cells[c][r] != Cell::Bank)
            .unwrap_or(ROWS)
    }

    /// The row above the column's highest built cell (its crest), and that height in metres.
    pub fn crest_row(&self, c: usize) -> usize {
        (0..ROWS)
            .rev()
            .find(|&r| self.cells[c][r] != Cell::Open)
            .map_or(0, |r| r + 1)
    }
    pub fn crest(&self, c: usize) -> f64 {
        self.crest_row(c) as f64 * ROW_H
    }
    /// The lowest place along the crest (m).
    pub fn low(&self) -> f64 {
        (0..self.cols)
            .map(|c| self.crest(c))
            .fold(f64::INFINITY, f64::min)
    }

    pub fn x_mid(&self, c: usize) -> f64 {
        self.x0 + (c as f64 + 0.5) * COL_W
    }

    fn pass(&self, c: usize, r: usize) -> f64 {
        match self.cells[c][r] {
            Cell::Bank => 0.0,
            Cell::Open if r >= self.crest_row(c) => K_AIR,
            Cell::Open => K_GAP,
            Cell::Sticks if self.on[SEEP] => K_STICK,
            Cell::Sticks => K_MUD,
            Cell::Mud => K_MUD,
        }
    }

    /// The flow through one cell: the head over each slice of it, from the pond's surface down to the
    /// higher of the slice and the water below.
    fn leak(&self, c: usize, r: usize) -> Leak {
        let k = self.pass(c, r);
        let y0 = r as f64 * ROW_H;
        let top = ((r + 1) as f64 * ROW_H).min(self.level);
        if k <= 0.0 || top <= y0 {
            return Leak::default();
        }
        let slices = 4;
        let dy = (top - y0) / slices as f64;
        let mut q = 0.0;
        for i in 0..slices {
            let y = y0 + (i as f64 + 0.5) * dy;
            let head = self.level - y.max(self.tail);
            if head > 0.0 {
                q += k * dy / ROW_H * (2.0 * G * head).sqrt();
            }
        }
        let fall = (0.5 * (y0 + top) - self.tail).max(0.0);
        // bare sticks let it through in drips, not a jet: quieter for the same water
        let kind = if self.cells[c][r] == Cell::Open {
            1.0
        } else {
            0.45
        };
        Leak {
            q,
            loud: q * (fall + 0.015) * kind,
            fall,
        }
    }

    /// One step of `dt` seconds, `t` seconds into the go.
    pub fn step(&mut self, t: f64, dt: f64) {
        let bump = match self.spate {
            Some((peak, times)) => {
                let x = (t - peak) / 6.0;
                if x > -1.6 && !self.spate_told {
                    self.spate_told = true;
                    self.events.push(Event::Spate);
                }
                (times - 1.0) * (-x * x).exp()
            }
            None => 0.0,
        };
        self.inflow = self.base * (1.0 + bump);
        let mut out = 0.0;
        for c in 0..self.cols {
            for r in 0..ROWS {
                let l = self.leak(c, r);
                self.leaks[c][r] = l;
                out += l.q;
            }
        }
        self.out = out;
        let area = AREA * (0.3 + self.level.max(0.0));
        self.level =
            (self.level + (self.inflow - out) / area * dt).clamp(0.0, ROWS as f64 * ROW_H + 0.3);
        // the stream below rises with what pours into it
        let tail = 0.05 + 0.55 * out.max(0.0).sqrt();
        self.tail += (tail.min(0.4) - self.tail) * (dt * 2.0).min(1.0);
        self.erode(dt);
    }

    /// Water deep over a column's crest tears its top away, a cell at a time.
    fn erode(&mut self, dt: f64) {
        for c in 0..self.cols {
            let d = self.level - self.crest(c);
            if d > ERODE_D {
                self.wear[c] += (d - ERODE_D) * ERODE_K * dt;
            } else {
                self.wear[c] = (self.wear[c] - dt * 0.2).max(0.0);
            }
            if self.wear[c] >= 1.0 {
                self.wear[c] = 0.0;
                let r = self.crest_row(c);
                if r > 0 && matches!(self.cells[c][r - 1], Cell::Sticks | Cell::Mud) {
                    self.cells[c][r - 1] = Cell::Open;
                    self.torn[c] = self.torn[c].saturating_add(1);
                    self.events.push(Event::Torn { c, r: r - 1 });
                }
            }
        }
    }

    /// Whether the dam has given way: a column torn down well under the water.
    pub fn breached(&self) -> Option<usize> {
        (0..self.cols).find(|&c| self.torn[c] >= 2 && self.crest(c) < self.level - 0.22)
    }

    /// Tears a column down to its bed, a cell a call (the breach running out).
    pub fn wash(&mut self, c: usize) -> bool {
        let r = self.crest_row(c);
        if r > 0 && matches!(self.cells[c][r - 1], Cell::Sticks | Cell::Mud) {
            self.cells[c][r - 1] = Cell::Open;
            self.events.push(Event::Torn { c, r: r - 1 });
            return true;
        }
        false
    }

    /// A beaver's work on a cell: a stick into an opening, mud into bare sticks. Into a sealed cell it
    /// goes on top, if that is open.
    pub fn build(&mut self, c: usize, r: usize) -> bool {
        if c >= self.cols || r >= ROWS {
            return false;
        }
        let (c, r) = match self.cells[c][r] {
            Cell::Mud | Cell::Bank => {
                let up = self.crest_row(c);
                if up >= ROWS {
                    return false;
                }
                (c, up)
            }
            // nothing can be laid on air: a stick for the open sky above the crest goes on the crest
            Cell::Open => (c, r.min(self.crest_row(c))),
            Cell::Sticks => (c, r),
        };
        let mud = match self.cells[c][r] {
            Cell::Open => {
                self.cells[c][r] = Cell::Sticks;
                false
            }
            Cell::Sticks => {
                self.cells[c][r] = Cell::Mud;
                true
            }
            _ => return false,
        };
        self.events.push(Event::Laid { c, r, mud });
        true
    }

    /// The loudest leak not in `taken`, if any is loud enough to hear.
    pub fn loudest(&self, taken: &[(usize, usize)]) -> Option<(usize, usize)> {
        let mut best = None;
        let mut most = 2.0e-4;
        for c in 0..self.cols {
            for r in 0..ROWS {
                let l = self.leaks[c][r].loud;
                if l > most && !taken.contains(&(c, r)) {
                    most = l;
                    best = Some((c, r));
                }
            }
        }
        best
    }

    /// The whole dam as a string of cell codes, column by column.
    pub fn code(&self) -> String {
        let mut s = String::with_capacity(self.cols * ROWS);
        for c in 0..self.cols {
            for r in 0..ROWS {
                s.push(self.cells[c][r].code());
            }
        }
        s
    }
    pub fn decode(&mut self, s: &str) -> bool {
        let cells: Vec<Cell> = s.chars().filter_map(Cell::from_code).collect();
        if cells.len() != self.cols * ROWS || s.chars().count() != cells.len() {
            return false;
        }
        for c in 0..self.cols {
            for r in 0..ROWS {
                self.cells[c][r] = cells[c * ROWS + r];
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sealed_dam_fills_and_a_gap_at_the_foot_drains_it() {
        let mut s = Stream::new(9);
        for c in 0..9 {
            for r in 0..ROWS {
                s.cells[c][r] = if r < 7 { Cell::Mud } else { Cell::Open };
            }
        }
        s.base = 0.012;
        s.level = 0.4;
        for _ in 0..1800 {
            s.step(0.0, 1.0 / 60.0);
        }
        let sealed = s.level;
        assert!(sealed > 0.7, "sealed {sealed}");
        s.cells[4][0] = Cell::Open;
        for _ in 0..3600 {
            s.step(0.0, 1.0 / 60.0);
        }
        assert!(s.level < sealed - 0.05, "{} vs {sealed}", s.level);
        // the gap at the foot under the stream below is quiet for all the water it takes
        let foot = s.leaks[4][0];
        assert!(foot.q > 0.0 && foot.fall < 0.05, "{foot:?}");
    }

    #[test]
    fn building_fills_then_seals_then_raises() {
        let mut s = Stream::new(5);
        for c in 0..5 {
            for r in 0..ROWS {
                s.cells[c][r] = if r < 3 { Cell::Mud } else { Cell::Open };
            }
        }
        assert!(s.build(2, 3));
        assert_eq!(s.cells[2][3], Cell::Sticks);
        assert!(s.build(2, 3));
        assert_eq!(s.cells[2][3], Cell::Mud);
        assert!(s.build(2, 3));
        assert_eq!(s.cells[2][4], Cell::Sticks);
        let code = s.code();
        let mut t = Stream::new(5);
        assert!(t.decode(&code));
        assert_eq!(t.code(), code);
        assert!(!t.decode("xyz"));
    }
}
