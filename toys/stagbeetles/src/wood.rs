//! The oak's branch, the sap weeping from it, and the stag beetles on it: what they do, on the rules the
//! studies give (`SOURCES.md`). Males fly in at dusk and walk to the sap; two that meet size each other up,
//! and the smaller often backs off; otherwise they lock jaws and wrestle, and the winner (most often the
//! bigger) lifts the loser off the bark and lets it go in the air. The loser falls, and some seconds later
//! flies back.
//!
//! Units: centimetres and seconds. x runs along the branch (right), y away from the camera, z up.

use crate::beetle::{Act, Beetle, Sex};

/// The rules, as the sheet's switches name them.
pub const RULES: [&str; 3] = ["Smell the sap", "Size each other up", "Claws hold the bark"];
pub const SAP_RULE: usize = 0;
pub const ASSESS: usize = 1;
pub const GRIP: usize = 2;

/// Where the sap weeps from the bark (x, cm).
pub const SAP_X: f64 = 1.0;
/// How far along the branch the beetles go either way (cm).
pub const REACH: f64 = 7.5;
/// Gravity (cm/s²).
const G: f64 = 981.0;
/// How far below the branch a fallen beetle is out of the picture (cm).
const GONE_BELOW: f64 = 26.0;

/// The branch's centre line height and radius at `x` (cm). Mirrored in `branch.wgsl`.
pub fn branch(x: f64) -> (f64, f64) {
    let zc = -0.06 * x + 0.45 * (0.21 * x + 0.5).sin() - 3.02;
    let r = 6.4 + 0.25 * (0.13 * x + 1.1).sin();
    (zc, r)
}

/// The height of the branch's top (cm).
pub fn top(x: f64) -> f64 {
    let (zc, r) = branch(x);
    zc + r
}

/// How far a beetle reaches along the bark toward `x` from where it stands (cm): to its antlers' tips if
/// it faces nearly that way (or is turning to), else to the end of its wing cases.
pub fn reach(b: &Beetle, x: f64) -> f64 {
    let toward = b.yaw.cos() * (x - b.x).signum();
    b.size * if toward > -0.3 { 3.9 } else { 2.3 }
}

/// The top's slope (rise over run).
pub fn slope(x: f64) -> f64 {
    (top(x + 0.2) - top(x - 0.2)) / 0.4
}

/// What happened this step, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a beetle came down on the bark
    Land { x: f64 },
    /// two locked males shoved
    Clash { force: f64 },
    /// the loser's claws tore from the bark
    Tear,
    /// the winner let the loser go in the air
    Throw,
    /// a beetle fell out of the picture
    Thud,
    /// one backed off
    Retreat,
    /// two squared up
    Square,
}

/// A small, fast, seeded random source.
#[derive(Clone)]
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
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
}

/// What the sound reads each step: how many fly, and how far the fights have gone (0..1 each).
#[derive(Clone, Copy, Default, Debug)]
pub struct Mood {
    pub flying: f64,
    pub squaring: f64,
    pub wrestling: f64,
    pub lifting: f64,
}

pub struct Wood {
    pub beetles: Vec<Beetle>,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    rng: Rng,
    /// seconds with fewer than two males on the bark
    lonely: f64,
}

impl Default for Wood {
    fn default() -> Wood {
        Wood::new()
    }
}

