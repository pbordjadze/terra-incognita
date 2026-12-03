//! The flowering desert's rules, in a toy's time (a season in about a minute). The plain near Copiapó is
//! a grid of ground seen from a man's height: columns across the view, rows going away from the eye, each
//! cell holding a few seeds of its kind in the soil (`Slot`). Seeds wait, for years if need be; rain
//! soaks the ground under a cloud (`rain`), and a seed that stays wet long enough wakes (each kind on its
//! own clock: the añañuca's bulb first, the suspiro last), grows, opens, and dries; bees carry pollen
//! between the open flowers, and a pollinated flower leaves seed that the wind blows on. The sun dries
//! the ground; a seedling whose ground dries before it has rooted dies. Too much water washes seed out
//! (RBGE). Left alone, a rain now and then comes in off the sea.

use crate::cut::hash;

/// Columns across the view, rows away from it, seeds a cell.
pub const NX: usize = 24;
pub const NZ: usize = 30;
pub const SLOTS: usize = 4;
pub const N: usize = NX * NZ * SLOTS;

/// The nearest and farthest ground in view (m) and the eye's height (m).
pub const Z_NEAR: f32 = 1.3;
pub const Z_FAR: f32 = 420.0;
pub const EYE: f32 = 1.6;

/// The most seeds blowing and bees about at once.
pub const MAX_SEEDS: usize = 160;
pub const MAX_BEES: usize = 14;

/// The kinds: Cistanthe longiscapa's purple form and its yellow one (one species, Martínez-Harms et al.
/// 2022), the añañuca (a bulb), the suspiro (Nolana).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Purple = 0,
    Yellow = 1,
    Ananuca = 2,
    Suspiro = 3,
}

impl Kind {
    pub fn from(i: u8) -> Kind {
        match i % 4 {
            0 => Kind::Purple,
            1 => Kind::Yellow,
            2 => Kind::Ananuca,
            _ => Kind::Suspiro,
        }
    }
    /// Seconds of wet ground before it wakes, of growing, of flowering, of setting seed and drying.
    pub fn times(self) -> [f32; 4] {
        match self {
            Kind::Ananuca => [0.8, 2.6, 13.0, 5.0],
            Kind::Purple => [1.8, 3.4, 18.0, 6.0],
            Kind::Yellow => [2.2, 3.6, 17.0, 6.0],
            Kind::Suspiro => [3.2, 3.8, 15.0, 6.0],
        }
    }
}

/// Where a seed is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// In the soil, waiting (`soak` counts its wet seconds).
    Waiting,
    Growing,
    Open,
    /// Gone over: the petals dry and the seed is set.
    Seeding,
}

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub kind: Kind,
    /// Where in its cell (0..1 across, 0..1 away), and its own small differences.
    pub at: [f32; 2],
    pub own: f32,
    pub stage: Stage,
    pub age: f32,
    pub soak: f32,
    /// Seeds in the soil here (0 none: nothing will come up).
    pub bank: u8,
    pub pollinated: bool,
    /// Its seed has already gone on the wind.
    pub flown: bool,
    /// Its head bitten off by the guanaco: a stub until it goes back to seed.
    pub cropped: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Seed {
    /// Across the view (0..1), the row it is over (rows), its height above the ground (m).
    pub u: f32,
    pub row: f32,
    pub h: f32,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug)]
pub struct Bee {
    pub u: f32,
    pub row: f32,
    pub h: f32,
    pub to: usize,
    /// Seconds left at the flower it is on (below 0: flying to `to`).
    pub stay: f32,
    pub leaving: bool,
    pub phase: f32,
}

/// A cloud raining over the plain: where (across, row), how hard, whose it is.
#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub u: f32,
    pub row: f32,
    /// How hard it rains now (0..1) and how much it is to rain (0..1, falls as it rains out).
    pub rain: f32,
    pub left: f32,
    /// A finger's id, or none: a rain off the sea.
    pub finger: Option<u64>,
    pub age: f32,
    /// How dark it is: following the rain, slowly, so a cloud lightens and goes after it has rained.
    pub dark: f32,
}

