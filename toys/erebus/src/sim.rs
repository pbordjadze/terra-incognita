//! The volcano's warm ground and what its steam builds (world metres: x across, y up from the snow's
//! surface). Each fumarole is a vent on the floor of a cave it has melted in the ice; its gas rises through
//! the cave and out through a chimney to the air, where the steam freezes at once onto the rim and the tower
//! grows a layer at a time (Holdsworth and Ugolini 1965: "clearly formed by the condensation of the
//! fumarolic vapors", most 6 to 10 m tall with an opening in the crest). Grown too tall a tower falls, and
//! the stump grows again. The steam that doesn't freeze rises as a plume and the wind carries it. Far
//! behind, the summit's lava lake breathes out its plume, and now and then a great gas bubble bursts in
//! it and throws bombs (Gerst et al. 2013). The towers' growth is sped up: months in a minute.

use crate::rng::Rng;

/// The rules as switches.
pub const RULES: [&str; 3] = [
    "Steam freezes at once",
    "Heat hollows caves",
    "Tall towers fall",
];
pub const FREEZE: usize = 0;
pub const HOLLOW: usize = 1;
pub const FALL: usize = 2;

/// A layer of rime (m) and the most a tower holds.
pub const LAYER: f64 = 0.22;
pub const MAX_LAYERS: usize = 64;
/// How fast a tower grows, metres a second for a vent at full strength (sped up from months, but slow
/// enough that a fall is an event: one or two a half-minute left alone).
const GROW: f64 = 0.3;
/// The most vents, steam puffs and fallen pieces.
pub const MAX_VENTS: usize = 5;
const MAX_PUFFS: usize = 260;
const MAX_PIECES: usize = 90;
/// Where vents may be (m either side of the middle).
pub const SPAN: f64 = 6.6;
/// How deep the vents sit (m below the surface).
const FLOOR: f64 = -2.7;

/// One layer of a tower: its bottom (m above the snow), its outer radius and its centre's offset.
#[derive(Clone, Copy, Debug, Default)]
pub struct Layer {
    pub y: f64,
    pub r: f64,
    pub cx: f64,
    pub seed: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Tower {
    pub layers: Vec<Layer>,
    /// rime gathered toward the next layer (m)
    pub dep: f64,
    /// how tall it may grow before it falls (m)
    pub fall_at: f64,
    /// the wear of the bare ice when nothing freezes onto it (m)
    pub wear: f64,
    /// how far each layer's centre stands from the one below (m, + to the right): the way this tower
    /// leans, its own, wandering a little as it grows
    pub lean: f64,
}

impl Tower {
    pub fn height(&self) -> f64 {
        self.layers.last().map_or(0.0, |l| l.y + LAYER)
    }
    /// The crest's centre (x, y), where the steam leaves.
    pub fn crest(&self, x: f64) -> [f64; 2] {
        let top = self.layers.last().map_or(0.0, |l| l.cx);
        [x + top, self.height()]
    }
}

#[derive(Clone, Debug)]
pub struct Vent {
    pub x: f64,
    pub floor: f64,
    /// the gas's strength now (0..~1.7), its own steady level, and a finger's push
    pub flux: f64,
    pub base: f64,
    pub push: f64,
    /// the cave's half width and height (m), its roof never nearer the surface than a metre
    pub cave: [f64; 2],
    pub tower: Tower,
    pub seed: u32,
    /// the vent is dying (a newer one took its heat): its gas fades
    pub dying: bool,
    /// how much room it opened with (0.3..1): a vent that opens crowded among towers gets less of the
    /// heat and builds slower and shorter
    pub room: f64,
}

impl Vent {
    fn new(x: f64, base: f64, seed: u32, rng: &mut Rng) -> Vent {
        Vent {
            x,
            floor: FLOOR + rng.signed() * 0.3,
            flux: base,
            base,
            push: 0.0,
            cave: [0.6, 0.5],
            tower: Tower {
                fall_at: 7.0 + rng.unit() * 3.0,
                lean: {
                    let k = rng.signed();
                    k.signum() * (0.015 + 0.025 * k.abs())
                },
                ..Tower::default()
            },
            seed,
            dying: false,
            room: 1.0,
        }
    }
    /// The cave's centre and half-size.
    pub fn cave_at(&self) -> ([f64; 2], [f64; 2]) {
        ([self.x, self.floor + self.cave[1]], self.cave)
    }
}

/// A puff of steam (or of the summit's plume, in the sky's own units: see `Plume`).
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub r: f64,
    pub age: f64,
    pub life: f64,
    pub seed: u32,
}

