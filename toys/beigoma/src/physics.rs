//! The tops and the canvas, in metres and seconds, on a fixed step: a pure simulation with no drawing in
//! it, and deterministic (only `+ - * /` and `sqrt`, which IEEE 754 rounds the same everywhere, so a round
//! played again from its throws comes out the same on any phone).
//!
//! - **The canvas** (the toko: a sheet stretched loosely over a bucket, Kantō style) sags into a shallow
//!   dish, `z = -sag (1 - ρ²/2 - ρ⁴/2)` with `ρ = r / R`: gentle in the middle, where the tops fight, and
//!   rising steeply to the rope that ties it, so a top knocked outward climbs and slides back, and only a
//!   hard blow sends it over the rim.
//! - **A top** is a cast-iron cone with no stem: its spin (signed), its axis's tilt (a small vector, the
//!   way it leans), the nutation's swing and where it is. Its axis precesses at `Ω = m g l / (I_s ω)`
//!   (the fast top's precession), so a lean walks round. While it spins fast enough to sleep
//!   (`ω² > 4 m g l I_p / I_s²`, the sleeping top's condition) the friction at its tip raises it upright;
//!   below that the lean grows, and past about half a radian the top falls over: it has stopped.
//! - **Friction at the tip** is a regularised Coulomb law (Ueda, Sasaki and Watanabe 2005): `μ m g` against
//!   the tip's slip, linear below a small slip speed. A leaning top's tip is off its axis, so the spin
//!   rolls it sideways and it wanders in loops as the lean precesses. The spin itself runs down with the
//!   tip's friction and the air's.
//! - **Two tops meeting** strike with an iron-on-iron restitution, and the corners of a spinning cast rim
//!   bite the other like a cam: they fly apart at a part of their rims' speed (`ω r (1 - cos π/n)` for n
//!   corners), the spin paying for it, and jump off the sheet. Their spinning rims also grind: the
//!   tangential impulse (at most `μ` times the normal) slows both spins and flings them apart (strongest
//!   when they spin the same way, their rims running against each other at the contact). The blow at the
//!   rim's height, above or below the centre of mass, kicks the axis by `ΔL / (I_s ω)`: a slow top is
//!   knocked over, a fast one shrugs, and a low top (filed down, the centre of mass low) is hard to upset.
//! - Past the canvas's edge a top goes over the bucket's rim: it is off.
//!
//! What is measured and what is chosen: SOURCES.md.

use serde::{Deserialize, Serialize};

pub const G: f64 = 9.81;
/// The fixed step (seconds).
pub const DT: f64 = 1.0 / 240.0;
/// The canvas's radius over the bucket (m): a small 16 cm tub, the size children chose to keep the fight
/// close (a top a fifth of it across).
pub const R: f64 = 0.08;
/// How deep the canvas sags at the middle (m): a sheet tied loosely.
pub const SAG: f64 = 0.012;
/// The most tops on the canvas at once.
pub const MOST: usize = 8;

/// The tip's rounding (m): how far off the axis the contact walks per radian of lean.
const TIP: f64 = 0.0025;
/// Iron on canvas.
const MU_TIP: f64 = 0.05;
/// The slip speed below which the tip's friction is linear (m/s).
const SLIP: f64 = 0.03;
/// A fallen top dragging on its side.
const MU_FALLEN: f64 = 0.7;
/// The spin's run-down: a constant part (the tip's friction) and one with the spin (the air), per second.
const SPIN_C0: f64 = 7.0;
const SPIN_C1: f64 = 0.045;
/// Iron on iron: the restitution, and the rims' friction.
const RESTITUTION: f64 = 0.7;
const MU_RIM: f64 = 0.35;
/// How much of a cast edge's bite becomes the blow: a spinning rim's corners strike the other top like a
/// cam, so two fast tops meeting fly apart at a part of their rims' speed, the spin paying for it.
const KICK: f64 = 0.85;
/// The least time between one top's kicks (s): its rim must come round to bite again, and a heap of
/// tops meeting at once doesn't kick each other over and over in one moment.
const KICK_AGAIN: f64 = 0.08;
/// How much of the spin's energy spent in a kick moves the tops (the rest rings in the iron and the
/// sheet).
const KICK_EFFICIENCY: f64 = 0.3;
/// A blow's hop: the tops jump off the sheet, this much upward speed per m/s of the blow.
const HOP: f64 = 0.35;
/// How much of a blow's turning moment reaches the axis (the blow is spread round the rim's contact, not
/// struck at a point; chosen, to keep rounds playable).
const TIP_KICK: f64 = 0.3;
/// A top going over the rim goes at least this fast outward (m/s), and is thrown up off the rope at
/// this speed (m/s): about 3 cm high, clearing the tub's staves to come down on the stones.
const OVER_SPEED: f64 = 0.35;
const OVER_HOP: f64 = 0.75;
/// The lean (rad) past which a top falls over.
pub const FALL: f64 = 0.5;
/// The least lean a cast top keeps (its casting is never perfectly true).
const LEAN_MIN: f64 = 0.004;

