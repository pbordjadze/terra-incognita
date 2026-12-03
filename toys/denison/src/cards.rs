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
        for p in pieces {
            self.seg(p.a, p.b, p.r + rim, 0.8, pm([EDGE, EDGE, EDGE, a]));
        }
        for p in pieces {
            let f = FACE * p.tone as f32;
            self.seg(p.a, p.b, p.r, 0.8, pm([f, f, f * 1.01, a]));
        }
        let pin = 1.3 * ppp / self.board.s;
        for &q in pins {
            self.seg(q, q, pin, 0.8, pm([0.25, 0.25, 0.25, a]));
            self.seg(q, q, pin * 0.45, 0.6, pm([0.7, 0.7, 0.7, a]));
        }
    }

    /// A flat piece of card cut to a polygon given as rows: for each height `y` (world, top first) the
    /// card's left and right edge; filled by narrow strips so its outline stays crisp.
    pub fn slab(&mut self, rows: &[(f64, f64, f64)], alpha: f64) {
        if rows.len() < 2 {
            return;
        }
        let px = self.board.ppp / self.board.s;
        let strip = 2.0 * px;
        let mut pieces = Vec::new();
        for w in rows.windows(2) {
            let (y0, l0, r0) = w[0];
            let (y1, l1, r1) = w[1];
            let n = (((y0 - y1).abs() / strip).ceil() as usize).max(1);
            for k in 0..n {
                let t = k as f64 / n as f64;
                let y = y0 + (y1 - y0) * t;
                let (l, r) = (l0 + (l1 - l0) * t, r0 + (r1 - r0) * t);
                pieces.push(Piece::new([l + strip, y], [r - strip, y], strip * 1.1));
            }
        }
        self.figure(&pieces, &[], alpha);
    }
}