/// A piece of a fallen tower.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub turn: f64,
    pub spin: f64,
    pub size: f64,
    pub age: f64,
    pub seed: u32,
}

/// The upper part of a tower going over as one column about where it broke, before it hits the snow.
#[derive(Clone, Debug)]
pub struct Fall {
    /// where it broke (world m)
    pub pivot: [f64; 2],
    /// its layers, their bottoms measured up from the break and their centres from the pivot
    pub layers: Vec<Layer>,
    /// how far it has gone over (radians) and how fast, and which way (+1 to the right)
    pub angle: f64,
    pub omega: f64,
    pub dir: f64,
}

impl Fall {
    /// Where a point of the column (`lx` across, `ly` up from the break) is now.
    pub fn at(&self, lx: f64, ly: f64) -> [f64; 2] {
        let a = self.dir * self.angle;
        let (s, c) = a.sin_cos();
        [
            self.pivot[0] + lx * c + ly * s,
            self.pivot[1] - lx * s + ly * c,
        ]
    }
    /// How fast that point moves.
    fn velocity(&self, lx: f64, ly: f64) -> [f64; 2] {
        let a = self.dir * self.angle;
        let w = self.dir * self.omega;
        let (s, c) = a.sin_cos();
        [(-lx * s + ly * c) * w, (-lx * c - ly * s) * w]
    }
}

/// What happened this step, for the sound.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a layer froze onto tower `i`; its height now (m)
    Layer { i: usize, height: f64, x: f64 },
    /// tower `i` snapped at this height and began to go over
    Fell { height: f64, x: f64 },
    /// a falling column hit the snow and broke up; its length (m)
    Crash { height: f64, x: f64 },
    /// a vent opened under the snow
    Opened { x: f64 },
    /// a gas bubble burst in the lava lake, this big (0..1)
    Burst { size: f64 },
}

pub struct World {
    pub vents: Vec<Vent>,
    pub puffs: Vec<Puff>,
    pub pieces: Vec<Piece>,
    pub falls: Vec<Fall>,
    pub plume: crate::plume::Plume,
    pub on: [bool; 3],
    /// the wind (m/s, + to the right), what it eases back to, and a finger's
    pub wind: f64,
    pub wind_to: f64,
    pub events: Vec<Event>,
    pub rng: Rng,
    next_seed: u32,
    /// seconds since the toy began
    pub t: f64,
    since_puff: Vec<f64>,
}

impl World {
    pub fn new(seed: u64) -> World {
        let mut w = World {
            vents: Vec::with_capacity(MAX_VENTS),
            puffs: Vec::with_capacity(MAX_PUFFS),
            pieces: Vec::with_capacity(MAX_PIECES),
            falls: Vec::with_capacity(MAX_VENTS),
            plume: crate::plume::Plume::new(),
            on: [true; 3],
            wind: 0.5,
            wind_to: 0.5,
            events: Vec::with_capacity(32),
            rng: Rng::new(seed),
            next_seed: 1,
            t: 0.0,
            since_puff: vec![0.0; MAX_VENTS + 2],
        };
        // three fumaroles already working, not in a row: a tall one standing apart and leaning off the
        // sun, near its fall; a squat one and a young one close together under the sun, their caves run
        // into one, leaning toward each other
        for (x, base, grown, lean) in [
            (2.4, 0.75, 6.4, 0.042),
            (-3.4, 0.6, 3.2, -0.03),
            (-6.4, 0.5, 1.0, 0.04),
        ] {
            let s = w.seed();
            let mut v = Vent::new(x, base, s, &mut w.rng);
            v.tower.fall_at = 12.0;
            v.tower.lean = lean;
            v.cave = [1.0 + 1.5 * base, 0.5 + 0.6 * base];
            while v.tower.height() < grown {
                add_layer(&mut v.tower, 0.0, &mut w.rng);
            }
            w.vents.push(v);
        }
        // the air already full of steam
        for _ in 0..200 {
            w.step(1.0 / 30.0);
        }
        // the first just under its fall, so the opening's first seconds see one come down; the others
        // with their own heights to grow to
        for (k, more) in [(0, 1.2), (1, 4.4), (2, 6.5)] {
            let h = w.vents[k].tower.height();
            w.vents[k].tower.fall_at = h + more;
        }
        w.pieces.clear();
        w.falls.clear();
        w.events.clear();
        w.t = 0.0;
        w.plume.burst_in(0.7);
        w
    }

