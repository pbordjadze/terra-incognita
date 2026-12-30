//! The count at the end (articles 7, 8 and 10): the dead stones the players agreed come off as
//! prisoners; empty points surrounded by one side's live stones are its territory, except the eyes of
//! stones in seki; prisoners are filled into the other side's territory; komi is added to White's.
//! Territory plus prisoners against territory plus prisoners comes out the same as filling and counting,
//! and that is how it is computed here. Area scoring (stones on the board plus territory, the Chinese
//! count) is beside it for the engine's playouts and for the switch.

use super::board::{Board, BLACK, CELLS, EDGE, EMPTY, WHITE};
use super::Color;

/// Who an empty point (or a dead stone's point) counts for at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Black,
    White,
    /// Neutral: dame, or an eye of stones in seki.
    None,
}

/// The count of a finished game.
#[derive(Clone, Debug)]
pub struct Count {
    /// Each point's owner after the dead stones come off (by padded point index); stones alive are None.
    pub owner: Vec<Owner>,
    /// Points of territory (Black's, White's).
    pub territory: [u32; 2],
    /// Prisoners each side holds, the dead stones included (Black's, White's).
    pub prisoners: [u32; 2],
    /// Stones alive on the board (Black's, White's), for the area count.
    pub alive: [u32; 2],
    /// White's komi.
    pub komi: f32,
    /// Chains in seki (any of their stones' points).
    pub seki: Vec<u16>,
}

impl Count {
    /// Black's points (territory and prisoners) less White's (and the komi): above 0 Black wins, below
    /// White, 0 a jigo (a draw; only with komi off).
    pub fn margin(&self) -> f32 {
        let b = self.territory[0] as f32 + self.prisoners[0] as f32;
        let w = self.territory[1] as f32 + self.prisoners[1] as f32 + self.komi;
        b - w
    }

    /// The same game counted by area: stones alive and territory.
    pub fn area_margin(&self) -> f32 {
        let b = self.territory[0] as f32 + self.alive[0] as f32;
        let w = self.territory[1] as f32 + self.alive[1] as f32 + self.komi;
        b - w
    }

    pub fn winner(&self) -> Option<Color> {
        let m = self.margin();
        if m > 0.0 {
            Some(Color::Black)
        } else if m < 0.0 {
            Some(Color::White)
        } else {
            None
        }
    }
}

/// Counts `board` with the stones at the points `dead` marks taken off, and `komi` for White.
pub fn count(board: &Board, dead: &[bool], komi: f32) -> Count {
    let mut cell = [EDGE; CELLS];
    let mut prisoners = board.prisoners;
    let mut alive = [0u32; 2];
    for p in board.points() {
        let c = board.get(p);
        let is_dead = dead.get(p as usize).copied().unwrap_or(false);
        if (c == BLACK || c == WHITE) && is_dead {
            // a dead stone goes to the other side's prisoners
            let taker = if c == BLACK { 1 } else { 0 };
            prisoners[taker] += 1;
            cell[p as usize] = EMPTY;
        } else {
            cell[p as usize] = c;
            if c == BLACK {
                alive[0] += 1;
            } else if c == WHITE {
                alive[1] += 1;
            }
        }
    }
    let w = board.width();
    let regions = Regions::of(&cell, w);
    let seki = seki_chains(&cell, w, &regions);
    let mut owner = vec![Owner::None; CELLS];
    let mut territory = [0u32; 2];
    for r in &regions.list {
        let o = match (r.black, r.white) {
            (true, false) => Owner::Black,
            (false, true) => Owner::White,
            _ => Owner::None,
        };
        // the eyes of stones in seki are not territory (article 8)
        let in_seki = o != Owner::None && r.borders.iter().any(|b| seki.contains(b));
        let o = if in_seki { Owner::None } else { o };
        for &p in &r.points {
            owner[p as usize] = o;
        }
        match o {
            Owner::Black => territory[0] += r.points.len() as u32,
            Owner::White => territory[1] += r.points.len() as u32,
            Owner::None => {}
        }
    }
    let mut seki_points = Vec::new();
    for p in board.points() {
        let c = cell[p as usize];
        if (c == BLACK || c == WHITE) && seki.contains(&regions.chain[p as usize]) {
            seki_points.push(p);
        }
    }
    Count {
        owner,
        territory,
        prisoners,
        alive,
        komi,
        seki: seki_points,
    }
}

/// The empty regions and the chains, found by flood fill on a plain grid.
struct Regions {
    list: Vec<Region>,
    /// Each stone's chain number (a name, an index into `libs`).
    chain: Vec<u32>,
    /// Each chain's liberties.
    libs: Vec<u32>,
}

struct Region {
    points: Vec<u16>,
    black: bool,
    white: bool,
    /// The chains round it.
    borders: Vec<u32>,
}

const NONE: u32 = u32::MAX;

fn near(p: usize, w: usize) -> [usize; 4] {
    [p - 1, p + 1, p - w, p + w]
}

