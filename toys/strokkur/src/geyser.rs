//! Strokkur's pipe and its cycle, after Eibl et al. (JGR 2021; Volcanica 2024; SOURCES.md).
//!
//! The pipe is a column of water 24 m deep, one temperature a metre. Water deeper down is pressed by the water
//! above it, so it must be hotter to boil (`boils_at`: Clausius-Clapeyron, about 136 °C at 24 m). Steam from a
//! bubble trap off to one side, about 24 m down, rises into the pipe in bubbles that collapse in its cooler
//! water and heat it, and each collapse heaves the pool. When anywhere in the column is at its boiling point a
//! bubble no longer collapses: it rises, pushes the pool up into a blue bulge (0.74 s on average), bursts, and
//! the water above, suddenly unpressed, flashes to steam and is thrown up as the fountain (21 m on average, up
//! to 40-odd). Then the pipe refills with cooler water, the trap fills, and the collapses begin again.
//!
//! The eruption runs in real time; the waiting is shortened (minutes become half a minute), so the slow parts
//! keep their order and their rhythm but not their length: what the toy says is how, not how long.

use crate::cut::Rng;

pub const N: usize = 24;
const RHO_G: f64 = 958.0 * 9.81;
/// The air's pressure at Haukadalur, about 110 m up (Pa).
const P_AIR: f64 = 100_000.0;
/// Pool water over the pipe's mouth (m).
const POOL: f64 = 1.0;

/// The rules a switch can turn off.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// deeper water boils hotter (off: water boils at its surface temperature all the way down)
    pub pressure: bool,
    /// steam condenses into a cloud in cold air (off: it stays clear vapour)
    pub condense: bool,
    /// water swallows red light, so deep water is blue (off: clear)
    pub blue: bool,
}

pub const RULES: [&str; 3] = [
    "Deeper water boils hotter",
    "Cold air clouds the steam",
    "Water swallows red light",
];

/// The boiling point (°C) under `p` Pa.
pub fn boils_at(p: f64) -> f64 {
    let (t0, p0, l, r) = (373.15, 101_325.0, 40_660.0, 8.314);
    1.0 / (1.0 / t0 - r / l * (p / p0).ln()) - 273.15
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// water drains back down the pipe and refills it, the pool's level coming back up
    Refill,
    /// steam gathers in the trap; small knocks far down
    Trap,
    /// bubbles leave the trap and collapse in the pipe, each heating it
    Collapses,
    /// a bubble that didn't collapse lifts the pool into a dome (`t` s in, of `dur`)
    Bulge { t: f64, dur: f64, top: f64 },
    /// the fountain: water thrown up for `dur` s at `v0` m/s
    Jet { t: f64, dur: f64, v0: f64 },
    /// the deep water can't hold heat past the surface's boiling point: it boils as it comes
    Simmer,
}

/// What happened this step, for the pictures and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a bubble collapsed `depth` m down (strength 0..1)
    Collapse { depth: f64, strength: f64 },
    /// a knock from the trap, far down
    Knock,
    /// the pool begins to bulge
    Bulge,
    /// the bulge burst: the fountain, `height` m
    Burst { height: f64 },
    /// the fountain falls back; the pipe drains
    Drain,
    /// bubbles reaching the surface (the column boiling as it comes, or soap)
    Boil { strength: f64 },
    /// soap landed
    Soap,
}

pub struct Geyser {
    pub temp: [f64; N],
    /// the pool's level against its brim (m; 0 full, below 0 drained)
    pub level: f64,
    /// the heave of the water over the pipe (m) and its speed
    pub heave: f64,
    heave_v: f64,
    pub stage: Stage,
    since: f64,
    next: f64,
    /// fountains still to come in this eruption (Strokkur often erupts twice or more in a row)
    more: u32,
    /// soap in the pool (0..1)
    pub soap: f64,
    pub rules: Rules,
    pub events: Vec<Event>,
    pub eruptions: u32,
    rng: Rng,
}

impl Geyser {
    /// Opens on a fountain: the pool already lifting into its dome, the burst a little over half a second in,
    /// and a second fountain after it (Strokkur often goes twice).
    pub fn new(seed: u32) -> Geyser {
        let mut g = Geyser {
            temp: [0.0; N],
            level: 0.0,
            heave: 0.0,
            heave_v: 0.0,
            stage: Stage::Bulge {
                t: 0.6,
                dur: 1.5,
                top: 0.75,
            },
            since: 0.0,
            next: 0.12,
            more: 1,
            soap: 0.0,
            rules: Rules {
                pressure: true,
                condense: true,
                blue: true,
            },
            events: Vec::new(),
            eruptions: 0,
            rng: Rng::new(seed),
        };
        for i in 0..N {
            let d = (i as f64 - 7.0) / 3.0;
            g.temp[i] =
                g.boil(i) - 1.3 - 0.6 * (1.0 - (-d * d).exp()) - 1.2 * (-(i as f64) / 2.0).exp();
        }
        g.events.push(Event::Bulge);
        g
    }

