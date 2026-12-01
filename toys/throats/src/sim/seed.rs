//! The hill as it is seeded: a few pinwheels (three colours round a centre), each of which winds into a
//! spiral at once, with a little noise; and the outcrops, shrubs and grass no lizard holds. Done a piece
//! at a time (`Hill::seed_some`), so the toy's `warm` can spread it over frames: the pieces run in the
//! order the whole once ran in, drawing on one generator, so the hill is the same to the bit.

use super::{Hill, Rng, BARE, BOULDER, GRASS, OUTCROP, SHRUB};

/// Rows of pinwheels coloured a piece.
const ROWS: usize = 128;

/// Where the seeding is.
pub struct Seeding {
    rng: Rng,
    centres: Vec<(f32, f32, f32, f32)>,
    near: Option<Nearest>,
    /// The next row of pinwheels to colour, then the stages after: the ground (outcrops and shrubs), the
    /// grass, the small patches, the lizards.
    row: usize,
    stage: Stage,
    near_rock: Vec<f32>,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Pinwheels,
    Ground,
    Grass,
    Patches,
    Lizards,
    Done,
}

impl Seeding {
    pub fn new(seed: u64) -> Seeding {
        Seeding {
            rng: Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1),
            centres: Vec::new(),
            near: None,
            row: 0,
            stage: Stage::Pinwheels,
            near_rock: Vec::new(),
        }
    }
}

impl Hill {
    /// One piece of the seeding; true once it is all done.
    pub fn seed_some(&mut self, s: &mut Seeding) -> bool {
        match s.stage {
            Stage::Pinwheels => self.pinwheels(s),
            Stage::Ground => self.ground(s),
            Stage::Grass => self.grass(s),
            Stage::Patches => self.patches(s),
            Stage::Lizards => self.lizards(s),
            Stage::Done => {}
        }
        s.stage == Stage::Done
    }

    /// The pinwheels' colours, `ROWS` rows of them (the centres first).
    fn pinwheels(&mut self, s: &mut Seeding) {
        let (w, h) = (self.w as f32, self.h as f32);
        if s.near.is_none() {
            // a jittered grid of centres, about 46 rocks apart
            let step = 46.0;
            let nx = (w / step).round().max(1.0) as usize;
            let ny = (h / step).round().max(1.0) as usize;
            let rng = &mut s.rng;
            for gy in 0..ny {
                for gx in 0..nx {
                    let cx = (gx as f32 + 0.5 + (rng.unit() - 0.5) * 0.6) * w / nx as f32;
                    let cy = (gy as f32 + 0.5 + (rng.unit() - 0.5) * 0.6) * h / ny as f32;
                    let turn = rng.unit() * std::f32::consts::TAU;
                    let hand = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
                    s.centres.push((cx, cy, turn, hand));
                }
            }
            s.near = Some(Nearest::new(&s.centres, nx, ny, w, h));
        }
        let (near, centres, rng) = (s.near.as_ref().expect("made above"), &s.centres, &mut s.rng);
        let rows = s.row..(s.row + ROWS).min(self.h);
        for y in rows.clone() {
            for x in 0..self.w {
                let best = near.at(x, y);
                let (cx, cy, turn, hand) = centres[best];
                let a = hand * wrap(y as f32 - cy, h).atan2(wrap(x as f32 - cx, w)) + turn;
                let k = 1 + ((a / std::f32::consts::TAU).rem_euclid(1.0) * 3.0) as u8 % 3;
                let k = if rng.unit() < 0.06 {
                    1 + rng.below(3) as u8
                } else {
                    k
                };
                let i = y * self.w + x;
                self.kind[i] = k;
            }
        }
        s.row = rows.end;
        if s.row >= self.h {
            s.stage = Stage::Ground;
        }
    }

