//! The predators, each on a few plain rules.
//!
//! Common dolphins (2.2 m): driving together, they ring the ball a little outside it, all one way round,
//! weaving (they cannot stop), and the ring is the shoal's pen (`Shoal::pen`); now and then one leaves its place
//! and charges through the ball and back, and eats what it meets (dolphins "take turns moving through the
//! balls": Wikipedia, Bait ball). Not driving together, each chases the fish nearest it, alone, and nothing
//! pens the shoal.
//!
//! Cape gannets (0.9 m, 1.8 m span): soaring, one at a time picks the ball and folds into a dive from 30 to 40
//! m, falls under gravity (so it meets the water at about 90 km/h: African Birdlife gives 90 to 100), and its
//! momentum carries it about 10 m down, traced by bubbles; then it flies under water a moment after a fish,
//! floats up and takes off.
//!
//! A bronze whaler (2.7 m) cruises the deep; brought up, it rises through the ball and goes back down.

use crate::shoal::{rand, turn, Shoal, Threat, FLOOR, HELD};

/// The ball the dolphins hold (m): its radius, so 10 m across (Wikipedia: bait balls 10 to 20 m).
pub const BALL_R: f32 = 5.0;

/// How much higher the gannets fly than the sky is drawn: the picture's sky is a backdrop, a quarter scale.
pub const SKY: f32 = 0.2;
const G: f32 = 9.81;
/// How large a diving gannet is cut (the soaring ones are cut smaller, farther off, each its own size): the dive
/// is the picture's moment, so the bird that makes it is the nearest.
pub const DIVER: f32 = 2.9;
/// The most a gannet keeps of its speed going in (m/s): enough to carry it about 8 m down (the sources' 10).
const ENTRY: f32 = 22.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    /// holding a place on the arc: its angle below the ball (rad from straight down)
    Herd(f32),
    /// through the ball, toward this point, for this long
    Charge([f32; 2], f32),
    /// alone, after this fish
    Chase(usize),
    /// the reader's finger, here
    Finger([f32; 2]),
}

