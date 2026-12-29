//! The field, the flock and the two dogs, in metres: x across the field from its middle, y along it, the
//! bottom player's pen at -y and the top player's at +y (`Field`). Nothing here draws or sounds.
//!
//! The sheep follow Strömbom et al.'s rules ("Solving the shepherding problem", J. R. Soc. Interface 2014):
//! far from any dog a sheep grazes, now and then taking a step; within its flight distance of a dog it turns
//! away from the dog and toward the middle of its few nearest neighbours (the selfish herd), never closer to
//! another than its own room, its new heading a weighted sum of these and its last, with a little noise. The
//! dogs are the players' fingers. A dog left to itself does what the paper's shepherd does: if the flock is
//! gathered (every sheep within r_a·N^(2/3) of its middle) it drives, going behind the flock as seen from its
//! own pen; if one has strayed it collects, going behind the furthest sheep as seen from the middle. A dog
//! keeps off its sheep (the paper's shepherd stops within 3 r_a), swinging round them instead.

/// The flock's size.
pub const SHEEP: usize = 11;
/// Sheep in a pen that win the round (more than half the flock).
pub const MAJORITY: usize = SHEEP / 2 + 1;

/// The rules as switches: the flock keeps together; the dog keeps off its sheep.
pub const RULES: [&str; 2] = ["Keep together", "Dog keeps off"];

/// A sheep's room: closer than this, two sheep push apart (Strömbom's r_a, scaled to our field).
const ROOM: f64 = 1.45;
/// A sheep's flight distance from a dog (r_s).
const FLIGHT: f64 = 9.5;
/// The neighbours a sheep keeps to (n).
const NEAREST: usize = 6;
/// The weights of a new heading: room (ρ_a), the neighbours (c), the dog (ρ_s), the last heading (h), noise
/// (e), as the paper's typical values, ρ_a > c > ρ_s > h.
const RHO_A: f64 = 2.0;
const C: f64 = 1.05;
const RHO_S: f64 = 1.0;
const H: f64 = 0.5;
const E: f64 = 0.3;
/// How fast a sheep runs from a dog close behind it, and walks when grazing (m/s).
const RUN: f64 = 5.2;
const AMBLE: f64 = 0.5;
/// A dog's top speed (m/s) under a finger, and left to itself.
const DOG_RUN: f64 = 12.0;
const DOG_SELF: f64 = 7.8;
/// A young dog's (the toy's side in a match nobody plays against it): slower, and slow to read its sheep.
const DOG_YOUNG: f64 = 4.2;
/// How often a dog left to itself looks again at its sheep (s), and a young one.
const REPLAN: f64 = 0.3;
const REPLAN_YOUNG: f64 = 1.4;
/// How near a dog comes to a sheep when it keeps off (3 r_a in the paper).
const KEEP: f64 = 2.8;
/// A sheep's body radius for walls (m).
const BODY: f64 = 0.45;
/// The longest round (s): then the whistle goes and the pen with more wins.
pub const WHISTLE: f64 = 30.0;
/// After a level whistle the next sheep penned wins; if none is by this (s), the judge gives the round to
/// the dog that has worked its sheep longer (`Flock::worked`).
pub const LAST: f64 = 40.0;

pub use crate::field::{left, Field, GATE, PEN_BACK, PEN_D, PEN_W};

/// A small, fast, seeded random source.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

#[derive(Clone, Debug)]
pub struct Sheep {
    pub p: [f64; 2],
    /// its heading (a unit vector) and speed (m/s)
    pub dir: [f64; 2],
    pub speed: f64,
    /// the pen it is shut in, if any
    pub penned: Option<usize>,
    /// how far its legs have gone (m: the drawing's step)
    pub stride: f64,
    /// how frightened it is now (0..1): a bleat when it jumps
    pub fright: f64,
    /// the black one
    pub black: bool,
}

