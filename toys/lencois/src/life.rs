//! What lives in the lagoon. Water fleas (Cladocera) hatch from resting eggs that waited in the dry sand;
//! while the water lasts they bear young, and as it falls they lay resting eggs again, which sink into the
//! sand and wait for the next rains. When the river joins the lagoon a shoal of small silver fish swims in
//! over the saddle and eats them; the fish caught when the river falls away die as the lagoon dries. A
//! traíra (Hoplias malabaricus), a wolf fish, sleeps the dry season in the damp mud under the floor and
//! comes out when the water returns. What is measured and what is invented: `SOURCES.md`.

use crate::sim::{Rng, Weather, EGGS};
use crate::stage::{ground, CHANNEL_X, SILL, SILL_X};

/// An egg in the sand: where, and how long it has been under water.
#[derive(Clone, Copy, Debug)]
pub struct Egg {
    pub p: [f64; 2],
    pub wet: f64,
    /// how long under water it waits before it hatches (s)
    pub wait: f64,
    /// still sinking to the floor (a new egg), or lodged
    pub sinking: bool,
    /// its own shape: how big, how it lies, how its two eggs show (`cels::egg`)
    pub seed: u64,
}

/// A water flea.
#[derive(Clone, Copy, Debug)]
pub struct Flea {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub age: f64,
    pub life: f64,
    /// till its next stroke of the antennae, and how fresh the last one is (0..1)
    pub hop: f64,
    pub stroke: f64,
    /// till it bears young or lays an egg
    pub brood: f64,
    pub size: f64,
    pub dead: f64,
}

/// A small silver fish of the shoal.
#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub tail: f64,
    /// how long it has lain stranded (s); 0 while it swims
    pub stranded: f64,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wolf {
    /// curled in the mud under the floor
    Asleep,
    /// digging out or in (0..1 of the way out)
    Digging(f64),
    Awake,
}

/// The traíra.
#[derive(Clone, Copy, Debug)]
pub struct Traira {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub state: Wolf,
    pub tail: f64,
    /// a lunge in progress (s left), and its target
    pub lunge: f64,
    pub jaw: f64,
}

/// Where the traíra sleeps: in the clay's mud just under the hollow's floor.
pub const BURROW: [f64; 2] = [0.35, -0.8];
/// How deep the lagoon must stand before the traíra wakes (it sleeps through the first rains), and how
/// shallow before it goes back down.
pub const WAKES_AT: f64 = 1.55;
pub const SLEEPS_AT: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Life {
    Hatch(f64),
    Born(f64),
    Laid(f64),
    Eaten(f64),
    FishIn,
    Wakes,
    Lunge(f64),
    Burrows,
    Stranded(f64),
}

const MAX_EGGS: usize = 56;
const MAX_FLEAS: usize = 40;
const MAX_FISH: usize = 14;

pub struct Lagoon {
    pub eggs: Vec<Egg>,
    pub fleas: Vec<Flea>,
    pub fish: Vec<Fish>,
    pub wolf: Traira,
    pub events: Vec<Life>,
    rng: Rng,
    /// till the next fish comes in over the saddle
    next_fish: f64,
    /// how long the lagoon has stood deep enough to wake the traíra, or shallow enough to send it down
    deep: f64,
}

/// An egg's place in the sand at x: a little under the surface, most near it, a few deeper.
fn lodged(x: f64, r: &mut Rng) -> [f64; 2] {
    let u = r.unit();
    [x, ground(x) - 0.08 - 0.4 * u]
}

impl Lagoon {
    pub fn new(seed: u64, w: &Weather) -> Lagoon {
        let mut rng = Rng::new(seed);
        let mut eggs = Vec::with_capacity(MAX_EGGS);
        // in drifts along the hollow, where the wind and the last water left them: a few clumps on the
        // floor, where the water stands longest, and strays between
        let mut drifts = [0.0f64; 6];
        for (k, d) in drifts.iter_mut().enumerate() {
            *d = -2.0 + 4.9 * (k as f64 + 0.2 + 0.6 * rng.unit()) / 6.0;
        }
        for i in 0..44 {
            let x = if i % 5 == 4 {
                -2.2 + 5.0 * rng.unit()
            } else {
                drifts[i % 6] + 0.28 * (rng.signed() + rng.signed())
            };
            let wait = 0.6 + rng.unit() * 7.0;
            eggs.push(Egg {
                p: lodged(x, &mut rng),
                wet: 0.0,
                wait,
                sinking: false,
                seed: (rng.unit() * 1e9) as u64,
            });
        }
        let mut l = Lagoon {
            eggs,
            fleas: Vec::with_capacity(MAX_FLEAS),
            fish: Vec::with_capacity(MAX_FISH),
            wolf: Traira {
                p: BURROW,
                v: [0.3, 0.0],
                state: Wolf::Asleep,
                tail: 0.0,
                lunge: 0.0,
                jaw: 0.0,
            },
            events: Vec::with_capacity(64),
            rng,
            next_fish: 0.0,
            deep: 0.0,
        };
        // a year that opens with water in the hollow: the eggs under it have hatched already
        if w.level > 0.4 {
            l.eggs.retain(|e| ground(e.p[0]) > w.level - 0.4);
            for k in 0..16 {
                let x = -2.0 + 4.5 * (k as f64 + 0.5) / 16.0;
                if ground(x) + 0.4 < w.level {
                    let y = ground(x) + 0.25 + l.rng.unit() * (w.level - ground(x) - 0.4);
                    let size = 0.8 + 0.3 * l.rng.unit();
                    l.add_flea([x, y], size);
                }
            }
        }
        l
    }

