//! The page memory and the decoder: what a teletext set did with the 40 bytes of each row it received
//! (ETSI EN 300 706, 12.2, "Spacing attributes"; the 1976 broadcast specification, 3.1). Each byte is a
//! character or one of 32 control codes; a control code occupies its cell, shown as a space (or, under Hold
//! Mosaics, as the row's last mosaic); some take effect in their own cell ("Set-At"), others from the next
//! ("Set-After"); every row starts again white, alphanumeric, on black. The decoded cells go to the GPU, where
//! `page.wgsl` draws them as the SAA5050 drew them (its ROM, its character rounding, its 2×3 mosaics).

/// Columns in a row (the standard's 40).
pub const COLS: usize = 40;
/// The most rows the page memory holds (a page is 24; an upright phone shows more, `lib.rs`).
pub const MAX_ROWS: usize = 96;

/// Control codes used here (EN 300 706, table 26).
pub const ALPHA: u8 = 0x00; // + colour: alpha colour (set-after)
pub const FLASH: u8 = 0x08; // set-after
pub const STEADY: u8 = 0x09; // set-at
pub const NORMAL_SIZE: u8 = 0x0C; // set-at
pub const DOUBLE_HEIGHT: u8 = 0x0D; // set-after
pub const MOSAIC: u8 = 0x10; // + colour: mosaic colour (set-after)
pub const CONTIGUOUS: u8 = 0x19; // set-at
pub const SEPARATED: u8 = 0x1A; // set-at
pub const BLACK_BG: u8 = 0x1C; // set-at
pub const NEW_BG: u8 = 0x1D; // set-at
pub const HOLD: u8 = 0x1E; // set-at
pub const RELEASE: u8 = 0x1F; // set-after

/// The eight colours by their codes: black, red, green, yellow, blue, magenta, cyan, white.
pub const BLACK: u8 = 0;
pub const RED: u8 = 1;
pub const GREEN: u8 = 2;
pub const YELLOW: u8 = 3;
pub const BLUE: u8 = 4;
pub const MAGENTA: u8 = 5;
pub const CYAN: u8 = 6;
pub const WHITE: u8 = 7;

/// A mosaic character's code from its six blocks (bit 0 top left, 1 top right, 2 middle left, 3 middle
/// right, 4 bottom left, 5 bottom right): the G1 set's bits 1, 2, 3, 4, 5 and 7, with bit 6 set.
pub fn mosaic_code(mask: u8) -> u8 {
    0x20 | (mask & 0x1F) | ((mask & 0x20) << 1)
}

/// What one cell shows: `glyph` an alphanumeric (0..96, the character less 0x20), or 128 + a contiguous
/// mosaic's blocks, or 192 + a separated one's.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Cell {
    pub glyph: u8,
    pub fg: u8,
    pub bg: u8,
    pub flash: bool,
    /// 0 normal, 1 the upper half of a double-height character, 2 the lower half
    pub half: u8,
}

impl Cell {
    /// The cell as the field's four numbers (all small integers, exact as half floats).
    pub fn texel(&self) -> [f32; 4] {
        let flags = self.flash as u8 + 2 * self.half;
        [
            self.glyph as f32,
            (self.fg * 8 + self.bg) as f32,
            flags as f32,
            0.0,
        ]
    }
}

/// The page memory: rows of 40 bytes, as the decoder's RAM held them.
pub struct Page {
    pub bytes: Vec<[u8; COLS]>,
}

impl Page {
    pub fn new(rows: usize) -> Page {
        Page {
            bytes: vec![[0x20; COLS]; rows.clamp(1, MAX_ROWS)],
        }
    }

    pub fn rows(&self) -> usize {
        self.bytes.len()
    }

    /// Writes text into row `r` from column `c` (characters outside the 7-bit set become spaces).
    pub fn text(&mut self, r: usize, c: usize, s: &str) {
        if let Some(row) = self.bytes.get_mut(r) {
            for (i, ch) in s.chars().enumerate() {
                if c + i < COLS {
                    row[c + i] = to_byte(ch);
                }
            }
        }
    }

    /// Sets one byte.
    pub fn put(&mut self, r: usize, c: usize, b: u8) {
        if let Some(row) = self.bytes.get_mut(r) {
            if c < COLS {
                row[c] = b & 0x7F;
            }
        }
    }
}

/// A character as the English set's byte: £ at 0x23, # at 0x5F, the rest ASCII.
pub fn to_byte(ch: char) -> u8 {
    match ch {
        '£' => 0x23,
        '#' => 0x5F,
        '½' => 0x5C,
        '¼' => 0x7B,
        '¾' => 0x7D,
        '÷' => 0x7E,
        '←' => 0x5B,
        '→' => 0x5D,
        '↑' => 0x5E,
        c if (' '..='~').contains(&c) => c as u8,
        _ => 0x20,
    }
}