#[derive(Clone, Copy)]
pub struct Dolphin {
    pub p: [f32; 2],
    pub d: [f32; 2],
    pub speed: f32,
    pub role: Role,
    pub beat: f32,
    /// facing left (mirrored), kept with a little hysteresis
    pub left: bool,
    /// where on the arc it weaves (rad), and its own phase
    phase: f32,
    /// seconds before it can take another fish (it swallows one before the next)
    full: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Flight {
    /// circling in the sky: centre x, radius, height (true m), angle
    Soar,
    /// wings sweeping back, beginning to fall
    Fold(f32),
    Fall,
    Under(f32),
    Rise,
    Rest(f32),
}

#[derive(Clone, Copy)]
pub struct Gannet {
    /// x, and height: above the surface the true height (m, drawn at SKY), below it the depth as drawn
    pub x: f32,
    pub h: f32,
    pub v: [f32; 2],
    pub flight: Flight,
    pub flap: f32,
    pub wings: f32,
    /// the soaring circle: centre, half width, height, its phase
    orbit: [f32; 4],
    pub fish: u8,
    /// how large it is cut, how fast it beats its wings, and how large it is drawn now (easing to DIVER as it
    /// dives)
    pub size: f32,
    rate: f32,
    pub drawn: f32,
    /// the reader's own (held by a finger until it dives)
    pub yours: bool,
    pub held: Option<[f32; 2]>,
}

impl Gannet {
    /// Where it is drawn (m; above the surface at the sky's scale).
    pub fn at(&self) -> [f32; 2] {
        if self.h > 0.0 {
            [self.x, self.h * SKY]
        } else {
            [self.x, self.h]
        }
    }
}

pub struct Bubble {
    pub p: [f32; 2],
    pub r: f32,
    pub age: f32,
    pub wob: f32,
}

pub struct Drop {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub size: f32,
}

/// The crown of water a gannet throws up going in: where, how long ago (s), and how hard.
pub struct Crown {
    pub x: f32,
    pub age: f32,
    pub hard: f32,
}

pub struct Shark {
    pub p: [f32; 2],
    pub d: [f32; 2],
    pub speed: f32,
    pub beat: f32,
    pub left: bool,
    /// rising toward the ball for this long more (s), else cruising
    pub rising: f32,
    /// seconds before it can take another fish, and how many more it takes on this rise
    full: f32,
    meals: u8,
}

pub struct Hunters {
    pub dolphins: Vec<Dolphin>,
    pub gannets: Vec<Gannet>,
    pub shark: Shark,
    pub bubbles: Vec<Bubble>,
    pub drops: Vec<Drop>,
    pub crowns: Vec<Crown>,
    pub together: bool,
    pub diving: bool,
    /// whether one now and then goes through the ball (a tool may turn it off to see the herding alone)
    pub charges: bool,
    rng: u64,
    pub next_charge: f32,
    pub next_dive: f32,
    /// how far round the ball the herd has gone (rad)
    orbit: f32,
    /// the point the herd holds the ball round (m)
    pub hold: [f32; 2],
    /// splashes since the last call (for the sound and the finger): how hard each, and whether it was the
    /// reader's gannet
    pub splashes: Vec<(f32, bool)>,
    /// charges through the ball begun since the last call (for the sound)
    pub charged: u32,
}

const HERDERS: usize = 7;

impl Hunters {
    pub fn new(ball: [f32; 2], seed: u64) -> Hunters {
        let mut rng = seed | 1;
        let dolphins = (0..HERDERS)
            .map(|i| {
                let a = slot(i, HERDERS);
                Dolphin {
                    p: [ball[0] + 6.0 * a.sin(), ball[1] - 6.0 * a.cos()],
                    d: [1.0, 0.0],
                    speed: 2.0,
                    role: Role::Herd(a),
                    beat: rand(&mut rng) * 6.0,
                    left: i % 2 == 0,
                    phase: rand(&mut rng) * 6.0,
                    full: 0.0,
                }
            })
            .collect();
        let gannets = (0..6)
            .map(|i| {
                let o = [
                    -8.0 + 16.0 * rand(&mut rng),
                    3.0 + 5.0 * rand(&mut rng),
                    18.0 + 18.0 * (i as f32 / 5.0),
                    rand(&mut rng) * std::f32::consts::TAU,
                ];
                let size = 1.4 + 0.9 * rand(&mut rng);
                Gannet {
                    x: o[0],
                    h: o[2],
                    v: [0.0; 2],
                    flight: Flight::Soar,
                    flap: rand(&mut rng) * 20.0,
                    wings: 0.0,
                    orbit: o,
                    fish: 0,
                    size,
                    rate: 0.75 + 0.5 * rand(&mut rng),
                    drawn: size,
                    yours: false,
                    held: None,
                }
            })
            .collect();
        Hunters {
            dolphins,
            gannets,
            shark: Shark {
                p: [-14.0, -15.5],
                d: [1.0, 0.0],
                speed: 0.9,
                beat: 0.0,
                left: false,
                rising: 0.0,
                full: 0.0,
                meals: 0,
            },
            bubbles: Vec::new(),
            drops: Vec::new(),
            crowns: Vec::new(),
            together: true,
            diving: true,
            charges: true,
            rng,
            next_charge: 2.0,
            next_dive: 1.0,
            orbit: 0.0,
            hold: ball,
            splashes: Vec::new(),
            charged: 0,
        }
    }

    /// The ring the dolphins hold the ball in, when they drive together.
    pub fn pen(&self) -> Option<([f32; 2], f32)> {
        self.together.then_some((self.hold, BALL_R))
    }

