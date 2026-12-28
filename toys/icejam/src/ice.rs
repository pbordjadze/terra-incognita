//! The ice: floes carried by the current, pressing on one another, the banks and the islands. Each floe
//! is a disc to the physics (its cut outline is drawn round it); the contacts are solved as a granular
//! pile is, impulse by impulse with Coulomb friction (Catto's sequential impulses), so a pile at the
//! narrows arches between the bank and the island, and the push of all the ice behind it passes floe to
//! floe along the few contacts that carry it, the force chains (Majmudar and Behringer 2005). Break a
//! floe in the arch and the chain has nothing to stand on: the jam goes. Break one behind it and the
//! chain holds.

use crate::river::{River, Rng};

/// The most floes in the river at once (a pointer storm of charges can't grow it past this).
pub const MAX_FLOES: usize = 240;
/// The current's speed where the river is its usual width (world units a second).
pub const FLOW: f32 = 0.11;
/// Seconds the water's drag takes to bring a floe to the current's speed.
const TAU: f32 = 1.6;
/// Ice on ice, and ice on the banks: Coulomb's friction.
const MU: f32 = 0.12;
const MU_BANK: f32 = 0.25;
const ITERATIONS: usize = 10;
/// The smallest piece the ice breaks into: below it, brash that the current carries off.
pub const BRASH: f32 = 0.012;
/// One floe in so many is a field.
const FIELD_EVERY: u32 = 48;

#[derive(Clone, Copy, Debug)]
pub struct Floe {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub r: f32,
    /// Its outline's turn (it turns as it drifts) and turning rate.
    pub turn: f32,
    pub spin: f32,
    pub seed: f32,
    /// The ice's thickness, 0..1.
    pub thick: f32,
    /// The force on it from its contacts this step, in units of one floe's own push from the current;
    /// and smoothed, for the drawing and the ear.
    pub load: f32,
    pub shown_load: f32,
    /// Seconds it has hardly moved.
    pub still: f32,
    /// Carried over the crest into the village by a flood: out of the river.
    pub stranded: bool,
    /// Seconds since it was made (a piece of a cracked floe flies apart for a moment).
    pub age: f32,
}

impl Floe {
    fn mass(&self) -> f32 {
        self.r * self.r * (0.6 + 0.8 * self.thick)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub a: usize,
    /// The other floe, or none: a bank or an island.
    pub b: Option<usize>,
    /// From a to b (or from the wall into the floe, for a wall).
    pub n: [f32; 2],
    pub depth: f32,
    pub at: [f32; 2],
    /// The normal and tangent impulses, summed over the iterations.
    pub jn: f32,
    pub jt: f32,
    /// The force it carries, in floes' pushes.
    pub force: f32,
}

/// The rules the switches turn off.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub friction: bool,
    pub current: bool,
}

pub struct Ice {
    pub floes: Vec<Floe>,
    pub contacts: Vec<Contact>,
    /// The ice still to come down this spring.
    pub to_come: u32,
    spawn_t: f32,
    /// Floes placed this spring (every so many is a field).
    placed: u32,
    rng: Rng,
    /// Grinding: how much ice slid on ice this step (for the ear), and the strongest new pressure.
    pub grind: f32,
    pub groan: f32,
}

fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

impl Ice {
    pub fn new(seed: u32) -> Ice {
        Ice {
            floes: Vec::with_capacity(MAX_FLOES),
            contacts: Vec::with_capacity(MAX_FLOES * 8),
            to_come: 0,
            spawn_t: 0.0,
            placed: 0,
            rng: Rng::new(seed ^ 0x00a1_1ce5),
            grind: 0.0,
            groan: 0.0,
        }
    }

