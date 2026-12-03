//! The courtship, as the strips show it, and the drum that shows it.
//!
//! The male's displays come one after another (the parade, sky pointing, a twig presented), each a strip run
//! for a few turns of the drum. Whether the female answers is her choice, made on his feet: bright blue says
//! he has been eating well, and the blue fades within two days without fish (Velando, Beamonte-Barrientos and
//! Torres, Oecologia 2006). When his feet have dulled she turns her back, and the pair go fishing; fed, the
//! blue comes back. Here the days are turns of the drum: a stopped drum stops the story.

use crate::pose::{Dance, FRAMES};
use std::f64::consts::TAU;

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "Fish turn feet blue",
    "She picks blue feet",
    "He shows his feet",
];

/// The blue his feet lose a turn of the drum, and the least they keep.
const FADE: f32 = 0.06;
const DULLEST: f32 = 0.12;
/// The blue fishing gives back a turn of the drum (two turns of fishing restore it).
const FED: f32 = 0.45;
/// The blue she answers to.
const PICKS: f32 = 0.5;
/// With the first rule off, the feet's one middling blue whatever he eats.
const SAME_BLUE: f32 = 0.42;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shown {
    pub dance: Dance,
    pub answered: bool,
    pub shows: bool,
}

pub struct Courtship {
    pub on: [bool; 3],
    /// his feet's blue and hers (0 dull, 1 bright), as fed, and as the colourist shows them now
    pub fed: [f32; 2],
    pub blue: [f32; 2],
    pub now: Shown,
    /// turns of the drum left in this dance
    turns: f32,
    /// which display comes next, and whether she refused the last
    order: usize,
    refused: bool,
    /// set when the strip must change
    pub changed: bool,
}

const ORDER: [Dance; 4] = [Dance::Point, Dance::Parade, Dance::Present, Dance::Parade];

fn turns_of(d: Dance) -> f32 {
    match d {
        Dance::Parade => 3.0,
        Dance::Point => 3.0,
        Dance::Present => 2.0,
        Dance::Fish => 2.0,
    }
}

impl Default for Courtship {
    fn default() -> Self {
        Courtship {
            on: [true; 3],
            fed: [0.95, 1.0],
            blue: [0.95, 1.0],
            now: Shown {
                dance: Dance::Point,
                answered: true,
                shows: true,
            },
            turns: turns_of(Dance::Point),
            order: 1,
            refused: false,
            changed: true,
        }
    }
}

impl Courtship {
    fn answers(&self) -> bool {
        if !self.on[2] {
            // feet not shown, nothing for her to judge: she waits for a display she can see
            return false;
        }
        !self.on[1] || self.feet(0) >= PICKS
    }

    /// The blue the colourist gives bird `i`'s feet.
    pub fn feet(&self, i: usize) -> f32 {
        if self.on[0] {
            self.fed[i]
        } else {
            SAME_BLUE
        }
    }

    fn start(&mut self, dance: Dance) {
        let answered = dance == Dance::Fish || self.answers();
        self.now = Shown {
            dance,
            answered,
            shows: self.on[2],
        };
        self.turns = turns_of(dance);
        self.changed = true;
    }

    /// The next dance: fishing once she has turned him down, else his next display.
    pub fn next(&mut self) {
        let was = self.now;
        if was.dance == Dance::Fish {
            self.fed = [1.0, 1.0];
            self.refused = false;
        } else {
            self.refused = !was.answered;
        }
        if self.refused && self.on[0] {
            self.start(Dance::Fish);
            return;
        }
        let d = ORDER[self.order % ORDER.len()];
        self.order += 1;
        self.start(d);
    }

    /// The drum turned by `frames` drawings (either way): the dance runs on, the feet fade.
    pub fn turned(&mut self, frames: f64, dt: f32) {
        let turns = (frames.abs() / FRAMES as f64) as f32;
        let fishing = self.now.dance == Dance::Fish;
        for f in &mut self.fed {
            *f = if fishing {
                // each catch brings the blue back, so it is seen coming while they fish
                (*f + FED * turns).min(1.0)
            } else {
                (*f - FADE * turns).max(DULLEST)
            };
        }
        self.turns -= turns;
        if self.turns <= 0.0 {
            self.next();
        }
        for i in 0..2 {
            let aim = self.feet(i);
            self.blue[i] += (aim - self.blue[i]) * (dt * 1.5).min(1.0);
        }
    }

    pub fn set_rule(&mut self, i: usize, on: bool) {
        if i >= self.on.len() || self.on[i] == on {
            return;
        }
        self.on[i] = on;
        // the strip in the drum is reprinted at once as the rule now has it
        let d = self.now.dance;
        if d != Dance::Fish {
            self.start(d);
        }
    }
}

/// The drum's turning: a speed the reader's finger sets, or the steady turn it keeps when let go.
pub struct Spin {
    /// the angle (radians, not wrapped), the speed (radians a second)
    pub angle: f64,
    pub speed: f64,
    /// the turn it settles back to, and which way
    pub cruise: f64,
    pub way: f64,
    /// a finger on the drum: its speed and whether it holds still
    pub held: bool,
    pub still: f32,
    pub finger_speed: f64,
}

/// The steady turn: about four-fifths of a turn a second, thirteen slits giving ten drawings a second.
pub const CRUISE: f64 = 0.8 * TAU;
const MOST: f64 = 2.2 * TAU;
/// A held finger's crawl: one slit a second.
const CRAWL: f64 = TAU / FRAMES as f64;

impl Default for Spin {
    fn default() -> Self {
        Spin {
            angle: 0.37,
            speed: CRUISE,
            cruise: CRUISE,
            way: 1.0,
            held: false,
            still: 0.0,
            finger_speed: 0.0,
        }
    }
}

impl Spin {
    pub fn step(&mut self, dt: f64) -> f64 {
        if self.held {
            // the drum goes with the finger; a finger held still brakes it to a crawl, a slit a second, so each
            // drawing is seen alone as its slit goes by
            let aim = if self.still > 0.12 {
                CRAWL * self.way
            } else {
                self.finger_speed
            };
            self.speed += (aim - self.speed) * (dt * 14.0).min(1.0);
        } else {
            let aim = self.cruise * self.way;
            self.speed += (aim - self.speed) * (dt * 0.45).min(1.0);
        }
        self.speed = self.speed.clamp(-MOST, MOST);
        let before = self.angle;
        self.angle += self.speed * dt;
        if !self.angle.is_finite() {
            self.angle = 0.0;
        }
        self.angle - before
    }

    pub fn release(&mut self) {
        self.held = false;
        if self.speed.abs() > 1.0 && self.still <= 0.12 {
            self.way = self.speed.signum();
        }
    }
}
