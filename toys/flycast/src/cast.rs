//! The rod and the line (SOURCES.md, "The rules it follows"). A stroke drives the rod and stops it; the
//! line overtakes the stopped tip in a loop that unrolls at the speed the stroke gave it (`Loop`), the part
//! already unrolled lying straight from the tip, the rest coming round the loop's nose. A back cast must
//! straighten behind before the forward stroke: start forward too soon and the line cracks and the cast
//! collapses short; wait too long and it falls toward the meadow and the forward cast has nothing to pull.
//! Once a loop has turned over, the line is a chain of beads under gravity and air (`step_chain`): it
//! falls, lies on the water, and is carried by the current, faster in mid-stream than under the banks. The
//! middle of the line, on faster water than the fly, bellies downstream and, once its slack is used up,
//! pulls the fly faster than the water it sits on: drag.

use crate::river::{self, HAND};

/// Beads along the line, tip to fly.
pub const N: usize = 44;
/// The rod (m): a nine-foot split cane.
pub const ROD: f64 = 2.75;
/// The leader's length (m): fine gut a trout doesn't mind falling near it.
pub const LEADER: f64 = 2.6;
/// The simulation's step (s).
pub const H: f64 = 1.0 / 240.0;
/// The line out beyond the tip a stroke of no power and of full power carries (m).
pub const SHORTEST: f64 = 3.0;
pub const LONGEST: f64 = 15.5;
/// How fast a back cast unrolls (the loop's nose, m/s), and a forward cast at no and full power.
const BACK_SPEED: f64 = 11.0;
const FORWARD_SLOW: f64 = 8.0;
const FORWARD_FAST: f64 = 16.0;
/// How long a straightened back cast stays up before it begins to fall (s).
const HOLD_BACK: f64 = 0.35;
/// The loop's radius (m).
const LOOP_R: f64 = 0.4;
/// The rod's angles up from the water toward the cast (degrees; past 90 the tip is behind the angler).
const REST: f64 = 14.0;
const BACK_STOP: f64 = 112.0;
const FORWARD_STOP: f64 = 42.0;
const STRIKE: f64 = 62.0;
/// Air's grip on the line (1/s: a falling line's terminal speed is g over it) and gravity.
const AIR: f64 = 3.0;
const G: f64 = 9.8;

pub type V3 = [f64; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn len3(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn unit(a: V3) -> V3 {
    let l = len3(a);
    if l > 1e-9 {
        mul(a, 1.0 / l)
    } else {
        [0.0, 1.0, 0.0]
    }
}
fn lerp(a: V3, b: V3, k: f64) -> V3 {
    add(a, mul(sub(b, a), k))
}

/// A horizontal direction `phi` radians from upstream toward the far bank.
pub fn heading(phi: f64) -> V3 {
    [phi.sin(), phi.cos(), 0.0]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Back,
    Forward,
}

/// How a forward stroke met the back cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    /// Before the back cast straightened: it cracks, and the cast collapses.
    Early,
    /// As it straightened, or a little after.
    Good,
    /// After it had begun to fall.
    Late,
    /// After it lay on the meadow.
    Grounded,
}

/// What the line did this step, for the river and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// A loop turned over (straightened) at its far end.
    Turned(Kind),
    /// The line cracked like a whip (a forward stroke too soon).
    Cracked,
    /// The fly touched the water there; `slap` if the cast collapsed onto it.
    Landed { at: [f64; 2], slap: bool },
    /// A bead of the line itself (not the leader) touched the water there.
    Touched([f64; 2]),
}

#[derive(Clone, Debug)]
struct Loop {
    kind: Kind,
    start: V3,
    dir: V3,
    up: V3,
    speed: f64,
    age: f64,
    /// Where the beads were as the stroke began (the loop forms out of them).
    from: [V3; N],
    /// Collapses (the loop dies) once the nose is this far out (m), or turns over at the end.
    dies_at: f64,
    turned: Option<f64>,
}

