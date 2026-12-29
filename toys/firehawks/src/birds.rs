//! Everything alive at the fire front but the reader's kite: the other kites wheeling over it, some
//! taking up a burning stick and carrying it ahead to drop in unburnt grass (the firehawks' habit, as
//! the people who burn this country have long told), the grasshoppers the flames flush out of the grass,
//! and the smoke.

use crate::fire::{Cell, Fire, State, CARRY, CELL, FLUSH, HALF};
use crate::rng::Rng;

/// The most of each the toy keeps (so a long fire never grows the lists).
pub const MAX_HOPPERS: usize = 140;
pub const MAX_PUFFS: usize = 200;
pub const KITES: usize = 9;

#[derive(Clone, Copy, Debug)]
pub struct Hopper {
    pub x: f64,
    pub z: f64,
    /// height (m) and speeds (m/s)
    pub y: f64,
    pub vx: f64,
    pub vz: f64,
    pub vy: f64,
    /// seconds left on the ground before it hops again
    pub rest: f64,
    pub age: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub r: f64,
    pub age: f64,
    /// 0 pale (dry grass) .. 1 dark (green leaves)
    pub dark: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// wheeling over the front, looking
    Wheel,
    /// carrying a burning stick to `to` (x, z)
    Carry { to: [f64; 2] },
    /// carrying a burning stick back to drop it on the reader's line, just ahead of it
    Aim,
}

#[derive(Clone, Copy, Debug)]
pub struct Kite {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    /// heading across the ground (radians, 0 forward), and the circle it wheels on
    pub heading: f64,
    pub centre: [f64; 2],
    pub turn: f64,
    pub doing: Doing,
    /// seconds until it next thinks of a stick
    pub mind: f64,
    /// whether it is a whistling kite (paler, rounder tail) or a black kite
    pub whistler: bool,
    pub bank: f64,
}

/// What happened among them, for the sound.
#[derive(Clone, Copy, Debug)]
pub enum Heard {
    /// a stick dropped and the grass took
    Dropped { x: f64, z: f64 },
    /// a kite called
    Call { x: f64, z: f64, whistler: bool },
}

#[derive(Clone)]
pub struct Life {
    pub hoppers: Vec<Hopper>,
    pub puffs: Vec<Puff>,
    pub kites: Vec<Kite>,
    rng: Rng,
    pub heard: Vec<Heard>,
    /// where the aimed kites drop their sticks: on the reader's line, ahead of it
    lead: [f64; 2],
}

impl Life {
    pub fn new(seed: u64, kite_z: f64) -> Life {
        let mut rng = Rng::new(seed ^ 0xB12D);
        let kites = (0..KITES)
            .map(|i| {
                let centre = [rng.signed() * 18.0, kite_z + 25.0 + rng.unit() * 50.0];
                Kite {
                    x: centre[0],
                    z: centre[1],
                    y: 6.0 + rng.unit() * 14.0,
                    heading: rng.unit() * std::f64::consts::TAU,
                    centre,
                    turn: if i % 2 == 0 { 0.5 } else { -0.45 } * (0.7 + 0.6 * rng.unit()),
                    doing: Doing::Wheel,
                    mind: 2.0 + rng.unit() * 8.0,
                    whistler: i % 3 == 0,
                    bank: 0.0,
                }
            })
            .collect();
        Life {
            hoppers: Vec::with_capacity(MAX_HOPPERS),
            puffs: Vec::with_capacity(MAX_PUFFS),
            kites,
            rng,
            heard: Vec::new(),
            lead: [0.0, kite_z],
        }
    }

    /// One step of everything, the reader's kite at `me` (x, z), flying `speed` m/s.
    pub fn run(&mut self, fire: &mut Fire, dt: f64, me: [f64; 2], wind: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.flush(fire, dt, me);
        self.hop(fire, dt, me);
        self.smoke(fire, dt, me, wind);
        self.wheel(fire, dt, me);
        self.aimed(fire, dt);
    }

    /// Sends the wheeling kite nearest ahead of `lead` (a point on the reader's line, a little ahead of it)
    /// back with a burning stick to drop there. False if none is free.
    pub fn send(&mut self, lead: [f64; 2]) -> bool {
        self.lead = lead;
        let free = self
            .kites
            .iter()
            .enumerate()
            .filter(|(_, k)| k.doing == Doing::Wheel && k.z > lead[1] + 6.0)
            .min_by(|a, b| {
                let da = (a.1.x - lead[0]).hypot(a.1.z - lead[1]);
                let db = (b.1.x - lead[0]).hypot(b.1.z - lead[1]);
                da.total_cmp(&db)
            })
            .map(|(i, _)| i);
        if let Some(i) = free {
            self.kites[i].doing = Doing::Aim;
            return true;
        }
        false
    }

    /// The kites on their way back with a stick go back to wheeling (a new kite isn't the old one's line).
    pub fn recall(&mut self) {
        for k in self.kites.iter_mut().filter(|k| k.doing == Doing::Aim) {
            k.doing = Doing::Wheel;
        }
    }