    /// The spring's ice: `supply` floes to come, and the river already drifting from the top down to just
    /// above the narrows when `opening` (a go is under way from its first second).
    pub fn spring(&mut self, river: &River, seed: u32, opening: bool) {
        self.floes.clear();
        self.contacts.clear();
        self.rng = Rng::new(seed ^ 0x00a1_1ce5);
        self.to_come = river.hard.supply;
        self.spawn_t = 0.0;
        self.placed = 0;
        if opening {
            let mut tries = 0;
            let top = river.narrows - 0.12;
            while self.to_come > 0 && tries < 900 {
                tries += 1;
                // thicker toward the narrows: the head of the drift is already arriving there
                let u = self.rng.unit().sqrt();
                let y = -0.05 + (top + 0.05) * u;
                if self.try_place(river, y) {
                    self.to_come -= 1;
                }
                if self.floes.len() as u32 > river.hard.supply * 2 / 5 {
                    break;
                }
            }
        }
    }

    /// The floes a save held: (x, y, radius, thickness) each, kept to the river and its sizes.
    pub fn place(&mut self, river: &River, floes: &[[f32; 4]]) {
        self.floes.clear();
        let [w, h] = river.size;
        for f in floes.iter().take(MAX_FLOES) {
            let r = f[2].clamp(BRASH * 0.5, river.field_r[1].max(river.floe_r[1]));
            let p = [f[0].clamp(-0.2, w + 0.2), f[1].clamp(-0.5, h + 0.1)];
            self.floes.push(Floe {
                p,
                v: [0.0, 0.0],
                r,
                turn: self.rng.range(0.0, std::f32::consts::TAU),
                spin: self.rng.range(-0.3, 0.3),
                seed: self.rng.unit() * 100.0,
                thick: f[3].clamp(0.0, 1.0),
                load: 0.0,
                shown_load: 0.0,
                still: 2.0,
                stranded: false,
                age: 10.0,
            });
        }
        self.to_come = self.to_come.saturating_sub(self.floes.len() as u32 / 2);
    }

    fn try_place(&mut self, river: &River, y: f32) -> bool {
        let [r0, r1] = river.floe_r;
        // now and then a field: a sheet of ice far bigger than the drift's floes, the kind that lodges
        // across a gap and holds everything behind it
        let field = self.placed % FIELD_EVERY == 2 && self.placed + 20 < river.hard.supply;
        let r = if field {
            self.rng.range(river.field_r[0], river.field_r[1])
        } else {
            self.rng.range(r0, r1)
        };
        let (l, rt) = (river.left_at(y) + r, river.right_at(y) - r);
        if rt <= l {
            return false;
        }
        let x = self.rng.range(l, rt);
        let clear = self
            .floes
            .iter()
            .all(|f| (f.p[0] - x).hypot(f.p[1] - y) > f.r + r);
        if !clear || self.floes.len() >= MAX_FLOES {
            return false;
        }
        let thick = river.hard.thick * self.rng.range(0.7, 1.0);
        self.placed += 1;
        self.floes.push(Floe {
            p: [x, y],
            v: [0.0, FLOW],
            r,
            turn: self.rng.range(0.0, std::f32::consts::TAU),
            spin: self.rng.range(-0.3, 0.3),
            seed: self.rng.unit() * 100.0,
            thick,
            load: 0.0,
            shown_load: 0.0,
            still: 0.0,
            stranded: false,
            age: 10.0,
        });
        true
    }

    /// The current at `p`, `surge` times its usual (a released jam's water rushing out).
    pub fn current(river: &River, p: [f32; 2], surge: f32) -> [f32; 2] {
        let (l, r) = (river.left_at(p[1]), river.right_at(p[1]));
        let width = (r - l).max(0.05);
        let speed = FLOW * (0.4 / width).clamp(0.7, 1.7) * surge;
        let (ll, lr) = river.lean(p[1]);
        let lean = 0.5 * (ll + lr);
        let k = 1.0 / (1.0 + lean * lean).sqrt();
        let mut u = [lean * k * speed, k * speed];
        for isle in &river.islands {
            for c in &isle.parts {
                let d = sub(p, c.c);
                let dist = d[0].hypot(d[1]).max(1e-4);
                if dist < 2.4 * c.r {
                    let e = [d[0] / dist, d[1] / dist];
                    let un = dot(u, e);
                    if un < 0.0 {
                        let k = (c.r / dist).min(1.0).powi(2);
                        u = [u[0] - e[0] * un * k, u[1] - e[1] * un * k];
                    }
                }
            }
        }
        u
    }