impl Loop {
    /// Bead `i`'s place `age` seconds into the loop.
    fn bead(&self, i: usize, seg: f64) -> V3 {
        let len = seg * (N - 1) as f64;
        let s = seg * i as f64;
        let mut r = LOOP_R;
        let n_max = (len - std::f64::consts::PI * r).max(0.0);
        let mut n = (self.age * self.speed).min(n_max);
        if let Some(t) = self.turned {
            // the loop's last curl straightens out
            let k = ((self.age - t) / 0.12).clamp(0.0, 1.0);
            r *= 1.0 - k;
            n = n_max + (len - n_max) * k;
        }
        let p = if s <= n {
            add(self.start, mul(self.dir, s))
        } else if s <= n + std::f64::consts::PI * r && r > 1e-6 {
            let psi = (s - n) / r;
            add(
                self.start,
                add(
                    mul(self.dir, n + r * psi.sin()),
                    mul(self.up, r * (1.0 - psi.cos())),
                ),
            )
        } else {
            let k = s - n - std::f64::consts::PI * r;
            add(self.start, add(mul(self.dir, n - k), mul(self.up, 2.0 * r)))
        };
        // the fly leg still trails from where the line was as the stroke began
        let w = (self.age / 0.18).clamp(0.0, 1.0);
        let w = w * w * (3.0 - 2.0 * w);
        let q = lerp(self.from[i], p, w);
        [q[0], q[1], q[2].max(0.0)]
    }

    fn nose(&self, seg: f64) -> f64 {
        let len = seg * (N - 1) as f64;
        (self.age * self.speed).min(len)
    }
}

pub struct Cast {
    pub beads: [V3; N],
    prev: [V3; N],
    /// The line's length beyond the tip (m), and a bead's share of it.
    pub seg: f64,
    aloft: Option<Loop>,
    /// The rod: its direction across (radians from upstream) and angle up (degrees), and where it goes.
    pub phi: f64,
    pub theta: f64,
    goal: f64,
    /// How quickly the rod moves to its goal now (1/s).
    brisk: f64,
    /// The last stroke's kind, when the back cast began and how long it takes to straighten.
    pub last: Kind,
    back_at: f64,
    back_takes: f64,
    pub t: f64,
    /// The fly's speed through the water it sits on, smoothed (m/s), and how long it has dragged.
    pub skate: f64,
    pub dragging: f64,
    /// How fast the line moves now (its fastest bead, m/s), for the swish.
    pub speed: f64,
    /// A fish on: the line runs straight from the tip to it.
    pub held: Option<V3>,
    /// Which beads were on the water last step.
    wet: [bool; N],
    /// Whether the landing to come collapsed (a slap), and the slack the cast lays (a share of its length).
    slap: bool,
    slack: f64,
    pub events: Vec<Ev>,
    /// The switch: the main current runs faster in mid-stream.
    pub thread: bool,
    acc: f64,
}

impl Default for Cast {
    fn default() -> Self {
        Cast::new()
    }
}

impl Cast {
    /// A short line lying on the water in front of the angler, the rod low.
    pub fn new() -> Cast {
        let phi = 0.25;
        let seg = 5.0 / (N - 1) as f64;
        let mut c = Cast {
            beads: [[0.0; 3]; N],
            prev: [[0.0; 3]; N],
            seg,
            aloft: None,
            phi,
            theta: REST,
            goal: REST,
            brisk: 4.0,
            last: Kind::Forward,
            back_at: -9.0,
            back_takes: 0.6,
            t: 0.0,
            skate: 0.0,
            dragging: 0.0,
            speed: 0.0,
            held: None,
            wet: [false; N],
            slap: false,
            slack: 0.0,
            events: Vec::with_capacity(16),
            thread: true,
            acc: 0.0,
        };
        let tip = c.tip();
        let d = heading(phi);
        for i in 0..N {
            let s = seg * i as f64;
            let p = add(tip, mul(d, s));
            c.beads[i] = [p[0], p[1], (tip[2] * (1.0 - s / 1.2)).max(0.0)];
        }
        c.prev = c.beads;
        c
    }

    /// The rod's tip now.
    pub fn tip(&self) -> V3 {
        tip_at(self.phi, self.theta)
    }

    /// The line's length beyond the tip (m).
    pub fn len(&self) -> f64 {
        self.seg * (N - 1) as f64
    }

    pub fn fly(&self) -> V3 {
        self.beads[N - 1]
    }

