//! The lake and its flies. Out on the water the lake flies are hatching together, a few days after the new
//! moon: each column is a patch of lake where the pupae come up and the adults rise off the surface, so
//! many that seen from the shore the column is a plume of smoke. Each fly here is a puff of thousands: it
//! leaves the water at its column's foot, rises, held to the column by the swarm, carried by the wind more
//! the higher it climbs, spreads at the column's head like smoke at the top of a chimney, and thins away.
//! A column lives about a minute; new ones come up elsewhere. One column drifts in over the shallows by the
//! shore, where the harvester can reach it with her basket.
//!
//! A finger held on a column stirs it (the flies wheel round the finger and part); dragged, it sweeps the
//! harvester's basket through them, and those within her reach stick in it, pressed into kungu cakes on the
//! shore when there are enough; a shake is a gust off the lake that leans and shreds every column.

use crate::ink::{Rng, Sheet};

/// The rules the switches turn: hatching together, the swarm holding its column, the wind.
pub const RULES: [&str; 3] = ["Hatch together", "Swarm in columns", "Wind"];
pub const HATCH: usize = 0;
pub const GATHER: usize = 1;
pub const WIND: usize = 2;

/// Puffs of flies (each thousands), and columns, at most.
pub const FLIES: usize = 3600;
pub const COLUMNS: usize = 8;
/// The harvester can reach flies this near (m) with her basket.
pub const REACH: f64 = 70.0;
/// Puffs caught to press one cake; cakes kept on the mat.
pub const CAKE: u32 = 90;
pub const MAT: u32 = 6;
/// Steps run before opening (45 s of the hatch).
pub const WARM: u32 = 900;

#[derive(Clone, Copy, Debug)]
pub struct Column {
    /// its foot on the water (m) and how far out
    pub x: f64,
    pub z: f64,
    /// how tall it stands now and will stand (m), how wide its foot is (m)
    pub height: f64,
    pub top: f64,
    pub width: f64,
    /// the axis's lean (m across a metre up) and its hatching: 0..1 coming up, 1 full, falling to 0 as it ends
    pub lean: f64,
    pub feed: f64,
    pub age: f64,
    pub life: f64,
    /// the one that drifts in over the shallows
    pub near: bool,
    /// how far this one leans in the wind and how much it churns (each column its own)
    pub give: f64,
    pub churn: f64,
    pub alive: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Fly {
    pub p: [f64; 3],
    pub v: [f64; 2],
    pub col: u8,
    pub age: f32,
    pub life: f32,
    pub alive: bool,
    /// seconds left free of its column's pull, after the basket's wake tore it loose
    pub loose: f32,
}

/// What happened this step, for the sound and the haptics.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a finger stirred this many puffs, at this place across (-1..1), in a column this far out (m)
    Stir {
        n: u32,
        pan: f32,
        z: f32,
    },
    /// the basket swept through: how fast (px/s, points), and puffs caught
    Sweep {
        speed: f32,
        pan: f32,
    },
    Caught {
        n: u32,
    },
    Cake,
    Gust,
    /// a new column has come up, this far out
    Rise {
        z: f32,
        pan: f32,
    },
}

/// A finger stirring: where (px) and since when.
#[derive(Clone, Copy, Debug)]
pub struct Stir {
    pub at: [f64; 2],
    pub since: f64,
}

pub struct Lake {
    pub cols: Vec<Column>,
    pub flies: Vec<Fly>,
    pub on: [bool; 3],
    /// the breeze across the lake (m/s, + to the right) and a gust on top of it
    pub wind: f64,
    pub gust: f64,
    pub stir: Option<Stir>,
    /// the basket's mouth now and a step ago (px), while a finger sweeps it
    pub basket: Option<[f64; 2]>,
    pub basket_was: Option<[f64; 2]>,
    /// puffs caught toward the next cake, and cakes on the mat
    pub caught: u32,
    pub cakes: u32,
    /// the fishing boat out on the lake: across (m), how far out (m), heading
    pub boat: [f64; 3],
    pub events: Vec<Event>,
    pub t: f64,
    rng: Rng,
}

impl Default for Lake {
    fn default() -> Self {
        Lake::new()
    }
}

