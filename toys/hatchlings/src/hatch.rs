//! The hatchlings: green turtles about five centimetres long that dig up out of their nest together at night
//! and crawl straight down the beach to the sea, flippers going, resting now and then; the next wave takes
//! them. Each steers by comparing the brightness its two eyes see (`steer`): it turns toward the brighter
//! side, so it heads for the brightest part of the horizon, which on a dark beach is low over the open sea
//! (`Beach::horizon`). A lamp nearer and brighter than the sky turns them; very near, they circle it, as
//! they do round a porch light.
//!
//! Time here runs about three times faster than on the beach (they crawl at some five metres a minute;
//! here at fifteen), so a nest's run to the sea takes the half minute a toy can hold.

use crate::beach::{bearing, Beach, Rng, Surf, BINS, SHORE};
use std::f32::consts::{PI, TAU};

/// Crawling speed (m/s, three times the real) and flipper strokes a second.
pub const CRAWL: f32 = 0.3;
pub const STROKES: f32 = 2.6;
/// How hard they turn toward the brighter side (radians a second at full contrast).
const TURN: f32 = 3.2;
/// The most hatchlings on the beach at once.
pub const MOST: usize = 240;
/// Eggs that hatch in a nest (about a hundred at Tortuguero).
const CLUTCH: u32 = 95;
/// Points kept of each one's track.
pub const TRACK: usize = 28;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// climbing up out of the sand, `t` seconds in
    Emerging(f32),
    Crawling,
    /// in the wash, `t` seconds in
    Sea(f32),
    Gone,
}

#[derive(Clone, Debug)]
pub struct Hatchling {
    pub p: [f32; 2],
    pub heading: f32,
    pub state: State,
    /// the flippers' stroke (radians)
    pub gait: f32,
    /// a rest's seconds left
    pub rest: f32,
    /// a little bigger or smaller than the rest
    pub size: f32,
    pub track: [[f32; 2]; TRACK],
    pub tracked: usize,
    /// the turn it last sensed, and when it senses again
    turn: f32,
    sense_in: f32,
    track_in: f32,
    /// which nest it came from
    pub nest: usize,
    /// its own lean off the brightest way (radians): no two keep quite the same course, so they meet the
    /// surf along a stretch of the beach, not at one spot
    lean: f32,
}

/// A nest under the sand: where, how many are still in it, when it began to boil.
#[derive(Clone, Debug)]
pub struct Nest {
    pub at: [f32; 2],
    pub left: u32,
    pub age: f32,
    /// how quickly they come up now (a second)
    pub rate: f32,
    owed: f32,
    pub id: usize,
}

/// Something that happened this step, for the sound and the brush.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a hatchling reached the water here
    Sea([f32; 2]),
    /// a nest began to boil
    Boil([f32; 2]),
}

pub struct Hatchery {
    pub all: Vec<Hatchling>,
    pub nests: Vec<Nest>,
    pub events: Vec<Event>,
    rng: Rng,
    nests_made: usize,
    horizon: [f32; BINS],
    pending: Vec<usize>,
}

fn wrap(a: f32) -> f32 {
    let mut a = a % (2.0 * PI);
    if a > PI {
        a -= 2.0 * PI;
    }
    if a < -PI {
        a += 2.0 * PI;
    }
    a
}

impl Hatchery {
    pub fn new(seed: u32) -> Hatchery {
        Hatchery {
            all: Vec::with_capacity(MOST),
            nests: Vec::with_capacity(4),
            events: Vec::with_capacity(64),
            rng: Rng(seed),
            nests_made: 0,
            horizon: [0.0; BINS],
            pending: Vec::with_capacity(64),
        }
    }

    /// A nest at `at` begins to boil.
    pub fn nest(&mut self, at: [f32; 2]) {
        if self.nests.len() >= 3 {
            self.nests.remove(0);
        }
        self.nests_made += 1;
        self.nests.push(Nest {
            at,
            left: CLUTCH - (self.rng.f() * 20.0) as u32,
            age: 0.0,
            rate: 0.0,
            owed: 0.0,
            id: self.nests_made,
        });
        self.events.push(Event::Boil(at));
    }