    /// Whether the fly sits on the water (not in the air, not on the grass, no fish on).
    pub fn fishing(&self) -> bool {
        let f = self.fly();
        self.aloft.is_none() && self.held.is_none() && f[2] <= 1e-6 && river::wet(f[0], f[1])
    }

    /// Whether a loop is unrolling in the air now, and which.
    pub fn unrolling(&self) -> Option<(Kind, f64)> {
        self.aloft
            .as_ref()
            .map(|l| (l.kind, l.nose(self.seg) / self.len().max(1e-6)))
    }

    /// When the back cast straightens, if one is in the air (s from now; negative once it has).
    pub fn back_due(&self) -> Option<f64> {
        (self.last == Kind::Back).then_some(self.back_at + self.back_takes - self.t)
    }

    /// Which stroke comes next: forward once a back cast is in the air, back otherwise.
    pub fn next(&self) -> Kind {
        if self.last == Kind::Back && self.held.is_none() {
            Kind::Forward
        } else {
            Kind::Back
        }
    }

    /// A stroke of `power` (0..1) now; a forward one aims along `phi`. Says how a forward stroke was timed.
    pub fn stroke(&mut self, power: f64, phi: f64) -> (Kind, Timing) {
        let power = if power.is_finite() {
            power.clamp(0.0, 1.0)
        } else {
            0.0
        };
        match self.next() {
            Kind::Back => {
                self.back();
                (Kind::Back, Timing::Good)
            }
            Kind::Forward => {
                let timing = self.timing();
                self.forward(power, phi, timing);
                (Kind::Forward, timing)
            }
        }
    }

    fn timing(&self) -> Timing {
        let e = self.t - self.back_at;
        let grounded = self.beads[N / 2..]
            .iter()
            .any(|b| b[2] <= 1e-6 && !river::wet(b[0], b[1]));
        if e < 0.72 * self.back_takes {
            Timing::Early
        } else if grounded {
            Timing::Grounded
        } else if e <= self.back_takes + 0.5 {
            Timing::Good
        } else {
            Timing::Late
        }
    }

    /// The back cast: the line lifted off the water (or out of the air) and sent back behind.
    fn back(&mut self) {
        let fly = self.fly();
        let away = [fly[0] - HAND[0], fly[1] - HAND[1]];
        if away[0].hypot(away[1]) > 0.5 {
            self.phi = away[0].atan2(away[1]).clamp(-0.4, 0.9);
        }
        self.goal = BACK_STOP;
        self.brisk = 26.0;
        let stop = tip_at(self.phi, BACK_STOP);
        let h = heading(self.phi);
        let dir = unit(add(mul(h, -0.92), [0.0, 0.0, 0.40]));
        let side = [h[1], -h[0], 0.0];
        let up = unit(add(mul(side, -0.8), [0.0, 0.0, -0.55]));
        self.launch(Kind::Back, stop, dir, up, BACK_SPEED, f64::INFINITY);
        self.back_at = self.t;
        self.back_takes = (self.len() - std::f64::consts::PI * LOOP_R).max(0.5) / BACK_SPEED + 0.08;
        self.last = Kind::Back;
        self.slap = false;
    }

    fn forward(&mut self, power: f64, phi: f64, timing: Timing) {
        let (carry, slack) = match timing {
            Timing::Good => (1.0, 0.1),
            Timing::Late => (0.72, 0.14),
            Timing::Grounded => (0.5, 0.18),
            Timing::Early => (0.6, 0.0),
        };
        self.slack = slack;
        if phi.is_finite() {
            self.phi = phi.clamp(-0.4, 0.9);
        }
        let len = (SHORTEST + (LONGEST - SHORTEST) * power) * carry;
        self.seg = len.max(SHORTEST * 0.5) / (N - 1) as f64;
        self.goal = FORWARD_STOP;
        self.brisk = 30.0;
        let stop = tip_at(self.phi, FORWARD_STOP);
        let h = heading(self.phi);
        // aimed to straighten a little over the water, so the line falls flat and the fly last
        let drop = (0.45 - stop[2]) / len.max(1.0);
        let dir = unit(add(h, [0.0, 0.0, drop.clamp(-0.5, 0.1)]));
        let side = [h[1], -h[0], 0.0];
        let up = unit(add(mul(side, 0.75), [0.0, 0.0, 0.62]));
        let speed = FORWARD_SLOW + (FORWARD_FAST - FORWARD_SLOW) * power;
        let dies = if timing == Timing::Early {
            self.events.push(Ev::Cracked);
            self.slap = true;
            0.5 * self.len()
        } else {
            f64::INFINITY
        };
        self.launch(Kind::Forward, stop, dir, up, speed, dies);
        self.last = Kind::Forward;
    }

