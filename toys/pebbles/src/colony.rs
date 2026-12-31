//! The colony: a nest of stones at each seat's edge, its one penguin (the mate is away at sea, as it is
//! for most of the incubation), and the loose stones of the moraine between them. A penguin carries one
//! stone at a time, in its bill, from the moraine or from another bird's nest; a nest left alone gives up
//! its stones every time, a nest whose bird sits dozing nearly every time, and a nest whose bird is
//! watching fights back with its bill and flippers (Morandini et al. 2021, at Cape Royds and Cape Crozier:
//! `SOURCES.md`). When the snow melts the water rises over the low nests; the highest stays dry.
//!
//! Distances are screen points; `u` is a stone's size, so the colony is the same on a phone and an iPad.

pub use crate::rng::Rng;

/// Seconds a round lasts, and when its melt begins and when the water stops rising.
pub const ROUND: f64 = 58.0;
pub const MELT: f64 = 40.0;
pub const RISEN: f64 = 55.0;
/// Stones each nest starts a round with, and loose on the moraine for each seat.
pub const START: usize = 10;
pub const LOOSE_EACH: usize = 20;
/// A nest's tiers: how many stones each ring holds as the nest climbs.
const TIER: [usize; 9] = [12, 11, 10, 9, 8, 7, 6, 5, 4];
/// The most stones a nest can hold (past it, a stone brought rolls off: it goes back to the moraine).
pub const MOST: usize = 72;
/// Stones kept off the table, brought on while "Stones run short" is off.
pub const RESERVE: usize = 60;

/// The real rules, each a switch.
pub const RULES: [&str; 3] = [
    "A watched nest fights back",
    "Stones run short",
    "One stone at a time",
];

/// How long a thief and an owner tug at one stone (s).
pub const TUG: f64 = 1.3;

/// How much larger than a stone's size a figure's unit is.
pub const FIGURE: f64 = 1.25;
/// How far a standing figure's middle (its hip) is from its feet, in figure units.
pub const HIP: f64 = 2.6;

/// Where a stone kept off the table is.
pub const OFF: [f64; 2] = [-1e4, -1e4];

/// Where a stone is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where {
    /// loose on the moraine, here
    Loose([f64; 2]),
    /// in a seat's nest
    Nest(usize),
    /// in a seat's penguin's bill
    Bill(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub at: Where,
    /// where it is drawn now (x, y, height), easing toward where it is
    pub drawn: [f64; 3],
    /// its look: size (of u), its two radii's ratio, its turn, its grey, its own pattern
    pub size: f64,
    pub long: f64,
    pub turn: f64,
    pub grey: f32,
    pub seed: f32,
}

/// What a penguin is taking: a loose stone, or a stone off a seat's nest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prize {
    Loose(usize),
    Nest(usize),
}

/// What a penguin is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// on its nest, over the eggs
    Sitting,
    /// walking to a loose stone (its index)
    Fetching(usize),
    /// walking to a rival's nest to take a stone
    Raiding(usize),
    /// taking it (until)
    Taking(Prize, f64),
    /// walking home, with or without a stone
    Home,
    /// at a watched nest: the thief and the owner both have the top stone in their bills and tug at it
    /// (the nest, until, whether the thief comes away with it)
    Tugging(usize, f64, bool),
    /// driven off by a nest's owner: flinching (until), then home
    Beaten(f64),
    /// the melt has come: standing in the water, or (the driest) in the ecstatic display
    Wet,
    Display,
}

#[derive(Clone, Copy, Debug)]
pub struct Penguin {
    pub p: [f64; 2],
    pub doing: Doing,
    /// which way it faces on the screen (unit)
    pub face: [f64; 2],
    /// the stones in its bill (indices; one, or three with "One stone at a time" off)
    pub bill: [Option<usize>; 3],
    /// its stride (cycles) and how lately it struck at a thief (s)
    pub stride: f64,
    pub struck: f64,
    /// the computer's bird: watching or dozing on its nest, and when it next thinks
    pub alert: bool,
    pub think: f64,
    /// driven off: the shove it took (pt a second, dying away) and when it began tumbling (s)
    pub knock: [f64; 2],
    pub tumble: f64,
}

impl Penguin {
    pub fn carrying(&self) -> usize {
        self.bill.iter().flatten().count()
    }
    pub fn home(&self) -> bool {
        self.doing == Doing::Sitting
    }
}

