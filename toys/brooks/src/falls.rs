//! What happens at the falls, in July (the National Park Service's account, SOURCES.md): sockeye come up
//! the Brooks River in their hundreds and the falls, 1.8 m high, stop most of them; they leap and leap,
//! and only some 6 to 7 in a hundred leaps clear it. The biggest bears take the best places: one stands on
//! the lip where the most fish jump and snaps them out of the air, another sits in the plunge pool (the
//! "jacuzzi") and ducks for fish that swim into it. Distances in cells (30 a metre), times in seconds.

use crate::board::{CHURN, FOOT, LIP, M};
use crate::canvas::{Rng, NX};

/// Gravity, in cells a second squared.
pub const G: f32 = 9.81 * M;
/// A leap as the eye reads it, not as a stopwatch would: the climb, the fish driving up through the
/// falling sheet with its tail, eased (the eye holds on a fish going up), and the fall back quick.
pub const RISE_G: f32 = 0.5 * G;
pub const FALL_G: f32 = 1.7 * G;
/// How long a fish that cleared is seen swimming on upstream (seconds).
pub const OVER: f32 = 1.2;
/// The share of leaps that clear the falls (Brooks River ranger's estimate: 6 to 7 in a hundred).
pub const CLEARS: f32 = 0.065;
/// Leaps a second across the view at the run's height (the ranger counted up to 300 a minute).
const RATE: f32 = 2.4;
const MOST_FISH: usize = 32;
const MOST_DROPS: usize = 160;

/// How long a bear chews a fish, and chews and swallows it (seconds).
pub const CHEWS: f32 = 1.5;
pub const EATS: f32 = 2.1;

