//! The board: stones on the intersections of a square grid (9, 13 or 19 lines), the chains they make,
//! their liberties, captures, the ko point and the suicide rule, as the Nihon Ki-in's rules of 1989 put
//! them (articles 3 to 6; `SOURCES.md` quotes them). Nothing here draws.
//!
//! The grid is kept with a border of edge cells round it, so a point's four neighbours are always
//! `p - 1`, `p + 1`, `p - w` and `p + w`. Each chain keeps its pseudo-liberties (every stone's empty
//! neighbours counted, so a point shared by two stones counts twice) with their sum and the sum of their
//! squares: a chain is in atari exactly when every pseudo-liberty is the same point, that is when
//! `n * sum_sq == sum * sum`, and that point is `sum / n`. The engine's playouts lean on that test, which
//! costs nothing.

use super::Color;

/// The most lines a board has.
pub const MAX: usize = 19;
/// The widest row, with its border.
pub const W_MAX: usize = MAX + 2;
/// Cells in the largest board with its border.
pub const CELLS: usize = W_MAX * W_MAX;

pub const EMPTY: u8 = 0;
pub const BLACK: u8 = 1;
pub const WHITE: u8 = 2;
pub const EDGE: u8 = 3;

/// Why a stone can't be played there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Illegal {
    /// Off the board or on a stone.
    Occupied,
    /// It would retake the ko at once (article 6).
    Ko,
    /// Its own chain would be left without a liberty (article 4).
    Suicide,
}

/// The rules that a reader can switch off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// A stone taken in a ko can't be retaken on the very next move.
    pub ko: bool,
    /// A stone may not be played where its chain would have no liberty.
    pub no_suicide: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            ko: true,
            no_suicide: true,
        }
    }
}

#[derive(Clone)]
pub struct Board {
    size: usize,
    w: usize,
    cell: [u8; CELLS],
    /// Each stone's chain, named by one of its stones.
    head: [u16; CELLS],
    /// The next stone round the chain (a ring).
    next: [u16; CELLS],
    /// Per chain head: stones, pseudo-liberties, their sum and sum of squares.
    stones: [u16; CELLS],
    pl: [u16; CELLS],
    ps: [u32; CELLS],
    pss: [u64; CELLS],
    /// The empty points, in no order, and where each is in that list.
    empty: [u16; CELLS],
    epos: [u16; CELLS],
    empties: usize,
    /// The point the ko rule forbids for the player to move, if any.
    pub ko: Option<u16>,
    pub to_play: Color,
    /// Stones each colour has taken (Black's, White's).
    pub prisoners: [u32; 2],
    /// Passes in a row.
    pub passes: u8,
    /// The last move's point (None after a pass or at the start).
    pub last: Option<u16>,
    pub rules: Rules,
}

