//! Fusiliers: small, slender schooling fish high in the pass that "rush in to swallow clouds of grouper eggs
//! and semen as soon as they appear" (Ballesta, National Geographic 2018). Here a loose school wanders the
//! upper water and pours into each fresh cloud of spawn, then drifts off again.

use crate::pass::{dx, Cloud, Rng, HALF};

pub const FUSILIERS: usize = 32;

#[derive(Clone, Copy, Debug)]
pub struct Fusilier {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub z: f64,
    pub seed: u32,
}

pub struct School {
    pub f: Vec<Fusilier>,
    /// where the school wanders when there is nothing to eat
    home: [f64; 2],
}

impl School {
    pub fn new(rng: &mut Rng) -> School {
        let home = [0.0, 16.0];
        let f = (0..FUSILIERS)
            .map(|i| Fusilier {
                p: [rng.signed() * 3.0, home[1] + rng.signed() * 1.5],
                v: [0.5, 0.0],
                z: 0.3 * rng.uniform(),
                seed: i as u32 * 31 + 5,
            })
            .collect();
        School { f, home }
    }

    /// A burst at `at`: the school nearby is thrown out from it.
    pub fn scatter(&mut self, at: [f64; 2]) {
        for f in &mut self.f {
            let d = [dx(at[0], f.p[0]), f.p[1] - at[1]];
            let dist = d[0].hypot(d[1]);
            if dist < 4.0 && dist > 1e-3 {
                let push = 4.0 * (1.0 - dist / 4.0);
                f.v = [f.v[0] + d[0] / dist * push, f.v[1] + d[1] / dist * push];
            }
        }
    }

    pub fn run(&mut self, dt: f64, t: f64, clouds: &[Cloud]) {
        // the freshest cloud draws them while it is new and near (they keep to the middle of the pass)
        let food = clouds
            .iter()
            .filter(|c| c.age < 5.0 && c.p[0].abs() < 4.5)
            .min_by(|a, b| a.age.total_cmp(&b.age))
            .map(|c| c.p);
        self.home = [2.5 * (t * 0.05).sin(), 15.5 + 2.0 * (t * 0.13).sin()];
        let goal = food.unwrap_or(self.home);
        let (pull, spread) = if food.is_some() {
            (2.2, 1.0)
        } else {
            (0.5, 1.6)
        };
        for f in &mut self.f {
            let s = f.seed as f64;
            // each its own place round the goal, wheeling
            // (seeds step by 31: 31 x 0.0774 is the golden angle, so no two share a place)
            let a = t * 0.9 + s * 0.0774;
            let ring = spread * (0.45 + 0.55 * (s * 0.37).fract());
            let want = [
                goal[0] + 2.2 * ring * a.cos(),
                goal[1] + 1.3 * ring * (t * 0.7 + s * 0.0458).sin(),
            ];
            let to = [dx(f.p[0], want[0]), want[1] - f.p[1]];
            f.v[0] += (to[0] * pull - f.v[0] * 0.8) * dt;
            f.v[1] += (to[1] * pull - f.v[1] * 0.8) * dt;
            let sp = f.v[0].hypot(f.v[1]);
            if sp > 3.5 {
                f.v = [f.v[0] * 3.5 / sp, f.v[1] * 3.5 / sp];
            }
            f.p[0] = (f.p[0] + f.v[0] * dt + HALF).rem_euclid(2.0 * HALF) - HALF;
            f.p[1] = (f.p[1] + f.v[1] * dt).clamp(6.0, 20.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pass::Pass;

    #[test]
    fn the_school_stays_in_the_upper_water() {
        let mut p = Pass::new(1);
        for _ in 0..600 {
            p.run(1.0 / 60.0);
        }
        assert!(p
            .school
            .f
            .iter()
            .all(|f| f.p[0].abs() < 8.0 && (6.0..=20.5).contains(&f.p[1])));
    }
}