pub const MAX_CLOUDS: usize = 5;

/// The rules, as the sheet's switches name them.
pub const RULES: [&str; 3] = [
    "Rain wakes the seeds",
    "Bees carry the pollen",
    "Wind carries the seeds",
];

/// What happened this step, for the sound and the hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A flower opened: its kind, across (0..1), its row.
    Opened { kind: Kind, u: f32, row: f32 },
    /// A bee reached a flower.
    Visit { u: f32 },
    /// A rain began.
    Rain { u: f32 },
}

pub struct Desert {
    pub slots: Vec<Slot>,
    /// The ground's wetness a cell (mm of rain still in it, roughly).
    pub wet: Vec<f32>,
    spare: Vec<f32>,
    pub seeds: Vec<Seed>,
    pub bees: Vec<Bee>,
    pub clouds: Vec<Cloud>,
    /// The wind along the view (+ to the right), and its gusts' clock.
    pub wind: f32,
    gust: f32,
    /// A finger's push on the wind, fading.
    pub push: f32,
    /// How far the wind has carried the high clouds (the wind's sum over time).
    pub drift: f32,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    pub t: f32,
    /// Seconds since a rain last fell anywhere.
    pub dry_for: f32,
    rng: u32,
    open_count: usize,
}

/// Water above which a seed counts as wet, and above which it is washed out.
pub const WAKE: f32 = 1.2;
pub const FLOOD: f32 = 26.0;
/// How fast the sun dries the ground (a share a second), and the rain a cloud gives at its heart (mm/s).
const DRY: f32 = 0.075;
const RAIN: f32 = 9.0;

pub fn cell(i: usize, j: usize) -> usize {
    j * NX + i
}

/// The ground's distance (m) at a row (fractional rows: row 0 the near edge, NZ the far).
pub fn z_of(row: f32) -> f32 {
    Z_NEAR * (Z_FAR / Z_NEAR).powf(row.clamp(0.0, NZ as f32) / NZ as f32)
}

/// The fractional row at a distance.
pub fn row_of(z: f32) -> f32 {
    NZ as f32 * (z.max(Z_NEAR) / Z_NEAR).ln() / (Z_FAR / Z_NEAR).ln()
}

