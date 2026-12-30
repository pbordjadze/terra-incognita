//! The guide: a figure on the dome (about 1.7 m, so the chimneys have their size), who walks where a
//! finger drags. Brine deeper than his boots, a step too high, or a spring's chimney stops him; the
//! wet crust breaks under his feet, as it does at Dallol.

use crate::brine::{at, Event, Field};
use crate::view::{self, GD, GW};

/// Walking pace (cells a second; one is about half a metre).
const PACE: f32 = 3.2;
/// A step every this many cells.
const STRIDE: f32 = 1.1;
/// Brine deeper than this stops him; a rise taller than this he won't climb.
const DEEP: f32 = 0.6;
const CLIMB: f32 = 1.4;

pub struct Guide {
    pub gx: f32,
    pub j: f32,
    pub target: (f32, f32),
    pub facing_left: bool,
    stride: f32,
    pub frame: usize,
}

impl Guide {
    pub fn new(gx: f32, j: f32) -> Guide {
        Guide {
            gx,
            j,
            target: (gx, j),
            facing_left: false,
            stride: 0.0,
            frame: 0,
        }
    }

    fn cell(gx: f32, j: f32) -> (usize, usize) {
        (
            (gx.max(0.0) as usize).min(GW - 1),
            (j.max(0.0) as usize).min(GD - 1),
        )
    }

    /// Walks toward the target; true on each footfall.
    pub fn walk(&mut self, f: &mut Field, dt: f32) -> bool {
        let (dx, dj) = (self.target.0 - self.gx, self.target.1 - self.j);
        let d = dx.hypot(dj);
        if d <= 0.3 {
            self.frame = 0;
            return false;
        }
        let mv = (PACE * dt).min(d);
        let (nx, nj) = (
            (self.gx + dx / d * mv).clamp(2.0, GW as f32 - 3.0),
            (self.j + dj / d * mv).clamp(2.0, GD as f32 - 1.0),
        );
        let (hx, hj) = Guide::cell(self.gx, self.j);
        let (tx, tj) = Guide::cell(nx, nj);
        let there = at(tx, tj);
        let rise = f.height[there] - f.height[at(hx, hj)];
        let spring = f
            .vents
            .iter()
            .any(|v| v.alive && (v.gx as f32 - nx).hypot(v.j as f32 - nj) <= 2.5);
        if f.brine[there] > DEEP || rise > CLIMB || spring {
            // a pool too deep for boots, a step too high, or a spring's chimney: he waits
            self.target = (self.gx, self.j);
            self.frame = 0;
            return false;
        }
        if dx.abs() > 0.05 {
            self.facing_left = dx < 0.0;
        }
        self.gx = nx;
        self.j = nj;
        self.stride += mv;
        if self.stride >= STRIDE {
            self.stride = 0.0;
            self.frame ^= 1;
            self.tread(f);
            return true;
        }
        false
    }

    /// His foot comes down: on wet salt the crust breaks, and the brine under it splashes.
    fn tread(&self, f: &mut Field) {
        let (gx, j) = Guide::cell(self.gx, self.j);
        let i = at(gx, j);
        if f.brine[i] > 0.05 {
            f.height[i] = (f.height[i] - 0.08).max(0.0);
            let x = view::screen(self.gx, self.j, 0.0)[0];
            f.events.push(Event::Crunch { x });
        }
    }

    /// Where his feet stand on the screen.
    pub fn feet(&self, f: &Field) -> [f32; 2] {
        let (gx, j) = Guide::cell(self.gx, self.j);
        view::screen(self.gx, self.j, f.top(gx, j))
    }
}