impl std::fmt::Debug for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "Board {}x{} to play {:?}",
            self.size, self.size, self.to_play
        )?;
        for y in (0..self.size).rev() {
            for x in 0..self.size {
                let c = match self.cell[self.at(x, y) as usize] {
                    BLACK => 'X',
                    WHITE => 'O',
                    _ => '.',
                };
                write!(f, "{c}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Board {
    /// An empty board of `size` lines (held to 2..=19), Black to play.
    pub fn new(size: usize, rules: Rules) -> Board {
        let size = size.clamp(2, MAX);
        let w = size + 2;
        let mut b = Board {
            size,
            w,
            cell: [EDGE; CELLS],
            head: [0; CELLS],
            next: [0; CELLS],
            stones: [0; CELLS],
            pl: [0; CELLS],
            ps: [0; CELLS],
            pss: [0; CELLS],
            empty: [0; CELLS],
            epos: [0; CELLS],
            empties: 0,
            ko: None,
            to_play: Color::Black,
            prisoners: [0; 2],
            passes: 0,
            last: None,
            rules,
        };
        for y in 0..size {
            for x in 0..size {
                let p = b.at(x, y);
                b.cell[p as usize] = EMPTY;
                b.push_empty(p);
            }
        }
        b
    }

    pub fn size(&self) -> usize {
        self.size
    }

    /// The row's width with its border.
    pub fn width(&self) -> usize {
        self.w
    }

    /// The point at column `x` (from the left, from 0) and row `y` (from Black's edge, from 0).
    pub fn at(&self, x: usize, y: usize) -> u16 {
        ((y + 1) * self.w + x + 1) as u16
    }

    /// A point's column and row.
    pub fn xy(&self, p: u16) -> (usize, usize) {
        let p = p as usize;
        (p % self.w - 1, p / self.w - 1)
    }

    /// Whether `p` is a point on the board (not the border, not past it).
    pub fn on(&self, p: u16) -> bool {
        (p as usize) < CELLS && self.cell[p as usize] != EDGE
    }

    pub fn get(&self, p: u16) -> u8 {
        self.cell.get(p as usize).copied().unwrap_or(EDGE)
    }

    /// The four neighbours.
    #[inline]
    pub fn around(&self, p: u16) -> [u16; 4] {
        let w = self.w as u16;
        [p - 1, p + 1, p - w, p + w]
    }

    /// Every point on the board, row by row.
    pub fn points(&self) -> impl Iterator<Item = u16> + '_ {
        (0..self.size).flat_map(move |y| (0..self.size).map(move |x| self.at(x, y)))
    }

    pub fn empties(&self) -> &[u16] {
        &self.empty[..self.empties]
    }

    /// The chain a stone is in, named by its head.
    pub fn chain(&self, p: u16) -> u16 {
        self.head[p as usize]
    }

    /// The stones of the chain through `p`.
    pub fn chain_stones(&self, p: u16) -> ChainIter<'_> {
        ChainIter {
            b: self,
            start: p,
            at: Some(p),
        }
    }

    pub fn chain_len(&self, p: u16) -> usize {
        self.stones[self.head[p as usize] as usize] as usize
    }

    /// The only liberty of the chain through `p`, if it is in atari.
    #[inline]
    pub fn atari_at(&self, p: u16) -> Option<u16> {
        let h = self.head[p as usize] as usize;
        let n = self.pl[h] as u64;
        if n == 0 {
            return None;
        }
        let s = self.ps[h] as u64;
        (n * self.pss[h] == s * s).then_some((s / n) as u16)
    }

    /// Whether the chain through `p` has no liberty at all.
    pub fn dead_now(&self, p: u16) -> bool {
        self.pl[self.head[p as usize] as usize] == 0
    }

    /// The chain's distinct liberties, up to `most` of them (into `out`).
    pub fn liberties(&self, p: u16, most: usize, out: &mut Vec<u16>) {
        out.clear();
        for s in self.chain_stones(p) {
            for q in self.around(s) {
                if self.cell[q as usize] == EMPTY && !out.contains(&q) {
                    out.push(q);
                    if out.len() >= most {
                        return;
                    }
                }
            }
        }
    }

    /// Whether `color` may play at `p` now.
    pub fn legal(&self, p: u16, color: Color) -> Result<(), Illegal> {
        if !self.on(p) || self.cell[p as usize] != EMPTY {
            return Err(Illegal::Occupied);
        }
        if self.rules.ko && self.ko == Some(p) && color == self.to_play {
            return Err(Illegal::Ko);
        }
        if !self.rules.no_suicide || !self.suicide(p, color) {
            Ok(())
        } else {
            Err(Illegal::Suicide)
        }
    }

    /// Whether a stone of `color` at the empty point `p` would leave its chain without a liberty.
    pub fn suicide(&self, p: u16, color: Color) -> bool {
        let me = color.cell();
        for q in self.around(p) {
            let c = self.cell[q as usize];
            if c == EMPTY {
                return false;
            }
            if c == EDGE {
                continue;
            }
            let atari = self.atari_at(q);
            if c == me {
                // a friend with a liberty other than this point keeps us alive
                if atari != Some(p) {
                    return false;
                }
            } else if atari == Some(p) {
                // this stone takes the enemy chain, and its point becomes our liberty
                return false;
            }
        }
        true
    }

    /// Plays `color` at `p` (legal or not: `legal` is the caller's), telling `took` each stone captured.
    /// Returns how many were taken (by `color`, or of its own chain if this was a suicide allowed).
    pub fn play_with(&mut self, p: u16, color: Color, took: &mut impl FnMut(u16)) -> u32 {
        let me = color.cell();
        let them = color.other().cell();
        let pu = p as usize;
        self.cell[pu] = me;
        self.remove_empty(p);
        self.head[pu] = p;
        self.next[pu] = p;
        self.stones[pu] = 1;
        self.pl[pu] = 0;
        self.ps[pu] = 0;
        self.pss[pu] = 0;
        for q in self.around(p) {
            match self.cell[q as usize] {
                EMPTY => self.add_lib(p, q),
                EDGE => {}
                _ => {
                    let h = self.head[q as usize];
                    self.sub_lib(h, p);
                }
            }
        }
        for q in self.around(p) {
            if self.cell[q as usize] == me && self.head[q as usize] != self.head[pu] {
                self.merge(self.head[pu], self.head[q as usize]);
            }
        }
        let mut taken = 0;
        let mut single = None;
        for q in self.around(p) {
            if self.cell[q as usize] == them && self.pl[self.head[q as usize] as usize] == 0 {
                let n = self.remove_chain(q, took);
                if n == 1 {
                    single = Some(q);
                }
                taken += n;
            }
        }
        let i = color.index();
        self.prisoners[i] += taken;
        self.ko = None;
        let h = self.head[pu];
        if taken == 1 && self.stones[h as usize] == 1 && self.atari_at(p).is_some() {
            self.ko = single;
        }
        let mut suicided = 0;
        if self.pl[h as usize] == 0 {
            // allowed only with the suicide rule off: the chain goes to the other side's prisoners
            suicided = self.remove_chain(p, took);
            self.prisoners[color.other().index()] += suicided;
        }
        self.to_play = color.other();
        self.passes = 0;
        self.last = Some(p);
        taken + suicided
    }

    /// Plays at `p` for the side to move, if legal.
    pub fn play(&mut self, p: u16) -> Result<u32, Illegal> {
        let c = self.to_play;
        self.legal(p, c)?;
        Ok(self.play_with(p, c, &mut |_| {}))
    }

    pub fn pass(&mut self) {
        self.to_play = self.to_play.other();
        self.ko = None;
        self.passes = self.passes.saturating_add(1);
        self.last = None;
    }

    fn add_lib(&mut self, h: u16, q: u16) {
        let h = h as usize;
        self.pl[h] += 1;
        self.ps[h] += q as u32;
        self.pss[h] += (q as u64) * (q as u64);
    }

    fn sub_lib(&mut self, h: u16, q: u16) {
        let h = h as usize;
        self.pl[h] = self.pl[h].saturating_sub(1);
        self.ps[h] = self.ps[h].saturating_sub(q as u32);
        self.pss[h] = self.pss[h].saturating_sub((q as u64) * (q as u64));
    }

    /// Joins chain `b` into chain `a` (the smaller is relabelled).
    fn merge(&mut self, a: u16, b: u16) {
        let (big, small) = if self.stones[a as usize] >= self.stones[b as usize] {
            (a, b)
        } else {
            (b, a)
        };
        let (bu, su) = (big as usize, small as usize);
        self.stones[bu] += self.stones[su];
        self.pl[bu] += self.pl[su];
        self.ps[bu] += self.ps[su];
        self.pss[bu] += self.pss[su];
        let mut s = small;
        loop {
            self.head[s as usize] = big;
            s = self.next[s as usize];
            if s == small {
                break;
            }
        }
        // splice the two rings
        self.next.swap(bu, su);
    }

    fn remove_chain(&mut self, p: u16, took: &mut impl FnMut(u16)) -> u32 {
        let mut n = 0;
        let mut s = p;
        loop {
            self.cell[s as usize] = EMPTY;
            self.push_empty(s);
            n += 1;
            s = self.next[s as usize];
            if s == p {
                break;
            }
        }
        // the freed points are liberties of every chain beside them
        let mut s = p;
        loop {
            took(s);
            for q in self.around(s) {
                let c = self.cell[q as usize];
                if c == BLACK || c == WHITE {
                    let h = self.head[q as usize];
                    self.add_lib(h, s);
                }
            }
            s = self.next[s as usize];
            if s == p {
                break;
            }
        }
        n
    }

    fn push_empty(&mut self, p: u16) {
        self.epos[p as usize] = self.empties as u16;
        self.empty[self.empties] = p;
        self.empties += 1;
    }

    fn remove_empty(&mut self, p: u16) {
        let i = self.epos[p as usize] as usize;
        self.empties -= 1;
        let last = self.empty[self.empties];
        self.empty[i] = last;
        self.epos[last as usize] = i as u16;
    }

    /// Whether `p` is an eye of `color`'s: empty, every neighbour its stone or the edge, and no more
    /// than one diagonal (none on the edge) the other side's: a point a playout must never fill.
    pub fn is_eye(&self, p: u16, color: Color) -> bool {
        let me = color.cell();
        if self.cell[p as usize] != EMPTY {
            return false;
        }
        for q in self.around(p) {
            let c = self.cell[q as usize];
            if c != me && c != EDGE {
                return false;
            }
        }
        let w = self.w as u16;
        let mut bad = 0;
        let mut edge = false;
        for d in [p - w - 1, p - w + 1, p + w - 1, p + w + 1] {
            match self.cell[d as usize] {
                EDGE => edge = true,
                c if c == me || c == EMPTY => {}
                _ => bad += 1,
            }
        }
        if edge {
            bad == 0
        } else {
            bad <= 1
        }
    }
}

pub struct ChainIter<'a> {
    b: &'a Board,
    start: u16,
    at: Option<u16>,
}

impl Iterator for ChainIter<'_> {
    type Item = u16;
    fn next(&mut self) -> Option<u16> {
        let s = self.at?;
        let c = self.b.cell[s as usize];
        if c != BLACK && c != WHITE {
            self.at = None;
            return None;
        }
        let n = self.b.next[s as usize];
        self.at = (n != self.start).then_some(n);
        Some(s)
    }
}
