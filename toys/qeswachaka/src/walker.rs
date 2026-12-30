//! The carrier: a man with a bundle on his back crossing from the far bank to the near one. He walks at his
//! own pace, slower with a heavy load and on the steep ends of a slack span, his hands sliding along the
//! handrails. Held (a finger down), he stops and crouches with both hands on the handrails, his weight low.
//!
//! His footing is the deck under him: how far it rolls and how hard it jerks him sideways. Standing, he
//! rides a small roll; crouched with a good grip, more; with handrails sagging too low to grip, less. Past
//! what he can ride, his balance drains, and when it is gone he sits down where he is and clings until the
//! bridge has swung to rest. A hard jolt while he is walking upright throws the bundle off his back.

use crate::bridge::{Bridge, Deck, Load, SPAN};

/// He and his load: a highland man (drawn: 60 kg).
pub const BODY_KG: f64 = 60.0;
/// His walking pace on a level floor, m/s.
const PACE: f64 = 0.72;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// on the far bank, stepping toward the bridge
    Coming,
    Crossing,
    /// across: setting the bundle down
    Arrived,
    /// sat down on the floor, holding on (the go is lost)
    Clinging,
    /// stood holding on, his bundle gone over (the go is lost)
    Bereft,
}

#[derive(Clone, Copy, Debug)]
pub struct Walker {
    /// along the span (m): SPAN is the far anchor, 0 the near one; beyond either, on the bank
    pub x: f64,
    pub state: State,
    pub load_kg: f64,
    /// still carrying it
    pub laden: bool,
    /// a finger is holding him
    pub held: bool,
    /// how far down he is, 0 upright to 1 crouched (eased)
    pub crouch: f64,
    /// his balance, 1 sure to 0 gone
    pub balance: f64,
    /// how hard his footing is tried now (1: as much as he can ride)
    pub trouble: f64,
    /// his stride's phase (cycles)
    pub stride: f64,
    /// his lean against the roll (rad), what the figure shows
    pub lean: f64,
    /// seconds since the state began
    pub since: f64,
    /// a step landed this frame (for the sound): its weight
    pub stepped: f64,
    /// seconds of crouching held on the span, less what walking on has rested (his arms tire)
    pub weary: f64,
    deck: Deck,
    vel: [f64; 3],
    acc_side: f64,
}

impl Walker {
    pub fn new(load_kg: f64) -> Walker {
        Walker {
            x: SPAN + 2.6,
            state: State::Coming,
            load_kg,
            laden: true,
            held: false,
            crouch: 0.0,
            balance: 1.0,
            trouble: 0.0,
            stride: 0.0,
            lean: 0.0,
            since: 0.0,
            stepped: 0.0,
            weary: 0.0,
            deck: Deck::default(),
            vel: [0.0; 3],
            acc_side: 0.0,
        }
    }

    pub fn on_bridge(&self) -> bool {
        self.x > 0.0 && self.x < SPAN
    }

    /// The weight he puts on the floor, for the bridge.
    pub fn load(&self, wind: f64) -> Option<Load> {
        if !self.on_bridge() {
            return None;
        }
        let kg = BODY_KG + if self.laden { self.load_kg } else { 0.0 };
        // the wind on his body and bundle (about 0.7 m² of him, less crouched), and his steps' sway
        let area = 0.75 * (1.0 - 0.45 * self.crouch);
        let wind_n = 0.5 * 0.85 * 1.1 * area * wind * wind.abs();
        let walking = self.state == State::Crossing && !self.waiting();
        let ph = self.stride * std::f64::consts::TAU;
        let step_side = if walking { 30.0 * ph.sin() } else { 0.0 };
        let step_down = if walking {
            0.22 * kg * 9.81 * (2.0 * ph).cos().max(0.0)
        } else {
            0.0
        };
        Some(Load {
            x: self.x,
            z: 0.0,
            kg,
            side: wind_n + step_side,
            down: step_down,
        })
    }

    /// Runs him on by dt on this bridge.
    pub fn run(&mut self, b: &Bridge, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        self.since += dt;
        self.stepped = 0.0;
        let down = match self.state {
            State::Crossing => self.waiting(),
            State::Clinging | State::Bereft => true,
            State::Coming | State::Arrived => false,
        };
        if self.state == State::Crossing && self.held {
            self.weary = (self.weary + dt).min(16.0);
        } else {
            self.weary = (self.weary - 0.5 * dt).max(0.0);
        }
        // held too long, his arms give out and he comes up off his crouch: waiting out every gust fails
        let want = if down { 1.0 - 0.6 * self.tired() } else { 0.0 };
        // he drops at once when held, and comes up more slowly
        let rate = if want > self.crouch { 14.0 } else { 5.0 };
        self.crouch += (want - self.crouch) * (dt * rate).min(1.0);
        self.feel(b, dt);
        match self.state {
            State::Coming => self.walk(dt, 1.0, State::Crossing, SPAN - 0.2),
            State::Crossing => self.cross(b, dt),
            State::Arrived | State::Clinging | State::Bereft => {}
        }
    }

    /// He walks on toward `to` at `k` of his pace; past it, he is in `next`.
    fn walk(&mut self, dt: f64, k: f64, next: State, to: f64) {
        let pace = PACE * k * (1.0 - 0.35 * (self.load_kg / 45.0).min(1.0));
        let before = self.stride;
        self.stride += pace * dt / 0.75;
        // a footfall each half stride
        if (before * 2.0).floor() != (self.stride * 2.0).floor() {
            self.stepped = BODY_KG + self.load_kg;
        }
        self.x -= pace * dt;
        if self.x <= to {
            self.state = next;
            self.since = 0.0;
        }
    }

