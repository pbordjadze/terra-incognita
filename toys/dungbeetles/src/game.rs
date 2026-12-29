//! The veld: the dung pile in the middle, two beetles and their balls, the Milky Way and a cloud. Every
//! place is in points on the screen, as the fingers are; sizes scale with the screen's short side (`u`).
//!
//! The rules, as the beetles follow them (SOURCES.md): a beetle shapes a ball at the pile, climbs on it and
//! dances to take a bearing, then rolls it away backwards in a straight line, holding that bearing by the
//! Milky Way. Its compass drifts as it rolls (`err`), a little under the stars, a lot under cloud; when it
//! has drifted far it stops and dances again, and under the stars the dance sets it right. A beetle that
//! meets a rival wrestles for the ball; the loser is thrown off and its ball knocked loose.

use crate::beetle::{Ball, Beetle, Doing};
use toy_kit::seats::Seats;

/// The rules a switch turns off (`Toy::switches`).
pub const RULES: [&str; 3] = [
    "Steer by the Milky Way",
    "Dance to take a bearing",
    "Rivals steal balls",
];
pub const MILKY_WAY: usize = 0;
pub const DANCE: usize = 1;
pub const STEAL: usize = 2;

/// Points a unit: the screen's short side is 393 units (an iPhone's width).
pub const UNITS: f64 = 393.0;
/// The pile's radius, a ball's and the home strip's depth from a player's edge (units).
pub const PILE_R: f64 = 30.0;
pub const BALL_R: f64 = 11.0;
pub const HOME: f64 = 70.0;
/// Rolling and running speeds (units a second).
pub const ROLL: f64 = 64.0;
pub const RUN: f64 = 150.0;
/// How fast a bearing turns toward a finger (radians a second).
pub const TURN: f64 = 2.8;
/// The compass's drift (radians a √second) under the Milky Way and under cloud: under cloud a crossing
/// takes about three times as long (SOURCES.md).
pub const DRIFT_CLEAR: f64 = 0.16;
pub const DRIFT_CLOUD: f64 = 1.25;
/// How fast a beetle that can't hold its line still turns where it is steered (a share of `TURN`).
pub const HAZY: f64 = 0.35;
/// A ball is rolled away from the pile: once clear of it in its own half, steered back toward it, a beetle
/// turns no further than this from straight out (radians).
pub const OUTWARD: f64 = 1.6;
/// Playing gently, the chance a dance of the veld's player takes no bearing for home.
pub const ASTRAY: f64 = 0.8;
/// A player's beetle rolls on by itself this long once their finger lifts, then stops to dance on its ball
/// and waits for them (seconds).
pub const COAST_S: f64 = 1.5;
/// A drift past this sets a beetle dancing again (radians).
pub const LOST: f64 = 0.55;
/// A dance (seconds): the real ones at the pile last about 5.7 s, here shortened for a game.
pub const DANCE_S: f64 = 0.55;
/// The round's first dance, on top of the fresh ball at the pile, is shown longer (seconds).
pub const DANCE_FIRST: f64 = 1.1;
/// In a match's count-in, the ball is patted into shape in this long, then the beetle climbs it and
/// dances to the go (seconds).
pub const COUNT_SHAPE: f64 = 0.4;
/// The veld's own player doesn't raid for this long after the go: the round opens with both rolling
/// (seconds).
pub const OPENING_S: f64 = 2.2;
/// Points kept of each seat's rolled path, for the measurer's inking of the winning track.
pub const PATH: usize = 400;
/// A wrestle: a tap's push (a full push wins), the longest it lasts, the loser's daze (seconds).
pub const TAP_PUSH: f64 = 0.15;
pub const WRESTLE_S: f64 = 4.0;
pub const DAZE_S: f64 = 0.9;
/// A round with no ball home by then goes to the ball nearer home (seconds).
pub const ROUND_S: f64 = 45.0;
/// Most balls on the veld at once.
pub const BALLS: usize = 5;
/// Most trail pieces kept for the plate between draws.
pub const TRAILS: usize = 2048;