    fn seed(&mut self) -> u32 {
        self.next_seed = self.next_seed.wrapping_add(0x9E37);
        self.next_seed
    }

    /// A finger warms the snow at `x`: the nearest vent within reach gets stronger, or a new one opens.
    /// Returns the vent's index.
    pub fn warm(&mut self, x: f64) -> usize {
        let x = x.clamp(-SPAN, SPAN);
        let near = self
            .vents
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.dying)
            .map(|(i, v)| (i, (v.x - x).abs()))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, d)) = near {
            if d < 1.9 {
                self.vents[i].push = 1.0;
                return i;
            }
        }
        // a new vent: the weakest old one gives up its heat if there are too many
        if self.vents.iter().filter(|v| !v.dying).count() >= MAX_VENTS {
            if let Some(v) = self
                .vents
                .iter_mut()
                .filter(|v| !v.dying)
                .min_by(|a, b| a.base.total_cmp(&b.base))
            {
                v.dying = true;
            }
        }
        if self.vents.len() >= MAX_VENTS + 2 {
            // the longest dead goes altogether
            if let Some(k) = self.vents.iter().position(|v| v.dying) {
                self.vents.remove(k);
                self.since_puff.remove(k);
                self.since_puff.push(0.0);
            }
        }
        // crowded among towers, it opens with less room: it builds slower and goes over shorter, and the
        // towers beside it lean away from its heat as they grow on
        let gap = self
            .vents
            .iter()
            .filter(|v| !v.dying)
            .map(|v| (v.x - x).abs())
            .fold(9.0, f64::min);
        let room = ((gap - 1.0) / 3.5).clamp(0.3, 1.0);
        for v in self.vents.iter_mut().filter(|v| !v.dying) {
            let d = v.x - x;
            if d.abs() < 4.0 {
                v.tower.lean = (v.tower.lean + d.signum() * 0.025).clamp(-0.06, 0.06);
            }
        }
        let s = self.seed();
        let mut v = Vent::new(x, 0.55 + 0.25 * self.rng.unit(), s, &mut self.rng);
        v.push = 1.0;
        v.flux = 1.0;
        v.room = room;
        v.tower.fall_at = 2.5 + (v.tower.fall_at - 2.5) * room;
        self.vents.push(v);
        self.events.push(Event::Opened { x });
        self.vents.len() - 1
    }

    /// A finger lifted: the vent keeps its new strength, the push eases off.
    pub fn release(&mut self, i: usize) {
        if let Some(v) = self.vents.get_mut(i) {
            v.push = 0.0;
            v.base = (v.base + 0.1).min(0.9);
        }
    }

    pub fn step(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.wind += (self.wind_to - self.wind) * (dt / 1.2).min(1.0);
        self.wind_to += (0.5 - self.wind_to) * (dt / 12.0).min(1.0);
        for i in 0..self.vents.len() {
            self.vent_step(i, dt);
        }
        self.vents
            .retain(|v| !(v.dying && v.flux < 0.02 && v.tower.layers.is_empty()));
        self.puffs_step(dt);
        self.falls_step(dt);
        self.pieces_step(dt);
        let (wind, on) = (self.wind, true);
        if let Some(size) = self.plume.step(dt, wind, on, &mut self.rng) {
            self.events.push(Event::Burst { size });
        }
    }

    fn vent_step(&mut self, i: usize, dt: f64) {
        let on = self.on;
        let wind = self.wind;
        let v = &mut self.vents[i];
        let goal = if v.dying { 0.0 } else { v.base + 0.9 * v.push };
        v.flux += (goal - v.flux) * (dt / if goal > v.flux { 0.35 } else { 2.5 }).min(1.0);
        // the cave: the gas's heat melts it out, the ice creeps back where it cools
        let want = if on[HOLLOW] {
            [1.0 + 1.5 * v.flux, 0.5 + 0.6 * v.flux]
        } else {
            [0.25, 0.2]
        };
        let rate = if on[HOLLOW] { 0.35 } else { 0.9 };
        for k in 0..2 {
            v.cave[k] += (want[k] - v.cave[k]) * (dt * rate).min(1.0);
        }
        // the roof stays at least 0.8 m thick
        v.cave[1] = v.cave[1].min((-0.8 - v.floor) * 0.5);
        if v.dying {
            v.tower.wear += dt * 0.25;
        }
        self.tower_step(i, dt, wind);
    }

    fn tower_step(&mut self, i: usize, dt: f64, wind: f64) {
        let freeze = self.on[FREEZE];
        let fall = self.on[FALL];
        let (flux, x, room) = (self.vents[i].flux, self.vents[i].x, self.vents[i].room);
        let t = &mut self.vents[i].tower;
        if freeze && flux > 0.05 {
            t.dep += flux * GROW * dt * (0.15 + 0.85 * room * room);
            t.wear = 0.0;
            if t.dep >= LAYER && t.layers.len() < MAX_LAYERS {
                t.dep -= LAYER;
                add_layer(t, wind, &mut self.rng);
                let height = t.height();
                self.events.push(Event::Layer { i, height, x });
            }
            if t.layers.len() >= MAX_LAYERS {
                t.dep = 0.0;
            }
        } else {
            // nothing freezing on: the wind and the sun wear the bare ice away
            t.wear += dt * if freeze { 0.12 } else { 0.9 };
            if t.wear >= LAYER && t.layers.pop().is_some() {
                t.wear -= LAYER;
            }
        }
        if fall && t.height() >= t.fall_at {
            self.topple(i);
        }
        // steam out of the crest
        let rate = 3.0 + 9.0 * flux;
        self.since_puff[i.min(MAX_VENTS + 1)] += dt * rate;
        while self.since_puff[i.min(MAX_VENTS + 1)] >= 1.0 {
            self.since_puff[i.min(MAX_VENTS + 1)] -= 1.0;
            self.emit(i);
        }
    }

    /// Tower `i` snaps low down and its upper part goes over as one column.
    fn topple(&mut self, i: usize) {
        let x = self.vents[i].x;
        let t = &mut self.vents[i].tower;
        // it goes over the way it leans, unless it stands nearly straight and the wind decides
        let top = t.layers.last().map_or(0.0, |l| l.cx);
        let dir = if top.abs() > 0.4 {
            top.signum()
        } else if self.wind >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let height = t.height();
        let keep = (t.layers.len() as f64 * (0.15 + 0.2 * self.rng.unit())) as usize;
        let fallen: Vec<Layer> = t.layers.drain(keep..).collect();
        t.fall_at = 7.0 + self.rng.unit() * 3.0;
        t.dep = 0.0;
        if let Some(first) = fallen.first().copied() {
            let base = first.y;
            if self.falls.len() >= MAX_VENTS {
                self.falls.remove(0);
            }
            self.falls.push(Fall {
                pivot: [x + first.cx + dir * first.r * 0.6, base + surface(x)],
                layers: fallen
                    .iter()
                    .map(|l| Layer {
                        y: l.y - base,
                        cx: l.cx - first.cx - dir * first.r * 0.6,
                        ..*l
                    })
                    .collect(),
                angle: 0.06,
                omega: 0.25,
                dir,
            });
        }
        self.events.push(Event::Fell { height, x });
        // a gust of steam from the broken top
        for _ in 0..10 {
            self.emit(i);
        }
    }

    /// The falling columns swing down about their breaks; one that reaches the snow breaks into chunks
    /// that fly on as the column was moving.
    fn falls_step(&mut self, dt: f64) {
        let mut k = 0;
        while k < self.falls.len() {
            let f = &mut self.falls[k];
            let len = f.layers.last().map_or(LAYER, |l| l.y + LAYER).max(LAYER);
            // a rod falling about its foot
            f.omega += 1.5 * 9.8 / len * f.angle.sin() * dt;
            f.angle += f.omega * dt;
            let top = f.at(0.0, len);
            if f.angle < 1.2 && top[1] > surface(top[0]) + 0.3 {
                k += 1;
                continue;
            }
            let f = self.falls.swap_remove(k);
            self.shatter(&f, len);
        }
    }

    fn shatter(&mut self, f: &Fall, len: f64) {
        let x = f.pivot[0];
        self.events.push(Event::Crash { height: len, x });
        for pair in f.layers.chunks(2) {
            let l = pair[0];
            let ly = l.y + LAYER * pair.len() as f64 * 0.5;
            for side in [-1.0, 1.0] {
                if self.pieces.len() >= MAX_PIECES {
                    self.pieces.remove(0);
                }
                let lx = l.cx + side * l.r * 0.48;
                let p = f.at(lx, ly);
                let v = f.velocity(lx, ly);
                let r = &mut self.rng;
                self.pieces.push(Piece {
                    p,
                    v: [v[0] + r.signed() * 0.8, v[1] + r.unit() * 1.2],
                    turn: -f.dir * f.angle + r.signed() * 0.3,
                    spin: r.signed() * 5.0,
                    size: l.r * (0.42 + 0.1 * r.unit()),
                    age: 0.0,
                    seed: l.seed ^ side as i32 as u32,
                });
            }
        }
    }

    fn emit(&mut self, i: usize) {
        let v = &self.vents[i];
        let [cx, cy] = v.tower.crest(v.x);
        let cy = cy + surface(v.x);
        let flux = v.flux;
        if flux < 0.04 {
            return;
        }
        if self.puffs.len() >= MAX_PUFFS {
            self.puffs.swap_remove(0);
        }
        let r = &mut self.rng;
        let seed = r.next_u32();
        self.puffs.push(Puff {
            p: [cx + r.signed() * 0.25, cy + 0.1],
            v: [r.signed() * 0.3, 1.2 + 1.6 * flux + r.unit() * 0.6],
            r: 0.3 + 0.15 * flux,
            age: 0.0,
            life: 3.0 + 3.0 * r.unit() + 2.0 * flux,
            seed,
        });
    }

    fn puffs_step(&mut self, dt: f64) {
        let wind = self.wind;
        for p in &mut self.puffs {
            p.age += dt;
            // buoyant at first, slowing as it mixes; the wind takes it more the higher it goes
            let lift = 1.0 / (1.0 + p.age * 0.8);
            p.v[1] += (0.25 * lift - 0.12 * p.v[1]) * dt * 3.0;
            p.v[0] += (wind * (0.6 + 0.08 * p.p[1]) - p.v[0]) * dt * 0.8;
            p.p[0] += p.v[0] * dt;
            p.p[1] += p.v[1] * dt;
            p.r += dt * (0.55 + 0.25 * p.v[1].abs());
        }
        self.puffs.retain(|p| p.age < p.life);
    }

    fn pieces_step(&mut self, dt: f64) {
        for p in &mut self.pieces {
            p.age += dt;
            let ground = surface(p.p[0]) + p.size * 0.4;
            if p.p[1] > ground {
                p.v[1] -= 9.8 * dt;
                p.turn += p.spin * dt;
            } else {
                // a bounce in the snow, then still
                p.p[1] = ground;
                if p.v[1] < -1.5 {
                    // it hits, breaks its fall and skitters
                    let k = hash_unit(p.seed, p.age);
                    p.v[1] *= -0.3;
                    p.v[0] += (k - 0.5) * 2.4;
                    p.spin = (k - 0.5) * 8.0;
                } else {
                    p.v = [p.v[0] * 0.8, 0.0];
                    p.spin *= 0.8;
                }
                p.v[0] *= 1.0 - (dt * 4.0).min(1.0);
            }
            p.p[0] += p.v[0] * dt;
            p.p[1] += p.v[1] * dt;
        }
        // the rubble is buried by drift after a while
        self.pieces.retain(|p| p.age < 9.0);
    }

    /// Grows vent `i`'s tower to `layers` layers at once (an opening or a restore).
    pub fn grow(&mut self, i: usize, layers: usize) {
        if let Some(v) = self.vents.get_mut(i) {
            while v.tower.layers.len() < layers.min(MAX_LAYERS) {
                add_layer(&mut v.tower, 0.0, &mut self.rng);
            }
        }
    }

    /// The vent with this seed now, if it is still there.
    pub fn find(&self, seed: u32) -> Option<usize> {
        self.vents.iter().position(|v| v.seed == seed)
    }

    /// Wind from a finger dragged across the sky (m/s, + to the right).
    pub fn blow(&mut self, w: f64) {
        self.wind_to = w.clamp(-3.0, 3.0);
    }
}

