//! The grass, and the fire running through it: a grid of cells over the savanna ahead of the kite (each a
//! cell of grass with its fuel, burning, or black), the fire passing from cell to cell faster downwind, the
//! wind blowing at the kite so the head of the fire runs at it. Grass is thicker and thinner in lumps;
//! creeks and tracks are bare and stop a fire, unless a kite carries it across (`birds.rs`). A burning
//! cell's flames stand as tall as its fuel lets them: thin grass burns low enough to fly over, thick grass
//! burns taller than a kite flies.
//!
//! The world is in metres: `x` across (0 the middle), `z` forward (the way the kite flies). Rows are made
//! as the kite comes to them, from the seed alone, and dropped behind it.

use crate::rng::{hash, lumps, Rng};

/// A cell's side (m), the cells across, and the rows kept (from a little behind the camera to the haze).
pub const CELL: f64 = 1.5;
pub const COLS: usize = 76;
pub const ROWS: usize = 120;
/// metres kept behind the kite (the camera stands this far back, and the screen's foot a little nearer)
pub const BEHIND: f64 = 20.0;
/// across, the cells reach this far either side (m)
pub const HALF: f64 = CELL * COLS as f64 / 2.0;

/// The fire's rules, as the switches turn them.
pub const RULES: [&str; 3] = [
    "Wind drives the fire",
    "Kites carry fire",
    "Fire flushes prey",
];
pub const WIND: usize = 0;
pub const CARRY: usize = 1;
pub const FLUSH: usize = 2;

/// How tall flames stand (m) in a cell of full fuel at full heat, and the height a kite flies at.
pub const FLAME_MAX: f64 = 2.8;
pub const KITE_UP: f64 = 1.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Grass,
    /// burning: its heat (0..1) and seconds alight
    Burning {
        heat: f32,
        age: f32,
    },
    /// burnt: seconds since, while the embers die
    Black {
        age: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    /// grass load, 0 bare .. 1 thick
    pub fuel: f32,
    pub state: State,
    /// a small colour of its own, so the grass isn't one paint
    pub tone: f32,
}

impl Cell {
    /// How tall its flames are now (m).
    pub fn flame(&self) -> f64 {
        match self.state {
            State::Burning { heat, .. } => FLAME_MAX * (self.fuel * heat) as f64,
            _ => 0.0,
        }
    }
}

/// Something the fire did that the picture and the sound hear.
#[derive(Clone, Copy, Debug)]
pub enum Happened {
    /// a cell caught (where), so the crackle can rise
    Caught { x: f64, z: f64 },
}

#[derive(Clone)]
pub struct Fire {
    cells: Vec<Cell>,
    /// the lowest row kept
    pub row0: i64,
    seed: u64,
    rng: Rng,
    /// the next row a head fire is lit along, and how far apart they come
    next_front: i64,
    pub on: [bool; 3],
    /// seconds of fire simulated, and the spread's step left over
    pub t: f64,
    acc: f64,
    pub caught: u32,
    /// how far into the run the world is (m), which brings fronts closer together
    pub far: f64,
}

/// Seconds a step of the fire.
const STEP: f64 = 0.1;

impl Fire {
    pub fn new(seed: u64, kite_z: f64) -> Fire {
        let row0 = ((kite_z - BEHIND) / CELL).floor() as i64;
        let mut f = Fire {
            cells: vec![
                Cell {
                    fuel: 0.0,
                    state: State::Grass,
                    tone: 0.0,
                };
                COLS * ROWS
            ],
            row0,
            seed,
            rng: Rng::new(seed ^ 0xF12E),
            next_front: row0 + 34,
            on: [true; 3],
            t: 0.0,
            acc: 0.0,
            caught: 0,
            far: 0.0,
        };
        for r in row0..row0 + ROWS as i64 {
            f.make_row(r);
        }
        f
    }

    fn slot(&self, r: i64, c: usize) -> usize {
        (r.rem_euclid(ROWS as i64) as usize) * COLS + c
    }

