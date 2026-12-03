//! The springs: each a pipe up through the salt at one column, pushing brine up it as far as its head
//! will lift it (about four metres here, the tallest pillars measured), with its gas. A finger held on
//! one heats it: more brine, more gas, then it boils, and held at the boil it throws its brine up.

use crate::brine::{at, Drop, Event, Field, AIR, BRINE, BUBBLES, GAS, H, SALT, STEP, W};

/// How high a spring can lift its brine above where its pipe comes out (pixels; one is ~10 cm).
pub const HEAD: usize = 30;
/// The most springs at once; the oldest goes dry to make room.
pub const MOST: usize = 6;
/// The field keeps at least this many running on its own.
const FEWEST: usize = 2;

#[derive(Clone, Debug)]
pub struct Vent {
    pub x: usize,
    /// Where its pipe comes out (the surface when it opened).
    pub base: usize,
    pub alive: bool,
    pub held: bool,
    /// 0 cold .. 1 at the boil.
    pub heat: f32,
    /// Seconds at the boil, toward a geyser.
    pub boil: f32,
    /// Seconds it has run, and how long it will.
    pub age: f32,
    pub life: f32,
    /// Seconds its head has failed to lift any more brine.
    pub stuck: f32,
    emit: f32,
    gas: f32,
    /// The top of its cone (the highest salt beside the pipe), for the sound of it growing.
    pub top: usize,
    /// Where its brine stands in the pipe now.
    pub level: usize,
    /// Seconds of a geyser's jet still to come.
    pub spout: f32,
}

impl Vent {
    pub fn new(x: usize, base: usize, life: f32) -> Vent {
        Vent {
            x,
            base,
            alive: true,
            held: false,
            heat: 0.0,
            boil: 0.0,
            age: 0.0,
            life,
            stuck: 0.0,
            emit: 0.0,
            gas: 0.0,
            top: base,
            level: base,
            spout: 0.0,
        }
    }

    /// Where its brine comes out now: the top of the stack in its pipe.
    pub fn mouth(&self) -> [f32; 2] {
        [self.x as f32, self.level as f32]
    }
}

/// Whether (x, y) is in a running spring's pipe (where no salt may settle: the brine keeps it open).
pub fn in_pipe(vents: &[Vent], x: usize, y: usize) -> bool {
    vents
        .iter()
        .any(|v| v.alive && v.x == x && y < v.base && y + HEAD >= v.base)
}

/// Opens a spring at column `x` (the oldest goes dry if there are too many). Gives its index.
pub fn open(f: &mut Field, x: usize) -> usize {
    let x = x.clamp(3, W - 4);
    if let Some(i) = f.vents.iter().position(|v| v.alive && v.x.abs_diff(x) <= 2) {
        return i;
    }
    while f.alive() >= MOST {
        if let Some(old) = f
            .vents
            .iter_mut()
            .filter(|v| v.alive && !v.held)
            .max_by(|a, b| a.age.total_cmp(&b.age))
        {
            old.alive = false;
            let ox = old.x as f32;
            f.events.push(Event::Dry { x: ox });
        } else {
            break;
        }
    }
    f.vents.retain(|v| v.alive);
    let base = f.ground(x).clamp(8, H - 1);
    let life = 50.0 + 50.0 * f.rand();
    f.vents.push(Vent::new(x, base, life));
    f.events.push(Event::Open { x: x as f32 });
    f.vents.len() - 1
}

/// The nearest running spring to column `x` within `reach` pixels.
pub fn near(f: &Field, x: f32, reach: f32) -> Option<usize> {
    f.vents
        .iter()
        .enumerate()
        .filter(|(_, v)| v.alive && (v.x as f32 - x).abs() <= reach)
        .min_by(|a, b| {
            (a.1.x as f32 - x)
                .abs()
                .total_cmp(&(b.1.x as f32 - x).abs())
        })
        .map(|(i, _)| i)
}

/// A gulp: a big bubble straight up the pipe.
pub fn gulp(f: &mut Field, i: usize) {
    let Some(v) = f.vents.get(i) else {
        return;
    };
    let (x, from) = (v.x, v.level.min(v.top).saturating_sub(2));
    f.events.push(Event::Pop {
        x: x as f32,
        y: from as f32,
        size: 1.0,
    });
    let t = f.t;
    for k in 0..10 {
        let a = (k as f32 / 9.0 - 0.5) * 1.6;
        let s = 50.0 + 30.0 * f.rand();
        f.throw(Drop {
            x: x as f32,
            y: from as f32,
            vx: a.sin() * s * 0.6,
            vy: -a.cos() * s,
            born: t,
        });
    }
}

/// Every spring's step: heat, brine and gas up the pipe, going dry, and the field opening its own.
pub fn run(f: &mut Field) {
    for i in 0..f.vents.len() {
        if f.vents[i].alive {
            spring(f, i);
        }
    }
    // a dry spring's pipe fills with salt like any other
    f.vents.retain(|v| v.alive);
    f.next_open -= STEP;
    if f.alive() < FEWEST && f.next_open <= 0.0 {
        let mut x = 40 + (f.rand() * (W - 80) as f32) as usize;
        // not under the guide's feet
        if (x as f32 - f.keep_clear).abs() < 12.0 {
            x = (x + 30).min(W - 40);
        }
        open(f, x);
        f.next_open = 4.0 + 6.0 * f.rand();
    }
}

