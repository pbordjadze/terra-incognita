//! The ripple tank: a sheet of shallow water whose waves run at the speed its depth gives them, with the
//! swell coming in from a generator off one side. A cowrie shell set in the water is an island; under it a
//! dome of glass makes the water shallow round it, as an atoll's sides shoal the sea, so the swell slows
//! there and its crests bend round the island and cross behind it (the navigators' *nit in kōt*). The
//! shell itself throws the swell back, which heaps it up on the weather side (*jur in okme*).
//!
//! The water is the linear wave equation `h_tt = div(c² grad h)` on a grid of cells, stepped by leapfrog.
//! `c² = c₀² depth` (shallow water: the speed goes as the square root of the depth); a shell's cells have
//! no speed at all, so the faces against them pass nothing and it reflects. Round the edge a band of
//! cells outside the picture is held to the incoming swells (a relaxation zone): it makes them and lets
//! everything scattered leave without coming back.

/// The main swell's wavelength over deep water (cells) and period (s).
pub const LAMBDA: f32 = 14.0;
pub const PERIOD: f32 = 1.1;
/// The deep-water speed (cells a second).
pub const C0: f32 = LAMBDA / PERIOD;
/// The band of cells round the picture that makes the swell and swallows what leaves.
pub const MARGIN: usize = 22;
/// The tank's fixed step (s).
pub const DT: f32 = 1.0 / 60.0;
/// The water over the top of a shoal, as a share of the deep water's depth. (At a half, the arms bent so
/// hard that they crossed square in the lee, a waffle of cells; at two thirds they cross at a slant, in
/// curved lines, as the bird cage's are drawn.)
const SHALLOW: f32 = 0.65;
/// How hard the open water is drawn back to the bare swell each step, away from the shoals: what the
/// islands throw out fades within a few swells' run, as a real tank's shallow water damps its short waves.
const CALM: f32 = 0.008;
const CALM_BLOCK: usize = 4;
/// The most shells in the tank; another set down lifts the oldest.
pub const MAX_SHELLS: usize = 6;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 2] = ["Shallows slow the swell", "Islands throw it back"];

/// The swell's wavenumber (radians a cell) and angular frequency (radians a second).
const K: f32 = std::f32::consts::TAU / LAMBDA;
const OMEGA: f32 = std::f32::consts::TAU / PERIOD;

/// A cowrie shell: its middle (grid cells), its turn (radians), half its length (cells), and when it was
/// set down (s).
#[derive(Clone, Copy, Debug)]
pub struct Shell {
    pub at: [f32; 2],
    pub turn: f32,
    pub size: f32,
    pub born: f64,
}

impl Shell {
    /// The shoal round it: its reach (cells).
    pub fn reach(&self) -> f32 {
        self.size * 4.3
    }
    /// Where `p` lies against the shell's outline: below 1 inside.
    pub fn inside(&self, p: [f32; 2]) -> f32 {
        let (s, c) = self.turn.sin_cos();
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let u = (d[0] * c + d[1] * s) / self.size;
        let v = (-d[0] * s + d[1] * c) / (self.size * 0.64);
        (u * u + v * v).sqrt()
    }
    /// The depth of water over the shoal `r` cells from its middle, a share of the deep (1).
    fn depth_at_r(&self, r: f32) -> f32 {
        let u = ((r / self.reach() - 0.3) / 0.7).clamp(0.0, 1.0);
        SHALLOW + (1.0 - SHALLOW) * u * u * (3.0 - 2.0 * u)
    }
}

