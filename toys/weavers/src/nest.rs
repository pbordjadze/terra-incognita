//! The nest: one thatch mass hung under the camelthorn's branches, held as a grid of cells over its
//! outline, each holding up to `SLOTS` straws and who pushed each one in (0 the colony, 1.. a seat's
//! weaver, seat + 1). Under it, the chambers: each pair's own room, entered from below, kept warm at
//! night by the thatch around it (White, Bartholomew and Howell 1975: up to about 23 °C above the air).
//!
//! Everything here is plain numbers, the same on every phone: the keeper's grid is sent in chunks and the
//! others adopt it (`net.rs`), and a straw added anywhere lands by the same rule.

/// The grid over the nest's outline.
pub const NX: usize = 18;
pub const NY: usize = 7;
pub const CELLS: usize = NX * NY;
/// Straws a cell holds before it is thatched full.
pub const SLOTS: usize = 6;
/// Who may own a straw: the colony, up to four friends, and each of them gone (5 to 8: their straws
/// kept, in the same ink).
pub const OWNERS: u8 = 9;

/// The owner a person's straws pass to when they leave: the same ink, kept as theirs.
pub fn dried(owner: u8) -> u8 {
    if (1..=4).contains(&owner) {
        owner + 4
    } else {
        owner
    }
}

/// The nest's outline: an ellipse under the branches (world units: the page's width is 1, the ground 0).
pub const CENTRE: [f64; 2] = [0.0, 0.86];
pub const RX: f64 = 0.40;
pub const RY: f64 = 0.15;
const X0: f64 = CENTRE[0] - RX;
const Y0: f64 = CENTRE[1] - RY;
pub const CW: f64 = 2.0 * RX / NX as f64;
pub const CH: f64 = 2.0 * RY / NY as f64;

/// The chambers along the underside, and the order they are taken up in (the middle first).
pub const CHAMBERS: usize = 10;
pub const ORDER: [usize; CHAMBERS] = [4, 5, 3, 6, 2, 7, 1, 8, 0, 9];
/// Chambers taken at the first visit, and the most.
pub const FIRST_OPEN: u8 = 6;
/// Birds a chamber holds through a winter night (up to 8 in one chamber: Lowney et al. 2020; 4 here).
pub const PER_CHAMBER: u32 = 4;
/// A chamber's door is built once its own cell holds this many straws.
pub const DOOR: u8 = 3;
/// The warmth a chamber needs to be counted warm (°C; invented, for the game).
pub const WARM: f64 = 5.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub n: u8,
    pub who: [u8; SLOTS],
}

#[derive(Clone, Debug)]
pub struct Nest {
    pub cells: [Cell; CELLS],
    pub inside: [bool; CELLS],
    /// Chambers taken (a count, in `ORDER`).
    pub open: u8,
    /// Chambers a genet got into this round (bits).
    pub raided: u16,
    /// Bumped whenever a straw comes or goes, so the drawing knows to look.
    pub gen: u64,
}

pub fn cell_centre(c: usize) -> [f64; 2] {
    let (i, j) = (c % NX, c / NX);
    [X0 + (i as f64 + 0.5) * CW, Y0 + (j as f64 + 0.5) * CH]
}

/// How far a point is into the outline: 0 at the middle, 1 on the edge.
pub fn depth(p: [f64; 2]) -> f64 {
    let dx = (p[0] - CENTRE[0]) / RX;
    let dy = (p[1] - CENTRE[1]) / RY;
    (dx * dx + dy * dy).sqrt()
}

/// The underside of the outline at `x` (world y).
pub fn underside(x: f64) -> f64 {
    let u = ((x - CENTRE[0]) / RX).clamp(-1.0, 1.0);
    CENTRE[1] - RY * (1.0 - u * u).max(0.0).sqrt()
}

pub fn chamber_x(k: usize) -> f64 {
    CENTRE[0] - 0.315 + 0.07 * k as f64
}

/// The mouth of chamber `k`'s entrance, on the underside.
pub fn door(k: usize) -> [f64; 2] {
    let x = chamber_x(k);
    [x, underside(x) + 0.012]
}

/// A small mixing hash, the same everywhere.
pub fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

pub fn unit(x: u32) -> f64 {
    mix(x) as f64 / u32::MAX as f64
}

impl Default for Nest {
    fn default() -> Nest {
        Nest::new()
    }
}

