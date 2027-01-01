//! The pack: three wolves that lope round the ring out of reach, stop to stare at it, and run at the place
//! they think weakest, a back turned or a bull's empty place; horns turned to them, they balk and fall back.
//! A wolf chooses its place as it stops to stare, so a calf near a weak place starts before the run.
//! A charge that catches one sends it tumbling off. When the pack's nerve is spent they leave up the slope,
//! one by one; after the herd's rest they come back over the ridge.

use crate::herd::{bearing, dist, ox_at, slot_angle, turn, Kind, Phase, Rng, World, N, R};
use std::f64::consts::{PI, TAU};

pub const PACK: usize = 3;
/// Where the ridge is that they come over and leave by (m, on the ground).
pub const RIDGE: [f64; 2] = [3.0, 26.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Circle,
    Stare,
    Run,
    Recoil,
    Fled,
    Chase,
    Leave,
    Away,
    Come,
}

impl State {
    pub const ALL: [State; 9] = [
        State::Circle,
        State::Stare,
        State::Run,
        State::Recoil,
        State::Fled,
        State::Chase,
        State::Leave,
        State::Away,
        State::Come,
    ];
    pub fn code(self) -> u8 {
        State::ALL.iter().position(|s| *s == self).unwrap_or(0) as u8
    }
    pub fn from_code(c: u8) -> State {
        State::ALL.get(c as usize).copied().unwrap_or(State::Circle)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Wolf {
    pub at: [f64; 2],
    /// Which way it looks (rad).
    pub head: f64,
    /// How fast it is going (m/s), for its legs.
    pub speed: f64,
    pub state: State,
    /// Seconds into its state.
    pub t: f64,
    /// The slot it runs at, the calf it chases.
    pub target: u8,
    /// Round the ring which way (+1 or -1), and how far out.
    pub dir: f64,
    pub orbit: f64,
    /// Its legs' cycle, and a tumble (1 fading to 0) after a charge caught it.
    pub gait: f64,
    pub tumble: f64,
    /// How long it stares, and whether it has feinted on this run.
    pub wait: f64,
    pub feinted: bool,
}

#[derive(Clone, Debug)]
pub struct Wolves {
    pub w: [Wolf; PACK],
}

/// The circle they lope on: wider across the picture than deep, so a wolf at the sides stays in view.
/// In front of the ring (toward the camera) it is flatter, so no wolf runs under the lens.
fn orbit_point(a: f64, r: f64) -> [f64; 2] {
    let z = a.sin();
    [
        r * 0.66 * a.cos(),
        r * if z < 0.0 { 0.76 } else { 1.05 } * z,
    ]
}

impl Wolves {
    pub fn new(rng: &mut Rng) -> Wolves {
        Wolves {
            w: std::array::from_fn(|i| {
                let a = -PI / 2.0 + 0.9 + TAU * i as f64 / PACK as f64 + rng.range(-0.3, 0.3);
                let orbit = rng.range(5.6, 6.6);
                Wolf {
                    at: orbit_point(a, orbit),
                    head: a + PI / 2.0,
                    speed: 2.5,
                    state: State::Circle,
                    t: rng.range(0.0, 3.0),
                    target: 0,
                    dir: if i % 2 == 0 { 1.0 } else { -1.0 },
                    orbit,
                    gait: rng.range(0.0, 1.0),
                    tumble: 0.0,
                    wait: 1.2,
                    feinted: false,
                }
            }),
        }
    }

    /// A new round: each comes back over the ridge, a little apart.
    pub fn come_back(&mut self, rng: &mut Rng) {
        for (i, w) in self.w.iter_mut().enumerate() {
            w.at = [
                RIDGE[0] + 3.0 * (i as f64 - 1.0),
                RIDGE[1] + rng.range(0.0, 2.0),
            ];
            w.state = State::Come;
            w.t = -0.8 * i as f64;
            w.orbit = rng.range(5.6, 6.6);
            w.tumble = 0.0;
        }
    }

    /// The nearest wolf an ox at `at` facing out along `out` can see and would turn to.
    pub fn nearest_seen(&self, at: [f64; 2], out: f64) -> Option<[f64; 2]> {
        let mut best = None;
        let mut bd = 9.5;
        for w in &self.w {
            if matches!(w.state, State::Away | State::Leave | State::Chase) {
                continue;
            }
            let d = dist(at, w.at);
            if d < bd && turn(out, bearing(at, w.at)).abs() < 1.7 {
                bd = d;
                best = Some(w.at);
            }
        }
        best
    }

    /// A wolf close in front of an ox at `at` facing `face`, within `reach`.
    pub fn close_in_front(&self, at: [f64; 2], face: f64, reach: f64) -> Option<[f64; 2]> {
        self.w
            .iter()
            .filter(|w| matches!(w.state, State::Stare | State::Circle | State::Run))
            .find(|w| dist(at, w.at) < reach && turn(face, bearing(at, w.at)).abs() < 0.45)
            .map(|w| w.at)
    }

    /// The wolf a charging ox at `at` runs into, if any.
    pub fn struck(&self, at: [f64; 2]) -> Option<usize> {
        self.w.iter().position(|w| {
            dist(at, w.at) < 1.25
                && matches!(
                    w.state,
                    State::Circle | State::Stare | State::Run | State::Recoil
                )
        })
    }

    /// Wolf `i` caught by a charge from `from`: it tumbles and runs off.
    pub fn drive_off(&mut self, i: usize, from: [f64; 2], rng: &mut Rng) {
        let w = &mut self.w[i];
        w.state = State::Fled;
        w.t = 0.0;
        w.tumble = 1.0;
        w.head = bearing(from, w.at) + rng.range(-0.3, 0.3);
        w.orbit = rng.range(6.0, 7.0);
    }
}

/// One step of the pack.
pub fn step(world: &mut World, dt: f64) {
    for i in 0..PACK {
        world.pack.w[i].t += dt;
        let w = world.pack.w[i];
        match w.state {
            State::Circle => circle(world, i, dt),
            State::Stare => stare(world, i, dt),
            State::Run => run(world, i, dt),
            State::Recoil | State::Fled => fall_back(world, i, dt),
            State::Chase => chase(world, i, dt),
            State::Leave => leave(world, i, dt),
            State::Away => world.pack.w[i].speed = 0.0,
            State::Come => come(world, i, dt),
        }
        let w = &mut world.pack.w[i];
        w.tumble = (w.tumble - dt * 1.4).max(0.0);
        // the legs step as fast as the feet must to stay planted while the body goes over them
        w.gait = (w.gait + dt * w.speed / (TAU * stride(w.speed))).fract();
        if world.phase != Phase::Siege
            && !matches!(
                w.state,
                State::Leave | State::Away | State::Chase | State::Come
            )
        {
            w.state = State::Leave;
            w.t = -0.9 * i as f64;
        }
    }
}

fn go(w: &mut Wolf, to: [f64; 2], speed: f64, dt: f64) -> f64 {
    let d = [to[0] - w.at[0], to[1] - w.at[1]];
    let l = d[0].hypot(d[1]);
    let want = d[1].atan2(d[0]);
    if l > 1e-3 {
        let s = (speed * dt).min(l);
        w.at[0] += d[0] / l * s;
        w.at[1] += d[1] / l * s;
        w.head += turn(w.head, want).clamp(-7.0 * dt, 7.0 * dt);
    }
    w.speed += (if l > 0.05 { speed } else { 0.0 } - w.speed) * (1.0 - (-dt * 6.0).exp());
    l
}

fn circle(world: &mut World, i: usize, dt: f64) {
    let others_running = world
        .pack
        .w
        .iter()
        .filter(|o| matches!(o.state, State::Run | State::Stare))
        .count();
    let rng = &mut world.rng;
    let w = &mut world.pack.w[i];
    let a = (w.at[1] / 1.05).atan2(w.at[0] / 0.66);
    let ahead = a + w.dir * 0.42;
    let to = orbit_point(ahead, w.orbit);
    // slower across the near side, where it looks the herd's front over
    let near = w.at[1] < -2.0;
    go(w, to, if near { 1.9 } else { 3.2 }, dt);
    if rng.chance(0.05, dt) {
        w.dir = -w.dir;
    }
    // bolder as the round goes on; a second wolf joins a first's rush now and then; most runs come from
    // the near side, where the herd's front stands (and the camera sees them come across the snow)
    let bold = if near { 2.2 } else { 0.35 } * if others_running > 0 { 0.16 } else { 0.24 };
    if w.t > 2.0 && others_running < 2 && rng.chance(bold, dt) {
        w.state = State::Stare;
        w.t = 0.0;
        w.wait = rng.range(1.1, 1.9);
        let at = w.at;
        world.event(Kind::Stare, at, N);
        // it chooses its place now and stares at it; if that place would let it in, a calf there starts
        let k = pick(world, at);
        world.pack.w[i].target = k as u8;
        let to = meet(world, k);
        if !world.defended(to).1 {
            world.startle(to);
            world.event(Kind::Warn, to, k);
        }
    }
}

/// How weak the ring looks at slot `k` to a wolf at `at`: a back turned, an empty place.
fn weakness(world: &World, k: usize, at: [f64; 2]) -> f64 {
    let o = &world.oxen[k];
    let here = ox_at(k, o);
    let mut s = turn(o.face, bearing(here, at)).abs();
    if !o.home() {
        s += 2.5;
    }
    if o.graze > 0.5 {
        s += 1.2;
    }
    s - 0.35 * dist(here, at)
}

fn pick(world: &mut World, at: [f64; 2]) -> usize {
    let b = bearing([0.0, 0.0], at);
    let mut best = (0, f64::NEG_INFINITY);
    for k in 0..N {
        let off = turn(slot_angle(k), b).abs();
        if off > 1.2 {
            continue;
        }
        let s = weakness(world, k, at) + world.rng.range(0.0, 0.6);
        if s > best.1 {
            best = (k, s);
        }
    }
    best.0
}

fn stare(world: &mut World, i: usize, dt: f64) {
    let w = &mut world.pack.w[i];
    let b = bearing(w.at, [0.0, 0.0]);
    w.head += turn(w.head, b).clamp(-4.0 * dt, 4.0 * dt);
    w.speed *= (-dt * 5.0).exp();
    if w.t >= w.wait {
        let w = &mut world.pack.w[i];
        w.state = State::Run;
        w.t = 0.0;
        w.feinted = false;
    }
}

/// Where a run at slot `k` meets the ring: just in front of the ox's place.
fn meet(world: &World, k: usize) -> [f64; 2] {
    let a = slot_angle(k);
    let o = &world.oxen[k];
    let here = ox_at(k, o);
    let r = R + 1.15;
    if o.home() {
        [here[0] + 1.15 * a.cos(), here[1] + 1.15 * a.sin()]
    } else {
        [r * a.cos(), r * a.sin()]
    }
}

fn run(world: &mut World, i: usize, dt: f64) {
    let k = world.pack.w[i].target as usize % N;
    let to = meet(world, k);
    let left = go(&mut world.pack.w[i], to, 7.2, dt);
    // halfway in, a feint: it swerves to the neighbour if that one looks weaker
    if left < 2.6 && !world.pack.w[i].feinted {
        world.pack.w[i].feinted = true;
        let at = world.pack.w[i].at;
        for n in [(k + 1) % N, (k + N - 1) % N] {
            if weakness(world, n, at) > weakness(world, k, at) + 0.4 && world.rng.unit() < 0.5 {
                world.pack.w[i].target = n as u8;
            }
        }
    }
    if left < 0.25 {
        contact(world, i, to);
    }
}

fn contact(world: &mut World, i: usize, at: [f64; 2]) {
    let (k, faced) = world.defended(at);
    if faced {
        world.oxen[k].hook = 1.0;
        world.spend(World::balk_cost());
        world.event(Kind::Balk, at, k);
        let w = &mut world.pack.w[i];
        w.state = State::Recoil;
        w.t = 0.0;
        return;
    }
    match world.bolt(at) {
        Some(c) => {
            world.event(Kind::Breach, at, k);
            let w = &mut world.pack.w[i];
            w.state = State::Chase;
            w.target = c as u8;
            w.t = 0.0;
        }
        None => {
            let w = &mut world.pack.w[i];
            w.state = State::Recoil;
            w.t = 0.0;
        }
    }
}

/// How long a balked wolf starts back from the horns, still facing them, before it wheels away (s).
pub const FLINCH: f64 = 0.7;

fn fall_back(world: &mut World, i: usize, dt: f64) {
    let w = &mut world.pack.w[i];
    let a = bearing([0.0, 0.0], w.at);
    let fled = w.state == State::Fled;
    if !fled && w.t < FLINCH {
        // the start back: a jump away from the horns, eyes still on them, then a pause before it turns
        let back = 3.2 * (1.0 - w.t / FLINCH).max(0.0);
        w.at[0] += a.cos() * back * dt;
        w.at[1] += a.sin() * back * dt;
        w.speed *= (-dt * 8.0).exp();
        return;
    }
    let r = if fled { w.orbit + 1.8 } else { w.orbit };
    let to = orbit_point(a, r);
    let speed = if fled { 8.0 } else { 5.5 };
    let left = go(w, to, speed, dt);
    if fled {
        // runs looking back over its shoulder at the bull
        w.head = bearing(w.at, to);
    }
    if left < 0.3 || w.t > 3.0 + FLINCH {
        w.state = State::Circle;
        w.t = if fled { -2.5 } else { 0.0 };
    }
}

fn chase(world: &mut World, i: usize, dt: f64) {
    let c = world.pack.w[i].target as usize % world.calves.len();
    let calf = world.calves[c].at;
    let w = &mut world.pack.w[i];
    let behind = [calf[0] - 1.0 * w.head.cos(), calf[1] - 1.0 * w.head.sin()];
    go(w, behind, 6.0, dt);
    if w.at[0].hypot(w.at[1]) > 14.5 {
        w.state = State::Away;
        w.t = 0.0;
    }
}

fn leave(world: &mut World, i: usize, dt: f64) {
    let w = &mut world.pack.w[i];
    if w.t < 0.0 {
        // still watching the ring before it turns away
        let b = bearing(w.at, [0.0, 0.0]);
        w.head += turn(w.head, b).clamp(-3.0 * dt, 3.0 * dt);
        w.speed *= (-dt * 4.0).exp();
        return;
    }
    // round the ring, never through it: a wolf in front goes out to the side first
    let ridge = [RIDGE[0] + 3.0 * (i as f64 - 1.0), RIDGE[1]];
    let side = if w.at[0] < 0.0 { -1.0 } else { 1.0 };
    let to = if w.at[1] < 4.5 && w.at[0].abs() < 6.5 {
        [side * 7.5, w.at[1].max(-2.0) + 3.0]
    } else {
        ridge
    };
    let left = go(w, to, 3.4, dt);
    if to == ridge && left < 0.5 {
        w.state = State::Away;
        w.t = 0.0;
    }
}

fn come(world: &mut World, i: usize, dt: f64) {
    let w = &mut world.pack.w[i];
    if w.t < 0.0 {
        return;
    }
    let a = bearing([0.0, 0.0], w.at);
    let to = orbit_point(a, w.orbit);
    if go(w, to, 4.0, dt) < 0.5 {
        w.state = State::Circle;
        w.t = 0.0;
    }
}

/// How far a wolf's foot swings either side of its hip at `speed` (m).
pub fn stride(speed: f64) -> f64 {
    (0.1 + 0.06 * speed.max(0.0)).min(0.5)
}

/// Whether wolf `i` is somewhere it can be seen (not off beyond the ridge).
pub fn shown(w: &Wolf) -> bool {
    w.state != State::Away
}
