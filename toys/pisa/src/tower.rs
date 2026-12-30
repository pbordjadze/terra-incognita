//! The tower and the ground it stands on, in metres (x to the south, which is to the right on screen;
//! y up from the lawn).
//!
//! The Leaning Tower stands on about ten metres of soft estuarine silts and sands over the soft Pancone
//! clay, on a foundation only three metres deep. Here, as there:
//!
//! - **The ground gives where it is pressed** (`step`): the foundation turns at a rate set by the
//!   moment the tower's weight puts on it, against the ground's stiffness, through a slow viscous soil.
//!   The sand under the south side is thinner, so the ground there is softer: an off-centre push even
//!   on a straight tower, and the lean starts.
//! - **The lean feeds itself** (leaning instability): the more it leans, the further its weight stands
//!   off centre and the harder it presses the low side. A taller, heavier tower presses more for each
//!   degree. Past a height the ground cannot carry it however straight it is built: every lean grows.
//!   The real tower, at eight storeys, stood just short of that.
//! - **Clay firms under load as it waits** (consolidation): water slowly squeezed out of the clay makes
//!   it stiffer. Building stopped for almost a century after the third storey (Pisa was at war), and
//!   the firmer clay is why the tower did not fall when building began again.
//! - **The builders bent it back**: from 1272 the upper storeys were built with one side taller, to
//!   carry the tower back toward the vertical. Each storey here is laid at the bend the player gives it
//!   (`Storey::bend`), set once laid.
//! - **Soil drawn out from under one side lowers that side** (1999–2001, under the north side): a drill
//!   under the high side turns the tower back; under the low, soft side it lurches further, as digging
//!   on the south side did in 1838 and grouting it did in 1934.
//!
//! Past the point where the ground gives way, it falls (`Fall`), each storey a piece of its own.

/// The storeys' kinds, and their sizes: the ground storey, the six arcaded loggias, the bell chamber.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ground,
    Loggia,
    Chamber,
}

impl Kind {
    /// Height, metres (the eight sum to about 56 m, the tower's own).
    pub fn h(self) -> f32 {
        match self {
            Kind::Ground => 11.0,
            Kind::Loggia => 6.8,
            Kind::Chamber => 4.6,
        }
    }
    /// Half the width, metres (the tower is about 15.5 m across at its foot).
    pub fn r(self) -> f32 {
        match self {
            Kind::Ground => 7.7,
            Kind::Loggia => 7.4,
            Kind::Chamber => 5.0,
        }
    }
    /// Weight, thousands of tonnes (the whole is about 14,500 t with its foundation).
    pub fn w(self) -> f32 {
        match self {
            Kind::Ground => 4.0,
            Kind::Loggia => 1.3,
            Kind::Chamber => 0.7,
        }
    }
}

/// One storey as laid: its kind and how far it was bent from the axis of the storey under it (radians,
/// + to the south).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storey {
    pub kind: Kind,
    pub bend: f32,
}

/// The most storeys the masons lay (eight were built; the rest is what would have happened next).
pub const MAX_STOREYS: usize = 14;
/// The real tower's storeys.
pub const REAL: usize = 8;
/// The storey after which building stopped for almost a century.
pub const PAUSE_AFTER: usize = 3;
/// The steepest a storey may be bent from the one under it (radians, about 8°).
pub const BEND_MAX: f32 = 0.14;

/// The ground's stiffness against turning (thousand-tonne metres a radian): unconsolidated, and fully
/// consolidated. The eight storeys press 305 a radian, so the real tower stands at 86% of the firm
/// ground's strength; without the century's firming it would not have reached eight.
pub const K_SOFT: f32 = 255.0;
pub const K_FIRM: f32 = 400.0;
/// The soil's slowness (seconds of the toy's time; one second is years of the tower's).
const ETA: f32 = 150.0;
/// How far the softer south ground moves the weight's push off centre (metres).
const SOUTH: f32 = 0.5;
/// The lean at which the ground under the low side gives way (radians, about 9.5°).
pub const GIVES: f32 = 0.165;
/// How much one drill's worth of soil turns the tower toward its side (radians, about 0.7°), over
/// `DRILL_S` seconds; on the soft south side half as much again.
const DRILL: f32 = 0.0125;
pub const DRILL_S: f32 = 1.2;
/// How fast the clay firms while building has stopped (of the whole, a second), and while it carries
/// the tower any time (much slower).
pub const FIRM_PAUSED: f32 = 0.36;
const FIRM_ALWAYS: f32 = 0.004;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 2] = ["Softer ground to the south", "Clay firms as it waits"];