    /// The ground no lizard holds: granite outcrops (big, few) and shrubs (small, more).
    fn ground(&mut self, s: &mut Seeding) {
        let (w, h) = (self.w as f32, self.h as f32);
        let rng = &mut s.rng;
        // the ground no lizard holds: granite outcrops (big, few) and shrubs (small, more)
        self.ground = vec![0; self.w * self.h];
        let area = w * h;
        let blobs = [
            (OUTCROP, (area / 3800.0) as usize, 2.5, 8.0),
            (SHRUB, (area / 2500.0) as usize, 1.0, 2.4),
        ];
        for &(kind, count, r0, r1) in &blobs {
            for _ in 0..count {
                let cx = rng.unit() * w;
                let cy = rng.unit() * h;
                let r = r0 + rng.unit() * (r1 - r0);
                // a few lobes, so an outcrop is no circle
                let lobes: Vec<(f32, f32, f32)> = (0..3)
                    .map(|_| {
                        (
                            (rng.unit() - 0.5) * r,
                            (rng.unit() - 0.5) * r,
                            r * (0.5 + 0.5 * rng.unit()),
                        )
                    })
                    .collect();
                let ri = (r * 2.0).ceil() as i32 + 1;
                for dy in -ri..=ri {
                    for dx in -ri..=ri {
                        let fx = dx as f32 + 0.5 - cx.fract();
                        let fy = dy as f32 + 0.5 - cy.fract();
                        let inside = lobes
                            .iter()
                            .any(|&(lx, ly, lr)| (fx - lx).powi(2) + (fy - ly).powi(2) < lr * lr);
                        if inside {
                            let x = (cx as i32 + dx).rem_euclid(self.w as i32) as usize;
                            let y = (cy as i32 + dy).rem_euclid(self.h as i32) as usize;
                            let i = y * self.w + x;
                            self.kind[i] = BOULDER;
                            self.ground[i] = kind;
                        }
                    }
                }
            }
        }
        // the grass: where a smooth noise is low, less near the outcrops (lizards gather on rock)
        s.near_rock = self.blur(
            &self
                .ground
                .iter()
                .map(|&g| (g == OUTCROP) as u8 as f32)
                .collect::<Vec<f32>>(),
            6,
        );
        s.stage = Stage::Grass;
    }