    /// What the fish flee, now.
    pub fn threats(&self, out: &mut Vec<Threat>, _ball: [f32; 2]) {
        out.clear();
        for d in &self.dolphins {
            // a dolphin holding the ball is its ring (the shoal's pen); only one going through frightens
            if matches!(d.role, Role::Herd(_)) && self.together {
                continue;
            }
            let nose = [d.p[0] + d.d[0] * 0.9, d.p[1] + d.d[1] * 0.9];
            // a dolphin holding the ball drives the fish it nears back into it; one going through scatters them
            let (reach, fright, hide) = match d.role {
                Role::Herd(_) => (1.8, 0.4, Some(self.hold)),
                _ => (2.8, 1.0, None),
            };
            out.push(Threat {
                p: nose,
                reach,
                fright,
                hide,
            });
            out.push(Threat {
                p: d.p,
                reach: reach * 0.8,
                fright,
                hide,
            });
        }
        for g in &self.gannets {
            if g.h < 0.0 {
                out.push(Threat {
                    p: g.at(),
                    reach: 3.2,
                    fright: 1.0,
                    hide: None,
                });
            }
        }
        let s = &self.shark;
        out.push(Threat {
            p: [s.p[0] + s.d[0] * 1.8, s.p[1] + s.d[1] * 1.8],
            reach: if s.rising > 0.0 { 6.5 } else { 3.0 },
            fright: 1.0,
            hide: None,
        });
    }

    pub fn step(&mut self, dt: f32, shoal: &mut Shoal, ball: ([f32; 2], f32)) {
        self.dolphins(dt, shoal, ball);
        self.gannets(dt, shoal, ball);
        self.shark(dt, shoal, ball);
        self.bits(dt);
    }

    fn dolphins(&mut self, dt: f32, shoal: &mut Shoal, (c, r): ([f32; 2], f32)) {
        self.next_charge -= dt;
        if self.together && self.charges && self.next_charge <= 0.0 {
            self.charge(c);
        }
        // the herd's way round the ball: about their swimming speed along its edge
        self.orbit -= dt * 2.2 / (r + 1.0);
        // where they hold it: following the ball, but slower than a fish swims, so a shoal that breaks away
        // is met and turned back; and up near the surface
        let want = [c[0], HELD];
        for k in 0..2 {
            let step = (want[k] - self.hold[k]).clamp(-0.35 * dt, 0.35 * dt);
            self.hold[k] += step;
        }
        for i in 0..self.dolphins.len() {
            let mut d = self.dolphins[i];
            d.phase += dt;
            let (target, speed) = self.aim(&mut d, i, dt, shoal, (c, r));
            swim(&mut d, target, speed, dt);
            // what its beak meets, it eats (a charging or hunting one), a fish at a time
            d.full -= dt;
            if !matches!(d.role, Role::Herd(_)) && d.full <= 0.0 {
                let nose = [d.p[0] + d.d[0] * 1.6, d.p[1] + d.d[1] * 1.6];
                if let Some(f) = shoal.nearest(nose, 0.35) {
                    shoal.eat(f);
                    d.full = SWALLOW + SWALLOW * rand(&mut self.rng);
                }
            }
            self.dolphins[i] = d;
        }
        // one more that a finger let go swims off out of the picture and is gone
        let mut k = 0;
        self.dolphins.retain(|d| {
            k += 1;
            k <= HERDERS || !matches!(d.role, Role::Charge(_, left) if left <= 0.0)
        });
    }

    /// One of the ring leaves its place and charges through the ball's middle and on past it.
    fn charge(&mut self, c: [f32; 2]) {
        self.next_charge = 12.0 + 8.0 * rand(&mut self.rng);
        let i = (rand(&mut self.rng) * HERDERS as f32) as usize % HERDERS;
        if let Role::Herd(_) = self.dolphins[i].role {
            let d = &self.dolphins[i];
            let to = [c[0] - d.p[0], c[1] - d.p[1]];
            let far = [c[0] + to[0] * 0.3, (c[1] + to[1] * 0.3).min(-0.8)];
            self.dolphins[i].role = Role::Charge(far, 1.8);
            self.charged += 1;
        }
    }