#[derive(Clone)]
pub struct Tank {
    pub nx: usize,
    pub ny: usize,
    pub h: Vec<f32>,
    pub hp: Vec<f32>,
    /// the faces' (c dt)²: to the east of each cell and to the south
    ex: Vec<f32>,
    ey: Vec<f32>,
    c2: Vec<f32>,
    /// a shell's cells (1) for the lamp, and the water's depth (a share of the deep)
    pub wall: Vec<f32>,
    pub depth: Vec<f32>,
    /// the relaxation zone: each held cell, its hold per step, and its place along each swell (radians)
    zone: Vec<(u32, f32)>,
    phase: Vec<[f32; 2]>,
    phase_for: f32,
    /// the swell's wavenumber on the grid at `phase_for` (`grid_k`, worked out once a heading)
    kg: f32,
    /// how hard a cell is drawn to still water (an island that swallows, not throws back)
    sink: Vec<f32>,
    /// how hard a cell is drawn back to the bare swell (none on a shoal), and the swell's turn along each
    /// column and down each row (a sine and cosine), so its height anywhere is two products
    calm: Vec<f32>,
    calm_blocks: Vec<f32>,
    along_x: Vec<[f32; 2]>,
    along_y: Vec<[f32; 2]>,
    pub shells: Vec<Shell>,
    /// where the trade swell runs (radians, screen axes, y down)
    pub angle: f32,
    pub on: [bool; 2],
    /// the tank's own clock (s) and the steps owed
    pub t: f64,
    owed: f32,
    dirty: bool,
}

impl Tank {
    /// A tank of `nx` by `ny` cells (the margin included), the trade swell running at `angle`.
    pub fn new(nx: usize, ny: usize, angle: f32) -> Tank {
        let n = nx * ny;
        let mut tank = Tank {
            nx,
            ny,
            h: vec![0.0; n],
            hp: vec![0.0; n],
            ex: vec![0.0; n],
            ey: vec![0.0; n],
            c2: vec![0.0; n],
            wall: vec![0.0; n],
            depth: vec![1.0; n],
            zone: Vec::new(),
            phase: Vec::new(),
            phase_for: f32::NAN,
            kg: K,
            sink: vec![0.0; n],
            calm: vec![0.0; n],
            calm_blocks: Vec::new(),
            along_x: vec![[0.0; 2]; nx],
            along_y: vec![[0.0; 2]; ny],
            shells: Vec::new(),
            angle,
            on: [true; 2],
            t: 0.0,
            owed: 0.0,
            dirty: true,
        };
        tank.make_zone();
        tank.rebuild();
        tank.fill();
        tank
    }

    /// The grid's middle (cells).
    pub fn middle(&self) -> [f32; 2] {
        [self.nx as f32 * 0.5, self.ny as f32 * 0.5]
    }

    fn make_zone(&mut self) {
        let m = MARGIN as f32;
        self.zone.clear();
        for y in 0..self.ny {
            for x in 0..self.nx {
                let dx = (m - x as f32 - 0.5)
                    .max(x as f32 + 0.5 - (self.nx as f32 - m))
                    .max(0.0);
                let dy = (m - y as f32 - 0.5)
                    .max(y as f32 + 0.5 - (self.ny as f32 - m))
                    .max(0.0);
                let d = dx.max(dy) / m;
                if d > 0.0 {
                    // held harder the further out: smooth, so the zone itself throws back little
                    let hold = (0.5 * d * d * d).min(1.0);
                    let hold = if x == 0 || y == 0 || x == self.nx - 1 || y == self.ny - 1 {
                        1.0
                    } else {
                        hold
                    };
                    self.zone.push(((y * self.nx + x) as u32, hold));
                }
            }
        }
        self.phase = vec![[0.0; 2]; self.zone.len()];
        self.phase_for = f32::NAN;
    }

    /// The swells' height at every cell (still water under them first), and a step before: the bare
    /// swell's turn along each column and down each row multiplied, as `step` makes it (no sine a cell).
    fn fill(&mut self) {
        self.refresh_phase();
        let nx = self.nx;
        let t = (self.t % (PERIOD as f64 * 80_000.0)) as f32;
        for (k, when) in [t, t - DT].into_iter().enumerate() {
            let (sw, cw) = (OMEGA * when).sin_cos();
            let out = if k == 0 { &mut self.h } else { &mut self.hp };
            for (y, row) in out.chunks_exact_mut(nx).enumerate() {
                // e^{i(a_y - wt)}
                let ay = self.along_y[y];
                let (yr, yi) = (ay[1] * cw + ay[0] * sw, ay[0] * cw - ay[1] * sw);
                for (h, ax) in row.iter_mut().zip(&self.along_x) {
                    *h = ax[1] * yi + ax[0] * yr;
                }
            }
        }
    }