impl Desert {
    pub fn new(seed: u32) -> Desert {
        let mut slots = Vec::with_capacity(N);
        for j in 0..NZ {
            for i in 0..NX {
                for k in 0..SLOTS {
                    let f = (cell(i, j) * SLOTS + k) as f32;
                    let s = seed as f32 * 1e-6;
                    slots.push(Slot {
                        kind: kind_at(i, j, hash(f, 3.0 + s)),
                        at: [hash(f, 1.0 + s), hash(f, 2.0 + s)],
                        own: hash(f, 4.0 + s),
                        stage: Stage::Waiting,
                        age: 0.0,
                        soak: 0.0,
                        bank: if bare(i, j, k, hash(f, 6.0 + s)) {
                            0
                        } else {
                            1 + (hash(f, 5.0 + s) * 2.6) as u8
                        },
                        pollinated: false,
                        flown: false,
                        cropped: false,
                    });
                }
            }
        }
        Desert {
            slots,
            wet: vec![0.0; NX * NZ],
            spare: vec![0.0; NX * NZ],
            seeds: Vec::with_capacity(MAX_SEEDS),
            bees: Vec::with_capacity(MAX_BEES),
            clouds: Vec::with_capacity(MAX_CLOUDS),
            wind: 0.0,
            drift: 0.0,
            gust: 0.0,
            push: 0.0,
            on: [true; 3],
            events: Vec::with_capacity(64),
            t: 0.0,
            dry_for: 0.0,
            rng: seed.max(1),
            open_count: 0,
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn set(&mut self, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
    }

    pub fn open_count(&self) -> usize {
        self.open_count
    }

    /// Soaks the ground round (u, row) as a rain there would, `mm` at its heart: for the opening.
    pub fn soak(&mut self, u: f32, row: f32, mm: f32) {
        for j in 0..NZ {
            for i in 0..NX {
                let k = reach(u, row, i, j);
                self.wet[cell(i, j)] += mm * k;
            }
        }
    }

    /// Soaks every cell by `mm(u, row)` at its middle: a rain that fell unevenly over the whole plain.
    pub fn soak_by(&mut self, mm: impl Fn(f32, f32) -> f32) {
        for j in 0..NZ {
            for i in 0..NX {
                let w = mm((i as f32 + 0.5) / NX as f32, j as f32 + 0.5);
                if w.is_finite() && w > 0.0 {
                    self.wet[cell(i, j)] += w;
                }
            }
        }
    }

    /// A cloud comes over (u, row): a finger's, or one off the sea.
    pub fn cloud(&mut self, u: f32, row: f32, finger: Option<u64>, left: f32) {
        if self.clouds.len() >= MAX_CLOUDS {
            if let Some(i) = self.clouds.iter().position(|c| c.finger.is_none()) {
                self.clouds.remove(i);
            } else {
                return;
            }
        }
        self.clouds.push(Cloud {
            u: u.clamp(0.0, 1.0),
            row: row.clamp(0.0, NZ as f32 - 1.0),
            rain: 0.0,
            left,
            finger,
            age: 0.0,
            dark: 0.0,
        });
        self.events.push(Event::Rain { u });
    }

    /// A finger's cloud follows it.
    pub fn move_cloud(&mut self, finger: u64, u: f32, row: f32) {
        if let Some(c) = self.clouds.iter_mut().find(|c| c.finger == Some(finger)) {
            c.u = u.clamp(0.0, 1.0);
            c.row = row.clamp(0.0, NZ as f32 - 1.0);
        }
    }

    /// A finger lifted: its cloud rains out what it has left and goes.
    pub fn let_go(&mut self, finger: u64) {
        for c in self.clouds.iter_mut().filter(|c| c.finger == Some(finger)) {
            c.finger = None;
            c.left = c.left.min(0.25);
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.drift += self.wind * dt;
        self.weather(dt);
        self.water(dt);
        self.grow(dt);
        self.bees(dt);
        self.seeds(dt);
    }

    fn weather(&mut self, dt: f32) {
        // the wind: a light breeze off the sea that gusts now and then, and a finger's push
        self.gust -= dt;
        if self.gust < 0.0 {
            self.gust = 3.0 + 6.0 * self.rand();
        }
        let breeze = 0.5 + 0.9 * (self.t * 0.31).sin().max(0.0) * (self.t * 0.073).cos().abs();
        let gusting = if self.gust < 1.6 {
            1.6 * (self.gust / 1.6 * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        self.push *= (-dt * 0.6).exp();
        let want = if self.on[2] {
            breeze + gusting + self.push
        } else {
            0.0
        };
        self.wind += (want - self.wind) * (dt * 2.0).min(1.0);
        // clouds: rain on, rain out, drift with the wind when no finger holds them
        let mut raining = false;
        for c in &mut self.clouds {
            c.age += dt;
            let want = if c.left > 0.0 { 1.0 } else { 0.0 };
            c.rain += (want - c.rain) * (dt * 3.0).min(1.0);
            let k = if c.rain > c.dark { 3.0 } else { 0.35 };
            c.dark += (c.rain - c.dark) * (dt * k).min(1.0);
            if c.finger.is_none() {
                c.left -= dt / 3.0;
                c.u += self.wind * 0.004 * dt;
            }
            raining |= c.rain > 0.05;
        }
        self.clouds
            .retain(|c| c.left > 0.0 || c.rain > 0.02 || c.dark > 0.04);
        self.dry_for = if raining { 0.0 } else { self.dry_for + dt };
        // left alone and gone over, the desert waits; then a rain comes in off the sea
        if self.dry_for > 22.0 && self.open_count < 120 && self.clouds.is_empty() {
            let u = 0.15 + 0.7 * self.rand();
            let row = 3.0 + 12.0 * self.rand();
            self.cloud(u, row, None, 0.55);
        }
    }

    fn water(&mut self, dt: f32) {
        // rain under each cloud
        for c in &self.clouds {
            if c.rain < 0.01 {
                continue;
            }
            for j in 0..NZ {
                for i in 0..NX {
                    let k = reach(c.u, c.row, i, j);
                    if k > 0.0 {
                        self.wet[cell(i, j)] += RAIN * c.rain * k * dt;
                    }
                }
            }
        }
        // the sun dries it, and water spreads a little into the drier ground beside
        self.spare.copy_from_slice(&self.wet);
        for j in 0..NZ {
            for i in 0..NX {
                let w = self.spare[cell(i, j)];
                let mut near = 0.0f32;
                let mut n = 0.0f32;
                for (di, dj) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let (a, b) = (i as i32 + di, j as i32 + dj);
                    if a >= 0 && b >= 0 && (a as usize) < NX && (b as usize) < NZ {
                        near += self.spare[cell(a as usize, b as usize)];
                        n += 1.0;
                    }
                }
                let spread = (near / n.max(1.0) - w) * 0.25 * dt;
                let w = (w + spread) * (1.0 - DRY * dt);
                self.wet[cell(i, j)] = if w < 1e-3 { 0.0 } else { w.min(60.0) };
            }
        }
    }

    fn grow(&mut self, dt: f32) {
        let mut open = 0;
        for s in 0..N {
            let c = s / SLOTS;
            let wet = self.wet[c];
            let (i, j) = (c % NX, c / NX);
            let at = [
                i as f32 + self.slots[s].at[0],
                j as f32 + self.slots[s].at[1],
            ];
            let flood = wet > FLOOD && hash(self.t, s as f32) < dt * 0.6;
            let gust = self.on[2] && self.wind > 1.4 && self.seeds.len() < MAX_SEEDS;
            let wake = self.on[0];
            let slot = &mut self.slots[s];
            let kind = slot.kind;
            match tend(slot, wet, dt, wake, flood, gust) {
                Tended::Opened => {
                    if self.events.len() < 60 {
                        let u = at[0] / NX as f32;
                        self.events.push(Event::Opened {
                            kind,
                            u,
                            row: at[1],
                        });
                    }
                }
                Tended::Seed if self.on[2] && self.seeds.len() < MAX_SEEDS => {
                    self.seeds.push(Seed {
                        u: at[0] / NX as f32,
                        row: at[1],
                        h: stalk(kind),
                        kind,
                    });
                }
                _ => {}
            }
            open += usize::from(self.slots[s].stage == Stage::Open);
        }
        self.open_count = open;
    }

    fn bees(&mut self, dt: f32) {
        let want = if self.on[1] {
            (self.open_count / 22).min(MAX_BEES)
        } else {
            0
        };
        if self.bees.len() < want && self.rand() < dt * 2.0 {
            let u0 = 0.1 + 0.8 * self.rand();
            let to = self.near_open(u0, 2.5, 3.0);
            if let Some(to) = to {
                let side = if self.rand() < 0.5 { -0.05 } else { 1.05 };
                let row = 1.0 + 4.0 * self.rand();
                let phase = self.rand();
                self.bees.push(Bee {
                    u: side,
                    row,
                    h: 0.6,
                    to,
                    stay: -1.0,
                    leaving: false,
                    phase,
                });
            }
        }
        let extra = self.bees.len().saturating_sub(want);
        for b in self.bees.iter_mut().take(extra) {
            b.leaving = true;
        }
        for k in 0..self.bees.len() {
            let mut b = self.bees[k];
            b.phase = (b.phase + dt * 7.0).fract();
            if b.leaving {
                b.h += dt * 1.2;
                b.u += dt * 0.25 * if b.u < 0.5 { -1.0 } else { 1.0 };
                self.bees[k] = b;
                continue;
            }
            let t = self.slots[b.to];
            let c = b.to / SLOTS;
            let goal = [
                ((c % NX) as f32 + t.at[0]) / NX as f32,
                (c / NX) as f32 + t.at[1],
                stalk(t.kind) * 1.05,
            ];
            if b.stay < 0.0 {
                // flying: a little faster across the near rows, a wobble as bees fly
                let (du, dr) = (goal[0] - b.u, goal[1] - b.row);
                let d = (du * du * 30.0 + dr * dr * 0.05).sqrt();
                let sp = (dt * 1.6 / d.max(0.05)).min(1.0);
                // darting: a quick zigzag across its line, as a bee flies between flowers
                let (t, kk) = (self.t, k as f32);
                let zig = (t * 2.7 + kk * 1.3).sin().signum() * (t * 5.1 + kk).sin().abs();
                b.u += du * sp + zig * 0.15 * dt;
                b.row += dr * sp + (t * 3.3 + kk * 2.1).sin() * 1.2 * dt;
                b.h += (goal[2] + 0.15 * (1.0 - sp) - b.h) * (dt * 4.0).min(1.0);
                if d < 0.06 {
                    b.stay = 0.9 + 1.4 * hash(self.t, k as f32);
                    if self.events.len() < 60 {
                        self.events.push(Event::Visit { u: b.u });
                    }
                }
            } else {
                b.stay -= dt;
                if t.stage == Stage::Open {
                    self.slots[b.to].pollinated = true;
                }
                if b.stay < 0.0 || t.stage != Stage::Open {
                    // on to another open flower nearby, or away if none
                    match self.near_open(b.u, b.row, 3.0) {
                        Some(n) => {
                            b.to = n;
                            b.stay = -1.0;
                        }
                        None => b.leaving = true,
                    }
                }
            }
            self.bees[k] = b;
        }
        self.bees
            .retain(|b| b.h < 4.0 && b.u > -0.2 && b.u < 1.2 && b.row.is_finite());
    }

    /// An open flower near (u, row), within `rows` rows, chosen at random among a few looked at.
    fn near_open(&mut self, u: f32, row: f32, rows: f32) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for _ in 0..40 {
            // the bees keep to the near flowers, where they can be seen at work
            let j = (row + (self.rand() * 2.0 - 1.0) * rows).clamp(0.0, 6.0) as usize;
            let i = ((u + (self.rand() - 0.5) * 0.5).clamp(0.0, 0.999) * NX as f32) as usize;
            let s = cell(i, j) * SLOTS + (self.rand() * SLOTS as f32) as usize % SLOTS;
            if self.slots[s].stage == Stage::Open && !self.bees.iter().any(|b| b.to == s) {
                let d = ((i as f32 / NX as f32 - u).abs() * 6.0) + (j as f32 - row).abs();
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, s));
                }
            }
        }
        best.map(|b| b.1)
    }

