//! Cut-outs: figures cut from white card, jointed with pins, laid on the board and moved a little between
//! exposures, as Julius moved his (Lambiek: "the cut-out animation technique, which Julius managed to patent
//! in Australia in 1918"). A card lies on the board, so it throws a small shadow from the rostrum's lamp, its
//! cut edge shows as a thin grey rim, and its pins show as dark points. Card is not chalk: it is laid in white
//! (all three channels), so the camera leaves the board's grain off it.

use crate::chalk::Board;
use toy_kit::paint::{pm, Painter};

/// One piece of card: a segment thickened by `r` (world units), and how light its face is.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub r: f64,
    pub tone: f64,
}

impl Piece {
    pub fn new(a: [f64; 2], b: [f64; 2], r: f64) -> Piece {
        Piece { a, b, r, tone: 1.0 }
    }
    pub fn dark(mut self, tone: f64) -> Piece {
        self.tone = tone;
        self
    }
}

/// The lamp throws the cards' shadows down and to the right (world units).
const SHADOW: [f64; 2] = [0.035, -0.04];
/// The card's face (under the lamp it photographs a touch below white) and its cut edge.
const FACE: f32 = 0.9;
const EDGE: f32 = 0.5;

pub struct Cards<'a> {
    pub painter: &'a mut Painter,
    pub board: Board,
}

impl<'a> Cards<'a> {
    fn seg(&mut self, a: [f64; 2], b: [f64; 2], r: f64, soft: f64, c: [f32; 4]) {
        let (pa, pb) = (self.board.px(a), self.board.px(b));
        self.painter.line(
            [pa[0] as f32, pa[1] as f32],
            [pb[0] as f32, pb[1] as f32],
            (r * self.board.s) as f32,
            soft as f32,
            c,
        );
    }

    /// A figure of pieces, laid in order (the first underneath), and its pins.
    pub fn figure(&mut self, pieces: &[Piece], pins: &[[f64; 2]], alpha: f64) {
        let ppp = self.board.ppp;
        let a = alpha.clamp(0.0, 1.0) as f32;
        for p in pieces {
            let o = |q: [f64; 2]| [q[0] + SHADOW[0], q[1] + SHADOW[1]];
            self.seg(o(p.a), o(p.b), p.r, 2.5 * ppp, pm([0.0, 0.0, 0.0, 0.5 * a]));
        }
        let rim = 0.8 * ppp / self.board.s;
        // each piece's torn edge: little nubs of card where the scissors wandered, the same every exposure
        for (k, p) in pieces.iter().enumerate() {
            self.seg(p.a, p.b, p.r + rim, 0.8, pm([EDGE, EDGE, EDGE, a]));
            for (c, n) in nubs(p, k) {
                self.seg(c, c, n + rim, 0.8, pm([EDGE, EDGE, EDGE, a]));
            }
        }
        for (k, p) in pieces.iter().enumerate() {
            let f = FACE * p.tone as f32;
            self.seg(p.a, p.b, p.r, 0.8, pm([f, f, f * 1.01, a]));
            for (c, n) in nubs(p, k) {
                self.seg(c, c, n, 0.8, pm([f, f, f * 1.01, a]));
            }
        }
        // the split pins at the joints: a dark ring round a bright head
        let pin = 1.7 * ppp / self.board.s;
        for &q in pins {
            self.seg(q, q, pin, 0.8, pm([0.12, 0.12, 0.12, a]));
            self.seg(q, q, pin * 0.55, 0.6, pm([0.95, 0.93, 0.85, a]));
        }
    }
}

/// Where a piece's torn edge bulges: a few small discs on its rim, placed by the piece's own number.
fn nubs(p: &Piece, k: usize) -> [([f64; 2], f64); 3] {
    let d = [p.b[0] - p.a[0], p.b[1] - p.a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
    let n = [-d[1] / len, d[0] / len];
    let mut out = [([0.0; 2], 0.0); 3];
    for (j, o) in out.iter_mut().enumerate() {
        let h = ((k * 7 + j * 13) as f64 * 12.9898).sin() * 43_758.545;
        let h = h - h.floor();
        let t = (j as f64 + 0.3 + 0.4 * h) / 3.0;
        let side = if (k + j).is_multiple_of(2) { 1.0 } else { -1.0 };
        let c = [
            p.a[0] + d[0] * t + n[0] * side * p.r * 0.85,
            p.a[1] + d[1] * t + n[1] * side * p.r * 0.85,
        ];
        *o = (c, p.r * (0.18 + 0.14 * h));
    }
    out
}