/// The kinds of top, by their names in Tokyo (Gifu City History Museum's set).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// 高王: the biggest, tall and round, easy to spin.
    Takao,
    /// 中高: middling, its top cut in an octagon.
    Chudaka,
    /// ペチャ: the flattest, filed low and weighted; hard to spin, hard to beat.
    Pecha,
}

/// A kind's measures.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// The rim's radius (m).
    pub radius: f64,
    pub mass: f64,
    /// The centre of mass's height over the tip (m).
    pub com: f64,
    /// The rim's height over the tip (m): where it strikes another.
    pub rim: f64,
    /// Moments of inertia about the axis and about a line through the tip across it (kg m²).
    pub is: f64,
    pub ip: f64,
    /// The top face's corners (0: round).
    pub sides: u32,
    /// How much of the cord's spin it takes (a low top is hard to spin).
    pub spin_gain: f64,
    /// Its edge's bite: how far its rim's corners stand out of a circle, over its radius (`1 - cos π/n`
    /// for n corners: the octagon's 0.076, the filed hexagon's 0.134; the round takao's casting ridges).
    pub bite: f64,
}

impl Kind {
    pub fn shape(self) -> Shape {
        let (radius, mass, com, rim, sides, spin_gain, bite) = match self {
            Kind::Takao => (0.0175, 0.034, 0.0075, 0.0090, 0, 1.0, 0.04),
            Kind::Chudaka => (0.0150, 0.026, 0.0055, 0.0062, 8, 0.95, 0.076),
            Kind::Pecha => (0.0145, 0.025, 0.0034, 0.0038, 6, 0.86, 0.134),
        };
        let h = 2.0 * com;
        Shape {
            radius,
            mass,
            com,
            rim,
            // a solid cone: 3/10 m a² about its axis; across, through the tip, 3/20 m a² + 3/5 m h²
            is: 0.3 * mass * radius * radius,
            ip: 0.15 * mass * radius * radius + 0.6 * mass * h * h,
            sides,
            spin_gain,
            bite,
        }
    }

    pub fn all() -> [Kind; 3] {
        [Kind::Takao, Kind::Chudaka, Kind::Pecha]
    }

    /// The spin (rad/s) below which it can't sleep: `√(4 m g l I_p) / I_s`.
    pub fn sleeps_above(self) -> f64 {
        let s = self.shape();
        (4.0 * s.mass * G * s.com * s.ip).sqrt() / s.is
    }
}

/// Where a top is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum State {
    /// In the air from the hand, `left` seconds to landing.
    Flying {
        left: f64,
        from: [f64; 2],
        flight: f64,
    },
    Spinning,
    /// Fallen over on the canvas: stopped.
    Fallen,
    /// Over the rim (or never reached the canvas).
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Top {
    pub kind: Kind,
    /// The seat that threw it.
    pub owner: usize,
    pub pos: [f64; 2],
    pub vel: [f64; 2],
    /// rad/s; its sign is the way it turns.
    pub spin: f64,
    /// The axis's lean (rad), toward where it leans.
    pub tilt: [f64; 2],
    /// The nutation's swing (rad) and its phase (turns).
    pub nut: f64,
    pub nut_phase: f64,
    /// The face's turn (rad, 0..2π), for drawing.
    pub turn: f64,
    pub state: State,
    /// Seconds in its state.
    pub age: f64,
    /// Its height off the sheet (m) and its speed upward, after a blow made it jump (drawn; the fight
    /// itself is on the sheet's plane).
    #[serde(default)]
    pub hop: [f64; 2],
    /// Seconds since its edge last bit another (a corner's kick needs the rim to come round again).
    #[serde(default)]
    pub since_kick: f64,
}