    /// The depth of cell `i`'s middle under the pool's surface (m).
    fn depth(&self, i: usize) -> f64 {
        // soap froths the top of the pipe, and froth weighs far less than water: the column below is pressed
        // as if up to 3 m of water were gone from over it
        (i as f64 + 0.5 + POOL + self.level.min(0.0) * 0.6
            - 3.0 * self.soap * (i as f64 / 3.0).min(1.0))
        .max(0.3)
    }

    /// Where cell `i` boils (°C), by the rules as they are.
    pub fn boil(&self, i: usize) -> f64 {
        if self.rules.pressure {
            boils_at(P_AIR + RHO_G * self.depth(i))
        } else {
            boils_at(P_AIR)
        }
    }

    /// How close the column is to boiling anywhere (°C below; 0 at it).
    pub fn margin(&self) -> f64 {
        (0..N)
            .map(|i| self.boil(i) - self.temp[i])
            .fold(f64::MAX, f64::min)
            .max(0.0)
    }

    /// Soap thrown into the pool: it lowers the water's surface tension, so bubbles form with less
    /// superheat (the column can go a degree or more short of its boiling point), for a while.
    pub fn soap(&mut self) {
        self.soap = 1.0;
        // the froth sets bubbles going: the trap's next one comes now
        match self.stage {
            Stage::Trap => {
                self.stage = Stage::Collapses;
                self.since = 0.0;
                self.next = 0.4;
            }
            Stage::Collapses => self.next = self.next.min(0.4),
            _ => {}
        }
        self.events.push(Event::Soap);
        self.events.push(Event::Boil { strength: 0.5 });
    }

    pub fn set_pressure(&mut self, on: bool) {
        if self.rules.pressure == on {
            return;
        }
        self.rules.pressure = on;
        if on {
            // the deep water can hold heat again: the pipe refills and the cycle starts over
            self.stage = Stage::Refill;
            self.since = 0.0;
            self.more = 0;
            self.cool();
        } else {
            self.stage = Stage::Simmer;
            self.since = 0.0;
            self.next = 0.1;
        }
    }

    fn kick(&mut self, v: f64) {
        self.heave_v += v;
    }

    /// The pipe after a fountain: the water flashed down to boiling where it was, then refilled from the
    /// pool's fallen-back water, cooler near the top.
    fn cool(&mut self) {
        for i in 0..N {
            let deficit = 3.6 + 5.0 * (-(i as f64) / 5.0).exp() + self.rng.f() as f64 * 1.0;
            self.temp[i] = self.boil(i) - deficit;
        }
    }

    pub fn step(&mut self, dt: f64) {
        self.since += dt;
        self.soap = (self.soap - dt * 0.05).max(0.0);
        // the pool's level and the water over the pipe: a damped heave
        let a = -40.0 * self.heave - 4.5 * self.heave_v;
        self.heave_v += a * dt;
        self.heave += self.heave_v * dt;
        // heat: mixing up and down the column, the top losing heat into the pool
        let mut t = self.temp;
        for i in 0..N {
            let up = if i > 0 { self.temp[i - 1] } else { 92.0 };
            let down = if i + 1 < N {
                self.temp[i + 1]
            } else {
                self.temp[i]
            };
            t[i] += (up + down - 2.0 * self.temp[i]) * 0.04 * dt;
        }
        self.temp = t;
        match self.stage {
            Stage::Refill => self.refill(dt),
            Stage::Trap => self.trap(dt),
            Stage::Collapses => self.collapses(dt),
            Stage::Bulge { t, dur, top } => self.bulge(t + dt, dur, top),
            Stage::Jet { t, dur, v0 } => self.jet(t + dt, dur, v0),
            Stage::Simmer => self.simmer(dt),
        }
    }

