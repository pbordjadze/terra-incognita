//! The mud volcanoes' rules (SOURCES.md has each one's source).
//!
//! Methane of thermogenic origin, 95 to 99.6 per cent of the gas at Dashgil (Mazzini et al. 2009), comes
//! up from kilometres down in slugs through a pipe of mud breccia. At a vent it can't simply leave: the
//! mud is thick (a yield stress), so the gas gathers under a skin of mud that swells into a dome, thins,
//! and tears at many places at once, its film falling back as threads (Rudolph et al. 2024). A gryphon is
//! a steep cone built by its own spills; a salse is a pool of thinner, saltier mud where the bubbles
//! are smaller and send out rings. A spill runs down the cone as a tongue of wet mud and goes on
//! creeping long after (Mazzini et al. 2026), drying pale and cracking. Every few years the whole system
//! lets go: mud breccia and gas burst out, and the gas can catch fire in a column hundreds of metres
//! high (Lökbatan: 1977, 2001, 2012, 2018 and others).
//!
//! What is invented: holding a finger on a vent seals it and the gas it would have let out gathers
//! under it, faster the longer it is held (the real build-up takes years); the sizes and rates are chosen
//! to be watched, not measured.

/// The rules a reader can turn off (`Toy::switches`).
pub const RULES: [&str; 2] = ["Methane rises from far below", "The mud is thick"];
pub const GAS: usize = 0;
pub const THICK: usize = 1;

/// The big gryphon: its height and half-width at the foot (m), and its crater's radius.
pub const CONE_H: f32 = 2.3;
pub const CONE_B: f32 = 2.25;
pub const CRATER: f32 = 0.48;
/// The little gryphon beside it: where, how high, how wide.
pub const KID_X: f32 = 1.4;
pub const KID_H: f32 = 0.72;
pub const KID_B: f32 = 0.6;
/// The salse in front, on the plain: its middle and radius (m).
pub const POOL_X: f32 = -1.08;
pub const POOL_R: f32 = 0.78;

/// Seconds a finger holds the cone before it erupts, and how long one runs.
pub const ERUPT_HOLD: f32 = 3.2;
pub const ERUPT_LEN: f32 = 12.0;
const COOLDOWN: f32 = 20.0;
const G: f32 = 9.8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Gryphon,
    Salse,
}

#[derive(Clone, Debug)]
pub struct Vent {
    pub kind: Kind,
    /// The vent's middle (m from the cone's axis) and the height of its mud (m).
    pub x: f32,
    pub y: f32,
    pub r: f32,
    /// The share of the gas from below that comes up here.
    feed: f32,
    /// Gas gathered under the mud (m³) and the dome it makes (m), and the size this dome tears at.
    pub gas: f32,
    pub dome: f32,
    tear: f32,
    /// Where across the vent the dome stands (m from its middle).
    pub spot: f32,
    /// A tap's bubble: the size it is being blown up to (m), 0 none.
    blow: f32,
    /// A finger holds it, and for how long.
    pub held: bool,
    pub hold_t: f32,
}

impl Vent {
    fn dome_of(gas: f32) -> f32 {
        (gas * 3.0 / std::f32::consts::TAU).max(0.0).cbrt()
    }
}

/// A slug of gas rising in the pipe: which vent it is going to, how deep (1 the chamber, 0 the
/// surface) and how big (m³).
#[derive(Clone, Copy, Debug)]
pub struct Slug {
    pub vent: usize,
    pub depth: f32,
    pub size: f32,
    pub seed: f32,
}

/// A dome that has just torn: its film falling back as threads.
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    pub vent: usize,
    pub spot: f32,
    pub r: f32,
    pub age: f32,
    pub seed: f32,
}

/// A clot of mud in the air (or a block of breccia), then a spot where it landed.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub r: f32,
    /// Seconds since it landed (None: flying).
    pub landed: Option<f32>,
    pub block: bool,
    pub seed: f32,
    /// In front of the cone (on the plain toward the reader) rather than behind.
    pub front: bool,
}

/// A ring on the salse's surface.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub x: f32,
    pub r: f32,
    pub age: f32,
}