    /// Whether a kite is on its way back with a stick for the reader's line.
    pub fn aiming(&self) -> bool {
        self.kites.iter().any(|k| k.doing == Doing::Aim)
    }

    /// Moves the aimed kites' mark on with the reader.
    pub fn follow_lead(&mut self, lead: [f64; 2]) {
        self.lead = lead;
    }

    /// The aimed kites: flying back toward the reader, and dropping their sticks on its line where the grass
    /// is thick enough to burn taller than a kite flies.
    fn aimed(&mut self, fire: &mut Fire, dt: f64) {
        let lead = self.lead;
        for k in self.kites.iter_mut().filter(|k| k.doing == Doing::Aim) {
            let d = [lead[0] - k.x, lead[1] - k.z];
            let want = d[0].atan2(d[1]) - k.heading;
            let turn = (want.sin()).atan2(want.cos());
            k.bank = (turn * 1.5).clamp(-0.6, 0.6);
            k.heading += turn.clamp(-1.0, 1.0) * dt * 3.0;
            k.y += (3.0 - k.y) * dt * 1.2;
            if d[0].hypot(d[1]) < 3.0 || k.z < lead[1] - 2.0 || !fire.on[CARRY] {
                if fire.on[CARRY] && fire.drop(lead[0], lead[1]) {
                    self.heard.push(Heard::Dropped {
                        x: lead[0],
                        z: lead[1],
                    });
                }
                k.doing = Doing::Wheel;
                k.mind = 4.0 + self.rng.unit() * 6.0;
            }
        }
    }

    /// The flames flush grasshoppers out of the grass just ahead of them, flying away from the heat.
    fn flush(&mut self, fire: &Fire, dt: f64, me: [f64; 2]) {
        if !fire.on[FLUSH] {
            return;
        }
        // every burning cell over the kite's way ahead may flush one
        let (r0, r1) = (
            ((me[1] + 3.0) / CELL).floor() as i64,
            ((me[1] + 70.0) / CELL).floor() as i64,
        );
        let c_mid = ((me[0] + HALF) / CELL).floor() as i64;
        for r in r0.max(fire.row0)..r1.min(fire.row0 + crate::fire::ROWS as i64) {
            for c in (c_mid - 16).max(0)..(c_mid + 16).min(crate::fire::COLS as i64) {
                if self.hoppers.len() >= MAX_HOPPERS {
                    return;
                }
                let cell = fire.cell(r, c as usize);
                let State::Burning { heat, .. } = cell.state else {
                    continue;
                };
                if self.rng.unit() > 0.35 * dt * heat as f64 {
                    continue;
                }
                let p = Fire::centre(r, c as usize);
                // out of the grass on the fire's lee (toward the kite, where the fire is going)
                let gz = p[1] - CELL * (0.8 + self.rng.unit() * 1.4);
                let gx = p[0] + self.rng.signed() * CELL;
                if !matches!(fire.cell_at(gx, gz), Some(Cell { state: State::Grass, fuel, .. }) if *fuel > 0.1)
                {
                    continue;
                }
                self.hoppers.push(Hopper {
                    x: gx,
                    z: gz,
                    y: 0.2,
                    vx: self.rng.signed() * 1.2,
                    vz: -(1.5 + self.rng.unit() * 2.5),
                    vy: 1.6 + self.rng.unit() * 1.8,
                    rest: 0.0,
                    age: 0.0,
                });
            }
        }
    }

    fn hop(&mut self, fire: &Fire, dt: f64, me: [f64; 2]) {
        let rng = &mut self.rng;
        for h in &mut self.hoppers {
            h.age += dt;
            if h.y > 0.0 || h.vy > 0.0 {
                h.x += h.vx * dt;
                h.z += h.vz * dt;
                h.y += h.vy * dt;
                h.vy -= 3.5 * dt; // their wings slow the fall
                if h.y <= 0.0 {
                    h.y = 0.0;
                    h.vy = 0.0;
                    h.rest = 0.3 + rng.unit() * 0.9;
                }
            } else {
                h.rest -= dt;
                if h.rest <= 0.0 {
                    h.vx = rng.signed() * 1.2;
                    h.vz = -(1.2 + rng.unit() * 2.2);
                    h.vy = 1.4 + rng.unit() * 1.6;
                }
            }
        }
        // the fire takes those it catches up with; the kite leaves the rest behind
        self.hoppers.retain(|h| {
            let burnt = matches!(
                fire.cell_at(h.x, h.z),
                Some(Cell {
                    state: State::Burning { .. },
                    ..
                })
            );
            !burnt && h.z > me[1] - 6.0 && h.age < 40.0 && h.x.abs() < HALF
        });
    }

    /// Takes any grasshopper within the kite's reach at `me` (x, z), and returns how many.
    pub fn catch(&mut self, me: [f64; 2], reach: f64) -> usize {
        let before = self.hoppers.len();
        self.hoppers.retain(|h| {
            let (dx, dz) = (h.x - me[0], h.z - me[1]);
            dx * dx + dz * dz > reach * reach || h.y > 3.0
        });
        before - self.hoppers.len()
    }

