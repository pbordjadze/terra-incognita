//! The water: the staircase of eight chambers at Fonserannes, the basin below it and the long pound
//! above, and the nine gates between them.
//!
//! In a staircase the top of one chamber is the bottom of the next: chamber `k` is empty at the level
//! `h(k - 1)` and full at `h(k)`, which is the next chamber's empty level. So a chamber is filled only from the
//! one above and emptied only into the one below. A full chamber over an empty one shares its water
//! exactly: both end at the step between them, the upper one empty and the lower one full. Water let into
//! a chamber that can't hold it runs over its walls and down the stairs.
//!
//! Regions: 0 the basin below (its level held by the river), 1..=8 the chambers (each the same area, so a
//! level is a volume), 9 the long pound above (`POUND_AREA` chambers' area: what it gives, it misses).
//! Gate `g` stands between regions `g` and `g + 1`. A tap on a gate raises its paddles; water runs through
//! them until the levels meet and the paddles drop. A gate itself opens only when the levels on its two
//! sides are equal, as the water's head holds mitre gates shut, and then only to let a boat through.

use crate::boats::Boats;

/// The flight's rise: 21.5 m in eight steps.
pub const RISE: f64 = 21.5;
pub const CHAMBERS: usize = 8;
pub const REGIONS: usize = CHAMBERS + 2;
pub const GATES: usize = CHAMBERS + 1;
pub const STEP: f64 = RISE / CHAMBERS as f64;
/// The long pound's area in chambers: one chamber's step drawn from it lowers it by `FILL`.
pub const POUND_AREA: f64 = 24.0;
pub const FILL: f64 = STEP / POUND_AREA;
/// Below this the boats waiting in the long pound sit in its mud.
pub const MUD: f64 = RISE - 0.95;
/// A chamber's walls stand this far over its full level.
pub const FREEBOARD: f64 = 0.55;
/// How near two levels must be for a gate to open (m).
pub const LEVEL: f64 = 0.06;
/// Metres along the flight from one gate to the next.
pub const PITCH: f64 = 37.5;

/// The rules a switch can turn off.
pub const RULES: [&str; 3] = [
    "The head holds the gates shut",
    "Deeper water, faster flow",
    "The mountain feeds the pound",
];
pub const HEAD_HOLDS: usize = 0;
pub const TORRICELLI: usize = 1;
pub const FED: usize = 2;

/// The step level `k` (m over the basin).
pub fn h(k: usize) -> f64 {
    k as f64 * STEP
}

/// The top of region `r`'s walls (the basin's and the pound's banks never overflow).
pub fn coping(r: usize) -> f64 {
    match r {
        0 => 0.6,
        1..=CHAMBERS => h(r) + FREEBOARD,
        _ => RISE + 0.8,
    }
}

/// The lowest water a chamber can hold (its floor, a little over).
pub fn floor(r: usize) -> f64 {
    match r {
        1..=CHAMBERS => h(r - 1) - 2.6,
        0 => -2.5,
        _ => RISE - 2.2,
    }
}

/// A region's area in chambers (the basin is the river: infinite).
fn area(r: usize) -> f64 {
    match r {
        0 => f64::INFINITY,
        1..=CHAMBERS => 1.0,
        _ => POUND_AREA,
    }
}

/// The flow through raised paddles, in chamber levels a second, under a head of `d` m.
const PADDLE: f64 = 0.8;
/// Through an open gate leaf: far more.
const LEAF: f64 = 3.2;
/// Seconds for a gate's leaves to swing open or shut.
pub const SWING: f64 = 1.1;
/// Seconds for the paddle gear to wind up or drop.
const WIND: f64 = 0.45;

#[derive(Clone, Copy, Default, Debug)]
pub struct Gate {
    /// the paddles are up (water runs while the levels differ)
    pub paddles: bool,
    /// the paddle racks' height, 0 down to 1 up, as drawn
    pub rods: f64,
    /// the leaves, 0 shut to 1 open
    pub open: f64,
    /// the leaves are swinging open (or held open)
    pub opening: bool,
    /// the flow (chamber levels a second), plus from the upper region into the lower
    pub q: f64,
}

/// What happened this frame, for the sound and the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a gate's paddles wound up (true) or dropped (false)
    Paddles { gate: usize, up: bool },
    /// a gate's leaves began to swing
    Leaves { gate: usize, opening: bool },
    /// a boat came to rest a step up (+1) or down (-1), in region `region`
    Stepped { dir: i8, region: usize },
    /// a boat left the flight at the top or bottom
    Away { dir: i8 },
    /// a chamber began to run over its walls
    Spilled { region: usize },
}

