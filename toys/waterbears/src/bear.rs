//! A water bear. The herbivore *Ramazzottius varieornatus* (the YOKOZUNA-1 strain was raised from this
//! moss) lumbers over the leaves on eight stubby clawed legs, the three front pairs stepping in a wave from
//! back to front, the hind pair grasping; it stops at a green cell, drives its stylets in and pumps it empty.
//! The carnivore *Milnesium tardigradum*, also collected from Sapporo's moss, hunts rotifers and swallows them
//! whole. Both need the film of water: as it goes they pull in legs and head and curl into a tun, and water
//! wakes them (within an hour in life; here in seconds). They moult as they grow, and lay their eggs as they
//! moult: the herbivore's ornamented eggs freely, the carnivore's smooth ones in the cuticle it leaves.

use crate::event::Event;
use crate::moss::{Kind as Cell, Moss, CELL_UM};
use crate::water::Water;
use crate::world::{at, dir, ease, fin, wrap, Rng};

/// Body lengths (µm): an adult herbivore, an adult carnivore.
pub const RAM_LEN: f32 = 300.0;
pub const MIL_LEN: f32 = 400.0;
/// Below this wetness a bear can't stay active; above `WAKE` a tun wakes.
pub const DRY: f32 = 0.3;
pub const WAKE: f32 = 0.6;
/// Walking speed, in body lengths a second (Nirody et al. 2021 measured about 0.5).
const BL_S: f32 = 0.5;
/// A stride covers this share of a body length; a foot is in the air this share of a stride.
const STRIDE_BL: f32 = 0.3;
const SWING: f32 = 0.35;
/// The swing begins in the hind walking pair and runs forward, a third of a stride a pair.
const WAVE: f32 = 0.36;
/// Seconds to curl into a tun, and to die without one.
const CURL_S: f32 = 2.2;
const DIE_S: f32 = 1.6;
/// A dead bear's husk lies this long before it goes.
pub const HUSK_S: f32 = 60.0;
/// A cell's sap goes this fast while pumped (of a full cell, a second); a pump of the pharynx this often.
const SUCK: f32 = 0.42;
const PUMP_S: f32 = 0.3;
/// How long a juvenile takes to reach adult size (s, of wet time).
const GROW_S: f32 = 80.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Ram,
    Mil,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Walk,
    Feed,
    Flinch,
    Moult,
    Curl,
    Tun,
    Wake,
    Die,
    Dead,
}

impl State {
    pub fn active(self) -> bool {
        matches!(
            self,
            State::Walk | State::Feed | State::Flinch | State::Moult
        )
    }
}

/// What a bear's step sees of the world.
pub struct Env<'a> {
    pub water: &'a Water,
    pub moss: &'a mut Moss,
    pub rng: &'a mut Rng,
    pub ev: &'a mut Vec<Event>,
    pub size: [f32; 2],
    pub tuns: bool,
    pub eat: bool,
}

impl Env<'_> {
    pub fn x(&self, p: [f32; 2]) -> f32 {
        (p[0] / self.size[0]).clamp(0.0, 1.0)
    }
}

pub struct Bear {
    pub kind: Kind,
    pub p: [f32; 2],
    pub head: f32,
    pub grow: f32,
    pub state: State,
    pub t: f32,
    pub dur: f32,
    /// 0 active .. 1 a tun; 0 alive .. 1 a flattened husk
    pub tun: f32,
    pub dead: f32,
    /// legs out (0..1), head pulled in (0..1)
    pub legs: f32,
    pub headin: f32,
    /// strides walked (the gait's phase), and the speed now (µm/s)
    pub gait: f32,
    pub speed: f32,
    pub gut: f32,
    pub stylet: f32,
    pub meal: Option<(usize, usize)>,
    wander: f32,
    pub hurry: f32,
    moult_in: f32,
    pub moult: f32,
    /// the carnivore's quarry (a point to steer to), and what is left of its last meal inside it (0..1)
    pub aim: Option<[f32; 2]>,
    pub inside: f32,
    pub seed: u32,
    pub voice: u8,
    pump: f32,
    /// it has just moulted: the eggs laid and where it left its cuticle (the toy takes it)
    pub moulted: Option<(u8, [f32; 2])>,
}

