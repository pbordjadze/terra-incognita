//! The field at Garth Coch in metres: x across from its middle, y along it, the bottom player's pen at -y and
//! the top player's at +y. Each pen of hurdles stands at its end of the field with its gate toward the
//! middle, and from the pen's front corners two stone walls (the wings) run out to the field's side walls, so
//! the end of the field narrows to the gate like a fold's mouth: a flock driven down the field toward a pen
//! is turned in to its gate, never pinned in a corner beside it. Nothing here draws or moves.

/// The pen: its inside, across and deep (m), its gate across, and how far its back is from the field's end.
pub const PEN_W: f64 = 6.0;
pub const PEN_D: f64 = 3.6;
pub const GATE: f64 = 3.8;
pub const PEN_BACK: f64 = 0.5;
/// Half a stone wall's width at its foot (m): what a sheep or a dog keeps off its middle line.
pub const WALL: f64 = 0.62;
/// How far a wing runs along the field for each metre it runs across (from the pen's corner to the side).
const WING_SLOPE: f64 = 0.75;

/// Which way along x is seat k's left hand (its handler stands there).
pub fn left(k: usize) -> f64 {
    if k == 0 {
        -1.0
    } else {
        1.0
    }
}

/// The field this screen holds: half its width and half its length (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    pub hw: f64,
    pub hl: f64,
}

impl Field {
    /// The pen of seat `k` (0 bottom at -y, 1 top at +y): its inside as x0, y0, x1, y1, and which way its gate
    /// faces along y (+1 or -1, toward the middle).
    pub fn pen(&self, k: usize) -> ([f64; 4], f64) {
        let s = if k == 0 { -1.0 } else { 1.0 };
        let back = s * (self.hl - PEN_BACK);
        let front = back - s * PEN_D;
        let (y0, y1) = if s < 0.0 {
            (back, front)
        } else {
            (front, back)
        };
        ([-PEN_W * 0.5, y0, PEN_W * 0.5, y1], -s)
    }
    /// The y of seat `k`'s pen front (where its gate hangs), and which way the gate faces.
    pub fn front(&self, k: usize) -> (f64, f64) {
        let ([_, y0, _, y1], face) = self.pen(k);
        (if face > 0.0 { y1 } else { y0 }, face)
    }
    /// Just outside seat `k`'s gate, where a sheep is driven to.
    pub fn gate(&self, k: usize) -> [f64; 2] {
        let (front, face) = self.front(k);
        [0.0, front + face * 1.2]
    }
    /// The pen's hurdles: wall segments (the front has the gate's gap in it).
    pub fn hurdles(&self, k: usize) -> [[f64; 4]; 5] {
        let ([x0, y0, x1, y1], face) = self.pen(k);
        let (back, front) = if face > 0.0 { (y0, y1) } else { (y1, y0) };
        let g = GATE * 0.5;
        [
            [x0, back, x1, back],
            [x0, back, x0, front],
            [x1, back, x1, front],
            [x0, front, -g, front],
            [g, front, x1, front],
        ]
    }
    /// Half a stone wall's width at its foot (m): what a sheep or a dog keeps off its middle line.
    pub const WALL: f64 = 0.62;
    /// How far a wing runs along the field (m): never past a few metres short of the middle.
    fn rise(&self, k: usize) -> f64 {
        let (front, _) = self.front(k);
        let span = (self.hw - PEN_W * 0.5).max(0.0);
        (span * WING_SLOPE).min((front.abs() - 2.0).max(0.0))
    }
    /// Seat `k`'s two wings: stone walls from the pen's front corners out to the side walls (x0, y0, x1, y1:
    /// the pen's corner first), left then right.
    pub fn wings(&self, k: usize) -> [[f64; 4]; 2] {
        let (front, face) = self.front(k);
        let y = front + face * self.rise(k);
        let c = PEN_W * 0.5;
        [[-c, front, -self.hw, y], [c, front, self.hw, y]]
    }
    /// Everything a sheep or a dog can't pass: both pens' hurdles and their wings.
    pub fn barriers(&self) -> [[f64; 4]; 14] {
        let mut out = [[0.0; 4]; 14];
        for k in 0..2 {
            for (i, h) in self.hurdles(k).into_iter().enumerate() {
                out[k * 7 + i] = h;
            }
            for (i, w) in self.wings(k).into_iter().enumerate() {
                out[k * 7 + 5 + i] = w;
            }
        }
        out
    }
    /// The wing's y where it crosses `x` on seat `k`'s end, if it does (|x| between the pen's side and the
    /// field's).
    pub fn wing_y(&self, k: usize, x: f64) -> Option<f64> {
        let span = self.hw - PEN_W * 0.5;
        let a = x.abs() - PEN_W * 0.5;
        if span <= 1e-6 || a < 0.0 {
            return None;
        }
        let (front, face) = self.front(k);
        Some(front + face * self.rise(k) * (a / span).min(1.0))
    }
    /// `p` brought back onto the field from behind a wing (the corners beyond them are no one's), `margin`
    /// metres clear of it.
    pub fn onto(&self, p: [f64; 2], margin: f64) -> [f64; 2] {
        let margin = margin + WALL;
        let mut q = p;
        for k in 0..2 {
            let (_, face) = self.front(k);
            if let Some(y) = self.wing_y(k, q[0]) {
                // beyond the wing: on the end's side of it
                if (q[1] - y) * face < margin && (q[1] * face) < 0.0 {
                    q[1] = y + face * margin;
                }
            }
        }
        q
    }
    /// Whether `p` is inside seat `k`'s pen, `margin` in from its hurdles.
    pub fn inside(&self, k: usize, p: [f64; 2], margin: f64) -> bool {
        let ([x0, y0, x1, y1], _) = self.pen(k);
        p[0] > x0 + margin && p[0] < x1 - margin && p[1] > y0 + margin && p[1] < y1 - margin
    }
    /// Where a sheep at `from` should be sent next on its way to `to`: straight there, unless a pen stands
    /// between them (the sheep behind it), when it goes round the pen's front corner first.
    pub fn route(&self, from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
        for k in 0..2 {
            let ([x0, y0, x1, y1], face) = self.pen(k);
            let front = if face > 0.0 { y1 } else { y0 };
            let behind = (from[1] - front) * face < 0.0;
            let beside = from[0] > x0 - 0.5 && from[0] < x1 + 0.5;
            let to_front = (to[1] - front) * face > -0.5;
            if behind && beside && to_front && (from[1] - (y0 + y1) * 0.5).abs() < PEN_D {
                // (in the pen, or between it and the end wall): out by the gate
                return [0.0, front + face * 1.6];
            }
        }
        to
    }

    /// Where seat `k`'s dog waits at the start: beside its pen's gate, in the field.
    pub fn post(&self, k: usize) -> [f64; 2] {
        let g = self.gate(k);
        let (_, face) = self.front(k);
        [left(k) * (GATE * 0.5 + 0.6), g[1] + face * 1.4]
    }
}