#[derive(Clone, Debug)]
pub struct Dog {
    pub p: [f64; 2],
    pub v: [f64; 2],
    /// where it is facing (a unit vector)
    pub face: [f64; 2],
    /// where it's going: the finger, or its own plan
    pub goal: [f64; 2],
    /// lying down (the handler's "lie down": the finger lifted)
    pub down: bool,
    pub stride: f64,
    /// which way it last swung round the flock (+1 counter-clockwise, "away"; -1 clockwise, "come bye"),
    /// fading after the swing
    pub flank: f64,
}

/// What happened in a step, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a sheep bolted from a dog (how hard, where across: -1..1 left to right of the field)
    Bleat { sheep: usize, hard: f64, x: f64 },
    /// a sheep went into seat k's pen
    Penned { seat: usize, count: usize },
}

pub struct Flock {
    pub field: Field,
    pub sheep: Vec<Sheep>,
    pub dogs: [Dog; 2],
    /// the rules, all on at first
    pub on: [bool; 2],
    pub events: Vec<Event>,
    rng: Rng,
    /// scratch for the nearest neighbours (kept, so a step allocates nothing)
    near: Vec<(f64, usize)>,
    /// each dog's plan, remade a few times a second when it is its own
    replan: [f64; 2],
    /// which dog steps first this step
    turn: bool,
    /// each dog left to itself that is a young one (the toy's side when a player has taken the other)
    pub young: [bool; 2],
    /// each pen's gate held open by its handler (shut, no sheep goes in)
    pub open: [bool; 2],
    /// how long each dog has worked its sheep this round (s: on its feet within a flight distance of one),
    /// the judge's points at the last whistle
    pub worked: [f64; 2],
}

fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn mul(a: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] * k, a[1] * k]
}
/// A vector's length (a dog's speed, for the drawing and the sound).
pub fn len_of(a: [f64; 2]) -> f64 {
    len(a)
}
fn len(a: [f64; 2]) -> f64 {
    a[0].hypot(a[1])
}
fn unit(a: [f64; 2]) -> [f64; 2] {
    let l = len(a);
    if l > 1e-9 && l.is_finite() {
        [a[0] / l, a[1] / l]
    } else {
        [0.0, 0.0]
    }
}

/// The nearest point to `p` on the segment `s` (x0, y0, x1, y1).
fn on_segment(p: [f64; 2], s: [f64; 4]) -> [f64; 2] {
    let a = [s[0], s[1]];
    let d = [s[2] - s[0], s[3] - s[1]];
    let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
    let u = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
    [a[0] + d[0] * u, a[1] + d[1] * u]
}

impl Flock {
    pub fn new(field: Field, seed: u64) -> Flock {
        let dog = |p: [f64; 2]| Dog {
            p,
            v: [0.0, 0.0],
            face: [0.0, 1.0],
            goal: p,
            down: false,
            stride: 0.0,
            flank: 0.0,
        };
        let mut f = Flock {
            field,
            sheep: Vec::with_capacity(SHEEP),
            dogs: [dog(field.post(0)), dog(field.post(1))],
            on: [true, true],
            events: Vec::with_capacity(64),
            rng: Rng::new(seed),
            near: Vec::with_capacity(SHEEP),
            replan: [0.0; 2],
            turn: false,
            young: [false; 2],
            open: [true; 2],
            worked: [0.0; 2],
        };
        f.gather();
        f
    }