impl Bear {
    pub fn new(kind: Kind, p: [f32; 2], head: f32, grow: f32, voice: u8, rng: &mut Rng) -> Bear {
        Bear {
            kind,
            p,
            head,
            grow,
            state: State::Walk,
            t: 0.0,
            dur: 0.0,
            tun: 0.0,
            dead: 0.0,
            legs: 1.0,
            headin: 0.0,
            gait: rng.f(),
            speed: 0.0,
            gut: rng.range(0.3, 0.7),
            stylet: 0.0,
            meal: None,
            wander: 0.0,
            hurry: 0.0,
            moult_in: rng.range(50.0, 120.0),
            moult: 0.0,
            aim: None,
            inside: 0.0,
            seed: rng.u32(),
            voice,
            pump: 0.0,
            moulted: None,
        }
    }

    /// Body length now (µm).
    pub fn len(&self) -> f32 {
        let adult = match self.kind {
            Kind::Ram => RAM_LEN,
            Kind::Mil => MIL_LEN,
        };
        adult * self.grow
    }

    /// Where its mouth is.
    pub fn mouth(&self) -> [f32; 2] {
        at(
            self.p,
            dir(self.head),
            self.len() * (0.5 - 0.12 * self.headin),
            0.0,
        )
    }

    pub fn alive(&self) -> bool {
        !matches!(self.state, State::Die | State::Dead)
    }

    fn set(&mut self, s: State) {
        self.state = s;
        self.t = 0.0;
    }

    /// A finger touches it near `from`.
    pub fn nudge(&mut self, from: [f32; 2], env: &mut Env) {
        let away = (self.p[1] - from[1]).atan2(self.p[0] - from[0]);
        match self.state {
            State::Walk | State::Feed | State::Moult | State::Flinch => {
                self.meal = None;
                self.head = wrap(away + env.rng.sym() * 0.6);
                self.set(State::Flinch);
                env.ev.push(Event::Nudge {
                    x: env.x(self.p),
                    voice: self.voice,
                });
            }
            State::Tun | State::Curl | State::Wake => {
                // a tun rolls a little under the finger
                self.head = wrap(self.head + env.rng.sym() * 0.8);
                self.p = at(self.p, dir(away), 14.0, 0.0);
                env.ev.push(Event::Nudge {
                    x: env.x(self.p),
                    voice: self.voice,
                });
            }
            _ => {}
        }
    }

    pub fn step(&mut self, dt: f32, env: &mut Env) {
        self.t += dt;
        let wet = env.water.at(self.p);
        self.dry_or_wake(wet, env);
        match self.state {
            State::Walk => self.walk(dt, wet, env),
            State::Feed => self.feed(dt, env),
            State::Flinch => self.flinch(dt, env),
            State::Moult => self.moulting(dt, env),
            State::Curl => {
                self.tun = (self.tun + dt / CURL_S).min(1.0);
                if self.tun >= 1.0 {
                    self.set(State::Tun);
                }
            }
            State::Wake => {
                self.tun = (self.tun - dt / self.dur.max(0.5)).max(0.0);
                if self.tun < 0.45 && self.tun + dt / self.dur.max(0.5) >= 0.45 {
                    env.ev.push(Event::Wake {
                        x: env.x(self.p),
                        voice: self.voice,
                    });
                }
                if self.tun <= 0.0 {
                    self.set(State::Walk);
                    self.hurry = 1.5;
                }
            }
            State::Die => {
                self.dead = (self.dead + dt / DIE_S).min(1.0);
                if self.dead >= 1.0 {
                    self.set(State::Dead);
                }
            }
            State::Tun | State::Dead => {}
        }
        self.limbs(dt);
        self.inside = (self.inside - dt / 14.0).max(0.0);
        self.gut = (self.gut - dt * if env.eat { 0.006 } else { 0.05 }).max(0.0);
        if !self.state.active() || self.state == State::Feed {
            self.speed = 0.0;
        }
        self.p = [
            fin(self.p[0], env.size[0] * 0.5).clamp(-40.0, env.size[0] + 40.0),
            fin(self.p[1], env.size[1] * 0.5).clamp(-40.0, env.size[1] + 40.0),
        ];
        self.head = wrap(fin(self.head, 0.0));
    }