    /// Where dolphin `i` is going and how fast, by its role (which it may change).
    fn aim(
        &self,
        d: &mut Dolphin,
        i: usize,
        dt: f32,
        shoal: &Shoal,
        (c, r): ([f32; 2], f32),
    ) -> ([f32; 2], f32) {
        let n = HERDERS;
        match d.role {
            Role::Herd(a) => {
                if !self.together {
                    d.role = Role::Chase(0);
                }
                // round the ball, all one way (they cannot stop), pressing it up toward the surface
                // until its top is just under it; over the top they skim the surface and breathe
                let held = self.hold;
                let a = a + self.orbit;
                let rad = r.max(BALL_R) + 1.4 + 0.4 * (d.phase * 0.9).sin();
                (
                    [held[0] + rad * a.sin(), (held[1] - rad * a.cos()).min(-0.5)],
                    3.2,
                )
            }
            Role::Charge(to, left) => {
                let left = left - dt;
                d.role = if left <= 0.0 && i < n {
                    Role::Herd(slot(i, n))
                } else {
                    // (one more than the ring, leaving, is dropped once its time is up)
                    Role::Charge(to, left)
                };
                (to, 5.5)
            }
            Role::Chase(f) => {
                if self.together {
                    d.role = if i < n {
                        Role::Herd(slot(i, n))
                    } else {
                        leave(d)
                    };
                    return (d.p, 4.5);
                }
                let alive = shoal.fish.get(f).is_some_and(|f| f.alive);
                let f = if alive && d.phase % 3.0 > 0.1 {
                    f
                } else {
                    shoal.nearest(d.p, 12.0).unwrap_or(0)
                };
                d.role = Role::Chase(f);
                (shoal.fish.get(f).map(|f| f.p).unwrap_or(c), 4.5)
            }
            Role::Finger(at) => (at, 4.0),
        }
    }

    fn gannets(&mut self, dt: f32, shoal: &mut Shoal, (c, r): ([f32; 2], f32)) {
        self.next_dive -= dt;
        let ball_up = c[1] + r > -6.0;
        if self.diving && ball_up && self.next_dive <= 0.0 {
            self.send_diving(c, r);
        }
        for i in 0..self.gannets.len() {
            let mut g = self.gannets[i];
            g.flap += dt * g.rate;
            let near = match g.flight {
                Flight::Soar | Flight::Rest(_) => g.size,
                _ => DIVER,
            };
            g.drawn += (near - g.drawn) * (1.0 - (-dt / 0.25).exp());
            match g.flight {
                Flight::Soar => soar(&mut g, dt),
                Flight::Fold(k) => {
                    let k = k + dt / 0.35;
                    g.wings = k.min(1.0);
                    fall(&mut g, dt);
                    g.flight = if k >= 1.0 {
                        Flight::Fall
                    } else {
                        Flight::Fold(k)
                    };
                }
                Flight::Fall => {
                    g.wings = 1.0;
                    fall(&mut g, dt);
                    if g.h <= 0.0 {
                        let speed = (g.v[0].powi(2) + g.v[1].powi(2)).sqrt();
                        self.splash(g.x, speed, g.yours);
                        let keep = (ENTRY / speed.max(0.01)).min(1.0);
                        g.v = [g.v[0] * keep, g.v[1] * keep];
                        g.h = -0.01;
                        g.flight = Flight::Under(0.0);
                    }
                }
                Flight::Under(t) => self.under(&mut g, t + dt, dt, shoal),
                Flight::Rise => {
                    g.wings = 0.4;
                    g.v = [g.v[0] * 0.9, 1.5];
                    g.x += g.v[0] * dt;
                    g.h += g.v[1] * dt;
                    if g.h >= 0.0 {
                        g.h = 0.0;
                        g.flight = Flight::Rest(1.0 + rand(&mut self.rng));
                    }
                }
                Flight::Rest(t) => rest(&mut g, t - dt),
            }
            self.gannets[i] = g;
        }
    }

    /// One soaring gannet, picked at random, folds and dives at the ball's near edge.
    fn send_diving(&mut self, c: [f32; 2], r: f32) {
        self.next_dive = 3.0 + 4.0 * rand(&mut self.rng);
        let k = (rand(&mut self.rng) * self.gannets.len() as f32) as usize % self.gannets.len();
        let g = &mut self.gannets[k];
        if g.flight == Flight::Soar && !g.yours {
            g.flight = Flight::Fold(0.0);
            let side = if g.x < c[0] { -1.0 } else { 1.0 };
            let at = c[0] + r * (0.4 + 0.4 * rand(&mut self.rng)) * side;
            g.v = [(at - g.x) * 0.15, 0.0];
        }
    }