    /// Those on the sand now (emerging or crawling).
    pub fn on_sand(&self) -> usize {
        self.all
            .iter()
            .filter(|h| matches!(h.state, State::Emerging(_) | State::Crawling))
            .count()
    }

    /// Whether every nest has emptied and few are left on the sand: time for another.
    pub fn quiet(&self) -> bool {
        self.nests.iter().all(|n| n.left == 0) && self.on_sand() < 12
    }

    fn hatch(&mut self, n: usize) {
        let nest = &self.nests[n];
        let (at, id) = (nest.at, nest.id);
        let a = self.rng.f() * 2.0 * PI;
        let r = 0.1 * self.rng.f().sqrt();
        let p = [at[0] + a.cos() * r, at[1] + a.sin() * r * 0.8];
        let h = Hatchling {
            p,
            // they climb out whichever way they face, and turn once they can see
            heading: self.rng.s() * PI,
            state: State::Emerging(0.0),
            gait: self.rng.f() * TAU,
            rest: 0.0,
            size: 0.9 + 0.2 * self.rng.f(),
            track: [p; TRACK],
            tracked: 0,
            turn: 0.0,
            sense_in: self.rng.f() * 0.05,
            track_in: 0.0,
            nest: id,
            lean: self.rng.s() * 0.35,
        };
        if let Some(slot) = self.all.iter_mut().find(|h| h.state == State::Gone) {
            *slot = h;
        } else if self.all.len() < MOST {
            self.all.push(h);
        }
    }

    fn boil(&mut self, dt: f32) {
        for n in 0..self.nests.len() {
            let nest = &mut self.nests[n];
            nest.age += dt;
            // a rush as the roof of the nest gives way, then the stragglers
            nest.rate = if nest.age < 0.4 {
                0.0
            } else if nest.age < 18.0 {
                4.0
            } else {
                1.2
            };
            nest.owed += nest.rate * dt;
            while nest.owed >= 1.0 && nest.left > 0 {
                nest.owed -= 1.0;
                nest.left -= 1;
                self.pending.push(n);
            }
            let nest = &mut self.nests[n];
            if nest.left == 0 {
                nest.owed = 0.0;
            }
        }
        while let Some(n) = self.pending.pop() {
            self.hatch(n);
        }
    }
}

/// Which way to turn: the brightness the right eye sees less the left's, over their sum.
pub fn steer(horizon: &[f32; BINS], heading: f32) -> f32 {
    let (mut l, mut r) = (0.0f32, 0.0f32);
    for (i, b) in horizon.iter().enumerate() {
        let da = wrap(bearing(i) - heading);
        // each eye sees nearly a half turn on its side, best a little ahead of straight out from it, dimly
        // behind (so a light behind them, if not dead astern, turns them round)
        let w = (1.0 - ((da.abs() - 1.2) / 2.0).powi(2)).max(0.0);
        if da > 0.0 {
            r += b * w;
        } else {
            l += b * w;
        }
    }
    (r - l) / (r + l + 1e-3)
}

