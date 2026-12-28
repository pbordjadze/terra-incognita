//! How the ant turns as it walks: out, in loops that come and go, with no way marked (`Wander`); and where
//! its home vector ran out, in a spiral that reverses now and then and grows ever wider round the place it
//! thinks the nest is (`Spiral`), as Wehner and Srinivasan (1981) and Müller and Wehner (1994) recorded it.
//! Near the hole it heads straight in (the nest's own smell and look: SOURCES.md).

use crate::round::{len, wrap};

/// A small fast generator (splitmix64), seeded.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    /// A normal deviate (Box–Muller).
    pub fn gauss(&mut self) -> f64 {
        let u = self.unit().max(1e-12);
        let v = self.unit();
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }
}

/// The outward walk: a way it tends, drifting, and now and then a loop.
#[derive(Default)]
pub struct Wander {
    /// The way it tends (an angle), and how fast that drifts.
    pref: f64,
    drift: f64,
    /// A loop under way: its turn (radians a second) and the time left in it.
    loop_rate: f64,
    loop_left: f64,
}

impl Wander {
    pub fn new(dir: f64, rng: &mut Rng) -> Wander {
        Wander {
            pref: dir,
            drift: rng.gauss() * 0.2,
            loop_rate: 0.0,
            loop_left: 0.0,
        }
    }

    /// The new heading after `dt`, from `dir` at `p`, leaning toward `steer` (the reader's tilt or finger).
    pub fn turn(&mut self, dir: f64, p: [f64; 2], steer: [f64; 2], dt: f64, rng: &mut Rng) -> f64 {
        // the way it tends drifts, as a slow random walk
        self.drift += (-self.drift * 0.5) * dt + rng.gauss() * 0.35 * dt.sqrt();
        self.pref = wrap(self.pref + self.drift * dt);
        // it doesn't go back over the nest's own ground
        let far = len(p);
        if far < 8.0 && far > 0.01 {
            let away = p[1].atan2(p[0]);
            let k = if far < 5.0 { 0.6 } else { 0.25 };
            self.pref = wrap(self.pref + wrap(away - self.pref) * (dt * k));
        }
        if self.loop_left > 0.0 {
            self.loop_left -= dt;
            return wrap(dir + self.loop_rate * dt);
        }
        if far > 4.0 && rng.unit() < 0.16 * dt {
            // a loop: one turn round, either way
            self.loop_rate = if rng.unit() < 0.5 { 2.3 } else { -2.3 };
            self.loop_left = std::f64::consts::TAU / 2.3 * rng.range(0.7, 1.05);
        }
        let mut want = self.pref;
        let s = len(steer);
        if s > 0.03 {
            let sd = steer[1].atan2(steer[0]);
            want = wrap(want + wrap(sd - want) * (s * 2.5).min(1.0));
        }
        // the walk's own small wiggle
        let wiggle = rng.gauss() * 1.6 * dt.sqrt();
        wrap(dir + wrap(want - dir) * (dt * 1.8).min(1.0) + wiggle)
    }
}

/// The systematic search: a spiral round where the ant thinks the nest is.
#[derive(Default, Clone, Copy)]
pub struct Spiral {
    pub centre: [f64; 2],
    phi: f64,
    r: f64,
    sense: f64,
    next_flip: f64,
}

/// How near the hole the ant goes straight to it, metres.
pub const NEAR: f64 = 0.8;

impl Spiral {
    pub fn new(centre: [f64; 2], dir: f64, rng: &mut Rng) -> Spiral {
        Spiral {
            centre,
            phi: dir,
            r: 0.25,
            sense: if rng.unit() < 0.5 { 1.0 } else { -1.0 },
            next_flip: rng.range(2.5, 4.5),
        }
    }

    /// The new heading from `p`: along the spiral when `looping`, at random otherwise; straight in near the
    /// hole either way.
    pub fn turn(
        &mut self,
        p: [f64; 2],
        dir: f64,
        looping: bool,
        age: f64,
        dt: f64,
        rng: &mut Rng,
    ) -> f64 {
        let far = len(p);
        if far < NEAR && (looping || far < 0.4) {
            return (-p[1]).atan2(-p[0]);
        }
        if !looping {
            return wrap(dir + rng.gauss() * 2.2 * dt.sqrt());
        }
        if age > self.next_flip {
            self.sense = -self.sense;
            self.next_flip = age + rng.range(2.5, 4.5);
        }
        self.phi += self.sense * crate::round::SEARCH_SPEED * dt / self.r.max(0.3);
        self.r += 0.13 * dt;
        let (s, c) = self.phi.sin_cos();
        let target = [self.centre[0] + c * self.r, self.centre[1] + s * self.r];
        let want = (target[1] - p[1]).atan2(target[0] - p[0]);
        wrap(dir + wrap(want - dir) * (dt * 8.0).min(1.0) + rng.gauss() * 0.4 * dt.sqrt())
    }
}