/// What happened on the canvas, for the sound, the picture and the rules.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// Top `i` landed on the canvas, this hard (m/s).
    Landed { i: usize, speed: f64 },
    /// Top `i` missed the canvas.
    Missed { i: usize },
    /// Tops `i` and `j` struck, the blow's impulse (N s) and the rims' grind.
    Clash {
        i: usize,
        j: usize,
        at: [f64; 2],
        blow: f64,
        grind: f64,
        /// Where `i` and `j` stood as they struck (their centres, m), for the drawing of the blow.
        pair: [[f64; 2]; 2],
    },
    /// Top `i` fell over: stopped.
    Fell { i: usize },
    /// Top `i` went over the rim.
    Over { i: usize },
    /// Top `i`, flung over the rim, came down on the stones beside the bucket, this hard (m/s).
    Down { i: usize, speed: f64 },
}

/// The rules the canvas keeps, each one a switch.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Physics {
    /// The canvas sags into a bowl (off: stretched flat).
    pub sag: bool,
    /// Friction: the tip's and the air's (off: the tops glide and never run down).
    pub friction: bool,
}

impl Default for Physics {
    fn default() -> Self {
        Physics {
            sag: true,
            friction: true,
        }
    }
}

/// The canvas and the tops on it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Canvas {
    pub tops: Vec<Top>,
    pub rules: Physics,
    /// Seconds simulated.
    pub t: f64,
    #[serde(skip)]
    pub events: Vec<Event>,
    /// When each pair last struck (so a grinding contact sounds as a run of blows, not every step).
    #[serde(skip)]
    struck: [[f64; MOST]; MOST],
}

/// A rotation by a small angle `a` (rad) as its cosine and sine, from their series, made exactly unit: no
/// library trigonometry, so the same everywhere.
pub fn small_turn(a: f64) -> (f64, f64) {
    let a = a.clamp(-0.5, 0.5);
    let a2 = a * a;
    let c = 1.0 - a2 / 2.0 + a2 * a2 / 24.0;
    let s = a * (1.0 - a2 / 6.0 + a2 * a2 / 120.0);
    let n = (c * c + s * s).sqrt();
    (c / n, s / n)
}

fn len(v: [f64; 2]) -> f64 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

impl Canvas {
    pub fn new(rules: Physics) -> Canvas {
        Canvas {
            tops: Vec::with_capacity(MOST),
            rules,
            t: 0.0,
            events: Vec::with_capacity(32),
            struck: [[-1.0; MOST]; MOST],
        }
    }

    /// A top thrown: in the air for `flight` seconds from `from`, landing at `at` moving `vel`, spinning
    /// `spin`, leaning `tilt`. Its index, or None with the canvas full.
    #[allow(clippy::too_many_arguments)] // (a throw is these, all of them)
    pub fn throw(
        &mut self,
        kind: Kind,
        owner: usize,
        from: [f64; 2],
        at: [f64; 2],
        vel: [f64; 2],
        spin: f64,
        tilt: [f64; 2],
        flight: f64,
    ) -> Option<usize> {
        if self.tops.len() >= MOST {
            return None;
        }
        self.tops.push(Top {
            kind,
            owner,
            pos: at,
            vel,
            spin,
            tilt,
            nut: 0.0,
            nut_phase: 0.0,
            turn: 0.0,
            state: State::Flying {
                left: flight.max(0.0),
                from,
                flight: flight.max(0.0),
            },
            age: 0.0,
            hop: [0.0, 0.0],
            since_kick: 1.0,
        });
        Some(self.tops.len() - 1)
    }

    /// The pull of the sag at `p` (m/s²).
    pub fn slope(&self, p: [f64; 2]) -> [f64; 2] {
        if !self.rules.sag {
            return [0.0, 0.0];
        }
        // z = -sag (1 - ρ²/2 - ρ⁴/2), ρ = r / R: a dish, gentle in the middle and rising steeply to the rope
        let rho2 = (p[0] * p[0] + p[1] * p[1]) / (R * R);
        let k = -G * SAG / (R * R) * (1.0 + rho2);
        [k * p[0], k * p[1]]
    }

    /// How many tops are still spinning on the canvas (or in the air toward it).
    pub fn spinning(&self) -> usize {
        self.tops
            .iter()
            .filter(|t| matches!(t.state, State::Spinning | State::Flying { .. }))
            .count()
    }

