//! The birds: soaring migrants that cannot cross the sea or fly far on their own muscles. Gliding south,
//! a bird watches the sky: where others circle there is lift, and it goes to join them (the "kettle");
//! alone, it finds a thermal only by flying into one. In the thermal it circles, the way the first birds
//! turned, and climbs as fast as the air rises less its own sink; near the top it peels off and glides
//! south at about 13.6 m/s through the air (Vansteelant et al. 2017), losing a metre for every dozen or so
//! it goes, toward the next. Too low with no lift in reach, it flaps. Harriers flap and glide low, as they
//! do here in the mornings.

use crate::drawings::{self, FLAP, GLIDE, MODELS, SOAR};
use crate::sky::{rnd, Sky, Thermal, WIND};
use crate::view::{View, EXAG, EYE};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Glide,
    Circle,
    Flap,
}

#[derive(Clone, Debug)]
pub struct Bird {
    pub p: [f64; 3],
    /// where it flies: (sin, cos) of this is its way across (x) and away (z)
    pub heading: f64,
    pub kind: usize,
    pub state: State,
    /// the thermal it's in or making for
    pub th: Option<u32>,
    theta: f64,
    r: f64,
    r_pref: f64,
    leave: f64,
    pub flap: f64,
    /// how long it has flapped or glided in turn (harriers)
    beat: f64,
    /// the way it circles (+1 counter-clockwise seen from above)
    pub turn: f64,
    /// the thermal it last left (it goes on to the next)
    pub done: Option<u32>,
    /// how hard it is turning on a glide (-1..1, as `turn`): it banks
    pub bank: f64,
}

/// Which way is south from here: left and a little away, down the coast toward Batumi.
pub fn south() -> f64 {
    (-1.0f64).atan2(0.36)
}

/// Gliding: air speed (m/s) and sink (m/s).
const GLIDE_V: f64 = 13.6;
const GLIDE_SINK: f64 = 1.15;
/// Circling: speed and sink.
pub const CIRCLE_V: f64 = 9.5;
const CIRCLE_SINK: f64 = 0.85;
const FLAP_V: f64 = 10.5;

pub struct Flock {
    pub birds: Vec<Bird>,
    seed: u64,
    arrive: f64,
    /// till the next bird gliding past close by
    near: f64,
    /// a stream on its way in: how many more, from where
    burst: Option<(usize, [f64; 3])>,
    /// the rule (a switch): birds see other birds circling and join them
    pub follow: bool,
    /// birds that peeled off the top since the sound last asked (their x on screen, -1..1)
    pub peeled: Vec<f32>,
}

/// The species' shares of a September day's passage (Batumi Raptor Count's totals: honey buzzards
/// nearly half, steppe buzzards a third, black kites, harriers and eagles), for picking a newcomer.
const SHARES: [f64; 5] = [0.46, 0.30, 0.15, 0.05, 0.04];

impl Flock {
    pub fn new() -> Flock {
        Flock {
            birds: Vec::new(),
            seed: 0xB17D_5EED,
            arrive: 0.0,
            near: 40.0,
            burst: None,
            follow: true,
            peeled: Vec::new(),
        }
    }

    fn rnd(&mut self) -> f64 {
        rnd(&mut self.seed)
    }

    fn pick_kind(&mut self) -> usize {
        let u = self.rnd();
        let mut acc = 0.0;
        for (k, s) in SHARES.iter().enumerate() {
            acc += s;
            if u < acc {
                return k;
            }
        }
        0
    }

    /// A bird gliding at `p`.
    pub fn add(&mut self, p: [f64; 3], kind: usize, state: State) -> usize {
        let r_pref = 50.0 + 60.0 * self.rnd();
        let flap = self.rnd() * std::f64::consts::TAU;
        let heading = south() + (self.rnd() - 0.5) * 0.4;
        let beat = self.rnd() * 6.0;
        self.birds.push(Bird {
            p,
            heading,
            kind,
            state,
            th: None,
            theta: 0.0,
            r: r_pref,
            r_pref,
            leave: 0.0,
            flap,
            beat,
            turn: 1.0,
            done: None,
            bank: 0.0,
        });
        self.birds.len() - 1
    }

