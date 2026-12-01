//! The tidal race, as a vortex method: all of its motion is vortices. The narrows send the jet out between
//! two sheets of spin, one at each edge where the fast water meets the still (the shear); each sheet comes
//! down the narrows as a smooth sheet (solved exactly, `sheet`) and leaves them as point vortices, shed one
//! every few metres. Each vortex is carried by what all the others induce (Biot–Savart, each with a
//! Lamb–Oseen core), so between the two rows the water runs at the tide's speed and outside it lies still,
//! and the rows, unstable as any shear is (Kelvin–Helmholtz), roll up into whirlpools that drift off at
//! half the jet's speed, pair and merge (like-signed cores that touch become one, keeping their spin), and
//! spread and die. A finger in the water is a rock: the water past it sheds its own vortices, turn and
//! turn about (a Kármán street). The tide runs it: the jet's speed is the tide's, up to 20 knots, falling
//! to slack and turning. The numbers are SOURCES.md's.

use std::f64::consts::{PI, TAU};

/// The strongest current, m/s: 20 knots (visitnorway; Wikipedia gives up to 40 km/h).
pub const U_MAX: f64 = 10.3;
/// The narrows' half-width, m: the strait is 150 m wide.
pub const HALF: f64 = 75.0;
/// The tide's cycle as the toy runs it by itself, s, before it hurries through slack (`tide_rate`): about
/// six and a half minutes in all (the sea's is 12 h 25 min: flood, slack, ebb, slack). The moon, dragged,
/// runs it as fast as the finger.
pub const PERIOD: f64 = 600.0;
/// Where the sheets leave the narrows as vortices (m down the stream), and how far up they come from.
const SHED_Y: f64 = 2.0;
const SHEET_LEN: f64 = 600.0;
/// The spacing the sheets are shed at, m, and the cores they leave with.
const SHED_EVERY: f64 = 5.0;
const CORE0: f64 = 1.5;
/// How the whirlpools spread (an eddy viscosity, m²/s) and lose their spin (s).
const NU: f64 = 0.02;
const TAU_SPIN: f64 = 55.0;
/// The shores, m from the middle: the narrows' rock walls, then the strait widening slowly below them,
/// and past its end (it is 3 km long; the toy opens it a little sooner) the wide fjord.
pub fn shore(y: f64) -> f64 {
    if y < 0.0 {
        HALF + 1.0
    } else {
        HALF + 1.0 + 25.0 * (1.0 - (-y / 60.0).exp()) + 0.06 * y + 3.0 * (y - 1800.0).max(0.0)
    }
}
/// The sim's step, s.
pub const STEP: f64 = 1.0 / 30.0;
const MAX_VORTICES: usize = 420;
const G: f64 = 9.81;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Whirlpools steer each other",
    "Like whirlpools merge",
    "Spin pulls the surface down",
];
pub const ROLL: usize = 0;
pub const MERGE: usize = 1;
pub const DIP: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct Vortex {
    pub x: f64,
    pub y: f64,
    /// circulation, m²/s (positive turns anticlockwise seen from above)
    pub g: f64,
    /// core radius, m
    pub r: f64,
    pub age: f64,
    pub id: u32,
    /// how far it has turned (radians), for the brush
    pub turn: f64,
    /// sounded its gulp
    pub gulped: bool,
}

impl Vortex {
    /// The fastest the water goes round it (m/s), at 1.12 core radii (Lamb–Oseen).
    pub fn swirl(&self) -> f64 {
        0.1016 * self.g.abs() / self.r
    }
    /// How fast it turns at the core (rad/s).
    pub fn spin(&self) -> f64 {
        self.g / (TAU * self.r * self.r) * 0.75
    }
    /// How deep the surface dips at its eye (m): the cyclostrophic balance of a Lamb–Oseen vortex,
    /// ln 2 Γ² / (4π² g r²).
    pub fn dip(&self) -> f64 {
        (std::f64::consts::LN_2 * self.g * self.g / (4.0 * PI * PI * G * self.r * self.r)).min(6.0)
    }
}

