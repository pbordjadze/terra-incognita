//! The chase: one flying fish off Speightstown, a dolphinfish under it and a frigatebird over it. All in
//! metres and seconds, x along the fish's way, y up from the still sea.
//!
//! What the fish does is what the real one does (SOURCES.md): it swims up to the surface and, with only the
//! long lower lobe of its tail in the water, sculls it fifty or more times a second to taxi faster and faster
//! on the surface, then lifts off and glides on its spread fins, losing speed. Low over the water it glides
//! better (the ground effect), and the wind off a wave's face lifts it. As it comes down it can drop its tail
//! in and taxi again to fly on, or fall back in. The dolphinfish follows it under the water and takes it
//! where it comes down; the frigatebird, which cannot settle on the sea, takes it in the air.
//!
//! The finger: held, the fish's tail is in the water (it taxis), or, in the air, it tips its fins to come
//! down; let go, it flies.

use crate::sea::Sea;

const G: f64 = 9.81;

/// The rules' switches, in order.
pub const RULES: [&str; 4] = [
    "Skim on the tail",
    "Waves lift it",
    "Frigatebird",
    "Dolphinfish",
];
pub const TAXI: usize = 0;
pub const LIFT: usize = 1;
pub const BIRD: usize = 2;
pub const MAHI: usize = 3;

/// Floats along the way, one every this many metres: the round's score in the world.
pub const FLOAT_EVERY: f64 = 25.0;

/// How near the top of the big swell (`Sea::crest`) a tail must drop in to fly on faster.
pub const CREST: f64 = 0.72;

/// How fast skimming spends the fish's vigour (a second), and flying and swimming give it back: held down
/// on its tail it is spent in under two seconds, and a glide restores most of it.
pub const VIGOUR_SKIM: f64 = 0.55;
pub const VIGOUR_FLY: f64 = 0.4;
pub const VIGOUR_SWIM: f64 = 0.08;

/// How much deeper than its striking depth the dolphinfish follows while the fish is in the air (m).
pub const MAHI_DEEP: f64 = 4.8;

/// How high the frigatebird rides the wind over the fish (m): under the pennants' line, in the picture.
pub const SOAR: f64 = 7.0;

/// With no dolphinfish to take it, a fish this long back in the water since it last flew (s) has dived
/// away, and the round is over (a fish that sculls and tires and sculls again without flying goes too).
pub const WET_END: f64 = 2.5;

/// How fast a fish without its taxi leaps clear of the water (m/s up): a hop about a third of a metre high.
pub const LEAP_VY: f64 = 3.8;

/// A small random stream, the same each run for a seed.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// under the surface, swimming
    Swim,
    /// on the surface, the tail sculling: `t` seconds of it, `most` it can keep up
    Taxi { t: f64, most: f64 },
    /// in the air
    Glide,
    /// taken
    Caught(By),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum By {
    Mahi,
    Bird,
}

/// What happened in a step, for the sound and the finger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// the tail goes in and starts sculling
    Taxi,
    /// off the water, at this speed (m/s)
    Launch {
        v: f64,
    },
    /// the tail dropped in and it taxis again; on a crest it gets more
    Again {
        crest: bool,
        chain: u32,
    },
    /// back into the sea
    Splash {
        v: f64,
    },
    /// held too long on its tail: it tires and drops in
    Tired,
    /// with no dolphinfish on, it stayed in the water and dived away: the round is over
    Dived,
    /// a float passed: the n-th
    Float {
        n: u32,
    },
    /// past the best float
    Best,
    /// the frigatebird folds its wings to stoop
    Fold,
    /// it stooped and missed
    Missed,
    /// the dolphinfish lunged and missed
    Lunge,
    Caught(By),
}