    /// The film decides: too dry and an active bear curls (or, with the tun switched off, dies); wet
    /// enough and a tun wakes.
    fn dry_or_wake(&mut self, wet: f32, env: &mut Env) {
        let x = env.x(self.p);
        let v = self.voice;
        let dry = wet < DRY;
        if (self.state.active() || self.state == State::Wake) && dry {
            self.meal = None;
            if env.tuns {
                self.set(State::Curl);
                env.ev.push(Event::Curl { x, voice: v });
            } else {
                self.set(State::Die);
                env.ev.push(Event::Die { x, voice: v });
            }
        } else if matches!(self.state, State::Tun | State::Curl) && !env.tuns && dry {
            // a tun is the only shelter: without it the dried body is lost
            self.set(State::Die);
            env.ev.push(Event::Die { x, voice: v });
        } else if matches!(self.state, State::Tun | State::Curl) && wet > WAKE {
            self.dur = env.rng.range(1.2, 2.2) * self.tun.max(0.5);
            self.set(State::Wake);
            env.ev.push(Event::Swell { x, voice: v });
        }
    }

    /// Legs, head and stylets follow the state.
    fn limbs(&mut self, dt: f32) {
        let (legs, headin) = match self.state {
            State::Walk | State::Feed | State::Moult => (1.0, 0.0),
            State::Flinch => (0.35, 0.7),
            State::Curl | State::Tun | State::Wake => {
                (((0.5 - self.tun) / 0.5).clamp(0.0, 1.0), self.tun.min(1.0))
            }
            State::Die | State::Dead => (1.0, 0.2),
        };
        let fast = if self.state == State::Flinch {
            0.08
        } else {
            0.3
        };
        ease(&mut self.legs, legs, fast, dt);
        ease(&mut self.headin, headin, fast, dt);
        let st = if self.state == State::Feed && self.t > 0.05 {
            1.0
        } else {
            0.0
        };
        ease(&mut self.stylet, st, 0.1, dt);
        self.moult = if self.state == State::Moult {
            (self.t / self.dur.max(0.1)).min(1.0)
        } else {
            0.0
        };
    }

    fn walk(&mut self, dt: f32, wet: f32, env: &mut Env) {
        let l = self.len();
        self.steer(dt, env);
        self.hurry = (self.hurry - dt).max(0.0);
        let rate = match self.kind {
            Kind::Ram => BL_S,
            Kind::Mil => BL_S * if self.aim.is_some() { 1.0 } else { 0.7 },
        };
        let boost = if self.hurry > 0.0 { 1.8 } else { 1.0 };
        let film = ((wet - DRY) / (WAKE - DRY)).clamp(0.35, 1.0);
        let to = rate * l * boost * film;
        ease(&mut self.speed, to, 0.3, dt);
        self.p = at(self.p, dir(self.head), self.speed * dt, 0.0);
        self.stride(dt, l, env);
        if wet > WAKE && self.grow < 1.0 {
            self.grow = (self.grow + dt / GROW_S).min(1.0);
        }
        if wet > WAKE {
            self.moult_in -= dt;
        }
        if self.moult_in <= 0.0 && self.grow >= 0.9 {
            self.dur = 4.5;
            self.set(State::Moult);
            return;
        }
        if self.kind == Kind::Ram && env.eat && self.gut < 0.8 && env.rng.chance(dt * 0.6) {
            self.try_meal(env);
        }
    }

    /// Turns: a slow wander, away from the field's edges, away from dry film ahead, toward its quarry.
    fn steer(&mut self, dt: f32, env: &mut Env) {
        let l = self.len();
        self.wander += (-self.wander * 0.9 + env.rng.sym() * 2.4) * dt;
        let mut turn = self.wander;
        let probe = |a: f32| at(self.p, dir(self.head + a), l * 0.9, 0.0);
        let (wl, wr) = (env.water.at(probe(-0.6)), env.water.at(probe(0.6)));
        let wc = env.water.at(probe(0.0));
        if wc < 0.55 {
            turn += if wl > wr { -2.4 } else { 2.4 };
        }
        // the field's edge: the moss goes on, but the view doesn't
        let c = [env.size[0] * 0.5, env.size[1] * 0.5];
        let m = l * 0.6;
        let ahead = probe(0.0);
        if ahead[0] < m || ahead[1] < m || ahead[0] > env.size[0] - m || ahead[1] > env.size[1] - m
        {
            let to = (c[1] - self.p[1]).atan2(c[0] - self.p[0]);
            turn += wrap(to - self.head).signum() * 2.0;
        }
        if let Some(q) = self.aim {
            let to = (q[1] - self.p[1]).atan2(q[0] - self.p[0]);
            turn += wrap(to - self.head).clamp(-1.0, 1.0) * 3.0;
        }
        self.head += turn.clamp(-3.0, 3.0) * dt;
    }