    /// One step of `dt` seconds.
    pub fn step(&mut self, river: &River, rules: Rules, surge: f32, dt: f32) {
        self.feed(river, dt);
        for f in self.floes.iter_mut().filter(|f| !f.stranded) {
            if rules.current {
                let u = Ice::current(river, f.p, surge);
                let k = (dt / TAU).min(1.0);
                f.v[0] += (u[0] - f.v[0]) * k;
                f.v[1] += (u[1] - f.v[1]) * k;
            } else {
                // without the current the floes only coast, and slow in the still water
                let k = (dt / (4.0 * TAU)).min(1.0);
                f.v[0] -= f.v[0] * k;
                f.v[1] -= f.v[1] * k;
            }
        }
        self.collide(river);
        self.solve(rules, dt);
        let push = FLOW / TAU;
        for f in &mut self.floes {
            f.load = 0.0;
        }
        self.grind = 0.0;
        // in units of one ordinary floe's push from the current
        let m = 0.028 * 0.028 * 0.6;
        for c in &mut self.contacts {
            c.force = c.jn / dt / (m * push).max(1e-6);
            self.grind += c.jt.abs() / dt / (m * push).max(1e-6) * 0.02;
            self.floes[c.a].load += c.force;
            if let Some(b) = c.b {
                self.floes[b].load += c.force;
            }
        }
        self.groan = 0.0;
        for f in self.floes.iter_mut().filter(|f| !f.stranded) {
            f.p[0] += f.v[0] * dt;
            f.p[1] += f.v[1] * dt;
            if !(f.p[0].is_finite()
                && f.p[1].is_finite()
                && f.v[0].is_finite()
                && f.v[1].is_finite())
            {
                f.p = [river.center(0.0), -1.0];
                f.v = [0.0, FLOW];
            }
            let speed = f.v[0].hypot(f.v[1]);
            f.turn += f.spin * speed / FLOW * dt;
            if speed < 0.15 * FLOW {
                f.still += dt;
            } else {
                f.still = 0.0;
            }
            f.age += dt;
            let k = (dt / 0.4).min(1.0);
            let before = f.shown_load;
            f.shown_load += (f.load.min(40.0) - f.shown_load) * k;
            self.groan = self.groan.max(f.shown_load - before);
        }
        let h = river.size[1];
        self.floes
            .retain(|f| f.stranded || (f.p[1] < h + 0.2 && f.p[1] > -1.5 && f.r >= BRASH * 0.5));
    }

    /// New floes come in at the top while the spring has ice to bring and there is room.
    fn feed(&mut self, river: &River, dt: f32) {
        if self.to_come == 0 {
            return;
        }
        self.spawn_t += dt;
        // about two floes a second across the channel, as fast as the current takes them off
        if self.spawn_t < 0.45 {
            return;
        }
        self.spawn_t = 0.0;
        for _ in 0..4 {
            let y = self.rng.range(-0.12, -0.06);
            if self.try_place(river, y) {
                self.to_come -= 1;
                return;
            }
        }
    }

    fn collide(&mut self, river: &River) {
        self.contacts.clear();
        let n = self.floes.len();
        for i in 0..n {
            let a = self.floes[i];
            if a.stranded {
                continue;
            }
            for j in (i + 1)..n {
                let b = &self.floes[j];
                if b.stranded {
                    continue;
                }
                let d = sub(b.p, a.p);
                let reach = a.r + b.r;
                if d[0].abs() > reach || d[1].abs() > reach {
                    continue;
                }
                let dist = d[0].hypot(d[1]);
                if dist < reach && self.contacts.len() < MAX_FLOES * 8 {
                    let nrm = if dist > 1e-5 {
                        [d[0] / dist, d[1] / dist]
                    } else {
                        [1.0, 0.0]
                    };
                    self.contacts.push(Contact {
                        a: i,
                        b: Some(j),
                        n: nrm,
                        depth: reach - dist,
                        at: [a.p[0] + nrm[0] * a.r, a.p[1] + nrm[1] * a.r],
                        jn: 0.0,
                        jt: 0.0,
                        force: 0.0,
                    });
                }
            }
            self.walls(river, i);
        }
    }