    fn seeds(&mut self, dt: f32) {
        let wind = self.wind;
        let mut k = 0;
        while k < self.seeds.len() {
            let s = &mut self.seeds[k];
            // carried along the view: a metre of wind moves a near seed further across the picture
            let z = z_of(s.row);
            s.u += wind * dt * 0.55 / z;
            s.h = (s.h + (0.25 * wind.min(2.0) - 0.35) * dt).min(1.4);
            if s.h <= 0.0 || !(-0.1..1.1).contains(&s.u) {
                let landed = (0.0..1.0).contains(&s.u);
                let (u, row, kind) = (s.u, s.row, s.kind);
                self.seeds.swap_remove(k);
                if landed {
                    self.land(u, row, kind);
                }
                continue;
            }
            k += 1;
        }
    }

    /// A seed lands: the ground there keeps one more of its kind (the slot's kind becomes the seed's when
    /// it had none left).
    fn land(&mut self, u: f32, row: f32, kind: Kind) {
        let i = ((u * NX as f32) as usize).min(NX - 1);
        let j = (row.max(0.0) as usize).min(NZ - 1);
        let base = cell(i, j) * SLOTS;
        if let Some(s) = (base..base + SLOTS).min_by_key(|&s| self.slots[s].bank) {
            let slot = &mut self.slots[s];
            if slot.bank == 0 {
                slot.kind = kind;
            }
            slot.bank = (slot.bank + 1).min(3);
        }
    }