    /// A new round: the flock let out together in the middle, each dog at its post beside its pen.
    pub fn gather(&mut self) {
        self.sheep.clear();
        for i in 0..SHEEP {
            // a loose knot of sheep about the middle, grazing
            let a = i as f64 * 2.399 + self.rng.unit() * 0.4;
            let r = 1.1 * (i as f64 + 0.5).sqrt() + self.rng.unit() * 0.3;
            let d = self.rng.unit() * std::f64::consts::TAU;
            self.sheep.push(Sheep {
                p: [r * a.cos(), r * a.sin() * 0.8],
                dir: [d.cos(), d.sin()],
                speed: 0.0,
                penned: None,
                stride: self.rng.unit(),
                fright: 0.0,
                black: i == 4,
            });
        }
        // fair to both ends: the knot's middle on the field's middle, and turned end for end (and side for
        // side) at a toss, so neither pen is nearer the flock in any round
        let n = self.sheep.len().max(1) as f64;
        let m = self
            .sheep
            .iter()
            .fold([0.0, 0.0], |a, s| add(a, mul(s.p, 1.0 / n)));
        let flip = [
            if self.rng.unit() < 0.5 { -1.0 } else { 1.0 },
            if self.rng.unit() < 0.5 { -1.0 } else { 1.0 },
        ];
        for s in &mut self.sheep {
            s.p = [(s.p[0] - m[0]) * flip[0], (s.p[1] - m[1]) * flip[1]];
        }
        self.worked = [0.0; 2];
        for k in 0..2 {
            let d = &mut self.dogs[k];
            d.p = self.field.post(k);
            d.v = [0.0, 0.0];
            d.goal = d.p;
            d.face = [0.0, if k == 0 { 1.0 } else { -1.0 }];
            d.down = true;
        }
    }

    /// The screen changed: the same field, laid again; everything kept on it.
    pub fn refield(&mut self, field: Field) {
        if field == self.field {
            return;
        }
        let old = self.field;
        self.field = field;
        let sx = field.hw / old.hw.max(1e-6);
        let sy = field.hl / old.hl.max(1e-6);
        for s in &mut self.sheep {
            match s.penned {
                // a penned sheep stays in its pen (which moved with the field's end)
                Some(k) => {
                    let ([x0, y0, x1, y1], _) = field.pen(k);
                    s.p = [
                        s.p[0].clamp(x0 + 0.5, x1 - 0.5),
                        (y0 + y1) * 0.5 + self.rng.signed() * 0.5,
                    ];
                }
                None => s.p = [s.p[0] * sx, s.p[1] * sy],
            }
        }
        for d in &mut self.dogs {
            d.p = [d.p[0] * sx, d.p[1] * sy];
            d.goal = [d.goal[0] * sx, d.goal[1] * sy];
        }
        self.keep_all_on_field();
    }

    fn keep_all_on_field(&mut self) {
        // clear of the walls' feet, as the drawing has them
        let (hw, hl) = (self.field.hw - 1.25, self.field.hl - 1.25);
        for s in &mut self.sheep {
            if !(s.p[0].is_finite() && s.p[1].is_finite()) {
                s.p = [0.0, 0.0];
            }
            s.p = [s.p[0].clamp(-hw, hw), s.p[1].clamp(-hl, hl)];
            if s.penned.is_none() {
                s.p = self.field.onto(s.p, BODY);
            }
        }
        for d in &mut self.dogs {
            if !(d.p[0].is_finite() && d.p[1].is_finite()) {
                d.p = [0.0, 0.0];
                d.v = [0.0, 0.0];
            }
            let (dw, dl) = (hw + 0.35, hl + 0.35);
            d.p = [d.p[0].clamp(-dw, dw), d.p[1].clamp(-dl, dl)];
            d.p = self.field.onto(d.p, 0.5);
        }
    }

    /// Sheep in seat k's pen.
    pub fn penned(&self, k: usize) -> usize {
        self.sheep.iter().filter(|s| s.penned == Some(k)).count()
    }

    /// The loose sheep's middle, and how far the furthest is from it.
    pub fn middle(&self) -> Option<([f64; 2], f64)> {
        let loose: Vec<&Sheep> = self.sheep.iter().filter(|s| s.penned.is_none()).collect();
        if loose.is_empty() {
            return None;
        }
        let n = loose.len() as f64;
        let m = loose
            .iter()
            .fold([0.0, 0.0], |a, s| add(a, mul(s.p, 1.0 / n)));
        let far = loose.iter().map(|s| len(sub(s.p, m))).fold(0.0, f64::max);
        Some((m, far))
    }

