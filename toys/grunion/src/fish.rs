//! The grunion. A female rides a far-reaching wave onto the beach with up to eight males; if no male is
//! with her she goes back with the outflowing water. Otherwise she arches, drills tail first into the wet
//! sand with a twisting wriggle until she is buried to her pectoral fins, and lays two or three inches
//! down while the males curve round her on the sand and shed their milt; about thirty seconds, then she
//! wriggles free and goes back with the next wave to reach her (California Department of Fish and
//! Wildlife, "The Amazing Grunion"; SOURCES.md). Laying is shortened here to eight seconds.
//!
//! The eggs stay buried ten days; when the next spring tide's waves wash them out they hatch in two or
//! three minutes (minutes are seconds here). A wave that digs them out sooner loses them.

use crate::beach::{Beach, NIGHT_S};

/// A grunion's length, metres (five to six inches).
pub const LEN: f32 = 0.145;
const DRILL_S: f32 = 2.6;
const LAY_S: f32 = 8.0;
/// The most fish on the sand at once, and nests kept.
const MAX_FISH: usize = 64;
const MAX_NESTS: usize = 48;
const MAX_SPECKS: usize = 240;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// carried by the water (up or back)
    Riding,
    /// on the sand out of the water, flipping
    Flipping,
    /// a female drilling in, tail first
    Drilling,
    /// a female laying, buried to her fins (males curled round her)
    Laying,
    /// a male curled round a laying female
    Curled,
    /// gone back into the sea
    Gone,
}

#[derive(Clone, Debug)]
pub struct Fish {
    pub x: f32,
    pub up: f32,
    /// which way the head points on the sand, radians (0 = toward the sea)
    pub heading: f32,
    pub female: bool,
    pub state: State,
    pub t: f32,
    /// a wriggle's phase
    pub phase: f32,
    /// the female a male curls round (where she is on the sand)
    pub round: [f32; 2],
    /// carried back down (not up) by the water
    pub leaving: bool,
    /// done laying (or turned back)
    pub spent: bool,
}

/// Eggs in the sand.
#[derive(Clone, Debug)]
pub struct Nest {
    pub x: f32,
    pub up: f32,
    pub age: f32,
}

/// A grain of the beach's life too small to be a fish: a hatchling, or an egg washed out.
#[derive(Clone, Debug)]
pub struct Speck {
    pub x: f32,
    pub up: f32,
    pub hatchling: bool,
    pub life: f32,
}

/// What happened this step, for the sound and the drawing.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a female finished laying here
    Spawned { x: f32, up: f32 },
    /// a nest's eggs hatched as the spring tide washed them out
    Hatched { x: f32, up: f32 },
    /// a wave dug a young nest out
    Lost { x: f32, up: f32 },
    /// fish landed on the sand
    Landed { x: f32, n: usize },
}

pub struct School {
    pub fish: Vec<Fish>,
    pub nests: Vec<Nest>,
    pub specks: Vec<Speck>,
    /// gold sparkles where a spawn finished: (x, up, age)
    pub sparkles: Vec<[f32; 3]>,
    pub events: Vec<Event>,
}

/// A fish on the sand between waves: it flips, and the next wave to reach it takes it back.
fn flipping(f: &mut Fish, covered: bool, flow: f32, dt: f32, males_on: bool) {
    // a flip now and then hops it a little (a spent fish only heads for the sea)
    if !f.spent && (f.phase * 0.5).sin() > 0.97 {
        f.heading += (f.phase * 1.7).sin() * 2.0 * dt;
        f.x += f.heading.sin() * 0.25 * dt;
        f.up += -f.heading.cos() * 0.12 * dt;
    }
    // a spent fish wriggles down the sand toward the water, not waiting for it
    // straight down the beach to the water, lying aslant to it, never up onto the dry sand
    if f.spent && !covered {
        let aslant = if f.heading.sin() >= 0.0 { 0.8 } else { -0.8 };
        f.heading += (aslant - f.heading) * (dt * 3.0).min(1.0);
        f.up -= 0.2 * dt;
    }
    // the wave that landed it drains away below it; the next one to reach it takes it back
    if covered && f.t > 2.0 {
        f.state = State::Riding;
        f.leaving = true;
        f.t = 0.0;
    }
    if f.female && !f.spent && !males_on && covered && flow < 0.0 {
        f.state = State::Riding;
        f.leaving = true;
    }
}

/// A fish in the swash: carried up by it, or back down with the backwash and out.
fn riding(f: &mut Fish, covered: bool, flow: f32, dt: f32) {
    if covered {
        f.up += if f.leaving {
            flow.min(0.0) * 1.15 - 0.35
        } else {
            flow.max(0.0) * 0.9
        } * dt;
        f.heading += (f.phase * 0.7).sin() * dt;
    } else {
        // left on the sand by the water (or stranded on the way back): it flips until the next wave
        f.state = State::Flipping;
        f.t = 0.0;
    }
    if f.leaving && f.up < 0.6 {
        f.state = State::Gone;
    }
}