    /// The row of `z` and the column of `x`, if kept.
    pub fn at(&self, x: f64, z: f64) -> Option<(i64, usize)> {
        let r = (z / CELL).floor() as i64;
        let c = ((x + HALF) / CELL).floor();
        if r < self.row0 || r >= self.row0 + ROWS as i64 || !(0.0..COLS as f64).contains(&c) {
            return None;
        }
        Some((r, c as usize))
    }

    pub fn cell(&self, r: i64, c: usize) -> &Cell {
        &self.cells[self.slot(r, c)]
    }

    pub fn cell_at(&self, x: f64, z: f64) -> Option<&Cell> {
        self.at(x, z).map(|(r, c)| self.cell(r, c))
    }

    /// The middle of a cell (m).
    pub fn centre(r: i64, c: usize) -> [f64; 2] {
        [(c as f64 + 0.5) * CELL - HALF, (r as f64 + 0.5) * CELL]
    }

    /// The grass of a new row, from the seed: lumps of thick and thin, bare creeks and tracks, and now and
    /// then a head fire lit along it, or a spot fire.
    fn make_row(&mut self, r: i64) {
        let z = (r as f64 + 0.5) * CELL;
        let s = self.seed;
        // a creek winds across every so often; a track runs straight across more rarely
        let creek_band = (z / 140.0).floor();
        let creek_on = hash(creek_band as i64, 7, s) < 0.55;
        let creek_z = (creek_band + 0.25 + 0.5 * hash(creek_band as i64, 8, s)) * 140.0;
        let track_band = (z / 230.0).floor();
        let track_z = (track_band + 0.2 + 0.6 * hash(track_band as i64, 9, s)) * 230.0;
        for c in 0..COLS {
            let x = (c as f64 + 0.5) * CELL - HALF;
            let big = lumps(x, z, 14.0, s);
            let small = lumps(x, z, 4.5, s ^ 0x55);
            let mut fuel = (big * 0.8 + small * 0.5 - 0.12).clamp(0.0, 1.0);
            // bare patches: sand, rock, termite-mound ground
            if small < 0.24 && big < 0.5 {
                fuel = 0.0;
            }
            if creek_on {
                let wander = (x / 23.0 + creek_band).sin() * 9.0 + (x / 7.0).cos() * 2.0;
                if (z - (creek_z + wander)).abs() < 1.6 {
                    fuel = 0.0;
                }
            }
            if (z - track_z).abs() < 1.1 {
                fuel = 0.0;
            }
            // thin grass in winding strips along the way (sandy drainage lines, animal pads): the low
            // flames there leave a way through any front, a different way every stretch
            let d = (x - corridor(z, s)).abs();
            if d < 1.5 {
                fuel = fuel.min(0.3 + d * 0.1);
            }
            let i = self.slot(r, c);
            self.cells[i] = Cell {
                fuel: fuel as f32,
                state: State::Grass,
                tone: hash(r, c as i64, s ^ 0x70E) as f32,
            };
        }
        if r >= self.next_front {
            self.light_front(r);
            // fronts come closer together the further the run goes
            let gap = (46.0 - self.far / 80.0).max(24.0) + 26.0 * self.rng.unit();
            self.next_front = r + (gap / CELL) as i64;
        } else if self.rng.unit() < 0.08 + (self.far / 20000.0).min(0.06) {
            let c = self.rng.below(COLS);
            self.light(r, c);
        }
    }

    /// A head fire lit along a row, broken where the grass is bare or thin.
    fn light_front(&mut self, r: i64) {
        let from = self.rng.below(COLS / 4);
        let to = COLS - self.rng.below(COLS / 4);
        for c in from..to {
            if self.rng.unit() < 0.85 {
                self.light(r, c);
            }
        }
    }

