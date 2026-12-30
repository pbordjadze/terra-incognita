//! The discs as things: which disc stands on which point, where each is on the screen now and how far it
//! is held off the cloth, and how each moves toward where it belongs (a light spring, so a disc let go
//! slides back and a taken one is lifted off to its taker's side).

use crate::game::{Piece, Position, Side, POINTS};
use crate::layout::Layout;

/// Where a disc belongs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Home {
    Point(u8),
    /// Taken, the `k`th its taker took.
    Taken {
        by: Side,
        k: u8,
    },
    /// Held by a finger or the puppet's hand: it goes where it is put.
    Held,
}

#[derive(Clone, Copy, Debug)]
pub struct Disc {
    pub piece: Piece,
    pub home: Home,
    pub pos: [f64; 2],
    pub vel: [f64; 2],
    /// 0 flat on the cloth, 1 held off it toward the lamp
    pub lift: f64,
    pub lift_v: f64,
    /// a tremble (a general in check), decaying
    pub shake: f64,
}

pub struct Discs {
    pub d: Vec<Disc>,
    /// the disc on each point
    pub at: [Option<u8>; POINTS],
    pub taken: [u8; 2],
}

impl Discs {
    /// The whole set of 32 discs, each of a position's on its point and the rest (taken before it) already
    /// beside their takers, every one where it belongs at once.
    pub fn new(pos: &Position, lay: &Layout) -> Discs {
        let mut discs = Discs::set(lay);
        discs.reset(pos);
        for i in 0..discs.d.len() {
            if let Some(t) = discs.target(i, lay) {
                discs.d[i].pos = t;
                discs.d[i].lift = 0.0;
            }
        }
        discs
    }

    /// A set's discs, on the starting points.
    fn set(lay: &Layout) -> Discs {
        let start = Position::start();
        let mut d = Vec::with_capacity(32);
        let mut at = [None; POINTS];
        for (p, &pc) in start.board.iter().enumerate() {
            if pc.is_none() {
                continue;
            }
            at[p] = Some(d.len() as u8);
            d.push(Disc {
                piece: pc,
                home: Home::Point(p as u8),
                pos: lay.point(p),
                vel: [0.0; 2],
                lift: 0.0,
                lift_v: 0.0,
                shake: 0.0,
            });
        }
        Discs {
            d,
            at,
            taken: [0; 2],
        }
    }

    /// The discs sent home to a new position: each kind's discs back to that kind's points, nearest first,
    /// sliding there from wherever they are (a new game set up by hand); a disc the position has no point for
    /// was taken, and lies beside the other side, counted afresh.
    pub fn reset(&mut self, pos: &Position) {
        self.at = [None; POINTS];
        self.taken = [0; 2];
        let mut free: Vec<bool> = vec![true; self.d.len()];
        for (p, &pc) in pos.board.iter().enumerate() {
            if pc.is_none() {
                continue;
            }
            let pick = (0..self.d.len())
                .filter(|&i| free[i] && self.d[i].piece == pc)
                .min_by_key(|&i| match self.d[i].home {
                    Home::Point(q) if q as usize == p => 0,
                    Home::Point(_) => 1,
                    _ => 2,
                });
            if let Some(i) = pick {
                free[i] = false;
                if self.d[i].home != Home::Point(p as u8) {
                    self.d[i].lift = self.d[i].lift.max(0.35);
                }
                self.d[i].home = Home::Point(p as u8);
                self.at[p] = Some(i as u8);
            }
        }
        for (i, _) in free.iter().enumerate().filter(|(_, &f)| f) {
            let by = self.d[i].piece.side().map_or(Side::Red, Side::other);
            let k = self.taken[by.index()];
            self.taken[by.index()] = k.saturating_add(1);
            self.d[i].home = Home::Taken { by, k };
        }
    }

    /// A move made on the board: the mover's disc to its new point, a taken one to its taker's side. The
    /// taken disc's index, if one was.
    pub fn moved(&mut self, from: usize, to: usize) -> Option<usize> {
        let mover = self.at[from].take()?;
        let taken = self.at[to].replace(mover);
        self.d[mover as usize].home = Home::Point(to as u8);
        let t = taken? as usize;
        let by = self.d[mover as usize].piece.side().unwrap_or(Side::Red);
        let k = self.taken[by.index()];
        self.taken[by.index()] = k.saturating_add(1);
        self.d[t].home = Home::Taken { by, k };
        self.d[t].lift = 1.0;
        Some(t)
    }

    /// Where a disc belongs on the screen now.
    pub fn target(&self, i: usize, lay: &Layout) -> Option<[f64; 2]> {
        match self.d[i].home {
            Home::Point(p) => Some(lay.point(p as usize)),
            Home::Taken { by, k } => Some(lay.taken(by, k as usize)),
            Home::Held => None,
        }
    }

    /// The discs move on by `dt`: each slides toward its home and settles onto the cloth. The discs that
    /// came to rest on the cloth this step (for the sound of their landing).
    pub fn run(&mut self, lay: &Layout, dt: f64, landed: &mut Vec<usize>) {
        // in steps of at most a 240th of a second, so the springs stay steady at any frame rate
        let dt = dt.clamp(0.0, 0.1);
        let n = (dt * 240.0).ceil().max(1.0) as usize;
        for _ in 0..n {
            self.step(lay, dt / n as f64, landed);
        }
    }

    fn step(&mut self, lay: &Layout, dt: f64, landed: &mut Vec<usize>) {
        let w = 16.0;
        for i in 0..self.d.len() {
            let target = self.target(i, lay);
            let d = &mut self.d[i];
            d.shake *= (-dt * 3.0).exp();
            if d.shake < 1e-3 {
                d.shake = 0.0;
            }
            let Some(t) = target else { continue };
            for k in 0..2 {
                let a = (t[k] - d.pos[k]) * w * w - 2.0 * w * d.vel[k];
                d.vel[k] += a * dt;
                d.pos[k] += d.vel[k] * dt;
            }
            let near = (t[0] - d.pos[0]).hypot(t[1] - d.pos[1]) < lay.g * 0.08;
            // held off the cloth while it travels, then down
            let want = if near { 0.0 } else { 0.7 };
            let was = d.lift;
            let wl = if want < d.lift { 30.0 } else { 14.0 };
            let a = (want - d.lift) * wl * wl - 2.0 * wl * d.lift_v;
            d.lift_v += a * dt;
            d.lift = (d.lift + d.lift_v * dt).clamp(0.0, 1.2);
            if was > 0.08 && d.lift <= 0.08 && near {
                landed.push(i);
            }
            if !d.pos.iter().all(|x| x.is_finite()) {
                d.pos = t;
                d.vel = [0.0; 2];
            }
        }
    }

    /// The disc on a point, if any.
    pub fn on(&self, p: usize) -> Option<usize> {
        self.at.get(p).copied().flatten().map(|i| i as usize)
    }
}
