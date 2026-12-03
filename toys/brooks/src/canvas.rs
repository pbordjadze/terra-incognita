//! The clay: one surface of oil-softened modelling clay, pushed by hand and never wiped clean, as Joan C.
//! Gratz paints (Portland, Oregon; *Mona Lisa Descending a Staircase*, 1992). Each cell holds the clay's
//! colour and how thick it lies. Everything the toy shows is laid into it by the hand's three moves:
//! a dab (a thumb pressing a lump of one colour on, ridged by the skin across its length), a smear
//! (a finger dragged through, carrying colour from where it started), and a repaint (the painter
//! laying the scene's own colour back over a place a figure has left, never quite all of it, so a ghost
//! of the last frame stays under the next). The surface is kept, frame to frame; only the hand changes it.

/// The surface's cells across and down (a phone's portrait, 1179 by 2556, is 0.461 wide for each high).
pub const NX: usize = 240;
pub const NY: usize = 520;

/// The thickness clay is laid at, and the most it can pile.
pub const LAY: f32 = 1.0;
const PILE: f32 = 2.4;

pub type Cell = [f32; 4];

/// A small deterministic random stream (the hand's unevenness).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// A sine near enough for the skin's ridges (a parabola each half turn, within 0.06), far cheaper than
/// `sin` in the presses' inner loop.
#[inline]
pub fn wave(x: f32) -> f32 {
    let t = x * std::f32::consts::FRAC_1_PI * 0.5;
    let f = t - t.floor();
    let y = if f < 0.5 { f * 2.0 } else { f * 2.0 - 1.0 };
    let p = 4.0 * y * (1.0 - y);
    if f < 0.5 {
        p
    } else {
        -p
    }
}

/// One press of clay: an ellipse `r` (along, across) turned to `angle`, of `colour`, laid with `cover`
/// (how much of what is under it it hides) at `thick`; its ridges run along its length.
#[derive(Clone, Copy)]
pub struct Dab {
    pub at: [f32; 2],
    pub r: [f32; 2],
    pub angle: f32,
    pub colour: [f32; 3],
    pub cover: f32,
    pub thick: f32,
    /// where the skin's ridges fall across the press (any number: a different press)
    pub seed: f32,
}

impl Dab {
    pub fn new(at: [f32; 2], r: [f32; 2], angle: f32, colour: [f32; 3]) -> Dab {
        Dab {
            at,
            r,
            angle,
            colour,
            cover: 1.0,
            thick: LAY,
            seed: 0.0,
        }
    }
    pub fn cover(mut self, c: f32) -> Dab {
        self.cover = c;
        self
    }
    pub fn thick(mut self, t: f32) -> Dab {
        self.thick = t;
        self
    }
    pub fn seed(mut self, s: f32) -> Dab {
        self.seed = s;
        self
    }
}

pub struct Canvas {
    pub cells: Vec<Cell>,
    /// the scene as first painted, which the painter lays back where a figure has left
    pub board: Vec<Cell>,
    /// the cells figures were pressed into this frame and the last (to lay the scene back over)
    figures: Vec<u32>,
    last: Vec<u32>,
    marked: Vec<bool>,
    /// whether dabs now are figures (remembered, to be laid back over next frame)
    pub tracking: bool,
}

fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

impl Canvas {
    pub fn new() -> Canvas {
        let n = NX * NY;
        Canvas {
            cells: vec![[0.10, 0.09, 0.08, 0.2]; n],
            board: vec![[0.10, 0.09, 0.08, 0.2]; n],
            figures: Vec::with_capacity(40_000),
            last: Vec::with_capacity(40_000),
            marked: vec![false; n],
            tracking: false,
        }
    }

    /// The scene as painted so far becomes the board.
    pub fn keep_as_board(&mut self) {
        self.board.copy_from_slice(&self.cells);
    }