impl Lake {
    pub fn new() -> Lake {
        let mut lake = Lake {
            cols: Vec::with_capacity(COLUMNS),
            flies: vec![Fly::default(); FLIES],
            on: [true; 3],
            wind: 2.2,
            gust: 0.0,
            stir: None,
            basket: None,
            basket_was: None,
            caught: 0,
            cakes: 2,
            boat: [-120.0, 260.0, 1.0],
            events: Vec::with_capacity(64),
            t: 0.0,
            rng: Rng::new(0x4B55_4E47),
        };
        // it opens with the hatch well under way: columns of every age already up
        for i in 0..COLUMNS {
            let c = lake.new_column(i == 0, i);
            lake.cols.push(c);
        }
        for (i, f) in lake.flies.iter_mut().enumerate() {
            f.col = (i % COLUMNS) as u8;
        }
        lake
    }

    /// Runs the hatch on before the toy opens, `steps` of a twentieth of a second, so it opens with columns
    /// of every age already up (`WARM` steps in all; the toy runs them in slices while it warms).
    pub fn settle(&mut self, steps: u32) {
        let sheet = Sheet::new([1179.0, 2556.0], 3.0);
        for _ in 0..steps {
            self.step(&sheet, 0.05);
        }
        self.stir = None;
        self.basket = None;
        self.basket_was = None;
        self.events.clear();
    }

    /// A new column: the near one comes up off the shallows' edge, the others anywhere out to the islands.
    /// `k` spreads the opening's columns through their lives.
    fn new_column(&mut self, near: bool, k: usize) -> Column {
        // where the standing columns are across the view, so a new one rises apart from them and two
        // never merge into one letter-like shape
        let taken: Vec<f64> = self
            .cols
            .iter()
            .filter(|c| c.alive && !c.near)
            .map(|c| c.x / c.z)
            .collect();
        let r = &mut self.rng;
        let z = if near {
            70.0 + 30.0 * r.unit()
        } else {
            // far columns spread evenly in distance's logarithm, from a few hundred metres to the islands
            140.0 * (12.0f64).powf(r.unit())
        };
        // across: within the view at that distance (the sheet spans about ±0.4 z)
        let x = if near {
            -10.0 + r.signed() * 4.0
        } else {
            let mut a = r.signed() * 0.38;
            for _ in 0..8 {
                if taken.iter().all(|t| (t - a).abs() > 0.07) {
                    break;
                }
                a = r.signed() * 0.38;
            }
            z * a
        };
        let top = if near {
            30.0 + 12.0 * r.unit()
        } else {
            (140.0 + 220.0 * r.unit()) * (z / 600.0).powf(0.3)
        };
        let life = 55.0 + 40.0 * r.unit();
        Column {
            x,
            z,
            height: 0.0,
            top,
            width: top * (0.07 + 0.13 * r.unit()),
            give: 0.5 + 1.0 * r.unit(),
            churn: 0.5 + 1.2 * r.unit(),
            lean: 0.0,
            feed: 0.0,
            age: if k == 0 { 0.0 } else { -(k as f64) * 3.0 },
            life,
            near,
            alive: true,
        }
    }

    /// The wind at a height (m/s across).
    fn wind_at(&self, y: f64) -> f64 {
        if !self.on[WIND] {
            return 0.0;
        }
        (self.wind + self.gust) * (0.35 + (y / 40.0).min(1.6))
    }

    pub fn shake(&mut self) {
        self.gust = (self.gust + 9.0).min(14.0);
        self.events.push(Event::Gust);
    }

    /// One step of `dt` seconds; `sheet` places a finger's pixels on the lake.
    pub fn step(&mut self, sheet: &Sheet, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.gust *= (-dt / 2.5).exp();
        self.wind = 2.2 + 0.8 * (self.t * 0.05).sin();
        self.step_columns(sheet, dt);
        self.step_flies(dt);
        if let Some(s) = self.stir {
            self.stir_at(sheet, s, dt);
        }
        self.sweep(sheet, dt);
        self.step_boat(dt);
    }

    fn step_columns(&mut self, sheet: &Sheet, dt: f64) {
        for i in 0..self.cols.len() {
            let gone = {
                let w = self.wind_at(20.0);
                let c = &mut self.cols[i];
                c.age += dt;
                let a = c.age.max(0.0);
                // it comes up over ten seconds and dies away over the last fifteen of its life
                c.feed = (a / 10.0).min(1.0) * ((c.life - a) / 15.0).clamp(0.0, 1.0);
                c.height = c.top * (1.0 - (-a / 12.0).exp());
                c.lean +=
                    (w * c.give * if c.near { 0.04 } else { 0.07 } - c.lean) * (dt / 3.0).min(1.0);
                c.x += w * if c.near { 0.08 } else { 0.12 } * dt;
                if c.near {
                    // the near one comes in over the shallows as it ages
                    c.z = (c.z - 0.7 * dt).max(28.0);
                }
                a > c.life || c.x.abs() > sheet_half(sheet, c.z) * 1.6
            };
            if gone {
                let near = self.cols[i].near;
                self.cols[i].alive = false;
                let c = self.new_column(near, 0);
                let pan = (c.x / (0.45 * c.z)).clamp(-1.0, 1.0) as f32;
                self.events.push(Event::Rise { z: c.z as f32, pan });
                self.cols[i] = c;
            }
        }
    }