    /// One fixed step.
    pub fn step(&mut self) {
        self.t += DT;
        for i in 0..self.tops.len() {
            self.move_top(i);
        }
        self.collide();
    }

    /// Steps until `seconds` more have passed.
    pub fn run(&mut self, seconds: f64) {
        let end = self.t + seconds;
        while self.t + DT * 0.5 < end {
            self.step();
        }
    }

    fn move_top(&mut self, i: usize) {
        let mut top = self.tops[i];
        top.age += DT;
        top.since_kick = (top.since_kick + DT).min(1.0);
        if top.hop[0] > 0.0 || top.hop[1] > 0.0 {
            top.hop[1] -= G * DT;
            top.hop[0] += top.hop[1] * DT;
            if top.hop[0] <= 0.0 {
                if top.state == State::Off {
                    self.events.push(Event::Down {
                        i,
                        speed: len(top.vel),
                    });
                }
                top.hop = [0.0, 0.0];
            }
        }
        match top.state {
            State::Flying { left, from, flight } => {
                if left - DT > 0.0 {
                    top.state = State::Flying {
                        left: left - DT,
                        from,
                        flight,
                    };
                } else if len(top.pos) > R - 0.2 * top.kind.shape().radius {
                    top.state = State::Off;
                    top.age = 0.0;
                    self.events.push(Event::Missed { i });
                } else {
                    top.state = State::Spinning;
                    top.age = 0.0;
                    self.events.push(Event::Landed {
                        i,
                        speed: len(top.vel) + 0.6,
                    });
                }
            }
            State::Spinning => self.spin_top(i, &mut top),
            State::Fallen => {
                let a = self.slope(top.pos);
                let v = top.vel;
                let s = len(v).max(SLIP);
                top.vel = [
                    v[0] + (a[0] * 0.3 - MU_FALLEN * G * v[0] / s) * DT,
                    v[1] + (a[1] * 0.3 - MU_FALLEN * G * v[1] / s) * DT,
                ];
                top.pos = [top.pos[0] + top.vel[0] * DT, top.pos[1] + top.vel[1] * DT];
                if len(top.pos) > R {
                    top.state = State::Off;
                    top.age = 0.0;
                }
            }
            State::Off => {
                // over the rim through the air, and down onto the ground beside the bucket, skidding to
                // a stop on the stones
                let drag = if top.hop[0] > 0.0 { 0.0 } else { 6.0 };
                // (and stops against whatever is there: a knee, a doorstep)
                if len(top.pos) > 1.7 * R && top.hop[0] <= 0.0 {
                    top.vel = [0.0, 0.0];
                }
                top.vel = [
                    top.vel[0] * (1.0 - drag * DT),
                    top.vel[1] * (1.0 - drag * DT),
                ];
                top.pos = [top.pos[0] + top.vel[0] * DT, top.pos[1] + top.vel[1] * DT];
                top.spin *= 1.0 - 4.0 * DT;
            }
        }
        self.tops[i] = top;
    }

    fn spin_top(&mut self, i: usize, top: &mut Top) {
        let s = top.kind.shape();
        let a = self.slope(top.pos);
        let mut acc = a;
        if self.rules.friction {
            // the tip, off the axis by the lean, rolls the top sideways as it spins
            let w = top.spin;
            let vc = [
                top.vel[0] - w * TIP * top.tilt[1],
                top.vel[1] + w * TIP * top.tilt[0],
            ];
            let k = MU_TIP * G / len(vc).max(SLIP);
            acc = [acc[0] - k * vc[0], acc[1] - k * vc[1]];
            // the spin runs down
            let mag = top.spin.abs();
            let next = (mag - (SPIN_C0 + SPIN_C1 * mag) * DT).max(0.0);
            top.spin = if top.spin < 0.0 { -next } else { next };
        }
        top.vel = [top.vel[0] + acc[0] * DT, top.vel[1] + acc[1] * DT];
        top.pos = [top.pos[0] + top.vel[0] * DT, top.pos[1] + top.vel[1] * DT];
        self.lean(top, &s);
        top.turn += top.spin * DT;
        top.turn -= std::f64::consts::TAU * (top.turn / std::f64::consts::TAU).floor();
        if len(top.pos) > R - 0.2 * s.radius {
            top.state = State::Off;
            top.age = 0.0;
            // it goes over with what speed it had, at least a little outward
            let r = len(top.pos).max(1e-9);
            let out = [top.pos[0] / r, top.pos[1] / r];
            let vo = top.vel[0] * out[0] + top.vel[1] * out[1];
            if vo < OVER_SPEED {
                top.vel = [
                    top.vel[0] + out[0] * (OVER_SPEED - vo),
                    top.vel[1] + out[1] * (OVER_SPEED - vo),
                ];
            }
            // and the rope's edge throws it up as it goes: it flies clear of the tub's staves
            top.hop = [top.hop[0].max(1e-6), top.hop[1].max(OVER_HOP)];
            self.events.push(Event::Over { i });
        } else if len(top.tilt) + top.nut > FALL || top.spin.abs() < 2.0 {
            top.state = State::Fallen;
            top.age = 0.0;
            top.spin = 0.0;
            self.events.push(Event::Fell { i });
        }
    }

