//! The nest in ink: each straw is a pen stroke laid on the page as it is pushed in (a fifth of a second
//! of the nib moving, shot as it goes), then kept in the nest's own layer, so the thatch builds up on the
//! paper the way a drawtoon's lines built up under the camera. A straw keeps its weaver's ink; a friend
//! who left has theirs dry into the colony's black.

use crate::game::FADE;
use crate::ink::{self, pen, wash, View};
use crate::nest::{Cell, Nest, CELLS};
use toy_kit::paint::Painter;

/// How long the nib takes over a straw (s).
pub const NIB: f64 = 0.2;
const MOST_INKING: usize = 96;

#[derive(Clone, Copy, Debug)]
pub struct Inking {
    pub cell: usize,
    pub slot: usize,
    pub owner: u8,
    pub t0: f64,
}

pub struct Thatch {
    drawn: Vec<Cell>,
    pub inking: Vec<Inking>,
    /// the whole layer must be drawn again
    pub full: bool,
    seen: u64,
    /// when the drying inks were last drawn
    dried_at: f64,
}

impl Default for Thatch {
    fn default() -> Thatch {
        Thatch {
            drawn: vec![Cell::default(); CELLS],
            inking: Vec::with_capacity(MOST_INKING),
            full: true,
            seen: 0,
            dried_at: -10.0,
        }
    }
}

/// A straw's line at full width.
const STRAW_W: f64 = 0.003;

/// The colour of a straw's ink now, its owner's drying to black while they are gone.
pub fn straw_ink(owner: u8, fades: &[(u8, f64)], t: f64) -> [f32; 3] {
    let base = ink::ink(owner);
    match fades.iter().find(|f| f.0 == owner) {
        Some(&(_, since)) => ink::lerp3(
            base,
            ink::INKS[0],
            ((t - since) / FADE).clamp(0.0, 1.0) as f32,
        ),
        None => base,
    }
}

impl Thatch {
    /// What changed in the nest since it was last looked at: new straws to ink, or a whole redraw.
    pub fn look(&mut self, nest: &Nest, t: f64, fades: &[(u8, f64)]) {
        if !fades.is_empty() && t - self.dried_at > 0.5 {
            self.dried_at = t;
            self.full = true;
        }
        if self.seen == nest.gen && !self.full {
            return;
        }
        self.seen = nest.gen;
        if self.full {
            self.drawn.copy_from_slice(&nest.cells);
            self.inking.clear();
            return;
        }
        for c in 0..CELLS {
            let now = nest.cells[c];
            let was = self.drawn[c];
            if now == was {
                continue;
            }
            let grows = now.n > was.n && now.who[..was.n as usize] == was.who[..was.n as usize];
            if !grows {
                self.full = true;
                self.drawn.copy_from_slice(&nest.cells);
                self.inking.clear();
                return;
            }
            for slot in was.n as usize..now.n as usize {
                if self.inking.len() >= MOST_INKING {
                    self.full = true;
                    self.drawn.copy_from_slice(&nest.cells);
                    self.inking.clear();
                    return;
                }
                self.inking.push(Inking {
                    cell: c,
                    slot,
                    owner: now.who[slot],
                    t0: t,
                });
            }
            self.drawn[c] = now;
        }
    }

    /// The whole nest, into its (cleared) layer.
    pub fn draw_all(&mut self, p: &mut Painter, v: &View, t: f64, fades: &[(u8, f64)]) {
        for c in 0..CELLS {
            let cell = self.drawn[c];
            for slot in 0..cell.n as usize {
                bake(p, v, c, slot, straw_ink(cell.who[slot], fades, t));
            }
        }
        self.full = false;
    }

    /// The straws still being inked (drawn on the frame), and those done (baked into the layer).
    pub fn ink_on(
        &mut self,
        frame: &mut Painter,
        layer: &mut Painter,
        v: &View,
        t: f64,
        fades: &[(u8, f64)],
    ) {
        let mut i = 0;
        while i < self.inking.len() {
            let k = self.inking[i];
            let f = (t - k.t0) / NIB;
            let col = straw_ink(k.owner, fades, t);
            if f >= 1.0 {
                bake(layer, v, k.cell, k.slot, col);
                self.inking.swap_remove(i);
                continue;
            }
            let line = ink::straw(k.cell, k.slot);
            pen(frame, v, &line, STRAW_W, col, 0.95, f.max(0.05));
            i += 1;
        }
    }
}

fn bake(p: &mut Painter, v: &View, c: usize, slot: usize, col: [f32; 3]) {
    let line = ink::straw(c, slot);
    // the colourists' straw wash under it, building as the thatch thickens, darker under the mass
    let low = line[1][1] < crate::nest::CENTRE[1] - 0.02;
    wash(p, v, line[1], 0.03, THATCH, 0.2);
    if low {
        wash(p, v, line[1], 0.024, ink::BARK, 0.07);
    }
    // a straw is a few stalks pushed in together
    // fanned from where they were pushed in, of different lengths
    let root = line[0];
    for k in 0..3 {
        let fan = 0.18 * (k as f64 - 1.0);
        let (s, c) = fan.sin_cos();
        let turn = |q: [f64; 2]| {
            let d = [q[0] - root[0], q[1] - root[1]];
            [root[0] + d[0] * c - d[1] * s, root[1] + d[0] * s + d[1] * c]
        };
        let l = [root, turn(line[1]), turn(line[2])];
        pen(
            p,
            v,
            &l,
            STRAW_W * (1.0 - 0.25 * k as f64),
            col,
            0.9,
            1.0 - 0.2 * (k % 2) as f64 - 0.1 * k as f64,
        );
    }
}

/// The thatch's own wash: dry grass, a shade darker than the straws in the grass.
const THATCH: [f32; 3] = [0.68, 0.54, 0.31];