/// A finger in the water: a rock the water sheds vortices past.
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub at: [f64; 2],
    pub vel: [f64; 2],
    acc: f64,
    side: f64,
    /// the water past it, m/s (for the brush's bow wave)
    pub past: [f64; 2],
}

pub struct Flow {
    pub vortices: Vec<Vortex>,
    /// the tide's phase (radians): the current is U_MAX sin(theta) into the fjord
    pub theta: f64,
    pub on: [bool; 3],
    /// which way the water runs now (+1 into the fjord, -1 out to sea), and how many times it turned
    pub dir: f64,
    pub turns: u32,
    pub rocks: Vec<Rock>,
    shed: [f64; 2],
    /// how far each sheet runs before it sheds again (m): never quite even
    gap: [f64; 2],
    /// slack water's boils, due
    boil: f64,
    next_id: u32,
    rng: u64,
    acc: f64,
    /// seconds of the race to run ahead (after a switch, so its difference shows at once)
    pub hurry: f64,
    /// events for the sound
    pub sheds: u32,
    pub gulps: u32,
    pub merges: u32,
}

impl Flow {
    pub fn new() -> Flow {
        Flow {
            vortices: Vec::with_capacity(MAX_VORTICES),
            theta: PI * 0.5,
            on: [true; 3],
            dir: 1.0,
            turns: 0,
            rocks: Vec::new(),
            shed: [0.0; 2],
            gap: [SHED_EVERY; 2],
            boil: 0.0,
            next_id: 1,
            rng: 0x9E37_79B9_7F4A_7C15,
            acc: 0.0,
            hurry: 0.0,
            sheds: 0,
            gulps: 0,
            merges: 0,
        }
    }

    /// The current through the narrows now, m/s (signed: into the fjord positive).
    pub fn current(&self) -> f64 {
        U_MAX * self.theta.sin()
    }
    /// The current along the way we look (m/s): negative while the tide has turned and we still look
    /// down the old stream.
    pub fn flowing(&self) -> f64 {
        self.current() * self.dir
    }
    /// How fast the tide's phase runs by itself (radians a second): it hurries through slack water,
    /// five times as fast at its stillest.
    pub fn tide_rate(&self) -> f64 {
        TAU / PERIOD * (1.0 + 6.0 * self.theta.cos().powi(8))
    }
    /// Its speed, m/s.
    pub fn speed(&self) -> f64 {
        self.current().abs()
    }

    fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The water's velocity at a point of the sea (m/s), from the sheets and every vortex.
    pub fn velocity(&self, x: f64, y: f64) -> [f64; 2] {
        let mut v = self.sheets(x, y);
        for w in &self.vortices {
            let k = induced(w, x, y);
            v[0] += k[0];
            v[1] += k[1];
        }
        v
    }

    /// What the two smooth sheets in the narrows induce down the stream: each a straight sheet of spin,
    /// strength the jet's speed per metre, from far up the narrows to where it breaks into vortices. Its
    /// along-stream part is exact (Biot–Savart integrated along the segment), smoothed over a metre at the
    /// edge; its part across the stream, which at a free sheet's end would fling the water sideways, the
    /// narrows' rock walls hold back, so it is left out.
    fn sheets(&self, x: f64, y: f64) -> [f64; 2] {
        let u = self.flowing();
        let mut v = 0.0;
        for (x0, gamma) in [(-HALF, u), (HALF, -u)] {
            let dx = x - x0;
            let dxs = (dx * dx + 1.0).sqrt().copysign(dx);
            let a = (y - (SHED_Y - SHEET_LEN)) / dxs;
            let b = (y - SHED_Y) / dxs;
            v += gamma / TAU * (a.atan() - b.atan());
        }
        [0.0, v]
    }