    /// A gannet under water, `t` seconds after it went in.
    fn under(&mut self, g: &mut Gannet, t: f32, dt: f32, shoal: &mut Shoal) {
        // the momentum carries it down about 10 m: a drag that stops 25 m/s in that
        let speed = (g.v[0].powi(2) + g.v[1].powi(2)).sqrt();
        let slow = (speed - 31.0 * dt).max(0.0);
        if speed > 0.0 {
            g.v = [g.v[0] * slow / speed, g.v[1] * slow / speed];
        }
        if slow < 1.0 {
            // flying under water: wings out a little, after the nearest fish
            g.wings = 0.55;
            if let Some(f) = shoal.nearest(g.at(), 2.0) {
                let fp = shoal.fish[f].p;
                let to = [fp[0] - g.x, fp[1] - g.h];
                let l = (to[0].powi(2) + to[1].powi(2)).sqrt().max(0.01);
                g.v = [to[0] / l * 1.6, to[1] / l * 1.6];
            }
        }
        g.x += g.v[0] * dt;
        g.h += g.v[1] * dt;
        let at = g.at();
        if g.fish < 2 {
            if let Some(f) = shoal.nearest([at[0], at[1] - 0.3], 0.3) {
                shoal.eat(f);
                g.fish += 1;
            }
        }
        // the contrail of bubbles: the air it took down, left all along the way it came this frame
        let n = ((speed * 0.35 + 0.4) * dt * 24.0 * (0.6 + rand(&mut self.rng))) as usize;
        for _ in 0..n.min(12) {
            let back = rand(&mut self.rng);
            let rr = 0.04 + (0.05 + 0.004 * speed) * rand(&mut self.rng);
            self.bubbles.push(Bubble {
                p: [
                    at[0] - g.v[0] * dt * back + 0.25 * (rand(&mut self.rng) - 0.5),
                    at[1] - g.v[1] * dt * back + 0.2,
                ],
                r: rr,
                age: 0.0,
                wob: rand(&mut self.rng) * 6.0,
            });
        }
        g.flight = if t > 1.8 {
            Flight::Rise
        } else {
            Flight::Under(t)
        };
    }

    /// Going in: a crown of water standing up round the hole, and drops thrown from its rim, a few large
    /// straight up from the middle.
    fn splash(&mut self, x: f32, speed: f32, yours: bool) {
        self.splashes.push((speed, yours));
        let hard = (speed / 25.0).clamp(0.5, 1.3);
        self.crowns.push(Crown { x, age: 0.0, hard });
        for k in 0..9 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let a = std::f32::consts::FRAC_PI_2 + side * (0.25 + 0.55 * rand(&mut self.rng));
            let s = (3.0 + 2.5 * rand(&mut self.rng)) * hard;
            self.drops.push(Drop {
                p: [x + side * 0.4, 0.3],
                v: [a.cos() * s, a.sin() * s],
                size: 1.6 + 2.2 * rand(&mut self.rng),
            });
        }
        for _ in 0..3 {
            let s = (5.0 + 2.0 * rand(&mut self.rng)) * hard;
            self.drops.push(Drop {
                p: [x, 0.4],
                v: [0.4 * (rand(&mut self.rng) - 0.5), s],
                size: 3.5 + 1.5 * rand(&mut self.rng),
            });
        }
    }

    fn shark(&mut self, dt: f32, shoal: &mut Shoal, (c, _r): ([f32; 2], f32)) {
        let s = &mut self.shark;
        let (target, speed) = if s.rising > 0.0 {
            s.rising -= dt;
            let past = [c[0] + (c[0] - s.p[0]) * 0.3, c[1] + 2.5];
            (past, 4.5)
        } else {
            // cruising the deep below the ball, back and forth
            let side = if s.d[0] >= 0.0 { 9.0 } else { -9.0 };
            let mut tx = self.hold[0] + side;
            if (s.p[0] - tx).abs() < 2.0 {
                tx = self.hold[0] - side;
            }
            // back down quickly after going through the ball, then slow
            let speed = if s.p[1] > -10.0 { 3.0 } else { 0.9 };
            ([tx, -12.3 + 0.8 * (s.beat * 0.05).sin()], speed)
        };
        let to = [target[0] - s.p[0], target[1] - s.p[1]];
        let l = (to[0].powi(2) + to[1].powi(2)).sqrt().max(0.01);
        s.d = turn(
            s.d,
            [to[0] / l, to[1] / l],
            if s.rising > 0.0 { 1.0 } else { 1.8 } * dt,
        );
        s.speed += (speed - s.speed) * (1.0 - (-dt / 0.8).exp());
        s.p[0] += s.d[0] * s.speed * dt;
        s.p[1] = (s.p[1] + s.d[1] * s.speed * dt).min(-0.6);
        s.beat += dt * (1.0 + 1.5 * s.speed);
        if s.d[0] < -0.2 {
            s.left = true;
        } else if s.d[0] > 0.2 {
            s.left = false;
        }
        s.full -= dt;
        if s.rising > 0.0 && s.full <= 0.0 && s.meals > 0 {
            let nose = [s.p[0] + s.d[0] * 3.0, s.p[1] + s.d[1] * 3.0];
            if let Some(f) = shoal.nearest(nose, 0.6) {
                shoal.eat(f);
                s.meals -= 1;
                s.full = SWALLOW;
            }
        }
    }