    /// The axis: precession, rising while it sleeps, falling once it can't, and the nutation dying away.
    fn lean(&self, top: &mut Top, s: &Shape) {
        let w = top.spin;
        let wa = w.abs().max(1.0);
        let omega = (s.mass * G * s.com / (s.is * wa)).min(60.0) * w.signum();
        let (c, sn) = small_turn(omega * DT);
        let [x, y] = top.tilt;
        top.tilt = [c * x - sn * y, sn * x + c * y];
        let sleeps = top.kind.sleeps_above();
        let lean = len(top.tilt);
        let grow = if !self.rules.friction {
            // no friction at the tip: nothing raises it, and it never runs down
            1.0
        } else if wa > sleeps {
            1.0 - 0.45 * (1.0 - sleeps / wa) * DT
        } else {
            // gravity wins: the lean grows, faster the further over it is
            1.0 + (3.0 * (1.0 - wa / sleeps) + 2.0 * lean) * DT
        };
        let mut t = [top.tilt[0] * grow, top.tilt[1] * grow];
        let l = len(t);
        if l < LEAN_MIN {
            // never quite true: a lean of the casting's flaw, the way it last leaned
            let d = if l > 1e-12 {
                [t[0] / l, t[1] / l]
            } else {
                [1.0, 0.0]
            };
            t = [d[0] * LEAN_MIN, d[1] * LEAN_MIN];
        }
        top.tilt = t;
        top.nut *= 1.0 - 2.5 * DT;
        top.nut_phase += s.is * wa / s.ip * DT / std::f64::consts::TAU;
        top.nut_phase -= top.nut_phase.floor();
    }

    fn collide(&mut self) {
        let n = self.tops.len();
        for i in 0..n {
            for j in i + 1..n {
                let on = |t: &Top| matches!(t.state, State::Spinning | State::Fallen);
                if on(&self.tops[i]) && on(&self.tops[j]) {
                    self.pair(i, j);
                }
            }
        }
    }