/// A tongue of mud down the cone and out on the plain.
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    /// -1 down the left flank, 1 the right; where round the crater it leaves (-1..1 of the crater).
    pub side: f32,
    pub at: f32,
    /// How far it has run (m along the ground), how far it will, and how wide it is.
    pub len: f32,
    pub reach: f32,
    pub width: f32,
    /// 1 fresh and wet, 0 dried pale.
    pub wet: f32,
    pub seed: f32,
}

/// What the ear and the hand are told of (`sound.rs`, haptics).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A dome tore: its size (m across), where (-1 left .. 1 right), and whether a finger let it go.
    Plop { size: f32, pan: f32, big: bool },
    /// The cone erupts.
    Erupt,
    /// A block of breccia landed.
    Thump { size: f32, pan: f32 },
}

pub struct Eruption {
    pub age: f32,
}

impl Eruption {
    /// How much flame stands over the crater now (0..1).
    pub fn flame(&self) -> f32 {
        let a = self.age;
        let up = ((a - 0.9) / 1.8).clamp(0.0, 1.0);
        let down = ((ERUPT_LEN - a) / 4.0).clamp(0.0, 1.0);
        up * up * (3.0 - 2.0 * up) * down
    }
    /// How hard the ground shakes (0..1).
    pub fn shake(&self) -> f32 {
        let a = self.age;
        if a < 0.8 {
            a / 0.8
        } else {
            (1.0 - (a - 0.8) / 5.0).max(0.0)
        }
    }
}

pub struct Mud {
    pub vents: Vec<Vent>,
    pub slugs: Vec<Slug>,
    pub bursts: Vec<Burst>,
    pub drops: Vec<Drop>,
    pub rings: Vec<Ring>,
    pub flows: Vec<Flow>,
    pub eruption: Option<Eruption>,
    pub cooldown: f32,
    pub on: [bool; 2],
    pub events: Vec<Event>,
    /// How much gas the chamber is pushing up now (1 the resting rate), for the section's drawing.
    pub surge: f32,
    pub t: f32,
    owed: f32,
    seed: u32,
}

const MAX_SLUGS: usize = 90;
const MAX_DROPS: usize = 260;
const MAX_FLOWS: usize = 14;
/// The gas that comes up from below at rest (m³ a second), over the three vents.
const FLUX: f32 = 0.011;

/// The ground's height (m) at `x` on the cones, and 0 on the plain.
pub fn ground(x: f32) -> f32 {
    let big = CONE_H * (1.0 - x.abs() / CONE_B);
    let kid = KID_H * (1.0 - (x - KID_X).abs() / KID_B);
    big.max(kid).clamp(0.0, CONE_H - 0.06)
}

impl Mud {
    pub fn new(seed: u32) -> Mud {
        let vent = |kind, x, y, r, feed| Vent {
            kind,
            x,
            y,
            r,
            feed,
            gas: 0.0,
            dome: 0.0,
            tear: 0.15,
            spot: 0.0,
            blow: 0.0,
            held: false,
            hold_t: 0.0,
        };
        let mut m = Mud {
            vents: vec![
                vent(Kind::Gryphon, 0.0, CONE_H - 0.06, CRATER, 0.5),
                vent(Kind::Gryphon, KID_X, KID_H - 0.03, 0.12, 0.17),
                vent(Kind::Salse, POOL_X, 0.0, POOL_R, 0.33),
            ],
            slugs: Vec::with_capacity(MAX_SLUGS),
            bursts: Vec::with_capacity(16),
            drops: Vec::with_capacity(MAX_DROPS),
            rings: Vec::with_capacity(24),
            flows: Vec::with_capacity(MAX_FLOWS),
            eruption: None,
            cooldown: 0.0,
            on: [true; 2],
            events: Vec::with_capacity(16),
            surge: 1.0,
            t: 0.0,
            owed: 0.0,
            seed: seed | 1,
        };
        for i in 0..m.vents.len() {
            m.vents[i].tear = m.tear(i);
        }
        m.opening();
        m
    }