/// What happened in a step, for the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a stone laid on a nest, at its tier
    Laid { seat: usize, tier: usize },
    /// a stone picked up off the moraine
    Picked { seat: usize },
    /// a stone taken from `from`'s nest by `by`
    Stolen { from: usize, by: usize },
    /// an owner striking a thief
    Struck { seat: usize },
    /// a footfall
    Step { seat: usize },
    /// a nest the water has reached
    Flooded { seat: usize },
}

/// How a seat is played: by someone's fingers, or by the colony itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hand {
    pub human: bool,
    /// a finger held on the nest: the bird watches
    pub guard: bool,
    /// when a finger last touched this seat (s)
    pub last: f64,
}

pub struct Colony {
    pub stones: Vec<Stone>,
    pub nests: Vec<Vec<usize>>,
    pub birds: Vec<Penguin>,
    pub hands: Vec<Hand>,
    /// the nests' centres (pt) and the stone size (pt)
    pub centre: Vec<[f64; 2]>,
    pub u: f64,
    pub size: [f64; 2],
    /// the water's height (pt; under the ground when below 0)
    pub water: f64,
    pub flooded: Vec<bool>,
    /// when each nest last lost a stone (the round's clock, s)
    pub robbed: Vec<f64>,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    pub rng: Rng,
    /// the round's clock (s since it began)
    pub clock: f64,
    /// where the moraine's stones lie in drifts this round
    drifts: Vec<[f64; 2]>,
}

/// A stone's size in pt for a screen.
pub fn unit(size: [f64; 2]) -> f64 {
    (size[0].min(size[1]) / 35.0).clamp(6.5, 34.0)
}

/// A tier's height, in stones' sizes: each ring laid on the one below.
pub const STEP: f64 = 0.95;

/// A nest's height (pt) for its count of stones: its full tiers, and the share of the one being laid.
pub fn height(n: usize, u: f64) -> f64 {
    let mut left = n as f64;
    let mut tiers = 0.0;
    for c in TIER {
        if left <= 0.0 {
            break;
        }
        tiers += (left / c as f64).min(1.0);
        left -= c as f64;
    }
    (tiers + 1.0) * STEP * u
}

/// Where the k-th stone of a nest lies, round its centre: (dx, dy, height), and its tier.
pub fn slot(k: usize, u: f64) -> ([f64; 3], usize) {
    let mut first = 0;
    for (tier, c) in TIER.iter().enumerate() {
        if k < first + c {
            let i = k - first;
            let a =
                std::f64::consts::TAU * (i as f64 + 0.5 * tier as f64) / *c as f64 + tier as f64;
            // the rings close in as they climb, a mound with a bowl in it
            let r = u * (3.0 - 0.34 * tier as f64);
            let wob = ((k * 7919) % 13) as f64 / 13.0 - 0.5;
            let rr = r + wob * 0.35 * u;
            return ([rr * a.cos(), rr * a.sin(), tier as f64 * STEP * u], tier);
        }
        first += c;
    }
    ([0.0, 0.0, 0.0], 0)
}

impl Colony {
    pub fn new(seats: &crate::game::Seats, size: [f64; 2], seed: u64) -> Colony {
        let n = seats.len();
        let mut c = Colony {
            stones: Vec::new(),
            nests: vec![Vec::new(); n],
            birds: Vec::new(),
            hands: vec![Hand::default(); n],
            centre: Vec::new(),
            u: unit(size),
            size,
            water: -10.0,
            flooded: vec![false; n],
            robbed: vec![-10.0; n],
            on: [true; 3],
            events: Vec::new(),
            rng: Rng::new(seed),
            clock: 0.0,
            drifts: Vec::new(),
        };
        c.lay_out(seats);
        let total = n * (START + LOOSE_EACH) + RESERVE;
        for _ in 0..total {
            let s = c.new_stone();
            c.stones.push(s);
        }
        c.birds = (0..n)
            .map(|i| Penguin {
                p: c.centre[i],
                doing: Doing::Sitting,
                face: crate::game::frame(seats.seat(i)).1,
                bill: [None; 3],
                stride: 0.0,
                struck: -10.0,
                alert: false,
                think: 0.5 + i as f64 * 0.4,
                knock: [0.0, 0.0],
                tumble: -10.0,
            })
            .collect();
        c.deal(true);
        c
    }

    fn new_stone(&mut self) -> Stone {
        let r = &mut self.rng;
        // the moraine's stones: dark basalt and kenyte mostly, a few pale ones
        let grey = if r.unit() < 0.18 {
            0.62 + 0.2 * r.unit()
        } else {
            0.2 + 0.28 * r.unit()
        };
        Stone {
            at: Where::Loose([0.0, 0.0]),
            drawn: [0.0, 0.0, 0.0],
            size: 0.62 + 0.3 * r.unit(),
            long: 1.0 + 0.45 * r.unit(),
            turn: r.unit() * std::f64::consts::PI,
            grey: grey as f32,
            seed: (r.unit() * 1000.0) as f32,
        }
    }