    /// The grass: where a smooth noise is low, less near the outcrops (lizards gather on rock).
    fn grass(&mut self, s: &mut Seeding) {
        let (rng, near_rock) = (&mut s.rng, &s.near_rock);
        let salt = rng.next();
        let (w24, h24) = (self.w as f32 / 24.0, self.h as f32 / 24.0);
        let (w8, h8) = (self.w as f32 / 8.0, self.h as f32 / 8.0);
        let (broad, fine) = (
            Noise::new(salt, w24, h24),
            Noise::new(salt ^ 0xABCD, w8, h8),
        );
        let mut v: Vec<(f32, usize)> = (0..self.w * self.h)
            .filter(|&i| self.ground[i] == 0)
            .map(|i| {
                let (x, y) = ((i % self.w) as f32, (i / self.w) as f32);
                let n = 0.8 * broad.at(x / 24.0, y / 24.0) + 0.2 * fine.at(x / 8.0, y / 8.0);
                (n + 2.5 * near_rock[i], i)
            })
            .collect();
        let bare = (BARE * (self.w * self.h) as f32) as usize;
        // the `bare` lowest, ties going to the cell first in the hill (as a stable sort of them in the
        // hill's order would take them), found without sorting the rest
        if bare > 0 && bare < v.len() {
            v.select_nth_unstable_by(bare - 1, |a, b| {
                a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1))
            });
        }
        for &(_, i) in v.iter().take(bare) {
            self.ground[i] = GRASS;
            self.kind[i] = BOULDER;
        }
        s.stage = Stage::Patches;
    }

    /// A patch of rocks too small for the game to go round in would hold one colour forever: grass.
    fn patches(&mut self, s: &mut Seeding) {
        // a patch of rocks too small for the game to go round in would hold one colour forever: grass
        let mut seen = vec![false; self.w * self.h];
        for start in 0..self.w * self.h {
            if seen[start] || self.kind[start] == BOULDER {
                continue;
            }
            let mut stack = vec![start];
            let mut patch = Vec::new();
            seen[start] = true;
            while let Some(i) = stack.pop() {
                patch.push(i);
                let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let j = ((y + dy).rem_euclid(self.h as i32) as usize) * self.w
                        + (x + dx).rem_euclid(self.w as i32) as usize;
                    if !seen[j] && self.kind[j] != BOULDER {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
            if patch.len() < 400 {
                for i in patch {
                    self.ground[i] = GRASS;
                    self.kind[i] = BOULDER;
                }
            }
        }
        s.stage = Stage::Lizards;
    }

    /// Each rock's lizard: its look and its heading.
    fn lizards(&mut self, s: &mut Seeding) {
        let rng = &mut s.rng;
        for i in 0..self.w * self.h {
            self.shown[i] = self.kind[i];
            self.was[i] = self.kind[i];
            self.look[i] = rng.below(64) as u8;
            self.heading[i] = rng.unit() * std::f32::consts::TAU;
            self.since[i] = 9.0;
            self.from[i] = [0.0; 2];
        }
        self.pending.clear();
        s.stage = Stage::Done;
    }
}

/// The pinwheels' centres a cell could be nearest: those of the grid's cells round its own (a centre is
/// jittered at most 0.3 of a cell from its cell's middle, so one two cells away is never the nearest), in
/// the order they were made, so ties fall as they would among all of them.
struct Nearest {
    near: Vec<Vec<usize>>,
    grid: [usize; 2],
    size: [f32; 2],
    /// Each column's squared distance across to each centre, and each row's down (on the torus): a
    /// cell's distance to a centre is its column's and its row's, added, as it always was.
    across: Vec<f32>,
    down: Vec<f32>,
}

impl Nearest {
    fn new(centres: &[(f32, f32, f32, f32)], nx: usize, ny: usize, w: f32, h: f32) -> Self {
        let near = (0..nx * ny)
            .map(|g| {
                let (gx, gy) = ((g % nx) as isize, (g / nx) as isize);
                let mut c: Vec<usize> = (-2..=2)
                    .flat_map(|dy| (-2..=2).map(move |dx| (dx, dy)))
                    .map(|(dx, dy)| {
                        (gy + dy).rem_euclid(ny as isize) as usize * nx
                            + (gx + dx).rem_euclid(nx as isize) as usize
                    })
                    .collect();
                c.sort_unstable();
                c.dedup();
                c
            })
            .collect();
        let n = centres.len();
        let mut across = vec![0.0; w as usize * n];
        for x in 0..w as usize {
            for (c, centre) in centres.iter().enumerate() {
                let dx = wrap(x as f32 - centre.0, w);
                across[x * n + c] = dx * dx;
            }
        }
        let mut down = vec![0.0; h as usize * n];
        for y in 0..h as usize {
            for (c, centre) in centres.iter().enumerate() {
                let dy = wrap(y as f32 - centre.1, h);
                down[y * n + c] = dy * dy;
            }
        }
        Nearest {
            near,
            grid: [nx, ny],
            size: [w, h],
            across,
            down,
        }
    }

    /// The centre nearest cell (`x`, `y`), on the torus.
    fn at(&self, x: usize, y: usize) -> usize {
        let [nx, ny] = self.grid;
        let [w, h] = self.size;
        let gx = (x * nx / w as usize).min(nx - 1);
        let gy = (y * ny / h as usize).min(ny - 1);
        let (mut best, mut bd) = (0, f32::MAX);
        let n = self.across.len() / w as usize;
        let (across, down) = (&self.across[x * n..][..n], &self.down[y * n..][..n]);
        for &c in &self.near[gy * nx + gx] {
            let d = across[c] + down[c];
            if d < bd {
                bd = d;
                best = c;
            }
        }
        best
    }
}

#[inline]
fn wrap(d: f32, n: f32) -> f32 {
    d - (d / n).round() * n
}

/// Smooth value noise on a torus of `pw` x `ph` periods: its lattice's values hashed once, then read.
struct Noise {
    lattice: Vec<f32>,
    period: [i64; 2],
}

impl Noise {
    fn new(salt: u64, pw: f32, ph: f32) -> Noise {
        let (pw, ph) = (pw.round().max(1.0) as i64, ph.round().max(1.0) as i64);
        let mut lattice = Vec::with_capacity((pw * ph) as usize);
        for iy in 0..ph {
            for ix in 0..pw {
                let mut z = (ix as u64).wrapping_mul(0x9E3779B97F4A7C15)
                    ^ (iy as u64).wrapping_mul(0xC2B2AE3D27D4EB4F)
                    ^ salt;
                z ^= z >> 31;
                z = z.wrapping_mul(0xBF58476D1CE4E5B9);
                z ^= z >> 29;
                lattice.push((z >> 40) as f32 / (1u64 << 24) as f32);
            }
        }
        Noise {
            lattice,
            period: [pw, ph],
        }
    }

    fn at(&self, x: f32, y: f32) -> f32 {
        let [pw, ph] = self.period;
        let h = |ix: i64, iy: i64| -> f32 {
            self.lattice[(iy.rem_euclid(ph) * pw + ix.rem_euclid(pw)) as usize]
        };
        let (ix, iy) = (x.floor() as i64, y.floor() as i64);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let a = h(ix, iy) + (h(ix + 1, iy) - h(ix, iy)) * sx;
        let b = h(ix, iy + 1) + (h(ix + 1, iy + 1) - h(ix, iy + 1)) * sx;
        a + (b - a) * sy
    }
}