impl Wood {
    /// The evening as it opens: two males already locked at the sap, a third flying in, a fourth out of
    /// sight.
    pub fn new() -> Wood {
        let mut b = vec![
            Beetle::new(0, Sex::Male, 1.08, SAP_X - 2.9),
            Beetle::new(1, Sex::Male, 0.97, SAP_X + 2.9),
            Beetle::new(2, Sex::Male, 0.9, -5.0),
            Beetle::new(3, Sex::Male, 1.0, 8.0),
        ];
        b[0].yaw = 0.0;
        b[1].yaw = std::f64::consts::PI;
        b[0].act = Act::Grapple {
            rival: 1,
            t: 1.2,
            dur: 4.2,
            win: true,
        };
        b[1].act = Act::Grapple {
            rival: 0,
            t: 1.2,
            dur: 4.2,
            win: false,
        };
        b[0].rear = 0.6;
        b[1].rear = 0.6;
        b[0].open = 0.4;
        b[1].open = 0.4;
        b[2].act = Act::Fly {
            t: 0.0,
            dur: 6.0,
            from: [9.0, 3.0, 14.5],
            to: [-7.5, 0.0, top(-7.5)],
            land: true,
        };
        b[3].act = Act::Away { t: 9.0 };
        Wood {
            beetles: b,
            on: [true; 3],
            events: Vec::with_capacity(16),
            rng: Rng::new(0x57A6),
            lonely: 0.0,
        }
    }