    fn add_flea(&mut self, p: [f64; 2], size: f64) {
        if self.fleas.len() >= MAX_FLEAS {
            return;
        }
        let r = &mut self.rng;
        self.fleas.push(Flea {
            p,
            v: [0.0, 0.6],
            age: 0.0,
            life: 22.0 + 14.0 * r.unit(),
            hop: 0.2 * r.unit(),
            stroke: 1.0,
            brood: 5.0 + 6.0 * r.unit(),
            size,
            dead: 0.0,
        });
    }

    /// A finger taps the water at `p`: the fleas near it row away, the fish dart off.
    pub fn startle(&mut self, p: [f64; 2]) {
        for f in &mut self.fleas {
            let d = [f.p[0] - p[0], f.p[1] - p[1]];
            let r = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if r < 1.6 && f.dead == 0.0 {
                let k = 2.2 / r.max(0.25);
                f.v = [
                    d[0] / r.max(0.1) * k.min(4.0),
                    d[1] / r.max(0.1) * k.min(4.0),
                ];
                f.stroke = 1.0;
                f.hop = 0.3;
            }
        }
        for f in &mut self.fish {
            let d = [f.p[0] - p[0], f.p[1] - p[1]];
            let r = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if r < 2.5 && f.stranded == 0.0 {
                f.v = [d[0] / r.max(0.1) * 5.0, d[1] / r.max(0.1) * 5.0];
            }
        }
    }

    /// One step: `beat` is true when the music reaches an eighth note, the moment eggs ready to hatch do.
    pub fn run(&mut self, dt: f64, w: &Weather, beat: bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.eggs_step(dt, w, beat);
        self.fleas_step(dt, w);
        self.fish_step(dt, w);
        self.wolf_step(dt, w);
    }

    fn eggs_step(&mut self, dt: f64, w: &Weather, beat: bool) {
        if !w.on[EGGS] {
            self.eggs.clear();
            return;
        }
        let mut hatched = 0;
        let mut i = 0;
        while i < self.eggs.len() {
            let e = &mut self.eggs[i];
            if e.sinking {
                e.p[1] -= 0.8 * dt;
                let floor = ground(e.p[0]) - 0.15;
                if e.p[1] <= floor {
                    e.p[1] = floor;
                    e.sinking = false;
                    e.wet = 0.0;
                }
                i += 1;
                continue;
            }
            let under = w.in_water([e.p[0], ground(e.p[0]) + 0.05]);
            e.wet = if under { e.wet + dt } else { 0.0 };
            // an egg laid this season does not hatch till it has dried: only last year's wait now
            if under && e.wet > e.wait && beat && hatched < 2 && self.fleas.len() < MAX_FLEAS {
                let at = [e.p[0], ground(e.p[0]) + 0.15];
                self.eggs.swap_remove(i);
                self.add_flea(at, 0.45);
                self.events.push(Life::Hatch(at[0]));
                hatched += 1;
                continue;
            }
            i += 1;
        }
    }