    fn launch(&mut self, kind: Kind, start: V3, dir: V3, up: V3, speed: f64, dies_at: f64) {
        // the beads re-spaced along the line's new length, so the loop forms out of where they are
        let mut from = self.beads;
        for (i, f) in from.iter_mut().enumerate() {
            let k = i as f64 / (N - 1) as f64;
            *f = sample(&self.beads, k);
        }
        self.aloft = Some(Loop {
            kind,
            start,
            dir,
            up,
            speed,
            age: 0.0,
            from,
            dies_at,
            turned: None,
        });
        self.held = None;
    }

    /// A new angler takes the rod: whatever lies on the water or the meadow, their first stroke lifts it.
    pub fn settle(&mut self) {
        if self.aloft.is_none() {
            self.last = Kind::Forward;
        }
    }

    /// The strike: the rod lifted.
    pub fn strike(&mut self) {
        self.goal = STRIKE;
        self.brisk = 22.0;
    }

    /// The line lifted off a fish just landed (or lost): a short line in front again.
    pub fn reset(&mut self) {
        let thread = self.thread;
        let t = self.t;
        *self = Cast::new();
        self.thread = thread;
        self.t = t;
    }

    /// Time moves `dt` seconds (any; stepped in `H`).
    pub fn step(&mut self, dt: f64) {
        self.events.clear();
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.acc = (self.acc + dt).min(0.1);
        while self.acc >= H {
            self.acc -= H;
            self.tick();
        }
    }

    fn tick(&mut self) {
        self.t += H;
        // the rod: quick in a stroke, then eased down to fish
        let k = 1.0 - (-self.brisk * H).exp();
        self.theta += (self.goal - self.theta) * k;
        if (self.theta - self.goal).abs() < 2.0 && self.goal != REST && self.aloft.is_none() {
            self.goal = REST;
            self.brisk = if self.held.is_some() { 6.0 } else { 2.2 };
        }
        if let Some(at) = self.held {
            self.hold_line(at);
            return;
        }
        let before = self.beads;
        if self.aloft.is_some() {
            self.step_loop();
        } else {
            self.step_chain();
        }
        let mut fastest: f64 = 0.0;
        for (b, p) in self.beads.iter().zip(before.iter()) {
            fastest = fastest.max(len3(sub(*b, *p)) / H);
        }
        self.speed += (fastest - self.speed) * 0.08;
        self.touchdowns();
        self.measure_drag(&before);
    }

    fn step_loop(&mut self) {
        let seg = self.seg;
        let Some(l) = self.aloft.as_mut() else { return };
        l.age += H;
        let len = seg * (N - 1) as f64;
        let n = l.nose(seg);
        let mut done = false;
        if l.turned.is_none() && n >= len - std::f64::consts::PI * LOOP_R {
            l.turned = Some(l.age);
            self.events.push(Ev::Turned(l.kind));
        }
        if n >= l.dies_at {
            done = true;
        }
        if let Some(t) = l.turned {
            let hold = if l.kind == Kind::Back { HOLD_BACK } else { 0.1 };
            if l.age - t > hold {
                done = true;
            }
        }
        for i in 0..N {
            self.prev[i] = self.beads[i];
            self.beads[i] = l.bead(i, seg);
        }
        if done {
            // the line's way through the air is spent: it falls from here
            let collapse = l.dies_at.is_finite();
            let forward = l.kind == Kind::Forward;
            self.aloft = None;
            if forward && !collapse {
                self.lay_slack();
            }
            for i in 0..N {
                self.prev[i] = self.beads[i];
                if collapse && i > N / 2 {
                    // a collapsed loop's fly leg piles forward onto the water
                    self.prev[i][1] -= 0.012;
                }
            }
        }
    }

