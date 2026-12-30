//! The block: what is cut for each print. Hale Woodruff cut his Atlanta prints in linoleum and printed them in
//! black: what the gouge clears prints as paper, what it leaves stands up, takes the ink and prints. Here the
//! board, its frame and the table's grain are cut by the press's own shader (`press.wgsl`, the same block
//! every print); the caps, the marks, the piles and the bottles are cut here, again for every print, into a
//! sheet the press reads: red where the gouge cleared, green where the surface stands to take ink, blue where
//! it is cut in fine parallel lines (a shadow, as a cutter hatches one).
//!
//! Every cut that a hand would make a little differently is seeded by what it belongs to (the cap's square,
//! the bottle's place), so a cap keeps its own nicks print after print and only what moves is cut anew.

use crate::layout::Layout;
use std::f32::consts::TAU;
use toy_kit::paint::Painter;

/// What the gouge did: cleared it (paper), left it (ink), or lined it (a hatched tone).
pub const CUT: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
pub const INK: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
pub const LINED: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// A cap's radius, squares.
pub const CAP: f64 = 0.39;

/// Which face a cap shows: Black's caps face up (the crown's top, inked), White's face down (the cork
/// liner, cleared to the paper with its rim left standing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Up,
    Down,
}

/// A small seeded hand: the same seed, the same nicks.
#[derive(Clone, Copy)]
pub struct Hand(u64);