    /// How open a slot's flower is now (0 bud .. 1 open; past 1, going over), or None if nothing shows.
    /// A guanaco's bite at (u, row): the heads round it cropped, the ones in flower and the ones growing.
    pub fn crop(&mut self, u: f32, row: f32) {
        let i0 = (u * NX as f32) as i32;
        let j0 = row as i32;
        for j in (j0 - 1).max(0)..=(j0 + 1).min(NZ as i32 - 1) {
            for i in (i0 - 1).max(0)..=(i0 + 1).min(NX as i32 - 1) {
                let base = cell(i as usize, j as usize) * SLOTS;
                for s in &mut self.slots[base..base + SLOTS] {
                    if matches!(s.stage, Stage::Open | Stage::Growing) {
                        s.stage = Stage::Seeding;
                        s.age = 0.0;
                        s.pollinated = false;
                        s.cropped = true;
                    }
                }
            }
        }
    }

    pub fn shown(&self, s: usize) -> Option<(Stage, f32)> {
        let slot = &self.slots[s];
        let [_, grow, flower, seed] = slot.kind.times();
        let own = 0.75 + 0.5 * slot.own;
        match slot.stage {
            Stage::Waiting => None,
            Stage::Growing => Some((Stage::Growing, slot.age / (grow * own))),
            Stage::Open => Some((Stage::Open, slot.age / (flower * own))),
            Stage::Seeding => Some((Stage::Seeding, slot.age / (seed * own))),
        }
    }
}