    /// One step of `dt` seconds.
    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        for i in 0..self.beetles.len() {
            self.step(i, dt);
        }
        self.meet();
        self.keep_company(dt);
    }

    /// The mood the fights are in now.
    pub fn mood(&self) -> Mood {
        let mut m = Mood::default();
        for b in &self.beetles {
            match b.act {
                Act::Fly { .. } => m.flying += 1.0,
                Act::Square { .. } => m.squaring = 1.0,
                Act::Grapple { .. } => m.wrestling = 1.0,
                Act::Lift { .. } => m.lifting = 1.0,
                _ => {}
            }
        }
        m
    }

    fn step(&mut self, i: usize, dt: f64) {
        let act = self.beetles[i].act;
        match act {
            Act::Fly {
                t,
                dur,
                from,
                to,
                land,
            } => self.fly(i, dt, t, dur, from, to, land),
            Act::Walk { goal } => self.walk(i, dt, goal),
            Act::Drink => self.drink(i, dt),
            Act::Square { rival, t } => self.square(i, dt, rival, t),
            Act::Grapple { rival, t, dur, win } => self.grapple(i, dt, rival, t, dur, win),
            Act::Lift { rival, t } => self.lift(i, dt, rival, t),
            Act::Held { by } => self.held(i, by),
            Act::Fall { v, spin } => self.fall(i, dt, v, spin),
            Act::Away { t } => self.away(i, dt, t),
            Act::Retreat { t } => self.retreat(i, dt, t),
            Act::Carried => {}
        }
        let b = &mut self.beetles[i];
        b.wing += dt;
        if !b.p.iter().all(|v| v.is_finite()) {
            *b = Beetle::new(b.id, b.sex, b.size, 0.0);
            b.act = Act::Away { t: 3.0 };
        }
    }

    #[allow(clippy::too_many_arguments)] // a flight is all of these, as the act holds them
    fn fly(
        &mut self,
        i: usize,
        dt: f64,
        t: f64,
        dur: f64,
        from: [f64; 3],
        to: [f64; 3],
        land: bool,
    ) {
        let t = t + dt;
        let u = (t / dur).clamp(0.0, 1.0);
        let b = &mut self.beetles[i];
        // a slow, lumbering flight on a wandering path, high over whoever is on the bark until it's over its
        // place, then down onto it
        let e = u * u * (3.0 - 2.0 * u);
        let d = ((u - 0.55) / 0.45).clamp(0.0, 1.0);
        let down = d * d * (3.0 - 2.0 * d);
        let wob = (1.0 - u) * 1.6;
        let ph = b.id as f64 * 1.7 + t * 2.3;
        b.p = [
            from[0] + (to[0] - from[0]) * e + wob * ph.sin(),
            from[1] + (to[1] - from[1]) * e + wob * 0.6 * (ph * 0.7).cos(),
            from[2]
                + (to[2] - from[2]) * if land { down } else { e }
                + wob * 0.8 * (ph * 1.3).sin(),
        ];
        let dx = to[0] - from[0];
        b.yaw = if dx >= 0.0 { 0.0 } else { std::f64::consts::PI };
        b.x = b.p[0];
        b.y = b.p[1];
        // someone took the place while it flew: it goes round again instead of landing on them
        let taken = land
            && t >= dur
            && (0..self.beetles.len()).any(|j| {
                j != i
                    && self.beetles[j].on_bark()
                    && (to[0] - self.beetles[j].x).abs() < self.room(i, j)
            });
        if taken {
            self.take_off(i);
            return;
        }
        let b = &mut self.beetles[i];
        if t >= dur {
            if land {
                b.x = to[0].clamp(-REACH, REACH);
                b.y = 0.0;
                b.act = Act::Walk { goal: b.x };
                b.settle();
                self.events.push(Event::Land { x: b.x });
            } else {
                b.act = Act::Away {
                    t: 7.0 + 6.0 * self.rng.unit(),
                };
            }
        } else {
            b.act = Act::Fly {
                t,
                dur,
                from,
                to,
                land,
            };
        }
    }

    /// Where a beetle wants to be on the bark: the sap, if the rule holds; else wherever it wanders.
    fn goal_for(&mut self, i: usize) -> f64 {
        let b = &self.beetles[i];
        if self.on[SAP_RULE] {
            // a male comes to the sap from the side he's on, and stops a body's length short of it
            let side = if b.x < SAP_X { -1.0 } else { 1.0 };
            SAP_X + side * 3.3
        } else {
            self.rng.range(-REACH, REACH)
        }
    }

    fn walk(&mut self, i: usize, dt: f64, goal: f64) {
        let sap = self.on[SAP_RULE];
        let b = &self.beetles[i];
        let d = goal - b.x;
        if d.abs() < 0.15 {
            if sap && (b.x - SAP_X).abs() < 3.0 {
                self.beetles[i].act = Act::Drink;
            } else {
                let g = self.goal_for(i);
                self.beetles[i].act = Act::Walk { goal: g };
            }
            return;
        }
        let want = if d > 0.0 { 0.0 } else { std::f64::consts::PI };
        let step = d.signum() * (1.6 * b.size * dt).min(d.abs());
        let blocked = self.blocked(i, b.x + step);
        let b = &mut self.beetles[i];
        // someone in the way: it waits (two free males meet; the others move on in time)
        if !blocked && b.turn_to(want, dt) {
            b.x += step;
            b.gait += dt * 1.6;
        }
        b.relax(dt);
    }

    /// The room beetle `i` keeps from beetle `j` along the bark: how far each reaches toward the other (its
    /// antlers if it faces that way, else its back), and a little more, so no two puppets share the picture.
    fn room(&self, i: usize, j: usize) -> f64 {
        let (a, b) = (&self.beetles[i], &self.beetles[j]);
        reach(a, b.x) + reach(b, a.x) + 0.3
    }

    /// Whether beetle `i` at `x` would be inside the room of another on the bark that it's nearer to than
    /// it is now.
    fn blocked(&self, i: usize, x: f64) -> bool {
        let now = self.beetles[i].x;
        (0..self.beetles.len()).any(|j| {
            let Some(at) = self.place(j) else {
                return false;
            };
            j != i && (x - at).abs() < self.room(i, j) && (x - at).abs() < (now - at).abs()
        })
    }

    /// Where beetle `j` is (or is about to be) on the bark, if it's there or landing.
    fn place(&self, j: usize) -> Option<f64> {
        let o = &self.beetles[j];
        match o.act {
            Act::Fly { to, land: true, .. } => Some(to[0]),
            _ if o.on_bark() => Some(o.x),
            _ => None,
        }
    }

    /// The nearest place to `x` on the bark where beetle `i` can land without landing on anyone, if any.
    fn clear(&self, i: usize, x: f64) -> Option<f64> {
        let free = |c: f64| {
            (0..self.beetles.len()).all(|j| {
                j == i
                    || self
                        .place(j)
                        .is_none_or(|at| (c - at).abs() >= self.room(i, j) + 0.5)
            })
        };
        for k in 0..40 {
            let d = 0.5 * (k / 2) as f64 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let c = (x + d).clamp(-REACH, REACH);
            if free(c) {
                return Some(c);
            }
        }
        None
    }

    fn drink(&mut self, i: usize, dt: f64) {
        let sap = self.on[SAP_RULE];
        let b = &mut self.beetles[i];
        b.relax(dt);
        if b.sex == Sex::Male && !sap {
            // the smell gone, he wanders off
            let g = self.goal_for(i);
            self.beetles[i].act = Act::Walk { goal: g };
            return;
        }
        // head toward the sap
        let want = if SAP_X > b.x {
            0.0
        } else {
            std::f64::consts::PI
        };
        if b.sex == Sex::Male {
            b.turn_to(want, dt);
        }
    }

    /// Two males near each other on the bark square up.
    fn meet(&mut self) {
        let n = self.beetles.len();
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (&self.beetles[i], &self.beetles[j]);
                if a.sex != Sex::Male || b.sex != Sex::Male || !a.free() || !b.free() {
                    continue;
                }
                // (farther than the room two facing keep, so they meet before they stop)
                let reach = 4.0 * (a.size + b.size) + 0.8;
                if (a.x - b.x).abs() < reach {
                    self.beetles[i].act = Act::Square { rival: j, t: 0.0 };
                    self.beetles[j].act = Act::Square { rival: i, t: 0.0 };
                    self.events.push(Event::Square);
                }
            }
        }
    }

    fn square(&mut self, i: usize, dt: f64, rival: usize, t: f64) {
        let t = t + dt;
        let rx = self.beetles[rival].x;
        // closer than two facing keep (it came on one's back, and he turned): each steps back a little
        let back = (self.room(i, rival) - (rx - self.beetles[i].x).abs()).max(0.0);
        let b = &mut self.beetles[i];
        let want = if rx > b.x { 0.0 } else { std::f64::consts::PI };
        b.turn_to(want, dt);
        if back > 0.0 {
            b.x -= (rx - b.x).signum() * (0.5 * back).min(1.2 * dt);
            b.x = b.x.clamp(-REACH, REACH);
        }
        // up on the hind legs, jaws wide
        b.rear += (0.85 - b.rear) * (dt * 3.0).min(1.0);
        b.open += (1.0 - b.open) * (dt * 4.0).min(1.0);
        b.act = Act::Square { rival, t };
        // the larger of the two decides when the sizing up is over
        if t < 1.4 || i > rival {
            return;
        }
        let (si, sr) = (self.beetles[i].size, self.beetles[rival].size);
        let (small, big) = if si < sr { (i, rival) } else { (rival, i) };
        let ratio = si.min(sr) / si.max(sr);
        if self.on[ASSESS] && ratio < 0.9 && self.rng.unit() < 0.8 {
            // the smaller one has seen enough
            self.beetles[small].act = Act::Retreat { t: 0.0 };
            let g = self.goal_for(big);
            self.beetles[big].act = Act::Walk { goal: g };
            self.events.push(Event::Retreat);
            return;
        }
        let p = si.powi(4) / (si.powi(4) + sr.powi(4));
        let win = self.rng.unit() < p;
        let dur = self.rng.range(2.5, 5.0);
        self.beetles[i].act = Act::Grapple {
            rival,
            t: 0.0,
            dur,
            win,
        };
        self.beetles[rival].act = Act::Grapple {
            rival: i,
            t: 0.0,
            dur,
            win: !win,
        };
    }

    fn grapple(&mut self, i: usize, dt: f64, rival: usize, t: f64, dur: f64, win: bool) {
        let t = t + dt;
        let grip = self.on[GRIP];
        let (a, r) = (&self.beetles[i], &self.beetles[rival]);
        // locked jaw to jaw: their heads meet half way, and the pair sways as one pushes, then the other
        let gap = 2.45 * (a.size + r.size);
        let mid = 0.5 * (a.x + r.x);
        let side = if a.x < r.x { -1.0 } else { 1.0 };
        let shove = 0.55 * (t * 2.6 + i.min(rival) as f64).sin() * if win { 1.0 } else { -1.0 };
        let target = mid + side * gap * 0.5 + shove * 0.3;
        let b = &mut self.beetles[i];
        b.x += (target - b.x) * (dt * 5.0).min(1.0);
        b.x = b.x.clamp(-REACH, REACH);
        b.rear += (0.55 + 0.25 * (t * 2.6).sin().abs() - b.rear) * (dt * 4.0).min(1.0);
        b.open += (0.3 - b.open) * (dt * 5.0).min(1.0);
        b.gait += dt * 0.6;
        b.act = Act::Grapple { rival, t, dur, win };
        // a shove each time the sway turns
        let before = ((t - dt) * 2.6 / std::f64::consts::PI).floor();
        if win && (t * 2.6 / std::f64::consts::PI).floor() != before {
            self.events.push(Event::Clash {
                force: 0.6 + 0.4 * self.beetles[i].size,
            });
        }
        if !win {
            return;
        }
        // without claws to hold the bark, the first hard shove pushes the loser off
        if !grip && t > 0.9 {
            let v = [-side * 30.0, -25.0, 40.0];
            self.drop_off(rival, v);
            let g = self.goal_for(i);
            self.beetles[i].act = Act::Walk { goal: g };
            return;
        }
        if t >= dur {
            self.beetles[i].act = Act::Lift { rival, t: 0.0 };
            self.beetles[rival].act = Act::Held { by: i };
        }
    }

    fn lift(&mut self, i: usize, dt: f64, rival: usize, t: f64) {
        let t = t + dt;
        let grip = self.on[GRIP];
        // the loser's claws hold the bark a while before they tear free
        let hold = if grip { 0.9 } else { 0.0 };
        let b = &mut self.beetles[i];
        let up = ((t - hold) / 1.1).clamp(0.0, 1.0);
        b.rear += (0.7 + 0.75 * up - b.rear) * (dt * 6.0).min(1.0);
        b.open += (0.25 - b.open) * (dt * 5.0).min(1.0);
        b.act = Act::Lift { rival, t };
        if grip && t - dt < hold && t >= hold {
            self.events.push(Event::Tear);
        }
        if t >= hold + 1.5 {
            // let go high in the air: the winner flicks its head up
            let face = self.beetles[i].face();
            let v = [face * 35.0, -45.0, 95.0];
            self.drop_off(rival, v);
            self.events.push(Event::Throw);
            self.beetles[i].rear = 1.0;
            let g = self.goal_for(i);
            self.beetles[i].act = Act::Walk { goal: g };
        }
    }

    fn held(&mut self, i: usize, by: usize) {
        let lifter = &self.beetles[by];
        let ok = matches!(lifter.act, Act::Lift { rival, .. } if rival == i);
        if !ok {
            // its lifter was taken away: it drops back onto the bark
            let b = &mut self.beetles[i];
            b.settle();
            b.act = Act::Walk { goal: b.x };
            return;
        }
        let tip = lifter.jaw_tip();
        let up = lifter.rear;
        let face = lifter.face();
        let b = &mut self.beetles[i];
        b.p = tip;
        b.x = tip[0];
        b.held_pitch = (up - 0.6).max(0.0) * 1.9 * -face;
    }

    /// Lets a beetle go in the air with velocity `v` (cm/s).
    pub fn drop_off(&mut self, i: usize, v: [f64; 3]) {
        let b = &mut self.beetles[i];
        if !matches!(b.act, Act::Held { .. } | Act::Carried) {
            b.p = b.stand();
        }
        b.act = Act::Fall {
            v,
            spin: 7.0 + 5.0 * self.rng.unit(),
        };
        b.rear = 0.0;
    }

    fn fall(&mut self, i: usize, dt: f64, v: [f64; 3], spin: f64) {
        let b = &mut self.beetles[i];
        let v = [v[0] * (1.0 - 0.3 * dt), v[1], v[2] - G * dt];
        for k in 0..3 {
            b.p[k] += v[k] * dt;
        }
        b.tumble += spin * dt;
        b.x = b.p[0];
        if b.p[2] < top(b.p[0]) - GONE_BELOW {
            b.act = Act::Away {
                t: 6.0 + 7.0 * self.rng.unit(),
            };
            b.tumble = 0.0;
            self.events.push(Event::Thud);
        } else {
            b.act = Act::Fall { v, spin };
        }
    }

    fn away(&mut self, i: usize, dt: f64, t: f64) {
        let t = t - dt;
        if t > 0.0 {
            self.beetles[i].act = Act::Away { t };
            return;
        }
        let x = self.rng.range(-REACH + 2.0, REACH - 2.0);
        self.fly_in(i, x);
    }

    /// Sends beetle `i` flying in to land at `x`.
    pub fn fly_in(&mut self, i: usize, x: f64) {
        let side = if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let from = [side * 14.0, 4.0, 17.0 + 6.0 * self.rng.unit()];
        let Some(x) = self.clear(i, x.clamp(-REACH, REACH)) else {
            // no room on the bark: it keeps away a while longer
            self.beetles[i].act = Act::Away { t: 3.0 };
            return;
        };
        let b = &mut self.beetles[i];
        b.rear = 0.0;
        b.open = 0.3;
        b.act = Act::Fly {
            t: 0.0,
            dur: 3.2 + 1.2 * self.rng.unit(),
            from,
            to: [x, 0.0, top(x)],
            land: true,
        };
    }

    fn retreat(&mut self, i: usize, dt: f64, t: f64) {
        let t = t + dt;
        let b = &mut self.beetles[i];
        // turn away from the sap and hurry off; then take wing
        let away = if b.x < SAP_X {
            std::f64::consts::PI
        } else {
            0.0
        };
        b.relax(dt);
        if b.turn_to(away, dt * 1.5) {
            b.x += b.face() * 2.6 * dt;
            b.gait += dt * 2.6;
        }
        b.x = b.x.clamp(-REACH, REACH);
        b.act = Act::Retreat { t };
        if t > 2.6 {
            self.take_off(i);
        }
    }

    /// Beetle `i` takes wing from where it is and leaves the picture.
    pub fn take_off(&mut self, i: usize) {
        let b = &mut self.beetles[i];
        let from = if matches!(b.act, Act::Carried) {
            b.p
        } else {
            b.stand()
        };
        let side = if from[0] < 0.0 { -1.0 } else { 1.0 };
        b.act = Act::Fly {
            t: 0.0,
            dur: 2.8,
            from,
            to: [side * 15.0, 6.0, from[2] + 20.0],
            land: false,
        };
        b.rear = 0.0;
    }

    /// Keeps the bark from going empty: when fewer than two males are on it for a while, one comes.
    fn keep_company(&mut self, dt: f64) {
        let on_bark = self
            .beetles
            .iter()
            .filter(|b| b.sex == Sex::Male && b.on_bark())
            .count();
        let coming = self
            .beetles
            .iter()
            .any(|b| matches!(b.act, Act::Fly { land: true, .. }));
        if on_bark >= 2 || coming {
            self.lonely = 0.0;
            return;
        }
        self.lonely += dt;
        if self.lonely > 3.0 {
            if let Some(i) = self
                .beetles
                .iter()
                .position(|b| matches!(b.act, Act::Away { .. }))
            {
                let x = if self.rng.unit() < 0.5 { -5.5 } else { 6.0 };
                self.fly_in(i, x);
            }
            self.lonely = 0.0;
        }
    }

    /// A finger set a beetle down on the bark at `x`: one out of the picture, or else the male farthest
    /// from it that isn't busy. Returns which.
    pub fn set_down(&mut self, x: f64) -> Option<usize> {
        let x = x.clamp(-REACH, REACH);
        let pick = self
            .beetles
            .iter()
            .position(|b| b.sex == Sex::Male && matches!(b.act, Act::Away { .. }))
            .or_else(|| {
                (0..self.beetles.len())
                    .filter(|&i| self.beetles[i].sex == Sex::Male && self.beetles[i].free())
                    .max_by(|&a, &b| {
                        let da = (self.beetles[a].x - x).abs();
                        let db = (self.beetles[b].x - x).abs();
                        da.total_cmp(&db)
                    })
            })?;
        self.release(pick);
        let x = self.clear(pick, x).unwrap_or(x);
        let face = if SAP_X > x { 0.0 } else { std::f64::consts::PI };
        let b = &mut self.beetles[pick];
        b.x = x;
        b.y = 0.0;
        b.yaw = face;
        b.settle();
        b.act = Act::Walk { goal: x };
        let g = self.goal_for(pick);
        self.beetles[pick].act = Act::Walk { goal: g };
        self.events.push(Event::Land { x });
        Some(pick)
    }

    /// Frees beetle `i`'s rival from whatever they were doing together.
    fn release(&mut self, i: usize) {
        let rival = match self.beetles[i].act {
            Act::Square { rival, .. } | Act::Grapple { rival, .. } | Act::Lift { rival, .. } => {
                Some(rival)
            }
            Act::Held { by } => Some(by),
            _ => None,
        };
        if let Some(r) = rival {
            let b = &mut self.beetles[r];
            if matches!(b.act, Act::Held { .. }) {
                b.settle();
            }
            b.act = Act::Walk { goal: b.x };
        }
    }

    /// A finger took beetle `i` off the bark (or out of the air).
    pub fn pick(&mut self, i: usize) {
        self.release(i);
        let b = &mut self.beetles[i];
        if !matches!(b.act, Act::Fly { .. } | Act::Fall { .. } | Act::Held { .. }) {
            b.p = b.stand();
        }
        b.act = Act::Carried;
        b.rear = 0.0;
        b.tumble = 0.0;
    }

    /// The finger holding beetle `i` moved it to `p` (cm).
    pub fn carry(&mut self, i: usize, p: [f64; 3]) {
        if let Some(b) = self.beetles.get_mut(i) {
            if matches!(b.act, Act::Carried) && p.iter().all(|v| v.is_finite()) {
                b.p = [p[0].clamp(-30.0, 30.0), p[1], p[2].clamp(-60.0, 60.0)];
                b.x = b.p[0];
            }
        }
    }

    /// The finger let beetle `i` go at velocity `v` (cm/s): a flick throws it, near the bark it's set down,
    /// in the air it flies off.
    pub fn let_go(&mut self, i: usize, v: [f64; 3]) {
        let Some(b) = self.beetles.get(i) else { return };
        if !matches!(b.act, Act::Carried) {
            return;
        }
        let speed = (v[0] * v[0] + v[2] * v[2]).sqrt();
        let p = b.p;
        if speed > 70.0 && speed.is_finite() {
            let k = (160.0 / speed).min(1.0);
            self.drop_off(i, [v[0] * k, -20.0, v[2] * k + 30.0]);
            self.events.push(Event::Throw);
        } else if p[0].abs() <= REACH + 1.0 && (p[2] - top(p[0])).abs() < 6.0 {
            let b = &mut self.beetles[i];
            b.x = p[0].clamp(-REACH, REACH);
            b.y = 0.0;
            b.settle();
            b.act = Act::Walk { goal: b.x };
            self.events.push(Event::Land { x: b.x });
        } else {
            self.take_off(i);
        }
    }

    /// Takes back a saved evening: each beetle's place and where it was going, sanitised.
    pub fn restore(&mut self, xs: &[f64]) {
        for (b, &x) in self.beetles.iter_mut().zip(xs) {
            if x.is_finite() && b.on_bark() {
                b.x = x.clamp(-REACH, REACH);
                b.settle();
                b.act = Act::Walk { goal: b.x };
            }
        }
    }
}

#[cfg(test)]
#[path = "wood_tests.rs"]
mod tests;