/// What the ground and tower did, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A drill went in under one side (-1 north, +1 south).
    Drill { side: f32 },
    /// The ground under the low side gave way.
    Gives,
    /// A falling storey struck the lawn, this hard (m/s).
    Lands { kind: Kind, speed: f32, x: f32 },
}

/// A drill working under one side: seconds left, and the turn it gives a second.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drill {
    pub left: f32,
    pub turn: f32,
}

pub struct Tower {
    pub storeys: Vec<Storey>,
    /// The foundation's turn (radians, + south).
    pub lean: f32,
    /// How far the clay has firmed (0 to 1).
    pub firm: f32,
    /// The drills under the north and the south side.
    pub drills: [Drill; 2],
    /// The hollow each drill leaves under its side (0 none to 1 just drawn), closing gently after.
    pub hollow: [f32; 2],
    /// Soil drawn out on each side so far (drills' worth).
    pub drawn: [u32; 2],
    /// Whether the rules hold (`RULES`).
    pub on: [bool; 2],
    /// The lean's rate just now (radians a second): the ground's groan.
    pub rate: f32,
    /// How far the tower has sunk into the clay so far (metres), following its weight down slowly.
    settled: f32,
    /// The clay's slow creep under the soft south side through the centuries after the tower was
    /// finished (radians a second toward the south; the game sets it): what brought it to 5.5° by 1990.
    pub creep: f32,
    /// Where the ground under the foundation rests now (radians, + south): soil drawn from under one
    /// side turns it that way for good, so the ground no longer pushes the tower back from there.
    pub rest: f32,
    pub events: Vec<Event>,
    pub fall: Option<Fall>,
    seed: u32,
}

/// Where one storey stands: its foot's middle, its angle from the vertical (+ south) and its kind.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub foot: [f32; 2],
    pub angle: f32,
    pub kind: Kind,
}

impl Default for Placed {
    fn default() -> Placed {
        Placed {
            foot: [0.0; 2],
            angle: 0.0,
            kind: Kind::Loggia,
        }
    }
}

impl Placed {
    /// A point on the storey: `u` across (-1 north edge to 1 south), `v` up (0 foot to 1 top).
    pub fn at(&self, u: f32, v: f32) -> [f32; 2] {
        let (s, c) = self.angle.sin_cos();
        let (x, y) = (u * self.kind.r(), v * self.kind.h());
        [self.foot[0] + x * c + y * s, self.foot[1] - x * s + y * c]
    }
}

/// How much steeper the tower is drawn than the ground turns it: the real lean of a few degrees, and a
/// storey's bend of one or two, could not be seen from across the Piazza; the paper shows them 2.4 times
/// as steep (as the dish in the clay is drawn three times deeper).
pub const SHOW: f32 = 2.4;
/// The most storeys a chain holds: all of them, and the one coming down.
pub const CAP: usize = MAX_STOREYS + 1;

/// One storey as drawn: where it stands, and the wedge of extra courses laid under its taller side
/// where it was bent back (the builders' one side taller than the other), if it was.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drawn {
    pub p: Placed,
    pub wedge: Option<[[f32; 2]; 3]>,
}

/// A tower as drawn, on the stack (no heap: it is made every drawing).
#[derive(Clone, Copy, Debug)]
pub struct Chain {
    pub n: usize,
    pub at: [Drawn; CAP],
}

impl Chain {
    pub fn storeys(&self) -> &[Drawn] {
        &self.at[..self.n]
    }
}