    /// The gait: each of the three walking pairs swings in turn from back to front, the two sides half a
    /// stride apart (tetrapod-like); a foot set down is a step.
    fn stride(&mut self, dt: f32, l: f32, env: &mut Env) {
        let before = self.gait;
        self.gait += (self.speed / (STRIDE_BL * l)) * dt;
        for pair in 0..3u8 {
            for side in 0..2u8 {
                let off = (2 - pair) as f32 * WAVE + side as f32 * 0.5;
                let (a, b) = (before - off, self.gait - off);
                if (a - SWING).floor() != (b - SWING).floor() {
                    env.ev.push(Event::Step {
                        x: env.x(self.p),
                        voice: self.voice,
                        pair,
                        side,
                        big: self.kind == Kind::Mil,
                    });
                }
            }
        }
        if self.gait > 1000.0 {
            self.gait -= 1000.0;
        }
    }

    /// Where foot (`pair`, `side`) is in its stride: 0..1, the swing first.
    pub fn foot(&self, pair: usize, side: usize) -> f32 {
        let off = (2usize.saturating_sub(pair)) as f32 * WAVE + side as f32 * 0.5;
        (self.gait - off).rem_euclid(1.0)
    }

    fn try_meal(&mut self, env: &mut Env) {
        if let Some((k, c, Cell::Green)) = env.moss.under(self.mouth()) {
            if env.moss.leaves[k].cells[c] > 0.35 {
                self.meal = Some((k, c));
                self.set(State::Feed);
            }
        }
    }

    fn feed(&mut self, dt: f32, env: &mut Env) {
        let Some((k, c)) = self.meal else {
            self.set(State::Walk);
            return;
        };
        if !env.eat {
            self.meal = None;
            self.set(State::Walk);
            return;
        }
        if self.t < 0.2 {
            return;
        }
        if self.t - dt < 0.2 {
            env.ev.push(Event::Pierce {
                x: env.x(self.p),
                voice: self.voice,
            });
            self.pump = PUMP_S;
        }
        let x = env.x(self.p);
        let Some(cell) = env.moss.leaves.get_mut(k).and_then(|l| l.cells.get_mut(c)) else {
            self.set(State::Walk);
            return;
        };
        let took = (SUCK * dt).min(*cell);
        *cell -= took;
        let left = *cell;
        self.gut = (self.gut + took * 0.25).min(1.0);
        self.pump -= dt;
        if self.pump <= 0.0 {
            self.pump += PUMP_S;
            env.ev.push(Event::Pump {
                x,
                voice: self.voice,
                left,
            });
        }
        if left <= 0.02 {
            // the next cell along, or on its way
            self.meal = None;
            if self.gut < 0.95 && env.rng.chance(0.55) {
                self.head = wrap(self.head + env.rng.sym() * 0.5);
                self.p = at(self.p, dir(self.head), CELL_UM * 0.8, 0.0);
                self.try_meal(env);
                if self.state == State::Feed {
                    return;
                }
            }
            self.set(State::Walk);
        }
    }

    fn flinch(&mut self, dt: f32, _env: &mut Env) {
        // pulled in for a moment, then off the other way, quickly
        if self.t > 0.55 {
            self.hurry = 2.5;
            self.set(State::Walk);
        }
        self.speed *= (-dt * 8.0).exp();
    }