    /// The nests' places for this screen.
    pub fn lay_out(&mut self, seats: &crate::game::Seats) {
        self.u = unit(self.size);
        let u = self.u;
        self.centre = seats
            .iter()
            .map(|s| {
                let [across, deep] = s.size();
                // near the player's edge, past their row of rounds won: clear of the home bar and the
                // back swipe, and never more than halfway into the seat
                let inset = (10.0 * u).min(0.55 * deep);
                s.to_screen([across * 0.5, inset])
            })
            .collect();
    }

    /// A screen of a new size: everything moves with it.
    pub fn resize(&mut self, seats: &crate::game::Seats, size: [f64; 2]) {
        let k = [
            size[0] / self.size[0].max(1.0),
            size[1] / self.size[1].max(1.0),
        ];
        let ku = unit(size) / self.u.max(1e-6);
        self.size = size;
        self.lay_out(seats);
        for d in &mut self.drifts {
            *d = [d[0] * k[0], d[1] * k[1]];
        }
        for s in &mut self.stones {
            if let Where::Loose(p) = &mut s.at {
                *p = [p[0] * k[0], p[1] * k[1]];
            }
            s.drawn = [s.drawn[0] * k[0], s.drawn[1] * k[1], s.drawn[2] * ku];
        }
        for b in &mut self.birds {
            b.p = [b.p[0] * k[0], b.p[1] * k[1]];
        }
        self.water *= ku;
    }

    /// A place in the open, away from the nests.
    fn open_spot(&mut self, margin: f64) -> [f64; 2] {
        let [w, h] = self.size;
        let u = self.u;
        for _ in 0..24 {
            let a = self.rng.unit() * std::f64::consts::TAU;
            let r = self.rng.unit().sqrt();
            let p = [
                w * 0.5 + a.cos() * r * (w * 0.5 - margin * u).max(u),
                h * 0.5 + a.sin() * r * (h * 0.5 - margin * u).max(u),
            ];
            if self.centre.iter().all(|c| dist(*c, p) > 8.5 * u) {
                return p;
            }
        }
        [w * 0.5, h * 0.5]
    }

    /// A loose place on the moraine: the stones lie in drifts, as the ice left them.
    fn moraine_spot(&mut self) -> [f64; 2] {
        let u = self.u;
        if self.drifts.is_empty() {
            for _ in 0..8 {
                let p = self.open_spot(8.0);
                self.drifts.push(p);
            }
        }
        let k = (self.rng.unit() * self.drifts.len() as f64) as usize;
        let c = self.drifts[k.min(self.drifts.len() - 1)];
        for _ in 0..12 {
            let a = self.rng.unit() * std::f64::consts::TAU;
            let r = 5.5 * u * self.rng.unit().sqrt();
            let p = [c[0] + a.cos() * r, c[1] + a.sin() * r];
            let inside = p[0] > 2.0 * u
                && p[1] > 2.0 * u
                && p[0] < self.size[0] - 2.0 * u
                && p[1] < self.size[1] - 2.0 * u;
            if inside && self.centre.iter().all(|q| dist(*q, p) > 8.0 * u) {
                return p;
            }
        }
        self.open_spot(7.0)
    }

    /// A new round's stones: each nest its few, the rest strewn on the moraine. `now`: put them there at
    /// once (the opening), or let them travel there (a new round).
    pub fn deal(&mut self, now: bool) {
        let n = self.nests.len();
        self.drifts.clear();
        for nest in &mut self.nests {
            nest.clear();
        }
        let loose = if self.on[1] {
            LOOSE_EACH * n
        } else {
            LOOSE_EACH * n + 8
        };
        for i in 0..self.stones.len() {
            let at = if i < START * n {
                self.nests[i % n].push(i);
                Where::Nest(i % n)
            } else if i < START * n + loose {
                Where::Loose(self.moraine_spot())
            } else {
                // kept back: the moraine holds only so many
                Where::Loose(OFF)
            };
            self.stones[i].at = at;
        }
        for (i, b) in self.birds.iter_mut().enumerate() {
            b.doing = Doing::Sitting;
            b.bill = [None; 3];
            b.p = self.centre[i];
            b.think = 0.3 + 0.5 * i as f64;
            b.struck = -10.0;
            b.knock = [0.0, 0.0];
            b.tumble = -10.0;
        }
        self.flooded = vec![false; n];
        self.robbed = vec![-10.0; n];
        self.clock = 0.0;
        if now {
            for i in 0..self.stones.len() {
                self.stones[i].drawn = self.target(i);
            }
        }
    }