/// The storeys laid one on another as a mason lays them: each sits on the top of the one under it, and
/// where it is bent the storey turns on its corner on the side it bends toward, so the other side opens
/// and is filled with a wedge of courses. Angles drawn `SHOW` times as steep.
pub fn chain(storeys: impl Iterator<Item = (Kind, f32)>, lean: f32, foot: [f32; 2]) -> Chain {
    let mut out = Chain {
        n: 0,
        at: [Drawn::default(); CAP],
    };
    let mut a = lean * SHOW;
    let mut c = foot;
    for (kind, bend) in storeys {
        if out.n >= CAP {
            break;
        }
        let b = bend * SHOW;
        let na = a + b;
        let r = kind.r();
        let side = if b < 0.0 { -1.0 } else { 1.0 };
        let along = |ang: f32, d: f32| [d * ang.cos(), -d * ang.sin()];
        let o = along(a, side * r);
        let hinge = [c[0] + o[0], c[1] + o[1]];
        let o2 = along(na, side * r);
        let f = [hinge[0] - o2[0], hinge[1] - o2[1]];
        let wedge = (b.abs() > 0.004).then(|| {
            let g = along(a, -side * r);
            let g2 = along(na, -side * r);
            [
                hinge,
                [c[0] + g[0], c[1] + g[1]],
                [f[0] + g2[0], f[1] + g2[1]],
            ]
        });
        let p = Placed {
            foot: f,
            angle: na,
            kind,
        };
        out.at[out.n] = Drawn { p, wedge };
        out.n += 1;
        c = p.at(0.0, 1.0);
        a = na;
    }
    out
}

impl Tower {
    pub fn new(seed: u32) -> Tower {
        Tower {
            storeys: Vec::with_capacity(MAX_STOREYS),
            lean: 0.0,
            firm: 0.0,
            drills: [Drill::default(); 2],
            hollow: [0.0; 2],
            drawn: [0; 2],
            on: [true; 2],
            rate: 0.0,
            settled: 0.0,
            creep: 0.0,
            rest: 0.0,
            events: Vec::with_capacity(32),
            fall: None,
            seed,
        }
    }

    /// Starts again on bare ground: the foundation level, the clay soft (the switches as they were).
    pub fn clear(&mut self, seed: u32) {
        let on = self.on;
        *self = Tower::new(seed);
        self.on = on;
    }

    /// The kind the next storey would be: the ground storey, the loggias, the bell chamber eighth;
    /// past eight, another loggia under the chamber.
    pub fn next_kind(&self) -> Kind {
        match self.storeys.len() {
            0 => Kind::Ground,
            n if n + 1 == REAL => Kind::Chamber,
            _ => Kind::Loggia,
        }
    }

    /// Lays the next storey at `bend` from the one under it. Past eight the chamber is lifted and the new
    /// loggia goes in under it, bent as given; the chamber keeps its own bend.
    pub fn lay(&mut self, bend: f32) -> bool {
        if self.storeys.len() >= MAX_STOREYS || self.fall.is_some() {
            return false;
        }
        let s = Storey {
            kind: self.next_kind(),
            bend: bend.clamp(-BEND_MAX, BEND_MAX),
        };
        if self.storeys.len() >= REAL {
            let at = self.storeys.len() - 1;
            self.storeys.insert(at, s);
        } else {
            self.storeys.push(s);
        }
        true
    }

    /// Each storey as it is drawn (`chain`), the foot of the first at the lawn, sunk as the ground has
    /// settled.
    pub fn drawn(&self) -> Chain {
        chain(
            self.storeys.iter().map(|s| (s.kind, s.bend)),
            self.lean,
            [0.0, -self.sink()],
        )
    }

    /// The angle of the top storey from the vertical (where the next storey's bend is measured from).
    pub fn top_angle(&self) -> f32 {
        self.lean + self.storeys.iter().map(|s| s.bend).sum::<f32>()
    }

    /// The tower's weight (thousand tonnes).
    pub fn weight(&self) -> f32 {
        self.storeys.iter().map(|s| s.kind.w()).sum()
    }

    /// How far the whole tower has sunk into the clay (metres): about 2.5 m for the eight storeys, each
    /// storey's weight pressing it down over a second or two after it is set.
    pub fn sink(&self) -> f32 {
        self.settled
    }

    /// The moment the weight puts on the foundation, and how much more for each radian it leans (the
    /// weight times the height of its middle), in thousand-tonne metres.
    pub fn moment(&self) -> (f32, f32) {
        let (mut m, mut per) = (0.0, 0.0);
        let mut foot = [0.0f32, 0.0];
        let mut a = self.lean;
        for s in &self.storeys {
            a += s.bend;
            let h = s.kind.h();
            let mid = [foot[0] + 0.5 * h * a.sin(), foot[1] + 0.5 * h * a.cos()];
            m += s.kind.w() * mid[0];
            per += s.kind.w() * mid[1];
            foot = [foot[0] + h * a.sin(), foot[1] + h * a.cos()];
        }
        (m, per)
    }

