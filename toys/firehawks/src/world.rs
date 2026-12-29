//! The toy's world without its picture: the grass fire, the life at its front, and the reader's kite on
//! the shared loop (`against::Run`). Headless, so a test can fly it.

use crate::birds::{Heard, Life};
use crate::fire::{Fire, Happened, CARRY, KITE_UP, WIND};
use against::{Event, Feel, Pilot, Run};

/// The kite's wingspan (m) as the flames see it (a black kite's is about 1.3–1.5 m), and its reach for a
/// grasshopper.
pub const SPAN: f64 = 1.25;
pub const REACH: f64 = 1.35;
/// Seconds a new kite has to come in clear of the flames (and to be steered clear of them).
const GRACE: f64 = 2.0;

pub fn feel(half_width: f64) -> Feel {
    Feel {
        half_width,
        cross: 0.55,
        start: 9.0,
        top: 19.0,
        ramp: 150.0,
        chain: 2.5,
        settle: 0.45,
        idle: 6.0,
    }
}

/// Something brief to show where it happened: a grasshopper taken (how near the flames, 0 at them .. 1,
/// and the chain it made), or a dropped stick's grass catching.
#[derive(Clone, Copy, Debug)]
pub enum Mark {
    Take {
        x: f64,
        z: f64,
        how: f64,
        chain: u32,
        age: f64,
    },
    Flare {
        x: f64,
        z: f64,
        age: f64,
    },
}

impl Mark {
    fn age(&mut self, dt: f64) -> f64 {
        let (Mark::Take { age, .. } | Mark::Flare { age, .. }) = self;
        *age += dt;
        *age
    }
}

#[derive(Clone)]
pub struct World {
    pub fire: Fire,
    pub life: Life,
    pub run: Run,
    /// the kite's place forward (m)
    pub z: f64,
    /// the wind's speed at the kite (m/s), blowing from the fire toward it
    pub wind: f64,
    /// seconds since the kite came in
    pub fresh: f64,
    /// where it was hit (x, z), while it falls
    pub fell: Option<[f64; 2]>,
    pub caught: Vec<Happened>,
    pub heard: Vec<Heard>,
    pub events: Vec<Event>,
    /// grasshoppers taken this run (for the sound and the tally)
    pub took: u32,
    /// seconds until a kite is next sent back with a stick for the reader's line
    pub aim: f64,
    /// the line the kite now on its way back is aiming for
    pub aim_x: f64,
    /// how long the reader's kite has kept to one line (s), and that line: the kites drop sticks only on
    /// a line held
    pub held: f64,
    held_x: f64,
    /// whether the kite has been clear of tall flames since it came in (a new kite can't burn in the
    /// fire it arrived in)
    pub clear: bool,
    /// takes and flares, for the picture, while they show
    pub marks: Vec<Mark>,
}

impl World {
    pub fn new(seed: u64, half_width: f64) -> World {
        let z = 30.0;
        let mut w = World {
            fire: Fire::new(seed, z),
            life: Life::new(seed, z),
            run: Run::new(feel(half_width)),
            z,
            wind: 5.0,
            fresh: 10.0,
            fell: None,
            caught: Vec::new(),
            heard: Vec::new(),
            events: Vec::new(),
            took: 0,
            aim: 1.0,
            aim_x: 0.0,
            held: 0.0,
            held_x: 0.0,
            clear: true,
            marks: Vec::new(),
        };
        // the fire has been going a while when it opens
        let mut scratch = Vec::new();
        for _ in 0..140 {
            w.fire.run(0.1, &mut scratch);
            w.life.run(&mut w.fire, 0.1, [0.0, z], w.wind);
        }
        w.life.take_heard();
        w
    }

    pub fn set_half_width(&mut self, hw: f64) {
        self.run.feel.half_width = hw;
        self.run.x = self.run.x.clamp(-hw, hw);
        self.run.target = self.run.target.clamp(-hw, hw);
    }