impl School {
    pub fn new() -> School {
        School {
            fish: Vec::with_capacity(MAX_FISH),
            nests: Vec::with_capacity(MAX_NESTS),
            specks: Vec::with_capacity(MAX_SPECKS),
            sparkles: Vec::with_capacity(16),
            events: Vec::with_capacity(16),
        }
    }

    /// The fish a wave carries ashore, in its swash as it starts up the sand: females, each with her
    /// males, and some males alone; they ride up with the water and are left on the sand as it drains.
    /// `half` is half the shore in view near the top of the swash.
    pub fn land(&mut self, beach: &mut Beach, n: usize, half: f32) {
        let mut placed = 0;
        while placed < n && self.fish.len() < MAX_FISH {
            let x = (beach.rand() * 2.0 - 1.0) * half;
            let top = beach.edge_at(x);
            if top < 0.6 {
                placed += 1;
                continue;
            }
            let female = beach.rand() < 0.45;
            let males = if female {
                (1.0 + 3.2 * beach.rand() * beach.rand()) as usize
            } else {
                1
            };
            for k in 0..(males + female as usize) {
                let near = if k == 0 {
                    0.0
                } else {
                    0.06 + 0.12 * beach.rand()
                };
                let a = beach.rand() * std::f32::consts::TAU;
                let fx = x + near * a.cos();
                let fu = top * (0.45 + 0.5 * beach.rand()) + near * a.sin() * 0.5;
                self.fish.push(Fish {
                    x: fx,
                    up: fu.max(0.4),
                    heading: beach.rand() * std::f32::consts::TAU,
                    female: female && k == 0,
                    state: State::Riding,
                    t: 0.0,
                    phase: beach.rand() * std::f32::consts::TAU,
                    round: [0.0, 0.0],
                    leaving: false,
                    spent: false,
                });
            }
            placed += males + female as usize;
        }
        self.events.push(Event::Landed { x: 0.0, n });
    }

    pub fn step(&mut self, beach: &mut Beach, dt: f32) {
        self.events.clear();
        let males_on = beach.on[1];
        let n = self.fish.len();
        for i in 0..n {
            self.fish_step(beach, i, dt, males_on);
        }
        self.pair(beach, males_on);
        self.fish.retain(|f| f.state != State::Gone);
        self.nests_step(beach, dt);
        for s in &mut self.specks {
            s.life -= dt;
            let v = beach.flow(s.x, s.up);
            s.up += (v.min(0.0) - 0.15) * dt;
            if s.hatchling {
                s.x += (s.life * 9.0).sin() * 0.08 * dt;
            }
        }
        self.specks.retain(|s| s.life > 0.0 && s.up > 0.2);
        for s in &mut self.sparkles {
            s[2] += dt;
        }
        self.sparkles.retain(|s| s[2] < 0.9);
    }

    fn fish_step(&mut self, beach: &mut Beach, i: usize, dt: f32, males_on: bool) {
        let covered = beach.covered(self.fish[i].x, self.fish[i].up);
        let flow = beach.flow(self.fish[i].x, self.fish[i].up);
        let f = &mut self.fish[i];
        f.t += dt;
        f.phase += dt
            * if f.state == State::Flipping {
                11.0
            } else {
                6.0
            };
        match f.state {
            State::Flipping => flipping(f, covered, flow, dt, males_on),
            State::Riding => riding(f, covered, flow, dt),
            State::Drilling => {
                if f.t > DRILL_S {
                    f.state = State::Laying;
                    f.t = 0.0;
                }
            }
            State::Laying => {
                if f.t > LAY_S {
                    f.state = State::Flipping;
                    f.spent = true;
                    f.t = 0.0;
                    let (x, up) = (f.x, f.up);
                    self.spawned(x, up);
                }
            }
            State::Curled => {
                if f.t > DRILL_S + LAY_S + 0.5 {
                    // done: he turns for the sea and wriggles back down toward the water
                    f.state = State::Flipping;
                    f.spent = true;
                    f.t = 0.0;
                }
            }
            State::Gone => {}
        }
    }

    fn spawned(&mut self, x: f32, up: f32) {
        if self.nests.len() >= MAX_NESTS {
            self.nests.remove(0);
        }
        self.nests.push(Nest { x, up, age: 0.0 });
        self.sparkles.push([x - 0.05, up, 0.0]);
        self.sparkles.push([x + 0.06, up + 0.02, 0.08]);
        self.events.push(Event::Spawned { x, up });
    }

