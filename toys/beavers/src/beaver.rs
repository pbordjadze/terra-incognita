//! The beavers: each swims to the bank for a stick (or a mouthful of mud), carries it to the dam and dives
//! to work it into the place it chose, then goes again. Left to themselves they choose the loudest leak:
//! they build where they hear running water (Wilsson's beavers buried a loudspeaker playing it, and ignored
//! water running silently out of a clear pipe). A finger chooses for them.

use crate::sim::{Cell, Stream, ROWS, ROW_H};

/// Where the lodge stands in the pond (m upstream of the dam), and the beavers' swimming speed (m/s).
pub const LODGE_Z: f64 = 5.2;
const SPEED: f64 = 1.25;
/// How long a dive to work a stick or mud in takes (s).
const WORK: f64 = 1.1;
/// The places a finger has asked for, oldest first.
const QUEUE: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Doing {
    /// on the lodge, nothing heard
    Rest,
    /// to the bank for a stick, then to that cell
    Fetch { c: usize, r: usize },
    /// with the stick to the dam
    Carry { c: usize, r: usize },
    /// under, working it in
    Work { c: usize, r: usize, left: f64 },
    /// the go is over: they keep still (on the lodge, or under the ice)
    Still,
}

#[derive(Clone, Copy, Debug)]
pub struct Beaver {
    pub x: f64,
    pub z: f64,
    /// which way it faces, radians in the pond's plane (0: toward the dam)
    pub heading: f64,
    pub doing: Doing,
    pub carrying: bool,
    /// how far under it is (0 swimming at the surface, 1 down)
    pub under: f64,
    /// which bank it fetches from (-1 left, 1 right)
    pub side: f64,
    /// how far along the bank its pile is
    pub pile: f64,
    /// seconds since its last splash (for the ripples)
    pub since: f64,
}

pub struct Colony {
    pub b: Vec<Beaver>,
    pub asked: [Option<(usize, usize)>; QUEUE],
    /// a dive or a slap at the surface this step (x, z, how hard): for the ripples and the sound
    pub splashes: Vec<(f64, f64, f64)>,
    /// whether they hear the water (the rule's switch): deaf, they build only where a finger asks
    pub hear: bool,
}

impl Colony {
    pub fn new(n: usize) -> Colony {
        let b = (0..n.max(1))
            .map(|i| {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                Beaver {
                    x: side * 0.4,
                    z: LODGE_Z - 0.8,
                    heading: 0.0,
                    doing: Doing::Rest,
                    carrying: false,
                    under: 0.0,
                    side,
                    pile: 2.2 + 0.9 * i as f64,
                    since: 9.0,
                }
            })
            .collect();
        Colony {
            b,
            asked: [None; QUEUE],
            splashes: Vec::with_capacity(8),
            hear: true,
        }
    }