    /// The banks and the islands, pushing floe `i` back into the channel.
    fn walls(&mut self, river: &River, i: usize) {
        let f = self.floes[i];
        let (ll, lr) = river.lean(f.p[1]);
        let left = river.left_at(f.p[1]);
        let right = river.right_at(f.p[1]);
        let push = |n: [f32; 2], depth: f32, at: [f32; 2], cs: &mut Vec<Contact>| {
            if depth > 0.0 && cs.len() < MAX_FLOES * 8 {
                cs.push(Contact {
                    a: i,
                    b: None,
                    n,
                    depth,
                    at,
                    jn: 0.0,
                    jt: 0.0,
                    force: 0.0,
                });
            }
        };
        let kl = 1.0 / (1.0 + ll * ll).sqrt();
        let nl = [kl, -ll * kl];
        push(
            nl,
            (left - f.p[0]) * kl + f.r,
            [left, f.p[1]],
            &mut self.contacts,
        );
        let kr = 1.0 / (1.0 + lr * lr).sqrt();
        let nr = [-kr, lr * kr];
        push(
            nr,
            (f.p[0] - right) * kr + f.r,
            [right, f.p[1]],
            &mut self.contacts,
        );
        for isle in &river.islands {
            for c in &isle.parts {
                let d = sub(f.p, c.c);
                let dist = d[0].hypot(d[1]);
                if dist < c.r + f.r && dist > 1e-5 {
                    let n = [d[0] / dist, d[1] / dist];
                    let at = [c.c[0] + n[0] * c.r, c.c[1] + n[1] * c.r];
                    push(n, c.r + f.r - dist, at, &mut self.contacts);
                }
            }
        }
    }

    fn solve(&mut self, rules: Rules, dt: f32) {
        let mu = if rules.friction { MU } else { 0.02 };
        let mu_bank = if rules.friction { MU_BANK } else { 0.02 };
        for _ in 0..ITERATIONS {
            for k in 0..self.contacts.len() {
                let c = self.contacts[k];
                let a = self.floes[c.a];
                let ia = 1.0 / a.mass();
                let (vb, ib) = match c.b {
                    Some(b) => (self.floes[b].v, 1.0 / self.floes[b].mass()),
                    None => ([0.0, 0.0], 0.0),
                };
                // the wall's normal points into the floe: as if the wall were a and the floe b
                let (rel, sign) = match c.b {
                    Some(_) => (sub(vb, a.v), 1.0),
                    None => (sub(a.v, vb), -1.0),
                };
                let vn = dot(rel, c.n);
                let bias = 0.25 * (c.depth - 0.002).max(0.0) / dt;
                let m = ia + ib;
                let jn = -(vn - bias) / m;
                let jn_new = (c.jn + jn).max(0.0);
                let djn = jn_new - c.jn;
                // tangent
                let t = [-c.n[1], c.n[0]];
                let vt = dot(rel, t);
                let jt = -vt / m;
                let lim = if c.b.is_some() { mu } else { mu_bank } * jn_new;
                let jt_new = (c.jt + jt).clamp(-lim, lim);
                let djt = jt_new - c.jt;
                self.contacts[k].jn = jn_new;
                self.contacts[k].jt = jt_new;
                let imp = [c.n[0] * djn + t[0] * djt, c.n[1] * djn + t[1] * djt];
                let fa = &mut self.floes[c.a];
                fa.v[0] -= imp[0] * ia * sign;
                fa.v[1] -= imp[1] * ia * sign;
                if let Some(b) = c.b {
                    let fb = &mut self.floes[b];
                    fb.v[0] += imp[0] * ib;
                    fb.v[1] += imp[1] * ib;
                }
            }
        }
    }