/// What the sound hears of one step (counts since the last time it was taken).
#[derive(Default, Clone, Copy, Debug)]
pub struct Heard {
    pub clack: [u32; 2],
    pub flung: u32,
    pub took: u32,
    pub dance: [u32; 2],
    pub pat: u32,
    pub knock: u32,
    pub home: u32,
}

/// A cloud crossing the sky: its middle, half-sizes and velocity (points).
#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub at: [f64; 2],
    pub half: [f64; 2],
    pub v: [f64; 2],
    pub up: bool,
}

/// The bearing a dance took: where, which way, and how long ago (seconds).
#[derive(Clone, Copy, Debug)]
pub struct Bearing {
    pub p: [f64; 2],
    pub angle: f64,
    pub age: f64,
}

/// A wrestle over a ball.
#[derive(Clone, Copy, Debug)]
pub struct Wrestle {
    /// The ball fought over.
    pub ball: usize,
    /// −1..1: a full push toward seat 0 (+) or seat 1 (−) wins.
    pub push: f64,
    pub t: f64,
}

pub struct Game {
    pub size: [f64; 2],
    pub u: f64,
    pub seats: Seats,
    pub beetles: [Beetle; 2],
    pub balls: Vec<Ball>,
    pub wrestle: Option<Wrestle>,
    pub cooldown: f64,
    /// Seconds of the round's opening still to go (`OPENING_S`).
    pub opening: f64,
    pub cloud: Cloud,
    /// How much of the Milky Way the cloud covers (0..1), as the beetles see it.
    pub cover: f64,
    pub on: [bool; 3],
    pub heard: Heard,
    /// The trail each ball left since the plate last exposed them (from, to, radius).
    pub trails: Vec<([f64; 2], [f64; 2], f64)>,
    /// Seconds since the clouds last cleared, and until the next.
    pub next_cloud: f64,
    /// Each seat's rolled path this round (points), and the bearing its last dance took.
    pub paths: [Vec<[f64; 2]>; 2],
    pub bearings: [Bearing; 2],
    /// The veld plays a seat no finger has played in a match gently, so one person alone can beat it
    /// (`ai.rs`); before anyone touches it plays both at its best.
    pub weak: bool,
    /// The beetles are up on their balls dancing through the count-in (`count_in`), and set off at the go.
    pub counted: bool,
    rng: u64,
}

pub fn dir(a: f64) -> [f64; 2] {
    [a.cos(), a.sin()]
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn angle_to(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[1] - a[1]).atan2(b[0] - a[0])
}

/// The shortest turn from `a` to `b` (radians, −π..π).
pub fn turn(a: f64, b: f64) -> f64 {
    let d = (b - a) % std::f64::consts::TAU;
    if d > std::f64::consts::PI {
        d - std::f64::consts::TAU
    } else if d < -std::f64::consts::PI {
        d + std::f64::consts::TAU
    } else {
        d
    }
}

impl Game {
    pub fn new(size: [f64; 2], seed: u64) -> Game {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let mut g = Game {
            size,
            u: size[0].min(size[1]) / UNITS,
            seats: Seats::facing(2, size),
            beetles: [Beetle::default(), Beetle::default()],
            balls: Vec::with_capacity(BALLS),
            wrestle: None,
            cooldown: 0.0,
            opening: 0.0,
            cloud: Cloud {
                at: [-1e4, -1e4],
                half: [1.0, 1.0],
                v: [0.0, 0.0],
                up: false,
            },
            cover: 0.0,
            on: [true; 3],
            heard: Heard::default(),
            trails: Vec::with_capacity(TRAILS),
            next_cloud: 0.5,
            paths: [Vec::with_capacity(PATH), Vec::with_capacity(PATH)],
            bearings: [Bearing {
                p: [0.0, 0.0],
                angle: 0.0,
                age: 1e3,
            }; 2],
            weak: false,
            counted: false,
            rng: seed | 1,
        };
        g.reset();
        g
    }

    pub fn resize(&mut self, size: [f64; 2]) {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let humans = [self.beetles[0].human, self.beetles[1].human];
        self.size = size;
        self.u = size[0].min(size[1]) / UNITS;
        self.seats.resize(size);
        self.seats.lift_all();
        self.cloud.up = false;
        self.reset();
        for (b, h) in self.beetles.iter_mut().zip(humans) {
            b.human = h;
            b.finger = None;
        }
    }