    /// Each held cell's place along the swell, kept as a sine and cosine, again when the swell turns.
    fn refresh_phase(&mut self) {
        if self.angle == self.phase_for {
            return;
        }
        self.phase_for = self.angle;
        self.kg = grid_k(self.angle);
        let mid = self.middle();
        let nx = self.nx;
        let (sn, cs) = self.angle.sin_cos();
        let kg = self.kg;
        for (x, v) in self.along_x.iter_mut().enumerate() {
            let a = kg * (x as f32 + 0.5 - mid[0]) * cs;
            *v = [a.sin(), a.cos()];
        }
        for (y, v) in self.along_y.iter_mut().enumerate() {
            let a = kg * (y as f32 + 0.5 - mid[1]) * sn;
            *v = [a.sin(), a.cos()];
        }
        // each held cell's: the sum of its column's and its row's (a sine and cosine of a sum)
        for (k, &(i, _)) in self.zone.iter().enumerate() {
            let [sx, cx] = self.along_x[i as usize % nx];
            let [sy, cy] = self.along_y[i as usize / nx];
            self.phase[k] = [sx * cy + cx * sy, cx * cy - sx * sy];
        }
    }

    /// A copy of this tank with its generator set to `angle`, the new swell laid over still water round the
    /// same shells (a turn: cheaper than a new tank, whose edges are the same).
    pub fn turned(&self, angle: f32) -> Tank {
        let mut n = self.clone();
        n.angle = angle;
        n.t = 0.0;
        n.owed = 0.0;
        n.phase_for = f32::NAN;
        n.settle();
        n
    }

    /// Rebuilds the depth, the walls and the faces from the shells and the switches.
    pub fn rebuild(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        let k = (C0 * DT) * (C0 * DT);
        self.depth.fill(1.0);
        self.wall.fill(0.0);
        self.sink.fill(0.0);
        self.calm_round_shells();
        // each shell touches only the cells within its shoal's reach, and its outline only those near it
        // (its turn's sine and cosine worked out once a shell, not once a cell: a dragged shell is made
        // again every frame)
        for s in &self.shells {
            let reach = s.reach();
            let near = s.size * 1.7;
            let r = reach.max(near) + 1.0;
            let (reach2, near2) = (reach * reach, (near + 1.0) * (near + 1.0));
            let x0 = (s.at[0] - r).floor().clamp(0.0, nx as f32) as usize;
            let x1 = (s.at[0] + r).ceil().clamp(0.0, nx as f32) as usize;
            let y0 = (s.at[1] - r).floor().clamp(0.0, ny as f32) as usize;
            let y1 = (s.at[1] + r).ceil().clamp(0.0, ny as f32) as usize;
            let (sn, cs) = s.turn.sin_cos();
            let (iu, iv) = (1.0 / s.size, 1.0 / (s.size * 0.64));
            for y in y0..y1 {
                let dy = y as f32 + 0.5 - s.at[1];
                for x in x0..x1 {
                    let dx = x as f32 + 0.5 - s.at[0];
                    let d2 = dx * dx + dy * dy;
                    let i = y * nx + x;
                    if self.on[0] && d2 < reach2 {
                        self.depth[i] = self.depth[i].min(s.depth_at_r(d2.sqrt()));
                    }
                    if d2 >= near2 {
                        continue;
                    }
                    // where the cell lies against the outline (`Shell::inside`)
                    let u = (dx * cs + dy * sn) * iu;
                    let v = (-dx * sn + dy * cs) * iv;
                    let e = (u * u + v * v).sqrt();
                    // the lamp's shadow edge, soft over a cell; the wall itself where it is whole
                    let w = ((1.08 - e) * s.size * 0.5).clamp(0.0, 1.0);
                    self.wall[i] = self.wall[i].max(w);
                    if !self.on[1] && e < 1.6 {
                        // an island that swallows the swell: drawn gently to still water, deeper inside
                        let u = ((1.6 - e) / 0.6).clamp(0.0, 1.0);
                        self.sink[i] = self.sink[i].max(0.12 * u * u);
                    }
                }
            }
        }
        // each cell's (c dt)²: none in a wall, when the islands throw the swell back
        let reflect = self.on[1];
        for i in 0..nx * ny {
            let solid = self.wall[i] >= 1.0;
            self.c2[i] = if solid && reflect {
                0.0
            } else {
                k * self.depth[i]
            };
            // inside a shell there is no water: it is all sunk, every step
            if solid {
                self.sink[i] = 1.0;
            }
        }
        // the faces: the harmonic mean of the two cells' speeds (nothing passes a wall)
        for y in 0..ny {
            for x in 0..nx {
                let i = y * nx + x;
                let a = self.c2[i];
                self.ex[i] = if x + 1 < nx {
                    face(a, self.c2[i + 1])
                } else {
                    0.0
                };
                self.ey[i] = if y + 1 < ny {
                    face(a, self.c2[i + nx])
                } else {
                    0.0
                };
            }
        }
        self.dirty = false;
    }

