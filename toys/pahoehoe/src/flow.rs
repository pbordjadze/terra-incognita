//! The lava: pāhoehoe advancing by toes (Hon, Kauahikaua and others, 1994; the measurements made at
//! Kalapana in 1990, `SOURCES.md`). A toe is a bud of fluid lava pushed out through the crust; it grows,
//! its skin chills from yellow through red to black in a minute and a half or so, and once the skin is strong enough
//! it stops. The lava still coming in builds pressure under the crust until it breaks out again, nearest
//! the front where the crust is youngest and thinnest (crust thickens as the square root of its age), and a
//! new toe buds. Water on a toe chills it at once; where toes reach the sea they quench (`coast.rs`).
//!
//! Units are points on the screen, one point a centimetre of ground; time is the toy's, which runs `CLOCK`
//! times faster than the measured cooling.

use crate::coast::Coast;

/// The rules, as the sheet shows them (`Toy::switches`).
pub const RULES: [&str; 3] = [
    "A crust chills on the lava",
    "Pressure breaks out new toes",
    "The sea quenches the lava",
];
pub const CRUST: usize = 0;
pub const BREAKOUT: usize = 1;
pub const SEA: usize = 2;

/// The toy's seconds are this many seconds of the measured cooling.
pub const CLOCK: f32 = 8.0;
/// A grid cell, points.
pub const CELL: f32 = 5.0;
/// Toes alive at once at most (the coldest are baked into the ground before this).
pub const MAX_TOES: usize = 260;
/// Lava coming in, in breakouts a second's worth of pressure (tuned to about one toe a second).
const SUPPLY: f32 = 3.2;

/// Surface temperature (°C) of a pāhoehoe toe by the age of its skin in seconds: the measured run of
/// 3 May 1990 (USGS OFR 93-342A, appendix F, radiometer) from 47 s on; before that, from the lava's
/// eruption temperature (about 1150 °C), drawn.
const COOLING: [(f32, f32); 10] = [
    (0.0, 1150.0),
    (3.0, 1090.0),
    (12.0, 1010.0),
    (25.0, 935.0),
    (47.0, 875.0),
    (61.0, 782.0),
    (90.0, 648.0),
    (151.0, 588.0),
    (360.0, 500.0),
    (1e6, 400.0),
];

pub fn temperature(age_real: f32) -> f32 {
    let a = age_real.max(0.0);
    for w in COOLING.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if a <= t1 {
            let u = ((a - t0) / (t1 - t0)).clamp(0.0, 1.0);
            return c0 + (c1 - c0) * u;
        }
    }
    400.0
}

#[derive(Clone, Debug)]
pub struct Toe {
    pub id: u32,
    pub root: [f32; 2],
    pub tip: [f32; 2],
    pub dir: [f32; 2],
    pub r: f32,
    pub r_max: f32,
    pub len_max: f32,
    pub born: f32,
    /// when it stopped growing (None: still growing)
    pub stalled: Option<f32>,
    pub grow_left: f32,
    pub speed: f32,
    /// seconds of skin age added by water or the sea
    pub chill: f32,
    pub in_sea: bool,
    /// steam it has given off at the sea, so it doesn't steam for ever
    pub steamed: f32,
}

impl Toe {
    pub fn growing(&self) -> bool {
        self.stalled.is_none()
    }
    /// The skin's age (the toy's seconds) of the body, the half nearer the tip and the bud.
    pub fn ages(&self, t: f32, crust: bool) -> [f32; 3] {
        if !crust {
            return [2.0, 1.0, 0.0];
        }
        let life = t - self.born;
        // a toe still growing stretches its skin and keeps hot lava at the surface (OFR 93-342A)
        let body = if self.growing() { life * 0.55 } else { life };
        let bud = match self.stalled {
            None => 0.0,
            Some(s) => t - s,
        };
        let mid = (body * 0.5).max(bud);
        [body + self.chill, mid + self.chill, bud + self.chill]
    }
    pub fn dist(&self, p: [f32; 2]) -> f32 {
        seg_dist(p, self.root, self.tip) - self.r
    }
}