    /// Runs the race on by `dt` seconds (in fixed steps), the tide by `tide` radians.
    pub fn run(&mut self, dt: f64, tide: f64) {
        let before = self.current();
        self.theta = (self.theta + tide).rem_euclid(TAU);
        if before * self.current() < 0.0 {
            self.turns += 1;
        }
        // the new stream has got going: we cross the bridge to look down it
        if self.flowing() < -0.3 * U_MAX {
            self.cross();
        }
        self.acc = (self.acc + dt.clamp(0.0, 0.1)).min(4.0 * STEP);
        let mut steps = 0;
        while self.acc >= STEP && steps < 4 {
            self.acc -= STEP;
            self.step(STEP);
            steps += 1;
        }
        // ahead, a few steps a frame
        let mut extra = 0;
        while self.hurry > 0.0 && extra < 6 {
            self.hurry -= STEP;
            self.step(STEP);
            extra += 1;
        }
        self.rocks_on(dt);
    }

    /// The tide has turned and runs the other way: we cross the bridge to look down the stream again;
    /// what was rolling goes behind us, and the new race has already rolled up a little.
    fn cross(&mut self) {
        self.dir = -self.dir;
        self.vortices.clear();
        self.shed = [0.0; 2];
        self.hurry = self.hurry.max(30.0);
    }

    /// One step of the race.
    pub fn step(&mut self, dt: f64) {
        self.shed_sheets(dt);
        self.boils(dt);
        self.advect(dt);
        if self.on[MERGE] {
            self.merge();
        }
        self.age(dt);
    }