    /// Presses a dab into the clay.
    pub fn dab(&mut self, d: &Dab) {
        let (s, c) = d.angle.sin_cos();
        // the turned ellipse's box
        let hx = (d.r[0] * c).hypot(d.r[1] * s) + 1.0;
        let hy = (d.r[0] * s).hypot(d.r[1] * c) + 1.0;
        if !(d.at[0].is_finite() && d.at[1].is_finite() && hx.is_finite() && hy.is_finite()) {
            return;
        }
        if d.at[0] + hx < 0.0 || d.at[1] + hy < 0.0 || hx > 4000.0 || hy > 4000.0 {
            return;
        }
        let x0 = ((d.at[0] - hx).floor().max(0.0)) as usize;
        let x1 = ((d.at[0] + hx).ceil().min(NX as f32 - 1.0)).max(0.0) as usize;
        let y0 = ((d.at[1] - hy).floor().max(0.0)) as usize;
        let y1 = ((d.at[1] + hy).ceil().min(NY as f32 - 1.0)).max(0.0) as usize;
        if x0 > x1 || y0 > y1 {
            return;
        }
        let (ra, rb) = (d.r[0].max(0.3), d.r[1].max(0.3));
        // how hard the skin's ridges show varies from press to press
        let grip = 0.25 + 0.75 * (d.seed * 3.7).sin().abs();
        let phase = d.seed * 7.3;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - d.at[0];
                let dy = y as f32 + 0.5 - d.at[1];
                let along = dx * c + dy * s;
                let across = -dx * s + dy * c;
                let q = (along / ra).powi(2) + (across / rb).powi(2);
                if q >= 1.0 {
                    continue;
                }
                // a soft pressed edge, and the clay pushed up into a rim there
                let edge = ((1.0 - q) * 3.0).min(1.0);
                let a = d.cover * edge;
                let ridge =
                    0.5 + 0.5 * grip * wave(across * 1.3 + phase + wave(along * 0.21) * 1.5);
                let rim = if q > 0.6 { (q - 0.6) * 0.9 } else { 0.0 };
                let tone = 0.96 + 0.08 * ridge;
                let i = y * NX + x;
                let cell = &mut self.cells[i];
                let col = [d.colour[0] * tone, d.colour[1] * tone, d.colour[2] * tone];
                let rgb = mix3([cell[0], cell[1], cell[2]], col, a);
                let h = cell[3] + (d.thick * (0.8 + 0.4 * ridge) + rim - cell[3]) * a;
                *cell = [rgb[0], rgb[1], rgb[2], h.min(PILE)];
                if self.tracking && !self.marked[i] {
                    self.marked[i] = true;
                    self.figures.push(i as u32);
                }
            }
        }
    }

    /// A finger dragged from `a` to `b`, `r` wide: it picks up the colour where it starts and carries it,
    /// laying it along the way while taking up what it passes through.
    pub fn smear(&mut self, a: [f32; 2], b: [f32; 2], r: f32, strength: f32) {
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        if !len.is_finite() || len > 400.0 {
            return;
        }
        let steps = (len.ceil() as usize).max(1);
        let mut carried: Option<Cell> = None;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            let (cx, cy) = (p[0].floor() as i32, p[1].floor() as i32);
            if cx < 0 || cy < 0 || cx >= NX as i32 || cy >= NY as i32 {
                continue;
            }
            let here = self.cells[cy as usize * NX + cx as usize];
            let mut carry = carried.unwrap_or(here);
            let ri = r.ceil() as i32;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let (x, y) = (cx + dx, cy + dy);
                    if x < 0 || y < 0 || x >= NX as i32 || y >= NY as i32 {
                        continue;
                    }
                    let d = ((dx * dx + dy * dy) as f32).sqrt() / r.max(0.5);
                    if d >= 1.0 {
                        continue;
                    }
                    let k = strength * (1.0 - d);
                    let i = y as usize * NX + x as usize;
                    if self.tracking && !self.marked[i] {
                        self.marked[i] = true;
                        self.figures.push(i as u32);
                    }
                    let cell = &mut self.cells[i];
                    let before = *cell;
                    for j in 0..3 {
                        cell[j] += (carry[j] - cell[j]) * k;
                    }
                    // the finger's track is pressed down a little, the clay heaped at its sides
                    cell[3] += (carry[3] * (0.75 + 0.5 * d) - cell[3]) * k;
                    for j in 0..4 {
                        carry[j] += (before[j] - carry[j]) * 0.04 * (1.0 - d);
                    }
                }
            }
            carried = Some(carry);
        }
    }

    /// The painter lays the scene's own colour back over a cell: `k` of the way.
    pub fn repaint(&mut self, i: usize, k: f32) {
        let b = self.board[i];
        let c = &mut self.cells[i];
        for j in 0..4 {
            c[j] += (b[j] - c[j]) * k;
        }
    }

    /// Every row from `y0` to `y1` laid back `k` of the way toward the board.
    pub fn repaint_rows(&mut self, y0: usize, y1: usize, k: f32) {
        for i in y0.min(NY) * NX..y1.min(NY) * NX {
            self.repaint(i, k);
        }
    }

    /// Before this frame's figures are pressed: the scene laid back `k` of the way over where the last
    /// frame's figures were (the rest stays: the ghost of the last frame).
    pub fn lift_figures(&mut self, k: f32) {
        std::mem::swap(&mut self.last, &mut self.figures);
        self.figures.clear();
        for n in 0..self.last.len() {
            self.marked[self.last[n] as usize] = false;
        }
        for n in 0..self.last.len() {
            let i = self.last[n] as usize;
            self.repaint(i, k);
        }
    }

    /// How much clay of a hue lies here (for the checks): the cell's colour.
    pub fn at(&self, x: usize, y: usize) -> Cell {
        self.cells[y.min(NY - 1) * NX + x.min(NX - 1)]
    }
}