    /// A female out of the water with males beside her drills in; her males curl round her. Without males
    /// she goes back with the water.
    fn pair(&mut self, beach: &Beach, males_on: bool) {
        if !males_on {
            for f in &mut self.fish {
                if f.state == State::Curled {
                    f.state = State::Flipping;
                    f.t = 0.0;
                }
            }
            return;
        }
        for i in 0..self.fish.len() {
            let f = &self.fish[i];
            if !f.female || f.spent || f.state != State::Flipping || f.t < 0.5 {
                continue;
            }
            if beach.covered(f.x, f.up) {
                continue;
            }
            let (fx, fu) = (f.x, f.up);
            let mut curled = 0;
            for j in 0..self.fish.len() {
                let m = &self.fish[j];
                if m.female || m.spent || m.state != State::Flipping || curled >= 3 {
                    continue;
                }
                let d = ((m.x - fx).powi(2) + (m.up - fu).powi(2)).sqrt();
                if d < 0.45 {
                    let m = &mut self.fish[j];
                    m.state = State::Curled;
                    m.t = 0.0;
                    m.round = [fx, fu];
                    // fanned out behind her to one side, each lying a little further round
                    let sgn = if fx.to_bits() % 2 == 0 { 1.0 } else { -1.0 };
                    let a = std::f32::consts::FRAC_PI_2 + sgn * (0.6 + 0.32 * curled as f32);
                    m.x = fx + a.cos() * 0.045;
                    m.up = fu + a.sin() * 0.03;
                    m.heading = a + 1.57;
                    curled += 1;
                }
            }
            if curled > 0 {
                let f = &mut self.fish[i];
                f.state = State::Drilling;
                f.t = 0.0;
            }
        }
    }

    fn nests_step(&mut self, beach: &Beach, dt: f32) {
        let mut i = 0;
        while i < self.nests.len() {
            self.nests[i].age += dt;
            let n = &self.nests[i];
            // a wave must run well past the eggs to dig them out
            if n.age > 3.0 && beach.edge_at(n.x) > n.up + 0.15 {
                let (x, up) = (n.x, n.up);
                let ripe = n.age > NIGHT_S * 0.55;
                for k in 0..10 {
                    if self.specks.len() >= MAX_SPECKS {
                        break;
                    }
                    let a = k as f32 * 2.4;
                    self.specks.push(Speck {
                        x: x + a.cos() * 0.06,
                        up: up + a.sin() * 0.04,
                        hatchling: ripe,
                        life: 3.5,
                    });
                }
                self.events.push(if ripe {
                    Event::Hatched { x, up }
                } else {
                    Event::Lost { x, up }
                });
                self.nests.remove(i);
            } else {
                i += 1;
            }
        }
    }
}

impl Default for School {
    fn default() -> Self {
        School::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(on: [bool; 3], seconds: f32) -> (usize, usize) {
        let mut b = Beach::new(11);
        b.on = on;
        let mut s = School::new();
        let mut spawned = 0;
        let mut landed = 0;
        let dt = 1.0 / 30.0;
        for _ in 0..(seconds / dt) as usize {
            b.step(dt);
            let mut land = Vec::new();
            for w in &mut b.waves {
                if w.ashore && w.t > 0.35 && !w.landed {
                    w.landed = true;
                    land.push(w.fish);
                }
            }
            for n in land {
                s.land(&mut b, n, 1.5);
                landed += n;
            }
            s.step(&mut b, dt);
            spawned += s
                .events
                .iter()
                .filter(|e| matches!(e, Event::Spawned { .. }))
                .count();
        }
        (landed, spawned)
    }

    #[test]
    fn females_with_males_spawn_and_without_them_do_not() {
        let (landed, spawned) = run([true; 3], 60.0);
        assert!(
            landed > 10 && spawned > 0,
            "landed {landed}, spawned {spawned}"
        );
        let (_, alone) = run([true, false, true], 60.0);
        assert_eq!(alone, 0);
    }

    /// A storm of taps, switches flicked and garbage restores for three minutes: everything stays bounded.
    #[test]
    fn a_storm_of_taps_and_garbage_restores_stays_bounded() {
        let mut b = Beach::new(3);
        let mut s = School::new();
        let dt = 1.0 / 60.0;
        let junk = [
            "",
            "x",
            "NaN NaN NaN",
            "1e39 -1e39 7",
            "-5 999999 3 2 1",
            "\u{0}\u{1}\u{2}",
        ];
        for k in 0..(180.0 / dt) as usize {
            let up = b.rand() * 8.0 - 1.0;
            b.send(up);
            if k % 97 == 0 {
                b.restore(junk[(k / 97) % junk.len()]);
            }
            if k % 211 == 0 {
                let i = (k / 211) % 3;
                b.on[i] = !b.on[i];
            }
            let mut land = Vec::new();
            for w in &mut b.waves {
                if w.ashore && w.t > 0.35 && !w.landed {
                    w.landed = true;
                    land.push(w.fish);
                }
            }
            for n in land {
                s.land(&mut b, n, 1.5);
            }
            s.step(&mut b, dt);
            s.events.clear();
            assert!(b.waves.len() <= 8 && s.fish.len() <= MAX_FISH && s.nests.len() <= MAX_NESTS);
            assert!(s.specks.len() <= MAX_SPECKS && s.sparkles.len() <= 64);
            assert!(s.fish.iter().all(|f| f.x.is_finite() && f.up.is_finite()));
            assert!(b.tide_reach().is_finite());
        }
    }
}