    pub fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A normal deviate (Box–Muller).
    pub fn gauss(&mut self) -> f64 {
        let a = self.rand().max(1e-12);
        let b = self.rand();
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }

    pub fn middle(&self) -> [f64; 2] {
        [self.size[0] * 0.5, self.size[1] * 0.5]
    }

    /// How far a point is from seat `i`'s edge (points).
    pub fn depth(&self, i: usize, p: [f64; 2]) -> f64 {
        self.seats.seat(i).to_local(p)[1]
    }

    /// Where seat `i` would roll straight home from `p`: its edge, straight across from it.
    pub fn home_of(&self, i: usize, p: [f64; 2]) -> [f64; 2] {
        let s = self.seats.seat(i);
        let q = s.to_local(p);
        let w = s.size()[0];
        s.to_screen([q[0].clamp(w * 0.2, w * 0.8), 0.0])
    }

    /// A fresh round: both beetles at the pile, shaping new balls, facing their own edges.
    pub fn reset(&mut self) {
        self.balls.clear();
        self.wrestle = None;
        self.cooldown = 0.0;
        let m = self.middle();
        for i in 0..2 {
            let up = self.seats.seat(i).edge.up();
            // (toward its own edge is away from "up")
            let away = (-up[1]).atan2(-up[0]);
            let p = [
                m[0] - up[0] * (PILE_R + BALL_R + 4.0) * self.u,
                m[1] - up[1] * (PILE_R + BALL_R + 4.0) * self.u,
            ];
            self.balls
                .push(Ball::new(p, BALL_R * self.u * 0.35, Some(i)));
            // (who plays it, and a finger still down on it, carry over to the fresh round)
            let (human, finger, idle) = {
                let b = &self.beetles[i];
                (b.human, b.finger, b.idle)
            };
            let raider = self.rand() < 0.2;
            let b = &mut self.beetles[i];
            *b = Beetle {
                raider,
                raids: if raider { 2 } else { 1 },
                ball: Some(i),
                bearing: away,
                heading: away,
                facing: away + std::f64::consts::PI,
                doing: Doing::Shaping,
                human,
                finger,
                idle,
                ..Beetle::default()
            };
            b.place_behind(&self.balls[i], self.u);
        }
        self.trails.clear();
        self.counted = false;
        for (path, b) in self.paths.iter_mut().zip(self.bearings.iter_mut()) {
            path.clear();
            b.age = 1e3;
        }
    }

    /// Seat `i`'s ball is at `p`: a point on its path every few points.
    pub fn record(&mut self, i: usize, p: [f64; 2]) {
        let path = &mut self.paths[i];
        let far = path.last().is_none_or(|q| dist(*q, p) > 5.0 * self.u);
        if far && path.len() < PATH {
            path.push(p);
        }
    }

    /// The count-in, `s` seconds into it: each beetle pats its ball into shape and, from the first beat on,
    /// climbs it and dances, so the dance is under way while the count runs and the go sets them rolling.
    pub fn count_in(&mut self, s: f64, dt: f64) {
        let grown = (s / COUNT_SHAPE).clamp(0.0, 1.0);
        let r = BALL_R * self.u * (0.35 + 0.65 * grown);
        let up = self.on[DANCE] && s >= COUNT_SHAPE;
        for i in 0..2 {
            if let Some(k) = self.beetles[i].ball {
                if let Some(b) = self.balls.get_mut(k) {
                    b.r = r;
                }
            }
            let ball = self.beetles[i]
                .ball
                .and_then(|k| self.balls.get(k))
                .copied();
            let b = &mut self.beetles[i];
            if up {
                if !matches!(b.doing, Doing::Dancing { .. }) {
                    b.doing = Doing::Dancing { left: 1e3 };
                    self.heard.dance[i] += 1;
                    self.counted = true;
                }
                let b = &mut self.beetles[i];
                b.spin += dt * 9.0;
                b.gait += dt * 12.0;
                if let Some(ball) = ball {
                    b.p = ball.p;
                }
            } else {
                b.gait += dt * 6.0;
                if let Some(ball) = ball {
                    b.place_behind(&ball, self.u);
                }
            }
        }
    }