    /// The ground's stiffness now: firmer as it consolidates, and weaker under a low side pressed hard.
    pub fn stiffness(&self) -> f32 {
        let firm = if self.on[1] { self.firm } else { 0.0 };
        let k = K_SOFT + (K_FIRM - K_SOFT) * firm;
        let near = (self.lean / GIVES).clamp(-1.0, 1.0);
        k * (1.0 - 0.22 * near * near)
    }

    /// How near the tower is to falling (0 safe, 1 falling): how far its lean has come toward where the
    /// ground gives, and whether the lean is growing.
    pub fn danger(&self) -> f32 {
        if self.fall.is_some() {
            return 1.0;
        }
        let near = (self.lean.abs() / GIVES).min(1.0);
        let (_, per) = self.moment();
        let over = (per / self.stiffness() - 0.8).clamp(0.0, 0.5) * 2.0;
        (near * near * 0.7 + over * 0.45).min(1.0)
    }

    /// A drill under one side (`side` -1 north, +1 south): soil drawn out, that side lowered. One at a
    /// time a side.
    pub fn drill(&mut self, side: f32) -> bool {
        let i = usize::from(side > 0.0);
        if self.fall.is_some() || self.storeys.is_empty() || self.drills[i].left > 0.0 {
            return false;
        }
        // the south is the soft side: soil taken from under it lets it down further
        let soft = if side > 0.0 && self.on[0] { 1.5 } else { 1.0 };
        self.drills[i] = Drill {
            left: DRILL_S,
            turn: side.signum() * DRILL * soft / DRILL_S,
        };
        self.drawn[i] += 1;
        self.events.push(Event::Drill {
            side: side.signum(),
        });
        true
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Runs the ground `dt` seconds; `paused` while building has stopped (the clay firms faster).
    pub fn step(&mut self, dt: f32, paused: bool) {
        if let Some(mut f) = self.fall.take() {
            f.step(dt, &mut self.events);
            self.fall = Some(f);
            return;
        }
        if self.storeys.is_empty() {
            return;
        }
        self.settled += (0.2 * self.weight() - self.settled) * (1.0 - (-dt / 1.2).exp());
        let firming = if paused { FIRM_PAUSED } else { FIRM_ALWAYS };
        self.firm = (self.firm + firming * dt).min(1.0);
        let (m, _) = self.moment();
        let w = self.weight();
        // the softer south: the ground's push stands off centre even under a straight tower; with the rule
        // off the ground is even, and only its small unevenness stirs it
        let south = if self.on[0] { SOUTH * w } else { 0.0 };
        let stir = 0.04 * w * self.noise();
        let creep = if self.on[0] { self.creep } else { 0.0 };
        let mut rate =
            (m - self.stiffness() * (self.lean - self.rest) + south + stir) / ETA + creep;
        for (d, h) in self.drills.iter_mut().zip(&mut self.hollow) {
            if d.left > 0.0 {
                let k = d.left.min(dt);
                d.left -= dt;
                rate += d.turn * k / dt.max(1e-6);
                self.rest += d.turn * k;
                *h = (*h + dt / DRILL_S).min(1.0);
            } else {
                // the cavity "closes very gently" (Burland)
                *h = (*h - dt * 0.45).max(0.0);
            }
        }
        let rate = rate.clamp(-0.6, 0.6);
        self.lean += rate * dt;
        self.rate = rate;
        if self.lean.abs() > GIVES || self.off_its_foot() {
            self.give_way();
        }
    }

    /// Whether the weight's middle stands past the edge of the ground storey (an over-bent tower).
    fn off_its_foot(&self) -> bool {
        let (m, _) = self.moment();
        let w = self.weight().max(1e-3);
        (m / w).abs() > Kind::Ground.r() * 0.9
    }

    /// The ground under the low side gives way: the tower starts to fall.
    pub fn give_way(&mut self) {
        if self.fall.is_some() {
            return;
        }
        let side = if self.moment().0 >= 0.0 { 1.0 } else { -1.0 };
        let drawn = self.drawn();
        self.fall = Some(Fall::new(drawn.storeys(), side, -self.sink()));
        self.events.push(Event::Gives);
    }

    /// How fast the whole tower is turning over on its low edge, before it breaks (radians a second; 0
    /// standing, or once broken).
    pub fn toppling(&self) -> f32 {
        self.fall
            .as_ref()
            .filter(|f| !f.broken)
            .map_or(0.0, |f| f.turning.abs())
    }

    /// Whether everything that fell has come to rest.
    pub fn fallen(&self) -> bool {
        self.fall.as_ref().is_some_and(|f| f.still())
    }
}

/// A storey falling: its middle, its velocity, its angle and its spin.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub kind: Kind,
    pub mid: [f32; 2],
    pub vel: [f32; 2],
    pub angle: f32,
    pub spin: f32,
    pub resting: bool,
    /// its wedge of courses, in the piece's own frame (metres from its middle, unturned)
    pub wedge: Option<[[f32; 2]; 3]>,
    bounced: u8,
}