    /// The opening: tongues of old spills, dry and fresh, down the cone, gas already in the pipe, and
    /// the crater's dome half grown, so the first second is already going.
    fn opening(&mut self) {
        let old = [
            (-1.0, -0.6, 3.9, 0.0),
            (1.0, 0.7, 3.4, 0.05),
            (-1.0, 0.2, 2.6, 0.35),
            (1.0, -0.2, 1.7, 0.9),
        ];
        for (side, at, len, wet) in old {
            let s = self.rand();
            self.flows.push(Flow {
                side,
                at,
                len,
                reach: len + 0.15,
                width: 0.32 + 0.12 * s,
                wet,
                seed: s * 100.0,
            });
        }
        for k in 0..14 {
            let vent = [0, 0, 0, 2, 2, 1][k % 6];
            let s = self.rand();
            self.slugs.push(Slug {
                vent,
                depth: k as f32 / 14.0,
                size: 0.0008 + 0.002 * s,
                seed: s * 50.0,
            });
        }
        self.vents[0].gas = 0.0045;
        self.vents[0].tear = 0.17;
        self.vents[2].gas = 0.0015;
    }

    pub fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The size a vent's next dome tears at (m): domes on a gryphon's thick mud get big, on the salse's
    /// thinner mud smaller, and with the mud as thin as water they tear as soon as they form.
    fn tear(&mut self, i: usize) -> f32 {
        let s = self.rand();
        if !self.on[THICK] {
            return 0.012 + 0.014 * s;
        }
        match (self.vents[i].kind, i) {
            (Kind::Salse, _) => 0.05 + 0.08 * s * s,
            (_, 0) => 0.12 + 0.2 * s,
            _ => 0.045 + 0.06 * s,
        }
    }

    pub fn set(&mut self, i: usize, on: bool) {
        if i < self.on.len() {
            self.on[i] = on;
            for v in 0..self.vents.len() {
                self.vents[v].tear = self.tear(v).min(self.vents[v].tear);
            }
        }
    }

    pub fn erupting(&self) -> bool {
        self.eruption.is_some()
    }

    /// A finger came down on vent `i` (or left it, `false`).
    pub fn hold(&mut self, i: usize, on: bool) {
        let Some(v) = self.vents.get_mut(i) else {
            return;
        };
        if on {
            v.held = true;
            v.hold_t = 0.0;
            return;
        }
        if !v.held {
            return;
        }
        v.held = false;
        let (dome, held) = (v.dome, v.hold_t);
        if dome > 0.03 {
            self.tear_dome(i, held > 0.5);
        }
    }

    /// A tap on vent `i`: a big dome tears now; otherwise a bubble comes up at once, swells for
    /// three tenths of a second and goes.
    pub fn pop(&mut self, i: usize) {
        if i >= self.vents.len() {
            return;
        }
        let s = self.rand();
        let size = match (self.vents[i].kind, i) {
            (Kind::Salse, _) => 0.34 + 0.1 * s,
            (_, 0) => 0.22 + 0.1 * s,
            _ => 0.12 + 0.04 * s,
        };
        let size = if self.on[THICK] { size } else { size * 0.4 };
        // a dome already as big tears now; a smaller one is blown up from what it holds
        if self.vents[i].dome >= size {
            self.tear_dome(i, false);
            return;
        }
        self.vents[i].blow = self.vents[i].blow.max(size);
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.rise(dt);
        self.vents_step(dt);
        self.erupt_step(dt);
        self.fly(dt);
        self.creep(dt);
        for r in &mut self.rings {
            r.age += dt;
            if r.age > 0.0 {
                r.r += dt * (1.3 - 0.6 * r.age).max(0.12);
            }
        }
        self.rings.retain(|r| r.age < 1.8);
        for b in &mut self.bursts {
            b.age += dt;
        }
        self.bursts.retain(|b| b.age < 0.42);
    }

