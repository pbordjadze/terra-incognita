//! The river's life: mayfly duns hatching upstream and riding down on the current to dry their wings, and
//! three brown trout, each holding below a weed bed in the slow water at the edge of the main current,
//! rising to the duns the current brings over its nose (SOURCES.md, "The rules it follows"). A trout takes
//! a fly that drifts to it as the duns do; one dragged faster than the water it sits on it refuses; a line
//! falling over it, or a cast collapsing on it, sends it darting into the weed.

use crate::river;

/// The three trout: where each lies (m) and how long it is (m). The biggest has the hardest lie, farthest
/// out, across the main current.
pub const LIES: [([f64; 2], f64); 3] = [
    ([0.85, 6.0], 0.30),
    ([4.15, 9.1], 0.41),
    ([5.25, 13.3], 0.53),
];
/// Duns on the water at once, at most, and rings.
pub const DUNS: usize = 40;
pub const RINGS: usize = 24;
/// How close across a dun or a fly must pass a trout's nose for it to rise (m).
pub const REACH: f64 = 0.75;
/// How long a rise takes, and when in it the mouth closes on the surface (s).
pub const RISE: f64 = 0.9;
pub const SIP: f64 = 0.32;
/// How long a refusing trout comes up under the fly before it turns away (s).
pub const REFUSE_UP: f64 = 0.55;