/// The rules, each a switch.
pub const RULES: [&str; 2] = ["Most leaps fall short", "Bears hold the best places"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flight {
    /// in the air
    Air,
    /// over the lip, swimming on upstream (seconds since)
    Over(f32),
    /// in a bear's jaws
    Held,
    Gone,
}

#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub at: [f32; 2],
    pub v: [f32; 2],
    pub flight: Flight,
    pub clears: bool,
    /// where it left the water (it lands back there)
    pub from: f32,
    /// whether a bear has had its one try at it
    pub tried: bool,
    pub size: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Doing {
    Waiting,
    /// a lunge (seconds in), and whether it got the fish
    Snap(f32, bool),
    /// a fish in the jaws, then eating it
    Holding(f32),
    Eating(f32),
    /// the pool bear's head under water
    Dunking(f32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Where {
    Lip,
    Pool,
}

#[derive(Clone, Copy, Debug)]
pub struct Bear {
    pub place: Where,
    pub x: f32,
    /// where it means to be, and where it holds when at the falls
    pub aim: f32,
    pub home: f32,
    pub size: f32,
    pub doing: Doing,
    /// the head's lean (cells) toward what it watches, and how far it is lowered
    pub look: f32,
    pub dip: f32,
    /// the walk's swing
    pub stride: f32,
    pub timer: f32,
    /// where a lunge throws the head (its lean and its drop)
    pub lunge: [f32; 2],
}

impl Bear {
    /// Where its jaws are.
    pub fn mouth(&self) -> [f32; 2] {
        let s = self.size;
        match self.place {
            Where::Lip => [self.x - 27.0 * s + self.look, LIP - 12.0 * s + self.dip],
            Where::Pool => [self.x + self.look, CHURN - 6.0 - 5.0 * s + self.dip],
        }
    }
    pub fn at_falls(&self) -> bool {
        (self.x - self.home).abs() < 60.0 && (0.0..NX as f32).contains(&self.x)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub at: [f32; 2],
    pub v: [f32; 2],
    pub life: f32,
}

/// What was heard this step (for the sound): each leap's height 0..1 and place across -1..1.
#[derive(Clone, Copy, Debug)]
pub enum Heard {
    Leap(f32, f32),
    Splash(f32, f32),
    Clear(f32),
    Snap(f32, bool),
    Dunk(f32),
}

#[derive(Clone)]
pub struct Falls {
    pub fish: Vec<Fish>,
    pub bears: [Bear; 2],
    pub drops: Vec<Drop>,
    pub on: [bool; 2],
    pub heard: Vec<Heard>,
    /// where the clay was pushed this step (a fish landing, a bear going under or coming up), for the
    /// hand to push it there
    pub pushes: Vec<[f32; 2]>,
    rng: Rng,
    due: f32,
    pub t: f32,
    pub churn: f32,
    /// leaps, clears and catches so far
    pub leaps: u32,
    pub cleared: u32,
    pub caught: u32,
}

impl Default for Falls {
    fn default() -> Self {
        Self::new()
    }
}

fn pan(x: f32) -> f32 {
    (x / NX as f32 * 2.0 - 1.0).clamp(-1.0, 1.0)
}

impl Falls {
    pub fn new() -> Falls {
        let lip = Bear {
            place: Where::Lip,
            x: 150.0,
            aim: 150.0,
            home: 150.0,
            size: 1.7,
            doing: Doing::Waiting,
            look: 0.0,
            dip: 0.0,
            stride: 0.0,
            timer: 0.0,
            lunge: [0.0; 2],
        };
        let pool = Bear {
            place: Where::Pool,
            x: 56.0,
            aim: 56.0,
            home: 56.0,
            size: 1.45,
            doing: Doing::Waiting,
            look: 0.0,
            dip: 0.0,
            stride: 0.0,
            timer: 4.0,
            lunge: [0.0; 2],
        };
        let mut f = Falls {
            fish: Vec::with_capacity(MOST_FISH),
            bears: [lip, pool],
            drops: Vec::with_capacity(MOST_DROPS),
            on: [true, true],
            heard: Vec::with_capacity(32),
            pushes: Vec::with_capacity(16),
            rng: Rng::new(7),
            due: 0.25,
            t: 0.0,
            churn: 0.0,
            leaps: 0,
            cleared: 0,
            caught: 0,
        };
        // the opening: fish already in the air, one heading for the big bear's jaws
        f.leap_at(106.0, 2.15, Some(false));
        f.leap_at(80.0, 1.3, None);
        f.fish[1].at[1] -= 50.0;
        f.leap_at(200.0, 1.1, None);
        f
    }

    /// A fish leaves the water at `x`, meaning to rise `h` metres; `clears` forced or drawn by the rule.
    pub fn leap_at(&mut self, x: f32, h: f32, clears: Option<bool>) {
        if self.fish.len() >= MOST_FISH {
            return;
        }
        let x = x.clamp(4.0, NX as f32 - 4.0);
        let clears = clears.unwrap_or_else(|| !self.on[0] || self.rng.unit() < CLEARS);
        // a leap that clears rises past the lip (2.0 m and more); the rest fall short or hit the face
        let from = FOOT + 6.0 + self.rng.range(0.0, 12.0);
        // a leap that clears rises past the lip; the rest fall short or slide back off the face
        let h = if clears {
            h.max((from - LIP + 10.0) / M)
        } else {
            h
        };
        let vy = -(2.0 * RISE_G * h * M).sqrt();
        self.fish.push(Fish {
            at: [x, from],
            v: [self.rng.range(-20.0, 20.0), vy],
            flight: Flight::Air,
            clears,
            from,
            tried: false,
            size: self.rng.range(0.85, 1.15),
        });
        self.leaps += 1;
        self.churn = (self.churn + 0.15).min(1.0);
        self.splash([x, from], 5, 0.6);
        self.heard.push(Heard::Leap((h / 2.3).min(1.0), pan(x)));
    }

    fn splash(&mut self, at: [f32; 2], n: usize, up: f32) {
        for _ in 0..n {
            if self.drops.len() >= MOST_DROPS {
                return;
            }
            let a = self.rng.range(-2.6, -0.5);
            let s = self.rng.range(60.0, 160.0) * up;
            self.drops.push(Drop {
                at,
                v: [a.cos() * s, a.sin() * s],
                life: self.rng.range(0.25, 0.6),
            });
        }
    }

    /// Where the most fish jump: under the falls' strongest pour, where the big bear stands.
    fn pick_x(&mut self) -> f32 {
        if self.rng.unit() < 0.45 {
            self.bears[0].home - 27.0 * self.bears[0].size + self.rng.range(-30.0, 30.0)
        } else {
            self.rng.range(6.0, NX as f32 - 6.0)
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        self.churn *= (-dt * 1.5).exp();
        // the run comes in pulses of fish
        let pulse = 0.6 + 0.4 * (self.t * 0.23).sin() * (self.t * 0.071 + 1.0).sin().abs();
        self.due -= dt * RATE * pulse;
        if self.due <= 0.0 {
            self.due += self.rng.range(0.4, 1.6);
            let x = self.pick_x();
            let h = self.rng.range(0.8, 2.1);
            self.leap_at(x, h, None);
        }
        self.fly(dt);
        for b in 0..2 {
            self.bear(b, dt);
        }
        for d in &mut self.drops {
            d.v[1] += G * dt;
            d.at[0] += d.v[0] * dt;
            d.at[1] += d.v[1] * dt;
            d.life -= dt;
        }
        // a drop is gone once it falls back into the pool
        self.drops
            .retain(|d| d.life > 0.0 && !(d.v[1] > 0.0 && d.at[1] > CHURN + 2.0));
        self.fish.retain(|f| f.flight != Flight::Gone);
    }

    fn fly(&mut self, dt: f32) {
        let mut landed = Vec::new();
        for i in 0..self.fish.len() {
            let f = &mut self.fish[i];
            match f.flight {
                Flight::Air => {
                    f.v[1] += if f.v[1] < 0.0 { RISE_G } else { FALL_G } * dt;
                    f.at[0] += f.v[0] * dt;
                    f.at[1] += f.v[1] * dt;
                    if f.clears && f.at[1] < LIP - 2.0 && f.v[1] > -60.0 {
                        f.flight = Flight::Over(0.0);
                        self.cleared += 1;
                        self.heard.push(Heard::Clear(pan(f.at[0])));
                    } else if f.v[1] > 0.0 && f.at[1] >= f.from {
                        f.flight = Flight::Gone;
                        landed.push(f.at);
                    } else if !f.clears && f.at[1] < LIP + 2.0 && f.v[1] > 0.0 {
                        // a leap that reached the lip without the speed to get over: it slides back down
                        f.v[1] = f.v[1].max(40.0);
                    }
                }
                Flight::Over(s) => {
                    let s = s + dt;
                    // on up into the slack water, fanning out as each finds its own way
                    f.at[1] -= 38.0 * dt;
                    f.at[0] += f.v[0].signum() * 14.0 * dt;
                    f.flight = if s > OVER {
                        Flight::Gone
                    } else {
                        Flight::Over(s)
                    };
                }
                _ => {}
            }
        }
        for at in landed {
            self.splash(at, 9, 1.0);
            if self.pushes.len() < 16 {
                self.pushes.push(at);
            }
            self.churn = (self.churn + 0.2).min(1.0);
            self.heard.push(Heard::Splash(0.5, pan(at[0])));
        }
        self.catch();
    }

    /// The lip bear's one try at each fish that comes within its reach.
    fn catch(&mut self) {
        let b = self.bears[0];
        if b.doing != Doing::Waiting || !b.at_falls() {
            return;
        }
        let m = b.mouth();
        let reach = 14.0 * b.size;
        for i in 0..self.fish.len() {
            let f = self.fish[i];
            if f.flight != Flight::Air || f.tried {
                continue;
            }
            let d = (f.at[0] - m[0]).hypot(f.at[1] - m[1]);
            if d < reach {
                self.fish[i].tried = true;
                // the opening's first fish is caught; after that, about half
                let got = self.caught == 0 && self.leaps <= 4 || self.rng.unit() < 0.5;
                if got {
                    self.fish[i].flight = Flight::Held;
                    self.caught += 1;
                }
                self.bears[0].doing = Doing::Snap(0.0, got);
                // the head thrown at the fish
                self.bears[0].lunge = [
                    (b.look + f.at[0] - m[0]).clamp(-18.0, 18.0),
                    (b.dip + f.at[1] - m[1]).clamp(-10.0, 18.0),
                ];
                self.heard.push(Heard::Snap(pan(m[0]), got));
                return;
            }
        }
    }

    fn walk(b: &mut Bear, dt: f32) {
        let gap = b.aim - b.x;
        if gap.abs() > 0.5 {
            let step = gap.signum() * (55.0 * dt).min(gap.abs());
            b.x += step;
            b.stride += step.abs() * 0.12;
        }
    }

    fn bear(&mut self, i: usize, dt: f32) {
        let on = self.on[1];
        let mut b = self.bears[i];
        b.aim = if on {
            b.home
        } else if b.place == Where::Lip {
            300.0
        } else {
            -60.0
        };
        Self::walk(&mut b, dt);
        let watching = self.watch(&b);
        b.doing = match b.doing {
            Doing::Waiting => {
                b.look += (watching - b.look) * (dt * 4.0).min(1.0);
                b.dip += (0.0 - b.dip) * (dt * 4.0).min(1.0);
                b.timer -= dt;
                if b.place == Where::Pool && b.timer < 0.0 && b.at_falls() {
                    self.heard.push(Heard::Dunk(pan(b.x)));
                    self.churn = (self.churn + 0.4).min(1.0);
                    Doing::Dunking(0.0)
                } else {
                    Doing::Waiting
                }
            }
            Doing::Snap(s, got) => {
                let s = s + dt;
                let k = (dt * 30.0).min(1.0);
                b.look += (b.lunge[0] - b.look) * k;
                b.dip += (b.lunge[1] - b.dip) * k;
                if s < 0.3 {
                    Doing::Snap(s, got)
                } else if got {
                    Doing::Holding(0.0)
                } else {
                    Doing::Waiting
                }
            }
            Doing::Holding(s) => {
                // the head comes up with the fish thrashing in its jaws
                b.dip += (-5.0 - b.dip) * (dt * 6.0).min(1.0);
                b.look += (0.0 - b.look) * (dt * 3.0).min(1.0);
                if s < 0.6 {
                    Doing::Holding(s + dt)
                } else {
                    Doing::Eating(0.0)
                }
            }
            Doing::Eating(s) => {
                // three chews, the head bobbing, then the head thrown up to swallow
                b.dip = if s < CHEWS {
                    3.0 + 6.0 * (s * std::f32::consts::PI / (CHEWS / 3.0)).sin().abs()
                } else {
                    -7.0 * ((s - CHEWS) / (EATS - CHEWS) * std::f32::consts::PI).sin()
                };
                if s < EATS {
                    Doing::Eating(s + dt)
                } else {
                    self.drop_held(i);
                    b.timer = self.rng.range(3.0, 8.0);
                    Doing::Waiting
                }
            }
            Doing::Dunking(s) => self.dunk(i, &mut b, s, dt),
        };
        self.bears[i] = b;
    }

    /// The pool bear under the water a moment, coming up with a fish about half the time.
    fn dunk(&mut self, i: usize, b: &mut Bear, s: f32, dt: f32) -> Doing {
        b.dip = 26.0 * (s / 0.3).min(1.0) * (1.0 - ((s - 1.0) / 0.3).clamp(0.0, 1.0));
        // the water thrown up as it goes under and as it comes up, and boiling up while it is down
        let at = [b.x + b.look, CHURN - 8.0];
        if s > 0.15 && s < 1.0 && self.rng.unit() < dt * 9.0 {
            let to = [at[0] + self.rng.range(-18.0, 18.0), at[1]];
            self.splash(to, 3, 0.55);
        }
        if (s < 0.12 && s + dt >= 0.12) || (s < 1.05 && s + dt >= 1.05) {
            self.splash(at, 16, 1.2);
            if self.pushes.len() < 16 {
                self.pushes.push(at);
            }
        }
        if s < 1.3 {
            Doing::Dunking(s + dt)
        } else if self.rng.unit() < 0.55 {
            self.caught += 1;
            self.hold_new(i);
            self.heard.push(Heard::Snap(pan(b.x), true));
            Doing::Holding(0.0)
        } else {
            b.timer = self.rng.range(4.0, 10.0);
            Doing::Waiting
        }
    }

    /// Where the bear's head leans: toward the nearest fish in the air near it.
    fn watch(&self, b: &Bear) -> f32 {
        let m = b.mouth();
        self.fish
            .iter()
            .filter(|f| f.flight == Flight::Air && (f.at[0] - m[0]).abs() < 50.0)
            .map(|f| (f.at[0] - b.x).clamp(-10.0, 10.0))
            .next()
            .unwrap_or(0.0)
    }

    /// The fish the pool bear brings up.
    fn hold_new(&mut self, i: usize) {
        let m = self.bears[i].mouth();
        if self.fish.len() >= MOST_FISH {
            self.fish.remove(0);
        }
        self.fish.push(Fish {
            at: m,
            v: [0.0, 0.0],
            flight: Flight::Held,
            clears: false,
            from: m[1],
            tried: true,
            size: 1.0,
        });
        self.bears[i].doing = Doing::Holding(0.0);
    }

    /// The fish in bear `i`'s jaws, if any: the held one nearest its mouth.
    pub fn held(&self, i: usize) -> Option<usize> {
        let m = self.bears[i].mouth();
        self.fish
            .iter()
            .enumerate()
            .filter(|(_, f)| f.flight == Flight::Held)
            .min_by(|a, b| {
                let da = (a.1.at[0] - m[0]).hypot(a.1.at[1] - m[1]);
                let db = (b.1.at[0] - m[0]).hypot(b.1.at[1] - m[1]);
                da.total_cmp(&db)
            })
            .map(|(k, _)| k)
    }

    fn drop_held(&mut self, i: usize) {
        if let Some(k) = self.held(i) {
            self.fish[k].flight = Flight::Gone;
        }
    }

    /// Held fish follow their bear's jaws, and get smaller as it eats.
    pub fn carry(&mut self) {
        for i in 0..2 {
            let doing = self.bears[i].doing;
            if matches!(doing, Doing::Holding(_) | Doing::Eating(_)) {
                let m = self.bears[i].mouth();
                if let Some(k) = self.held(i) {
                    self.fish[k].at = [m[0], m[1] + 3.0];
                    if let Doing::Eating(s) = doing {
                        let left = 1.0 - s / CHEWS;
                        if left <= 0.08 {
                            self.fish[k].flight = Flight::Gone;
                        } else {
                            self.fish[k].size = self.fish[k].size.min(left);
                        }
                    }
                }
            }
        }
    }
}