    fn cross(&mut self, b: &Bridge, dt: f64) {
        if !self.waiting() {
            // the steep ends of a slack span are a climb: slower going up
            let up = (-self.deck.slope).max(0.0);
            let k = 1.0 / (1.0 + 3.5 * (up - 0.06).max(0.0));
            self.walk(dt, k, State::Arrived, -0.6);
            if self.state == State::Arrived {
                return;
            }
        }
        self.judge(b, dt);
    }

    /// Reads the deck under him: its roll and how it jerks him sideways.
    fn feel(&mut self, b: &Bridge, dt: f64) {
        let d = b.deck(self.x.clamp(0.3, SPAN - 0.3));
        let v = [
            (d.mid[0] - self.deck.mid[0]) / dt,
            (d.mid[1] - self.deck.mid[1]) / dt,
            (d.mid[2] - self.deck.mid[2]) / dt,
        ];
        let a = (v[2] - self.vel[2]) / dt;
        // a smoothed sideways jerk (his body is a slow sensor)
        self.acc_side += (a - self.acc_side) * (dt * 6.0).min(1.0);
        if !self.acc_side.is_finite() {
            self.acc_side = 0.0;
        }
        self.vel = v;
        self.deck = d;
        self.lean += (-d.roll * 0.8 - self.lean) * (dt * 4.0).min(1.0);
    }

    /// How hard his footing is tried, and what that does to his balance and his bundle.
    fn judge(&mut self, b: &Bridge, dt: f64) {
        let grip = self.grip(b) * (1.0 - self.tired());
        let roll_ok = (8.0 + self.crouch * (3.0 + 9.0 * grip)).to_radians();
        let jerk_ok = 3.2 + self.crouch * 2.5 * grip;
        let roll = self.deck.roll.abs() / roll_ok;
        let jerk = (self.acc_side.abs() - 0.8).max(0.0) / jerk_ok;
        self.trouble = roll.max(0.0) + jerk;
        if self.trouble > 1.0 {
            self.balance -= (self.trouble - 1.0) * 0.9 * dt + 0.15 * dt;
        } else if self.trouble < 0.75 {
            self.balance = (self.balance + 0.22 * dt).min(1.0);
        }
        if self.laden && self.crouch < 0.5 && self.trouble > 1.7 {
            self.laden = false;
            self.state = State::Bereft;
            self.since = 0.0;
            return;
        }
        if self.balance <= 0.0 || b.broken() {
            self.balance = self.balance.max(0.0);
            self.state = State::Clinging;
            self.since = 0.0;
        }
    }

    /// He is waiting where he is, crouched, for the finger holding him (until his arms are spent; then he
    /// gets up and goes on, held or not).
    pub fn waiting(&self) -> bool {
        self.held && self.tired() < 1.0
    }

    /// How far his arms have given out from holding on, 0 fresh to 1 spent (from 8 s held to 16 s).
    pub fn tired(&self) -> f64 {
        ((self.weary - 8.0) / 8.0).clamp(0.0, 1.0)
    }

    /// How well he can hold the handrails where he stands: they are best a little below his chest; sagged
    /// to his knees, there's little to hold.
    pub fn grip(&self, b: &Bridge) -> f64 {
        let x = self.x.clamp(0.3, SPAN - 0.3);
        let floor = self.deck.mid[1];
        let rail = 0.5 * (b.at(4, x)[1] + b.at(5, x)[1]);
        let h = rail - floor;
        ((h - 0.3) / 0.45).clamp(0.0, 1.0)
    }

    /// Where his feet are now (world).
    pub fn feet(&self, b: &Bridge) -> [f64; 3] {
        if self.on_bridge() {
            let d = b.deck(self.x);
            return [d.mid[0], d.mid[1] + 0.12, d.mid[2]];
        }
        // on a bank: the path climbs gently away from the lip
        let off = if self.x >= SPAN {
            self.x - SPAN
        } else {
            -self.x
        };
        [self.x, -0.05 + off * 0.1, 0.0]
    }
}

/// The bundle, gone over: falling the long way to the river, turning, the cloth's ends flying, then carried
/// off on the current.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub p: [f64; 3],
    pub v: [f64; 3],
    pub spin: f64,
    pub turn: f64,
    pub t: f64,
    /// in the water (s since)
    pub wet: Option<f64>,
}

impl Fall {
    pub fn new(p: [f64; 3], v: [f64; 3]) -> Fall {
        Fall {
            p,
            v,
            spin: 2.4,
            turn: 0.0,
            t: 0.0,
            wet: None,
        }
    }

    /// The splash: true on the frame it meets the water.
    pub fn run(&mut self, dt: f64, wind: f64) -> bool {
        self.t += dt;
        if let Some(w) = self.wet.as_mut() {
            *w += dt;
            // carried downstream, bobbing
            self.p[2] += 1.6 * dt;
            self.p[1] = crate::set::RIVER_Y + 0.3 + 0.12 * (*w * 2.5).sin();
            self.turn += 0.3 * dt;
            return false;
        }
        let drag = 0.08;
        self.v[1] -= 9.81 * dt;
        self.v[2] += (wind * 0.6 - self.v[2]) * drag * dt;
        for k in 0..3 {
            self.p[k] += self.v[k] * dt;
        }
        self.turn += self.spin * dt;
        if self.p[1] <= crate::set::RIVER_Y + 0.3 {
            self.wet = Some(0.0);
            return true;
        }
        false
    }
}