pub fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-6);
    let h = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0);
    let d = [p[0] - a[0] - ab[0] * h, p[1] - a[1] - ab[1] * h];
    (d[0] * d[0] + d[1] * d[1]).sqrt()
}

/// A crack in the crust: the finger's, or an inflation cleft opening as a lobe swells. Glowing lava shows
/// in it, then chills.
#[derive(Clone, Debug)]
pub struct Crack {
    pub pts: [[f32; 2]; 5],
    pub born: f32,
    pub width: f32,
    /// a crack in old, cold ground shows no glow
    pub dry: bool,
}

/// A drop of water from the finger: a dark wet spot that dries.
#[derive(Clone, Debug)]
pub struct Drip {
    pub at: [f32; 2],
    pub born: f32,
    pub r: f32,
}

/// Something the sound should strike, from the lava.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a toe broke out (its size, 0 small .. 1 big; at x 0..1 across; the finger's)
    Breakout { size: f32, x: f32, touch: bool },
    /// a crack opened (dry: in cold ground)
    Crack { x: f32, dry: bool },
    /// water met hot lava (how hot, 0..1)
    Sizzle { x: f32, heat: f32 },
    /// a piece of the delta fell into the sea
    Collapse { x: f32 },
}

/// Who covers a cell and since when.
#[derive(Clone, Copy, Default)]
struct Cover {
    owner: u32,
    since: f32,
}

pub struct Flow {
    pub w: f32,
    pub h: f32,
    gw: usize,
    gh: usize,
    grid: Vec<Cover>,
    pub toes: Vec<Toe>,
    /// toes cold enough to lay into the ground for good (`stencil.rs` bakes and empties this)
    pub bake: Vec<Toe>,
    /// lobes gone cold on top whose cores are still molten: the sheet's core stays liquid for days under
    /// its crust (OFR 93-342A), so pressure can break out of them too
    cores: Vec<Toe>,
    pub cracks: Vec<Crack>,
    pub drips: Vec<Drip>,
    pub events: Vec<Event>,
    pub coast: Coast,
    pub on: [bool; 3],
    pub t: f32,
    pressure: f32,
    next_id: u32,
    seed: u32,
    cleft_wait: f32,
}

impl Flow {
    pub fn new(w: f32, h: f32, seed: u32) -> Flow {
        let w = w.max(CELL * 4.0);
        let h = h.max(CELL * 4.0);
        let gw = (w / CELL).ceil() as usize + 1;
        let gh = (h / CELL).ceil() as usize + 1;
        Flow {
            w,
            h,
            gw,
            gh,
            grid: vec![Cover::default(); gw * gh],
            toes: Vec::with_capacity(MAX_TOES + 8),
            bake: Vec::new(),
            cores: Vec::with_capacity(320),
            cracks: Vec::new(),
            drips: Vec::new(),
            events: Vec::new(),
            coast: Coast::new(w, h, seed ^ 0x5EA),
            on: [true; 3],
            t: 0.0,
            pressure: 0.6,
            next_id: 1,
            seed: seed | 1,
            cleft_wait: 2.0,
        }
    }

    pub fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn cell(&self, p: [f32; 2]) -> Option<usize> {
        if p[0] < 0.0 || p[1] < 0.0 {
            return None;
        }
        let (x, y) = ((p[0] / CELL) as usize, (p[1] / CELL) as usize);
        (x < self.gw && y < self.gh).then(|| y * self.gw + x)
    }

    /// Covered by lava (any age)?
    /// The middle of the gone-cold toe nearest `p` on land: crust a finger can break (for the plans).
    pub fn cold_near(&self, p: [f32; 2]) -> Option<[f32; 2]> {
        self.cores
            .iter()
            .filter(|c| !self.coast.in_sea(c.tip) && c.r > 8.0)
            .map(|c| [(c.root[0] + c.tip[0]) * 0.5, (c.root[1] + c.tip[1]) * 0.5])
            .filter(|m| !self.toes.iter().any(|t| t.dist(*m) < 30.0))
            .min_by(|a, b| {
                let da = (a[0] - p[0]).powi(2) + (a[1] - p[1]).powi(2);
                let db = (b[0] - p[0]).powi(2) + (b[1] - p[1]).powi(2);
                da.total_cmp(&db)
            })
    }