    /// Where stone `i` belongs now (x, y, height).
    pub fn target(&self, i: usize) -> [f64; 3] {
        match self.stones[i].at {
            Where::Loose(p) => [p[0], p[1], 0.0],
            Where::Nest(s) => {
                let k = self.nests[s].iter().position(|&j| j == i).unwrap_or(0);
                let (d, _) = slot(k, self.u);
                let c = self.centre[s];
                [c[0] + d[0], c[1] + d[1], d[2]]
            }
            Where::Bill(s) => {
                let b = &self.birds[s];
                let k = b.bill.iter().position(|&j| j == Some(i)).unwrap_or(0) as f64;
                let reach = 3.1 * self.u + k * 0.9 * self.u;
                // held out in front of the bill (the figure lies flat, its head away from its seat)
                [
                    b.p[0] + b.face[0] * reach * 0.55 + self.up(s)[0] * reach,
                    b.p[1] + b.face[1] * reach * 0.55 + self.up(s)[1] * reach,
                    self.lift(s) + 0.4 * self.u,
                ]
            }
        }
    }

    /// A seat's "up" on the screen: its penguin figure's head points away from its player.
    pub fn up(&self, s: usize) -> [f64; 2] {
        let c = self.centre[s];
        let [w, h] = self.size;
        // from the seat's edge inward: the centre's direction from the nest, snapped to the edge's normal
        let d = [w * 0.5 - c[0], h * 0.5 - c[1]];
        if (d[0] / w).abs() > (d[1] / h).abs() {
            [d[0].signum(), 0.0]
        } else {
            [0.0, d[1].signum()]
        }
    }

    /// How high a seat's penguin stands: on its nest's top when home, on the ground when out.
    pub fn lift(&self, s: usize) -> f64 {
        let b = &self.birds[s];
        let on = dist(b.p, self.centre[s]) < 1.5 * self.u;
        if on {
            height(self.nests[s].len(), self.u)
        } else {
            0.0
        }
    }

    /// Where a bird's body is on the table: on its nest when home, else its hip above its feet.
    pub fn body(&self, s: usize) -> [f64; 2] {
        let b = &self.birds[s];
        if matches!(b.doing, Doing::Sitting | Doing::Display) {
            return self.centre[s];
        }
        let up = self.up(s);
        let k = HIP * FIGURE * self.u;
        [b.p[0] + up[0] * k, b.p[1] + up[1] * k]
    }

    /// The thief tugging at nest `r`'s top stone with its owner, if one is, and how far the tug has gone
    /// (0..1).
    pub fn tug(&self, r: usize) -> Option<(usize, f64)> {
        self.birds
            .iter()
            .enumerate()
            .find_map(|(s, b)| match b.doing {
                Doing::Tugging(n, until, _) if n == r => {
                    Some((s, (1.0 - (until - self.clock) / TUG).clamp(0.0, 1.0)))
                }
                _ => None,
            })
    }

    pub fn watched(&self, s: usize) -> bool {
        let b = &self.birds[s];
        b.home() && (self.hands[s].guard || (!self.hands[s].human && b.alert))
    }

    /// With "Stones run short" off, a stone taken from the moraine is replaced: one more slides in from
    /// the table's edge.
    pub fn replenish(&mut self) {
        if self.on[1] {
            return;
        }
        let Some(i) = self.stones.iter().position(|s| s.at == Where::Loose(OFF)) else {
            return;
        };
        let p = self.moraine_spot();
        let [w, h] = self.size;
        // in from the nearer side
        let from = if p[0] < w * 0.5 {
            [-2.0 * self.u, p[1]]
        } else {
            [w + 2.0 * self.u, p[1]]
        };
        let _ = h;
        self.stones[i].at = Where::Loose(p);
        self.stones[i].drawn = [from[0], from[1], 0.0];
    }

    /// The highest nest now and how high the next is.
    pub fn leaders(&self) -> (Option<usize>, f64, f64) {
        let mut best: (Option<usize>, f64) = (None, -1.0);
        let mut next = -1.0;
        let mut tie = false;
        for (s, n) in self.nests.iter().enumerate() {
            let h = n.len() as f64;
            if h > best.1 {
                next = best.1;
                best = (Some(s), h);
                tie = false;
            } else if h == best.1 {
                tie = true;
                next = h;
            } else if h > next {
                next = h;
            }
        }
        let who = if tie { None } else { best.0 };
        (who, best.1, next)
    }
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}