    /// The open water's calm: none on a shoal, rising just beyond it, and little in a wedge behind each
    /// island, where the swell's two bent arms cross, so the crossing runs on in the lee and nowhere else.
    /// (Worked out on a grid of blocks `CALM_BLOCK` cells a side and spread smoothly over the cells: it
    /// changes only over a shoal's reach, and a shell dragged makes it again every frame.)
    fn calm_round_shells(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        let b = CALM_BLOCK;
        let (bx, by) = (nx / b + 2, ny / b + 2);
        self.calm_blocks.clear();
        self.calm_blocks.resize(bx * by, CALM);
        let (sn, cs) = self.angle.sin_cos();
        let smooth = |u: f32| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        for s in &self.shells {
            let reach = s.reach();
            let (inv, near) = (1.0 / reach, (1.6 * reach) * (1.6 * reach));
            for (k, c) in self.calm_blocks.iter_mut().enumerate() {
                let dx = ((k % bx) * b) as f32 - s.at[0];
                let dy = ((k / bx) * b) as f32 - s.at[1];
                let along = (dx * cs + dy * sn) * inv;
                let across = (dy * cs - dx * sn).abs() * inv;
                let d2 = dx * dx + dy * dy;
                let in_lee = along > 0.0 && along < 3.5 && across < 1.6;
                if d2 >= near && !in_lee {
                    continue;
                }
                let round = smooth((d2.sqrt() * inv - 1.0) / 0.6);
                let lee = if in_lee {
                    (1.0 - smooth((across - 1.0) / 0.6)) * (1.0 - along / 3.5)
                } else {
                    0.0
                };
                *c = c.min(CALM * round * (1.0 - 0.85 * lee));
            }
        }
        // each cell: between the four blocks round it
        let f = 1.0 / b as f32;
        for y in 0..ny {
            let (j, v) = (y / b, (y % b) as f32 * f);
            let (r0, r1) = (
                &self.calm_blocks[j * bx..],
                &self.calm_blocks[(j + 1) * bx..],
            );
            for (x, c) in self.calm[y * nx..(y + 1) * nx].iter_mut().enumerate() {
                let (i, u) = (x / b, (x % b) as f32 * f);
                let top = r0[i] + (r0[i + 1] - r0[i]) * u;
                let bottom = r1[i] + (r1[i + 1] - r1[i]) * u;
                *c = top + (bottom - top) * v;
            }
        }
    }

    /// Asks for the depth and walls to be made again (a shell moved, a switch turned).
    pub fn touch(&mut self) {
        self.dirty = true;
    }

    /// Runs the tank on by `dt` seconds (in fixed steps, at most `cap` of them).
    pub fn run(&mut self, dt: f32, cap: u32) {
        if self.dirty {
            self.rebuild();
        }
        self.refresh_phase();
        self.owed = (self.owed + dt).min(DT * cap as f32);
        while self.owed >= DT * 0.999 {
            self.owed -= DT;
            self.step();
        }
    }