pub struct Flight {
    /// each region's level (m over the basin)
    pub z: [f64; REGIONS],
    /// the water running over each chamber's walls (chamber levels a second), smoothed for the eye
    pub spill: [f64; REGIONS],
    pub gates: [Gate; GATES],
    pub on: [bool; 3],
    /// the long pound's feed from the mountain (pound metres a second)
    pub feed: f64,
    /// the water drawn from the long pound this go (in chambers' steps)
    pub drawn: f64,
    pub events: Vec<Event>,
    /// whether each chamber was running over a moment ago
    spilling: [bool; REGIONS],
}

impl Default for Flight {
    fn default() -> Self {
        Flight::new()
    }
}

impl Flight {
    pub fn new() -> Flight {
        let mut z = [0.0; REGIONS];
        for (r, v) in z.iter_mut().enumerate().take(CHAMBERS + 1).skip(1) {
            *v = h(r);
        }
        z[REGIONS - 1] = RISE;
        Flight {
            z,
            spill: [0.0; REGIONS],
            gates: [Gate::default(); GATES],
            on: [true; 3],
            feed: FILL / 30.0,
            drawn: 0.0,
            events: Vec::with_capacity(64),
            spilling: [false; REGIONS],
        }
    }

    fn push(&mut self, e: Event) {
        // a storm of fingers can't grow the list past what a frame needs
        if self.events.len() < 64 {
            self.events.push(e);
        }
    }

    /// The head across gate `g`: the upper region's level over the lower's (m).
    pub fn head(&self, g: usize) -> f64 {
        self.z[g + 1] - self.z[g]
    }

    /// A finger on gate `g`: the paddles go up, or, if up, they drop.
    pub fn tap(&mut self, g: usize) {
        let Some(gate) = self.gates.get_mut(g) else {
            return;
        };
        gate.paddles = !gate.paddles;
        let up = gate.paddles;
        self.push(Event::Paddles { gate: g, up });
    }

    /// The flow through gate `g` now (chamber levels a second, plus downhill).
    fn flow(&self, g: usize) -> f64 {
        let gate = &self.gates[g];
        let d = self.head(g);
        let (a, b) = (area(g), area(g + 1));
        // what would bring the two levels together in one second: no faster than that
        let meet = d / (1.0 / a + 1.0 / b);
        let law = |c: f64| {
            if self.on[TORRICELLI] {
                c * d.abs().sqrt()
            } else {
                // a flow that doesn't grow with the head: the same however deep
                c * STEP.sqrt()
            }
        };
        let mut q = 0.0;
        if gate.paddles {
            q += law(PADDLE);
        }
        if gate.open > 0.02 {
            q += law(LEAF) * gate.open;
        }
        (q * d.signum()).clamp(-meet.abs() * 6.0, meet.abs() * 6.0)
    }

    /// Runs the water for `dt` seconds, and the boats with it.
    pub fn run(&mut self, boats: &mut Boats, dt: f64) {
        let dt = dt.clamp(0.0, 0.25);
        let n = (dt / (1.0 / 120.0)).ceil().max(1.0) as usize;
        let h = dt / n as f64;
        for _ in 0..n {
            self.step(boats, h);
        }
    }

    fn step(&mut self, boats: &mut Boats, dt: f64) {
        for g in 0..GATES {
            let q = self.flow(g);
            self.gates[g].q = q;
            let moved = q * dt;
            self.z[g] += moved / area(g);
            self.z[g + 1] -= moved / area(g + 1);
        }
        self.overflow(dt);
        self.feed_pound(dt);
        for r in 1..=CHAMBERS {
            self.z[r] = self.z[r].max(floor(r) + 0.05);
        }
        self.z[0] = 0.0;
        self.keep_gates(boats, dt);
        boats.run(self, dt);
    }

    /// Water over a chamber's walls runs down the stairs into the one below, and on to the basin.
    fn overflow(&mut self, dt: f64) {
        for r in (1..=CHAMBERS).rev() {
            let over = self.z[r] - coping(r);
            let mut rate = 0.0;
            if over > 0.0 {
                let m = over * (1.0 - (-8.0 * dt).exp()) + over.min(0.002);
                let m = m.min(over);
                self.z[r] -= m;
                self.z[r - 1] += m / area(r - 1);
                rate = m / dt;
                if !self.spilling[r] && over > 0.03 {
                    self.spilling[r] = true;
                    self.push(Event::Spilled { region: r });
                }
            } else if over < -0.05 {
                self.spilling[r] = false;
            }
            // the eye's measure of it: a curtain that thins as the spill does
            let k = 1.0 - (-dt / 0.35).exp();
            self.spill[r] += (rate.min(4.0) - self.spill[r]) * k;
        }
    }

    /// The mountain's water reaches the long pound; its spillway takes what's too much.
    fn feed_pound(&mut self, dt: f64) {
        let p = REGIONS - 1;
        if self.on[FED] {
            self.z[p] += self.feed * dt;
        } else {
            // with nothing coming down, the sun and the banks take it
            self.z[p] -= FILL / 18.0 * dt;
        }
        self.z[p] = self.z[p].clamp(floor(p), RISE);
    }