    /// Puts bird `i` in thermal `t`, already circling at `theta`, at height `y` (and on a circle of radius
    /// `r`, if given).
    pub fn seat(&mut self, i: usize, sky: &Sky, t: u32, theta: f64, y: f64, r: Option<f64>) {
        let leave_u = self.rnd();
        if let (Some(b), Some(th)) = (self.birds.get_mut(i), sky.thermal(t)) {
            let mut theta = theta;
            if let Some(r) = r {
                b.r = r * ring(leave_u);
                b.r_pref = b.r;
                theta += spread(leave_u);
            }
            b.state = State::Circle;
            b.th = Some(t);
            b.theta = theta;
            b.p[1] = y;
            b.leave = leave_u;
            let c = th.core(y);
            b.p[0] = c[0] + b.r * theta.cos();
            b.p[2] = c[1] + b.r * theta.sin();
        }
    }

    /// `dt` of the sky's time, `real` of ours (wingbeats keep our time).
    pub fn run(&mut self, sky: &Sky, view: &View, dt: f64, real: f64) {
        self.arrivals(view, sky, dt);
        let follow = self.follow;
        // how many circle in each thermal (what a gliding bird can see from afar)
        let mut crowd: Vec<(u32, usize)> = sky.thermals.iter().map(|t| (t.id, 0)).collect();
        for b in &self.birds {
            if let (State::Circle, Some(t)) = (b.state, b.th) {
                if let Some(c) = crowd.iter_mut().find(|c| c.0 == t) {
                    c.1 += 1;
                }
            }
        }
        let mut peeled = Vec::new();
        let mut seed = self.seed;
        for b in &mut self.birds {
            match b.state {
                State::Circle => {
                    if circle(b, sky, dt) {
                        peeled.push(b.p[0] / b.p[2]);
                    }
                }
                State::Glide | State::Flap => {
                    travel(b, sky, &crowd, follow, dt, &mut seed);
                }
            }
            let flapping = b.state == State::Flap;
            b.flap += real * if flapping { 2.9 } else { 0.0 } * std::f64::consts::TAU;
        }
        self.seed = seed;
        for a in peeled {
            self.peeled.push((a / view.half_a()) as f32);
        }
        if self.peeled.len() > 16 {
            self.peeled.drain(..self.peeled.len() - 16);
        }
        let ha = view.half_a();
        self.birds.retain(|b| {
            let a = b.p[0] / b.p[2];
            a > -ha - 0.12 && b.p[2] < 9000.0 && b.p[2] > 200.0 && b.p[1] > 15.0
        });
    }

    /// Streams of birds coming in from the north, off the right of the screen.
    /// A bird or two gliding past close to the hill, big enough to name, `at` across the screen (0 the
    /// left edge, 1 the right).
    pub fn flyby(&mut self, view: &View, at: f64) {
        let z = 150.0 + 170.0 * self.rnd();
        let a = (-1.0 + 2.0 * at) * view.half_a();
        let p = [a * z, EYE + z * (0.15 + 0.45 * self.rnd()), z];
        let kind = if self.rnd() < 0.55 { 0 } else { 2 };
        // it comes in off its line and swings round onto it, banking through the turn
        let off = if self.rnd() < 0.5 { 1.1 } else { -0.9 };
        let i = self.add(p, kind, State::Glide);
        self.birds[i].heading = south() + off;
        if self.rnd() < 0.5 {
            let q = [p[0] + 25.0, p[1] + 8.0, p[2] + 30.0];
            let j = self.add(q, kind, State::Glide);
            self.birds[j].heading = south() + off * 0.8;
        }
    }