    /// A forward cast straightened over the water falls in soft curves, not ruled straight: the slack the
    /// current must take up before it can pull the fly.
    fn lay_slack(&mut self) {
        let eps = self.slack.clamp(0.0, 0.3);
        if eps <= 0.0 {
            return;
        }
        let tip = self.beads[0];
        let end = self.beads[N - 1];
        let along = unit(sub(end, tip));
        let side = unit([along[1], -along[0], 0.0]);
        let wave = 1.7;
        let amp = wave / std::f64::consts::PI * eps.sqrt();
        for i in 1..N {
            let rel = sub(self.beads[i], tip);
            let s = rel[0] * along[0] + rel[1] * along[1] + rel[2] * along[2];
            let fade = (s / 1.5).min(1.0);
            let off = amp * fade * (std::f64::consts::TAU * s / wave + 0.7).sin();
            let p = add(tip, add(mul(rel, 1.0 - eps), mul(side, off)));
            self.beads[i] = p;
            self.prev[i] = p;
        }
    }

    /// The beads as a chain: gravity and air, the water's grip and its current, the grass's hold.
    fn step_chain(&mut self) {
        let damp = (-AIR * H).exp();
        for i in 1..N {
            let p = self.beads[i];
            let mut v = sub(p, self.prev[i]);
            self.prev[i] = p;
            if p[2] <= 1e-6 {
                if river::wet(p[0], p[1]) {
                    let u = -river::flow(p[0], p[1], self.thread) * H;
                    v = [v[0] * 0.75, v[1] + (u - v[1]) * 0.25, 0.0];
                } else {
                    v = [v[0] * 0.1, v[1] * 0.1, 0.0];
                }
            } else {
                v = mul(v, damp);
                v[2] -= G * H * H;
            }
            let q = add(p, v);
            self.beads[i] = [q[0], q[1], q[2].max(0.0)];
        }
        self.beads[0] = self.tip();
        let seg = self.seg;
        for _ in 0..8 {
            for i in 0..N - 1 {
                let d = sub(self.beads[i + 1], self.beads[i]);
                let l = len3(d);
                if l <= seg || l < 1e-9 {
                    continue;
                }
                let over = mul(d, (l - seg) / l);
                if i == 0 {
                    self.beads[1] = sub(self.beads[1], over);
                } else {
                    self.beads[i] = add(self.beads[i], mul(over, 0.5));
                    self.beads[i + 1] = sub(self.beads[i + 1], mul(over, 0.5));
                }
            }
        }
        for b in self.beads.iter_mut() {
            b[2] = b[2].max(0.0);
        }
    }

    /// A fish on: the line straight from the tip to it, sagging a little.
    fn hold_line(&mut self, at: V3) {
        let tip = self.tip();
        for i in 0..N {
            let k = i as f64 / (N - 1) as f64;
            let p = lerp(tip, at, k);
            let sag = 0.25 * (k * std::f64::consts::PI).sin();
            self.prev[i] = self.beads[i];
            self.beads[i] = [p[0], p[1], (p[2] - sag).max(0.0)];
        }
        self.speed *= 0.95;
    }

    /// Beads newly on the water: the fly's landing, and the line's own beads for the trout to see.
    fn touchdowns(&mut self) {
        let leader = (LEADER / self.seg.max(1e-6)).ceil() as usize;
        for i in 0..N {
            let b = self.beads[i];
            let w = b[2] <= 1e-6 && river::wet(b[0], b[1]);
            if w && !self.wet[i] && self.aloft.is_none() {
                if i == N - 1 {
                    self.events.push(Ev::Landed {
                        at: [b[0], b[1]],
                        slap: self.slap,
                    });
                    self.slap = false;
                } else if i + leader < N && i % 2 == 0 && self.events.len() < 14 {
                    self.events.push(Ev::Touched([b[0], b[1]]));
                }
            }
            self.wet[i] = w;
        }
    }