    /// Gas comes up from the chamber in slugs, faster near the top as it expands.
    fn rise(&mut self, dt: f32) {
        let erupting = self.eruption.as_ref().map_or(0.0, |e| e.shake());
        let held = self
            .vents
            .iter()
            .filter(|v| v.held)
            .map(|v| v.hold_t)
            .fold(0.0, f32::max);
        self.surge = 1.0 + 0.5 * held + 5.0 * erupting;
        if self.on[GAS] {
            self.owed += FLUX * self.surge * dt;
        }
        while self.owed > 0.0 && self.slugs.len() < MAX_SLUGS {
            let s = self.rand();
            let size = 0.0006 + 0.0024 * s * s;
            let pick = self.rand();
            let vent = if pick < self.vents[0].feed {
                0
            } else if pick < self.vents[0].feed + self.vents[1].feed {
                1
            } else {
                2
            };
            let seed = self.rand() * 50.0;
            self.slugs.push(Slug {
                vent,
                depth: 1.0,
                size,
                seed,
            });
            self.owed -= size;
        }
        self.owed = self.owed.min(0.01);
        let fast = 1.0 + 2.0 * erupting;
        for s in &mut self.slugs {
            s.depth -= dt * fast * (0.2 + 0.55 * (1.0 - s.depth));
        }
        let mut k = 0;
        while k < self.slugs.len() {
            if self.slugs[k].depth <= 0.0 {
                let s = self.slugs.swap_remove(k);
                self.vents[s.vent].gas += s.size;
            } else {
                k += 1;
            }
        }
    }

    fn vents_step(&mut self, dt: f32) {
        for i in 0..self.vents.len() {
            let thick = self.on[THICK];
            let v = &mut self.vents[i];
            if v.held {
                v.hold_t += dt;
                // sealed: what would have come up gathers, more the longer it is held
                if self.on[GAS] && thick {
                    v.gas += dt * 0.006 * (1.0 + 3.0 * v.hold_t);
                }
            }
            if v.blow > 0.0 {
                let want = std::f32::consts::TAU / 3.0 * v.blow.powi(3);
                v.gas += dt * want / 0.3;
            }
            v.dome = Vent::dome_of(v.gas);
            let cap = if v.kind == Kind::Salse { 0.42 } else { 0.62 };
            let over = if v.blow > 0.0 {
                v.dome >= v.blow
            } else if v.held && thick {
                v.dome > cap
            } else {
                v.dome > v.tear
            };
            if over {
                let big = v.held;
                self.tear_dome(i, big);
            }
        }
        let start = {
            let v = &self.vents[0];
            v.held && v.hold_t > ERUPT_HOLD && self.eruption.is_none() && self.cooldown <= 0.0
        };
        if start && self.on[GAS] && self.on[THICK] {
            self.vents[0].held = false;
            self.vents[0].gas = 0.0;
            self.vents[0].dome = 0.0;
            self.eruption = Some(Eruption { age: 0.0 });
            self.events.push(Event::Erupt);
        }
    }

    /// Vent `i`'s dome tears: a plop, its film falling as threads, clots thrown, a ring, and on a
    /// cone a spill if it was big.
    fn tear_dome(&mut self, i: usize, big: bool) {
        let v = &self.vents[i];
        let (r, x, y, kind, spot) = (v.dome, v.x + v.spot, v.y, v.kind, v.spot);
        if r <= 0.0 {
            return;
        }
        let seed = self.rand() * 100.0;
        self.bursts.push(Burst {
            vent: i,
            spot,
            r,
            age: 0.0,
            seed,
        });
        if self.bursts.len() > 12 {
            self.bursts.remove(0);
        }
        self.events.push(Event::Plop {
            size: 2.0 * r,
            pan: (x / 4.0).clamp(-1.0, 1.0),
            big,
        });
        if self.events.len() > 32 {
            self.events.remove(0);
        }
        let clots = ((r * 60.0) as usize).min(if big { 26 } else { 9 });
        for _ in 0..clots {
            let (a, b, c) = (self.rand(), self.rand(), self.rand());
            let speed = (1.2 + 4.5 * r) * (0.5 + a) * if big { 1.4 } else { 1.0 };
            let ang = (b - 0.5) * 1.6;
            self.throw(Drop {
                p: [x + (c - 0.5) * r * 1.6, y + 0.02],
                v: [speed * ang.sin(), speed * ang.cos()],
                r: 0.028 + 0.06 * c * (0.4 + r * 2.0),
                landed: None,
                block: false,
                seed: a * 97.0,
                front: kind == Kind::Salse || b > 0.5,
            });
        }
        if kind == Kind::Salse {
            // two rings, the second a moment behind the first, running out to the rim
            for (r0, age) in [(r * 1.1, 0.0), (r * 0.5, -0.22)] {
                self.rings.push(Ring { x, r: r0, age });
            }
            while self.rings.len() > 20 {
                self.rings.remove(0);
            }
        }
        if kind == Kind::Gryphon && (big || r > 0.14) {
            self.spill(i, r * if big { 9.0 } else { 4.0 });
        }
        let t = self.tear(i);
        let wander = (self.rand() - 0.5) * if kind == Kind::Salse { 1.0 } else { 0.3 };
        let v = &mut self.vents[i];
        v.gas = 0.0;
        v.dome = 0.0;
        v.tear = t;
        v.blow = 0.0;
        v.spot = wander * v.r;
        v.hold_t = 0.0;
    }