    /// A finger asks for a cell: the nearest beaver not already under goes for it now.
    pub fn ask(&mut self, c: usize, r: usize) {
        let mut best: Option<(usize, f64)> = None;
        for (i, b) in self.b.iter().enumerate() {
            let free = matches!(
                b.doing,
                Doing::Rest | Doing::Fetch { .. } | Doing::Carry { .. }
            );
            if !free {
                continue;
            }
            // one already bringing a stick there is enough
            if matches!(b.doing, Doing::Carry { c: bc, r: br } | Doing::Fetch { c: bc, r: br } if (bc, br) == (c, r))
            {
                return;
            }
            let d = b.z + if b.carrying { 0.0 } else { 3.0 };
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        match best {
            Some((i, _)) => {
                let b = &mut self.b[i];
                b.doing = if b.carrying {
                    Doing::Carry { c, r }
                } else {
                    Doing::Fetch { c, r }
                };
                self.splashes.push((b.x, b.z, 0.5));
            }
            None => {
                if !self.asked.contains(&Some((c, r))) {
                    if let Some(slot) = self.asked.iter_mut().find(|a| a.is_none()) {
                        *slot = Some((c, r));
                    } else {
                        self.asked.rotate_left(1);
                        self.asked[QUEUE - 1] = Some((c, r));
                    }
                }
            }
        }
    }

    /// The cells the beavers are already going to.
    fn taken(&self, out: &mut [(usize, usize); 8]) -> usize {
        let mut n = 0;
        for b in &self.b {
            if let Doing::Fetch { c, r } | Doing::Carry { c, r } | Doing::Work { c, r, .. } =
                b.doing
            {
                if n < out.len() {
                    out[n] = (c, r);
                    n += 1;
                }
            }
        }
        n
    }

    /// The next job: what a finger asked first, else (if they hear it) the loudest leak.
    fn next_job(&mut self, s: &Stream) -> Option<(usize, usize)> {
        if let Some(i) = self.asked.iter().position(|a| a.is_some()) {
            let job = self.asked[i].take();
            self.asked[i..].rotate_left(1);
            return job;
        }
        if !self.hear {
            return None;
        }
        let mut taken = [(0, 0); 8];
        let n = self.taken(&mut taken);
        s.loudest(&taken[..n])
    }

    /// One step: the swimmers swim, the divers work, the idle choose. `half` is the pond's half width at
    /// its surface at the dam and how much it widens a metre upstream (m), `still` true once the go has ended.
    pub fn step(&mut self, s: &mut Stream, dt: f64, half: (f64, f64), still: bool) {
        self.splashes.clear();
        for i in 0..self.b.len() {
            if still {
                self.b[i].doing = Doing::Still;
            }
            let doing = self.b[i].doing;
            let next = match doing {
                Doing::Rest => {
                    let job = self.next_job(s).map(|(c, r)| Doing::Fetch { c, r });
                    if job.is_none() {
                        // back to the lodge to wait, listening
                        let side = self.b[i].side;
                        self.swim(i, [side * 0.45, LODGE_Z - 0.75], dt);
                    }
                    job
                }
                Doing::Fetch { c, r } => {
                    let b = self.b[i];
                    let to = [b.side * (half.0 + half.1 * b.pile + 0.05), b.pile];
                    self.swim(i, to, dt).then_some(Doing::Carry { c, r })
                }
                Doing::Carry { c, r } => {
                    let to = [s.x_mid(c), 0.35];
                    self.swim(i, to, dt)
                        .then_some(Doing::Work { c, r, left: WORK })
                }
                Doing::Work { c, r, left } => Some(self.work(i, s, (c, r), left, dt)),
                Doing::Still => {
                    let b = &mut self.b[i];
                    b.under = (b.under - dt).max(0.0);
                    None
                }
            };
            if let Some(n) = next {
                let b = &mut self.b[i];
                if matches!(doing, Doing::Fetch { .. }) {
                    b.carrying = true;
                }
                if matches!(n, Doing::Work { .. }) && !matches!(doing, Doing::Work { .. }) {
                    self.splashes.push((b.x, b.z, 0.8));
                    b.since = 0.0;
                }
                b.doing = n;
            }
            let b = &mut self.b[i];
            b.since += dt;
            let x_room = (half.0 + half.1 * b.z - 0.15).max(0.2);
            b.x = b.x.clamp(-x_room - 0.25, x_room + 0.25);
            b.z = b.z.clamp(0.2, LODGE_Z + 1.0);
            if !matches!(b.doing, Doing::Work { .. } | Doing::Still) {
                b.under = (b.under - dt * 2.0).max(0.0);
            }
        }
    }

    fn work(
        &mut self,
        i: usize,
        s: &mut Stream,
        (c, r): (usize, usize),
        left: f64,
        dt: f64,
    ) -> Doing {
        let left = left - dt;
        {
            let b = &mut self.b[i];
            b.under = (b.under + dt * 2.5).min(1.0);
        }
        if left > 0.0 {
            return Doing::Work { c, r, left };
        }
        // a cell sealed while it swam: the stick goes where the water now is, in that column
        let r = if s
            .cells
            .get(c)
            .is_some_and(|col| col[r.min(ROWS - 1)] == Cell::Mud)
        {
            (0..ROWS)
                .filter(|&k| s.leaks[c][k].q > 0.0 && s.cells[c][k] != Cell::Mud)
                .min_by_key(|&k| k)
                .unwrap_or(r)
        } else {
            r
        };
        s.build(c, r.min(ROWS - 1));
        self.b[i].carrying = false;
        match self.next_job(s) {
            Some((c, r)) => Doing::Fetch { c, r },
            None => Doing::Rest,
        }
    }

    /// Swims beaver `i` toward `to` ([x, z]); true on arrival.
    fn swim(&mut self, i: usize, to: [f64; 2], dt: f64) -> bool {
        let b = &mut self.b[i];
        let dx = to[0] - b.x;
        let dz = to[1] - b.z;
        let d = (dx * dx + dz * dz).sqrt();
        let step = SPEED * dt;
        if d <= step.max(0.05) {
            b.x = to[0];
            b.z = to[1];
            return true;
        }
        b.x += dx / d * step;
        b.z += dz / d * step;
        let want = dx.atan2(-dz);
        let mut turn = want - b.heading;
        while turn > std::f64::consts::PI {
            turn -= std::f64::consts::TAU;
        }
        while turn < -std::f64::consts::PI {
            turn += std::f64::consts::TAU;
        }
        b.heading += turn * (dt * 6.0).min(1.0);
        false
    }

    /// Sends them home to the lodge (a go ending), the way they go under the ice or climb onto it.
    pub fn home(&mut self, dt: f64, dry: bool) {
        for (k, b) in self.b.iter_mut().enumerate() {
            let to = [
                (k as f64 - 0.5) * 0.35,
                LODGE_Z - if dry { 0.0 } else { 0.6 },
            ];
            let dx = to[0] - b.x;
            let dz = to[1] - b.z;
            let d = (dx * dx + dz * dz).sqrt().max(1e-6);
            let step = (SPEED * 0.8 * dt).min(d);
            b.x += dx / d * step;
            b.z += dz / d * step;
            if !dry {
                b.under = (b.under + dt).min(0.7);
            }
            b.carrying = false;
        }
    }
}

/// The height (m) of row `r`'s middle, for placing a beaver's work.
pub fn row_mid(r: usize) -> f64 {
    (r as f64 + 0.5) * ROW_H
}
