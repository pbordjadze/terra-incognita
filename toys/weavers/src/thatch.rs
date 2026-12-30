//! The nest in ink: each straw is a pen stroke laid on the page as it is pushed in (a fifth of a second
//! of the nib moving, shot as it goes), then kept in the nest's own layer, so the thatch builds up on the
//! paper the way a drawtoon's lines built up under the camera. The colony's straws are fine black
//! strokes over the pencil guide of every straw still to come; a person's are long bold bunches in their
//! own ink over a wash of it, kept in a layer of their own above the colony's so they are never
//! overdrawn, and laid with a show: the nib drags slowly, wide at first, a wash spreading from it. A friend
//! who left has theirs dry pale, and they stay.

use crate::game::FADE;
use crate::ink::{self, pen, wash, View};
use crate::nest::{self, Cell, Nest, CELLS, SLOTS};
use toy_kit::paint::Painter;

/// How long the nib takes over a colony straw, and over a person's (s).
pub const NIB: f64 = 0.2;
pub const LAND: f64 = 0.7;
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
            ink::ink(nest::dried(owner)),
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

    /// The whole nest, into its (cleared) layers: the colony's straws over the pencil guides of the
    /// straws still to come in `colony`, people's in `bold`.
    pub fn draw_all(
        &mut self,
        colony: &mut Painter,
        bold: &mut Painter,
        v: &View,
        t: f64,
        fades: &[(u8, f64)],
    ) {
        for c in 0..CELLS {
            let cell = self.drawn[c];
            if nest::depth(nest::cell_centre(c)) < 1.02 {
                for slot in cell.n as usize..SLOTS {
                    pen(
                        colony,
                        v,
                        &ink::straw(c, slot),
                        0.0018,
                        ink::PENCIL,
                        0.38,
                        1.0,
                    );
                }
            }
            for slot in 0..cell.n as usize {
                let who = cell.who[slot];
                let col = straw_ink(who, fades, t);
                if who == 0 {
                    bake(colony, v, c, slot, col);
                } else {
                    bake_bold(bold, v, c, slot, col);
                }
            }
        }
        self.full = false;
    }

    /// The straws whose inking is done, baked into their layer's painter, in the order they came (on the
    /// update's clock, so the sheet is the same however often it is shot).
    pub fn bake_done(
        &mut self,
        (colony, bold): (&mut Painter, &mut Painter),
        v: &View,
        t: f64,
        fades: &[(u8, f64)],
    ) {
        self.inking.retain(|k| {
            let person = k.owner != 0;
            if t - k.t0 < if person { LAND } else { NIB } {
                return true;
            }
            let col = straw_ink(k.owner, fades, t);
            if person {
                bake_bold(bold, v, k.cell, k.slot, col);
            } else {
                bake(colony, v, k.cell, k.slot, col);
            }
            false
        });
    }

    /// The straws still being inked, drawn on the frame.
    pub fn ink_on(&self, frame: &mut Painter, v: &View, t: f64, fades: &[(u8, f64)]) {
        for k in &self.inking {
            let person = k.owner != 0;
            let f = (t - k.t0) / if person { LAND } else { NIB };
            if f >= 1.0 {
                continue;
            }
            let col = straw_ink(k.owner, fades, t);
            if person {
                landing(frame, v, *k, f.max(0.0), col);
            } else {
                pen(
                    frame,
                    v,
                    &ink::straw(k.cell, k.slot),
                    STRAW_W,
                    col,
                    0.95,
                    f.max(0.05),
                );
            }
        }
    }
}

/// A person's straw going in: a wash of their ink spreading from it and the bunch inked slowly, wider
/// than it will dry.
fn landing(p: &mut Painter, v: &View, k: Inking, f: f64, col: [f32; 3]) {
    let line = bold_line(k.cell, k.slot);
    wash(
        p,
        v,
        line[1],
        0.02 + 0.05 * f,
        col,
        (0.4 * (1.0 - f)) as f32,
    );
    let e = 1.0 - (1.0 - f) * (1.0 - f);
    for (j, l) in fan(&line).iter().enumerate() {
        pen(
            p,
            v,
            l,
            BOLD_W * (1.6 - 0.6 * f) * (1.0 - 0.2 * j as f64),
            col,
            0.95,
            e,
        );
    }
}

/// A person's straw: longer than the colony's.
fn bold_line(c: usize, slot: usize) -> [[f64; 2]; 3] {
    let l = ink::straw(c, slot);
    let m = l[1];
    l.map(|q| [m[0] + (q[0] - m[0]) * 1.4, m[1] + (q[1] - m[1]) * 1.4])
}

/// A straw is a few stalks pushed in together, fanned from where they were pushed in.
fn fan(line: &[[f64; 2]; 3]) -> [[[f64; 2]; 3]; 3] {
    let root = line[0];
    std::array::from_fn(|k| {
        let (s, c) = (0.18 * (k as f64 - 1.0)).sin_cos();
        let turn = |q: [f64; 2]| {
            let d = [q[0] - root[0], q[1] - root[1]];
            [root[0] + d[0] * c - d[1] * s, root[1] + d[0] * s + d[1] * c]
        };
        [root, turn(line[1]), turn(line[2])]
    })
}

fn bake(p: &mut Painter, v: &View, c: usize, slot: usize, col: [f32; 3]) {
    let line = ink::straw(c, slot);
    // the colourists' straw wash under it, building as the thatch thickens, darker under the mass
    let low = line[1][1] < nest::CENTRE[1] - 0.02;
    wash(p, v, line[1], 0.03, THATCH, 0.2);
    if low {
        wash(p, v, line[1], 0.024, ink::BARK, 0.07);
    }
    for (k, l) in fan(&line).iter().enumerate() {
        pen(
            p,
            v,
            l,
            STRAW_W * (1.0 - 0.25 * k as f64),
            col,
            0.9,
            1.0 - 0.2 * (k % 2) as f64 - 0.1 * k as f64,
        );
    }
}

/// A person's straw, dried: a wash of their ink under a bold bunch of it.
fn bake_bold(p: &mut Painter, v: &View, c: usize, slot: usize, col: [f32; 3]) {
    let line = bold_line(c, slot);
    wash(p, v, line[1], 0.03, ink::lerp3(THATCH, col, 0.55), 0.3);
    for (k, l) in fan(&line).iter().enumerate() {
        pen(p, v, l, BOLD_W * (1.0 - 0.2 * k as f64), col, 0.95, 1.0);
    }
}

/// A person's straw's line at full width.
const BOLD_W: f64 = 0.0062;

/// The thatch's own wash: dry grass, a shade darker than the straws in the grass.
const THATCH: [f32; 3] = [0.68, 0.54, 0.31];