    fn arrivals(&mut self, view: &View, sky: &Sky, dt: f64) {
        self.near -= dt;
        if self.near <= 0.0 {
            self.near = 60.0 + 70.0 * self.rnd();
            self.flyby(view, 1.1);
        }
        self.arrive -= dt;
        if self.burst.is_none() && self.arrive <= 0.0 && self.birds.len() < 320 {
            // most come in low from the north and find the kettles from below, feeding their bottoms
            let mut z = 800.0 + 1800.0 * self.rnd();
            let mut y = 130.0 + 550.0 * self.rnd().powf(2.0);
            // and many make straight for the strongest kettle's bottom turns, low over the plain
            let big = sky
                .thermals
                .iter()
                .filter(|t| t.w > 1.2)
                .max_by(|a, b| a.w.partial_cmp(&b.w).unwrap_or(std::cmp::Ordering::Equal));
            if let Some(t) = big.filter(|_| self.rnd() < 0.6) {
                z = t.z + 150.0 * (self.rnd() - 0.5);
                y = t.ground + 90.0 + 110.0 * self.rnd();
            }
            let x = (view.half_a() + 0.08) * z;
            let n = 3 + (self.rnd() * 12.0) as usize;
            self.burst = Some((n, [x, y, z]));
            self.arrive = 5.0 + 12.0 * self.rnd();
        }
        if let Some((n, at)) = self.burst {
            if self.rnd() < dt * 0.6 {
                let kind = self.pick_kind();
                let p = [
                    at[0] + 40.0 * self.rnd(),
                    at[1] + 50.0 * (self.rnd() - 0.5),
                    at[2] + 120.0 * (self.rnd() - 0.5),
                ];
                let low = kind == 3 && self.rnd() < 0.7;
                let p = if low {
                    [p[0], 120.0 + 80.0 * self.rnd(), p[2]]
                } else {
                    p
                };
                self.add(p, kind, if low { State::Flap } else { State::Glide });
                self.burst = if n > 1 { Some((n - 1, at)) } else { None };
            }
        }
    }

    /// The cels to photograph: every bird's drawing at its place, the far ones first.
    pub fn cels(
        &self,
        view: &View,
        ppp: f64,
        behind: &mut Vec<crate::camera::Cel>,
        out: &mut Vec<crate::camera::Cel>,
    ) {
        let mut order: Vec<(f64, usize)> = self
            .birds
            .iter()
            .enumerate()
            .map(|(i, b)| (b.p[2], i))
            .collect();
        order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let [aw, ah] = drawings::atlas_size();
        for (_, i) in order {
            let b = &self.birds[i];
            let Some(s) = view.project(b.p) else { continue };
            let m = &MODELS[b.kind];
            let span = m.span * EXAG * view.f / b.p[2] * ppp;
            let half = 0.5 * span / 0.9;
            let x = s[0] * ppp;
            let y = s[1] * ppp;
            if x < -half || y < -half || x > view.w * ppp + half || y > view.h * ppp + half {
                continue;
            }
            let pose = match b.state {
                State::Circle => SOAR,
                // a glide that turns hard enough banks like the circling
                State::Glide if b.bank.abs() > 0.3 => SOAR,
                State::Glide => GLIDE,
                // on twos, the wingbeat in two drawings, up and down
                State::Flap => FLAP + usize::from(b.flap.rem_euclid(std::f64::consts::TAU) > 3.1),
            };
            let look_dir = b.p[0].atan2(b.p[2]);
            let rel = b.heading - look_dir;
            let turn = match (b.state, b.th) {
                (State::Circle, Some(_)) => b.turn,
                (State::Glide, _) if b.bank.abs() > 0.3 => b.bank.signum(),
                _ => -1.0,
            };
            // seen from near our own height, or from well below
            let up = (b.p[1] - EYE) / b.p[2].hypot(b.p[0]);
            let elev = usize::from(up > 0.6);
            let (cell, mirror) = drawings::index(elev, b.kind, pose, rel, turn > 0.0);
            let cx = (cell % drawings::COLS * drawings::CELL) as f32 / aw as f32;
            let cy = (cell / drawings::COLS * drawings::CELL) as f32 / ah as f32;
            let cw = drawings::CELL as f32 / aw as f32;
            let ch = drawings::CELL as f32 / ah as f32;
            let (u0, u1) = if mirror { (cx + cw, cx) } else { (cx, cx + cw) };
            let haze = ((b.p[2] - 900.0) / 7000.0).clamp(0.0, 0.55) as f32;
            // up in a cloud's base, a bird goes behind the cloud's cel
            let to = if b.p[1] > crate::sky::CLOUD_BASE - 110.0 {
                &mut *behind
            } else {
                &mut *out
            };
            to.push(crate::camera::Cel {
                at: [x as f32, y as f32],
                half: [half as f32, half as f32],
                uv0: [u0, cy],
                uv1: [u1, cy + ch],
                look: [0.84, haze, 1.0, 0.0],
            });
        }
    }