    /// A tongue of mud leaves the crater and runs `reach` metres.
    fn spill(&mut self, vent: usize, reach: f32) {
        let (a, b, c) = (self.rand(), self.rand(), self.rand());
        let thin = !self.on[THICK];
        let reach = (reach * if thin { 2.0 } else { 1.0 }).clamp(0.6, 5.6);
        let side = if a < 0.5 { -1.0 } else { 1.0 };
        if self.flows.len() >= MAX_FLOWS {
            // the driest goes under the new one
            if let Some(k) = (0..self.flows.len())
                .min_by(|&i, &j| self.flows[i].wet.total_cmp(&self.flows[j].wet))
            {
                self.flows.remove(k);
            }
        }
        let small = vent != 0;
        self.flows.push(Flow {
            side,
            at: (b - 0.5) * 1.4,
            len: 0.0,
            reach: if small { reach.min(1.2) } else { reach },
            width: (0.16 + 0.16 * c) * if thin { 0.55 } else { 1.0 },
            wet: 1.0,
            seed: c * 100.0 + if small { 1000.0 } else { 0.0 },
        });
    }

    fn erupt_step(&mut self, dt: f32) {
        let Some(e) = self.eruption.as_mut() else {
            return;
        };
        e.age += dt;
        let age = e.age;
        if age > ERUPT_LEN {
            self.eruption = None;
            self.cooldown = COOLDOWN;
            self.spill(0, 4.8);
            return;
        }
        // the breccia: blocks thrown hard in the first seconds, then fewer
        let rate = if age < 0.5 {
            0.0
        } else {
            40.0 * (-(age - 0.5) / 1.6).exp()
        };
        self.owed_blocks(rate * dt);
        if (age - dt) < 0.6 && age >= 0.6 {
            self.spill(0, 3.0);
        }
    }

    fn owed_blocks(&mut self, n: f32) {
        let whole = n.floor() as usize + usize::from(self.rand() < n.fract());
        for _ in 0..whole {
            let (a, b, c, d) = (self.rand(), self.rand(), self.rand(), self.rand());
            let speed = 5.0 + 9.0 * a;
            let ang = (b - 0.5) * 0.9;
            self.throw(Drop {
                p: [(c - 0.5) * CRATER * 1.5, CONE_H],
                v: [speed * ang.sin(), speed * ang.cos()],
                r: 0.04 + 0.14 * d * d,
                landed: None,
                block: true,
                seed: a * 91.0,
                front: c > 0.5,
            });
        }
    }

    fn throw(&mut self, d: Drop) {
        if self.drops.len() >= MAX_DROPS {
            // the oldest landed spot goes first, else the oldest of all
            let k = self
                .drops
                .iter()
                .position(|d| d.landed.is_some())
                .unwrap_or(0);
            self.drops.swap_remove(k);
        }
        self.drops.push(d);
    }