#[derive(Clone, Copy)]
struct Row {
    fg: u8,
    bg: u8,
    graphics: bool,
    separated: bool,
    hold: bool,
    held: u8,
    flash: bool,
    double: bool,
}

impl Row {
    fn start() -> Row {
        Row {
            fg: WHITE,
            bg: BLACK,
            graphics: false,
            separated: false,
            hold: false,
            held: 0,
            flash: false,
            double: false,
        }
    }

    /// What a control code's cell shows: the held mosaic in mosaics mode under Hold, else a space.
    fn control_glyph(&self) -> u8 {
        if self.graphics && self.hold {
            self.held
        } else {
            0
        }
    }

    fn set_at(&mut self, b: u8) {
        match b {
            STEADY => self.flash = false,
            NORMAL_SIZE => {
                if self.double {
                    self.held = 0;
                }
                self.double = false;
            }
            CONTIGUOUS => self.separated = false,
            SEPARATED => self.separated = true,
            BLACK_BG => self.bg = BLACK,
            NEW_BG => self.bg = self.fg,
            HOLD => self.hold = true,
            _ => {}
        }
    }

    fn set_after(&mut self, b: u8) {
        match b {
            0x00..=0x07 => {
                if self.graphics {
                    self.held = 0;
                }
                self.graphics = false;
                self.fg = b;
            }
            FLASH => self.flash = true,
            DOUBLE_HEIGHT => {
                if !self.double {
                    self.held = 0;
                }
                self.double = true;
            }
            0x10..=0x17 => {
                if !self.graphics {
                    self.held = 0;
                }
                self.graphics = true;
                self.fg = b - 0x10;
            }
            RELEASE => self.hold = false,
            _ => {}
        }
    }
}

/// Decodes one row of bytes into cells; `double` says which of its cells began double height (the row
/// below then shows their lower halves and its own bytes are ignored, as the standard says).
pub fn decode_row(bytes: &[u8; COLS], out: &mut [Cell; COLS]) -> bool {
    let mut s = Row::start();
    let mut any_double = false;
    for (c, &b) in bytes.iter().enumerate() {
        let b = b & 0x7F;
        let glyph;
        if b < 0x20 {
            s.set_at(b);
            glyph = s.control_glyph();
            out[c] = Cell {
                glyph,
                fg: s.fg,
                bg: s.bg,
                flash: s.flash,
                half: s.double as u8,
            };
            s.set_after(b);
        } else {
            glyph = if s.graphics && b & 0x20 != 0 {
                let mask = (b & 0x1F) | ((b & 0x40) >> 1);
                let g = if s.separated { 192 } else { 128 } + mask;
                s.held = g;
                g
            } else {
                b - 0x20
            };
            out[c] = Cell {
                glyph,
                fg: s.fg,
                bg: s.bg,
                flash: s.flash,
                half: s.double as u8,
            };
        }
        any_double |= s.double;
    }
    any_double
}

/// The cells of the row below a double-height row: lower halves where the row above was double, else
/// spaces in the background colour above (EN 300 706, table 26, 0/D).
pub fn lower_row(above: &[Cell; COLS], out: &mut [Cell; COLS]) {
    for c in 0..COLS {
        let a = above[c];
        out[c] = if a.half == 1 {
            Cell { half: 2, ..a }
        } else {
            Cell {
                glyph: 0,
                fg: a.fg,
                bg: a.bg,
                flash: false,
                half: 0,
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_codes_set_after_and_hold() {
        let mut row = [0x20u8; COLS];
        row[0] = MOSAIC + WHITE;
        row[1] = 0x7F; // all six blocks
        row[2] = HOLD;
        row[3] = MOSAIC + RED;
        row[4] = 0x7F;
        let mut cells = [Cell::default(); COLS];
        decode_row(&row, &mut cells);
        assert_eq!(cells[0].glyph, 0); // alpha mode still: a space
        assert_eq!(cells[1].glyph, 128 + 63);
        assert_eq!(cells[2].glyph, 128 + 63); // the held mosaic
        assert_eq!(cells[3].fg, WHITE); // set-after: the code's cell keeps white
        assert_eq!(cells[3].glyph, 128 + 63);
        assert_eq!(cells[4].fg, RED);
    }

    #[test]
    fn new_background_is_set_at() {
        let mut row = [0x20u8; COLS];
        row[0] = MOSAIC + BLUE;
        row[1] = NEW_BG;
        let mut cells = [Cell::default(); COLS];
        decode_row(&row, &mut cells);
        assert_eq!(cells[0].bg, BLACK);
        assert_eq!(cells[1].bg, BLUE);
        assert_eq!(cells[2].bg, BLUE);
    }

    #[test]
    fn mosaic_codes_round_trip() {
        for m in 0..64u8 {
            let b = mosaic_code(m);
            assert!(b & 0x20 != 0);
            assert_eq!((b & 0x1F) | ((b & 0x40) >> 1), m);
        }
    }
}