    /// A finger lands for seat `i` at `p`: its beetle's bearing turns that way at once (as far as a ball
    /// can be turned back toward the pile), so even a tap lifted at once steers it.
    pub fn aim_at(&mut self, i: usize, p: [f64; 2]) {
        let Some(from) = self.beetles[i]
            .ball
            .and_then(|k| self.balls.get(k))
            .map(|b| b.p)
        else {
            return;
        };
        if dist(from, p) < 14.0 * self.u {
            return;
        }
        let m = self.middle();
        let mut a = angle_to(from, p);
        if self.outward(i, from) {
            let out = angle_to(m, from);
            a = out + turn(out, a).clamp(-OUTWARD, OUTWARD);
        }
        self.beetles[i].bearing = a;
    }

    /// Whether seat `i`'s ball at `p` may only be rolled on away from the pile: clear of the pile and in its
    /// own half (a ball stolen in the other's half is free to be brought back).
    pub fn outward(&self, i: usize, p: [f64; 2]) -> bool {
        let clear = dist(p, self.middle()) > (PILE_R + BALL_R * 2.5) * self.u;
        clear && self.depth(i, p) < self.seats.seat(i).size()[1]
    }

    /// The round's leader: the seat whose ball has least still to go (none if neither has a ball; dead
    /// level, either, by chance).
    pub fn leader(&mut self) -> Option<usize> {
        let (a, b) = (self.to_go(0), self.to_go(1));
        if !(a.is_finite() || b.is_finite()) {
            return None;
        }
        Some(if a < b {
            0
        } else if b < a {
            1
        } else {
            (self.rand() < 0.5) as usize
        })
    }

    /// The round is on: each beetle climbs its ball and dances first.
    pub fn go(&mut self) {
        for b in self.balls.iter_mut() {
            b.r = BALL_R * self.u;
        }
        let counted = std::mem::take(&mut self.counted);
        for i in 0..2 {
            // danced through the count-in: it reads its bearing and is off at the go
            let left = if counted { 0.0 } else { DANCE_FIRST };
            if counted && self.on[DANCE] {
                self.beetles[i].doing = Doing::Dancing { left };
                continue;
            }
            self.start_dance(i);
            if let Doing::Dancing { .. } = self.beetles[i].doing {
                self.beetles[i].doing = Doing::Dancing { left };
            }
        }
        self.opening = OPENING_S;
    }

    pub fn start_dance(&mut self, i: usize) {
        if self.on[DANCE] {
            // (the veld's player, playing gently, dances longer)
            let slow = self.weak && !self.beetles[i].human;
            let left = if slow { DANCE_S * 1.8 } else { DANCE_S };
            self.beetles[i].doing = Doing::Dancing { left };
            self.heard.dance[i] += 1;
        } else {
            // no dance, no bearing taken from the sky: it sets off as it happens to face
            let e = self.gauss() * 0.9;
            let b = &mut self.beetles[i];
            b.heading = turn(0.0, b.heading + e);
            b.doing = if b.ball.is_some() {
                Doing::Rolling
            } else {
                Doing::Running
            };
        }
    }

    /// The compass's drift now (radians a √second).
    pub fn drift(&self) -> f64 {
        if !self.on[MILKY_WAY] {
            return DRIFT_CLOUD;
        }
        let c = self.cover.clamp(0.0, 1.0);
        DRIFT_CLEAR + (DRIFT_CLOUD - DRIFT_CLEAR) * c * c.sqrt()
    }

    /// Whether a beetle can hold its line now: it sees the Milky Way, and dances to take its bearing from it.
    pub fn holds(&self) -> bool {
        self.sky_readable() && self.on[DANCE]
    }

    /// Whether a dance now can read the sky: the Milky Way showing and its rule on.
    pub fn sky_readable(&self) -> bool {
        self.on[MILKY_WAY] && self.cover < 0.5
    }