    fn step_flies(&mut self, dt: f64) {
        let hatch = if self.on[HATCH] { 1.0 } else { 0.03 };
        let gather = self.on[GATHER];
        for i in 0..self.flies.len() {
            let mut f = self.flies[i];
            let c = self.cols[f.col as usize % self.cols.len()];
            if !f.alive {
                if c.feed > 0.0 && self.rng.unit() < hatch * c.feed * dt * 0.6 {
                    f = self.hatch(&c, f.col);
                }
                self.flies[i] = f;
                continue;
            }
            f.age += dt as f32;
            let y = f.p[1];
            let h = c.height.max(5.0);
            // rising: a column's puffs climb its height in about its puffs' lives, slowing at its head
            let rise = h / 8.0 * if y > h { 0.25 } else { 1.0 };
            let axis = c.x + c.lean * y;
            let wind = self.wind_at(y);
            let mut target = wind;
            f.loose = (f.loose - dt as f32).max(0.0);
            if f.loose > 0.0 {
                // torn loose by the basket: it drifts and frays as its own cloud instead of being drawn
                // back into a curl
                // slowed fast by the air, so a torn piece hangs and thins rather than streaking into a bar
                f.v[0] = f.v[0].clamp(-h * 0.2, h * 0.2) * (1.0 - (dt * 2.0).min(1.0));
                f.v[0] += self.rng.signed() * h * 0.12 * dt;
                f.v[1] += self.rng.signed() * h * 0.08 * dt;
            } else if gather && y < h {
                // held to the column: pulled toward its axis, harder as they stray
                let off = f.p[0] - axis;
                target += -off * 0.5;
            }
            // the swarm's own churn, the scale of the column
            let churn = c.width * 0.35 * c.churn * ((self.t * 0.7 + y * 0.09 + f.col as f64).sin());
            target += churn * 0.3;
            f.v[0] += (target - f.v[0]) * (dt * 1.5).min(1.0);
            let spread = if gather { 0.08 } else { 0.5 } * h;
            f.v[0] += self.rng.signed() * spread * dt * 3.0;
            if y > h {
                // spreading at the head like smoke under a ceiling
                // unevenly: more downwind, and in tatters, so a head never closes into a ring or a bar
                f.v[0] += ((f.p[0] - axis).signum() * h * 0.04 + wind * 0.15) * dt;
                f.v[1] += self.rng.signed() * h * 0.5 * dt;
            }
            f.v[1] += (rise - f.v[1]) * (dt * 2.0).min(1.0);
            f.p[0] += f.v[0] * dt;
            f.p[1] += f.v[1] * dt;
            if f.age > f.life || f.p[1] > h * 1.45 || !f.p[0].is_finite() {
                f.alive = false;
            }
            self.flies[i] = f;
        }
    }

    /// A puff leaving the water at a column's foot.
    fn hatch(&mut self, c: &Column, col: u8) -> Fly {
        let r = &mut self.rng;
        let w = c.width * 0.5;
        Fly {
            p: [
                c.x + r.signed() * w,
                r.unit() * 1.5,
                c.z + r.signed() * w * 1.5,
            ],
            v: [0.0, 0.0],
            col,
            age: 0.0,
            life: (7.0 + 5.0 * r.unit()) as f32,
            alive: true,
            loose: 0.0,
        }
    }