impl Nest {
    /// The nest as the colony left it: thick in the middle, thin at the ends and the rim, with the first
    /// chambers' doors built.
    pub fn new() -> Nest {
        let mut inside = [false; CELLS];
        for (c, x) in inside.iter_mut().enumerate() {
            *x = depth(cell_centre(c)) < 1.02;
        }
        let mut cells = [Cell::default(); CELLS];
        for c in 0..CELLS {
            if !inside[c] {
                continue;
            }
            let d = depth(cell_centre(c));
            let x = cell_centre(c)[0].abs() / RX;
            let want = (1.05 - 0.55 * d * d - 0.5 * x) * SLOTS as f64
                + 1.2 * (unit(c as u32 ^ 0x5EED) - 0.5);
            cells[c].n = want.round().clamp(0.0, SLOTS as f64) as u8;
        }
        let mut nest = Nest {
            cells,
            inside,
            open: FIRST_OPEN,
            raided: 0,
            gen: 1,
        };
        for &k in ORDER.iter().take(FIRST_OPEN as usize) {
            if let Some(c) = nest.door_cell(k) {
                nest.cells[c].n = nest.cells[c].n.max(DOOR);
            }
        }
        nest
    }

    pub fn fill(&self, c: usize) -> f64 {
        self.cells[c].n as f64 / SLOTS as f64
    }

    /// The cell a point falls in, or the nearest inside one if it is just outside the outline.
    pub fn cell_at(&self, p: [f64; 2]) -> Option<usize> {
        if depth(p) > 1.25 {
            return None;
        }
        (0..CELLS).filter(|&c| self.inside[c]).min_by(|&a, &b| {
            let da = dist2(cell_centre(a), p);
            let db = dist2(cell_centre(b), p);
            da.total_cmp(&db)
        })
    }

    /// A straw pushed in at cell `c` by `owner`: into `c`, or, if it is full, the nearest cell that
    /// isn't. Where it went (cell, slot), or None when the whole nest is thatched full.
    pub fn add(&mut self, c: usize, owner: u8) -> Option<(usize, usize)> {
        let c = c.min(CELLS - 1);
        let owner = owner.min(OWNERS - 1);
        let at = if self.inside[c] && (self.cells[c].n as usize) < SLOTS {
            c
        } else {
            let p = cell_centre(c);
            (0..CELLS)
                .filter(|&k| self.inside[k] && (self.cells[k].n as usize) < SLOTS)
                .min_by(|&a, &b| dist2(cell_centre(a), p).total_cmp(&dist2(cell_centre(b), p)))?
        };
        let cell = &mut self.cells[at];
        let slot = cell.n as usize;
        cell.who[slot] = owner;
        cell.n += 1;
        self.gen += 1;
        Some((at, slot))
    }

    /// The wind at dawn: some cells lose their outermost straw (the same cells on every phone).
    pub fn weather(&mut self, round: u32) {
        for c in 0..CELLS {
            if self.inside[c]
                && self.cells[c].n > 0
                && unit(c as u32 ^ round.wrapping_mul(0x9E37)) < 0.3
            {
                self.cells[c].n -= 1;
            }
        }
        self.gen += 1;
    }

    /// Straws of a weaver who left stay where they were put, in their ink.
    pub fn hand_over(&mut self, owner: u8) {
        for cell in &mut self.cells {
            for s in 0..cell.n as usize {
                if cell.who[s] == owner {
                    cell.who[s] = dried(owner);
                }
            }
        }
        self.gen += 1;
    }

    pub fn door_cell(&self, k: usize) -> Option<usize> {
        self.cell_at(door(k.min(CHAMBERS - 1)))
    }

    pub fn taken(&self, k: usize) -> bool {
        ORDER.iter().take(self.open as usize).any(|&o| o == k)
    }

    pub fn built(&self, k: usize) -> bool {
        self.door_cell(k).is_some_and(|c| self.cells[c].n >= DOOR)
    }

    /// How well chamber `k` is wrapped: the mean fill of the cells over and beside it (0..1).
    pub fn insulation(&self, k: usize) -> f64 {
        let x = chamber_x(k);
        let (mut s, mut n) = (0.0, 0.0);
        for c in 0..CELLS {
            if !self.inside[c] {
                continue;
            }
            let p = cell_centre(c);
            if (p[0] - x).abs() <= 0.075 {
                s += self.fill(c);
                n += 1.0;
            }
        }
        if n > 0.0 {
            s / n
        } else {
            0.0
        }
    }

    /// A chamber's air through the night with `air` outside (°C); `holds` is the rule that thatch
    /// keeps warmth in (off, the chamber is as cold as the night).
    pub fn warmth(&self, k: usize, air: f64, holds: bool) -> f64 {
        if !holds || !self.built(k) {
            return air + 0.5;
        }
        air + 23.0 * self.insulation(k).powf(1.3)
    }

    pub fn warm(&self, k: usize, air: f64, holds: bool) -> bool {
        self.taken(k) && self.raided & (1 << k) == 0 && self.warmth(k, air, holds) >= WARM
    }

    /// Birds in the colony, and those warm tonight.
    pub fn colony(&self) -> u32 {
        self.open as u32 * PER_CHAMBER
    }

    pub fn warm_birds(&self, air: f64, holds: bool) -> u32 {
        (0..CHAMBERS).filter(|&k| self.warm(k, air, holds)).count() as u32 * PER_CHAMBER
    }

