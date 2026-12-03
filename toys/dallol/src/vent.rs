//! The springs: each a pipe up through the salt to one cell, pouring brine out at the top of its own
//! chimney as far as its head will lift it (a few metres here, as the tallest chimneys stand), with its
//! gas. The salt falling out round the mouth builds the chimney, egg-shaped, as fast as the spring runs.
//! A finger held on one heats it: more brine, more gas, then it boils, and held at the boil it throws its
//! brine up in a plume.

use crate::brine::{at, Drop, Event, Field, BUBBLES, DEPOSIT, STEP};
use crate::view::{self, GD, GW};

/// How far a spring can lift its brine above where its pipe came out (height units).
pub const HEAD: f32 = 9.0;
/// The most springs at once; the oldest goes dry to make room.
pub const MOST: usize = 6;
/// The field keeps at least this many running on its own.
const FEWEST: usize = 2;
/// The chimney's growth at the mouth (units a second, at full flow), and round it.
const GROW: f32 = 0.3;
/// The chimney's reach round the mouth (cells): it falls off to nothing there, an egg's shoulders.
const REACH: f32 = 3.6;

#[derive(Clone, Debug)]
pub struct Vent {
    pub gx: usize,
    pub j: usize,
    /// The salt's height where its pipe came out.
    pub base: f32,
    pub alive: bool,
    pub held: bool,
    /// 0 cold .. 1 at the boil.
    pub heat: f32,
    /// Seconds at the boil, toward a geyser.
    pub boil: f32,
    /// Seconds it has run, and how long it will.
    pub age: f32,
    pub life: f32,
    /// Seconds of the strong first flow of a spring just opened.
    pub surge: f32,
    gas: f32,
    /// The chimney's height last heard (for the sound of it growing).
    heard: f32,
    /// Seconds of a geyser's plume still to come.
    pub spout: f32,
}

impl Vent {
    pub fn new(gx: usize, j: usize, base: f32, life: f32) -> Vent {
        Vent {
            gx,
            j,
            base,
            alive: true,
            held: false,
            heat: 0.0,
            boil: 0.0,
            age: 0.0,
            life,
            surge: 6.0,
            gas: 0.0,
            heard: base,
            spout: 0.0,
        }
    }

    /// The screen's column of its mouth.
    pub fn x(&self) -> f32 {
        view::screen(self.gx as f32 + 0.5, self.j as f32 + 0.5, 0.0)[0]
    }
}

/// Its mouth on the screen.
pub fn mouth(f: &Field, v: &Vent) -> [f32; 2] {
    let top = f.top(v.gx, v.j);
    view::screen(v.gx as f32 + 0.5, v.j as f32 + 0.5, top)
}

/// Opens a spring at a cell (the oldest goes dry if there are too many). Gives its index.
pub fn open(f: &mut Field, gx: usize, j: usize) -> usize {
    let (gx, j) = (gx.clamp(2, GW - 3), j.clamp(2, GD - 3));
    if let Some(i) = near(f, gx as f32, j as f32, 2.5) {
        return i;
    }
    while f.vents.iter().filter(|v| v.alive).count() >= MOST {
        let Some(old) = f
            .vents
            .iter_mut()
            .filter(|v| v.alive && !v.held)
            .max_by(|a, b| a.age.total_cmp(&b.age))
        else {
            break;
        };
        old.alive = false;
        let x = old.x();
        f.events.push(Event::Dry { x });
    }
    f.vents.retain(|v| v.alive);
    let base = f.height[at(gx, j)];
    let life = 50.0 + 50.0 * f.rand();
    let v = Vent::new(gx, j, base, life);
    f.events.push(Event::Open { x: v.x() });
    f.vents.push(v);
    f.vents.len() - 1
}

/// The nearest running spring to a cell within `reach` cells.
pub fn near(f: &Field, gx: f32, j: f32, reach: f32) -> Option<usize> {
    let d = |v: &Vent| (v.gx as f32 - gx).hypot(v.j as f32 - j);
    f.vents
        .iter()
        .enumerate()
        .filter(|(_, v)| v.alive && d(v) <= reach)
        .min_by(|a, b| d(a.1).total_cmp(&d(b.1)))
        .map(|(i, _)| i)
}

/// A gulp: a big bubble bursting out of the mouth, and a splash of new brine.
pub fn gulp(f: &mut Field, i: usize) {
    let Some(v) = f.vents.get(i) else {
        return;
    };
    let (gx, j) = (v.gx, v.j);
    let m = mouth(f, v);
    f.events.push(Event::Pop {
        x: m[0],
        y: m[1],
        size: 1.0,
    });
    f.pour(gx, j, 0.6);
    let (top, t) = (f.top(gx, j), f.t);
    for k in 0..14 {
        let a = k as f32 / 14.0 * std::f32::consts::TAU;
        let s = 2.0 + 2.0 * f.rand();
        let up = 9.0 + 5.0 * f.rand();
        f.throw(Drop {
            gx: gx as f32 + 0.5,
            j: j as f32 + 0.5,
            h: top + 0.3,
            vx: a.cos() * s,
            vj: a.sin() * s,
            vh: up,
            born: t,
        });
    }
}

/// Every spring's step: heat, brine and gas out of the mouth, the chimney growing, going dry, and the
/// field opening its own.
pub fn run(f: &mut Field) {
    for i in 0..f.vents.len() {
        if f.vents[i].alive {
            spring(f, i);
        }
    }
    f.vents.retain(|v| v.alive);
    f.next_open -= STEP;
    if f.vents.len() < FEWEST && f.next_open <= 0.0 {
        let (gx, j) = somewhere(f);
        open(f, gx, j);
        f.next_open = 4.0 + 6.0 * f.rand();
    }
}