impl Regions {
    fn of(cell: &[u8; CELLS], w: usize) -> Regions {
        let mut r = Regions {
            list: Vec::new(),
            chain: vec![NONE; CELLS],
            libs: Vec::new(),
        };
        let mut region = vec![NONE; CELLS];
        let mut stack = Vec::with_capacity(CELLS);
        for start in 0..CELLS {
            let c = cell[start];
            if c == EMPTY && region[start] == NONE {
                let reg = fill_region(cell, w, start, r.list.len() as u32, &mut region, &mut stack);
                r.list.push(reg);
            } else if (c == BLACK || c == WHITE) && r.chain[start] == NONE {
                let id = r.libs.len() as u32;
                let libs = fill_chain(cell, w, start, id, &mut r.chain, &mut stack);
                r.libs.push(libs);
            }
        }
        for reg in &mut r.list {
            for &p in &reg.points {
                for q in near(p as usize, w) {
                    let ch = r.chain[q];
                    if ch != NONE && !reg.borders.contains(&ch) {
                        reg.borders.push(ch);
                    }
                }
            }
        }
        r
    }
}

/// The empty region through `start`, its points named `id` in `region`.
fn fill_region(
    cell: &[u8; CELLS],
    w: usize,
    start: usize,
    id: u32,
    region: &mut [u32],
    stack: &mut Vec<usize>,
) -> Region {
    let mut r = Region {
        points: Vec::new(),
        black: false,
        white: false,
        borders: Vec::new(),
    };
    region[start] = id;
    stack.push(start);
    while let Some(p) = stack.pop() {
        r.points.push(p as u16);
        for q in near(p, w) {
            match cell[q] {
                EMPTY if region[q] == NONE => {
                    region[q] = id;
                    stack.push(q);
                }
                BLACK => r.black = true,
                WHITE => r.white = true,
                _ => {}
            }
        }
    }
    r
}

/// The chain through `start`, named `id` in `chain`; returns its liberties.
fn fill_chain(
    cell: &[u8; CELLS],
    w: usize,
    start: usize,
    id: u32,
    chain: &mut [u32],
    stack: &mut Vec<usize>,
) -> u32 {
    let c = cell[start];
    let mut seen: Vec<usize> = Vec::new();
    chain[start] = id;
    stack.push(start);
    while let Some(p) = stack.pop() {
        for q in near(p, w) {
            if cell[q] == c && chain[q] == NONE {
                chain[q] = id;
                stack.push(q);
            } else if cell[q] == EMPTY && !seen.contains(&q) {
                seen.push(q);
            }
        }
    }
    seen.len() as u32
}

/// The chains in seki: alive (they were not marked dead) and sharing a liberty with a live enemy chain
/// that neither side can fill, a point where a stone of either colour would be left in atari without
/// taking anything. A wall beside unfilled dame, or a stone that one move would join to its group, can be
/// filled safely by one side, so leaving the dame unfilled costs no one their territory.
fn seki_chains(cell: &[u8; CELLS], w: usize, r: &Regions) -> Vec<u32> {
    let mut out = Vec::new();
    for reg in r.list.iter().filter(|g| g.black && g.white) {
        for &p in &reg.points {
            let p = p as usize;
            let around = near(p, w);
            let touches = |c: u8| around.iter().any(|&q| cell[q] == c);
            if !(touches(BLACK) && touches(WHITE)) {
                continue;
            }
            if fills_safely(cell, w, r, p, BLACK) || fills_safely(cell, w, r, p, WHITE) {
                continue;
            }
            for &q in &around {
                let ch = r.chain[q];
                if ch != NONE && !out.contains(&ch) {
                    out.push(ch);
                }
            }
        }
    }
    out
}

/// Whether a stone of `colour` set on the empty point `p` takes something or keeps two liberties.
fn fills_safely(cell: &[u8; CELLS], w: usize, r: &Regions, p: usize, colour: u8) -> bool {
    let around = near(p, w);
    let mut libs: Vec<usize> = around
        .iter()
        .copied()
        .filter(|&q| cell[q] == EMPTY)
        .collect();
    let mut own: Vec<u32> = Vec::new();
    for &q in &around {
        let ch = r.chain[q];
        if ch == NONE {
            continue;
        }
        if cell[q] == colour {
            if !own.contains(&ch) {
                own.push(ch);
            }
        } else if r.libs[ch as usize] == 1 {
            // its last liberty is `p`: the stone takes it
            return true;
        }
    }
    for x in 0..CELLS {
        if r.chain[x] != NONE && own.contains(&r.chain[x]) {
            for q in near(x, w) {
                if cell[q] == EMPTY && q != p && !libs.contains(&q) {
                    libs.push(q);
                }
            }
        }
    }
    libs.len() >= 2
}

/// The area count of a playout's last position (every dead stone already taken by playing on): stones,
/// and the empty points whose neighbours are all one side's. Black's less White's, before komi.
pub fn area_quick(board: &Board) -> i32 {
    let mut n = 0i32;
    for p in board.points() {
        match board.get(p) {
            BLACK => n += 1,
            WHITE => n -= 1,
            _ => {
                let mut b = false;
                let mut wh = false;
                for q in board.around(p) {
                    match board.get(q) {
                        BLACK => b = true,
                        WHITE => wh = true,
                        _ => {}
                    }
                }
                if b && !wh {
                    n += 1;
                } else if wh && !b {
                    n -= 1;
                }
            }
        }
    }
    n
}