    pub fn covered(&self, p: [f32; 2]) -> bool {
        self.cell(p).is_some_and(|i| self.grid[i].owner != 0)
    }

    /// How open the ground at `p` is to a toe that isn't `own`: 1 bare or old crust, 0 young lava, the
    /// screen's edge or the sea (where the sea rule holds, the sea is open: lava runs into it).
    fn open(&self, p: [f32; 2], own: u32) -> f32 {
        if p[0] < 2.0 || p[0] > self.w - 2.0 || p[1] < 0.0 {
            return 0.0;
        }
        if p[1] > self.h + 30.0 {
            return 0.0;
        }
        match self.cell(p) {
            None => 1.0,
            Some(i) => {
                let c = self.grid[i];
                if c.owner == 0 || c.owner == own {
                    1.0
                } else {
                    // new breakouts run over crust older than a minute or so, as sheets build up
                    ((self.t - c.since - 25.0) / 30.0).clamp(0.0, 0.8)
                }
            }
        }
    }

    fn mark(&mut self, toe: &Toe) {
        let r = toe.r;
        let (x0, x1) = (
            toe.root[0].min(toe.tip[0]) - r,
            toe.root[0].max(toe.tip[0]) + r,
        );
        let (y0, y1) = (
            toe.root[1].min(toe.tip[1]) - r,
            toe.root[1].max(toe.tip[1]) + r,
        );
        let (cx0, cx1) = ((x0 / CELL).max(0.0) as usize, (x1 / CELL).max(0.0) as usize);
        let (cy0, cy1) = ((y0 / CELL).max(0.0) as usize, (y1 / CELL).max(0.0) as usize);
        for cy in cy0..=cy1.min(self.gh - 1) {
            for cx in cx0..=cx1.min(self.gw - 1) {
                let p = [(cx as f32 + 0.5) * CELL, (cy as f32 + 0.5) * CELL];
                if toe.dist(p) < 0.0 {
                    let c = &mut self.grid[cy * self.gw + cx];
                    if c.owner != toe.id {
                        c.owner = toe.id;
                        c.since = self.t;
                    }
                }
            }
        }
    }

    /// A lobe of the sheet the flow came down on, already cold (the opening's upper ground).
    pub fn old_lobe(&mut self, a: [f32; 2], b: [f32; 2], r: f32, age: f32) {
        let toe = Toe {
            id: self.next_id,
            root: a,
            tip: b,
            dir: norm([b[0] - a[0], b[1] - a[1]]),
            r,
            r_max: r,
            len_max: 0.0,
            born: self.t - age,
            stalled: Some(self.t - age),
            grow_left: 0.0,
            speed: 0.0,
            chill: 0.0,
            in_sea: false,
            steamed: 0.0,
        };
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let since = self.t;
        self.t -= age;
        self.mark(&toe);
        self.t = since;
        self.bake.push(toe);
    }

    /// A new toe from `at`, heading `dir`; `size` 0..1.
    pub fn bud(&mut self, at: [f32; 2], dir: [f32; 2], size: f32, touch: bool) {
        let n = norm(dir);
        let r_max = 13.0 + 16.0 * size * (0.7 + 0.3 * self.rand());
        let toe = Toe {
            id: self.next_id,
            root: at,
            tip: [at[0] + n[0] * 2.0, at[1] + n[1] * 2.0],
            dir: n,
            r: 4.0,
            r_max,
            len_max: r_max * (1.0 + 1.5 * self.rand()),
            born: self.t,
            stalled: None,
            grow_left: 3.0 + 4.0 * self.rand(),
            speed: 8.0 + 7.0 * self.rand(),
            chill: 0.0,
            in_sea: false,
            steamed: 0.0,
        };
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.events.push(Event::Breakout {
            size,
            x: (at[0] / self.w).clamp(0.0, 1.0),
            touch,
        });
        self.toes.push(toe);
    }