    /// Sets a cell alight, if it has grass to burn.
    /// A burning stick dropped at (x, z): it lands where the grass is thick (the kites choose such
    /// places; how thick is drawn) and lights the cell and those either side of it.
    pub fn drop(&mut self, x: f64, z: f64) -> bool {
        let Some((r, c)) = self.at(x, z) else {
            return false;
        };
        let mut took = false;
        for dc in -1i64..=1 {
            let cc = c as i64 + dc;
            if cc < 0 || cc >= COLS as i64 || r < self.row0 || r >= self.row0 + ROWS as i64 {
                continue;
            }
            let i = self.slot(r, cc as usize);
            if self.cells[i].state == State::Grass {
                self.cells[i].fuel = self.cells[i].fuel.max(0.75);
            }
            took |= self.light(r, cc as usize);
        }
        took
    }

    pub fn light(&mut self, r: i64, c: usize) -> bool {
        if r < self.row0 || r >= self.row0 + ROWS as i64 || c >= COLS {
            return false;
        }
        let i = self.slot(r, c);
        let cell = &mut self.cells[i];
        if cell.state == State::Grass && cell.fuel > 0.08 {
            cell.state = State::Burning {
                heat: 0.15,
                age: 0.0,
            };
            return true;
        }
        false
    }

    /// Keeps the rows from a little behind `kite_z` to the haze ahead.
    pub fn follow(&mut self, kite_z: f64) {
        let want = ((kite_z - BEHIND) / CELL).floor() as i64;
        let mut n = 0;
        while self.row0 < want && n < ROWS {
            let new = self.row0 + ROWS as i64;
            self.row0 += 1;
            self.make_row(new);
            n += 1;
        }
        if self.row0 < want {
            // a jump past the whole grid (a clock leap): start the grid afresh there
            self.row0 = want;
            for r in want..want + ROWS as i64 {
                self.make_row(r);
            }
        }
    }

    /// Runs the fire for `dt` seconds; what caught goes in `out`.
    pub fn run(&mut self, dt: f64, out: &mut Vec<Happened>) {
        self.acc = (self.acc + dt.clamp(0.0, 0.5)).min(1.0);
        while self.acc >= STEP {
            self.acc -= STEP;
            self.t += STEP;
            self.spread(out);
        }
    }

    fn spread(&mut self, out: &mut Vec<Happened>) {
        let mut lit: Vec<(i64, usize)> = Vec::new();
        for r in self.row0..self.row0 + ROWS as i64 {
            for c in 0..COLS {
                let i = self.slot(r, c);
                match self.cells[i].state {
                    State::Burning { heat, age } => self.burn(r, c, heat, age, &mut lit),
                    State::Black { age } => {
                        self.cells[i].state = State::Black {
                            age: (age + STEP as f32).min(600.0),
                        };
                    }
                    State::Grass => {}
                }
            }
        }
        for (r, c) in lit {
            if self.light(r, c) {
                self.caught = self.caught.wrapping_add(1);
                let p = Fire::centre(r, c);
                out.push(Happened::Caught { x: p[0], z: p[1] });
            }
        }
    }