    fn pair(&mut self, i: usize, j: usize) {
        let (a, b) = (self.tops[i], self.tops[j]);
        let (sa, sb) = (a.kind.shape(), b.kind.shape());
        let d = [b.pos[0] - a.pos[0], b.pos[1] - a.pos[1]];
        let dist = len(d);
        let reach = sa.radius + sb.radius;
        if dist >= reach || dist < 1e-9 {
            return;
        }
        let n = [d[0] / dist, d[1] / dist];
        let t = [-n[1], n[0]];
        let (ia, ib) = (1.0 / sa.mass, 1.0 / sb.mass);
        let overlap = reach - dist;
        // pushed apart, by their masses
        let (pa, pb) = (ia / (ia + ib), ib / (ia + ib));
        let mut a = a;
        let mut b = b;
        a.pos = [
            a.pos[0] - n[0] * overlap * pa,
            a.pos[1] - n[1] * overlap * pa,
        ];
        b.pos = [
            b.pos[0] + n[0] * overlap * pb,
            b.pos[1] + n[1] * overlap * pb,
        ];
        let vn = (b.vel[0] - a.vel[0]) * n[0] + (b.vel[1] - a.vel[1]) * n[1];
        // the iron's rebound, shared by their masses
        let struck = if vn < 0.0 {
            -(1.0 + RESTITUTION) * vn / (ia + ib)
        } else {
            0.0
        };
        let ([dva, dvb], [da, db]) = bites(&mut a, &mut b, n, vn);
        let (ja, jb) = (struck + dva * sa.mass, struck + dvb * sb.mass);
        let blow = ja.max(jb);
        // they jump off the sheet with it
        for (t, dv) in [(&mut a, ja * ia), (&mut b, jb * ib)] {
            let up = (HOP * dv).min(0.45);
            if up > 0.05 && t.hop[0] <= 0.0 {
                t.hop = [1e-6, up];
            }
        }
        // a resting contact still presses: the rims grind on it
        let press = (300.0 * overlap * DT).min(2.0e-4);
        let (ja, jb) = (ja + press, jb + press);
        let jn = 0.5 * (ja + jb);
        a.vel = [a.vel[0] - ja * n[0] * ia, a.vel[1] - ja * n[1] * ia];
        b.vel = [b.vel[0] + jb * n[0] * ib, b.vel[1] + jb * n[1] * ib];
        // a corner's blow is off the line between them: it throws the other aside as well as away
        let (sa_, sb_) = (dva * sine(db), dvb * sine(da));
        a.vel = [a.vel[0] + t[0] * sa_, a.vel[1] + t[1] * sa_];
        b.vel = [b.vel[0] + t[0] * sb_, b.vel[1] + t[1] * sb_];
        // the rims' surfaces at the contact, against each other
        let u = (a.vel[0] - b.vel[0]) * t[0]
            + (a.vel[1] - b.vel[1]) * t[1]
            + a.spin * sa.radius
            + b.spin * sb.radius;
        let k = ia + ib + sa.radius * sa.radius / sa.is + sb.radius * sb.radius / sb.is;
        let lim = MU_RIM * jn;
        let jt = (-u / k).clamp(-lim, lim);
        a.vel = [a.vel[0] + jt * t[0] * ia, a.vel[1] + jt * t[1] * ia];
        b.vel = [b.vel[0] - jt * t[0] * ib, b.vel[1] - jt * t[1] * ib];
        if a.state == State::Spinning {
            a.spin += sa.radius * jt / sa.is;
        }
        if b.state == State::Spinning {
            b.spin += sb.radius * jt / sb.is;
        }
        // the blow lands at the lower rim's height: above a top's centre of mass it tips the axis one way,
        // below it the other
        let z = sa.rim.min(sb.rim);
        let pa_imp = [-ja * n[0] + jt * t[0], -ja * n[1] + jt * t[1]];
        let pb_imp = [jb * n[0] - jt * t[0], jb * n[1] - jt * t[1]];
        kick(&mut a, &sa, z - sa.com, pa_imp);
        kick(&mut b, &sb, z - sb.com, pb_imp);
        self.tops[i] = a;
        self.tops[j] = b;
        let last = self.struck[i.min(MOST - 1)][j.min(MOST - 1)];
        if blow > 2.0e-4 || (jt.abs() > 2.0e-5 && self.t - last > 0.09) {
            self.struck[i.min(MOST - 1)][j.min(MOST - 1)] = self.t;
            self.events.push(Event::Clash {
                i,
                j,
                at: [a.pos[0] + n[0] * sa.radius, a.pos[1] + n[1] * sa.radius],
                blow,
                grind: jt.abs(),
                pair: [a.pos, b.pos],
            });
        }
    }
}