    /// How many birds circle in thermal `id`, and their mean height above its foot over its height.
    pub fn kettle(&self, sky: &Sky, id: u32) -> (usize, f64) {
        let Some(t) = sky.thermal(id) else {
            return (0, 0.0);
        };
        let mut n = 0;
        let mut h = 0.0;
        for b in &self.birds {
            if b.state == State::Circle && b.th == Some(id) {
                n += 1;
                h += ((b.p[1] - t.ground) / (t.top - t.ground).max(50.0)).clamp(0.0, 1.0);
            }
        }
        (n, if n > 0 { h / n as f64 } else { 0.0 })
    }
}

impl Default for Flock {
    fn default() -> Self {
        Flock::new()
    }
}

/// One step of a circling bird; true when it peels off the top.
fn circle(b: &mut Bird, sky: &Sky, dt: f64) -> bool {
    let Some(t) = b.th.and_then(|id| sky.thermal(id)) else {
        b.state = State::Glide;
        b.th = None;
        return false;
    };
    let lift = t.lift(b.p[1]);
    // its place on the kettle's corkscrew, which it settles into from wherever it came in
    let slot = t.slot(b.p[1]) + spread(b.leave);
    let jit = (b.theta - slot + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
        - std::f64::consts::PI;
    let settle = (dt * 0.08).min(1.0);
    let r = t.radius(b.p[1]);
    b.r += (r * ring(b.leave) * (0.85 + 0.3 * b.flap.sin().abs()) - b.r) * settle;
    b.theta = slot + jit * (1.0 - settle);
    b.turn = t.turn;
    let c = t.core(b.p[1]);
    b.p[0] = c[0] + b.r * b.theta.cos();
    b.p[2] = c[1] + b.r * b.theta.sin();
    b.heading = (-b.theta.sin() * t.turn).atan2(b.theta.cos() * t.turn);
    b.p[1] += (lift - CIRCLE_SINK) * dt;
    // at the top, or with the lift gone, it leaves on a glide south
    // above a young thermal's top a bird circles down into it; a dying one it leaves
    let spent = t.w < 0.7;
    let top = b.p[1] >= t.top - 50.0 - 220.0 * b.leave && b.p[1] <= t.top + 5.0;
    if top || spent || b.p[1] < t.ground + 25.0 {
        b.state = State::Glide;
        b.done = b.th;
        b.th = None;
        return top;
    }
    false
}

/// Where round the kettle's corkscrew a bird keeps (rad from its slot): the kettle is two strands of
/// birds half a turn apart, each a crowd a sixth of a turn wide, so it churns round its axis as a
/// crowd and still reads as a corkscrew.
fn spread(leave: f64) -> f64 {
    let strand = if (leave * 17.0).fract() < 0.5 {
        0.0
    } else {
        std::f64::consts::PI
    };
    strand + 1.1 * (leave - 0.5)
}

/// How far out from the kettle's axis a bird keeps, as a share of its radius there.
fn ring(leave: f64) -> f64 {
    0.7 + 0.45 * (leave * 7.0).fract()
}

/// How a gliding bird weighs a thermal it might make for (lower is better), or None when it can't see or
/// reach it: a kettle is seen from kilometres off, warm air alone only close by or where a finger warms it.
fn appeal(b: &Bird, t: &Thermal, crowd: &[(u32, usize)], follow: bool) -> Option<f64> {
    if t.w < 0.9 || b.done == Some(t.id) {
        return None;
    }
    let c = t.core(b.p[1]);
    let d = ((c[0] - b.p[0]).powi(2) + (c[1] - b.p[2]).powi(2)).sqrt();
    let birds = crowd.iter().find(|c| c.0 == t.id).map_or(0, |c| c.1);
    let warmed = t.finger.is_some() || t.held > 0.0;
    let seen = if (follow && birds >= 2) || warmed {
        6000.0
    } else {
        800.0
    };
    let ahead = c[0] < b.p[0] + 400.0;
    let reach = (b.p[1] - t.ground - 40.0) / GLIDE_SINK * GLIDE_V;
    let ok = d < seen && ahead && d < reach && b.p[1] < t.top + 600.0;
    // the nearer and the busier, the likelier: a bird goes where it sees the most lift for the way
    let pull = if warmed { 0.08 } else { 1.0 } / (1.0 + 0.04 * birds as f64);
    ok.then_some(d * pull)
}

/// One step of a gliding or flapping bird: on south, toward a kettle if it sees one.
fn travel(b: &mut Bird, sky: &Sky, crowd: &[(u32, usize)], follow: bool, dt: f64, seed: &mut u64) {
    // a thermal to make for: one where birds circle (seen from kilometres off), or one it is already in
    if b.th
        .and_then(|id| sky.thermal(id))
        .is_none_or(|t| t.w < 0.9)
    {
        b.th = None;
        let mut best: Option<(f64, u32)> = None;
        for t in &sky.thermals {
            if let Some(score) = appeal(b, t, crowd, follow) {
                if best.is_none_or(|bb| score < bb.0) {
                    best = Some((score, t.id));
                }
            }
        }
        b.th = best.map(|bb| bb.1);
    }
    let mut want = south();
    if let Some(t) = b.th.and_then(|id| sky.thermal(id)) {
        let c = t.core(b.p[1]);
        let d = ((c[0] - b.p[0]).powi(2) + (c[1] - b.p[2]).powi(2)).sqrt();
        if d < t.radius(b.p[1]) + 30.0 {
            // in: it starts to circle, the way the others go
            b.state = State::Circle;
            b.theta = (b.p[2] - c[1]).atan2(b.p[0] - c[0]);
            b.r = d.max(20.0);
            b.leave = rnd(seed);
            return;
        }
        want = (c[0] - b.p[0]).atan2(c[1] - b.p[2]);
    }
    let mut turn = want - b.heading;
    while turn > std::f64::consts::PI {
        turn -= std::f64::consts::TAU;
    }
    while turn < -std::f64::consts::PI {
        turn += std::f64::consts::TAU;
    }
    let step = turn.clamp(-0.5 * dt, 0.5 * dt);
    b.heading += step;
    // heading round to the left seen from above is turning counter-clockwise: `turn` -1
    b.bank += (-step / (0.5 * dt).max(1e-6) - b.bank) * (dt * 0.5).min(1.0);
    // a harrier flaps and glides in turn, low; anyone too low with nothing in reach flaps
    b.beat += dt;
    let low = b.p[1] < 170.0 && b.th.is_none();
    let harrier = b.kind == 3;
    let flapping = if harrier {
        (b.beat % 14.0) < 6.0 || low
    } else {
        low
    };
    b.state = if flapping { State::Flap } else { State::Glide };
    let (v, sink) = if flapping {
        (FLAP_V, if b.p[1] < 140.0 { -0.4 } else { 0.1 })
    } else {
        (GLIDE_V, GLIDE_SINK)
    };
    b.p[0] += (b.heading.sin() * v - WIND) * dt;
    b.p[2] += b.heading.cos() * v * dt;
    b.p[1] -= sink * dt;
    let _ = EYE;
}