impl Fish {
    /// A refusal `k` s in: how far up under the fly the trout is (0..1), and how hard it is turning away.
    pub fn refusal(&self, t: f64) -> Option<(f64, f64)> {
        let Fish::Refused { at, .. } = *self else {
            return None;
        };
        let k = t - at;
        let up = if k < REFUSE_UP {
            (k / REFUSE_UP).min(1.0)
        } else {
            (1.0 - (k - REFUSE_UP) / 0.7).max(0.0)
        };
        let turn = ((k - REFUSE_UP * 0.7) / 0.5).clamp(0.0, 1.0)
            * (1.0 - ((k - 1.4) / 0.8).clamp(0.0, 1.0));
        Some((up, turn))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fish {
    Holding,
    /// Rising to a dun or the fly at `to`, from `at`.
    Rising {
        at: f64,
        to: [f64; 2],
        fly: bool,
    },
    /// Came up under the fly at `to`, looked, and turned away from it down into the stream.
    Refused {
        at: f64,
        to: [f64; 2],
    },
    /// Darted into the weed; back on its lie after `until`.
    Spooked {
        at: f64,
        until: f64,
    },
    /// On the line, and caught: its lie empty until `until`.
    Hooked,
    Caught {
        until: f64,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Trout {
    pub lie: [f64; 2],
    pub size: f64,
    pub pos: [f64; 2],
    pub state: Fish,
    pub last_rise: f64,
    /// Where its tail is in its sway.
    pub sway: f64,
}

impl Trout {
    pub fn new(i: usize) -> Trout {
        let (lie, size) = LIES[i];
        Trout {
            lie,
            size,
            pos: lie,
            state: Fish::Holding,
            last_rise: -9.0 + i as f64 * 2.0,
            sway: i as f64 * 1.7,
        }
    }

    /// Whether it is on its lie and looking up.
    pub fn looking(&self) -> bool {
        matches!(self.state, Fish::Holding)
    }

    /// How long it rests between rises (s): the big ones are slower.
    fn rest(&self) -> f64 {
        1.8 + 6.0 * (self.size - 0.25)
    }

    /// Whether a thing drifting at `p` is over its nose.
    pub fn over_nose(&self, p: [f64; 2]) -> bool {
        (p[0] - self.lie[0]).abs() < REACH
            && p[1] >= self.lie[1] - 0.05
            && p[1] < self.lie[1] + 0.45
    }

    pub fn spook(&mut self, t: f64) {
        if matches!(
            self.state,
            Fish::Hooked | Fish::Caught { .. } | Fish::Spooked { .. }
        ) {
            return;
        }
        self.state = Fish::Spooked {
            at: t,
            until: t + 9.0 + 4.0 * self.size,
        };
    }

    /// Time moves to `t`: it sways, returns to its lie, finishes a rise.
    pub fn step(&mut self, t: f64, dt: f64) {
        self.sway += dt * (5.0 - 4.0 * self.size);
        let home = match self.state {
            Fish::Spooked { at, until } => {
                if t > until {
                    self.state = Fish::Holding;
                    self.last_rise = t;
                }
                // a dart up under the weed, then a slow drift back
                let k = ((t - at) / 0.6).min(1.0);
                let back = ((until - t) / 2.5).clamp(0.0, 1.0);
                [self.lie[0] + 0.15, self.lie[1] + 2.4 * k * back]
            }
            Fish::Rising { at, .. } if t - at > RISE => {
                self.state = Fish::Holding;
                self.lie
            }
            Fish::Refused { at, .. } if t - at > 2.2 => {
                self.state = Fish::Holding;
                self.last_rise = t;
                self.lie
            }
            Fish::Rising { to, .. } => [to[0], to[1] - 0.1],
            // up under the fly, then a turn aside and back down to its lie
            Fish::Refused { at, to } if t - at < REFUSE_UP => [to[0], to[1] - 0.25],
            Fish::Refused { .. } => [self.lie[0] - 0.35, self.lie[1] - 0.2],
            Fish::Hooked => self.pos,
            _ => self.lie,
        };
        let rate = if matches!(self.state, Fish::Spooked { .. }) {
            9.0
        } else {
            4.0
        };
        let k = 1.0 - (-rate * dt).exp();
        self.pos[0] += (home[0] - self.pos[0]) * k;
        self.pos[1] += (home[1] - self.pos[1]) * k;
    }

    /// Rises to what is at `to` if it is ready to (a dun, or the fly).
    pub fn rise(&mut self, t: f64, to: [f64; 2], fly: bool) -> bool {
        if !self.looking() || (!fly && t - self.last_rise < self.rest()) {
            return false;
        }
        self.state = Fish::Rising { at: t, to, fly };
        self.last_rise = t;
        true
    }
}

/// A dun riding the current; it may lift off once its wings are dry.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dun {
    pub pos: [f64; 2],
    pub z: f64,
    pub alive: bool,
    pub born: f64,
    pub lifts: Option<f64>,
}

/// A rise's rings, spreading and drifting down.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ring {
    pub pos: [f64; 2],
    pub born: f64,
    pub size: f64,
    pub live: bool,
}

/// The duns and the rings, and the hatch's own random numbers.
pub struct Water {
    pub duns: [Dun; DUNS],
    pub rings: [Ring; RINGS],
    next_ring: usize,
    seed: u64,
    owed: f64,
}

impl Water {
    pub fn new(seed: u64) -> Water {
        Water {
            duns: [Dun::default(); DUNS],
            rings: [Ring::default(); RINGS],
            next_ring: 0,
            seed: seed | 1,
            owed: 0.0,
        }
    }

    pub fn rand(&mut self) -> f64 {
        // xorshift64*
        self.seed ^= self.seed >> 12;
        self.seed ^= self.seed << 25;
        self.seed ^= self.seed >> 27;
        (self.seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn ring(&mut self, pos: [f64; 2], t: f64, size: f64) {
        self.rings[self.next_ring] = Ring {
            pos,
            born: t,
            size,
            live: true,
        };
        self.next_ring = (self.next_ring + 1) % RINGS;
    }

    /// Time moves: duns hatch at `hatch` (0..1 of the hatch's height) a second, ride the current, lift
    /// off; rings spread and drift.
    pub fn step(&mut self, t: f64, dt: f64, hatch: f64, thread: bool) {
        self.owed += dt * hatch * 1.5;
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            self.hatch(t);
        }
        for d in self.duns.iter_mut().filter(|d| d.alive) {
            if let Some(at) = d.lifts {
                if t > at {
                    d.z += dt * 1.1;
                    d.pos[0] += dt * 0.4;
                }
            }
            if d.z <= 0.0 {
                d.pos[1] -= river::flow(d.pos[0], d.pos[1], thread) * dt;
            }
            if d.pos[1] < -4.0 || d.z > 4.0 || !river::wet(d.pos[0], d.pos[1]) && d.z <= 0.0 {
                d.alive = false;
            }
        }
        for r in self.rings.iter_mut().filter(|r| r.live) {
            r.pos[1] -= river::flow(r.pos[0], r.pos[1], thread) * dt;
            if t - r.born > 3.5 {
                r.live = false;
            }
        }
    }

    /// A dun comes up through the surface somewhere upstream: most often in the trout's lanes, where the
    /// current gathers what it carries.
    fn hatch(&mut self, t: f64) {
        let Some(i) = self.duns.iter().position(|d| !d.alive) else {
            return;
        };
        let lane = self.rand();
        let x = if lane < 0.66 {
            let f = LIES[((lane / 0.22) as usize).min(2)].0;
            f[0] + (self.rand() - 0.5) * 0.7
        } else {
            0.4 + self.rand() * (river::WIDTH - 0.8)
        };
        let y = 17.5 + self.rand() * 5.0;
        let lifts = (self.rand() < 0.2).then(|| t + 4.0 + self.rand() * 8.0);
        self.duns[i] = Dun {
            pos: [x, y],
            z: 0.0,
            alive: true,
            born: t,
            lifts,
        };
    }

    /// Clears the water (a new round's hatch begins on a bare stream).
    pub fn clear(&mut self) {
        for d in self.duns.iter_mut() {
            d.alive = false;
        }
        for r in self.rings.iter_mut() {
            r.live = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duns_hatch_and_a_trout_rises_to_one_over_its_nose() {
        let mut w = Water::new(7);
        let mut f = [Trout::new(0), Trout::new(1), Trout::new(2)];
        let mut rose = [false; 3];
        let dt = 1.0 / 30.0;
        for k in 0..(60.0 / dt) as usize {
            let t = k as f64 * dt;
            w.step(t, dt, 1.0, true);
            for (j, fish) in f.iter_mut().enumerate() {
                fish.step(t, dt);
                for d in w.duns.iter_mut().filter(|d| d.alive && d.z <= 0.0) {
                    if fish.over_nose(d.pos) && fish.rise(t, d.pos, false) {
                        d.alive = false;
                        rose[j] = true;
                    }
                }
            }
        }
        assert_eq!(rose, [true; 3]);
        f[1].spook(1.0);
        assert!(!f[1].looking());
        f[1].step(30.0, dt);
        assert!(f[1].looking());
    }
}
