//! The orb, hung from the bridge line as Caerostris darwini hangs hers: a T, not a Y. From a point on the
//! bridge she drops a line straight down to something standing out of the water, and the whole capture
//! area hangs below the bridge between them: a frame, few radii (single below the hub, doubled above it),
//! and a very open sticky spiral laid from the outside in. Anything that flies through the capture area
//! sticks, unless the web is slack and the thing is big: a dragonfly through a slack web tears it.

use crate::ink::Rng;

/// Seconds to lay the frame, the radii and the spiral (the real ones take 6–43, 3–9 and 22–64
/// minutes; here the evening runs fast).
pub const FRAME_S: f64 = 2.6;
pub const RADII_S: f64 = 2.6;
pub const SPIRAL_S: f64 = 5.0;
/// The largest capture area measured, 2.76 m², is a disc of about 0.94 m radius.
pub const R_MAX: f64 = 0.94;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    Mayfly,
    Damselfly,
    Dragonfly,
}

/// Something stuck in the web: where (relative to the hub), what, and how wrapped it is (0..1).
#[derive(Clone, Copy, Debug)]
pub struct Caught {
    pub at: [f64; 2],
    pub sort: Sort,
    pub wrapped: f64,
    pub age: f64,
}

#[derive(Clone, Debug)]
pub struct Web {
    /// the point on the bridge line it hangs from, and the anchor below
    pub top: [f64; 2],
    pub anchor: [f64; 2],
    pub hub: [f64; 2],
    pub r: f64,
    /// each radius: its angle and its length to the frame (m)
    pub spokes: Vec<(f64, f64)>,
    /// 0..1 the frame, 1..2 the radii, 2..3 the spiral
    pub built: f64,
    /// 0 taut, 1 slack: how much the web gives (the bridge's sag, what it's tied to)
    pub slack: f64,
    pub caught: Vec<Caught>,
    /// seconds since a dragonfly tore it
    pub torn: Option<f64>,
    /// how the torn threads blow (seeded)
    pub seed: u64,
}

impl Web {
    pub fn new(top: [f64; 2], anchor: [f64; 2], slack: f64, seed: u64) -> Web {
        // the orb hangs low on the vertical line, over the water where the insects fly
        let drop = (top[1] - anchor[1]).max(0.4);
        let r = ((drop - 0.45) * 0.5).clamp(0.22, R_MAX);
        let hub = [
            top[0],
            (anchor[1] + 0.3 + r * 1.05).min(top[1] - 0.12 - r * 1.05),
        ];
        let mut rng = Rng::new(seed);
        let n = 13 + (rng.unit() * 5.0) as usize;
        let spokes = (0..n)
            .map(|k| {
                let a = (k as f64 + 0.3 * rng.signed()) / n as f64 * std::f64::consts::TAU;
                (a, r * (1.0 + 0.12 * rng.signed()))
            })
            .collect();
        Web {
            top,
            anchor,
            hub,
            r,
            spokes,
            built: 0.0,
            slack,
            caught: Vec::with_capacity(48),
            torn: None,
            seed,
        }
    }

    /// Builds on for `dt`; whether it is finished.
    pub fn build(&mut self, dt: f64) -> bool {
        let rate = if self.built < 1.0 {
            1.0 / FRAME_S
        } else if self.built < 2.0 {
            1.0 / RADII_S
        } else {
            1.0 / SPIRAL_S
        };
        self.built = (self.built + dt * rate).min(3.0);
        self.built >= 3.0
    }

    /// The sticky spiral's outer and inner edge laid so far (m from the hub).
    pub fn spiral(&self) -> (f64, f64) {
        let u = (self.built - 2.0).clamp(0.0, 1.0);
        (self.r * 0.95, self.r * (0.95 - 0.7 * u))
    }

    /// Whether `p` (world m) is inside the sticky part of the web.
    pub fn holds(&self, p: [f64; 2]) -> bool {
        if self.torn.is_some() || self.built < 2.15 {
            return false;
        }
        let d = (p[0] - self.hub[0]).hypot(p[1] - self.hub[1]);
        let (outer, inner) = self.spiral();
        d < outer && d > inner * 0.6
    }

    /// Where the spider is while she builds: round the frame, out along the radii, round the spiral.
    pub fn spinning_at(&self) -> [f64; 2] {
        let h = self.hub;
        let n = self.spokes.len().max(1) as f64;
        if self.built < 1.0 {
            let a = -std::f64::consts::FRAC_PI_2 + self.built * std::f64::consts::TAU;
            [
                h[0] + self.r * 1.05 * a.cos(),
                h[1] + self.r * 1.05 * a.sin(),
            ]
        } else if self.built < 2.0 {
            let u = (self.built - 1.0) * n;
            let k = (u.floor() as usize).min(self.spokes.len().saturating_sub(1));
            let (a, l) = self.spokes.get(k).copied().unwrap_or((0.0, self.r));
            let f = 1.0 - (2.0 * u.fract() - 1.0).abs();
            [h[0] + l * f * a.cos(), h[1] + l * f * a.sin()]
        } else {
            let (o, i) = self.spiral();
            let turns = (self.built - 2.0) * 7.0;
            let a = turns * std::f64::consts::TAU;
            let rr = if self.built >= 3.0 { 0.0 } else { i.min(o) };
            [h[0] + rr * a.cos(), h[1] + rr * a.sin()]
        }
    }

    /// The radius-length a caught thing hangs on (for its note).
    pub fn spoke_len(&self, at: [f64; 2]) -> f64 {
        let a = at[1].atan2(at[0]);
        self.spokes
            .iter()
            .min_by(|x, y| {
                let dx = (x.0 - a).sin().abs();
                let dy = (y.0 - a).sin().abs();
                dx.total_cmp(&dy)
            })
            .map(|s| s.1)
            .unwrap_or(self.r)
    }

    pub fn catch(&mut self, p: [f64; 2], sort: Sort) {
        if self.caught.len() < 48 {
            self.caught.push(Caught {
                at: [p[0] - self.hub[0], p[1] - self.hub[1]],
                sort,
                wrapped: 0.0,
                age: 0.0,
            });
        }
    }

    pub fn age(&mut self, dt: f64) {
        for c in &mut self.caught {
            c.age += dt;
            if c.age > 1.6 {
                c.wrapped = (c.wrapped + dt / 1.2).min(1.0);
            }
        }
        if let Some(t) = &mut self.torn {
            *t += dt;
        }
    }
}
