//! The hunt at Schroda Dam, in metres and seconds: barn swallows skimming the lake to drink, and one African
//! tigerfish under them. The water's surface is y = 0, up is up, x runs along the shore.
//!
//! What the fish does is what O'Brien, Jacobs, Evans and Smit filmed there (J. Fish Biol. 84, 2014): it takes
//! swallows in flight either from a chase just under the surface, which works about once in seven, or by a
//! strike up from deeper water, about one in three, because the bird never sees it coming. A leap here is a
//! throw: the fish leaves where it lies on the arc whose top is where you touched, under gravity, so a
//! swallow has to be led. The swallows drink on the wing, skimming down to the surface (that is when they can
//! be reached); each pass is a curve the bird keeps to, so where it will be is a function of time, which is
//! what the fish (and the reader's lead, and the attract mode's fish) aims at. A leap spends the fish: after a
//! miss it dives back to its lie to get its wind before it can strike again, and the flop frightens the
//! swallows near it, so a wasted leap costs a strike and mashing doesn't pay (`thumbs.rs`).

use crate::rng::Rng;

/// Gravity (m/s²).
pub const G: f64 = 9.8;
/// The highest a leap reaches above the water: "as far as three feet" (m).
pub const REACH: f64 = 1.0;
/// Where the fish lies to strike from the deep, and to chase at the surface (m below the water).
pub const DEEP: f64 = 0.95;
pub const SHALLOW: f64 = 0.1;
/// The fish: from its eye to its tail (m); its mouth is a little ahead of its middle along its heading.
pub const LENGTH: f64 = 0.62;
/// How near the mouth must pass a swallow to take it (m): generous, as a finger is.
pub const BITE: f64 = 0.2;
/// How far from a swallow's path a touch may land and still be steered onto it (m).
pub const ASSIST: f64 = 0.45;
/// A round: from the sun high to the sun on the hills (s).
pub const ROUND: f64 = 40.0;
/// The most swallows at once.
pub const MOST: usize = 6;
/// A leap spends the fish: after a miss it dives back to its lie and must get its wind there before it can
/// strike again (s); after a catch, a short rest while it swallows. So a wasted leap costs a strike.
pub const SPENT: f64 = 1.3;
pub const FED: f64 = 0.35;
/// How far round a belly flop the swallows take fright and pull up (m).
pub const FRIGHT: f64 = 1.1;

/// The rules, as the reader's switches.
pub const RULES: [&str; 2] = ["Strike from deep water", "Swallows drink on the wing"];
pub const DEEP_STRIKE: usize = 0;
pub const DRINK: usize = 1;

/// One swallow's pass over the water: in from one side, down to the surface to drink (once or twice),
/// up and away out of the other. Its position is a function of its own clock.
#[derive(Clone, Copy, Debug)]
pub struct Pass {
    /// +1 flying right, -1 left
    pub dir: f64,
    pub x0: f64,
    pub speed: f64,
    /// the height it keeps between drinks (m)
    pub high: f64,
    /// where it drinks, and how long a dip is (m along the water)
    pub dips: [f64; 2],
    pub ndips: usize,
    pub width: f64,
    /// a weave in its line: height (m), rate (rad/s), phase
    pub weave: [f64; 3],
}

