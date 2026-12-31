//! The cels: everything that moves, hand-painted in flat colour inside an inked line, as Gross's studio
//! (its tracers and painters) put Dot and the Kangaroo's animals on cels to lay over the photographed bush.
//! Each figure is painted the studio's way round: the line traced first, then the colours filled inside
//! it from the back of the cel, so a line shows only where a figure meets the plate behind it. The line is
//! traced in a dark of the figure's own colour (a "self-coloured" line, as soft characters were inked),
//! thin where the light falls on a figure and heavier under it, and it is traced again for each drawing,
//! so it shimmers a hair between drawings as a hand-traced line does. The colours are cel paint's: a body
//! colour, its shadow tone and its highlight, each a flat shape.
//! A figure is drawn upright for the player it belongs to (its seat's own up), so each player's bird stands
//! the right way up in their own half and stands on its head when it raids the other's.

use crate::game::{At, Item, Kind};
use toy_kit::paint::Painter;
use toy_kit::seats::Seat;

pub type Rgba = [f32; 4];

pub const INK: Rgba = [0.07, 0.05, 0.07, 1.0];
pub const SHADOW: Rgba = [0.05, 0.04, 0.02, 0.30];
// the blue things: one cel blue with its shadow tone, its highlight and its dark line
const BLUE: Rgba = [0.13, 0.42, 0.95, 1.0];
const BLUE_TONE: Rgba = [0.07, 0.25, 0.70, 1.0];
const BLUE_LIGHT: Rgba = [0.62, 0.84, 1.0, 1.0];
const BLUE_LINE: Rgba = [0.05, 0.15, 0.46, 1.0];
const PETAL: Rgba = [0.40, 0.48, 1.0, 1.0];
const YOLK: Rgba = [0.98, 0.92, 0.60, 1.0];
const LEAF: Rgba = [0.80, 0.66, 0.20, 1.0];
const LEAF_TONE: Rgba = [0.62, 0.48, 0.14, 1.0];
const LEAF_LINE: Rgba = [0.46, 0.33, 0.10, 1.0];
const SHELL: Rgba = [0.86, 0.76, 0.56, 1.0];
const SHELL_BAND: Rgba = [0.48, 0.30, 0.16, 1.0];
const SHELL_LINE: Rgba = [0.38, 0.24, 0.12, 1.0];

/// One shape of a figure, in its own units (x forward, y up).
#[derive(Clone, Copy)]
enum Sh {
    Disc([f32; 2], f32, Rgba),
    Line([f32; 2], [f32; 2], f32, Rgba),
}

/// Where a figure stands on the screen, and which way is up for it.
#[derive(Clone, Copy)]
pub struct Pen {
    /// its feet (pixels)
    o: [f32; 2],
    right: [f32; 2],
    up: [f32; 2],
    /// pixels a unit
    pub s: f32,
    /// which drawing this is (the line is traced anew for each)
    boil: u32,
}

impl Pen {
    /// At a screen point (points), upright for `seat`, `s` pixels a unit; `face` -1 mirrors it.
    pub fn new(at: [f64; 2], seat: &Seat, ppp: f64, s: f64, face: f64) -> Pen {
        let u = seat.edge.up();
        let up = [u[0] as f32, u[1] as f32];
        let f = if face < 0.0 { -1.0 } else { 1.0 };
        Pen {
            o: [(at[0] * ppp) as f32, (at[1] * ppp) as f32],
            right: [-up[1] * f, up[0] * f],
            up,
            s: (s * ppp) as f32,
            boil: 0,
        }
    }
    /// For drawing number `d`: its line traced anew.
    pub fn drawing(mut self, d: u32) -> Pen {
        self.boil = d;
        self
    }
    pub fn at(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.o[0] + (self.right[0] * q[0] + self.up[0] * q[1]) * self.s,
            self.o[1] + (self.right[1] * q[0] + self.up[1] * q[1]) * self.s,
        ]
    }
    /// A hand's wobble for shape `k` of this drawing (units, about a fifth of one).
    fn wobble(&self, k: usize) -> [f32; 2] {
        let mut h = (self.boil as u64)
            .wrapping_mul(0x9E37_79B9)
            .wrapping_add(k as u64 * 0x85EB_CA6B);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        let a = (h & 0xFFFF) as f32 / 65535.0 - 0.5;
        let b = ((h >> 16) & 0xFFFF) as f32 / 65535.0 - 0.5;
        [a * 0.4, b * 0.4]
    }
}