impl Hatchery {
    /// One step: the nests boil, each hatchling senses, turns, crawls or rests, and reaches the water.
    pub fn step(&mut self, beach: &Beach, surf: &Surf, t: f64, dt: f32) {
        self.boil(dt);
        let mut horizon = self.horizon;
        for i in 0..self.all.len() {
            let noise = self.rng.s();
            let chance = self.rng.f();
            let h = &mut self.all[i];
            match h.state {
                State::Gone => {}
                State::Emerging(k) => {
                    let k = k + dt;
                    h.gait += dt * STROKES * 2.0 * PI * 1.3;
                    h.state = if k > 1.4 {
                        State::Crawling
                    } else {
                        State::Emerging(k)
                    };
                }
                State::Crawling => {
                    h.sense_in -= dt;
                    if h.sense_in <= 0.0 {
                        h.sense_in = 0.05;
                        if beach.on[1] {
                            beach.horizon(h.p, &mut horizon);
                            h.turn = steer(&horizon, h.heading - h.lean) * TURN;
                        } else {
                            // blind to the horizon: they wander, as hatchlings with their eyes covered do
                            h.turn = h.turn * 0.6 + noise * 3.0;
                        }
                    }
                    crawl(h, dt, noise, chance);
                    if h.p[1] >= surf.edge(h.p[0], t) {
                        h.state = State::Sea(0.0);
                        self.events.push(Event::Sea(h.p));
                    }
                }
                State::Sea(k) => {
                    let k = k + dt;
                    // out with the backwash, swimming hard
                    h.p[1] += dt * 0.5;
                    h.gait += dt * STROKES * 2.0 * PI * 1.6;
                    h.state = if k > 2.2 || h.p[1] > SHORE + 2.5 {
                        State::Gone
                    } else {
                        State::Sea(k)
                    };
                }
            }
        }
        self.horizon = horizon;
    }
}

fn crawl(h: &mut Hatchling, dt: f32, noise: f32, chance: f32) {
    h.heading = wrap(h.heading + (h.turn + noise * 0.9) * dt);
    if h.rest > 0.0 {
        h.rest -= dt;
        return;
    }
    // now and then a rest, a breath, before the next run
    if chance < 0.12 * dt {
        h.rest = 0.3 + 0.9 * chance / (0.12 * dt);
    }
    h.gait += dt * STROKES * 2.0 * PI;
    // each stroke a surge
    let surge = 0.35 + 0.65 * h.gait.sin().max(0.0) * 1.5;
    let v = CRAWL * surge * h.size;
    h.p[0] += h.heading.sin() * v * dt;
    h.p[1] += h.heading.cos() * v * dt;
    h.track_in -= dt;
    if h.track_in <= 0.0 {
        h.track_in = 0.18;
        h.track[h.tracked % TRACK] = h.p;
        h.tracked += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_reach_the_sea_on_a_dark_beach() {
        let beach = Beach::new();
        let surf = Surf::new(7);
        let mut hy = Hatchery::new(3);
        hy.nest([0.0, 2.0]);
        let mut t = 0.0;
        // the stragglers come up for a minute after the rush
        for _ in 0..(60 * 80) {
            hy.step(&beach, &surf, t, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        let sea = hy
            .all
            .iter()
            .filter(|h| matches!(h.state, State::Sea(_) | State::Gone))
            .count();
        assert!(sea * 10 >= hy.all.len() * 8, "{sea} of {}", hy.all.len());
    }

    #[test]
    fn a_torch_on_the_sand_turns_them() {
        let mut beach = Beach::new();
        beach.lamps.push(crate::beach::Lamp {
            at: [0.0, 0.6],
            bright: crate::beach::TORCH_BRIGHT,
        });
        let mut horizon = [0.0; BINS];
        beach.horizon([0.0, 2.0], &mut horizon);
        // facing a little right of the sea, the torch behind it on its right pulls it round that way
        let s = steer(&horizon, 0.4);
        assert!(s > 0.05, "{s}");
        let s = steer(&horizon, PI - 0.3);
        assert!(s > 0.0, "{s}");
    }

    #[test]
    fn the_village_lit_behind_them_turns_them_round() {
        let mut beach = Beach::new();
        for k in -1..=1 {
            beach.lamps.push(crate::beach::Lamp {
                at: [crate::beach::house_x(k), crate::beach::WINDOW_Y],
                bright: crate::beach::WINDOW_BRIGHT,
            });
        }
        let mut horizon = [0.0; BINS];
        beach.horizon([0.4, 2.5], &mut horizon);
        // facing the sea, a little off straight out: the windows behind pull it round
        let s = steer(&horizon, 0.3);
        assert!(s.abs() > 0.2, "{s}");
    }
}