/// The cast edges' bite as two tops meet along `n` (from a to b) closing at `vn`: each spinning rim's
/// corners strike the other as they come round. The kick each is given (m/s: a's away from b, b's away
/// from a) and how far off the line between them it goes (rad); each pays for its kick out of its spin.
fn bites(a: &mut Top, b: &mut Top, n: [f64; 2], vn: f64) -> ([f64; 2], [f64; 2]) {
    let (sa, sb) = (a.kind.shape(), b.kind.shape());
    // the cast edges' bite: each spinning rim's corners strike the other as they come round
    let bite = |t: &Top, s: &Shape| {
        if t.state == State::Spinning {
            t.spin.abs() * s.radius * s.bite
        } else {
            0.0
        }
    };
    // how square a corner meets the other (a corner strikes hard, a flat glances) and which way it
    // throws it, from where on its rim each top is turned to the contact
    let (fa, da) = corner(a, &sa, angle(n[1], n[0]));
    let (fb, db) = corner(b, &sb, angle(-n[1], -n[0]));
    let (ka, kb) = (bite(a, &sa) * fa, bite(b, &sb) * fb);
    // then each rim's corners throw the other off: a top's tip holds in the cotton, so the one bitten
    // harder flies further (the sheet takes the rest), and each pays for its kick out of its spin
    let bitten = KICK * (ka + kb);
    // (not again while they already fly apart from this meeting)
    let ready = a.since_kick > KICK_AGAIN && b.since_kick > KICK_AGAIN;
    let short = if ready && ka + kb > 0.0 && vn < 0.5 * bitten {
        bitten
    } else {
        0.0
    };
    if short > 0.0 {
        a.since_kick = 0.0;
        b.since_kick = 0.0;
    }
    let (dva, dvb) = if short > 0.0 {
        (short * kb / (ka + kb), short * ka / (ka + kb))
    } else {
        (0.0, 0.0)
    };
    for (t, sh, dv, m) in [(&mut *a, &sa, dvb, sb.mass), (&mut *b, &sb, dva, sa.mass)] {
        let e = 0.5 * sh.is * t.spin * t.spin;
        let cost = 0.5 * m * dv * dv / KICK_EFFICIENCY;
        if e > 0.0 && cost > 0.0 {
            t.spin *= ((e - cost).max(0.0) / e).sqrt();
        }
    }
    ([dva, dvb], [da, db])
}

/// The angle of `(x, y)` (rad, -π..π) from `+ − × ÷` alone, so it comes out the same on every phone
/// (the library's `atan2` may round differently): an odd polynomial for the arctangent on the octant,
/// good to a thousandth of a radian, which is all a corner's place needs.
fn angle(y: f64, x: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    let (ax, ay) = (x.abs(), y.abs());
    if ax < 1e-300 && ay < 1e-300 {
        return 0.0;
    }
    let z = ax.min(ay) / ax.max(ay);
    let z2 = z * z;
    let mut a = z
        * (0.999_866 + z2 * (-0.330_299_5 + z2 * (0.180_141 + z2 * (-0.085_133 + z2 * 0.020_835))));
    if ay > ax {
        a = FRAC_PI_2 - a;
    }
    if x < 0.0 {
        a = PI - a;
    }
    if y < 0.0 {
        -a
    } else {
        a
    }
}

/// The sine of a small angle (|x| under 1 rad), from its series: `+ − × ÷` alone, the same everywhere.
fn sine(x: f64) -> f64 {
    let x2 = x * x;
    x * (1.0 - x2 / 6.0 * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0)))
}

/// Where top `t`'s rim meets another at the angle `at` (rad, on the canvas): how hard its edge bites
/// there (a corner square on, 1.65; the middle of a flat, 0.35; a round casting's ridges between), and
/// how far off the line between them its blow is thrown (rad, the way it spins).
fn corner(t: &Top, s: &Shape, at: f64) -> (f64, f64) {
    let sides = if s.sides == 0 { 12.0 } else { s.sides as f64 };
    let c = (at - t.turn) * sides / std::f64::consts::TAU;
    let c = c - c.floor();
    let square = (2.0 * c - 1.0).abs();
    let f = if s.sides == 0 {
        0.7 + 0.6 * square
    } else {
        0.35 + 1.3 * square
    };
    (f, 0.7 * (2.0 * c - 1.0) * t.spin.signum())
}

/// An impulse `p` (N s, horizontal) at height `h` over the centre of mass: the axis moves by the change in
/// angular momentum over the spin's (`h ẑ × p / (I_s ω)`), and the nutation swings with it. (A part of it,
/// `TIP_KICK`: the blow is spread round the rim's contact, not struck at a point.)
fn kick(top: &mut Top, s: &Shape, h: f64, p: [f64; 2]) {
    if top.state != State::Spinning {
        return;
    }
    // (a top barely turning still has some spin to be knocked about by)
    let w = if top.spin < 0.0 {
        top.spin.min(-5.0)
    } else {
        top.spin.max(5.0)
    };
    let l = s.is * w;
    let dx = TIP_KICK * h * -p[1] / l;
    let dy = TIP_KICK * h * p[0] / l;
    let (dx, dy) = (dx.clamp(-0.4, 0.4), dy.clamp(-0.4, 0.4));
    top.tilt = [top.tilt[0] + dx, top.tilt[1] + dy];
    top.nut = (top.nut + 0.6 * (dx * dx + dy * dy).sqrt()).min(0.4);
}

#[cfg(test)]
#[path = "physics_tests.rs"]
mod tests;