    /// One step of play (`dt` seconds); the seat whose ball reached its edge, if one did.
    pub fn step(&mut self, dt: f64) -> Option<usize> {
        let dt = dt.clamp(0.0, 0.05);
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.opening = (self.opening - dt).max(0.0);
        self.age_bearings(dt);
        self.sky(dt);
        for i in 0..2 {
            self.step_beetle(i, dt);
        }
        self.loose(dt);
        if self.wrestle.is_some() {
            self.wrestling(dt);
        } else if self.on[STEAL] && self.cooldown <= 0.0 {
            self.meet();
        }
        self.scored()
    }

    /// The beetles at rest after a round (a result or the match's end): the winner dances on.
    pub fn idle(&mut self, dt: f64, dancer: Option<usize>) {
        let dt = dt.clamp(0.0, 0.05);
        self.age_bearings(dt);
        self.sky(dt);
        self.loose(dt);
        for (i, b) in self.beetles.iter_mut().enumerate() {
            if Some(i) == dancer {
                b.spin += dt * 7.0;
                b.gait += dt * 9.0;
            }
            if let Doing::Stunned { left } = b.doing {
                b.doing = if left > dt {
                    Doing::Stunned { left: left - dt }
                } else {
                    Doing::Running
                };
            }
        }
        for b in self.balls.iter_mut() {
            if b.home {
                b.r = (b.r - dt * 6.0 * self.u).max(BALL_R * self.u * 0.45);
            }
        }
    }

    fn age_bearings(&mut self, dt: f64) {
        for b in self.bearings.iter_mut() {
            b.age = (b.age + dt).min(1e3);
        }
    }

    /// The cloud drifts over and on; how much of the Milky Way it hides.
    fn sky(&mut self, dt: f64) {
        let c = &mut self.cloud;
        if c.up {
            c.at[0] += c.v[0] * dt;
            c.at[1] += c.v[1] * dt;
            let m = [self.size[0] * 0.5, self.size[1] * 0.5];
            let far = self.size[0].hypot(self.size[1]) * 0.5 + c.half[0].max(c.half[1]);
            if dist(c.at, m) > far * 1.05
                && (c.at[0] - m[0]) * c.v[0] + (c.at[1] - m[1]) * c.v[1] > 0.0
            {
                c.up = false;
                self.next_cloud = 5.0;
            }
        } else {
            self.next_cloud -= dt;
            if self.next_cloud <= 0.0 {
                self.send_cloud();
            }
        }
        self.cover = self.covered();
    }

    /// A cloud comes in from one side of the band and crosses it.
    pub fn send_cloud(&mut self) {
        let m = self.middle();
        let diag = self.size[0].hypot(self.size[1]);
        let across = self.band_angle() + std::f64::consts::FRAC_PI_2 + (self.rand() - 0.5) * 0.9;
        let side = if self.rand() < 0.5 { 1.0 } else { -1.0 };
        let along = (self.rand() - 0.5) * 0.5 * diag;
        let band = dir(self.band_angle());
        let half = [
            diag * (0.26 + 0.08 * self.rand()),
            diag * (0.15 + 0.05 * self.rand()),
        ];
        let d = dir(across);
        let start = diag * 0.5 + half[0] * 0.5;
        self.cloud = Cloud {
            at: [
                m[0] - d[0] * start * side + band[0] * along,
                m[1] - d[1] * start * side + band[1] * along,
            ],
            half,
            v: [d[0] * side * 60.0 * self.u, d[1] * side * 60.0 * self.u],
            up: true,
        };
    }

    /// The Milky Way's angle on the screen: through the middle, from the lower left to the upper right
    /// of the screen held either way (the same for both players, turned half round).
    pub fn band_angle(&self) -> f64 {
        -(self.size[1].min(self.size[0] * 1.6)).atan2(self.size[0]) * 0.75
    }