    fn shed_sheets(&mut self, dt: f64) {
        let u = self.flowing().max(0.0);
        // each sheet leaves at half the jet's speed
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            self.shed[i] += 0.5 * u * dt;
            while self.shed[i] >= self.gap[i] {
                let gap = self.gap[i];
                self.shed[i] -= gap;
                self.gap[i] = SHED_EVERY * (0.6 + 0.8 * self.rand());
                // the sheet's spin over that stretch, a little uneven (the shear's own noise, which the
                // instability grows)
                // (the race is never even: now and then a gust comes through the narrows)
                let gust = if self.rand() < 0.06 { 1.8 } else { 1.0 };
                let g = -side * u * gap * (0.55 + 0.9 * self.rand()) * gust;
                let x = side * HALF + (self.rand() - 0.5) * 7.0;
                let y = SHED_Y + self.shed[i] * 2.0;
                self.add(x, y, g, CORE0);
            }
        }
    }

    /// Slack water boils: the race's turbulence, no longer carried off, wells up in eddies of either sign
    /// across the strait (drawn: a few a second at the stillest).
    fn boils(&mut self, dt: f64) {
        let calm = 1.0 - self.flowing().abs() / (0.45 * U_MAX);
        if calm <= 0.0 {
            return;
        }
        self.boil += dt * 4.0 * calm;
        while self.boil >= 1.0 {
            self.boil -= 1.0;
            let x = (self.rand() - 0.5) * (2.0 * HALF + 50.0);
            let y = 12.0 + self.rand() * 240.0;
            let sign = if self.rand() < 0.5 { -1.0 } else { 1.0 };
            let g = sign * (30.0 + 60.0 * self.rand());
            let r = 2.0 + 1.5 * self.rand();
            self.add(x, y, g, r);
        }
    }

    pub fn add(&mut self, x: f64, y: f64, g: f64, r: f64) {
        if self.vortices.len() >= MAX_VORTICES || !x.is_finite() || !y.is_finite() {
            return;
        }
        let turn = self.rand() * TAU;
        self.vortices.push(Vortex {
            x,
            y,
            g,
            r,
            age: 0.0,
            id: self.next_id,
            turn,
            gulped: false,
        });
        self.next_id = self.next_id.wrapping_add(1).max(1);
    }

    fn advect(&mut self, dt: f64) {
        let n = self.vortices.len();
        let mut vel = vec![[0.0f64; 2]; n];
        if self.on[ROLL] {
            for (i, v) in vel.iter_mut().enumerate() {
                let a = self.vortices[i];
                *v = self.sheets(a.x, a.y);
            }
            for i in 0..n {
                let a = self.vortices[i];
                for j in (i + 1)..n {
                    let b = self.vortices[j];
                    let dx = a.x - b.x;
                    let dy = a.y - b.y;
                    let r2 = dx * dx + dy * dy;
                    let c2 = a.r * a.r + b.r * b.r;
                    let s = (1.0 - (-r2 / c2).exp()) / (TAU * r2.max(1e-9));
                    // b on a, and a on b
                    vel[i][0] -= b.g * s * dy;
                    vel[i][1] += b.g * s * dx;
                    vel[j][0] += a.g * s * dy;
                    vel[j][1] -= a.g * s * dx;
                }
            }
        } else {
            // the vortices don't steer each other: each goes down the stream at half the jet's speed
            let u = self.flowing().max(0.0);
            for (v, a) in vel.iter_mut().zip(&self.vortices) {
                *v = [0.0, 0.5 * u * (HALF / (HALF + 0.05 * a.y.max(0.0))).sqrt()];
            }
        }
        for (a, v) in self.vortices.iter_mut().zip(&vel) {
            // and the race's smaller turbulence jostles each about (drawn: a slow wander of ±1.1 m/s)
            let k = a.id as f64 * 1.7;
            let wx = 1.1 * (a.age * 0.31 + k).sin();
            let wy = 0.4 * (a.age * 0.23 + k * 1.3).cos();
            a.x += (v[0] + wx) * dt;
            a.y += (v[1] + wy) * dt;
            a.turn += a.spin() * dt;
        }
    }

    /// Like-signed cores close enough become one: their spin added, at their spin's centre, the core as
    /// wide as both. Close enough is a core size 0.31 of their distance apart (the measured onset of
    /// merging lies between 0.23 and 0.31, SOURCES.md).
    fn merge(&mut self) {
        let mut i = 0;
        while i < self.vortices.len() {
            let mut j = i + 1;
            while j < self.vortices.len() {
                let (a, b) = (self.vortices[i], self.vortices[j]);
                let dx = a.x - b.x;
                let dy = a.y - b.y;
                let reach = 1.6 * (a.r + b.r);
                if a.g * b.g > 0.0 && dx * dx + dy * dy < reach * reach {
                    let g = a.g + b.g;
                    let wa = a.g / g;
                    let m = &mut self.vortices[i];
                    m.x = a.x * wa + b.x * (1.0 - wa);
                    m.y = a.y * wa + b.y * (1.0 - wa);
                    m.g = g;
                    m.r = (a.r * a.r + b.r * b.r).sqrt();
                    m.age = a.age.max(b.age);
                    m.turn = if a.g.abs() > b.g.abs() {
                        a.turn
                    } else {
                        b.turn
                    };
                    m.gulped = a.gulped || b.gulped;
                    self.vortices.swap_remove(j);
                    if g.abs() > 150.0 {
                        self.merges += 1;
                    }
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
    }

    fn age(&mut self, dt: f64) {
        let fade = (-dt / TAU_SPIN).exp();
        let dip_on = self.on[DIP];
        let mut gulps = 0;
        self.vortices.retain_mut(|v| {
            v.age += dt;
            v.r = (v.r * v.r + 4.0 * NU * dt).sqrt();
            v.g *= fade;
            // against the shore it breaks up
            if v.x.abs() > shore(v.y) - v.r {
                v.g *= (-dt / 3.0).exp();
            }
            // and the rock of the narrows' walls ends it
            let in_rock = v.y < 0.0 && v.x.abs() > HALF + 2.0;
            if dip_on && !v.gulped && v.dip() > 2.5 {
                v.gulped = true;
                gulps += 1;
            }
            !in_rock
                && v.g.abs() > 9.0
                && v.y < 1400.0
                && v.y > -60.0
                && v.x.is_finite()
                && v.y.is_finite()
        });
        self.gulps += gulps;
    }

    /// The rocks (fingers) shed as the water goes past them.
    fn rocks_on(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        let mut new = Vec::new();
        for i in 0..self.rocks.len() {
            let r = self.rocks[i];
            let w = self.velocity(r.at[0], r.at[1]);
            // the water past the rock, relative to it, no faster than a hard stroke of a paddle could make
            let mut past = [w[0] - r.vel[0], w[1] - r.vel[1]];
            let s = (past[0] * past[0] + past[1] * past[1]).sqrt();
            if s > 16.0 {
                past = [past[0] * 16.0 / s, past[1] * 16.0 / s];
            }
            let s = s.min(16.0);
            let rock = &mut self.rocks[i];
            rock.past = past;
            // a body 6 m across sheds a vortex every 1.2 bodies of water past it, alternately each side
            const D: f64 = 6.0;
            rock.acc += s * dt;
            if s > 0.3 && rock.acc > 1.2 * D {
                rock.acc = 0.0;
                rock.side = -rock.side;
                let (ex, ey) = (past[0] / s, past[1] / s);
                // the side: left of the water's way is anticlockwise
                let (nx, ny) = (-ey, ex);
                let x = rock.at[0] + nx * rock.side * D * 0.5 + ex * D * 0.6;
                let y = rock.at[1] + ny * rock.side * D * 0.5 + ey * D * 0.6;
                new.push((x, y, rock.side * s * D * 1.4));
            }
        }
        for (x, y, g) in new {
            self.add(x, y, g, 1.6);
            self.sheds += 1;
        }
    }

    /// A finger down in the water (m), or moved: `vel` its speed over the sea, m/s.
    pub fn put_rock(&mut self, i: usize, at: [f64; 2], vel: [f64; 2]) {
        while self.rocks.len() <= i {
            self.rocks.push(Rock {
                at,
                vel: [0.0; 2],
                acc: 0.0,
                side: 1.0,
                past: [0.0; 2],
            });
        }
        let r = &mut self.rocks[i];
        r.at = at;
        r.vel = [vel[0].clamp(-40.0, 40.0), vel[1].clamp(-40.0, 40.0)];
    }

    /// Runs the race from nothing for `until` seconds, `steps` steps at most now and no more than about
    /// 12 ms of work (`toy_kit::work_clock`; the headless check, which has none, runs them all; a slice of the host's warming); true once done.
    pub fn warm(&mut self, until: f64, steps: usize, done: &mut f64) -> bool {
        let start = toy_kit::work_clock();
        for _ in 0..steps {
            if *done >= until {
                return true;
            }
            self.step(STEP);
            *done += STEP;
            if let (Some(a), Some(b)) = (start, toy_kit::work_clock()) {
                if b - a > 0.012 {
                    break;
                }
            }
        }
        *done >= until
    }
}

impl Default for Flow {
    fn default() -> Self {
        Flow::new()
    }
}

/// What vortex `w` induces at (x, y).
pub fn induced(w: &Vortex, x: f64, y: f64) -> [f64; 2] {
    let dx = x - w.x;
    let dy = y - w.y;
    let r2 = dx * dx + dy * dy;
    let c2 = w.r * w.r;
    let s = if r2 > 9.0 * c2 {
        1.0 / (TAU * r2)
    } else {
        (1.0 - (-r2 / c2).exp()) / (TAU * r2.max(1e-9))
    };
    [-w.g * s * dy, w.g * s * dx]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheets_make_a_jet_with_still_water_beside_it() {
        let mut f = Flow::new();
        let mut done = 0.0;
        while !f.warm(60.0, 200, &mut done) {}
        let mid = f.velocity(0.0, 60.0)[1];
        let side = f.velocity(-125.0, 60.0)[1].abs();
        assert!(mid > 0.6 * U_MAX && mid < 1.5 * U_MAX, "{mid}");
        assert!(side < 0.35 * U_MAX, "{side}");
        // and the whirlpools have grown and merged
        let big = f.vortices.iter().map(|v| v.g.abs()).fold(0.0, f64::max);
        assert!(big > 120.0, "{big}");
    }

    #[test]
    fn a_big_whirlpool_dips_about_as_deep_as_measured() {
        let v = Vortex {
            x: 0.0,
            y: 0.0,
            g: 200.0,
            r: 3.6,
            age: 0.0,
            id: 1,
            turn: 0.0,
            gulped: false,
        };
        // up to 10 m across and 4-5 m deep
        assert!((v.dip() - 4.5).abs() < 1.5, "{}", v.dip());
    }

    #[test]
    fn the_tide_turns_and_the_view_crosses() {
        let mut f = Flow::new();
        f.run(0.05, PI);
        assert_eq!(f.dir, -1.0);
        assert_eq!(f.turns, 1);
    }
}
