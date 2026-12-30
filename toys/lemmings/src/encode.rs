//! The page editor's work, done the long way: a picture wanted at mosaic resolution (80 blocks across, three
//! a row) written as the bytes of teletext rows, under the medium's rules. A cell holds one foreground and
//! one background colour; a colour change is a control code that costs its cell (shown as a space, or as the
//! row's last mosaic once Hold Mosaics is on); a new background takes the foreground's colour; separated
//! mosaics leave a border of background round every block. Each row is the cheapest sequence of codes for
//! its picture (a shortest path through the decoder's states, column by column), so the clashes, fringes and
//! held blocks a 1980s page editor fought with appear where the picture asks more than a row can give.

use crate::teletext::{
    mosaic_code, BLACK, BLACK_BG, COLS, CONTIGUOUS, HOLD, MOSAIC, NEW_BG, SEPARATED,
};

/// Blocks across the page.
pub const W: usize = COLS * 2;

/// A wanted block: colour (bits 0–2), grainy (bit 3: wants separated mosaics), weight (bits 4–7).
pub fn want(colour: u8, grain: bool, weight: u8) -> u8 {
    (colour & 7) | ((grain as u8) << 3) | (weight.min(15) << 4)
}

/// How unlike two colours look (red, green, blue weighted as the eye weighs them), 0..~1.
fn dist(a: u8, b: u8) -> f32 {
    if a == b {
        return 0.0;
    }
    let ch = |c: u8, bit: u8| ((c >> bit) & 1) as f32;
    let dr = ch(a, 0) - ch(b, 0);
    let dg = ch(a, 1) - ch(b, 1);
    let db = ch(a, 2) - ch(b, 2);
    (0.30 * dr * dr + 0.59 * dg * dg + 0.11 * db * db).sqrt() + 0.15
}

/// What each of a cell's six blocks costs lit in each foreground (contiguous and separated) and unlit in
/// each background: a separated block lit shows its colour with a border of background, which suits the
/// grainy blocks and costs the others; a grainy block shown solid costs a little.
struct CellCosts {
    on: [[[f32; 6]; 8]; 2],
    off: [[f32; 6]; 8],
}

impl CellCosts {
    fn new(b: &[u8; 6], dist: &[[f32; 8]; 8]) -> CellCosts {
        let mut c = CellCosts {
            on: [[[0.0; 6]; 8]; 2],
            off: [[0.0; 6]; 8],
        };
        for (i, &w) in b.iter().enumerate() {
            let colour = (w & 7) as usize;
            let grain = w & 8 != 0;
            let weight = (w >> 4) as f32 + 1.0;
            for k in 0..8 {
                let d = dist[colour][k];
                c.off[k][i] = d * weight;
                c.on[0][k][i] = (d + if grain { 1.0 } else { 0.0 }) * weight;
                c.on[1][k][i] = (d + if grain { 0.0 } else { 0.5 }) * weight;
            }
        }
        c
    }

    /// The cost of showing glyph `held` (blocks in bits 0–5, separated in bit 6) in (fg, bg).
    fn show(&self, held: u8, fg: u8, bg: u8) -> f32 {
        let on = &self.on[(held >> 6 & 1) as usize][fg as usize];
        let off = &self.off[bg as usize];
        let mut s = 0.0;
        for i in 0..6 {
            s += if held >> i & 1 == 1 { on[i] } else { off[i] };
        }
        s
    }

    /// The best blocks to light for (fg, bg, sep), and their cost.
    fn best(&self, fg: u8, bg: u8, sep: bool) -> (u8, f32) {
        let on = &self.on[sep as usize][fg as usize];
        let off = &self.off[bg as usize];
        let mut mask = 0u8;
        let mut s = 0.0;
        for i in 0..6 {
            if on[i] < off[i] {
                mask |= 1 << i;
                s += on[i];
            } else {
                s += off[i];
            }
        }
        (mask, s)
    }
}

/// A decoder state the path passes through: foreground, background, Hold, separated.
#[derive(Clone, Copy, PartialEq)]
struct State {
    fg: u8,
    bg: u8,
    hold: bool,
    sep: bool,
}

impl State {
    fn index(&self) -> usize {
        (self.fg as usize) * 32
            + (self.bg as usize) * 4
            + (self.hold as usize) * 2
            + self.sep as usize
    }
}

const STATES: usize = 256;

/// Reusable scratch for the row search.
pub struct Encoder {
    cost: Vec<f32>,
    next: Vec<f32>,
    held: Vec<u8>,
    held_next: Vec<u8>,
    /// for each column and state: the state it came from and the byte written
    back: Vec<(u16, u8)>,
    dist: [[f32; 8]; 8],
}

impl Default for Encoder {
    fn default() -> Self {
        Encoder {
            cost: vec![f32::INFINITY; STATES],
            next: vec![f32::INFINITY; STATES],
            held: vec![0; STATES],
            held_next: vec![0; STATES],
            back: vec![(0, 0x20); STATES * COLS],
            dist: std::array::from_fn(|a| std::array::from_fn(|b| dist(a as u8, b as u8))),
        }
    }
}

/// The six wanted blocks of cell `c` in a row of wanted blocks (3 × W).
fn blocks(row: &[u8], c: usize) -> [u8; 6] {
    let x = 2 * c;
    [
        row[x],
        row[x + 1],
        row[W + x],
        row[W + x + 1],
        row[2 * W + x],
        row[2 * W + x + 1],
    ]
}

impl Encoder {
    fn relax(&mut self, c: usize, from: usize, to: State, cost: f32, byte: u8, held: u8) {
        let i = to.index();
        if cost < self.next[i] {
            self.next[i] = cost;
            self.held_next[i] = held;
            self.back[c * STATES + i] = (from as u16, byte);
        }
    }