impl Hand {
    pub fn new(seed: u64) -> Hand {
        Hand(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    /// -1 to 1.
    pub fn signed(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

/// The cutter: a painter and where the board lies on the sheet.
pub struct Cutter<'a> {
    pub p: &'a mut Painter,
    pub lay: Layout,
    /// Pixels a point.
    pub ppp: f64,
}

impl Cutter<'_> {
    /// A point in the board's frame (squares) on the sheet (pixels).
    pub fn px(&self, b: [f64; 2]) -> [f32; 2] {
        let s = self.lay.screen(b);
        [(s[0] * self.ppp) as f32, (s[1] * self.ppp) as f32]
    }
    /// Squares to pixels.
    pub fn len(&self, x: f64) -> f32 {
        (x * self.lay.sq * self.ppp) as f32
    }
    fn soft(&self) -> f32 {
        (0.7 * self.ppp) as f32
    }

    pub fn disc(&mut self, c: [f64; 2], r: f64, what: [f32; 4]) {
        let (c, r, s) = (self.px(c), self.len(r), self.soft());
        self.p.disc(c, r, s, what);
    }
    pub fn ring(&mut self, c: [f64; 2], r: f64, w: f64, what: [f32; 4]) {
        let (c, r, w, s) = (self.px(c), self.len(r), self.len(w), self.soft());
        self.p.ring(c, r, w, s, what);
    }
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f64, what: [f32; 4]) {
        let (a, b, w, s) = (self.px(a), self.px(b), self.len(w), self.soft());
        self.p.line(a, b, w, s, what);
    }

    /// A cap at `c` (board frame), its face, how high it is held (0 to 1), `seed` its own nicks; `stack`
    /// two for a king (a second cap on the first).
    pub fn cap(&mut self, c: [f64; 2], face: Face, lift: f64, seed: u64, stack: usize) {
        let lift = lift.clamp(0.0, 1.0);
        // the shadow it throws while held: a hatched crescent where it will land
        if lift > 0.02 {
            let off = 0.06 + 0.16 * lift;
            self.disc(
                [c[0] + off * 0.7, c[1] + off],
                CAP * (1.0 + 0.04 * lift),
                LINED,
            );
        }
        let up = 0.07 * lift;
        let grow = 1.0 + 0.12 * lift;
        let top = [c[0] - up, c[1] - up * 1.3];
        if stack >= 2 {
            // a king: two caps stacked, seen a little from the side, so the stack stands tall: the lower
            // cap's fluted side a deep band below the upper, the upper's own rim cut clear of it
            let r = CAP * grow;
            let rise = [-0.05, -0.38];
            let low = [top[0] - rise[0] * 0.5, top[1] - rise[1] * 0.5];
            let high = [top[0] + rise[0] * 0.5, top[1] + rise[1] * 0.5];
            self.line(low, high, r + 0.1, CUT);
            self.line(low, high, r, INK);
            if face == Face::Down {
                self.line(low, high, r * 0.86, CUT);
            }
            // the lower cap's flutes down its side: cut (or left standing on a white cap)
            let mut h = Hand::new(seed ^ 0x5151);
            let what = if face == Face::Up { CUT } else { INK };
            for k in 0..8 {
                let a = std::f64::consts::PI * (0.12 + 0.76 * k as f64 / 7.0);
                let (sn, co) = a.sin_cos();
                let p = [low[0] + co * r * 0.9, low[1] + sn * r * 0.9];
                let l = 0.5 + 0.06 * h.signed() as f64;
                self.line(p, [p[0] + rise[0] * l, p[1] + rise[1] * l], 0.013, what);
            }
            // the upper cap on it, cleared round only a little: its rim a clear white line over the lower
            self.one(high, face, grow, seed, 0.045);
            return;
        }
        self.one(top, face, grow, seed, 0.1);
    }

    /// One cap's face at `c`, cleared round by `clear` first.
    fn one(&mut self, c: [f64; 2], face: Face, grow: f64, seed: u64, clear: f64) {
        let mut h = Hand::new(seed);
        let r = CAP * grow;
        // the cutter clears round each cap first, so it stands clear of the hatching
        self.disc(c, r + clear + 0.01 * h.signed() as f64, CUT);
        // the crown's 21 flutes round the rim
        let flutes = 21;
        let turn = h.signed() as f64 * 0.3;
        match face {
            Face::Up => {
                self.disc(c, r, INK);
                // the rim's flutes: short cuts, each a slightly different length
                for k in 0..flutes {
                    let a = turn + k as f64 / flutes as f64 * TAU as f64;
                    let (s, co) = a.sin_cos();
                    let l = 0.05 + 0.02 * h.signed() as f64;
                    let o = r * 0.99;
                    self.line(
                        [c[0] + co * o, c[1] + s * o],
                        [c[0] + co * (o - l), c[1] + s * (o - l)],
                        0.01,
                        CUT,
                    );
                }
                // where the crimp turns over to the flat top: a cut ring, broken where the gouge slipped
                self.ring(c, r * 0.72, 0.022, CUT);
                for k in 0..3 {
                    let a = turn * 3.0 + k as f64 * 2.1 + h.signed() as f64 * 0.4;
                    let (s, co) = a.sin_cos();
                    self.disc([c[0] + co * r * 0.7, c[1] + s * r * 0.7], 0.03, INK);
                }
                // the maker's mark on the top: a five-pointed star cut in five strokes
                for k in 0..5 {
                    let a = turn + k as f64 * TAU as f64 / 5.0 - std::f64::consts::FRAC_PI_2;
                    let (s, co) = a.sin_cos();
                    let l = r * (0.3 + 0.04 * h.signed() as f64);
                    self.line(c, [c[0] + co * l, c[1] + s * l], 0.016, CUT);
                }
                // a gleam: one curved cut on the shoulder
                let g0 = -2.3 + h.signed() as f64 * 0.15;
                for k in 0..4 {
                    let a = g0 + k as f64 * 0.16;
                    let b = a + 0.16;
                    self.line(
                        [c[0] + a.cos() * r * 0.82, c[1] + a.sin() * r * 0.82],
                        [c[0] + b.cos() * r * 0.82, c[1] + b.sin() * r * 0.82],
                        0.02,
                        CUT,
                    );
                }
            }
            Face::Down => {
                // cleared to the paper inside a standing rim
                self.disc(c, r, INK);
                self.disc(c, r * 0.86, CUT);
                // the flutes left standing as short ticks inside the rim
                for k in 0..flutes {
                    let a = turn + (k as f64 + 0.5) / flutes as f64 * TAU as f64;
                    let (s, co) = a.sin_cos();
                    let l = 0.05 + 0.02 * h.signed() as f64;
                    let o = r * 0.86;
                    self.line(
                        [c[0] + co * o, c[1] + s * o],
                        [c[0] + co * (o - l), c[1] + s * (o - l)],
                        0.013,
                        INK,
                    );
                }
                // the cork liner's edge, and its grain left in specks
                self.ring(c, r * 0.58, 0.024, INK);
                for _ in 0..5 {
                    let a = h.signed() as f64 * std::f64::consts::PI;
                    let d = r * 0.4 * (0.2 + 0.8 * h.signed().abs() as f64);
                    self.disc(
                        [c[0] + a.cos() * d, c[1] + a.sin() * d],
                        0.012 + 0.008 * h.signed().abs() as f64,
                        INK,
                    );
                }
            }
        }
    }

    /// A mark on a square a lifted cap may go to: a ring cleared in the hatching.
    pub fn may_go(&mut self, s: usize, seed: u64) {
        let c = Layout::square_b(s);
        let mut h = Hand::new(seed);
        self.disc(c, 0.44, CUT);
        self.ring(c, 0.33 + 0.01 * h.signed() as f64, 0.055, INK);
        self.ring(c, 0.17, 0.03, INK);
        self.disc(c, 0.05, INK);
    }

    /// A cap that may be moved now: its square cleared of the hatching round it (cut before the caps).
    pub fn movable(&mut self, s: usize) {
        let c = Layout::square_b(s);
        self.disc(c, 0.5, CUT);
    }

    /// A cap a half-made jump has taken: two cuts across it.
    pub fn crossed(&mut self, s: usize) {
        let c = Layout::square_b(s);
        let d = CAP * 0.7;
        self.line([c[0] - d, c[1] - d], [c[0] + d, c[1] + d], 0.045, CUT);
        self.line([c[0] - d, c[1] + d], [c[0] + d, c[1] - d], 0.045, CUT);
    }

    /// A soda bottle standing at `c` (board frame), upright for a player whose "up" is `up` (+1 White's, -1
    /// Black's), `seed` its own cuts. On the inked table it is cut out white, as a cutter shows a thing in
    /// light against the dark: the glass cleared, its outline and the label's lines left standing.
    pub fn bottle(&mut self, c: [f64; 2], up: f64, seed: u64) {
        let mut h = Hand::new(seed);
        let tall = 1.5;
        let w = 0.24;
        let base = [c[0], c[1] + up * tall * 0.5];
        let shoulder = [c[0], c[1] - up * tall * 0.05];
        let neck = [c[0], c[1] - up * tall * 0.45];
        // cleared round it first, a little wider, then the glass itself cleared inside a standing outline
        self.line(base, shoulder, w + 0.07, CUT);
        self.line(shoulder, neck, w * 0.48 + 0.07, CUT);
        self.line(base, shoulder, w + 0.02, INK);
        self.line(shoulder, neck, w * 0.48 + 0.02, INK);
        self.line(base, shoulder, w - 0.02, CUT);
        self.line(shoulder, neck, w * 0.48 - 0.02, CUT);
        // the cap on it, inked, its crimp cut
        let top = [neck[0], neck[1] - up * 0.04];
        self.disc(top, w * 0.62, INK);
        self.line(
            [top[0] - w * 0.5, top[1]],
            [top[0] + w * 0.5, top[1]],
            0.008,
            CUT,
        );
        // the soda inside, up to the shoulder: cut in lines
        let fill = [
            c[0],
            c[1] - up * tall * (0.02 + 0.04 * h.signed().abs() as f64),
        ];
        self.line([base[0], base[1] - up * 0.06], fill, w - 0.05, LINED);
        // the glass's gleam: one long line left standing down the body
        let x = -0.09 + 0.015 * h.signed() as f64;
        self.line(
            [base[0] + x, base[1] - up * 0.14],
            [shoulder[0] + x, shoulder[1] + up * 0.05],
            0.016,
            CUT,
        );
        // the paper label: a band of ink with two lines cut in it
        let l0 = c[1] + up * tall * 0.15;
        self.line([c[0] - w * 0.7, l0], [c[0] + w * 0.7, l0], 0.08, INK);
        self.line(
            [c[0] - w * 0.55, l0 - up * 0.02],
            [c[0] + w * 0.55, l0 - up * 0.02],
            0.008,
            CUT,
        );
        self.line(
            [c[0] - w * 0.55, l0 + up * 0.025],
            [c[0] + w * 0.35, l0 + up * 0.025],
            0.008,
            CUT,
        );
    }

    /// A filled oval at `c`, half-lengths `a` across and `b` along (board frame), cut in rows.
    fn flat(&mut self, c: [f64; 2], a: f64, b: f64, what: [f32; 4]) {
        let rows = ((b / 0.05).ceil() as usize).clamp(2, 8);
        let r = b / rows as f64 * 1.2;
        for k in 0..rows {
            let y = -b + (k as f64 + 0.5) * 2.0 * b / rows as f64;
            let w = (a * (1.0 - (y / b).powi(2)).max(0.0).sqrt() - r).max(0.0);
            self.line([c[0] - w, c[1] + y], [c[0] + w, c[1] + y], r, what);
        }
    }

    /// The lamp hanging over a seat at `c` (board frame), seen as its player is, from across the table
    /// (`up` +1 White's, -1 Black's: higher things further toward that player's edge), `lit` 0 to 1. A cord
    /// up to the sheet's edge, a cone of a shade left standing in ink; lit, its mouth and bulb cleared to the
    /// paper and the light cut round it in short rays, as a cutter shows a lamp lit; out, the mouth inked.
    pub fn lamp(&mut self, c: [f64; 2], up: f64, lit: f64, seed: u64) {
        let mut h = Hand::new(seed);
        let lit = lit.clamp(0.0, 1.0);
        let at = |dv: f64| [c[0], c[1] + up * dv];
        let edge = 4.0 + self.lay.margin() + 0.3;
        // the cord, cleared out of the table's ink
        self.line(at(0.2), [c[0], up * edge], 0.035, CUT);
        let bulb = at(-0.2);
        if lit > 0.02 {
            // lit: its light cleared round the bulb, and short rays cut round that, longest toward the table
            self.disc(bulb, 0.3 + 0.26 * lit, CUT);
            let n = 11;
            for k in 0..n {
                let a = std::f64::consts::PI * (0.05 + 0.9 * k as f64 / (n - 1) as f64);
                let (sn, co) = a.sin_cos();
                let d = [co, -up * sn];
                let r0 = 0.7 + 0.03 * h.signed() as f64;
                let l = (0.3 + 0.25 * sn + 0.04 * h.signed() as f64) * lit;
                self.line(
                    [bulb[0] + d[0] * r0, bulb[1] + d[1] * r0],
                    [bulb[0] + d[0] * (r0 + l), bulb[1] + d[1] * (r0 + l)],
                    0.045,
                    CUT,
                );
            }
        }
        // the shade: a cone from its narrow top to its wide mouth, in rows, outlined by the gouge
        let mouth = at(-0.12);
        for (grow, what) in [(0.05, CUT), (0.0, INK)] {
            for k in 0..6 {
                let f = k as f64 / 5.0;
                let w = 0.1 + 0.27 * f;
                let v = 0.24 - 0.34 * f;
                self.line(
                    [c[0] - w, c[1] + up * v],
                    [c[0] + w, c[1] + up * v],
                    0.05 + grow,
                    what,
                );
            }
            self.flat(mouth, 0.41 + grow, 0.11 + grow, what);
        }
        // the mouth's inside: cleared, the bulb's light, when lit
        if lit > 0.02 {
            self.flat(mouth, 0.34 * lit.sqrt(), 0.07, CUT);
        }
    }
}