impl Piece {
    /// A point of the piece's own frame where it is now.
    pub fn world(&self, q: [f32; 2]) -> [f32; 2] {
        let (s, c) = self.angle.sin_cos();
        [
            self.mid[0] + q[0] * c + q[1] * s,
            self.mid[1] - q[0] * s + q[1] * c,
        ]
    }
}

/// The fall: first the whole tower turning about its low edge, then, as it breaks, each storey its own.
pub struct Fall {
    pub pieces: Vec<Piece>,
    pivot: [f32; 2],
    /// The whole's turn about the pivot so far, and its rate, until it breaks.
    turned: f32,
    turning: f32,
    side: f32,
    pub broken: bool,
    /// The lawn's level (metres).
    pub lawn: f32,
    pub t: f32,
}

const G: f32 = 9.8;

impl Fall {
    fn new(drawn: &[Drawn], side: f32, lawn: f32) -> Fall {
        let pivot = drawn
            .first()
            .map_or([side * 7.7, lawn], |d| d.p.at(side, 0.0));
        let pieces = drawn
            .iter()
            .map(|d| {
                let p = d.p;
                let mid = p.at(0.0, 0.5);
                let (s, c) = p.angle.sin_cos();
                let local = |w: [f32; 2]| {
                    let (dx, dy) = (w[0] - mid[0], w[1] - mid[1]);
                    [dx * c - dy * s, dx * s + dy * c]
                };
                Piece {
                    kind: p.kind,
                    mid,
                    vel: [0.0; 2],
                    angle: p.angle,
                    spin: 0.0,
                    resting: false,
                    wedge: d.wedge.map(|w| w.map(local)),
                    bounced: 0,
                }
            })
            .collect();
        Fall {
            pieces,
            pivot,
            turned: 0.0,
            turning: side * 0.12,
            side,
            broken: false,
            lawn,
            t: 0.0,
        }
    }

    pub fn still(&self) -> bool {
        self.broken && self.pieces.iter().all(|p| p.resting)
    }

    fn step(&mut self, dt: f32, events: &mut Vec<Event>) {
        let dt = dt.min(0.05);
        self.t += dt;
        if !self.broken {
            self.topple(dt);
            return;
        }
        let lawn = self.lawn;
        for p in self.pieces.iter_mut().filter(|p| !p.resting) {
            p.vel[1] -= G * dt;
            p.mid[0] += p.vel[0] * dt;
            p.mid[1] += p.vel[1] * dt;
            p.angle += p.spin * dt;
            // lying on its side or standing, the lowest it reaches
            let (s, c) = p.angle.sin_cos();
            // (its width stands up when it lies on its side)
            let reach = p.kind.r() * s.abs() + 0.5 * p.kind.h() * c.abs();
            if p.mid[1] - reach < lawn && p.vel[1] < 0.0 {
                p.mid[1] = lawn + reach;
                let speed = -p.vel[1];
                if speed > 1.5 && p.bounced < 3 {
                    events.push(Event::Lands {
                        kind: p.kind,
                        speed,
                        x: p.mid[0],
                    });
                }
                p.bounced = p.bounced.saturating_add(1);
                p.vel = [p.vel[0] * 0.45, speed * 0.22];
                p.spin *= 0.35;
                // it settles flat on whichever face is nearer
                let quarter = std::f32::consts::FRAC_PI_2;
                let flat = (p.angle / quarter).round() * quarter;
                p.angle += (flat - p.angle) * 0.5;
                if speed < 2.0 || p.bounced > 4 {
                    p.angle = flat;
                    p.resting = true;
                    let (s, c) = flat.sin_cos();
                    p.mid[1] = lawn + p.kind.r() * s.abs() + 0.5 * p.kind.h() * c.abs();
                }
            }
        }
    }