impl Pass {
    /// Where it is `s` seconds into the pass, not counting a flare (m).
    pub fn at(&self, s: f64, drink: bool) -> [f64; 2] {
        let x = self.x0 + self.dir * self.speed * s;
        let high = if drink { self.high } else { 3.2 };
        let mut down = 0.0f64;
        if drink {
            for &d in &self.dips[..self.ndips] {
                let u = (x - d) / self.width;
                down = down.max((-u * u).exp());
            }
        }
        let low = 0.035;
        let wv = self.weave[0] * (self.weave[1] * s + self.weave[2]).sin() * (1.0 - down);
        [x, (high - (high - low) * down + wv).max(low)]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Swallow {
    pub pass: Pass,
    /// seconds into its pass
    pub s: f64,
    /// how far it has pulled up from a fish it saw (m), and how hard it is pulling now
    pub flare: f64,
    pub alarm: f64,
    /// wingbeats: a phase in turns
    pub beat: f64,
    /// where it is now and was a moment ago (m)
    pub p: [f64; 2],
    pub last: [f64; 2],
    /// it touched the water on this dip already (one ripple a dip)
    pub wet: bool,
    /// a loop the loop over a fish that missed it: how far round (0..1), or none
    pub looping: Option<f64>,
}

impl Swallow {
    fn where_at(&self, s: f64, drink: bool) -> [f64; 2] {
        let p = self.pass.at(s, drink);
        [p[0], p[1] + self.flare]
    }
    /// Where it will be `dt` seconds from now, if it keeps its line.
    pub fn ahead(&self, dt: f64, drink: bool) -> [f64; 2] {
        self.where_at(self.s + dt, drink)
    }
    pub fn heading(&self) -> f64 {
        self.pass.dir
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fish {
    /// lying in wait, heading -1 or +1
    Lurk,
    /// in the air (or rising to it): thrown
    Leap { caught: bool },
    /// back in, sinking to its depth
    Sink,
}

/// What happened this step, for the sound, the haptics and the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// the fish left its lie (how high it means to go, m)
    Leap { high: f64, x: f64 },
    /// it broke the surface going up
    Breach { x: f64 },
    /// a swallow taken (how many in a row now)
    Catch { x: f64, y: f64, streak: u32 },
    /// it fell back in with nothing (the swallow it went for, if any, jinked away)
    Miss { x: f64 },
    /// back in with a swallow
    Home { x: f64 },
    /// a swallow touched the surface to drink
    Sip { x: f64 },
    /// a swallow saw the fish and pulled up
    Flare { x: f64 },
    /// the jaws shut on nothing at the top of a leap (where the mouth was)
    Snap { x: f64, y: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub age: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    pub x: f64,
    pub age: f64,
    pub size: f64,
    /// a belly flop's rings spreading on the surface, not a clean entry's
    pub rings: bool,
}

pub struct Hunt {
    pub swallows: Vec<Swallow>,
    pub fish: Fish,
    pub p: [f64; 2],
    pub v: [f64; 2],
    /// which way it faces (-1, +1) while it lies, and its body's angle in the air (rad)
    pub face: f64,
    pub angle: f64,
    /// where it means to lie (x)
    pub aim_x: f64,
    pub streak: u32,
    pub drops: Vec<Drop>,
    pub ripples: Vec<Ripple>,
    pub events: Vec<Event>,
    pub on: [bool; 2],
    /// how far into the round (0..1): faster, more and weaving swallows
    pub hard: f64,
    /// half the water's width in view (m)
    pub half: f64,
    /// how long since the fish was back in (s)
    pub since: f64,
    /// a swallow-in-mouth's beat, for the drawing
    pub held: f64,
    /// its wind still to get back at its lie before it can leap again (s)
    pub rest: f64,
    /// that rest is a miss's: it must be got back down at the lie
    pub winded: bool,
    rng: Rng,
    /// until the next swallow comes in (s)
    next: f64,
}

impl Hunt {
    pub fn new(seed: u64) -> Hunt {
        let mut h = Hunt {
            swallows: Vec::with_capacity(MOST),
            fish: Fish::Lurk,
            p: [0.0, -DEEP],
            v: [0.0, 0.0],
            face: 1.0,
            angle: 0.0,
            aim_x: 0.0,
            streak: 0,
            drops: Vec::with_capacity(96),
            ripples: Vec::with_capacity(24),
            events: Vec::with_capacity(16),
            on: [true; 2],
            hard: 0.0,
            half: 2.1,
            since: 1.0,
            held: 0.0,
            rest: 0.0,
            winded: false,
            rng: Rng::new(seed),
            next: 0.0,
        };
        // it opens with swallows already over the water
        for k in 0..3 {
            h.spawn();
            if let Some(s) = h.swallows.last_mut() {
                s.s += 0.5 + k as f64 * 0.9;
            }
        }
        h
    }

    /// The depth it lies at, as the rule says.
    pub fn lie(&self) -> f64 {
        if self.on[DEEP_STRIKE] {
            DEEP
        } else {
            SHALLOW
        }
    }

    fn wanted(&self) -> usize {
        (2.0 + self.hard * 3.2).round() as usize
    }

    fn spawn(&mut self) {
        if self.swallows.len() >= MOST {
            return;
        }
        let r = &mut self.rng;
        let dir = if r.unit() < 0.5 { 1.0 } else { -1.0 };
        let edge = self.half + 0.6;
        let speed = (1.5 + 1.3 * self.hard) * (0.85 + 0.3 * r.unit());
        let ndips = if r.unit() < 0.35 + 0.3 * self.hard {
            2
        } else {
            1
        };
        let a = r.signed() * self.half * 0.55;
        let b = a + dir * (0.6 + 0.4 * r.unit());
        let dips = [a, b.clamp(-self.half * 0.8, self.half * 0.8)];
        let pass = Pass {
            dir,
            x0: -dir * edge,
            speed,
            high: 0.9 + 0.8 * r.unit(),
            dips,
            ndips,
            // shorter dips as the evening goes: a narrower window to strike in
            width: (0.55 - 0.22 * self.hard) * (0.85 + 0.3 * r.unit()),
            weave: [
                0.08 + 0.18 * self.hard * r.unit(),
                3.0 + 4.0 * r.unit(),
                r.unit() * 6.3,
            ],
        };
        let p = pass.at(0.0, self.on[DRINK]);
        self.swallows.push(Swallow {
            pass,
            s: 0.0,
            flare: 0.0,
            alarm: 0.0,
            beat: r.unit(),
            p,
            last: p,
            wet: false,
            looping: None,
        });
    }

    /// The fish leaves its lie on the arc whose top is `at` (m), if it is lying in wait.
    pub fn leap(&mut self, at: [f64; 2], assist: bool) -> bool {
        if !self.ready() {
            self.aim_x = at[0].clamp(-self.half, self.half);
            return false;
        }
        let mut top = [at[0], at[1].clamp(0.3, REACH)];
        if assist {
            if let Some(q) = self.steer(top) {
                top = q;
            }
        }
        let (v, _) = throw(self.p, top);
        self.v = v;
        self.fish = Fish::Leap { caught: false };
        self.events.push(Event::Leap {
            high: top[1],
            x: self.p[0],
        });
        true
    }

    /// Whether it can leap now: lying (or near enough to its depth again) with its wind back.
    pub fn ready(&self) -> bool {
        self.rest <= 0.0
            && match self.fish {
                Fish::Lurk => true,
                Fish::Sink => self.p[1] < -0.55 * self.lie() && self.since > 0.15,
                Fish::Leap { .. } => false,
            }
    }

    /// A touch's top moved onto the nearest swallow it could meet, if one passes close (m).
    fn steer(&self, top: [f64; 2]) -> Option<[f64; 2]> {
        let (_, t) = throw(self.p, top);
        let mut best: Option<([f64; 2], f64)> = None;
        for s in &self.swallows {
            let q = s.ahead(t, self.on[DRINK]);
            let d = ((q[0] - top[0]).powi(2) + (q[1] - top[1]).powi(2)).sqrt();
            if d < ASSIST && q[1] <= REACH + 0.05 && best.is_none_or(|b| d < b.1) {
                best = Some((q, d));
            }
        }
        // a real fish corrects in flight: meet it most of the way
        best.map(|(q, _)| {
            let k = 0.7;
            [
                top[0] + (q[0] - top[0]) * k,
                (top[1] + (q[1] - top[1]) * k).clamp(0.2, REACH),
            ]
        })
    }

    /// Where the fish should aim now to meet a swallow, if any can be met (the attract mode's fish).
    pub fn intercept(&self) -> Option<[f64; 2]> {
        self.meet(0.06)
    }

    /// The spot where a leap now would come nearest to meeting a swallow on time, if within `slack` (s).
    pub fn meet(&self, slack: f64) -> Option<[f64; 2]> {
        let mut best: Option<([f64; 2], f64)> = None;
        for s in &self.swallows {
            for k in 0..14 {
                let t = 0.3 + k as f64 * 0.05;
                let q = s.ahead(t, self.on[DRINK]);
                if q[1] > REACH || q[0].abs() > self.half * 0.95 {
                    continue;
                }
                let (_, tt) = throw(self.p, [q[0], q[1].max(0.3)]);
                let err = (tt - t).abs();
                let dx = (q[0] - self.p[0]).abs();
                if err < slack && dx < 2.2 && best.is_none_or(|b| err < b.1) {
                    best = Some((q, err));
                }
            }
        }
        best.map(|b| b.0)
    }

    /// One step of `dt` seconds.
    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.05);
        let drink = self.on[DRINK];
        self.since += dt;
        self.held += dt;
        // the swallows
        let mouth = self.mouth();
        let fish_seen = !self.on[DEEP_STRIKE] && self.p[1] > -0.25;
        for i in 0..self.swallows.len() {
            let s = &mut self.swallows[i];
            s.s += dt;
            s.beat += dt * if s.p[1] < 0.2 { 4.0 } else { 6.5 };
            // a fish at the surface is seen: a low swallow over it pulls up
            let near = (s.p[0] - self.p[0]).abs() < 0.9 && s.p[1] < 0.8;
            if fish_seen && near && s.alarm == 0.0 {
                s.alarm = 1.0;
                self.events.push(Event::Flare { x: s.p[0] });
            }
            if s.alarm > 0.0 {
                s.flare = (s.flare + dt * 3.2).min(0.9);
                s.alarm = (s.alarm - dt * 0.8).max(0.0);
            } else {
                s.flare = (s.flare - dt * 0.6).max(0.0);
            }
            s.last = s.p;
            s.p = s.where_at(s.s, drink);
            if let Some(k) = s.looping {
                // round it goes, and on along its line, as the cartoon has it
                let a = k * std::f64::consts::TAU;
                let r = 0.16;
                s.p[0] += s.pass.dir * r * a.sin();
                s.p[1] += r * (1.0 - a.cos());
                let k = k + dt / 0.7;
                s.looping = (k < 1.0).then_some(k);
            }
            if s.p[1] < 0.06 && !s.wet {
                s.wet = true;
                self.events.push(Event::Sip { x: s.p[0] });
                if self.ripples.len() < 24 {
                    self.ripples.push(Ripple {
                        x: s.p[0],
                        age: 0.0,
                        size: 0.5,
                        rings: false,
                    });
                }
            } else if s.p[1] > 0.25 {
                s.wet = false;
            }
        }
        self.swallows
            .retain(|s| (s.p[0] - s.pass.x0).abs() < 2.0 * (self.half + 0.6) + 0.2);
        self.next -= dt;
        if self.swallows.len() < self.wanted() && self.next <= 0.0 {
            self.spawn();
            self.next = 0.5 + self.rng.unit() * (1.6 - self.hard);
        }
        self.run_fish(dt, mouth);
        self.run_water(dt);
    }

    /// The fish's mouth (m): ahead of its middle along its body.
    pub fn mouth(&self) -> [f64; 2] {
        let a = self.body_angle();
        let k = LENGTH * 0.42;
        [self.p[0] + a.cos() * k, self.p[1] + a.sin() * k]
    }

    /// The body's angle on the page (rad, 0 facing right, PI facing left).
    pub fn body_angle(&self) -> f64 {
        match self.fish {
            Fish::Lurk => {
                if self.face > 0.0 {
                    0.0
                } else {
                    std::f64::consts::PI
                }
            }
            _ => self.angle,
        }
    }

    fn run_fish(&mut self, dt: f64, mouth0: [f64; 2]) {
        let lie = self.lie();
        if self.fish == Fish::Lurk || !self.winded {
            // (after a miss its wind comes back only once it is down at its lie again)
            self.rest = (self.rest - dt).max(0.0);
        }
        match self.fish {
            Fish::Lurk | Fish::Sink => {
                // swim to where it means to lie, at its depth
                let dx = self.aim_x - self.p[0];
                let vx = dx.clamp(-1.0, 1.0) * 2.2;
                self.v[0] += (vx - self.v[0]) * (dt * 5.0).min(1.0);
                let vy = (-lie - self.p[1]) * 3.0;
                self.v[1] += (vy - self.v[1]) * (dt * 4.0).min(1.0);
                self.p[0] += self.v[0] * dt;
                self.p[1] += self.v[1] * dt;
                if self.v[0].abs() > 0.15 {
                    self.face = self.v[0].signum();
                }
                if let Fish::Sink = self.fish {
                    // turning back down, nose round
                    let want = if self.face > 0.0 {
                        0.0
                    } else {
                        std::f64::consts::PI
                    };
                    self.angle += wrap(want - self.angle) * (dt * 6.0).min(1.0);
                    if (self.p[1] + lie).abs() < 0.08 {
                        self.fish = Fish::Lurk;
                    }
                }
            }
            Fish::Leap { caught } => {
                let was = self.p;
                self.v[1] -= G * dt;
                self.p[0] += self.v[0] * dt;
                self.p[1] += self.v[1] * dt;
                self.face = if self.v[0] >= 0.0 { 1.0 } else { -1.0 };
                if !caught && self.v[1] < 0.0 {
                    if was[1] >= 0.0 && self.v[1] + G * dt >= 0.0 {
                        // the top of the leap with nothing in its mouth: the jaws shut on air
                        let m = self.mouth();
                        self.events.push(Event::Snap { x: m[0], y: m[1] });
                    }
                    // and it comes down flat on its side, a belly flop
                    let flat = if self.face > 0.0 {
                        0.0
                    } else {
                        std::f64::consts::PI
                    };
                    self.angle += wrap(flat - self.angle) * (dt * 9.0).min(1.0);
                } else {
                    self.angle = self.v[1].atan2(self.v[0]);
                }
                if was[1] < 0.0 && self.p[1] >= 0.0 {
                    self.events.push(Event::Breach { x: self.p[0] });
                    self.splash(self.p[0], 0.6, 8, false);
                }
                if !caught {
                    self.bite(mouth0);
                }
                if self.p[1] < 0.0 && self.v[1] < 0.0 && was[1] >= 0.0 {
                    let caught = matches!(self.fish, Fish::Leap { caught: true });
                    let x = self.p[0];
                    if caught {
                        self.events.push(Event::Home { x });
                        self.rest = FED;
                        self.winded = false;
                    } else {
                        self.streak = 0;
                        self.events.push(Event::Miss { x });
                        self.rest = SPENT;
                        self.winded = true;
                        self.tease(x);
                        self.fright(x);
                    }
                    if caught {
                        // in clean, head first, with its bird
                        self.splash(x, 0.7, 7, false);
                    } else {
                        self.splash(x, 1.3, 18, true);
                    }
                    self.fish = Fish::Sink;
                    self.since = 0.0;
                    self.aim_x = x.clamp(-self.half * 0.9, self.half * 0.9);
                    self.v = [self.v[0] * 0.3, self.v[1] * 0.4];
                }
            }
        }
        let edge = (self.half - 0.3).max(0.2);
        self.p[0] = self.p[0].clamp(-edge, edge);
        self.aim_x = self.aim_x.clamp(-edge, edge);
    }

    /// Whether the mouth, swept from `from` to where it is now, passed within a bite of a swallow.
    fn bite(&mut self, from: [f64; 2]) {
        if self.p[1] < -0.05 {
            return;
        }
        let to = self.mouth();
        let mut hit = None;
        for (i, s) in self.swallows.iter().enumerate() {
            // both moved this step: test four moments along it
            for k in 0..=4 {
                let u = k as f64 / 4.0;
                let m = [
                    from[0] + (to[0] - from[0]) * u,
                    from[1] + (to[1] - from[1]) * u,
                ];
                let q = [
                    s.last[0] + (s.p[0] - s.last[0]) * u,
                    s.last[1] + (s.p[1] - s.last[1]) * u,
                ];
                if (m[0] - q[0]).powi(2) + (m[1] - q[1]).powi(2) < BITE * BITE {
                    hit = Some(i);
                    break;
                }
            }
            if hit.is_some() {
                break;
            }
        }
        if let Some(i) = hit {
            let s = self.swallows.swap_remove(i);
            self.streak += 1;
            self.held = 0.0;
            self.fish = Fish::Leap { caught: true };
            self.events.push(Event::Catch {
                x: s.p[0],
                y: s.p[1],
                streak: self.streak,
            });
            // feathers: a few drops of ink of their own
            for _ in 0..5 {
                if self.drops.len() < 96 {
                    let a = self.rng.unit() * std::f64::consts::TAU;
                    self.drops.push(Drop {
                        p: s.p,
                        v: [a.cos() * 1.2, a.sin() * 1.2 + 0.8],
                        age: -1.0,
                    });
                }
            }
        }
    }

    /// A missed swallow nearby loops the loop over the fish.
    fn tease(&mut self, x: f64) {
        let near = self
            .swallows
            .iter_mut()
            .filter(|s| s.looping.is_none() && (s.p[0] - x).abs() < 0.9 && s.p[1] < 1.2)
            .min_by(|a, b| (a.p[0] - x).abs().total_cmp(&(b.p[0] - x).abs()));
        if let Some(s) = near {
            s.looping = Some(0.0);
        }
    }

    /// A belly flop's noise: the swallows low over the water near it pull up and keep away a while.
    fn fright(&mut self, x: f64) {
        for s in &mut self.swallows {
            if s.looping.is_none() && (s.p[0] - x).abs() < FRIGHT && s.p[1] < 1.2 && s.alarm == 0.0
            {
                s.alarm = 1.0;
                self.events.push(Event::Flare { x: s.p[0] });
            }
        }
    }

    fn splash(&mut self, x: f64, big: f64, n: usize, flat: bool) {
        // a flop throws its water out sideways and low; a clean entry up in a column
        let spread = if flat { 1.25 } else { 0.55 };
        // (a flop's water goes out low and short: spray on the surface, not ink thrown into the sky)
        let (s0, s1) = if flat { (1.2, 1.4) } else { (1.6, 2.4) };
        for _ in 0..n {
            if self.drops.len() >= 96 {
                break;
            }
            let a = std::f64::consts::FRAC_PI_2 + self.rng.signed() * spread;
            let sp = (s0 + s1 * self.rng.unit()) * big;
            self.drops.push(Drop {
                p: [x + self.rng.signed() * 0.12, 0.02],
                v: [a.cos() * sp, a.sin() * sp],
                age: 0.0,
            });
        }
        if self.ripples.len() < 24 {
            self.ripples.push(Ripple {
                x,
                age: 0.0,
                size: big,
                rings: flat,
            });
        }
    }

    fn run_water(&mut self, dt: f64) {
        for d in &mut self.drops {
            d.age += dt;
            d.v[1] -= G * dt * if d.age < 0.0 { 0.25 } else { 1.0 };
            d.p[0] += d.v[0] * dt;
            d.p[1] += d.v[1] * dt;
        }
        // (a drop is ink while it flies; a feather drifts until its age comes up from below zero)
        self.drops.retain(|d| d.p[1] > -0.02 && d.age < 2.0);
        for r in &mut self.ripples {
            r.age += dt;
        }
        self.ripples.retain(|r| r.age < 1.6);
    }

    /// Back to the start of a round's water: the fish at its lie, the swallows a new set.
    pub fn reset(&mut self) {
        self.swallows.clear();
        self.streak = 0;
        self.hard = 0.0;
        self.next = 0.0;
        self.rest = 0.0;
        for k in 0..2 {
            self.spawn();
            if let Some(s) = self.swallows.last_mut() {
                s.s += 0.3 + k as f64 * 0.8;
            }
        }
    }
}

/// The throw from `from` whose top is `top`: its velocity, and how long to the top (s).
pub fn throw(from: [f64; 2], top: [f64; 2]) -> ([f64; 2], f64) {
    let h = (top[1] - from[1]).max(0.05);
    let vy = (2.0 * G * h).sqrt();
    let t = vy / G;
    let vx = ((top[0] - from[0]) / t).clamp(-4.5, 4.5);
    ([vx, vy], t)
}

fn wrap(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    (a + std::f64::consts::PI).rem_euclid(t) - std::f64::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_throw_tops_out_where_it_was_aimed() {
        let from = [0.3, -DEEP];
        let top = [1.2, 0.8];
        let (v, t) = throw(from, top);
        let x = from[0] + v[0] * t;
        let y = from[1] + v[1] * t - 0.5 * G * t * t;
        assert!((x - top[0]).abs() < 1e-9 && (y - top[1]).abs() < 1e-9);
    }

    #[test]
    fn the_attract_fish_catches_some_and_misses_some() {
        let mut h = Hunt::new(3);
        let (mut catches, mut leaps) = (0, 0);
        let mut wait = 1.0;
        for _ in 0..(60.0 / 0.016) as usize {
            wait -= 0.016;
            if wait <= 0.0 && h.ready() {
                if let Some(q) = h.intercept() {
                    h.leap(q, true);
                    leaps += 1;
                    wait = 1.5;
                } else {
                    h.aim_x = h.swallows.first().map_or(0.0, |s| s.p[0]);
                }
            }
            h.run(0.016);
            catches += h
                .events
                .iter()
                .filter(|e| matches!(e, Event::Catch { .. }))
                .count();
            h.events.clear();
        }
        assert!(leaps > 10, "{leaps} leaps");
        assert!(catches > 2 && catches < leaps, "{catches} of {leaps}");
    }
}

#[cfg(test)]
#[path = "thumbs.rs"]
mod thumbs;