/// A cell on the dome for a spring to open by itself, away from the guide's feet.
fn somewhere(f: &mut Field) -> (usize, usize) {
    let mut best = (GW / 2, GD / 3);
    for _ in 0..12 {
        let gx = (GW as f32 * (0.25 + 0.5 * f.rand())) as usize;
        let j = (GD as f32 * (0.15 + 0.45 * f.rand())) as usize;
        let (kx, kj) = f.keep_clear;
        if (gx as f32 - kx).hypot(j as f32 - kj) < 8.0 {
            continue;
        }
        best = (gx, j);
        if f.height[at(gx, j)] > 2.0 {
            break;
        }
    }
    best
}

fn spring(f: &mut Field, i: usize) {
    let v = &mut f.vents[i];
    v.age += STEP;
    v.surge = (v.surge - STEP).max(0.0);
    v.heat = if v.held {
        (v.heat + STEP / 2.0).min(1.0)
    } else {
        (v.heat - STEP / 4.0).max(0.0)
    };
    v.boil = if v.heat > 0.97 { v.boil + STEP } else { 0.0 };
    v.gas += (1.0 + 8.0 * v.heat + v.surge) * STEP;
    let (gx, j) = (v.gx, v.j);
    let lift = f.height[at(gx, j)] - v.base;
    let dry = !v.held && (v.age > v.life || lift > HEAD);
    let geyser = v.boil > 1.4;
    if geyser {
        v.boil = 0.0;
        v.spout = 1.8;
    }
    let flow = 0.5 + 0.35 * v.surge + 2.0 * v.heat;
    let x = v.x();
    if dry {
        v.alive = false;
        f.events.push(Event::Dry { x });
        return;
    }
    f.pour(gx, j, flow * STEP);
    if f.on[DEPOSIT] {
        chimney(f, gx, j, flow);
    }
    bubbles(f, i);
    if geyser {
        f.events.push(Event::Geyser { x });
    }
    if f.vents[i].spout > 0.0 {
        f.vents[i].spout -= STEP;
        plume(f, i);
    }
    let h = f.height[at(gx, j)];
    if h > f.vents[i].heard + 0.25 {
        f.vents[i].heard = h;
        f.events.push(Event::Grow { x });
    }
}

/// The salt falling out round the mouth: the chimney, highest at the mouth.
fn chimney(f: &mut Field, gx: usize, j: usize, flow: f32) {
    let g = GROW * flow.min(1.5) * STEP;
    for dj in -3i32..=3 {
        for dx in -3i32..=3 {
            let (nx, nj) = (gx as i32 + dx, j as i32 + dj);
            let k = (1.0 - (dx as f32).hypot(dj as f32) / REACH)
                .max(0.0)
                .powf(0.7);
            if k > 0.0 && nx >= 0 && nj >= 0 && (nx as usize) < GW && (nj as usize) < GD {
                let jitter = if dx == 0 && dj == 0 {
                    1.0
                } else {
                    0.7 + 0.6 * f.rand()
                };
                f.build(nx as usize, nj as usize, g * k * jitter);
            }
        }
    }
}

fn bubbles(f: &mut Field, i: usize) {
    if !f.on[BUBBLES] {
        f.vents[i].gas = 0.0;
        return;
    }
    while f.vents[i].gas >= 1.0 {
        f.vents[i].gas -= 1.0;
        let m = mouth(f, &f.vents[i]);
        let size = 0.2 + 0.5 * f.rand();
        let dx = (f.rand() - 0.5) * 3.0;
        f.events.push(Event::Pop {
            x: m[0] + dx,
            y: m[1] - 1.0,
            size,
        });
    }
}

/// The geyser: a plume of brine and steam straight up out of the mouth, falling round it.
fn plume(f: &mut Field, i: usize) {
    let (gx, j) = (f.vents[i].gx, f.vents[i].j);
    let push = 0.6 + 0.4 * (f.vents[i].spout / 1.8).clamp(0.0, 1.0);
    let (top, t) = (f.top(gx, j), f.t);
    for _ in 0..8 {
        let a = f.rand() * std::f32::consts::TAU;
        let s = 4.0 * f.rand().sqrt();
        let up = (24.0 + 14.0 * f.rand()) * push;
        f.throw(Drop {
            gx: gx as f32 + 0.5,
            j: j as f32 + 0.5,
            h: top + 0.5,
            vx: a.cos() * s,
            vj: a.sin() * s,
            vh: up,
            born: t,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_spring_boils_and_throws_its_brine_up() {
        let mut f = crate::land::field(7);
        let (gx, j) = (f.vents[0].gx, f.vents[0].j);
        let mut geysers = 0;
        for _ in 0..(30 * 6) {
            if let Some(v) = f.vents.iter_mut().find(|v| v.gx == gx && v.j == j) {
                v.held = true;
            }
            f.step();
            geysers += f
                .events
                .iter()
                .filter(|e| matches!(e, Event::Geyser { .. }))
                .count();
            f.events.clear();
        }
        assert!(geysers >= 1, "no geyser: {:?}", f.vents);
        assert!(!f.drops.is_empty());
    }

    #[test]
    fn a_spring_builds_its_chimney() {
        let mut f = crate::land::field(7);
        let (gx, j) = (f.vents[0].gx, f.vents[0].j);
        let before = f.height[at(gx, j)];
        for _ in 0..(30 * 5) {
            f.step();
        }
        assert!(f.height[at(gx, j)] > before + 0.5);
    }
}