    /// Seat k's dog makes its own plan (Strömbom's shepherd): drive the gathered flock to its gate, or
    /// collect the sheep furthest from the rest.
    pub fn plan(&self, k: usize) -> [f64; 2] {
        let gate = self.field.gate(k);
        let mut m = [0.0, 0.0];
        let mut n = 0.0;
        for s in self.sheep.iter().filter(|s| s.penned.is_none()) {
            m = add(m, s.p);
            n += 1.0;
        }
        if n < 0.5 {
            return self.field.post(k);
        }
        m = mul(m, 1.0 / n);
        let reach = ROOM * n.powf(2.0 / 3.0);
        let far = self
            .sheep
            .iter()
            .filter(|s| s.penned.is_none())
            .map(|s| (len(sub(s.p, m)), s.p))
            .fold((0.0, m), |a, b| if b.0 > a.0 { b } else { a });
        let other = self.dogs[1 - k].p;
        if far.0 <= reach.max(2.6) && len(sub(other, m)) < FLIGHT * 0.9 {
            // the other dog is at the flock too: shed off the sheep nearest this pen, coming in between them
            // and the rest
            let near = self
                .sheep
                .iter()
                .filter(|s| s.penned.is_none())
                .map(|s| (len(sub(s.p, gate)), s.p))
                .fold((f64::INFINITY, m), |a, b| if b.0 < a.0 { b } else { a });
            let away = unit(sub(near.1, gate));
            add(near.1, mul(away, 2.2))
        } else if far.0 <= reach.max(2.6) {
            // driving: behind the flock as the pen sees it
            // off a side wall first, then on to the pen
            let to = if m[0].abs() > self.field.hw - 5.0 {
                [0.0, m[1] + (gate[1] - m[1]).signum() * 4.0]
            } else {
                self.field.route(m, gate)
            };
            let away = unit(sub(m, to));
            add(m, mul(away, ROOM * n.sqrt() * 0.6 + 1.6))
        } else {
            // collecting: behind the stray as the flock's middle sees it
            let to = self.field.route(far.1, m);
            let away = unit(sub(far.1, to));
            add(far.1, mul(away, ROOM * 1.6 + 1.2))
        }
    }