    fn fly(&mut self, dt: f32) {
        let mut thumps = Vec::new();
        for d in &mut self.drops {
            match d.landed.as_mut() {
                Some(age) => *age += dt,
                None => {
                    d.v[1] -= G * dt;
                    d.p[0] += d.v[0] * dt;
                    d.p[1] += d.v[1] * dt;
                    let floor = if d.front { 0.0 } else { ground(d.p[0]) };
                    if d.v[1] < 0.0 && d.p[1] <= floor {
                        d.p[1] = floor;
                        d.landed = Some(0.0);
                        if d.block && d.r > 0.07 {
                            thumps.push(Event::Thump {
                                size: d.r,
                                pan: (d.p[0] / 4.0).clamp(-1.0, 1.0),
                            });
                        }
                    }
                }
            }
        }
        self.drops.retain(|d| {
            d.landed
                .is_none_or(|a| a < if d.block { 26.0 } else { 14.0 })
                && d.p[1] > -2.0
        });
        for e in thumps.into_iter().take(3) {
            if self.events.len() < 32 {
                self.events.push(e);
            }
        }
    }

    /// Tongues run fast at first and then creep on, slower and slower; they dry pale over a minute.
    fn creep(&mut self, dt: f32) {
        let thin = !self.on[THICK];
        for f in &mut self.flows {
            let left = f.reach - f.len;
            let speed = if thin { 2.2 } else { 0.9 };
            f.len += (left * speed * dt).max(0.0) + if left > 0.0 { 0.004 * dt } else { 0.0 };
            f.len = f.len.min(f.reach);
            f.wet = (f.wet - dt / 55.0).max(0.0);
        }
    }

    /// How sealed-in the crater is now (0..1): the held vent's dome against its cap.
    pub fn pressure(&self) -> f32 {
        let v = &self.vents[0];
        if v.held {
            (v.hold_t / ERUPT_HOLD).min(1.0)
        } else {
            0.0
        }
    }

    /// Keeps only what restoring a saved string can't break: switches as given.
    pub fn sane(&mut self) {
        for v in &mut self.vents {
            if !v.gas.is_finite() || v.gas < 0.0 {
                v.gas = 0.0;
            }
            v.gas = v.gas.min(0.4);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_alone_the_vents_keep_plopping() {
        let mut m = Mud::new(7);
        let mut plops = 0;
        for _ in 0..600 {
            m.step(1.0 / 60.0);
            plops += m
                .events
                .drain(..)
                .filter(|e| matches!(e, Event::Plop { .. }))
                .count();
        }
        assert!(plops >= 4, "only {plops} plops in ten seconds");
    }

    #[test]
    fn with_no_gas_from_below_the_vents_fall_quiet() {
        let mut m = Mud::new(7);
        m.set(GAS, false);
        for _ in 0..600 {
            m.step(1.0 / 60.0);
        }
        m.events.clear();
        for _ in 0..600 {
            m.step(1.0 / 60.0);
        }
        assert!(m.events.is_empty());
    }

    #[test]
    fn a_long_hold_erupts_and_then_rests() {
        let mut m = Mud::new(9);
        m.hold(0, true);
        for _ in 0..((ERUPT_HOLD + 0.5) * 60.0) as usize {
            m.step(1.0 / 60.0);
        }
        assert!(m.erupting());
        m.hold(0, false);
        for _ in 0..((ERUPT_LEN + 1.0) * 60.0) as usize {
            m.step(1.0 / 60.0);
        }
        assert!(!m.erupting());
        m.hold(0, true);
        for _ in 0..((ERUPT_HOLD + 0.5) * 60.0) as usize {
            m.step(1.0 / 60.0);
        }
        assert!(!m.erupting(), "it must rest before it erupts again");
    }

    #[test]
    fn a_storm_of_taps_stays_bounded() {
        let mut m = Mud::new(3);
        for k in 0..5000 {
            m.pop(k % 3);
            m.hold(k % 3, k % 2 == 0);
            m.step(0.004);
        }
        assert!(m.drops.len() <= MAX_DROPS && m.flows.len() <= MAX_FLOWS);
        assert!(m.slugs.len() <= MAX_SLUGS && m.events.len() <= 40);
    }
}