    /// The share of the band (as far as the screen shows it) under the cloud, softly.
    fn covered(&self) -> f64 {
        if !self.cloud.up {
            return 0.0;
        }
        let m = self.middle();
        let d = dir(self.band_angle());
        let reach = self.size[0].hypot(self.size[1]) * 0.5;
        let mut sum = 0.0;
        for k in 0..17 {
            let s = (k as f64 / 16.0 - 0.5) * 2.0 * reach;
            sum += self.cloud_at([m[0] + d[0] * s, m[1] + d[1] * s]);
        }
        sum / 17.0
    }

    /// The cloud's thickness at a point (0..1): an ellipse, soft at its edge, turned along its path.
    pub fn cloud_at(&self, p: [f64; 2]) -> f64 {
        let c = &self.cloud;
        let a = c.v[1].atan2(c.v[0]);
        let (s, k) = a.sin_cos();
        let q = [p[0] - c.at[0], p[1] - c.at[1]];
        let x = (q[0] * k + q[1] * s) / c.half[0];
        let y = (-q[0] * s + q[1] * k) / c.half[1];
        let r = (x * x + y * y).sqrt();
        (1.0 - (r - 0.55) / 0.45).clamp(0.0, 1.0)
    }

    /// Loose balls (knocked off) roll on and slow.
    fn loose(&mut self, dt: f64) {
        let (w, h) = (self.size[0], self.size[1]);
        let slow = (-3.2 * dt).exp();
        for b in self
            .balls
            .iter_mut()
            .filter(|b| b.roller.is_none() && !b.home)
        {
            let from = b.p;
            b.p[0] += b.v[0] * dt;
            b.p[1] += b.v[1] * dt;
            b.v = [b.v[0] * slow, b.v[1] * slow];
            b.clamp(w, h);
            let moved = dist(from, b.p);
            b.spin += moved / b.r.max(1e-3);
            if moved > 0.2 && self.trails.len() < TRAILS {
                self.trails.push((from, b.p, b.r * 0.24));
            }
        }
    }

    /// The seat whose ball, rolled by its own beetle, is in its home strip.
    fn scored(&mut self) -> Option<usize> {
        // (both home in the same step: the deeper in, else either, by chance)
        let mut best: Option<(usize, f64)> = None;
        for i in 0..2 {
            let Some(k) = self.beetles[i].ball else {
                continue;
            };
            if !matches!(
                self.beetles[i].doing,
                Doing::Rolling | Doing::Dancing { .. }
            ) {
                continue;
            }
            let depth = self.depth(i, self.balls[k].p);
            if depth < HOME * self.u {
                let deeper = match best {
                    None => true,
                    Some((_, d)) if (d - depth).abs() < 1e-9 => self.rand() < 0.5,
                    Some((_, d)) => depth < d,
                };
                if deeper {
                    best = Some((i, depth));
                }
            }
        }
        let (i, _) = best?;
        if let Some(k) = self.beetles[i].ball {
            self.balls[k].home = true;
        }
        self.beetles[i].doing = Doing::Home;
        self.heard.home += 1;
        Some(i)
    }

    /// A ball fresh from the pile for beetle `i` (an old loose one goes if the veld is full).
    pub fn new_ball(&mut self, i: usize) {
        if self.balls.len() >= BALLS {
            if let Some(k) = self.balls.iter().position(|b| b.roller.is_none()) {
                self.drop_ball(k);
            } else {
                return;
            }
        }
        let m = self.middle();
        let p = self.beetles[i].p;
        let a = angle_to(m, p);
        let at = [
            m[0] + a.cos() * (PILE_R + BALL_R) * self.u,
            m[1] + a.sin() * (PILE_R + BALL_R) * self.u,
        ];
        self.balls.push(Ball::new(at, BALL_R * self.u, Some(i)));
        self.beetles[i].ball = Some(self.balls.len() - 1);
        self.heard.pat += 1;
    }

    /// Ball `k` is gone; the indices past it move down.
    fn drop_ball(&mut self, k: usize) {
        self.balls.remove(k);
        for b in self.beetles.iter_mut() {
            b.ball = match b.ball {
                Some(j) if j == k => None,
                Some(j) if j > k => Some(j - 1),
                x => x,
            };
        }
        if let Some(w) = self.wrestle.as_mut() {
            if w.ball > k {
                w.ball -= 1;
            }
        }
    }
}