    fn refill(&mut self, dt: f64) {
        // the pool comes back up to its brim, gurgling
        self.level += (0.0 - self.level) * (dt * 0.5).min(1.0);
        self.next -= dt;
        if self.next <= 0.0 {
            self.next = 0.5 + self.rng.f() as f64 * 0.9;
            let v = 0.25 + self.rng.f() as f64 * 0.3;
            self.kick(v);
            self.events.push(Event::Boil { strength: 0.2 });
        }
        if self.since > 3.5 && self.more == 0 {
            self.stage = Stage::Trap;
            self.since = 0.0;
            self.next = 0.4;
        } else if self.more > 0 && self.since > 4.2 {
            // the next fountain of a double or triple: soon, while the pipe is still near boiling
            self.more -= 1;
            self.begin_bulge(0.5);
        }
    }

    fn trap(&mut self, dt: f64) {
        // steam gathering far down heats the deep column a little; knocks every second and a half (sped up)
        self.level += (0.0 - self.level) * (dt * 0.5).min(1.0);
        for i in N - 8..N {
            self.temp[i] += 0.08 * dt;
        }
        self.next -= dt;
        if self.next <= 0.0 {
            self.next = 0.45 + self.rng.f() as f64 * 0.3;
            self.events.push(Event::Knock);
            self.kick(0.04);
        }
        if self.since > 2.5 {
            self.stage = Stage::Collapses;
            self.since = 0.0;
            self.next = 0.6;
        }
    }

    fn collapses(&mut self, dt: f64) {
        self.next -= dt;
        if self.next <= 0.0 {
            // a bubble from the trap rises into the pipe and collapses where the water is cool enough,
            // about 7 m down: its heat goes into the water there, and the pool heaves
            // (the first, as it opens, is followed quickly: the toy opens on the last of the collapses)
            self.next = if self.eruptions == 0 && self.since < 1.0 {
                0.95
            } else {
                1.1 + self.rng.f() as f64 * 0.8
            };
            let depth = 6.0 + self.rng.s() as f64 * 1.8;
            let strength = 0.6 + 0.4 * self.rng.f() as f64;
            for i in 0..N {
                let d = (i as f64 + 0.5 - depth) / 3.2;
                self.temp[i] += 1.5 * strength * (-d * d).exp();
            }
            self.kick(1.7 * strength);
            self.events.push(Event::Collapse { depth, strength });
        }
        // soap lets the water boil short of its boiling point
        let short = 0.1 + 0.8 * self.soap;
        if self.margin() <= short {
            self.begin_bulge(1.0);
        }
    }

    fn begin_bulge(&mut self, scale: f64) {
        let mut dur = (1.4 + self.rng.s() as f64 * 0.3).max(0.8);
        if self.eruptions == 0 {
            // the one it opens on is one of the slower ones, so it is seen
            dur = 1.5;
        }
        let top = (0.4 + 0.45 * self.rng.f() as f64) * scale.max(0.7);
        self.stage = Stage::Bulge { t: 0.0, dur, top };
        self.events.push(Event::Bulge);
    }

    fn bulge(&mut self, t: f64, dur: f64, top: f64) {
        if t < dur {
            self.stage = Stage::Bulge { t, dur, top };
            return;
        }
        // burst: the column above flashes as its pressure is let go. How much heat it held past the surface's
        // boiling point says how high it goes (larger bulges, higher jets: Eibl et al. 2024)
        let surface = boils_at(P_AIR);
        let excess: f64 = (0..16)
            .map(|i| (self.temp[i] - surface).max(0.0))
            .sum::<f64>()
            / 16.0;
        let mut height = (excess * 1.25 * (0.8 + top) + self.rng.s() as f64 * 6.0).clamp(5.0, 46.0);
        if self.eruptions == 0 {
            // the one it opens on is a big one
            height = height.max(32.0);
        }
        let v0 = (2.0 * 9.81 * height).sqrt() * 1.08;
        self.stage = Stage::Jet {
            t: 0.0,
            dur: 1.0 + 0.045 * height,
            v0,
        };
        self.eruptions += 1;
        self.events.push(Event::Burst { height });
        if self.more == 0 && self.eruptions > 1 {
            // single to sextuple; most single, some double, a few more
            let r = self.rng.f();
            self.more = if r < 0.25 {
                1
            } else if r < 0.31 {
                2
            } else {
                0
            };
        }
    }