#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub state: State,
    /// the tail's beat, cycles (for the drawing and the sound)
    pub beat: f64,
    /// how far the fins are tipped down (0..1)
    pub tip: f64,
    /// seconds since it last came out of the water, or went in
    pub since: f64,
    /// its strength for sculling (0..1): skimming spends it, only flying gives it back (a real flying fish
    /// skims for a moment, not a run)
    pub vigour: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Mahi {
    pub x: f64,
    pub y: f64,
    pub v: f64,
    /// a lunge under way: seconds into it
    pub lunge: Option<f64>,
    /// the tail's beat, cycles
    pub beat: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wing {
    /// riding high on the wind, waiting
    Soar,
    /// wings folding: it has chosen its moment
    Fold { t: f64 },
    /// stooping from `from` to `to` over `dur` seconds
    Stoop {
        t: f64,
        dur: f64,
        from: [f64; 2],
        to: [f64; 2],
    },
    /// pulling up after a miss
    Climb { t: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub x: f64,
    pub y: f64,
    pub wing: Wing,
    /// seconds to its next stoop
    pub wait: f64,
    /// the wings' slow beat, cycles
    pub beat: f64,
}

/// What a splash is, for its drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// the tail touched and it flies on
    Touch,
    /// the tail dropped in on a crest: the spray bursts like a poster's star
    Crest,
    /// it came down without its tail and went in, head first
    Plop,
    /// it was taken, at `y` (m): the poster's burst of ink
    Catch,
    /// held too long on its tail, it tired and went in
    Tired,
}

/// A splash on the water (or, for a catch in the air, at its height), where the tail touched or the fish
/// went in.
#[derive(Clone, Copy, Debug)]
pub struct Splash {
    pub x: f64,
    pub y: f64,
    pub age: f64,
    pub mark: Mark,
}

pub struct Game {
    pub sea: Sea,
    pub fish: Fish,
    pub mahi: Mahi,
    pub bird: Bird,
    pub on: [bool; 4],
    pub t: f64,
    /// where this round began
    pub start: f64,
    /// the best a round has gone (m), kept, and the best as this round began (the mark it is played to)
    pub best: f64,
    pub mark: f64,
    /// relaunches in a row without going in
    pub chain: u32,
    /// floats passed this round
    pub floats: u32,
    pub passed_best: bool,
    /// whether this round is a reader's, so its distance can be the best (the fish playing by itself
    /// sets no mark)
    pub counts: bool,
    /// seconds since the round ended, once it has
    pub over: Option<f64>,
    pub events: Vec<Event>,
    pub splashes: Vec<Splash>,
    /// seconds the fish must wait in the water before its tail can taxi again
    rest: f64,
    /// seconds since the fish was last in the air (or the round began)
    wet: f64,
    rng: Rng,
}

pub const MAX_SPLASHES: usize = 24;

impl Game {
    pub fn new(seed: u64) -> Game {
        let mut g = Game {
            sea: Sea::default(),
            fish: Fish {
                x: 0.0,
                y: -0.5,
                vx: 8.0,
                vy: 0.0,
                state: State::Swim,
                beat: 0.0,
                tip: 0.0,
                since: 0.0,
                vigour: 1.0,
            },
            mahi: Mahi {
                x: -8.0,
                y: -1.3,
                v: 10.0,
                lunge: None,
                beat: 0.0,
            },
            bird: Bird {
                x: 12.0,
                y: SOAR,
                wing: Wing::Soar,
                wait: 5.0,
                beat: 0.0,
            },
            on: [true; 4],
            t: 0.0,
            start: 0.0,
            best: 0.0,
            mark: 0.0,
            chain: 0,
            floats: 0,
            passed_best: false,
            counts: false,
            over: None,
            events: Vec::with_capacity(16),
            splashes: Vec::with_capacity(MAX_SPLASHES),
            rest: 0.0,
            wet: 0.0,
            rng: Rng::new(seed),
        };
        g.reset();
        g
    }

    /// A new round from where the sea is now: the fish just under the surface, the dolphinfish behind it.
    pub fn reset(&mut self) {
        let x = self.fish.x;
        self.start = x;
        self.fish = Fish {
            x,
            y: self.sea.height(x, self.t) - 0.5,
            vx: 8.0,
            vy: 0.0,
            state: State::Swim,
            beat: 0.0,
            tip: 0.0,
            since: 0.0,
            vigour: 1.0,
        };
        self.mahi = Mahi {
            x: x - 9.0,
            y: -1.4,
            v: 9.0,
            lunge: None,
            beat: 0.0,
        };
        self.bird.x = x + 10.0;
        self.bird.y = SOAR;
        self.bird.wing = Wing::Soar;
        self.bird.wait = self.rng.range(5.5, 7.5);
        self.chain = 0;
        self.floats = 0;
        self.passed_best = false;
        self.mark = self.best;
        self.over = None;
        self.rest = 0.0;
        self.wet = 0.0;
        self.splashes.clear();
    }

    /// A reader takes the fish over mid-chase, as it is: the round's count starts from here.
    pub fn take_over(&mut self) {
        self.start = self.fish.x;
        self.floats = 0;
        self.chain = 0;
        self.passed_best = false;
        self.mark = self.best;
        self.counts = true;
        self.wet = 0.0;
    }

    /// How far this round has come (m).
    pub fn distance(&self) -> f64 {
        (self.fish.x - self.start).max(0.0)
    }

    /// The fish's height over the water under it.
    pub fn above(&self) -> f64 {
        self.fish.y - self.sea.height(self.fish.x, self.t)
    }

    /// Runs the world on by `dt` seconds with the finger `held` (or not).
    pub fn step(&mut self, dt: f64, held: bool) {
        let n = (dt / (1.0 / 240.0)).ceil().clamp(1.0, 64.0) as usize;
        let h = dt / n as f64;
        for _ in 0..n {
            self.tick(h, held);
        }
    }

    fn tick(&mut self, dt: f64, held: bool) {
        self.t += dt;
        let d = self.distance();
        // the swell builds as the chase goes on
        // (easing, so a round begun mid-sea doesn't jolt the waves)
        let size = 1.0 + (d / 700.0).min(0.6);
        self.sea.size += (size - self.sea.size) * (dt * 0.5).min(1.0);
        for s in &mut self.splashes {
            s.age += dt;
        }
        self.splashes.retain(|s| s.age < 2.5);
        if let Some(o) = self.over.as_mut() {
            *o += dt;
            self.caught_tick(dt);
            return;
        }
        self.fish_tick(dt, held);
        self.mahi_tick(dt);
        self.bird_tick(dt);
        self.score();
        self.wet = if self.fish.state == State::Glide {
            0.0
        } else {
            self.wet + dt
        };
        if !self.on[MAHI] && self.fish.state == State::Swim && self.wet > WET_END {
            // nothing under it to take it: it has dived away, and the round ends where it went in
            self.end();
            self.events.push(Event::Dived);
        }
    }

    fn splash(&mut self, mark: Mark) {
        if self.splashes.len() >= MAX_SPLASHES {
            self.splashes.remove(0);
        }
        self.splashes.push(Splash {
            x: self.fish.x,
            y: self.fish.y,
            age: 0.0,
            mark,
        });
    }

    fn fish_tick(&mut self, dt: f64, held: bool) {
        let surf = self.sea.height(self.fish.x, self.t);
        let f = &mut self.fish;
        f.since += dt;
        // the fins tip down while the finger is held in the air, and spread again when it lets go
        let want = if held && f.state == State::Glide {
            1.0
        } else {
            0.0
        };
        f.tip += (want - f.tip) * (dt * 12.0).min(1.0);
        match f.state {
            State::Swim => {
                f.vigour = (f.vigour + VIGOUR_SWIM * dt).min(1.0);
                f.vx += (8.0 - f.vx) * dt * 1.5;
                f.y += (surf - 0.45 - f.y) * (dt * 6.0).min(1.0);
                f.beat += dt * 6.0;
                self.rest -= dt;
                if held && self.rest <= 0.0 {
                    if self.on[TAXI] {
                        f.state = State::Taxi { t: 0.0, most: 1.5 };
                        f.since = 0.0;
                        self.events.push(Event::Taxi);
                    } else {
                        // without its taxi, it can only leap from its swimming speed: up through the
                        // surface and clear of it for a moment, a hop, not a flight
                        f.vx = 10.5;
                        f.y = surf;
                        self.launch();
                        self.fish.vy = LEAP_VY;
                    }
                }
            }
            State::Taxi { t, most } => {
                // the tail's lower lobe sculls 50 to 70 times a second, faster as it goes
                f.beat += dt * (50.0 + f.vx);
                // a tired tail sculls weakly: it can't get up to speed, and the dolphinfish is near
                f.vigour = (f.vigour - VIGOUR_SKIM * dt).max(0.0);
                let push = 0.25 + 0.75 * (f.vigour * 2.0).min(1.0);
                f.vx += 22.0 * push * dt * (1.0 - f.vx / 22.0).max(0.0);
                f.y = surf + 0.1;
                f.vy = 0.0;
                let t = t + dt;
                f.state = State::Taxi { t, most };
                if !held {
                    self.launch();
                } else if t > most || f.vigour <= 0.0 {
                    f.state = State::Swim;
                    f.vx *= 0.5;
                    f.since = 0.0;
                    // spent, it lies in the water a moment before it can scull again
                    self.rest = 0.35 + 0.6 * (1.0 - f.vigour);
                    self.chain = 0;
                    self.events.push(Event::Tired);
                    self.splash(Mark::Tired);
                }
            }
            State::Glide => self.glide(dt, held, surf),
            State::Caught(_) => {}
        }
        self.fish.x += self.fish.vx * dt;
    }

    fn launch(&mut self) {
        let f = &mut self.fish;
        // it rises at once: the faster the taxi, the steeper
        f.vy = 1.6 + 0.24 * (f.vx - 10.0).max(0.0);
        f.state = State::Glide;
        f.since = 0.0;
        f.y += 0.05;
        let v = f.vx;
        self.events.push(Event::Launch { v });
    }

    fn glide(&mut self, dt: f64, held: bool, surf: f64) {
        let lift_on = self.on[LIFT];
        let slope = self.sea.slope(self.fish.x, self.t);
        let crest = self.sea.crest(self.fish.x, self.t);
        let f = &mut self.fish;
        let h = f.y - surf;
        // lift goes as the square of speed: it holds its weight at about 15 m/s
        let mut lift = (f.vx / 15.0).powi(2);
        // just over the water it glides better: the ground effect
        if h < 0.8 {
            lift *= 1.0 + 0.14 * (1.0 - h / 0.8);
        }
        // fins tipped down, it comes down
        lift *= 1.0 - 0.95 * f.tip;
        // high up there is no more lift to be had
        lift = lift.min(1.0 + (6.0 - h).max(0.0) * 0.25);
        // (fins tipped, it falls more freely: it is diving for the water)
        let mut ay = G * (lift - 1.0) - 1.6 * (1.0 - 0.6 * f.tip) * f.vy;
        if lift_on && h < 1.8 {
            // the wind over the swell rises up the face of each wave that meets it
            ay += 11.0 * slope.max(0.0) * (1.0 - h / 1.8) * (1.0 - f.tip);
        }
        f.vy += ay * dt;
        f.y += f.vy * dt;
        // drag: from 18 m/s to about 11 in four seconds
        f.vx -= 0.0085 * f.vx * f.vx * dt * (1.0 + 0.3 * f.tip);
        f.beat += dt * 2.0;
        f.vigour = (f.vigour + VIGOUR_FLY * dt).min(1.0);
        let h = f.y - surf;
        if h <= 0.05 && f.vy <= 0.0 && f.since > 0.12 {
            if held && self.on[TAXI] {
                let crest = crest > CREST;
                f.state = State::Taxi { t: 0.0, most: 0.85 };
                f.y = surf + 0.1;
                f.vy = 0.0;
                if crest {
                    f.vx += 2.5;
                }
                f.since = 0.0;
                self.chain += 1;
                let chain = self.chain;
                self.events.push(Event::Again { crest, chain });
                self.splash(if crest { Mark::Crest } else { Mark::Touch });
            } else {
                let v = f.vx;
                f.state = State::Swim;
                f.vx *= 0.7;
                f.since = 0.0;
                self.rest = 0.3;
                self.chain = 0;
                self.events.push(Event::Splash { v });
                self.splash(Mark::Plop);
            }
        }
    }

    fn mahi_tick(&mut self, dt: f64) {
        let d = self.distance();
        let fish = self.fish;
        let m = &mut self.mahi;
        let gap = fish.x - m.x;
        // its cruising chase quickens as the round goes on, and it closes harder when far behind
        let want = 12.0 + d / 100.0 + 0.45 * (gap - 5.5).max(0.0);
        m.v += (want.min(24.0) - m.v) * dt * 1.2;
        // while the fish is in the air it follows deep, out of the bright water; it rises for the take as
        // the fish comes down (a dolphinfish shadows its flight from below)
        let deep = if fish.state == State::Glide && gap > 2.0 {
            MAHI_DEEP
        } else {
            0.0
        };
        let under = self.sea.height(m.x, self.t) - 1.3 - deep;
        m.y += (under - m.y) * dt * 3.0;
        m.beat += dt * (2.0 + m.v * 0.25);
        if !self.on[MAHI] {
            // it drops away behind
            m.x += (fish.vx - 3.0) * dt;
            m.lunge = None;
            return;
        }
        // it takes the fish in the water, or skimming slowly before it is away
        let in_water = match fish.state {
            State::Swim => true,
            State::Taxi { .. } => fish.vx < 12.0,
            _ => false,
        };
        match m.lunge {
            Some(t) => {
                let t = t + dt;
                m.x += (m.v + 14.0) * dt;
                m.y += 5.0 * dt;
                m.lunge = Some(t);
                if in_water && (fish.x - m.x).abs() < 0.7 {
                    self.caught(By::Mahi);
                } else if t > 0.3 {
                    m.lunge = None;
                    m.x -= 1.0;
                    self.events.push(Event::Lunge);
                }
            }
            None => {
                m.x += m.v * dt;
                if in_water && gap < 3.2 && gap > 0.0 {
                    m.lunge = Some(0.0);
                }
                // it never passes the fish: it waits under it
                m.x = m.x.min(fish.x - 1.2);
            }
        }
    }

    fn bird_tick(&mut self, dt: f64) {
        let d = self.distance();
        let fish = self.fish;
        let airborne = matches!(fish.state, State::Glide | State::Taxi { .. });
        // it will not wet its feathers: it takes the fish in the air, clear of the water
        let surf_f = self.sea.height(fish.x, self.t);
        let high = fish.state == State::Glide && fish.y - surf_f > 0.3;
        let mut take = false;
        let b = &mut self.bird;
        b.beat += dt * 0.6;
        match b.wing {
            Wing::Soar => {
                // it keeps a little ahead and high, riding the wind
                let want = [
                    fish.x + 7.0 + 2.0 * (self.t * 0.4).sin(),
                    SOAR + 0.6 * (self.t * 0.7).sin(),
                ];
                b.x += (want[0] - b.x) * dt * 1.5;
                b.y += (want[1] - b.y) * dt * 1.0;
                if self.on[BIRD] {
                    b.wait -= dt;
                }
                if b.wait <= 0.0 && airborne {
                    b.wing = Wing::Fold { t: 0.0 };
                    self.events.push(Event::Fold);
                }
            }
            Wing::Fold { t } => {
                b.x += fish.vx * dt;
                let t = t + dt;
                b.wing = Wing::Fold { t };
                if t > 0.5 {
                    let dur = 0.95;
                    let to = Self::lead(&fish, dur);
                    b.wing = Wing::Stoop {
                        t: 0.0,
                        dur,
                        from: [b.x, b.y],
                        to,
                    };
                }
            }
            Wing::Stoop { t, dur, from, to } => {
                let t = t + dt;
                // it steers most of the way down onto where the fish will be, then is committed; only
                // the water stops it (it will not go below a fish skimming on its tail)
                let aim = Self::lead(&fish, (dur - t).max(0.0));
                let k = if t < dur * 0.6 {
                    (dt * 8.0).min(1.0)
                } else {
                    0.0
                };
                let to = [
                    to[0] + (aim[0] - to[0]) * k,
                    to[1] + (aim[1].max(surf_f + 0.45) - to[1]) * k,
                ];
                let u = (t / dur).min(1.0);
                // it falls faster as it goes
                let e = u * u * (1.6 - 0.6 * u);
                b.x = from[0] + (to[0] - from[0]) * e;
                b.y = from[1] + (to[1] - from[1]) * e;
                b.wing = Wing::Stoop { t, dur, from, to };
                let near = (fish.x - b.x).hypot(fish.y - b.y);
                if u > 0.55 && high && near < 0.95 && self.on[BIRD] {
                    take = true;
                } else if u >= 1.0 {
                    b.wing = Wing::Climb { t: 0.0 };
                    self.events.push(Event::Missed);
                }
            }
            Wing::Climb { t } => {
                let t = t + dt;
                b.x += (fish.vx * 0.8) * dt;
                b.y += (SOAR - b.y) * dt * 1.5;
                b.wing = Wing::Climb { t };
                if t > 1.6 {
                    b.wing = Wing::Soar;
                    // it tries more often the further the chase goes
                    let k = (1.0 - d / 600.0).max(0.35);
                    b.wait = self.rng.range(3.5, 6.0) * k;
                }
            }
        }
        if !self.on[BIRD] && matches!(b.wing, Wing::Fold { .. }) {
            b.wing = Wing::Soar;
        }
        if take {
            self.caught(By::Bird);
        }
    }

    /// Where the fish will be in `s` seconds if it goes on as it is: slowing as its drag slows it, its
    /// climb or fall easing off.
    fn lead(f: &Fish, s: f64) -> [f64; 2] {
        let vy = if matches!(f.state, State::Glide) {
            f.vy
        } else {
            0.0
        };
        let ax = 0.0085 * f.vx * f.vx;
        [f.x + f.vx * s - 0.5 * ax * s * s, f.y + vy * s * 0.6]
    }

    fn caught(&mut self, by: By) {
        self.fish.state = State::Caught(by);
        self.end();
        self.events.push(Event::Caught(by));
        self.splash(Mark::Catch);
    }

    /// The round is over where the fish is: its distance can be the best.
    fn end(&mut self) {
        self.over = Some(0.0);
        let d = self.distance();
        if self.counts && d > self.best {
            self.best = d;
        }
    }

    /// After the catch: the dolphinfish leaps with it, or the frigatebird carries it off.
    fn caught_tick(&mut self, dt: f64) {
        match self.fish.state {
            State::Caught(By::Bird) => {
                let b = &mut self.bird;
                b.x += 9.0 * dt;
                b.y += 4.0 * dt;
                b.wing = Wing::Climb { t: 0.0 };
                self.fish.x = b.x + 0.2;
                self.fish.y = b.y - 0.35;
                self.fish.vx = 9.0;
            }
            State::Caught(By::Mahi) => {
                let m = &mut self.mahi;
                let o = self.over.unwrap_or(0.0);
                m.x += 6.0 * dt;
                // a leap out of the water with it, and back in
                m.y = self.sea.height(m.x, self.t) - 0.4
                    + 2.4 * (o * 3.0).min(std::f64::consts::PI).sin();
                self.fish.x = m.x + 0.9;
                self.fish.y = m.y + 0.1;
                self.fish.vx = 6.0;
            }
            State::Swim => {
                // dived away: on and down out of the light
                let f = &mut self.fish;
                f.vx += (6.0 - f.vx) * (dt * 2.0).min(1.0);
                f.x += f.vx * dt;
                f.y -= 0.8 * dt;
                f.beat += dt * 6.0;
            }
            _ => {}
        }
    }

    fn score(&mut self) {
        let d = self.distance();
        let n = (d / FLOAT_EVERY).floor() as u32;
        while self.floats < n {
            self.floats += 1;
            let n = self.floats;
            self.events.push(Event::Float { n });
        }
        if self.counts && !self.passed_best && self.mark > 1.0 && d > self.mark {
            self.passed_best = true;
            self.events.push(Event::Best);
        }
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