    /// The whole tower turning about its low edge as a stiff rod does, until it has turned far enough to
    /// break into its storeys.
    fn topple(&mut self, dt: f32) {
        let (pv, side) = (self.pivot, self.side);
        let top = self
            .pieces
            .iter()
            .map(|p| (p.mid[0] - pv[0]).hypot(p.mid[1] - pv[1]))
            .fold(1.0f32, f32::max);
        let tilt = self
            .pieces
            .last()
            .map_or(0.0, |p| (p.mid[0] - pv[0]).atan2(p.mid[1] - pv[1]));
        // a rod about its end: angular acceleration 3g sin(tilt) / 2L
        self.turning += side * 1.5 * G * tilt.sin().abs().max(0.1) / top * dt;
        let d = self.turning * dt;
        self.turned += d;
        let (s, c) = (-d).sin_cos();
        for p in &mut self.pieces {
            let (x, y) = (p.mid[0] - pv[0], p.mid[1] - pv[1]);
            p.mid = [pv[0] + x * c - y * s, pv[1] + x * s + y * c];
            p.angle += d;
        }
        if self.turned.abs() > 0.45 || self.t > 3.0 {
            self.broken = true;
            for (i, p) in self.pieces.iter_mut().enumerate() {
                let (x, y) = (p.mid[0] - pv[0], p.mid[1] - pv[1]);
                // the turn's velocity at each storey, and the storeys coming apart a little
                // each storey tumbles its own way as the joints let go (a fixed scatter, by its place)
                let j = ((i as u32).wrapping_mul(2_654_435_761) >> 24) as f32 / 255.0;
                p.vel = [self.turning * y * (0.75 + 0.4 * j), -self.turning * x];
                p.spin = self.turning * (0.7 + 0.12 * i as f32) + self.side * (j - 0.45) * 3.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds `n` storeys as the builders did from 1272, each laid to stand plumb, the ground run a
    /// storey's while between each and the century's pause after the third; returns where it stood.
    fn build(n: usize, on: [bool; 2]) -> (Tower, usize) {
        let mut t = Tower::new(7);
        t.on = on;
        for k in 0..n {
            let plumb = -t.top_angle();
            let bend = if k < PAUSE_AFTER { 0.0 } else { plumb };
            t.lay(bend);
            for _ in 0..192 {
                t.step(1.0 / 60.0, false);
            }
            if k + 1 == PAUSE_AFTER {
                for _ in 0..150 {
                    t.step(1.0 / 60.0, true);
                }
            }
            if t.fall.is_some() {
                return (t, k + 1);
            }
        }
        (t, n)
    }

    #[test]
    fn the_real_eight_stand_leaning_south() {
        let (t, stood) = build(REAL, [true, true]);
        assert_eq!(stood, REAL, "fell at {stood}");
        let deg = t.lean.to_degrees();
        assert!(deg > 2.0 && deg < 8.0, "{deg}");
    }

    #[test]
    fn past_ten_the_ground_cannot_carry_it() {
        let (t, stood) = build(MAX_STOREYS, [true, true]);
        assert!(t.fall.is_some(), "stood {stood}");
        assert!(stood > REAL && stood <= 11, "{stood}");
    }

    #[test]
    fn without_the_firming_it_falls_before_eight() {
        let (_, stood) = build(REAL, [true, false]);
        assert!(stood < REAL, "{stood}");
    }

    #[test]
    fn even_ground_keeps_it_nearly_straight() {
        let (t, _) = build(REAL, [false, true]);
        assert!(t.lean.abs().to_degrees() < 1.5, "{}", t.lean.to_degrees());
    }

    #[test]
    fn a_drill_under_the_high_side_turns_it_back() {
        let (mut t, _) = build(6, [true, true]);
        let before = t.lean;
        assert!(t.drill(-1.0));
        assert!(!t.drill(-1.0), "one at a time");
        for _ in 0..72 {
            t.step(1.0 / 60.0, false);
        }
        let mut u = build(6, [true, true]).0;
        for _ in 0..72 {
            u.step(1.0 / 60.0, false);
        }
        assert!(t.lean < u.lean - 0.006, "{before} {} {}", t.lean, u.lean);
    }

    #[test]
    fn a_fallen_tower_comes_to_rest_on_the_lawn() {
        let (mut t, _) = build(6, [true, true]);
        t.give_way();
        for _ in 0..60 * 12 {
            t.step(1.0 / 60.0, false);
        }
        assert!(t.fallen());
        let f = t.fall.as_ref().unwrap();
        assert!(f.pieces.iter().all(|p| p.mid[1] > -4.0 && p.mid[1] < 12.0));
    }
}