    /// One step of `dt` seconds. `fingers[k]`: where seat k's finger holds its dog now, if one is down;
    /// `mine[k]`: whether seat k is a player's (else its dog is its own); `free`: whether the dogs may run
    /// (false while counting in or while a result stands: they lie at their posts or where they are).
    pub fn step(&mut self, dt: f64, fingers: [Option<[f64; 2]>; 2], mine: [bool; 2], free: bool) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let dt = dt.min(0.05);
        // (in turn, first one dog then the other, so neither always moves first)
        self.turn = !self.turn;
        for j in 0..2 {
            let k = if self.turn { j } else { 1 - j };
            self.dog_step(k, dt, fingers[k], mine[k], free);
        }
        self.sheep_step(dt);
        self.keep_all_on_field();
        if self.events.len() > 48 {
            self.events.drain(..self.events.len() - 48);
        }
    }

    /// Where seat k's dog is going this step: its finger, or (left to itself) its own plan, looked at
    /// again a few times a second; nowhere while it may not run.
    fn goal(
        &mut self,
        k: usize,
        dt: f64,
        finger: Option<[f64; 2]>,
        mine: bool,
        free: bool,
    ) -> Option<[f64; 2]> {
        self.replan[k] -= dt;
        if !free {
            return None;
        }
        if mine {
            return finger;
        }
        if self.replan[k] <= 0.0 {
            let (every, err) = if self.young[k] {
                (REPLAN_YOUNG, 3.0)
            } else {
                (REPLAN, 0.0)
            };
            self.replan[k] = every * (1.0 + 0.33 * self.rng.unit());
            let g = self.plan(k);
            // (a young dog reads its sheep roughly)
            let g = [
                g[0] + err * self.rng.signed(),
                g[1] + err * self.rng.signed(),
            ];
            let (hw, hl) = (self.field.hw - 0.8, self.field.hl - 0.8);
            self.dogs[k].goal = [g[0].clamp(-hw, hw), g[1].clamp(-hl, hl)];
        }
        Some(self.dogs[k].goal)
    }

    /// Seat k's dog has worked its sheep for `dt` more if it is on its feet within a flight distance of one.
    fn count_work(&mut self, k: usize, dt: f64, free: bool) {
        let d = &self.dogs[k];
        let p = d.p;
        let working = !d.down
            && free
            && self
                .sheep
                .iter()
                .any(|s| s.penned.is_none() && len(sub(s.p, p)) < FLIGHT);
        if working {
            self.worked[k] += dt;
        }
    }

    fn dog_step(&mut self, k: usize, dt: f64, finger: Option<[f64; 2]>, mine: bool, free: bool) {
        let goal = self.goal(k, dt, finger, mine, free);
        let keep_off = self.on[1];
        // the nearest loose sheep, and the flock's middle (for swinging round it)
        let mid = self.middle();
        let d = &self.dogs[k];
        let mut want = [0.0, 0.0];
        // (the flock's middle and reach, for swinging round it)
        let top = if mine {
            DOG_RUN
        } else if self.young[k] {
            DOG_YOUNG
        } else {
            DOG_SELF
        };
        if let Some(g) = goal {
            // round a pen, not into its hurdles
            let g = self.field.route(d.p, g);
            let to = sub(g, d.p);
            let dist = len(to);
            // it slows to arrive, and runs flat out from far
            let sp = top * (dist / 3.0).min(1.0);
            want = mul(unit(to), sp);
            if keep_off {
                if let Some((m, r)) = mid {
                    if let Some((w, side)) = self.flank(k, g, m, r, mine, sp.max(top * 0.6)) {
                        want = w;
                        self.dogs[k].flank = side;
                    }
                }
            }
        }
        if keep_off {
            // never into its sheep: pushed off any it comes too near
            for s in self.sheep.iter().filter(|s| s.penned.is_none()) {
                let off = sub(self.dogs[k].p, s.p);
                let l = len(off);
                if l < KEEP && l > 1e-6 {
                    want = add(want, mul(off, (KEEP - l) / l * 9.0));
                }
            }
        }
        let d = &mut self.dogs[k];
        // a collie turns on the spot but takes a stride to get going
        let acc = if goal.is_some() { 30.0 } else { 14.0 };
        let dv = sub(want, d.v);
        let l = len(dv);
        let step = (acc * dt).min(l);
        d.v = add(d.v, mul(unit(dv), step));
        d.p = add(d.p, mul(d.v, dt));
        let sp = len(d.v);
        d.stride += sp * dt;
        d.down = goal.is_none() || (sp < 0.4 && len(sub(goal.unwrap_or(d.p), d.p)) < 0.8);
        if sp > 0.3 {
            d.face = unit(d.v);
        } else if let Some((m, _)) = mid {
            // lying, it watches its sheep
            let to = unit(sub(m, d.p));
            d.face = unit(add(mul(d.face, 0.9), mul(to, 0.1)));
        }
        d.flank *= (-dt / 0.6).exp();
        self.count_work(k, dt, free);
        let p = self.dogs[k].p;
        // a dog is never in a pen: it works them in from outside the gate
        let p = (0..2)
            .find(|&j| self.field.inside(j, p, -0.4))
            .map_or(p, |j| self.field.gate(j));
        let pushed = self.out_of_hurdles(p, 0.5, [true, true]);
        self.dogs[k].p = pushed;
    }

    /// A straight line through the flock (its middle `m`, its reach `r`) to `g` becomes a swing round it, a
    /// flank: the velocity at `speed` and which way round, if dog `k` should swing. Left to itself it runs
    /// out wide, as a trial dog's outrun does, not to upset them.
    fn flank(
        &self,
        k: usize,
        g: [f64; 2],
        m: [f64; 2],
        r: f64,
        mine: bool,
        speed: f64,
    ) -> Option<([f64; 2], f64)> {
        let p = self.dogs[k].p;
        let dm = sub(p, m);
        let ring = r + if mine {
            KEEP + 0.6
        } else if len(dm) > r + FLIGHT {
            FLIGHT * 0.75
        } else {
            KEEP + 1.4
        };
        let gm = sub(g, m);
        if len(dm) >= ring + 4.0 || len(gm) <= r * 0.6 + 1.0 {
            return None;
        }
        let cross = dm[0] * gm[1] - dm[1] * gm[0];
        let dot = dm[0] * gm[0] + dm[1] * gm[1];
        if dot >= 0.4 * len(dm) * len(gm) {
            return None;
        }
        let side = if cross >= 0.0 { 1.0 } else { -1.0 };
        let tangent = mul([-dm[1], dm[0]], side / len(dm).max(1e-6));
        let outward = mul(unit(dm), (ring - len(dm)).max(0.0) * 1.5);
        Some((mul(unit(add(tangent, outward)), speed), side))
    }

    /// `p` moved out of any hurdle it is closer to than `r`, and of each gate shut across its pen's mouth
    /// (`gates`).
    fn out_of_hurdles(&self, mut p: [f64; 2], r: f64, gates: [bool; 2]) -> [f64; 2] {
        let mut all = [[0.0; 4]; 16];
        all[..14].copy_from_slice(&self.field.barriers());
        for k in 0..2 {
            let (front, _) = self.field.front(k);
            // (a gap's width of nothing when the gate stands open)
            all[14 + k] = if gates[k] {
                [-GATE * 0.5, front, GATE * 0.5, front]
            } else {
                [1e6, 1e6, 1e6, 1e6]
            };
        }
        for (i, h) in all.into_iter().enumerate() {
            let k = if i >= 14 { i - 14 } else { i / 7 };
            // (a wing is a stone wall, thicker than a hurdle)
            let r = if i < 14 && i % 7 >= 5 {
                r + crate::field::WALL
            } else {
                r
            };
            {
                let q = on_segment(p, h);
                let off = sub(p, q);
                let l = len(off);
                if l < r {
                    let n = if l > 1e-6 {
                        mul(off, 1.0 / l)
                    } else {
                        // exactly on the hurdle: out the way the pen's inside isn't
                        let ([x0, y0, x1, y1], _) = self.field.pen(k);
                        unit(sub(p, [(x0 + x1) * 0.5, (y0 + y1) * 0.5]))
                    };
                    p = add(q, mul(n, r));
                }
            }
        }
        p
    }

    fn sheep_step(&mut self, dt: f64) {
        for i in 0..self.sheep.len() {
            match self.sheep[i].penned {
                Some(k) => self.mill(i, k, dt),
                None => self.loose(i, dt),
            }
        }
    }

    /// What pulls and pushes sheep `i`: the dogs' push and how near the nearest is, its room among the
    /// others, and the way to the middle of its nearest few.
    fn forces(&mut self, i: usize) -> ([f64; 2], f64, [f64; 2], [f64; 2]) {
        let p = self.sheep[i].p;
        // the dogs: the nearest decides how frightened it is; each within reach pushes it away
        let mut from_dog = [0.0, 0.0];
        let mut nearest = f64::INFINITY;
        for d in &self.dogs {
            let off = sub(p, d.p);
            let l = len(off);
            nearest = nearest.min(l);
            if l < FLIGHT {
                from_dog = add(from_dog, mul(unit(off), (FLIGHT - l) / FLIGHT + 0.25));
            }
        }
        // room: pushed off any sheep too near
        let mut room = [0.0, 0.0];
        self.near.clear();
        for (j, o) in self.sheep.iter().enumerate() {
            if j == i || o.penned.is_some() {
                continue;
            }
            let off = sub(p, o.p);
            let l = len(off);
            if l < ROOM {
                room = add(room, unit(off));
            }
            self.near.push((l, j));
        }
        let n = NEAREST.min(self.near.len());
        if n > 0 {
            self.near
                .select_nth_unstable_by(n - 1, |a, b| a.0.total_cmp(&b.0));
        }
        let mut lcm = [0.0, 0.0];
        for &(_, j) in self.near.iter().take(n) {
            lcm = add(lcm, self.sheep[j].p);
        }
        let to_lcm = if n > 0 {
            unit(sub(mul(lcm, 1.0 / n as f64), p))
        } else {
            [0.0, 0.0]
        };
        (from_dog, nearest, room, to_lcm)
    }

    /// A loose sheep's step: frightened, Strömbom's weighted heading; else grazing.
    fn loose(&mut self, i: usize, dt: f64) {
        let together = self.on[0];
        let p = self.sheep[i].p;
        let (from_dog, nearest, room, to_lcm) = self.forces(i);
        let walls = add(self.walls(p), self.mouth(p));
        let (sdir, sspeed) = (self.sheep[i].dir, self.sheep[i].speed);
        let fright = ((FLIGHT - nearest) / FLIGHT).clamp(0.0, 1.0);
        let (dir, speed) = if fright > 0.0 {
            let c = if together { C } else { 0.0 };
            let noise = [self.rng.signed(), self.rng.signed()];
            let h = add(
                add(mul(sdir, H), mul(to_lcm, c)),
                add(
                    mul(unit(room), RHO_A),
                    add(mul(unit(from_dog), RHO_S * 1.6), mul(unit(noise), E)),
                ),
            );
            let h = add(h, mul(walls, 2.5));
            // (a sheep close in front of a dog runs flat out: with no flock to keep to, it bolts)
            let bolt = if together { 1.0 } else { 1.25 };
            (unit(h), RUN * bolt * (0.3 + 0.7 * fright.powf(0.7)))
        } else {
            // grazing: now and then a step, mostly still; and drifting back toward the others
            let mut d = sdir;
            let mut sp = sspeed * (-dt / 0.6).exp();
            if self.rng.unit() < 0.6 * dt {
                let a = self.rng.signed() * 1.2;
                let (c, sn) = (a.cos(), a.sin());
                d = [d[0] * c - d[1] * sn, d[0] * sn + d[1] * c];
                sp = AMBLE;
            }
            let drift = if together { 0.35 } else { -0.15 };
            let h = add(
                add(d, mul(to_lcm, drift)),
                add(mul(unit(room), 0.8), mul(walls, 2.0)),
            );
            (unit(h), sp.max(len(room) * 0.4))
        };
        self.go(i, dir, speed, fright, dt);
    }

    /// Sheep `i` turns toward `dir` and gets to `speed` over a moment (inertia), and moves.
    fn go(&mut self, i: usize, dir: [f64; 2], speed: f64, fright: f64, dt: f64) {
        let k = (dt / 0.18).min(1.0);
        let s = &mut self.sheep[i];
        let was = s.fright;
        s.dir = unit(add(mul(s.dir, 1.0 - k), mul(dir, k)));
        if s.dir == [0.0, 0.0] {
            s.dir = [0.0, 1.0];
        }
        s.speed += (speed - s.speed) * (dt / 0.25).min(1.0);
        s.p = add(s.p, mul(s.dir, s.speed * dt));
        s.stride += s.speed * dt;
        s.fright = fright;
        let x = (s.p[0] / self.field.hw.max(1.0)).clamp(-1.0, 1.0);
        if fright > 0.62 && was <= 0.62 {
            self.events.push(Event::Bleat {
                sheep: i,
                hard: fright,
                x,
            });
        }
        let shut = [!self.open[0], !self.open[1]];
        let q = self.out_of_hurdles(self.sheep[i].p, BODY, shut);
        self.sheep[i].p = q;
        for k in 0..2 {
            if self.open[k] && self.field.inside(k, q, BODY * 0.6) {
                self.sheep[i].penned = Some(k);
                let count = self.penned(k);
                self.events.push(Event::Penned { seat: k, count });
            }
        }
    }

    /// At a pen's mouth the handler, holding the gate open, turns a sheep in.
    fn mouth(&self, p: [f64; 2]) -> [f64; 2] {
        for k in (0..2).filter(|&k| self.open[k]) {
            let ([x0, y0, x1, y1], face) = self.field.pen(k);
            let front = if face > 0.0 { y1 } else { y0 };
            let out = (p[1] - front) * face;
            if p[0].abs() < PEN_W * 0.5 + 0.8 && out > -0.2 && out < 3.4 {
                // beside the gate (against the pen's front): along it to the gap first; in line, inside
                let to = if p[0].abs() > GATE * 0.5 - BODY {
                    [0.0, front + face * 0.9]
                } else {
                    [(x0 + x1) * 0.5, (y0 + y1) * 0.5]
                };
                return mul(unit(sub(to, p)), 2.0);
            }
        }
        [0.0, 0.0]
    }

    /// The field's stone walls push a sheep in: the side walls from a few metres off, the wings (which turn
    /// it toward the gate) only close to.
    fn walls(&self, p: [f64; 2]) -> [f64; 2] {
        let reach = 3.0;
        let (hw, hl) = (self.field.hw, self.field.hl);
        let push = |d: f64| ((reach - d) / reach).max(0.0);
        let mut w = [
            push(p[0] + hw) - push(hw - p[0]),
            push(p[1] + hl) - push(hl - p[1]),
        ];
        for k in 0..2 {
            for s in self.field.wings(k) {
                let off = sub(p, on_segment(p, s));
                let l = len(off);
                let reach = 1.5 + crate::field::WALL;
                if l < reach {
                    w = add(w, mul(unit(off), ((reach - l) / 1.5).min(1.0)));
                }
            }
        }
        w
    }

    /// A sheep shut in a pen mills about in it.
    fn mill(&mut self, i: usize, k: usize, dt: f64) {
        let ([x0, y0, x1, y1], _) = self.field.pen(k);
        let mut room = [0.0, 0.0];
        let p = self.sheep[i].p;
        for (j, o) in self.sheep.iter().enumerate() {
            if j != i && o.penned == Some(k) {
                let off = sub(p, o.p);
                let l = len(off);
                if l < 0.9 {
                    room = add(room, unit(off));
                }
            }
        }
        let turn = self.rng.signed() * 2.0 * dt;
        let s = &mut self.sheep[i];
        let (c, sn) = (turn.cos(), turn.sin());
        s.dir = unit(add(
            [s.dir[0] * c - s.dir[1] * sn, s.dir[0] * sn + s.dir[1] * c],
            mul(room, 0.3),
        ));
        if s.dir == [0.0, 0.0] {
            s.dir = [1.0, 0.0];
        }
        s.speed += (0.25 + len(room) * 0.5 - s.speed) * (dt / 0.4).min(1.0);
        s.p = add(s.p, mul(s.dir, s.speed * dt));
        s.fright *= (-dt / 0.5).exp();
        let m = BODY * 0.9;
        if s.p[0] < x0 + m || s.p[0] > x1 - m || s.p[1] < y0 + m || s.p[1] > y1 - m {
            // turned back by the hurdles
            s.dir = unit(sub([(x0 + x1) * 0.5, (y0 + y1) * 0.5], s.p));
        }
        s.p = [s.p[0].clamp(x0 + m, x1 - m), s.p[1].clamp(y0 + m, y1 - m)];
        s.stride += s.speed * dt;
    }
}

#[cfg(test)]
#[path = "flock_tests.rs"]
mod tests;