    fn jet(&mut self, t: f64, dur: f64, v0: f64) {
        if t < dur {
            self.stage = Stage::Jet { t, dur, v0 };
            if self.rules.pressure {
                // the pool goes up with the fountain and down the pipe after it: the basin empties
                self.level = self.level.min(-0.95 * (t / dur).min(1.0).sqrt());
            }
            return;
        }
        if !self.rules.pressure {
            self.stage = Stage::Simmer;
            return;
        }
        self.events.push(Event::Drain);
        self.level = -0.95;
        self.kick(-0.6);
        self.cool();
        if self.more > 0 {
            // a following fountain: the pipe only partly cooled
            for i in 0..N {
                self.temp[i] += 2.8;
            }
        }
        self.stage = Stage::Refill;
        self.since = 0.0;
        self.next = 0.3;
    }

    fn simmer(&mut self, dt: f64) {
        // heat arrives as before, but no water can store it past the surface's boiling point: it boils
        // straight off as bubbles, so the pool churns and steams and never builds to a fountain
        self.level += (0.0 - self.level) * (dt * 0.5).min(1.0);
        for i in 0..N {
            self.temp[i] = self.temp[i].min(self.boil(i));
        }
        self.next -= dt;
        if self.next <= 0.0 {
            self.next = 0.12 + self.rng.f() as f64 * 0.3;
            let s = 0.3 + 0.7 * self.rng.f() as f64;
            self.kick(0.35 * s);
            self.events.push(Event::Boil { strength: s });
            if s > 0.82 && self.rng.f() < 0.45 {
                // a big bubble bursting at the top throws the water a few metres: a boiling spring's spit,
                // never a fountain
                let h = 1.5 + 2.5 * self.rng.f() as f64;
                self.stage = Stage::Jet {
                    t: 0.0,
                    dur: 0.35 + 0.25 * self.rng.f() as f64,
                    v0: (2.0 * 9.81 * h).sqrt(),
                };
            }
        }
    }

    /// The bulge's height now (m) and how white it has turned (0..1).
    pub fn bulge_now(&self) -> (f64, f64) {
        match self.stage {
            Stage::Bulge { t, dur, top } => {
                let k = (t / dur).clamp(0.0, 1.0);
                // it rises faster and faster until it bursts (measured: faster than exponentially, mostly in its
                // last quarter second; drawn gentler, so the dome is seen for more of its life)
                (top * k.powf(1.2), ((k - 0.82) / 0.18).clamp(0.0, 1.0))
            }
            _ => (0.0, 0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boiling_point_rises_with_depth() {
        assert!((boils_at(101_325.0) - 100.0).abs() < 0.1);
        let deep = boils_at(P_AIR + RHO_G * 24.0);
        assert!(deep > 133.0 && deep < 140.0, "{deep}");
    }

    #[test]
    fn it_erupts_soon_and_again() {
        let mut g = Geyser::new(3);
        let mut bursts = Vec::new();
        let mut t = 0.0;
        while t < 240.0 {
            g.step(1.0 / 60.0);
            for e in g.events.drain(..) {
                if let Event::Burst { height } = e {
                    bursts.push((t, height));
                }
            }
            t += 1.0 / 60.0;
        }
        assert!(bursts[0].0 < 2.5, "first fountain at {}", bursts[0].0);
        let n = bursts.len();
        assert!(
            (8..28).contains(&n),
            "{n} fountains in 4 minutes: {bursts:?}"
        );
        let mean = bursts.iter().map(|b| b.1).sum::<f64>() / n as f64;
        assert!(mean > 12.0 && mean < 32.0, "mean height {mean}: {bursts:?}");
    }

    fn third_burst(soap_at: Option<f64>) -> f64 {
        let mut g = Geyser::new(23);
        let (mut t, mut n) = (0.0, 0);
        let mut soaped = false;
        while t < 120.0 {
            if soap_at.is_some_and(|s| t >= s) && !soaped {
                soaped = true;
                g.soap();
            }
            g.step(1.0 / 60.0);
            for e in g.events.drain(..) {
                if matches!(e, Event::Burst { .. }) {
                    n += 1;
                    // the third: it opens on a double
                    if n == 3 {
                        return t;
                    }
                }
            }
            t += 1.0 / 60.0;
        }
        t
    }

    #[test]
    fn soap_brings_it_on_sooner() {
        let plain = third_burst(None);
        let soaped = third_burst(Some(12.0));
        assert!(soaped < plain - 4.0, "soaped {soaped} plain {plain}");
    }

    #[test]
    fn without_pressure_it_never_erupts() {
        let mut g = Geyser::new(5);
        g.set_pressure(false);
        let mut t = 0.0;
        while t < 120.0 {
            g.step(1.0 / 60.0);
            assert!(!g.events.iter().any(|e| matches!(e, Event::Burst { .. })));
            g.events.clear();
            t += 1.0 / 60.0;
        }
    }
}