fn spring(f: &mut Field, i: usize) {
    let full = f.full();
    let v = &mut f.vents[i];
    v.age += STEP;
    if v.held {
        v.heat = (v.heat + STEP / 2.0).min(1.0);
    } else {
        v.heat = (v.heat - STEP / 4.0).max(0.0);
    }
    v.boil = if v.heat > 0.97 { v.boil + STEP } else { 0.0 };
    let rate = if full { 2.0 } else { 24.0 + 70.0 * v.heat };
    v.emit += rate * STEP;
    v.gas += (1.2 + 9.0 * v.heat) * STEP;
    let dry = !v.held && (v.age > v.life || v.stuck > 6.0);
    let geyser = v.boil > 1.6;
    if geyser {
        v.boil = 0.0;
    }
    let (x, xf) = (v.x, v.x as f32);
    if dry {
        v.alive = false;
        f.events.push(Event::Dry { x: xf });
        return;
    }
    while f.vents[i].emit >= 1.0 {
        f.vents[i].emit -= 1.0;
        well(f, i);
    }
    if f.on[BUBBLES] {
        while f.vents[i].gas >= 1.0 {
            f.vents[i].gas -= 1.0;
            bubble(f, i);
        }
    } else {
        f.vents[i].gas = 0.0;
    }
    if geyser {
        f.vents[i].spout = 1.3;
        f.events.push(Event::Geyser { x: xf });
    }
    if f.vents[i].spout > 0.0 {
        f.vents[i].spout -= STEP;
        jet(f, i);
    }
    let top = cone_top(f, x, f.vents[i].base);
    if top < f.vents[i].top {
        f.vents[i].top = top;
        f.events.push(Event::Grow { x: xf });
    }
}

/// One pixel of brine up the pipe: onto the top of the stack, if the head can lift it there.
fn well(f: &mut Field, i: usize) {
    let (x, base) = (f.vents[i].x, f.vents[i].base);
    let mut y = base as i32 - 1;
    while y >= 0 && matches!(f.cells[at(x, y as usize)], BRINE | GAS) {
        y -= 1;
    }
    let v = &mut f.vents[i];
    v.level = (y + 1).max(0) as usize;
    if y < 0 || (base as i32 - 1 - y) as usize > HEAD {
        v.stuck += 1.0 / 30.0;
        return;
    }
    v.stuck = (v.stuck - 0.02).max(0.0);
    // hot brine eats through salt that has closed over its pipe
    let t = f.t;
    let y = y as usize;
    f.set(x, y, BRINE, t);
    // where it meets the air at the top of the pipe its salt falls out almost at once: the walls of a
    // chimney, rising with it
    if f.on[crate::brine::DEPOSIT] {
        for dx in [-2i32, -1, 1, 2] {
            let cx = x as i32 + dx;
            let p = if dx.abs() == 1 { 0.3 } else { 0.12 };
            if cx >= 0 && (cx as usize) < W && f.cells[at(cx as usize, y)] == AIR && f.rand() < p {
                f.set(cx as usize, y, SALT, t);
            }
        }
    }
}

/// A bubble of gas let in at the foot of the stack.
fn bubble(f: &mut Field, i: usize) {
    let (x, base) = (f.vents[i].x, f.vents[i].base);
    if base == 0 {
        return;
    }
    let y = base - 1;
    let c = f.cells[at(x, y)];
    if c == BRINE {
        f.set(x, y, GAS, f.t);
    } else if c == AIR {
        let s = 0.2 + 0.3 * f.rand();
        f.events.push(Event::Pop {
            x: x as f32,
            y: y as f32,
            size: s,
        });
    }
}

/// Held at the boil: the spring throws its brine up in a jet that falls back as rain.
fn jet(f: &mut Field, i: usize) {
    let (x, level) = (f.vents[i].x, f.vents[i].level);
    // the jet leaves from above the chimney's lip, strongest at first
    let from = level.min(f.vents[i].top).saturating_sub(2) as f32;
    let push = 0.55 + 0.45 * (f.vents[i].spout / 1.3).clamp(0.0, 1.0);
    let t = f.t;
    for _ in 0..6 {
        let a = (f.rand() - 0.5) * 0.35;
        let s = (110.0 + 60.0 * f.rand()) * push;
        let jx = f.rand() - 0.5;
        f.throw(Drop {
            x: x as f32 + jx,
            y: from,
            vx: a.sin() * s,
            vy: -a.cos() * s,
            born: t,
        });
    }
    // it empties the pipe
    for y in level..f.vents[i].base {
        if f.cells[at(x, y)] == BRINE {
            f.set(x, y, AIR, 0.0);
        }
    }
}

/// The highest salt in the columns beside a pipe, near it.
fn cone_top(f: &Field, x: usize, base: usize) -> usize {
    let mut top = base;
    for dx in [-1i32, 1] {
        let cx = x as i32 + dx;
        if cx < 0 || cx >= W as i32 {
            continue;
        }
        let lo = base.saturating_sub(HEAD + 2);
        for y in lo..base {
            if f.cells[at(cx as usize, y)] == SALT {
                top = top.min(y);
                break;
            }
        }
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_spring_boils_and_throws_its_brine_up() {
        let mut f = crate::land::field(7);
        let x = f.vents[0].x;
        let mut geysers = 0;
        for _ in 0..(30 * 6) {
            if let Some(v) = f.vents.iter_mut().find(|v| v.x == x) {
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
    }
}