/// A figure being painted: its shapes, traced and filled together.
pub struct Fig {
    shapes: [Sh; 64],
    n: usize,
    /// shapes from here on are painted inside the figure, not traced round
    inner: usize,
    /// the line's colour: a dark of the figure's own
    line: Rgba,
}

impl Fig {
    pub fn new(line: Rgba) -> Fig {
        Fig {
            shapes: [Sh::Disc([0.0; 2], 0.0, INK); 64],
            n: 0,
            inner: 64,
            line,
        }
    }
    fn push(&mut self, s: Sh) {
        if self.n < self.shapes.len() {
            self.shapes[self.n] = s;
            self.n += 1;
        }
    }
    pub fn disc(&mut self, c: [f32; 2], r: f32, col: Rgba) {
        self.push(Sh::Disc(c, r, col));
    }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, col: Rgba) {
        self.push(Sh::Line(a, b, r, col));
    }
    /// From here, the painted tones inside the line.
    pub fn details(&mut self) {
        self.inner = self.n;
    }
    /// The line traced round (`w` units at its heaviest, under the figure; about half that where the
    /// light falls on it), then the colours filled inside it.
    pub fn paint(&self, p: &mut Painter, pen: &Pen, w: f32) {
        // a self-coloured edge, soft as a brush's: a hair on the lit side, a little more underneath
        let edge = 1.0;
        let soft = 1.2 + 0.5 * pen.s;
        let traced = self.n.min(self.inner);
        let lit = 0.16 * w * pen.s;
        let under = 0.38 * w * pen.s;
        let sink = [0.1 * w, -0.42 * w];
        for (k, s) in self.shapes[..traced].iter().enumerate() {
            let j = pen.wobble(k);
            let o = |q: [f32; 2], d: [f32; 2]| pen.at([q[0] + j[0] + d[0], q[1] + j[1] + d[1]]);
            match *s {
                Sh::Disc(c, r, _) => {
                    p.disc(o(c, [0.0; 2]), r * pen.s + lit, soft, self.line);
                    p.disc(o(c, sink), r * pen.s + under, soft, self.line);
                }
                Sh::Line(a, b, r, _) => {
                    p.line(
                        o(a, [0.0; 2]),
                        o(b, [0.0; 2]),
                        r * pen.s + lit,
                        soft,
                        self.line,
                    );
                    p.line(o(a, sink), o(b, sink), r * pen.s + under, soft, self.line);
                }
            }
        }
        for s in &self.shapes[..self.n] {
            match *s {
                Sh::Disc(c, r, col) => p.disc(pen.at(c), r * pen.s, edge, col),
                Sh::Line(a, b, r, col) => p.line(pen.at(a), pen.at(b), r * pen.s, edge, col),
            }
        }
    }
}

/// A painted shadow under a figure: a translucent pool on its own cel.
pub fn shadow(p: &mut Painter, pen: &Pen, w: f32, lift: f32) {
    let k = 1.0 / (1.0 + lift * 0.04);
    let a = pen.at([-w * 0.5 * k, 0.0]);
    let b = pen.at([w * 0.5 * k, 0.0]);
    let mut c = SHADOW;
    c[3] *= k;
    p.line(a, b, 3.5 * pen.s * k, 2.0 * pen.s, c);
}