/// What tending a seed for a step did.
#[derive(PartialEq)]
enum Tended {
    Nothing,
    Opened,
    /// A seed went on the wind.
    Seed,
}

/// One seed's step: waking when wet long enough (`wake`, the rule), growing, opening, setting seed.
/// `flood`: the water washes a seed out; `gust`: the wind can take a ripe seed.
fn tend(slot: &mut Slot, wet: f32, dt: f32, wake: bool, flood: bool, gust: bool) -> Tended {
    let [wake_s, grow, flower, seed] = slot.kind.times();
    let own = 0.75 + 0.5 * slot.own;
    match slot.stage {
        Stage::Waiting => {
            if flood && slot.bank > 0 {
                slot.bank -= 1;
            }
            if wake && wet > WAKE && slot.bank > 0 {
                slot.soak += dt * (wet / 6.0).min(1.5);
                if slot.soak > wake_s * own {
                    *slot = Slot {
                        stage: Stage::Growing,
                        age: 0.0,
                        soak: 0.0,
                        pollinated: false,
                        flown: false,
                        ..*slot
                    };
                }
            } else {
                slot.soak = (slot.soak - dt * 0.5).max(0.0);
            }
            Tended::Nothing
        }
        Stage::Growing => {
            slot.age += dt;
            // not yet rooted when the ground dries: it withers where it stands
            if wet < 0.15 && slot.age < grow * 0.5 {
                slot.stage = Stage::Waiting;
                slot.bank = slot.bank.saturating_sub(1);
                slot.age = 0.0;
                Tended::Nothing
            } else if slot.age > grow * own {
                slot.stage = Stage::Open;
                slot.age = 0.0;
                Tended::Opened
            } else {
                Tended::Nothing
            }
        }
        Stage::Open => {
            // the sun shortens a flower's days once its ground is dry
            slot.age += dt * if wet < 0.3 { 1.4 } else { 1.0 };
            if slot.age > flower * own {
                slot.stage = Stage::Seeding;
                slot.age = 0.0;
            }
            Tended::Nothing
        }
        Stage::Seeding => going_over(slot, dt, seed * own, seed * 0.3, gust),
    }
}