    /// The floe under `p` (world), the nearest within `slack`.
    pub fn at(&self, p: [f32; 2], slack: f32) -> Option<usize> {
        let mut best = None;
        let mut bd = f32::MAX;
        for (i, f) in self.floes.iter().enumerate() {
            if f.stranded {
                continue;
            }
            let d = (f.p[0] - p[0]).hypot(f.p[1] - p[1]) - f.r;
            if d < slack && d < bd {
                bd = d;
                best = Some(i);
            }
        }
        best
    }

    /// A charge breaks floe `i` into pieces: thin ice into small ones, thick into bigger ones that can
    /// lodge again. Returns the pieces made.
    pub fn crack(&mut self, i: usize) -> usize {
        let Some(f) = self.floes.get(i).copied() else {
            return 0;
        };
        let k = 0.4 + 0.18 * f.thick;
        let r = f.r * k;
        let count = ((1.0 / (k * k)) * 0.8).round().clamp(2.0, 6.0) as usize;
        self.floes.swap_remove(i);
        if r < BRASH {
            return 0;
        }
        let mut made = 0;
        for j in 0..count {
            if self.floes.len() >= MAX_FLOES {
                break;
            }
            let a = f.seed + std::f32::consts::TAU * j as f32 / count as f32;
            let off = (f.r - r) * 0.9;
            let (s, c) = a.sin_cos();
            self.floes.push(Floe {
                p: [f.p[0] + c * off, f.p[1] + s * off],
                v: [f.v[0] + c * 0.05, f.v[1] + s * 0.05 + 0.03],
                r: r * self.rng.range(0.85, 1.05),
                turn: self.rng.range(0.0, std::f32::consts::TAU),
                spin: self.rng.range(-1.0, 1.0),
                seed: self.rng.unit() * 100.0,
                thick: f.thick,
                load: 0.0,
                shown_load: 0.0,
                still: 0.0,
                stranded: false,
                age: 0.0,
            });
            made += 1;
        }
        made
    }

    /// How hard the ice is jammed at the narrows (0 drifting free .. 1 held): how slowly the floes at
    /// the narrows move, once there are enough of them to bridge it.
    pub fn held(&self, river: &River) -> f32 {
        let y = river.narrows;
        let mut area = 0.0;
        let mut moving = 0.0;
        for f in self.floes.iter().filter(|f| !f.stranded) {
            if f.p[1] > y - 0.3 && f.p[1] < y + 0.03 {
                let a = f.r * f.r;
                area += a;
                moving += a * f.v[0].hypot(f.v[1]);
            }
        }
        let floe = river.floe_r[1] * river.floe_r[1];
        if area < 6.0 * floe {
            return 0.0;
        }
        let speed = moving / area;
        let fill = ((area / floe - 6.0) / 6.0).clamp(0.0, 1.0);
        (1.0 - speed / (0.35 * FLOW)).clamp(0.0, 1.0) * fill
    }

    /// Floes still in the river (not stranded).
    pub fn afloat(&self) -> usize {
        self.floes.iter().filter(|f| !f.stranded).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spring_jams_at_the_narrows() {
        let mut jammed = 0;
        for seed in 0..6 {
            let river = River::new([1.0, 2.17], 0, seed, 8);
            let mut ice = Ice::new(seed);
            ice.spring(&river, seed, true);
            let rules = Rules {
                friction: true,
                current: true,
            };
            let mut held: f32 = 0.0;
            for _ in 0..(60 * 30) {
                ice.step(&river, rules, 1.0, 1.0 / 60.0);
                held = held.max(ice.held(&river));
            }
            if held > 0.6 {
                jammed += 1;
            }
        }
        assert!(jammed >= 5, "only {jammed} of 6 springs jammed");
    }
}