    fn smoke(&mut self, fire: &Fire, dt: f64, me: [f64; 2], wind: f64) {
        for _ in 0..70 {
            if self.puffs.len() >= MAX_PUFFS {
                break;
            }
            let x = me[0] + self.rng.signed() * 40.0;
            let z = me[1] + self.rng.unit() * 150.0;
            let Some(c) = fire.cell_at(x, z) else {
                continue;
            };
            let State::Burning { heat, .. } = c.state else {
                continue;
            };
            if self.rng.unit() > 1.4 * dt * heat as f64 * c.fuel as f64 * 4.0 {
                continue;
            }
            self.puffs.push(Puff {
                x,
                z,
                y: 1.0,
                r: 2.0 + c.fuel as f64 * 3.0,
                age: 0.0,
                dark: self.rng.unit() * 0.5,
            });
        }
        for p in &mut self.puffs {
            p.age += dt;
            // the smoke rises, leans downwind (at the kite) and spreads
            p.y += (2.2 - p.age * 0.08).max(0.6) * dt;
            p.z -= wind * dt;
            p.x += (p.age * 0.7 + p.z * 0.05).sin() * 0.4 * dt;
            p.r += 1.3 * dt;
        }
        self.puffs
            .retain(|p| p.age < 18.0 && p.z > me[1] - 22.0 && p.y < 60.0);
    }

    /// The other kites: wheeling over the front, and now and then one takes up a burning stick and carries
    /// it on to grass the fire hasn't reached.
    fn wheel(&mut self, fire: &mut Fire, dt: f64, me: [f64; 2]) {
        let carry = fire.on[CARRY];
        for i in 0..self.kites.len() {
            let mut k = self.kites[i];
            k.mind -= dt;
            let speed = 9.0;
            match k.doing {
                Doing::Wheel => {
                    // the wheel drifts on with the reader, staying over the fire ahead
                    let ahead = me[1] + 18.0 + (i as f64 * 7.0) % 50.0;
                    k.centre[1] += (ahead - k.centre[1]) * (1.0 - (-dt * 0.6).exp());
                    k.centre[0] +=
                        (me[0] + ((i as f64) * 2.3).sin() * 16.0 - k.centre[0]) * dt * 0.2;
                    let to = [k.centre[0] - k.x, k.centre[1] - k.z];
                    // turning on its circle, pulled back to the wheel's centre if it strays
                    let along = to[0].atan2(to[1]) + std::f64::consts::FRAC_PI_2 * k.turn.signum();
                    let want = along - k.heading;
                    let d = (want.sin()).atan2(want.cos());
                    k.bank = (d * 1.5).clamp(-0.6, 0.6);
                    k.heading += d.clamp(-1.0, 1.0) * dt * 1.4;
                    if k.mind <= 0.0 {
                        k.mind = 6.0 + self.rng.unit() * 10.0;
                        if carry && self.rng.unit() < 0.45 {
                            // grass ahead of the fire, nearer the reader, past whatever stops it
                            let to = [
                                me[0] + self.rng.signed() * 10.0,
                                me[1] + 26.0 + self.rng.unit() * 40.0,
                            ];
                            k.doing = Doing::Carry { to };
                        }
                        if self.rng.unit() < 0.5 {
                            self.heard.push(Heard::Call {
                                x: k.x,
                                z: k.z,
                                whistler: k.whistler,
                            });
                        }
                    }
                }
                // steered in `aimed`
                Doing::Aim => {}
                Doing::Carry { to } => {
                    let d = [to[0] - k.x, to[1] - k.z];
                    let want = d[0].atan2(d[1]) - k.heading;
                    let turn = (want.sin()).atan2(want.cos());
                    k.bank = (turn * 1.5).clamp(-0.6, 0.6);
                    k.heading += turn.clamp(-1.0, 1.0) * dt * 2.2;
                    k.y += (4.0 - k.y) * dt * 0.8;
                    if d[0].hypot(d[1]) < 2.0 || !carry {
                        if carry {
                            if let Some((r, c)) = fire.at(to[0], to[1]) {
                                if fire.light(r, c) {
                                    self.heard.push(Heard::Dropped { x: to[0], z: to[1] });
                                }
                            }
                        }
                        k.doing = Doing::Wheel;
                        k.mind = 4.0 + self.rng.unit() * 6.0;
                    }
                }
            }
            k.x += k.heading.sin() * speed * dt;
            k.z += k.heading.cos() * speed * dt;
            if k.doing == Doing::Wheel {
                k.y += ((8.0 + (i as f64 * 3.1) % 12.0) - k.y) * dt * 0.3;
            }
            // one left far behind comes back over the fire ahead
            if k.z < me[1] - 10.0 || (k.x - me[0]).abs() > 60.0 || !k.x.is_finite() {
                k.z = me[1] + 60.0 + self.rng.unit() * 40.0;
                k.x = me[0] + self.rng.signed() * 25.0;
                k.centre = [k.x, k.z];
                k.doing = Doing::Wheel;
            }
            self.kites[i] = k;
        }
    }

    pub fn take_heard(&mut self) -> Vec<Heard> {
        std::mem::take(&mut self.heard)
    }
}