    /// One step of `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.wind = if self.fire.on[WIND] { 5.0 } else { 0.6 };
        if self.run.going() && self.run.pilot == Pilot::Own {
            let x = self.pilot();
            self.run.steer_own(x);
        }
        let gone = self.run.step(dt);
        self.z += gone;
        for e in self.run.take_events() {
            if let Event::Start { .. } = e {
                // a new kite comes in, clear of the flames
                self.fresh = 0.0;
                self.fell = None;
                self.took = 0;
                // and no kite already on its way back with a stick for the last kite's line
                self.life.recall();
                self.aim = 3.0;
                self.held = 0.0;
                self.clear = false;
                let x = self.pilot();
                self.run.x = x;
                self.run.target = x;
            }
            self.events.push(e);
        }
        self.fresh += dt;
        self.fire.far = self.run.dist;
        self.fire.follow(self.z);
        self.fire.run(dt, &mut self.caught);
        let me = [self.run.x, self.z];
        self.send(dt);
        self.life.run(&mut self.fire, dt, me, self.wind);
        self.marks.retain_mut(|m| m.age(dt) < 1.0);
        for h in self.life.take_heard() {
            if let (Heard::Dropped { x, z }, true) = (h, self.marks.len() < 32) {
                self.marks.push(Mark::Flare { x, z, age: 0.0 });
            }
            self.heard.push(h);
        }
        if self.run.going() {
            let n = self.life.catch(me, REACH);
            if n > 0 {
                let (_, nearest) = self.fire.under(me[0], me[1], SPAN);
                // a catch right at the flames counts as nearer
                let how = (nearest / 4.0).min(1.0);
                for _ in 0..n {
                    self.run.near(how);
                    self.took += 1;
                }
                if self.marks.len() < 32 {
                    self.marks.push(Mark::Take {
                        x: me[0],
                        z: me[1],
                        how,
                        chain: self.run.chain,
                        age: 0.0,
                    });
                }
            }
            let (tallest, _) = self.fire.under(me[0], me[1], SPAN);
            self.clear |= tallest <= KITE_UP;
            if tallest > KITE_UP && self.fresh > GRACE && self.clear {
                self.run.hit();
                self.fell = Some(me);
            }
        }
        self.events.extend(self.run.take_events());
    }

    /// The kites' answer to a reader that holds its line: every few seconds (more often as the pace rises), while it has kept to one line, one
    /// is sent back with a burning stick to drop on the kite's line a couple of seconds ahead, as oncoming
    /// traffic comes down your lane. It drops where the kite was when it was sent.
    fn send(&mut self, dt: f64) {
        // the line it is sent for is where the kite was when it was sent: move, and it misses
        if !self.life.aiming() {
            self.aim_x = self.run.x;
        }
        let lead = [self.aim_x, self.z + self.run.speed * 2.4 + 3.0];
        self.life.follow_lead(lead);
        if !self.run.going() || !self.fire.on[CARRY] {
            return;
        }
        // a kite that keeps moving across is no lane to aim at
        if (self.run.x - self.held_x).abs() > 1.5 {
            self.held_x = self.run.x;
            self.held = 0.0;
        }
        self.held += dt;
        self.aim -= dt;
        if self.aim <= 0.0 && self.held < 1.2 {
            self.aim = 0.3;
        } else if self.aim <= 0.0 {
            let sent = self.life.send(lead);
            self.aim = if sent {
                (5.0 - (self.run.speed - 9.0) * 0.2).max(2.4)
            } else {
                0.5
            };
        }
    }

    /// The toy's own kite's line: where across, a second or so ahead, is clearest of tall flames, with a
    /// liking for grasshoppers and for staying near where it is.
    pub fn pilot(&self) -> f64 {
        let hw = self.run.feel.half_width;
        let speed = self.run.speed.max(1.0);
        let cap = 2.0 * hw / self.run.feel.cross;
        let mut best = (f64::INFINITY, self.run.x);
        // a kite coming back with a stick will drop it on the line it is on now: leave that line
        let aimed = self.life.aiming();
        let n = 25;
        for i in 0..=n {
            let x = -hw + 2.0 * hw * i as f64 / n as f64;
            let mut cost = (x - self.run.target).abs() * 0.06;
            if aimed && (x - self.aim_x).abs() < 3.0 {
                cost += 5.0;
            }
            for k in 1..=12 {
                let tau = k as f64 * 0.12;
                // where it would be then, turning toward x as fast as it can
                let reach = cap * tau * 0.7;
                let xx = self.run.x + (x - self.run.x).clamp(-reach, reach);
                let (tall, near) = self.fire.under(xx, self.z + speed * tau, SPAN * 1.3);
                if tall > KITE_UP {
                    cost += 12.0 / (1.0 + tau);
                } else if near < 1.0 {
                    cost += (1.0 - near) * 0.6 / (1.0 + tau);
                }
            }
            for h in &self.life.hoppers {
                let dz = h.z - self.z;
                if (0.0..18.0).contains(&dz) && (h.x - x).abs() < 2.0 {
                    cost -= 0.25;
                }
            }
            if cost < best.0 {
                best = (cost, x);
            }
        }
        best.1
    }

    pub fn save(&self) -> String {
        self.run.save()
    }
}

#[cfg(test)]
mod tests;