    /// A burning cell's step: it flares up in half a second, burns as long as its fuel lasts and dies down,
    /// and may catch its neighbours, downwind most.
    fn burn(&mut self, r: i64, c: usize, heat: f32, age: f32, lit: &mut Vec<(i64, usize)>) {
        let i = self.slot(r, c);
        let fuel = self.cells[i].fuel;
        let age = age + STEP as f32;
        let life = 1.0 + 2.2 * fuel;
        let heat = if age < 0.5 {
            (heat + 0.35).min(1.0)
        } else if age > life {
            heat - 0.22
        } else {
            heat
        };
        self.cells[i].state = if heat <= 0.0 {
            State::Black { age: 0.0 }
        } else {
            State::Burning { heat, age }
        };
        // chance a second of catching a neighbour, for full fuel: downwind (toward the kite, lower rows),
        // across, upwind; with no wind, the same all round and slower
        let (down, side, up) = if self.on[WIND] {
            (0.95, 0.26, 0.07)
        } else {
            (0.2, 0.2, 0.2)
        };
        let h = (heat * (0.55 + 0.45 * fuel)) as f64;
        for (dr, dc) in NEIGHBOURS {
            let rate = match dr {
                -1 => down,
                0 => side,
                _ => up,
            };
            let (rr, cc) = (r + dr, c as i64 + dc);
            if rr < self.row0 || rr >= self.row0 + ROWS as i64 || !(0..COLS as i64).contains(&cc) {
                continue;
            }
            let n = self.cells[self.slot(rr, cc as usize)];
            if n.state != State::Grass || n.fuel <= 0.08 {
                continue;
            }
            let diag = if dc != 0 && dr != 0 { 0.6 } else { 1.0 };
            let p = rate * diag * h * (0.4 + 0.6 * n.fuel as f64) * STEP;
            if self.rng.unit() < p {
                lit.push((rr, cc as usize));
            }
        }
    }

    /// The tallest flame under a kite's wings at `x`, `z` (m), and how near the nearest tall flame is.
    pub fn under(&self, x: f64, z: f64, span: f64) -> (f64, f64) {
        let mut tallest: f64 = 0.0;
        let mut nearest = f64::INFINITY;
        let reach = span + 3.0 * CELL;
        let (c0, c1) = (
            ((x - reach + HALF) / CELL).floor() as i64,
            ((x + reach + HALF) / CELL).floor() as i64,
        );
        let (r0, r1) = (
            ((z - reach) / CELL).floor() as i64,
            ((z + reach) / CELL).floor() as i64,
        );
        for r in r0.max(self.row0)..=r1.min(self.row0 + ROWS as i64 - 1) {
            for c in c0.max(0)..=c1.min(COLS as i64 - 1) {
                let cell = self.cell(r, c as usize);
                let f = cell.flame();
                if f <= KITE_UP {
                    continue;
                }
                let p = Fire::centre(r, c as usize);
                // the gap between the kite's wings and the cell's flames
                let dx = ((p[0] - x).abs() - span * 0.5 - CELL * 0.45).max(0.0);
                let dz = ((p[1] - z).abs() - 0.35 - CELL * 0.45).max(0.0);
                let d = (dx * dx + dz * dz).sqrt();
                if d <= 0.0 {
                    tallest = tallest.max(f);
                }
                nearest = nearest.min(d);
            }
        }
        (tallest, nearest)
    }

    /// How much is burning near `z` (0..1 a row's worth), for the roar.
    pub fn burning_near(&self, z: f64, x: f64) -> f64 {
        let mut sum = 0.0;
        for dz in 0..16 {
            let zz = z + dz as f64 * CELL;
            for dx in -12i64..=12 {
                if let Some(c) = self.cell_at(x + dx as f64 * CELL, zz) {
                    if let State::Burning { heat, .. } = c.state {
                        sum += (heat * c.fuel) as f64 / (1.0 + dz as f64 * 0.3);
                    }
                }
            }
        }
        (sum / 12.0).min(1.0)
    }
}

/// Where across the thin strip runs at `z` (m): wandering a little, re-placed every 110 m.
pub fn corridor(z: f64, seed: u64) -> f64 {
    let band = (z / 110.0).floor() as i64;
    let u = z / 110.0 - band as f64;
    // each band's strip eases from the last band's place to its own over the first third
    let here = (hash(band, 31, seed) - 0.5) * 8.0;
    let before = (hash(band - 1, 31, seed) - 0.5) * 8.0;
    let w = (u / 0.33).min(1.0);
    let w = w * w * (3.0 - 2.0 * w);
    before + (here - before) * w + (z / 13.0).sin() * 0.6
}

const NEIGHBOURS: [(i64, i64); 8] = [
    (-1, 0),
    (-1, -1),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, 0),
    (1, -1),
    (1, 1),
];
