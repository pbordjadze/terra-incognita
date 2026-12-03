//! The guide: a figure on the dome (about 1.7 m, so the pillars have their size), who walks the rims
//! where a finger drags. Brine deeper than his boots stops him; a crust of salt too thin over brine
//! breaks under him, as it does at Dallol.

use crate::brine::{at, Event, Field, AIR, BRINE, H, SALT, W};

/// Walking pace (pixels a second; one is about ten centimetres).
const PACE: f32 = 13.0;
/// A step every this many pixels.
const STRIDE: f32 = 5.0;

pub struct Guide {
    pub x: f32,
    pub target: f32,
    pub facing_left: bool,
    stride: f32,
    pub frame: usize,
}

/// The brine standing over the salt at column `x` (pixels deep).
fn depth(f: &Field, x: usize) -> usize {
    let x = x.min(W - 1);
    let top = f.surface(x);
    let mut d = 0;
    let mut y = top;
    while y < H && f.cells[at(x, y)] == BRINE {
        d += 1;
        y += 1;
    }
    d
}

impl Guide {
    pub fn new(x: f32) -> Guide {
        Guide {
            x,
            target: x,
            facing_left: false,
            stride: 0.0,
            frame: 0,
        }
    }

    pub fn walking(&self) -> bool {
        (self.target - self.x).abs() > 0.5
    }

    /// Walks toward the target; true on each footfall.
    pub fn walk(&mut self, f: &mut Field, dt: f32) -> bool {
        let d = self.target - self.x;
        if d.abs() <= 0.5 {
            self.frame = 0;
            return false;
        }
        let dir = d.signum();
        self.facing_left = dir < 0.0;
        let next = (self.x + dir * 2.0).clamp(0.0, (W - 1) as f32);
        let here = f.surface(self.x as usize);
        let there = f.surface(next as usize);
        let spring = f
            .vents
            .iter()
            .any(|v| v.alive && (v.x as f32 - next).abs() <= 3.5);
        if depth(f, next as usize) > 3 || here > there + 10 || spring {
            // a pool too deep for boots, or a spring's chimney, or a pillar too tall to climb: he waits at its foot
            self.target = self.x;
            self.frame = 0;
            return false;
        }
        let mv = (PACE * dt).min(d.abs());
        self.x = (self.x + dir * mv).clamp(4.0, (W - 5) as f32);
        self.stride += mv;
        if self.stride >= STRIDE {
            self.stride = 0.0;
            self.frame ^= 1;
            self.tread(f);
            return true;
        }
        false
    }

    /// His foot comes down: a crust two pixels thin or less over brine gives way.
    fn tread(&self, f: &mut Field) {
        let x = (self.x as usize).min(W - 1);
        let top = f.surface(x);
        if top >= H || f.cells[at(x, top)] != SALT {
            return;
        }
        let mut y = top;
        while y < H && f.cells[at(x, y)] == SALT && y - top < 3 {
            y += 1;
        }
        if y < H && y - top <= 2 && f.cells[at(x, y)] == BRINE {
            for k in top..y {
                for dx in [-1i32, 0, 1] {
                    let cx = (x as i32 + dx).clamp(0, W as i32 - 1) as usize;
                    if f.cells[at(cx, k)] == SALT {
                        f.set(cx, k, AIR, 0.0);
                    }
                }
            }
            f.events.push(Event::Crunch { x: x as f32 });
        }
    }

    /// Where his feet stand (the section's row).
    pub fn feet(&self, f: &Field) -> usize {
        f.surface(self.x as usize)
    }
}