/// A flower gone over, setting seed for `last` seconds (ripe after `ripe`).
fn going_over(slot: &mut Slot, dt: f32, last: f32, ripe: f32, gust: bool) -> Tended {
    slot.age += dt;
    // a gust takes the ripe seed off the head early
    if slot.pollinated && !slot.flown && slot.age > ripe && gust {
        slot.flown = true;
        return Tended::Seed;
    }
    if slot.age <= last {
        return Tended::Nothing;
    }
    // a pollinated flower leaves its seed in the ground (and some to the wind), an unpollinated one
    // leaves none: the bank runs down
    let fly = slot.pollinated && !slot.flown;
    slot.bank = if slot.pollinated {
        (slot.bank + 1).min(3)
    } else {
        slot.bank.saturating_sub(1)
    };
    slot.stage = Stage::Waiting;
    slot.age = 0.0;
    slot.soak = 0.0;
    slot.cropped = false;
    if fly {
        Tended::Seed
    } else {
        Tended::Nothing
    }
}

/// How much of a rain over (u, row) reaches cell (i, j): 1 at its heart, 0 beyond its edge. A cloud
/// covers more ground the farther it is, so on the picture its patch is much the same size.
pub fn reach(u: f32, row: f32, i: usize, j: usize) -> f32 {
    let du = ((i as f32 + 0.5) / NX as f32 - u) / 0.26;
    let dr = (j as f32 + 0.5 - row) / (1.9 + row * 0.3);
    let d2 = du * du + dr * dr;
    if d2 >= 1.0 {
        0.0
    } else {
        let k = 1.0 - d2;
        k * k
    }
}

/// Whether a slot's ground holds no seed at all: open sand between the drifts of the bloom, and the near
/// plain thinner than the far, so the flowers come up in clumps with bare ground between.
fn bare(i: usize, j: usize, k: usize, r: f32) -> bool {
    let x = i as f32 / NX as f32;
    let y = j as f32;
    let gap = (x * 7.3 + y * 0.9).sin() + (x * 3.1 - y * 1.7 + 2.0).sin() * 0.8;
    gap > 1.1 || (j < 10 && (k == 3 || r < 0.25))
}

/// The height (m) a kind holds its flowers at.
pub fn stalk(kind: Kind) -> f32 {
    match kind {
        Kind::Ananuca => 0.16,
        Kind::Purple | Kind::Yellow => 0.09,
        Kind::Suspiro => 0.06,
    }
}

/// The kind of seed in a cell: the purple and the yellow forms of the pata de guanaco in great patches of
/// their own, mixed where they meet; añañucas in drifts; suspiros scattered.
fn kind_at(i: usize, j: usize, r: f32) -> Kind {
    let x = i as f32 / NX as f32;
    let y = j as f32 / NZ as f32;
    let patch = (x * 5.1 + y * 2.3).sin() + (x * 2.2 - y * 7.7 + 1.3).sin() * 0.8;
    let lily = (x * 9.0 + 2.0).sin() * (y * 6.0 + 0.4).cos();
    if lily > 0.55 && r < 0.6 {
        Kind::Ananuca
    } else if r > 0.86 {
        Kind::Suspiro
    } else if patch > 0.2 + (r - 0.5) * 0.8 {
        Kind::Yellow
    } else {
        Kind::Purple
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(d: &mut Desert, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            d.step(1.0 / 60.0);
            d.events.clear();
        }
    }

    #[test]
    fn rain_wakes_a_bloom_and_dry_ground_stays_bare() {
        let mut d = Desert::new(7);
        d.soak(0.5, 6.0, 12.0);
        run(&mut d, 9.0);
        let open = d.open_count();
        assert!(open > 40, "a soaked patch blooms ({open} open)");
        // a cell far from the rain stays bare
        let far = cell(0, 25) * SLOTS;
        assert!(d.shown(far).is_none());
    }

    #[test]
    fn without_the_rule_nothing_wakes() {
        let mut d = Desert::new(7);
        d.set(0, false);
        d.soak(0.5, 6.0, 12.0);
        run(&mut d, 9.0);
        assert_eq!(d.open_count(), 0);
    }

    #[test]
    fn the_rows_and_distances_agree() {
        for r in [0.0, 3.5, 12.0, 29.0] {
            assert!((row_of(z_of(r)) - r).abs() < 1e-3);
        }
    }
}