    fn fleas_step(&mut self, dt: f64, w: &Weather) {
        let falling = crate::sim::wet(w.year) < 0.05;
        let mut born: Vec<[f64; 2]> = Vec::new();
        for f in &mut self.fleas {
            if f.dead > 0.0 {
                f.dead += dt;
                f.v[1] = -0.3;
                f.p[1] = (f.p[1] + f.v[1] * dt).max(ground(f.p[0]) + 0.05);
                continue;
            }
            f.age += dt;
            f.size = (f.size + dt * 0.04).min(1.0);
            f.stroke = (f.stroke - dt * 3.0).max(0.0);
            f.hop -= dt;
            if f.hop <= 0.0 {
                // a stroke of the antennae: a little jump up and aside
                f.hop = 0.35 + 0.45 * self.rng.unit();
                f.v[0] += self.rng.signed() * 0.9;
                f.v[1] += 0.45 + 0.35 * self.rng.unit();
                f.stroke = 1.0;
            }
            // they sink between strokes, and the water slows them; each keeps to a depth of its own
            let home = ground(f.p[0])
                + (w.water_at(f.p[0]) - ground(f.p[0])) * (0.25 + 0.5 * f.life.fract());
            f.v[1] -= (0.55 + if f.p[1] > home { 0.9 } else { 0.0 }) * dt;
            let drag = (-2.8 * dt).exp();
            f.v = [f.v[0] * drag, f.v[1] * drag];
            f.p[0] += f.v[0] * dt;
            f.p[1] += f.v[1] * dt;
            let top = w.water_at(f.p[0]) - 0.12;
            let floor = ground(f.p[0]) + 0.1;
            if top < floor + 0.05 {
                // the water has gone from under it
                f.dead = dt;
                continue;
            }
            f.p[1] = f.p[1].clamp(floor, top);
            if f.p[1] >= top {
                f.v[1] = f.v[1].min(0.0);
            }
            let (l, r) = crate::stage::shores(w.level.min(SILL - 0.01));
            let right = if w.joined { CHANNEL_X + 0.4 } else { r };
            f.p[0] = f.p[0].clamp(l + 0.1, right - 0.1);
            f.brood -= dt;
            if f.brood <= 0.0 && f.age > 3.0 {
                f.brood = 7.0 + 6.0 * self.rng.unit();
                if falling || w.level < 0.6 {
                    if w.on[EGGS] && self.rng.unit() < 0.7 {
                        born.push([f.p[0], -f.p[1]]);
                    }
                } else {
                    born.push(f.p);
                }
            }
            if f.age > f.life {
                f.dead = dt;
            }
        }
        for p in born {
            if p[1] <= 0.0 {
                // a resting egg (an ephippium), let go to sink into the sand
                if self.eggs.len() < MAX_EGGS {
                    let wait = 0.6 + self.rng.unit() * 7.0;
                    self.eggs.push(Egg {
                        p: [p[0], -p[1]],
                        wet: -1000.0,
                        wait,
                        sinking: true,
                        seed: (self.rng.unit() * 1e9) as u64,
                    });
                    self.events.push(Life::Laid(p[0]));
                }
            } else if self.fleas.len() < MAX_FLEAS {
                self.add_flea(p, 0.4);
                self.events.push(Life::Born(p[0]));
            }
        }
        self.fleas.retain(|f| f.dead < 1.2);
    }

    fn fish_step(&mut self, dt: f64, w: &Weather) {
        // the shoal comes in over the saddle while the river and the lagoon are one
        self.next_fish -= dt;
        if w.joined && self.next_fish <= 0.0 && self.fish.len() < MAX_FISH {
            self.next_fish = 0.35 + 0.5 * self.rng.unit();
            let y = SILL + 0.15 + self.rng.unit() * (w.level - SILL - 0.2).max(0.05);
            let seed = (self.rng.unit() * 1e6) as u64;
            self.fish.push(Fish {
                p: [CHANNEL_X + 0.3, y],
                v: [-2.4, 0.0],
                tail: self.rng.unit(),
                stranded: 0.0,
                seed,
            });
            if self.fish.len() == 1 {
                self.events.push(Life::FishIn);
            }
        }
        let n = self.fish.len();
        for i in 0..n {
            let mut f = self.fish[i];
            if f.stranded > 0.0 {
                f.stranded += dt;
                self.fish[i] = f;
                continue;
            }
            let mut acc = self.shoal_pull(i);
            // the nearest flea draws it
            if let Some((j, d)) = self.nearest_flea(f.p, 2.6) {
                let q = self.fleas[j].p;
                acc[0] += (q[0] - f.p[0]) / d.max(0.1) * 5.0;
                acc[1] += (q[1] - f.p[1]) / d.max(0.1) * 5.0;
                if d < 0.22 {
                    self.fleas[j].dead = 1.2;
                    self.events.push(Life::Eaten(q[0]));
                }
            }
            // the traíra frightens it
            if self.wolf.state == Wolf::Awake {
                let d = [f.p[0] - self.wolf.p[0], f.p[1] - self.wolf.p[1]];
                let r = (d[0] * d[0] + d[1] * d[1]).sqrt();
                if r < 1.8 {
                    acc[0] += d[0] / r.max(0.1) * 9.0;
                    acc[1] += d[1] / r.max(0.1) * 9.0;
                }
            }
            f.v[0] += acc[0] * dt;
            f.v[1] += acc[1] * dt;
            let sp = (f.v[0] * f.v[0] + f.v[1] * f.v[1]).sqrt();
            let most = 3.2;
            if sp > most {
                f.v = [f.v[0] / sp * most, f.v[1] / sp * most];
            }
            f.v = [f.v[0] * (-0.6 * dt).exp(), f.v[1] * (-0.6 * dt).exp()];
            f.p[0] += f.v[0] * dt;
            f.p[1] += f.v[1] * dt;
            f.tail += dt * (2.0 + sp * 2.5);
            let top = w.water_at(f.p[0]) - 0.2;
            let floor = ground(f.p[0]) + 0.25;
            if top < floor + 0.1 {
                // no water left under it: stranded on the sand
                f.stranded = dt;
                f.p[1] = ground(f.p[0]) + 0.08;
                self.events.push(Life::Stranded(f.p[0]));
            } else {
                if f.p[1] > top {
                    f.p[1] = top;
                    f.v[1] = -f.v[1].abs() * 0.5;
                }
                if f.p[1] < floor {
                    f.p[1] = floor;
                    f.v[1] = f.v[1].abs() * 0.5;
                }
                let (l, r) = crate::stage::shores(w.level.min(SILL - 0.01));
                let right = if w.joined { CHANNEL_X + 0.3 } else { r - 0.3 };
                if f.p[0] < l + 0.4 {
                    f.v[0] = f.v[0].abs();
                }
                if f.p[0] > right {
                    f.v[0] = -f.v[0].abs();
                    f.p[0] = right;
                }
            }
            self.fish[i] = f;
        }
        self.fish.retain(|f| f.stranded < 3.0);
    }