/// One thing on the floor, at `c` (pixels), `s` pixels a unit, turned `turn`: each painted as a figure,
/// its dark line round it, its tone and its highlight.
pub fn item_at(p: &mut Painter, c: [f32; 2], kind: Kind, turn: f32, s: f32) {
    let pen = Pen {
        o: c,
        right: [turn.cos(), turn.sin()],
        up: [turn.sin(), -turn.cos()],
        s,
        boil: 0,
    };
    let mut f = match kind {
        Kind::Leaf => Fig::new(LEAF_LINE),
        Kind::Shell => Fig::new(SHELL_LINE),
        _ => Fig::new(BLUE_LINE),
    };
    match kind {
        Kind::Feather => {
            // a rosella's tail feather: long, broad, tapering to the quill, its tip paler
            f.line([-12.0, 0.0], [-8.0, 0.0], 0.6, BLUE_TONE);
            for (x, r) in [
                (-7.5, 1.6),
                (-3.0, 2.6),
                (2.0, 3.2),
                (6.5, 3.2),
                (10.0, 2.4),
            ] {
                f.disc([x, 0.0], r, BLUE);
            }
            f.details();
            f.line([-7.0, -1.0], [10.0, -1.6], 1.3, BLUE_TONE);
            f.disc([10.8, 0.2], 1.5, BLUE_LIGHT);
            f.line([-12.0, 0.0], [11.0, 0.2], 0.35, BLUE_LIGHT);
        }
        Kind::Cap => {
            // a blue plastic bottle top, seen from above: its rim, its ribbed skirt, the light on its top
            f.disc([0.0, 0.0], 6.0, BLUE);
            f.details();
            f.disc([0.4, -0.6], 4.6, BLUE_TONE);
            f.disc([-0.3, 0.3], 4.0, BLUE);
            f.line([-2.6, 1.8], [0.2, 2.9], 0.9, BLUE_LIGHT);
        }
        Kind::Berry => {
            for (x, y, r) in [(-2.6, -0.4, 3.1), (2.6, -0.8, 3.1), (0.0, 2.6, 3.0)] {
                f.disc([x, y], r, BLUE);
            }
            f.details();
            for (x, y) in [(-2.6, -0.4), (2.6, -0.8), (0.0, 2.6)] {
                f.disc([x + 0.6, y - 0.8], 1.6, BLUE_TONE);
                f.disc([x - 1.0, y + 1.0], 0.8, BLUE_LIGHT);
            }
        }
        Kind::Flower => {
            for k in 0..5 {
                let a = k as f32 * 1.2566;
                f.disc([3.6 * a.cos(), 3.6 * a.sin()], 2.9, PETAL);
            }
            f.details();
            for k in 0..5 {
                let a = k as f32 * 1.2566;
                f.line(
                    [1.0 * a.cos(), 1.0 * a.sin()],
                    [3.8 * a.cos(), 3.8 * a.sin()],
                    0.5,
                    BLUE,
                );
            }
            f.disc([0.0, 0.0], 1.6, YOLK);
        }
        Kind::Leaf => {
            // a fallen yellow leaf: a pointed blade and its stalk, the midrib and the shade of one half
            f.line([-12.0, 0.0], [-8.0, 0.0], 0.5, LEAF_TONE);
            for (x, r) in [(-6.5, 1.6), (-3.0, 2.9), (1.0, 3.2), (5.0, 2.4), (8.0, 1.2)] {
                f.disc([x, 0.0], r, LEAF);
            }
            f.details();
            f.line([-5.0, -1.4], [6.0, -1.0], 1.2, LEAF_TONE);
            f.line([-9.0, 0.0], [9.0, 0.2], 0.3, LEAF_LINE);
        }
        Kind::Shell => {
            // a land snail's shell, side on: the body whorl, the spire, its brown bands and the aperture
            f.disc([0.0, 0.0], 4.6, SHELL);
            f.disc([-3.6, 2.4], 2.8, SHELL);
            f.disc([-6.0, 3.8], 1.4, SHELL);
            f.details();
            f.line([-6.0, 3.8], [3.8, -1.2], 0.6, SHELL_BAND);
            f.line([-4.4, 0.6], [2.2, -3.0], 0.6, SHELL_BAND);
            f.disc([2.8, -1.6], 1.8, SHELL_LINE);
            f.disc([-0.8, 1.6], 0.9, [0.97, 0.92, 0.80, 1.0]);
        }
    }
    f.paint(p, &pen, 1.0);
}

/// A thing as it lies (or falls), with its painted shadow.
pub fn item(p: &mut Painter, it: &Item, ppp: f64) {
    let s = (ppp * 1.7) as f32;
    let c = [(it.p[0] * ppp) as f32, (it.p[1] * ppp) as f32];
    let lift = match it.at {
        At::Falling(h) => h as f32,
        _ => 0.0,
    };
    let k = 1.0 / (1.0 + lift * 0.05);
    p.disc(
        [c[0] + 1.5 * s, c[1] + 2.0 * s],
        5.5 * s * k,
        2.0 * s,
        [0.03, 0.02, 0.0, 0.34 * k],
    );
    item_at(p, [c[0], c[1] - lift * s], it.kind, it.turn as f32, s);
}

/// The count-in: three blue berries at the middle, one taken away each beat.
pub fn count_in(p: &mut Painter, size: [f64; 2], left: u32, ppp: f64) {
    let s = (ppp * 2.2) as f32;
    let c = [size[0] * 0.5, size[1] * 0.5];
    for k in 0..left.min(3) {
        let x = (k as f64 - 1.0) * 34.0;
        let q = [((c[0] + x) * ppp) as f32, (c[1] * ppp) as f32];
        item_at(p, q, Kind::Berry, 0.3 * k as f32, s);
    }
}