    fn step(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        let damp = 0.00004;
        // the water: leapfrog, the faces' speeds carrying each cell's lean toward its neighbours
        // (a row at a time, in slices of one length, so the loop runs without bounds checks)
        let h = &self.h;
        // the bare swell's turn at the step's end: e^{i(a_y - wt)} down each row, times e^{i a_x} along it
        let t1 = ((self.t + DT as f64) % (PERIOD as f64 * 80_000.0)) as f32;
        let (s1, c1) = (OMEGA * t1).sin_cos();
        for y in 1..ny - 1 {
            let r = y * nx;
            let (up, mid, down) = (&h[r - nx..r], &h[r..r + nx], &h[r + nx..r + 2 * nx]);
            let (ex, ey, eu) = (
                &self.ex[r..r + nx],
                &self.ey[r..r + nx],
                &self.ey[r - nx..r],
            );
            let sink = &self.sink[r..r + nx];
            let calm = &self.calm[r..r + nx];
            let ax = &self.along_x[..nx];
            // e^{i(a_y - wt)}
            let ay = self.along_y[y];
            let (yr, yi) = (ay[1] * c1 + ay[0] * s1, ay[0] * c1 - ay[1] * s1);
            let hp = &mut self.hp[r..r + nx];
            for x in 1..nx - 1 {
                let c = mid[x];
                let lap = ex[x] * (mid[x + 1] - c)
                    + ex[x - 1] * (mid[x - 1] - c)
                    + ey[x] * (down[x] - c)
                    + eu[x] * (up[x] - c);
                let mut next = (2.0 - damp) * c - (1.0 - damp) * hp[x] + lap;
                let bare = ax[x][1] * yi + ax[x][0] * yr;
                next += (bare - next) * calm[x];
                // (a shell's own cells are wholly sunk: no water in them)
                hp[x] = next * (1.0 - sink[x]);
            }
        }
        std::mem::swap(&mut self.h, &mut self.hp);
        self.t += DT as f64;
        // the zone: each held cell drawn toward the incoming swell (its clock kept within a day, so an f32
        // still tells the phase)
        let t = (self.t % (PERIOD as f64 * 80_000.0)) as f32;
        let (s0, c0) = (OMEGA * t).sin_cos();
        for (k, &(i, hold)) in self.zone.iter().enumerate() {
            let p = self.phase[k];
            // sin(a - wt) = sin a cos wt - cos a sin wt
            let inc = p[0] * c0 - p[1] * s0;
            let i = i as usize;
            self.h[i] += (inc - self.h[i]) * hold;
        }
        // nothing grows without end, whatever the water was given
        if !self.h[nx * (ny / 2) + nx / 2].is_finite() {
            self.fill();
        }
    }

    /// The water's height at `p` (grid cells), between cells.
    pub fn at(&self, p: [f32; 2]) -> f32 {
        let x = (p[0] - 0.5).clamp(0.0, self.nx as f32 - 1.001);
        let y = (p[1] - 0.5).clamp(0.0, self.ny as f32 - 1.001);
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let g = |i: usize, j: usize| self.h[j * self.nx + i];
        let a = g(i, j) * (1.0 - fx) + g(i + 1, j) * fx;
        let b = g(i, j + 1) * (1.0 - fx) + g(i + 1, j + 1) * fx;
        a * (1.0 - fy) + b * fy
    }

    /// The depth (a share of the deep) at `p`, from the shells themselves (smooth, for the rays).
    pub fn depth_at(&self, p: [f32; 2]) -> f32 {
        if !self.on[0] {
            return 1.0;
        }
        self.shells
            .iter()
            .map(|s| s.depth_at_r((p[0] - s.at[0]).hypot(p[1] - s.at[1])))
            .fold(1.0, f32::min)
    }

    /// Whether `p` is inside a shell.
    pub fn in_shell(&self, p: [f32; 2]) -> Option<usize> {
        self.shells.iter().position(|s| s.inside(p) < 1.0)
    }

    /// Sets a shell down at `p` (the oldest lifted if the tank is full).
    pub fn set_down(&mut self, p: [f32; 2], size: f32, turn: f32, t: f64) {
        if self.shells.len() >= MAX_SHELLS {
            self.shells.remove(0);
        }
        self.shells.push(Shell {
            at: p,
            turn,
            size,
            born: t,
        });
        self.touch();
    }