    /// The keepers: paddles drop once the levels meet; a gate swings open when they're level and a boat
    /// would go through, and shut once it's gone.
    fn keep_gates(&mut self, boats: &Boats, dt: f64) {
        for g in 0..GATES {
            let d = self.head(g);
            if self.gates[g].paddles && d.abs() < 0.012 {
                self.gates[g].paddles = false;
                self.level(g);
                self.push(Event::Paddles { gate: g, up: false });
            }
            let gate = self.gates[g];
            let rods = if gate.paddles { 1.0 } else { 0.0 };
            self.gates[g].rods += (rods - gate.rods).clamp(-dt / WIND, dt / WIND);
            let held = self.on[HEAD_HOLDS] && d.abs() > LEVEL;
            let want = boats.wants(self, g) || boats.crossing(g);
            if !gate.opening && want && !held {
                self.gates[g].opening = true;
                self.push(Event::Leaves {
                    gate: g,
                    opening: true,
                });
            } else if gate.opening && !want {
                self.gates[g].opening = false;
                self.push(Event::Leaves {
                    gate: g,
                    opening: false,
                });
            }
            let to = if self.gates[g].opening { 1.0 } else { 0.0 };
            self.gates[g].open += (to - self.gates[g].open).clamp(-dt / SWING, dt / SWING);
        }
    }

    /// The levels either side of gate `g` made exactly one (the paddles dropped on a level).
    fn level(&mut self, g: usize) {
        let (a, b) = (g, g + 1);
        if a == 0 {
            self.z[b] = self.z[a];
        } else if b == REGIONS - 1 {
            self.z[a] = self.z[b];
        } else {
            let m = 0.5 * (self.z[a] + self.z[b]);
            self.z[a] = m;
            self.z[b] = m;
        }
    }

    /// Whether the water anywhere is still moving (a paddle up with a head, a leaf swinging, a spill).
    pub fn busy(&self) -> bool {
        self.gates
            .iter()
            .any(|g| g.paddles || (g.open > 0.0 && g.open < 1.0))
            || self.spill.iter().any(|&s| s > 0.01)
    }

    /// Sets the chambers' levels, the pound's, and drops every paddle and gate (a new day's flight).
    pub fn set(&mut self, levels: &[f64; CHAMBERS], pound: f64) {
        for (r, &v) in levels.iter().enumerate() {
            self.z[r + 1] = v.clamp(floor(r + 1) + 0.05, coping(r + 1));
        }
        self.z[REGIONS - 1] = pound.clamp(floor(REGIONS - 1), RISE);
        self.z[0] = 0.0;
        for g in &mut self.gates {
            *g = Gate::default();
        }
        self.spill = [0.0; REGIONS];
        self.spilling = [false; REGIONS];
        self.drawn = 0.0;
    }

    /// The water the long pound gave this frame's step is counted by the caller (`drawn`).
    pub fn pound(&self) -> f64 {
        self.z[REGIONS - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(f: &mut Flight, b: &mut Boats, secs: f64) {
        let mut t = 0.0;
        while t < secs {
            f.run(b, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn a_full_chamber_fills_the_empty_one_below_exactly() {
        let mut f = Flight::new();
        let mut b = Boats::default();
        // chamber 3 empty, 4 full
        f.z[3] = h(2);
        f.z[4] = h(4);
        f.tap(3);
        run(&mut f, &mut b, 8.0);
        assert!((f.z[3] - h(3)).abs() < 0.02, "{}", f.z[3]);
        assert!((f.z[4] - h(3)).abs() < 0.02, "{}", f.z[4]);
        assert!(!f.gates[3].paddles);
    }

    #[test]
    fn two_full_chambers_run_over_and_down_the_stairs() {
        let mut f = Flight::new();
        let mut b = Boats::default();
        let before: f64 = f.z[1..=CHAMBERS].iter().sum();
        f.tap(4);
        run(&mut f, &mut b, 10.0);
        let after: f64 = f.z[1..=CHAMBERS].iter().sum();
        // what chamber 4 couldn't hold ran down into the freeboard of the chambers below it
        assert!(
            (after - before).abs() < 0.01,
            "water kept: {before} → {after}"
        );
        assert!(f.z[4] <= coping(4) + 0.01);
        assert!(f.z[3] > h(3) + 0.2, "{}", f.z[3]);
    }

    #[test]
    fn filling_the_top_chamber_draws_on_the_pound() {
        let mut f = Flight::new();
        f.feed = 0.0;
        let mut b = Boats::default();
        f.z[8] = h(7);
        let p = f.pound();
        f.tap(8);
        run(&mut f, &mut b, 10.0);
        assert!((f.z[8] - f.pound()).abs() < 0.02);
        let drop = p - f.pound();
        assert!((drop - FILL).abs() < 0.03, "{drop}");
    }
}