    /// Brings the shark up through the ball, from where it is cruising below (a shake while it rises does
    /// nothing more).
    pub fn rise(&mut self) {
        let s = &mut self.shark;
        if s.rising > 0.0 {
            return;
        }
        s.rising = 5.5;
        s.meals = SHARK_MEALS;
    }

    fn bits(&mut self, dt: f32) {
        for b in &mut self.bubbles {
            b.age += dt;
            // small bubbles rise at a few tenths of a metre a second, wobbling, and grow as they rise
            b.p[1] += (0.25 + 2.0 * b.r) * dt;
            b.p[0] += 0.08 * (b.age * 7.0 + b.wob).sin() * dt;
            b.r *= 1.0 + 0.02 * dt;
        }
        self.bubbles.retain(|b| b.p[1] < -b.r && b.age < 30.0);
        for d in &mut self.drops {
            d.v[1] -= G * dt;
            d.p[0] += d.v[0] * dt;
            d.p[1] += d.v[1] * dt;
        }
        self.drops.retain(|d| d.p[1] > 0.0);
        for c in &mut self.crowns {
            c.age += dt;
        }
        self.crowns.retain(|c| c.age < CROWN);
    }

    /// The reader's gannet: held at a point in the sky (drawn m); None lets it go into its dive.
    pub fn hold_gannet(&mut self, at: Option<[f32; 2]>, dive_to: [f32; 2]) {
        let i = match self.gannets.iter().position(|g| g.yours) {
            Some(i) => i,
            None => {
                // the gannet nearest to soaring takes the finger
                let Some(i) = self.gannets.iter().position(|g| g.flight == Flight::Soar) else {
                    return;
                };
                self.gannets[i].yours = true;
                i
            }
        };
        let g = &mut self.gannets[i];
        match at {
            Some(p) => {
                if g.flight == Flight::Soar {
                    g.held = Some(p);
                    g.x = p[0];
                    g.h = (p[1] / SKY).max(2.0);
                }
            }
            None => {
                if g.flight == Flight::Soar {
                    g.held = None;
                    g.flight = Flight::Fold(0.0);
                    // already falling, as from a dive begun higher (Wikipedia, Bait ball: from 30 m), and
                    // aimed so it goes in where the stroke points at the water
                    let down = (2.0 * G * g.h.max(30.0)).sqrt() * 0.5;
                    let t = (-down + (down * down + 2.0 * G * g.h).sqrt()) / G;
                    let dy = dive_to[1].min(-0.3);
                    let reach = dive_to[0] / -dy * g.h * SKY;
                    g.v = [(reach / t.max(0.3)).clamp(-6.0, 6.0), -down];
                }
            }
        }
    }

    /// The reader's gannet let go without a dive (a touch cancelled): it soars on.
    pub fn let_go(&mut self) {
        for g in &mut self.gannets {
            if g.yours && g.flight == Flight::Soar {
                g.yours = false;
                g.held = None;
                g.orbit[0] = g.x;
                g.orbit[2] = g.h.max(18.0);
            }
        }
    }