    /// Lifts shell `i` out.
    pub fn lift(&mut self, i: usize) -> Option<Shell> {
        if i >= self.shells.len() {
            return None;
        }
        self.touch();
        let s = self.shells.remove(i);
        // the water closes over where it stood: the still cells inside it and the steep rim round them
        // smoothed into their neighbours, so the hole leaves a swell's ripple and not the grid's own
        // short, square-fronted wrinkles
        let r = s.size * 1.8;
        for _ in 0..6 {
            soften(&mut self.h, self.nx, self.ny, s.at, r);
            soften(&mut self.hp, self.nx, self.ny, s.at, r);
        }
        Some(s)
    }

    /// Starts the water again from the swells alone (a restore, a resize).
    pub fn settle(&mut self) {
        self.rebuild();
        self.fill();
    }
}

/// The swell's wavenumber on the grid (radians a cell) running at `angle`: the leapfrog's own, a shade
/// longer than the sea's `K`, so the swell the edges make is the swell the water carries and the far
/// edges take it in without throwing any back.
fn grid_k(angle: f32) -> f32 {
    let (sn, cs) = angle.sin_cos();
    let want = ((OMEGA * DT * 0.5).sin() / (C0 * DT)).powi(2);
    let have = |k: f32| (k * cs * 0.5).sin().powi(2) + (k * sn * 0.5).sin().powi(2);
    let (mut lo, mut hi) = (K * 0.8, K * 1.2);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if have(mid) < want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// One pass of 1-4-1 smoothing over the cells within `r` of `at`, stronger nearer the middle.
fn soften(h: &mut [f32], nx: usize, ny: usize, at: [f32; 2], r: f32) {
    let x0 = (at[0] - r).floor().clamp(1.0, nx as f32 - 2.0) as usize;
    let x1 = (at[0] + r).ceil().clamp(1.0, nx as f32 - 2.0) as usize;
    let y0 = (at[1] - r).floor().clamp(1.0, ny as f32 - 2.0) as usize;
    let y1 = (at[1] + r).ceil().clamp(1.0, ny as f32 - 2.0) as usize;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f32 + 0.5 - at[0]).hypot(y as f32 + 0.5 - at[1]) / r).min(1.0);
            let w = 1.0 - d * d;
            if w <= 0.0 {
                continue;
            }
            let i = y * nx + x;
            let mean = 0.25 * (h[i - 1] + h[i + 1] + h[i - nx] + h[i + nx]);
            h[i] += (mean - h[i]) * w * 0.8;
        }
    }
}

/// A face's (c dt)² from its two cells': their harmonic mean, nothing at a wall.
fn face(a: f32, b: f32) -> f32 {
    if a <= 0.0 || b <= 0.0 {
        0.0
    } else {
        2.0 * a * b / (a + b)
    }
}

/// A ray of the swell (an orthogonal to its crests) from `from` along `angle`, bending toward the slower,
/// shallower water as Snell's law has it, until it leaves `bounds` (cells: x0, y0, x1, y1) or meets a shell.
/// Points every `every` cells along it.
pub fn ray(
    tank: &Tank,
    from: [f32; 2],
    angle: f32,
    bounds: [f32; 4],
    every: f32,
    out: &mut Vec<[f32; 2]>,
) {
    out.clear();
    let mut p = from;
    let mut a = angle;
    let ds = 0.5;
    let mut gone = 0.0;
    let speed = |q: [f32; 2]| tank.depth_at(q).sqrt();
    for _ in 0..4000 {
        if gone <= 0.0 {
            out.push(p);
            gone += every;
        }
        let c = speed(p);
        let e = 0.75;
        let gx = (speed([p[0] + e, p[1]]) - speed([p[0] - e, p[1]])) / (2.0 * e);
        let gy = (speed([p[0], p[1] + e]) - speed([p[0], p[1] - e])) / (2.0 * e);
        let (sn, cs) = a.sin_cos();
        // the ray turns toward the slower side: dθ/ds = (∂c/∂x sinθ - ∂c/∂y cosθ) / c
        a += ds * (gx * sn - gy * cs) / c.max(0.05);
        p = [p[0] + ds * cs, p[1] + ds * sn];
        gone -= ds;
        if p[0] < bounds[0] || p[1] < bounds[1] || p[0] > bounds[2] || p[1] > bounds[3] {
            break;
        }
        if tank.in_shell(p).is_some() {
            break;
        }
    }
}