    /// A finger held still: the flies round it wheel and part.
    fn stir_at(&mut self, sheet: &Sheet, s: Stir, dt: f64) {
        let r = 70.0 * sheet.ppp;
        let mut n = 0u32;
        let mut zsum = 0.0;
        let push = (1.0 + (self.t - s.since).min(2.0)) * 260.0 * sheet.ppp;
        for f in self.flies.iter_mut().filter(|f| f.alive) {
            let q = sheet.px(f.p);
            let d = [q[0] - s.at[0], q[1] - s.at[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if l > r || l < 1e-3 {
                continue;
            }
            let k = 1.0 - l / r;
            // round the finger (clockwise on the sheet) and out from it, in pixels a second
            let vx = (-d[1] / l * 1.2 + d[0] / l * 0.8) * push * k;
            let vy = (d[0] / l * 1.2 + d[1] / l * 0.8) * push * k;
            let s = sheet.scale(f.p[2]);
            f.v[0] += vx / s * dt * 3.0;
            f.p[1] -= vy / s * dt;
            n += 1;
            zsum += f.p[2];
        }
        if n > 0 {
            let pan = ((s.at[0] / sheet.size[0]) * 2.0 - 1.0) as f32;
            self.events.push(Event::Stir {
                n,
                pan,
                z: (zsum / n as f64) as f32,
            });
        }
    }

    /// The basket swept from where it was to where it is: the flies in its way within her reach stick in
    /// it, the rest are pushed along in its wake.
    fn sweep(&mut self, sheet: &Sheet, dt: f64) {
        let (Some(b), Some(a)) = (self.basket, self.basket_was) else {
            self.basket_was = self.basket;
            return;
        };
        self.basket_was = Some(b);
        let m = [b[0] - a[0], b[1] - a[1]];
        let len = (m[0] * m[0] + m[1] * m[1]).sqrt();
        let speed = len / dt.max(1e-3) / sheet.ppp;
        if len < 0.5 {
            return;
        }
        let mouth = 46.0 * sheet.ppp;
        let mut caught = 0u32;
        for f in self.flies.iter_mut().filter(|f| f.alive) {
            let q = sheet.px(f.p);
            let d = seg_dist(q, a, b);
            if d > mouth * 1.8 {
                continue;
            }
            if d < mouth && f.p[2] < REACH {
                f.alive = false;
                caught += 1;
            } else if f.p[2] < REACH * 2.5 {
                // the basket's wake stirs only what is near it; the far columns only look as if behind it
                let s = sheet.scale(f.p[2]);
                let k = (1.0 - d / (mouth * 1.8)).max(0.0) * 0.3;
                f.v[0] += m[0] / dt.max(1e-3) / s * k;
                f.p[1] -= m[1] / s * k;
                f.loose = 2.5 + 2.0 * k as f32;
            }
        }
        let pan = ((b[0] / sheet.size[0]) * 2.0 - 1.0) as f32;
        self.events.push(Event::Sweep {
            speed: speed as f32,
            pan,
        });
        if caught > 0 {
            self.events.push(Event::Caught { n: caught });
            self.caught += caught;
            while self.caught >= CAKE {
                self.caught -= CAKE;
                self.cakes = (self.cakes + 1).min(MAT);
                self.events.push(Event::Cake);
            }
        }
    }

    fn step_boat(&mut self, dt: f64) {
        self.boat[0] += self.boat[2] * 2.4 * dt;
        let edge = self.boat[1] * 0.5;
        if self.boat[0].abs() > edge {
            // out of sight: it comes back the other way, at another distance
            self.boat[2] = -self.boat[0].signum();
            self.boat[1] = 180.0 + 200.0 * self.rng.unit();
            self.boat[0] = -self.boat[2] * self.boat[1] * 0.49;
        }
    }

    /// How thick the swarm is in the air, 0..1, nearer columns counting more (for the sound).
    pub fn thickness(&self) -> f64 {
        let mut s = 0.0;
        for c in &self.cols {
            s += c.feed * (c.height / 40.0).min(2.0) * (120.0 / c.z).min(1.5);
        }
        (s / 4.0).clamp(0.0, 1.0)
    }

    /// Restores what a save kept: the puffs toward the next cake and the cakes on the mat.
    pub fn restore(&mut self, caught: f64, cakes: f64) {
        if caught.is_finite() && cakes.is_finite() {
            self.caught = caught.clamp(0.0, (CAKE - 1) as f64) as u32;
            self.cakes = cakes.clamp(0.0, MAT as f64) as u32;
        }
    }
}

/// Half the sheet's width at distance `z` (m).
fn sheet_half(sheet: &Sheet, z: f64) -> f64 {
    sheet.size[0] * 0.5 / sheet.scale(z)
}

/// A point's distance from a segment (px).
fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-9);
    let t = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0);
    let q = [a[0] + ab[0] * t, a[1] + ab[1] * t];
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()
}
