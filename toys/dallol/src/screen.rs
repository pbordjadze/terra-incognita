//! The Spectrum's display file, as its memory held it at 0x4000, but taller: the machine's screen was
//! 256×192, three blocks of 64 lines, and this one carries on for eight blocks (256×512) so the picture
//! fills a phone's tall glass (an invention, said in SOURCES.md). The bitmap is one bit a pixel in the
//! ULA's interleaved order (a block of 64 lines at a time, each character row's top lines first), then
//! the attribute bytes, one for each 8×8 cell: FLASH, BRIGHT, PAPER, INK. A cell has one ink and one
//! paper; whatever a program draws into it in a third colour takes one of those two.
//!
//! The toy draws into these bytes the way a program on the machine would, and `ula.rs` reads them out to
//! the glass as the ULA did.

pub const W: usize = 256;
pub const H: usize = 512;
/// The bitmap's bytes, and the whole file's (the attributes after it).
pub const BITMAP: usize = W * H / 8;
pub const SIZE: usize = BITMAP + W * H / 64;

pub struct Screen {
    pub bytes: Vec<u8>,
}

/// The bitmap byte holding pixel row `y`, byte column `cx` (0..32): the ULA's address, less 0x4000.
#[inline]
pub fn address(cx: usize, y: usize) -> usize {
    ((y >> 6) << 11) | ((y & 0x07) << 8) | ((y & 0x38) << 2) | (cx & 31)
}

/// An attribute byte.
#[inline]
pub fn attr(ink: u8, paper: u8, bright: bool, flash: bool) -> u8 {
    (ink & 7) | ((paper & 7) << 3) | ((bright as u8) << 6) | ((flash as u8) << 7)
}

impl Default for Screen {
    fn default() -> Self {
        Screen::new()
    }
}

impl Screen {
    pub fn new() -> Screen {
        Screen {
            bytes: vec![0; SIZE],
        }
    }

    /// CLS: every pixel paper, every cell `a`.
    pub fn cls(&mut self, a: u8) {
        self.bytes[..BITMAP].fill(0);
        self.bytes[BITMAP..].fill(a);
    }

    #[inline]
    pub fn attr_at(&self, cx: usize, cy: usize) -> u8 {
        self.bytes[BITMAP + cy * 32 + cx]
    }

    #[inline]
    pub fn set_attr(&mut self, cx: usize, cy: usize, a: u8) {
        self.bytes[BITMAP + cy * 32 + cx] = a;
    }

    /// A cell's eight bitmap bytes, written at once.
    pub fn set_cell(&mut self, cx: usize, cy: usize, rows: &[u8; 8]) {
        for (k, r) in rows.iter().enumerate() {
            self.bytes[address(cx, cy * 8 + k)] = *r;
        }
    }

    pub fn cell(&self, cx: usize, cy: usize) -> [u8; 8] {
        std::array::from_fn(|k| self.bytes[address(cx, cy * 8 + k)])
    }

    #[inline]
    pub fn pixel(&self, x: usize, y: usize) -> bool {
        self.bytes[address(x >> 3, y)] & (0x80 >> (x & 7)) != 0
    }

    /// PLOT INK `ink`: the pixel set, and its cell's ink becomes `ink` (the clash: every other inked
    /// pixel in the cell turns that colour too). `bright` None leaves the cell's brightness.
    pub fn plot(&mut self, x: i32, y: i32, ink: u8) {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        self.bytes[address(x >> 3, y)] |= 0x80 >> (x & 7);
        let (cx, cy) = (x >> 3, y >> 3);
        let a = self.attr_at(cx, cy);
        self.set_attr(cx, cy, (a & !7) | (ink & 7));
    }

    /// The pixel cleared to paper (an OVER or erase), its cell's colours left.
    pub fn unplot(&mut self, x: i32, y: i32) {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        self.bytes[address(x >> 3, y)] &= !(0x80 >> (x & 7));
    }

    /// A cell painted from 64 wanted colours (row by row; codes ink + 8 when bright): the two most
    /// asked for become paper and ink, and a pixel is inked when it wanted anything but the paper,
    /// so a third colour comes out in the ink's (the attribute clash). BRIGHT is the paper's, unless
    /// the paper is black.
    pub fn paint_cell(&mut self, cx: usize, cy: usize, wanted: &[u8; 64], flash: bool) {
        let mut count = [0u8; 16];
        for &w in wanted {
            count[(w & 15) as usize] += 1;
        }
        let mut paper = 0usize;
        for c in 1..16 {
            if count[c] > count[paper] {
                paper = c;
            }
        }
        let mut ink = paper;
        let mut best = 0u8;
        for c in 0..16 {
            if c != paper && count[c] > best {
                best = count[c];
                ink = c;
            }
        }
        let mut rows = [0u8; 8];
        for (k, &w) in wanted.iter().enumerate() {
            if (w & 15) as usize != paper {
                rows[k / 8] |= 0x80 >> (k % 8);
            }
        }
        let bright = if paper & 7 != 0 {
            paper & 8 != 0
        } else {
            ink & 8 != 0
        };
        self.set_cell(cx, cy, &rows);
        self.set_attr(cx, cy, attr(ink as u8, paper as u8, bright, flash));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_the_ulas() {
        // the first byte of the second pixel line is 256 bytes on; the second character row's first
        // line 32 on; the middle third 2048 on
        assert_eq!(address(0, 1), 256);
        assert_eq!(address(0, 8), 32);
        assert_eq!(address(0, 64), 2048);
        assert_eq!(address(31, 191), 6143);
        assert_eq!(address(31, H - 1), BITMAP - 1);
    }

    #[test]
    fn a_third_colour_takes_the_ink() {
        let mut s = Screen::new();
        let mut w = [1u8; 64];
        w[..20].fill(6 | 8);
        w[60..].fill(2);
        s.paint_cell(0, 0, &w, false);
        let a = s.attr_at(0, 0);
        assert_eq!((a >> 3) & 7, 1, "paper is the most asked for");
        assert_eq!(a & 7, 6, "ink the next");
        assert!(
            s.pixel(0, 0) && s.pixel(4, 7) && !s.pixel(0, 7),
            "yellow and red inked, blue paper"
        );
    }
}