    /// A fish's pull toward the shoal: toward its neighbours, away from the very near, along with them.
    fn shoal_pull(&self, i: usize) -> [f64; 2] {
        let f = self.fish[i];
        let mut acc = [0.0, 0.0];
        for (j, g) in self.fish.iter().enumerate() {
            if j == i || g.stranded > 0.0 {
                continue;
            }
            let d = [g.p[0] - f.p[0], g.p[1] - f.p[1]];
            let r = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.05);
            if r < 0.45 {
                acc[0] -= d[0] / r * 3.0;
                acc[1] -= d[1] / r * 3.0;
            } else if r < 2.5 {
                acc[0] += d[0] / r * 0.8 + (g.v[0] - f.v[0]) * 0.4;
                acc[1] += d[1] / r * 0.8 + (g.v[1] - f.v[1]) * 0.4;
            }
        }
        // a little wander of its own
        let t = f.tail * 0.13 + f.seed as f64;
        acc[0] += t.sin() * 0.8;
        acc[1] += (t * 1.3).cos() * 0.5;
        acc
    }

    fn nearest_flea(&self, p: [f64; 2], within: f64) -> Option<(usize, f64)> {
        let mut best: Option<(usize, f64)> = None;
        for (j, q) in self.fleas.iter().enumerate() {
            if q.dead > 0.0 {
                continue;
            }
            let d = ((q.p[0] - p[0]).powi(2) + (q.p[1] - p[1]).powi(2)).sqrt();
            if d < within && best.is_none_or(|b| d < b.1) {
                best = Some((j, d));
            }
        }
        best
    }

    fn wolf_step(&mut self, dt: f64, w: &Weather) {
        let deep_enough = if self.wolf.state == Wolf::Asleep {
            w.level > WAKES_AT
        } else {
            w.level > SLEEPS_AT
        };
        self.deep = if deep_enough == (self.wolf.state != Wolf::Asleep) {
            0.0
        } else {
            self.deep + dt
        };
        let t = &mut self.wolf;
        t.jaw = (t.jaw - dt * 3.0).max(0.0);
        match t.state {
            Wolf::Asleep => {
                t.p = BURROW;
                if self.deep > 1.2 {
                    t.state = Wolf::Digging(0.0);
                    self.events.push(Life::Wakes);
                }
            }
            Wolf::Digging(u) => {
                let out = deep_enough;
                let u = if out { u + dt * 0.7 } else { u - dt * 0.7 };
                t.p = [BURROW[0] + 0.2 * u, BURROW[1] + 1.4 * u];
                t.tail += dt * 6.0;
                t.state = if u >= 1.0 {
                    t.v = [0.4, 0.0];
                    Wolf::Awake
                } else if u <= 0.0 {
                    Wolf::Asleep
                } else {
                    Wolf::Digging(u)
                };
            }
            Wolf::Awake => self.prowl(dt, w),
        }
    }

    /// The traíra awake: it lies near the floor, drifting, and now and then lunges at a fish close by; as
    /// the water falls it goes back into the mud.
    fn prowl(&mut self, dt: f64, w: &Weather) {
        let deep = self.deep;
        let t = &mut self.wolf;
        if w.level < SLEEPS_AT && deep > 0.6 {
            // back down: to the burrow and into the mud
            let d = [BURROW[0] - t.p[0], ground(BURROW[0]) + 0.3 - t.p[1]];
            let r = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if r < 0.3 {
                t.state = Wolf::Digging(0.99);
                self.events.push(Life::Burrows);
                return;
            }
            t.v = [d[0] / r.max(0.1) * 1.2, d[1] / r.max(0.1) * 1.2];
        } else if t.lunge > 0.0 {
            t.lunge -= dt;
        } else {
            // a fish within reach in front of it
            let near = self.fish.iter().enumerate().find(|(_, f)| {
                f.stranded == 0.0 && ((f.p[0] - t.p[0]).powi(2) + (f.p[1] - t.p[1]).powi(2)) < 1.4
            });
            if let Some((j, f)) = near {
                if self.rng.unit() < dt * 0.8 {
                    let d = [f.p[0] - t.p[0], f.p[1] - t.p[1]];
                    let r = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.1);
                    t.v = [d[0] / r * 5.0, d[1] / r * 5.0];
                    t.lunge = 0.5;
                    t.jaw = 1.0;
                    self.events.push(Life::Lunge(t.p[0]));
                    if self.rng.unit() < 0.35 {
                        self.fish.swap_remove(j);
                    }
                }
            }
            // otherwise a slow patrol near the floor
            let want_y = ground(t.p[0]) + 0.6;
            t.v[1] += (want_y - t.p[1]) * 0.8 * dt;
            if t.v[0].abs() < 0.2 {
                t.v[0] = 0.3 * t.v[0].signum().max(0.0) * 2.0 - 0.3;
            }
        }
        let drag = (-1.5 * dt).exp();
        t.v = [t.v[0] * drag, t.v[1] * drag];
        if t.v[0].abs() < 0.25 && t.lunge <= 0.0 {
            t.v[0] = 0.25 * if t.v[0] < 0.0 { -1.0 } else { 1.0 };
        }
        t.p[0] += t.v[0] * dt;
        t.p[1] += t.v[1] * dt;
        let (l, r) = crate::stage::shores(w.level.min(SILL - 0.01));
        if t.p[0] < l + 0.8 {
            t.v[0] = t.v[0].abs();
        }
        if t.p[0] > (r - 0.8).min(SILL_X - 0.6) {
            t.v[0] = -t.v[0].abs();
        }
        let top = w.water_at(t.p[0]) - 0.35;
        t.p[1] = t.p[1].clamp(ground(t.p[0]) + 0.3, top.max(ground(t.p[0]) + 0.3));
        let sp = (t.v[0] * t.v[0] + t.v[1] * t.v[1]).sqrt();
        t.tail += dt * (1.2 + sp * 2.0);
    }

    /// How many fleas swim, how many fish, whether the traíra is out (for the music).
    pub fn counts(&self) -> (usize, usize, bool) {
        (
            self.fleas.iter().filter(|f| f.dead == 0.0).count(),
            self.fish.iter().filter(|f| f.stranded == 0.0).count(),
            self.wolf.state == Wolf::Awake,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over a year the eggs hatch, the fleas lay new ones, fish come with the river and the traíra goes
    /// down into the mud and comes out again.
    #[test]
    fn a_year_of_life() {
        let mut w = Weather::new(3);
        let mut l = Lagoon::new(4, &w);
        let (mut hatched, mut laid, mut fish, mut down, mut up) = (0, 0, 0, 0, 0);
        let steps = (crate::sim::YEAR * 1.3 * 30.0) as usize;
        for k in 0..steps {
            w.run(1.0 / 30.0);
            l.run(1.0 / 30.0, &w, k % 9 == 0);
            for e in l.events.drain(..) {
                match e {
                    Life::Hatch(_) => hatched += 1,
                    Life::Laid(_) => laid += 1,
                    Life::FishIn => fish += 1,
                    Life::Burrows => down += 1,
                    Life::Wakes => up += 1,
                    _ => {}
                }
            }
        }
        assert!(
            hatched > 5 && laid > 5 && fish > 0 && down > 0 && up > 0,
            "hatched {hatched} laid {laid} fish {fish} down {down} up {up}"
        );
    }
}