    /// Every way on from state `s` (cost so far `base`) through cell `c` of the wanted blocks `b`.
    fn step(&mut self, c: usize, s: State, base: f32, b: &CellCosts, palette: &[u8]) {
        let from = s.index();
        let held = self.held[from];
        let shown = if s.hold { held } else { 0 };
        // a mosaic character
        let (mask, mc) = b.best(s.fg, s.bg, s.sep);
        let g = mask | ((s.sep as u8) << 6);
        self.relax(c, from, s, base + mc, mosaic_code(mask), g);
        // a colour code (set-after: its own cell keeps the old colour)
        let cc = base + b.show(shown, s.fg, s.bg);
        for &k in palette {
            if k != s.fg && k != BLACK {
                self.relax(c, from, State { fg: k, ..s }, cc, MOSAIC + k, held);
            }
        }
        // a new background (set-at) or black again
        if s.bg != s.fg {
            let to = State { bg: s.fg, ..s };
            self.relax(c, from, to, base + b.show(shown, s.fg, s.fg), NEW_BG, held);
        }
        if s.bg != BLACK {
            let to = State { bg: BLACK, ..s };
            self.relax(
                c,
                from,
                to,
                base + b.show(shown, s.fg, BLACK),
                BLACK_BG,
                held,
            );
        }
        // Hold Mosaics (set-at: this cell already shows the held mosaic)
        if !s.hold {
            let to = State { hold: true, ..s };
            self.relax(c, from, to, base + b.show(held, s.fg, s.bg), HOLD, held);
        }
        // separated or contiguous (set-at; a held mosaic keeps its own form)
        let to = State { sep: !s.sep, ..s };
        let code = if s.sep { CONTIGUOUS } else { SEPARATED };
        self.relax(c, from, to, cc, code, held);
    }

    /// Writes the bytes for one row of wanted blocks (3 × W, top to bottom).
    pub fn row(&mut self, wanted: &[u8], out: &mut [u8; COLS]) {
        let mut palette = [0u8; 8];
        let mut n = 0;
        for &w in wanted.iter().take(3 * W) {
            let c = w & 7;
            if c != BLACK && !palette[..n].contains(&c) {
                palette[n] = c;
                n += 1;
            }
        }
        if n == 0 {
            palette[0] = 7;
            n = 1;
        }
        let palette = &palette[..n];
        self.cost.iter_mut().for_each(|c| *c = f32::INFINITY);
        // column 0: the row starts alphanumeric, so the first code is a mosaic colour; its cell a space
        let b0 = CellCosts::new(&blocks(wanted, 0), &self.dist);
        let first = b0.show(0, BLACK, BLACK);
        for &k in palette {
            let s = State {
                fg: k,
                bg: BLACK,
                hold: false,
                sep: false,
            };
            self.cost[s.index()] = first;
            self.held[s.index()] = 0;
            self.back[s.index()] = (s.index() as u16, MOSAIC + k);
        }
        for c in 1..COLS {
            let b = CellCosts::new(&blocks(wanted, c), &self.dist);
            self.next.iter_mut().for_each(|x| *x = f32::INFINITY);
            for i in 0..STATES {
                let base = self.cost[i];
                if base.is_finite() {
                    let s = State {
                        fg: (i / 32) as u8,
                        bg: ((i / 4) % 8) as u8,
                        hold: (i / 2) % 2 == 1,
                        sep: i % 2 == 1,
                    };
                    self.step(c, s, base, &b, palette);
                }
            }
            std::mem::swap(&mut self.cost, &mut self.next);
            std::mem::swap(&mut self.held, &mut self.held_next);
        }
        let mut at = (0..STATES)
            .min_by(|&a, &b| self.cost[a].total_cmp(&self.cost[b]))
            .unwrap_or(0);
        for c in (0..COLS).rev() {
            let (from, byte) = self.back[c * STATES + at];
            out[c] = byte;
            at = from as usize;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teletext::{decode_row, Cell, BLUE, WHITE, YELLOW};

    fn row_of(f: impl Fn(usize, usize) -> u8) -> Vec<u8> {
        (0..3 * W).map(|i| f(i % W, i / W)).collect()
    }

    #[test]
    fn a_plain_sky_is_one_new_background() {
        let wanted = row_of(|_, _| want(BLUE, false, 1));
        let mut bytes = [0; COLS];
        Encoder::default().row(&wanted, &mut bytes);
        let mut cells = [Cell::default(); COLS];
        decode_row(&bytes, &mut cells);
        assert!(cells[2..]
            .iter()
            .all(|c| c.bg == BLUE || c.glyph == 128 + 63));
    }

    #[test]
    fn grain_is_drawn_separated() {
        let wanted = row_of(|x, _| {
            if x % 9 == 4 {
                want(0, false, 3)
            } else {
                want(WHITE, true, 1)
            }
        });
        let mut bytes = [0; COLS];
        Encoder::default().row(&wanted, &mut bytes);
        let mut cells = [Cell::default(); COLS];
        decode_row(&bytes, &mut cells);
        let sep = cells.iter().filter(|c| c.glyph >= 192).count();
        assert!(sep > 30, "{bytes:?}");
    }

    #[test]
    fn a_yellow_dot_in_white_snow_costs_cells() {
        let wanted = row_of(|x, _| {
            if x == 41 {
                want(YELLOW, false, 15)
            } else {
                want(WHITE, false, 1)
            }
        });
        let mut bytes = [0; COLS];
        Encoder::default().row(&wanted, &mut bytes);
        let mut cells = [Cell::default(); COLS];
        decode_row(&bytes, &mut cells);
        assert_eq!(cells[20].fg, YELLOW);
    }
}