    /// The reader's dolphin: at a point in the water, or gone.
    pub fn finger_dolphin(&mut self, at: Option<[f32; 2]>) {
        let i = self
            .dolphins
            .iter()
            .position(|d| matches!(d.role, Role::Finger(_)));
        match (at, i) {
            (Some(p), Some(i)) => self.dolphins[i].role = Role::Finger(p),
            (Some(p), None) => self.dolphins.push(Dolphin {
                p: [p[0] - 3.0, p[1] - 1.5],
                d: [1.0, 0.3],
                speed: 3.0,
                role: Role::Finger(p),
                beat: 0.0,
                left: false,
                phase: 0.0,
                full: 0.0,
            }),
            (None, Some(i)) => {
                // it swims off out of the picture (the ring is full)
                let d = self.dolphins[i];
                self.dolphins[i].role = leave(&d);
            }
            (None, None) => {}
        }
        // no more than a few extra
        if self.dolphins.len() > HERDERS + 3 {
            self.dolphins.remove(HERDERS);
        }
    }
}

/// One more dolphin than the ring needs, leaving: away along its way and down, out of the picture.
fn leave(d: &Dolphin) -> Role {
    let side = if d.d[0] < 0.0 { -1.0 } else { 1.0 };
    Role::Charge([d.p[0] + side * 30.0, (d.p[1] - 4.0).max(FLOOR + 1.0)], 5.5)
}

/// How long a hunter takes to swallow a fish before it can take another (s; at least, and up to twice).
const SWALLOW: f32 = 0.6;
/// The most fish the shark takes on one rise through the ball.
const SHARK_MEALS: u8 = 3;

/// How long a splash's crown stands (s).
pub const CROWN: f32 = 0.6;

/// A dolphin turning toward `target` and easing to its speed (it never stops).
fn swim(d: &mut Dolphin, target: [f32; 2], speed: f32, dt: f32) {
    let to = [target[0] - d.p[0], target[1] - d.p[1]];
    let dist = (to[0] * to[0] + to[1] * to[1]).sqrt();
    if dist > 0.05 {
        d.d = turn(d.d, [to[0] / dist, to[1] / dist], 2.6 * dt);
    }
    let want = (dist * 1.2).clamp(1.3, speed);
    d.speed += (want - d.speed) * (1.0 - (-dt / 0.5).exp());
    d.p[0] += d.d[0] * d.speed * dt;
    d.p[1] += d.d[1] * d.speed * dt;
    d.p[1] = d.p[1].clamp(FLOOR + 0.5, -0.4);
    d.beat += dt * (1.5 + 1.2 * d.speed);
    if d.d[0] < -0.15 {
        d.left = true;
    } else if d.d[0] > 0.15 {
        d.left = false;
    }
}

/// A soaring gannet: held at the reader's finger, or circling.
fn soar(g: &mut Gannet, dt: f32) {
    g.wings = 0.0;
    if let Some(at) = g.held {
        g.v = [(at[0] - g.x) / 0.2, (at[1] / SKY - g.h) / 0.2];
        g.x = at[0];
        g.h = (at[1] / SKY).max(2.0);
    } else {
        g.orbit[3] += dt * 0.25;
        let o = g.orbit;
        let tx = o[0] + o[1] * o[3].sin() * 2.0;
        let th = o[2] + 3.0 * (o[3] * 2.0).sin();
        g.v = [(tx - g.x) * 1.5, (th - g.h) * 1.5];
        g.x += g.v[0] * dt;
        g.h += g.v[1] * dt;
    }
}

/// Falling under gravity.
fn fall(g: &mut Gannet, dt: f32) {
    g.v[1] -= G * dt;
    g.x += g.v[0] * dt;
    g.h += g.v[1] * dt;
}

/// Sitting on the water with its catch, `t` seconds more, then off to soar again.
fn rest(g: &mut Gannet, t: f32) {
    g.wings = 0.0;
    g.h = 0.0;
    if t <= 0.0 {
        g.flight = Flight::Soar;
        g.fish = 0;
        g.yours = false;
        g.orbit[0] = g.x;
    } else {
        g.flight = Flight::Rest(t);
    }
}

/// Dolphin `i`'s place in the ring round the ball (rad), evenly spaced.
fn slot(i: usize, n: usize) -> f32 {
    i as f32 / n as f32 * std::f32::consts::TAU
}