    /// The straws in the nest.
    pub fn straws(&self) -> u32 {
        self.cells.iter().map(|c| c.n as u32).sum()
    }

    /// Cells `from..from + n` as text: a cell is its count then its owners, a hex digit each.
    pub fn chunk(&self, from: usize, n: usize) -> String {
        let mut s = String::with_capacity(n * (SLOTS + 1));
        for c in from..(from + n).min(CELLS) {
            let cell = &self.cells[c];
            s.push(hex(cell.n));
            for k in 0..SLOTS {
                s.push(hex(if k < cell.n as usize { cell.who[k] } else { 0 }));
            }
        }
        s
    }

    /// The cells of a chunk, checked: None if any digit is out of range.
    pub fn read_chunk(from: usize, text: &str) -> Option<Vec<(usize, Cell)>> {
        let b = text.as_bytes();
        if b.is_empty() || !b.len().is_multiple_of(SLOTS + 1) || from >= CELLS {
            return None;
        }
        let n = b.len() / (SLOTS + 1);
        if from + n > CELLS {
            return None;
        }
        let mut out = Vec::with_capacity(n);
        for (i, w) in b.chunks(SLOTS + 1).enumerate() {
            let count = unhex(w[0])?;
            if count as usize > SLOTS {
                return None;
            }
            let mut cell = Cell {
                n: count,
                who: [0; SLOTS],
            };
            for k in 0..SLOTS {
                let o = unhex(w[k + 1])?;
                if o >= OWNERS {
                    return None;
                }
                cell.who[k] = if k < count as usize { o } else { 0 };
            }
            out.push((from + i, cell));
        }
        Some(out)
    }

    /// The nest kept between visits: chambers taken, then each cell's count (owners forgotten).
    pub fn save(&self) -> String {
        let mut s = format!("{} ", self.open);
        for c in &self.cells {
            s.push(hex(c.n));
        }
        s
    }

    pub fn restore(&mut self, text: &str) -> bool {
        let mut it = text.split_whitespace();
        let (Some(open), Some(grid)) = (it.next(), it.next()) else {
            return false;
        };
        let Ok(open) = open.parse::<u8>() else {
            return false;
        };
        let b = grid.as_bytes();
        if b.len() != CELLS {
            return false;
        }
        let mut cells = [Cell::default(); CELLS];
        for (c, &d) in b.iter().enumerate() {
            match unhex(d) {
                Some(n) if (n as usize) <= SLOTS => {
                    cells[c].n = if self.inside[c] { n } else { 0 };
                }
                _ => return false,
            }
        }
        self.cells = cells;
        self.open = open.clamp(FIRST_OPEN, CHAMBERS as u8);
        self.gen += 1;
        true
    }
}

pub fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

fn hex(n: u8) -> char {
    char::from_digit((n & 15) as u32, 16).unwrap_or('0')
}

fn unhex(b: u8) -> Option<u8> {
    (b as char).to_digit(16).map(|d| d as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_straw_goes_to_the_nearest_room_when_a_cell_is_full() {
        let mut n = Nest::new();
        let c = n.cell_at(CENTRE).unwrap();
        n.cells[c].n = SLOTS as u8;
        let (at, _) = n.add(c, 1).unwrap();
        assert_ne!(at, c);
        assert!(dist2(cell_centre(at), cell_centre(c)) < 2.5 * CW * CW + 2.5 * CH * CH);
        assert_eq!(n.cells[at].who[n.cells[at].n as usize - 1], 1);
    }

    #[test]
    fn chunks_round_trip_and_junk_is_refused() {
        let mut n = Nest::new();
        n.add(40, 2);
        let text = n.chunk(35, 10);
        let back = Nest::read_chunk(35, &text).unwrap();
        for (c, cell) in back {
            assert_eq!(cell.n, n.cells[c].n);
        }
        assert!(Nest::read_chunk(35, "zz").is_none());
        assert!(Nest::read_chunk(CELLS - 1, &n.chunk(0, 3)).is_none());
        assert!(Nest::read_chunk(0, "7000000").is_none());
        assert!(Nest::read_chunk(0, "1900000").is_none());
    }

    #[test]
    fn thick_thatch_keeps_a_chamber_warm_and_thin_does_not() {
        let mut n = Nest::new();
        let k = ORDER[0];
        assert!(n.warm(k, -1.0, true));
        assert!(!n.warm(k, -1.0, false));
        for c in &mut n.cells {
            c.n = 1;
        }
        assert!(!n.warm(k, -1.0, true));
    }

    #[test]
    fn the_nest_is_kept_between_visits() {
        let mut n = Nest::new();
        n.open = 8;
        n.add(50, 0);
        let s = n.save();
        let mut m = Nest::new();
        assert!(m.restore(&s));
        assert_eq!(m.open, 8);
        assert_eq!(m.straws(), n.straws());
        assert!(!m.restore("8 xyz"));
    }
}
