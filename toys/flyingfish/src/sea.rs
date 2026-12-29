//! The sea off Speightstown: the trade-wind sea running west past the island, as two trains of deep-water
//! waves (their speed the one their length gives them, c = √(gλ/2π)), and the chop on them. The first
//! train is the steep wind sea whose white crests the fish times its tail to (one every 15 m, so one is
//! always coming); the long swell under it only heaves them. Heights in
//! metres above the still sea, x along the fish's way (m), t in seconds.

use std::f64::consts::TAU;

const G: f64 = 9.81;

/// One train of waves: its length (m), height above the mean (m) and phase.
#[derive(Clone, Copy, Debug)]
struct Train {
    k: f64,
    w: f64,
    a: f64,
    phase: f64,
}

impl Train {
    fn new(length: f64, a: f64, phase: f64) -> Train {
        let k = TAU / length;
        Train {
            k,
            // deep water: ω² = g k
            w: (G * k).sqrt(),
            a,
            phase,
        }
    }
    fn arg(&self, x: f64, t: f64) -> f64 {
        self.k * x - self.w * t + self.phase
    }
}

#[derive(Clone, Debug)]
pub struct Sea {
    trains: [Train; 3],
    /// how big the swell is (1: an ordinary trade-wind day; it grows as a round goes on)
    pub size: f64,
}

impl Default for Sea {
    fn default() -> Sea {
        Sea {
            trains: [
                Train::new(15.0, 0.6, 0.0),
                Train::new(38.0, 0.35, 1.9),
                Train::new(6.5, 0.08, 4.1),
            ],
            size: 1.0,
        }
    }
}

impl Sea {
    /// The surface's height at x (m).
    pub fn height(&self, x: f64, t: f64) -> f64 {
        let mut h = 0.0;
        for tr in &self.trains {
            // a trochoid's sharp crest and broad trough, to first order: the crest a little higher than the
            // trough is deep
            let s = tr.arg(x, t).sin();
            h += tr.a * (s + 0.18 * (s * s - 0.5));
        }
        h * self.size
    }

    /// The surface's slope dh/dx at x.
    pub fn slope(&self, x: f64, t: f64) -> f64 {
        let mut d = 0.0;
        for tr in &self.trains {
            let a = tr.arg(x, t);
            let s = a.sin();
            d += tr.a * tr.k * a.cos() * (1.0 + 0.36 * s);
        }
        d * self.size
    }

    /// How near the top of the big swell x is: 1 on a crest, 0 in a trough.
    pub fn crest(&self, x: f64, t: f64) -> f64 {
        let tr = &self.trains[0];
        0.5 + 0.5 * tr.arg(x, t).sin()
    }

    /// The highest the surface goes (m), for the drawing's room.
    pub fn top(&self) -> f64 {
        self.trains.iter().map(|t| t.a * 1.1).sum::<f64>() * self.size
    }

    /// The big swell's crests between x0 and x1 now, each at its x.
    pub fn crests(&self, x0: f64, x1: f64, t: f64, out: &mut Vec<f64>) {
        out.clear();
        let tr = &self.trains[0];
        // sin is 1 where the argument is π/2 + 2πn
        let first = ((tr.k * x0 - tr.w * t + tr.phase - TAU / 4.0) / TAU).ceil();
        let mut n = first;
        for _ in 0..64 {
            let x = (n * TAU + TAU / 4.0 + tr.w * t - tr.phase) / tr.k;
            if x > x1 {
                break;
            }
            out.push(x);
            n += 1.0;
        }
    }

    /// The big swell's speed (m/s): it runs the way the fish flies, downwind.
    pub fn speed(&self) -> f64 {
        self.trains[0].w / self.trains[0].k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slope_is_the_heights_derivative() {
        let s = Sea::default();
        for i in 0..50 {
            let x = i as f64 * 1.37;
            let d = (s.height(x + 1e-4, 2.0) - s.height(x - 1e-4, 2.0)) / 2e-4;
            assert!(
                (d - s.slope(x, 2.0)).abs() < 1e-4,
                "{d} {}",
                s.slope(x, 2.0)
            );
        }
    }

    #[test]
    fn crests_are_on_tops() {
        let s = Sea::default();
        let mut c = Vec::new();
        s.crests(0.0, 200.0, 3.0, &mut c);
        assert!(c.len() >= 5);
        for x in c {
            assert!(s.crest(x, 3.0) > 0.999);
        }
    }
}