    fn moulting(&mut self, _dt: f32, env: &mut Env) {
        if self.t >= self.dur {
            let eggs = match self.kind {
                Kind::Ram => 1 + (env.rng.f() * 3.0) as u8,
                Kind::Mil => 3 + (env.rng.f() * 4.0) as u8,
            };
            env.ev.push(Event::Moult {
                x: env.x(self.p),
                voice: self.voice,
                eggs,
            });
            self.moulted = Some((eggs, self.p));
            self.moult_in = env.rng.range(70.0, 130.0);
            // it walks out of the old cuticle, forward
            self.p = at(self.p, dir(self.head), self.len() * 0.35, 0.0);
            self.hurry = 1.0;
            self.set(State::Walk);
        }
    }

    /// Opens the toy mid-meal: on the cell under its mouth, partly emptied.
    pub fn start_meal(&mut self, moss: &mut Moss) -> bool {
        if let Some((k, c, Cell::Green)) = moss.under(self.mouth()) {
            moss.leaves[k].cells[c] = 0.55;
            self.meal = Some((k, c));
            self.state = State::Feed;
            self.t = 0.6;
            self.stylet = 1.0;
            self.pump = PUMP_S;
            return true;
        }
        false
    }

    /// Puts it in its tun at once (the opening's sleeper in the dry corner).
    pub fn as_tun(&mut self) {
        self.state = State::Tun;
        self.tun = 1.0;
        self.legs = 0.0;
        self.headin = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(
        water: &'a Water,
        moss: &'a mut Moss,
        rng: &'a mut Rng,
        ev: &'a mut Vec<Event>,
        tuns: bool,
    ) -> Env<'a> {
        Env {
            water,
            moss,
            rng,
            ev,
            size: [1200.0, 2600.0],
            tuns,
            eat: true,
        }
    }

    #[test]
    fn a_bear_walks_steps_curls_when_dry_and_wakes_when_wet() {
        let mut water = Water::new(1200.0, 2600.0);
        let mut moss = Moss::new(1200.0, 2600.0, 1);
        let mut rng = Rng::new(5);
        let mut ev = Vec::new();
        let mut b = Bear::new(Kind::Ram, [600.0, 1500.0], 0.0, 1.0, 3, &mut rng);
        let p0 = b.p;
        for _ in 0..60 {
            let mut e = env(&water, &mut moss, &mut rng, &mut ev, true);
            b.step(1.0 / 30.0, &mut e);
        }
        assert!(crate::world::dist(b.p, p0) > 20.0 || b.state == State::Feed);
        assert!(ev.iter().any(|e| matches!(e, Event::Step { .. })) || b.state == State::Feed);
        water.holds = false;
        for _ in 0..150 {
            water.step(1.0 / 30.0, &[]);
            let mut e = env(&water, &mut moss, &mut rng, &mut ev, true);
            b.step(1.0 / 30.0, &mut e);
        }
        assert_eq!(b.state, State::Tun);
        water.holds = true;
        water.drop(b.p, 300.0);
        let mut woke = false;
        for _ in 0..120 {
            water.step(1.0 / 30.0, &[]);
            let mut e = env(&water, &mut moss, &mut rng, &mut ev, true);
            b.step(1.0 / 30.0, &mut e);
            woke |= b.state.active();
        }
        // awake within four seconds of the drop (it may walk off the wet patch and curl again)
        assert!(woke, "{:?}", b.state);
    }

    #[test]
    fn without_the_tun_drying_kills() {
        let mut water = Water::new(1200.0, 2600.0);
        let mut moss = Moss::new(1200.0, 2600.0, 1);
        let mut rng = Rng::new(5);
        let mut ev = Vec::new();
        let mut b = Bear::new(Kind::Ram, [600.0, 1500.0], 0.0, 1.0, 3, &mut rng);
        water.holds = false;
        for _ in 0..200 {
            water.step(1.0 / 30.0, &[]);
            let mut e = env(&water, &mut moss, &mut rng, &mut ev, false);
            b.step(1.0 / 30.0, &mut e);
        }
        assert_eq!(b.state, State::Dead);
        water.holds = true;
        water.drop(b.p, 300.0);
        for _ in 0..300 {
            water.step(1.0 / 30.0, &[]);
            let mut e = env(&water, &mut moss, &mut rng, &mut ev, false);
            b.step(1.0 / 30.0, &mut e);
        }
        assert_eq!(b.state, State::Dead);
    }
}