    /// How much faster than its water the fly moves: the line pulling it.
    fn measure_drag(&mut self, before: &[V3; N]) {
        let f = self.fly();
        if !self.fishing() {
            self.skate = 0.0;
            self.dragging = 0.0;
            return;
        }
        let v = sub(f, before[N - 1]);
        let u = -river::flow(f[0], f[1], self.thread);
        let s = (v[0] / H).hypot(v[1] / H - u);
        self.skate += (s - self.skate) * 0.05;
        if self.skate > 0.11 {
            self.dragging += H;
        } else {
            self.dragging = (self.dragging - 2.0 * H).max(0.0);
        }
    }
}

/// The rod's tip with the rod `theta` degrees up toward `phi`.
pub fn tip_at(phi: f64, theta: f64) -> V3 {
    let th = theta.to_radians();
    let h = heading(phi);
    add(
        HAND,
        add(mul(h, ROD * th.cos()), [0.0, 0.0, ROD * th.sin()]),
    )
}

/// The point `k` (0..1) of the way along the beads.
fn sample(b: &[V3; N], k: f64) -> V3 {
    let f = k.clamp(0.0, 1.0) * (N - 1) as f64;
    let i = (f.floor() as usize).min(N - 2);
    lerp(b[i], b[i + 1], f - i as f64)
}

/// The line out a cast needs to put the fly `d` m from the hand, as a stroke's power (0..1).
pub fn power_for(d: f64) -> f64 {
    // (the line falls in curves and the rod comes down: the fly lands about nine tenths of the line out)
    (((d - 1.65) / 0.9 - SHORTEST) / (LONGEST - SHORTEST)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(c: &mut Cast, s: f64) {
        for _ in 0..(s * 60.0) as usize {
            c.step(1.0 / 60.0);
        }
    }

    #[test]
    fn a_well_timed_cast_lays_the_fly_far_and_a_hurried_one_short() {
        let mut far = Cast::new();
        far.stroke(0.5, 0.3);
        assert_eq!(far.last, Kind::Back);
        let due = far.back_due().unwrap();
        run(&mut far, due.max(0.0) + 0.05);
        let (k, t) = far.stroke(0.6, 0.3);
        assert_eq!((k, t), (Kind::Forward, Timing::Good));
        run(&mut far, 3.0);
        let good = far.fly();
        assert!(far.fishing(), "{good:?}");

        let mut short = Cast::new();
        short.stroke(0.5, 0.3);
        run(&mut short, 0.15);
        let (_, t) = short.stroke(0.6, 0.3);
        assert_eq!(t, Timing::Early);
        run(&mut short, 3.0);
        let bad = short.fly();
        let reach = |p: V3| (p[0] - HAND[0]).hypot(p[1] - HAND[1]);
        assert!(reach(good) > reach(bad) + 1.5, "{good:?} {bad:?}");
        assert!(reach(good) > 9.0 && reach(good) < 14.0, "{good:?}");
    }

    #[test]
    fn the_fast_middle_drags_a_fly_cast_across_it() {
        let mut c = Cast::new();
        c.stroke(0.5, 0.0);
        let due = c.back_due().unwrap();
        run(&mut c, due + 0.05);
        c.stroke(0.75, 0.42);
        run(&mut c, 2.0);
        assert!(c.fishing());
        let mut dragged = false;
        for _ in 0..12 * 60 {
            c.step(1.0 / 60.0);
            dragged |= c.dragging > 0.3;
        }
        assert!(dragged);
        let mut calm = Cast::new();
        calm.thread = false;
        calm.stroke(0.5, 0.0);
        let due = calm.back_due().unwrap();
        run(&mut calm, due + 0.05);
        calm.stroke(0.75, 0.42);
        run(&mut calm, 2.0);
        let mut longest: f64 = 0.0;
        for _ in 0..5 * 60 {
            calm.step(1.0 / 60.0);
            longest = longest.max(calm.dragging);
        }
        assert!(longest < 0.3, "{longest}");
    }

    #[test]
    fn garbage_steps_and_strokes_stay_finite() {
        let mut c = Cast::new();
        c.stroke(f64::NAN, f64::INFINITY);
        c.step(f64::NAN);
        c.step(5.0);
        c.stroke(9.0, -9.0);
        run(&mut c, 2.0);
        assert!(c.beads.iter().flatten().all(|v| v.is_finite()));
    }
}