    /// The best of a few headings out of `from` (round `dir`, within `spread` radians), by how open the
    /// ground ahead is and how far downhill (the sea is down the screen).
    fn heading(
        &mut self,
        from: [f32; 2],
        dir: [f32; 2],
        spread: f32,
        own: u32,
        reach: f32,
    ) -> [f32; 2] {
        let base = dir[1].atan2(dir[0]);
        let mut best = (f32::MIN, dir);
        for k in 0..7 {
            let a = base + spread * (k as f32 / 3.0 - 1.0) + (self.rand() - 0.5) * 0.3;
            let d = [a.cos(), a.sin()];
            let mut open = 0.0;
            for s in 1..=3 {
                let q = [
                    from[0] + d[0] * reach * s as f32 / 3.0,
                    from[1] + d[1] * reach * s as f32 / 3.0,
                ];
                open += self.open(q, own);
            }
            let score = open + 0.45 * d[1] + 0.6 * self.rand();
            if score > best.0 {
                best = (score, d);
            }
        }
        best.1
    }

    /// Pressure under the crust breaks out: from a young toe near the front, where the crust is thinnest.
    fn break_out(&mut self) -> bool {
        let (n, m) = (self.toes.len(), self.cores.len());
        let mut best: Option<(f32, usize)> = None;
        for _ in 0..12 {
            if n + m == 0 {
                break;
            }
            let i = ((self.rand() * (n + m) as f32) as usize).min(n + m - 1);
            let toe = if i < n {
                &self.toes[i]
            } else {
                &self.cores[i - n]
            };
            if toe.in_sea || self.coast.in_sea(toe.tip) {
                continue;
            }
            let age = (self.t - toe.born).max(0.0) + toe.chill;
            // a gone-cold lobe still has a molten core for a while, but one that has stood a minute
            // seldom breaks: a lone bud out of old black crust looks like nothing but a dot
            if age > if i < n { 160.0 } else { 50.0 } {
                continue;
            }
            let reach = toe.r + 8.0;
            let ahead = [
                toe.tip[0] + toe.dir[0] * reach,
                toe.tip[1] + toe.dir[1] * reach,
            ];
            let side = [
                toe.tip[0] - toe.dir[1] * reach,
                toe.tip[1] + toe.dir[0] * reach,
            ];
            let side2 = [
                toe.tip[0] + toe.dir[1] * reach,
                toe.tip[1] - toe.dir[0] * reach,
            ];
            let front = self.open(ahead, toe.id)
                + 0.5 * (self.open(side, toe.id) + self.open(side2, toe.id));
            // crust thickens as the square root of its age, and pressure breaks the thinnest
            let thin = 1.0 / (1.0 + (age * CLOCK).sqrt() * 0.5);
            // and the front is where the flow is going: downslope, toward the sea
            let lead = 0.5 + toe.tip[1] / self.h;
            let score = front * thin * lead * (1.0 + 0.3 * toe.dir[1]) + 0.02 * self.rand();
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, i));
            }
        }
        match best {
            Some((score, i)) if score >= 0.03 => {
                let p = if i < n {
                    self.toes[i].clone()
                } else {
                    self.cores[i - n].clone()
                };
                let d = self.heading(p.tip, p.dir, 2.0, p.id, p.r + 14.0);
                // it comes out of the parent's front, not as a dot of its own ahead of it
                let at = [p.tip[0] + d[0] * p.r * 0.7, p.tip[1] + d[1] * p.r * 0.7];
                let size = (p.r_max / 16.0).clamp(0.3, 1.0) * (0.6 + 0.4 * self.rand());
                self.bud(at, d, size, false);
                if let Some(t) = self.toes.last_mut() {
                    t.r = (p.r * 0.6).min(t.r_max);
                }
                true
            }
            _ => {
                // nowhere near the front gives: new lava comes down from upslope, off the top of the screen
                let at = [self.w * (0.05 + 0.9 * self.rand()), -6.0];
                let d = self.heading(at, [0.0, 1.0], 1.2, 0, 24.0);
                self.bud(at, d, 0.8, false);
                true
            }
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        let crust = self.on[CRUST];
        let mut flux = 0.0;
        for i in 0..self.toes.len() {
            if self.toes[i].growing() {
                flux += self.grow(i, dt, crust);
            }
        }
        // the lava coming in builds pressure under the crust; growing toes spend it
        if self.on[BREAKOUT] {
            self.pressure += dt * (SUPPLY - flux * 0.9);
            self.pressure = self.pressure.clamp(-1.0, 3.0);
            let growing = self.toes.iter().filter(|t| t.growing()).count();
            if (self.pressure > 1.0 || (growing == 0 && self.pressure > 0.3)) && self.break_out() {
                self.pressure -= 0.75;
            }
        }
        self.clefts(dt);
        self.coast
            .step(dt, &mut self.toes, self.on[SEA], self.t, &mut self.events);
        if let Some(x) = self.coast.collapse_into(&mut self.toes, self.t) {
            self.events.push(Event::Collapse {
                x: (x / self.w).clamp(0.0, 1.0),
            });
        }
        self.retire();
    }

    /// One growing toe a step; returns the lava it took.
    fn grow(&mut self, i: usize, dt: f32, crust: bool) -> f32 {
        let wander = (self.rand() - 0.5) * 0.9 * dt;
        let mut toe = self.toes[i].clone();
        let reach = toe.r + 6.0;
        let ahead = [
            toe.tip[0] + toe.dir[0] * reach,
            toe.tip[1] + toe.dir[1] * reach,
        ];
        let open = self.open(ahead, toe.id);
        if open < 0.35 {
            // blocked: turn toward the freer side, or stop
            let d = self.heading(toe.tip, toe.dir, 1.2, toe.id, reach);
            let q = [toe.tip[0] + d[0] * reach, toe.tip[1] + d[1] * reach];
            if self.open(q, toe.id) < 0.35 {
                toe.grow_left = 0.0;
            } else {
                toe.dir = norm([toe.dir[0] * 0.5 + d[0] * 0.5, toe.dir[1] * 0.5 + d[1] * 0.5]);
            }
        }
        // it wanders a little and leans downhill
        let a = toe.dir[1].atan2(toe.dir[0]) + wander;
        toe.dir = norm([a.cos(), a.sin() + 0.25 * dt]);
        let step = toe.speed * dt * (0.4 + 0.6 * open.min(1.0));
        toe.tip = [
            toe.tip[0] + toe.dir[0] * step,
            toe.tip[1] + toe.dir[1] * step,
        ];
        toe.r += (toe.r_max - toe.r) * (dt / 1.2).min(1.0);
        // a crust that holds stops it; without one it runs on until something stops it
        if crust {
            toe.grow_left -= dt;
        }
        let len = seg_dist(toe.tip, toe.root, toe.root);
        if toe.grow_left <= 0.0 || len > toe.len_max * if crust { 1.0 } else { 3.0 } {
            toe.stalled = Some(self.t);
        }
        if !crust && toe.stalled.is_some() {
            // no crust to stop it: it keeps spreading as a sheet from its end
            let d = self.heading(toe.tip, toe.dir, 1.3, toe.id, toe.r + 10.0);
            let at = toe.tip;
            let size = (toe.r_max / 16.0).clamp(0.4, 1.0);
            self.toes[i] = toe;
            let t = self.toes[i].clone();
            self.mark(&t);
            if self.toes.len() < MAX_TOES {
                self.bud(at, d, size, false);
                if let Some(Event::Breakout { .. }) = self.events.last() {
                    self.events.pop();
                }
            }
            return step * 0.1;
        }
        self.mark(&toe);
        let took = step * toe.r * 0.012;
        self.toes[i] = toe;
        took
    }

    /// Inflation clefts: as an inflating lobe lifts, its crust cracks open along its edges and the glow
    /// shows in the cracks for a while.
    fn clefts(&mut self, dt: f32) {
        self.cleft_wait -= dt;
        if self.cleft_wait > 0.0 || self.toes.is_empty() {
            return;
        }
        self.cleft_wait = 0.8 + 2.0 * self.rand();
        let n = self.toes.len();
        let i = ((self.rand() * n as f32) as usize).min(n - 1);
        let toe = self.toes[i].clone();
        let age = self.t - toe.born;
        if toe.growing() || toe.in_sea || !(12.0..80.0).contains(&age) || toe.r < 7.0 {
            return;
        }
        // along the lobe's side, near its edge
        let s = if self.rand() < 0.5 { 1.0 } else { -1.0 };
        let nrm = [-toe.dir[1] * s, toe.dir[0] * s];
        let off = toe.r * 0.55;
        let a = [toe.root[0] + nrm[0] * off, toe.root[1] + nrm[1] * off];
        let b = [toe.tip[0] + nrm[0] * off, toe.tip[1] + nrm[1] * off];
        self.crack_between(a, b, false, 1.4);
    }

    fn crack_between(&mut self, a: [f32; 2], b: [f32; 2], dry: bool, width: f32) {
        let mut pts = [[0.0f32; 2]; 5];
        let d = [b[0] - a[0], b[1] - a[1]];
        let nrm = norm([-d[1], d[0]]);
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        for (k, p) in pts.iter_mut().enumerate() {
            let u = k as f32 / 4.0;
            let j = if k == 0 || k == 4 {
                0.0
            } else {
                (self.rand() - 0.5) * len * 0.3
            };
            *p = [a[0] + d[0] * u + nrm[0] * j, a[1] + d[1] * u + nrm[1] * j];
        }
        if self.cracks.len() >= 60 {
            self.cracks.remove(0);
        }
        self.cracks.push(Crack {
            pts,
            born: self.t,
            width,
            dry,
        });
    }

    /// The finger cracks the crust at `p`: over young lava a crack opens and a toe breaks out of it;
    /// on cold ground near the flow the nearest lava breaks out toward the finger; elsewhere a dry crack.
    pub fn crack(&mut self, p: [f32; 2]) {
        let x = (p[0] / self.w).clamp(0.0, 1.0);
        if self.coast.in_sea(p) {
            self.coast.splash(p);
            self.events.push(Event::Sizzle { x, heat: 0.0 });
            return;
        }
        let covered = self.covered(p);
        // the crust breaks as a plate does: three or four cracks out from where it was struck
        let arms = 3 + (self.rand() * 2.0) as usize;
        let turn = self.rand() * std::f32::consts::TAU;
        for k in 0..arms {
            let a =
                turn + k as f32 * std::f32::consts::TAU / arms as f32 + (self.rand() - 0.5) * 0.8;
            let len = if covered {
                16.0 + 14.0 * self.rand()
            } else {
                9.0 + 9.0 * self.rand()
            };
            let b = [p[0] + a.cos() * len, p[1] + a.sin() * len];
            self.crack_between(p, b, !covered, if covered { 2.4 } else { 1.0 });
        }
        self.events.push(Event::Crack { x, dry: !covered });
        if covered {
            if self.on[BREAKOUT] {
                let dir = self.heading(p, [0.0, 1.0], 1.6, 0, 22.0);
                self.bud(p, dir, 1.0, true);
                // it bursts out fat, the lava under the crust let out at once
                if let Some(t) = self.toes.last_mut() {
                    t.r_max *= 1.3;
                    t.r = t.r_max * 0.9;
                    t.len_max = t.r_max * 2.5;
                    t.speed *= 1.4;
                }
                self.pressure = (self.pressure - 0.4).max(0.0);
            }
            return;
        }
        // not on the lava: the nearest young toe breaks out toward the finger
        let near = self
            .toes
            .iter()
            .filter(|t| !t.in_sea && self.t - t.born < 120.0)
            .map(|t| (t.dist(p), t.tip, t.r))
            .filter(|(d, _, _)| *d < 70.0)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let (Some((_, tip, r)), true) = (near, self.on[BREAKOUT]) {
            let dir = norm([p[0] - tip[0], p[1] - tip[1]]);
            let at = [tip[0] + dir[0] * r * 0.3, tip[1] + dir[1] * r * 0.3];
            self.bud(at, dir, 0.9, true);
            if let Some(t) = self.toes.last_mut() {
                t.r = r * 0.8;
                t.speed *= 1.5;
            }
        }
    }

    /// A drop of water at `p`: the lava under it chills at once (a growing tip stops), steam rises.
    pub fn drip(&mut self, p: [f32; 2]) {
        let x = (p[0] / self.w).clamp(0.0, 1.0);
        let r = 3.5 + 2.5 * self.rand();
        if self.drips.len() >= 90 {
            self.drips.remove(0);
        }
        self.drips.push(Drip {
            at: p,
            born: self.t,
            r,
        });
        let crust = self.on[CRUST];
        let mut hottest: f32 = 0.0;
        let t = self.t;
        for toe in self.toes.iter_mut() {
            if toe.dist(p) < 12.0 {
                let heat = (temperature(toe.ages(t, crust)[2] * CLOCK) - 600.0) / 550.0;
                hottest = hottest.max(heat);
                // water on a toe skins it black at once, bud and all, and stops it
                toe.chill += 60.0;
                if toe.growing() {
                    toe.stalled = Some(t);
                }
            }
        }
        for c in self.cracks.iter_mut() {
            if seg_dist(p, c.pts[0], c.pts[4]) < 8.0 {
                c.born -= 6.0;
            }
        }
        if hottest > 0.05 {
            self.coast.puff(p, 0.5 + hottest, 1.0);
            self.events.push(Event::Sizzle {
                x,
                heat: hottest.min(1.0),
            });
        }
    }

    /// Cold toes go into the ground for good; old cracks and drips go.
    fn retire(&mut self) {
        let t = self.t;
        let crust = self.on[CRUST];
        let mut i = 0;
        while i < self.toes.len() {
            let toe = &self.toes[i];
            let cold = temperature(toe.ages(t, crust)[1] * CLOCK) < 640.0
                && !toe.growing()
                && t - toe.born > 20.0;
            if cold || (self.toes.len() > MAX_TOES && !toe.growing()) {
                let toe = self.toes.remove(i);
                if !toe.in_sea {
                    if self.cores.len() >= 300 {
                        self.cores.remove(0);
                    }
                    self.cores.push(toe.clone());
                }
                self.bake.push(toe);
            } else {
                i += 1;
            }
        }
        self.cores.retain(|c| t - c.born < 160.0);
        self.cracks.retain(|c| t - c.born < 40.0);
        self.drips.retain(|d| t - d.born < 6.0);
    }
}

pub fn norm(v: [f32; 2]) -> [f32; 2] {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if l < 1e-6 || !l.is_finite() {
        [0.0, 1.0]
    } else {
        [v[0] / l, v[1] / l]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooling_follows_the_measured_run() {
        assert!((temperature(47.0) - 875.0).abs() < 0.1);
        assert!((temperature(90.0) - 648.0).abs() < 0.1);
        assert!(temperature(10.0) > temperature(20.0));
    }

    #[test]
    fn the_flow_keeps_budding_and_stays_bounded() {
        let mut f = Flow::new(390.0, 844.0, 7);
        f.bud([195.0, 200.0], [0.0, 1.0], 1.0, false);
        let mut buds = 0;
        for _ in 0..(15 * 120) {
            f.step(1.0 / 15.0);
            buds += f
                .events
                .iter()
                .filter(|e| matches!(e, Event::Breakout { .. }))
                .count();
            f.events.clear();
            f.bake.clear();
            assert!(f.toes.len() <= MAX_TOES + 4);
        }
        assert!(buds > 40, "only {buds} breakouts in two minutes");
    }
}