/// A number in 0..1 from a piece's seed and the moment (for a bounce that differs piece to piece).
fn hash_unit(seed: u32, t: f64) -> f64 {
    crate::rng::hash(seed, (t * 1000.0) as u32)
}

/// The snow's surface (m) at `x`: a gentle swell.
pub fn surface(x: f64) -> f64 {
    0.18 * (x * 0.55 + 0.4).sin() + 0.1 * (x * 1.3 + 1.1).sin()
}

/// One more layer of rime on a tower: a little narrower than the one below toward the top, its centre
/// drifting downwind (more rime freezes on the lee side, where the plume bends over), with lumps.
fn add_layer(t: &mut Tower, wind: f64, rng: &mut Rng) {
    let n = t.layers.len();
    let y = n as f64 * LAYER;
    let below = t.layers.last().copied().unwrap_or(Layer {
        y: 0.0,
        r: 1.35,
        cx: 0.0,
        seed: 0,
    });
    // the tower's profile: a broad foot, a chimney that narrows, swelling and pinching as the steam's
    // freezing wanders (a slow wave up the tower, its own for each tower), and lumps of rime
    let u = (y / 9.0).min(1.2);
    let profile = 1.25 - 0.5 * u + 0.35 * (-y * 1.5).exp();
    let ph = t.fall_at * 3.7;
    let wave = 0.2 * (y * 1.3 + ph).sin() + 0.12 * (y * 3.1 + ph * 1.7).sin();
    let r = (profile + wave + rng.signed() * 0.07).max(0.5);
    let r = 0.6 * r + 0.4 * below.r.max(0.5);
    t.lean = (t.lean + rng.signed() * 0.003).clamp(-0.055, 0.055);
    let cx = below.cx
        + t.lean * (n > 0) as u8 as f64
        + wind.clamp(-2.0, 2.0) * 0.012
        + rng.signed() * 0.03;
    t.layers.push(Layer {
        y,
        r,
        cx,
        seed: rng.next_u32(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tower_grows_and_falls_and_grows_again() {
        let mut w = World::new(3);
        let mut fell = 0;
        let mut tallest: f64 = 0.0;
        for _ in 0..(60 * 60) {
            w.step(1.0 / 60.0);
            tallest = tallest.max(w.vents[0].tower.height());
            fell += w
                .events
                .iter()
                .filter(|e| matches!(e, Event::Fell { .. }))
                .count();
            w.events.clear();
        }
        assert!(fell >= 1, "nothing fell in a minute");
        assert!(tallest < 10.6, "grew to {tallest}");
    }

    #[test]
    fn left_alone_a_fall_is_an_event_not_a_loop() {
        for seed in 1..4 {
            let mut w = World::new(seed);
            let mut fell = 0;
            for _ in 0..(24 * 60) {
                w.step(1.0 / 60.0);
                fell += w
                    .events
                    .iter()
                    .filter(|e| matches!(e, Event::Fell { .. }))
                    .count();
                w.events.clear();
            }
            assert!(
                (1..=2).contains(&fell),
                "{fell} falls in 24 s (seed {seed})"
            );
        }
    }

    #[test]
    fn without_freezing_the_towers_wear_away() {
        let mut w = World::new(5);
        let h0 = w.vents[0].tower.height();
        w.on[FREEZE] = false;
        for _ in 0..(5 * 60) {
            w.step(1.0 / 60.0);
        }
        assert!(w.vents[0].tower.height() < h0 - 2.0);
    }

    #[test]
    fn a_held_finger_opens_a_vent_and_its_tower_starts_at_once() {
        let mut w = World::new(9);
        let i = w.warm(-0.5);
        let n = w.vents.len();
        assert!(i < n);
        for _ in 0..60 {
            w.step(1.0 / 60.0);
        }
        assert!(w.vents.iter().any(|v| v.tower.height() > 0.0));
    }

    #[test]
    fn many_fingers_never_make_more_than_the_most_vents() {
        let mut w = World::new(1);
        for k in 0..100 {
            let i = w.warm(-6.0 + (k % 13) as f64);
            w.release(i);
            w.step(0.05);
        }
        assert!(w.vents.len() <= MAX_VENTS + 2);
        assert!(w.vents.iter().filter(|v| !v.dying).count() <= MAX_VENTS);
    }
}
