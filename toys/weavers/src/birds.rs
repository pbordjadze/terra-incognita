//! The weavers: the colony's own, you, and everyone else here, each a small grey-brown bird with a black
//! chin that flies a straw up from the grass, pokes it into the thatch and goes back for another. A bird
//! does what its legs say, one after another (fly somewhere, poke a straw in, pick one up, wait, go into
//! its chamber); the colony's choose their own, yours come from a finger, and everyone else's from what
//! their phones sent.

use crate::ink::Rng;
use crate::nest;
use crate::scene;

/// Whose bird.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Colony,
    Me,
    Seat(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leg {
    /// fly to a point (m); `ret` marks the way home, which a new tap may cut short
    Fly {
        to: [f64; 2],
        ret: bool,
    },
    /// poke a straw into a cell
    Poke {
        cell: usize,
    },
    /// pick a straw from the grass
    Pick,
    Wait {
        s: f64,
    },
    /// into the chamber, out of sight; and out again
    Enter,
    Leave,
    /// away out of the picture (someone left), then gone
    Away {
        to: [f64; 2],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feel {
    Snug,
    Cold,
    Hot,
}

#[derive(Clone, Debug)]
pub struct Bird {
    pub who: Who,
    pub pos: [f64; 2],
    /// its chamber's mouth, where it perches
    pub home: [f64; 2],
    pub chamber: Option<usize>,
    pub legs: Vec<Leg>,
    /// the leg under way: where it began, how far it has got (0..1), how long it takes
    from: [f64; 2],
    u: f64,
    dur: f64,
    /// the straws in its bill: a colony bird brings one, a person's a bunch
    pub straws: u8,
    /// +1 facing right
    pub face: f64,
    pub flying: bool,
    pub inside: bool,
    pub poking: f64,
    pub feel: Feel,
    pub gone: bool,
    /// a seed for its own small differences
    pub seed: u64,
    /// cells it's been asked to weave next (yours)
    pub next: Vec<usize>,
    /// how long it still shows it heard a tap (s)
    pub heard: f64,
}

/// What a bird did this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Did {
    Wove { who: Who, cell: usize, at: [f64; 2] },
    TookOff { who: Who, at: [f64; 2] },
    Picked { who: Who },
}

/// The most legs a bird holds.
const MAX_LEGS: usize = 16;

impl Bird {
    pub fn new(who: Who, home: [f64; 2], seed: u64) -> Bird {
        Bird {
            who,
            pos: home,
            home,
            chamber: None,
            legs: Vec::new(),
            from: home,
            u: 0.0,
            dur: 0.0,
            straws: 1,
            face: if home[0] < 0.0 { 1.0 } else { -1.0 },
            flying: false,
            inside: false,
            poking: 0.0,
            feel: Feel::Snug,
            gone: false,
            seed,
            next: Vec::new(),
            heard: 0.0,
        }
    }

    pub fn push(&mut self, leg: Leg) {
        if self.legs.len() < MAX_LEGS {
            self.legs.push(leg);
        }
    }

    /// Where a bird stands to poke a straw into a cell: on the thatch's outside, beside it.
    pub fn poke_spot(cell: usize) -> [f64; 2] {
        let c = nest::centre(cell);
        let mid = [0.0, 4.2];
        let d = [c[0] - mid[0], (c[1] - mid[1]) * 1.6];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        [c[0] + d[0] / l * 0.1, c[1] + d[1] / l * 0.1 - 0.04]
    }

    /// The tuft nearest a point.
    pub fn tuft_near(p: [f64; 2]) -> [f64; 2] {
        let t = scene::tufts();
        let mut best = t[0];
        let mut bd = f64::INFINITY;
        for q in t {
            let d = (q[0] - p[0]).abs() + 0.3 * (q[1] - p[1]).abs();
            if d < bd {
                bd = d;
                best = q;
            }
        }
        [best[0] + 0.08, best[1] + 0.12]
    }

    /// A straw into `cell`, going for one first if it has none, and home after.
    pub fn errand(&mut self, cell: usize) {
        let has = self.straws > 0;
        self.errand_with(cell, has);
    }

    /// The same, `has` saying whether it will have a straw when it sets off.
    fn errand_with(&mut self, cell: usize, has: bool) {
        let spot = Bird::poke_spot(cell);
        if self.inside {
            self.push(Leg::Leave);
        }
        if !has {
            self.push(Leg::Fly {
                to: Bird::tuft_near(spot),
                ret: false,
            });
            self.push(Leg::Pick);
        }
        self.push(Leg::Fly {
            to: spot,
            ret: false,
        });
        self.push(Leg::Poke { cell });
        // with straws still in its bill it waits at home; with none, it goes for more on the way
        let _ = has;
        let left = if self.straws > 0 {
            self.straws - 1
        } else {
            self.bunch() - 1
        };
        if left > 0 {
            self.push(Leg::Fly {
                to: self.home,
                ret: true,
            });
        } else {
            self.home_again(spot);
        }
    }

    /// How many straws it picks at a time.
    pub fn bunch(&self) -> u8 {
        if self.who == Who::Colony {
            1
        } else {
            4
        }
    }

    fn home_again(&mut self, from: [f64; 2]) {
        self.push(Leg::Fly {
            to: Bird::tuft_near(from),
            ret: true,
        });
        self.push(Leg::Pick);
        self.push(Leg::Fly {
            to: self.home,
            ret: true,
        });
    }

    /// Down to the grass at `tuft` for a bunch, then a straw into `cell` (more after, from `next`).
    pub fn fetch(&mut self, tuft: [f64; 2], cell: usize) {
        self.legs.clear();
        self.next.clear();
        self.u = 1.0;
        if self.inside {
            self.push(Leg::Leave);
        }
        self.push(Leg::Fly {
            to: tuft,
            ret: false,
        });
        self.push(Leg::Pick);
        self.errand_with(cell, true);
    }

    /// A finger asked for a straw in `cell`: at once if it's on its way home, else next.
    pub fn ask(&mut self, cell: usize) {
        let returning = self.legs.is_empty()
            || self
                .legs
                .iter()
                .all(|l| matches!(l, Leg::Fly { ret: true, .. } | Leg::Pick));
        if returning {
            // cut the way home short: off to the new spot from where it is
            let picking = matches!(self.legs.first(), Some(Leg::Pick));
            if !picking {
                self.legs.clear();
                self.u = 1.0;
                self.errand(cell);
            } else {
                self.legs.truncate(1);
                self.errand_with(cell, true);
            }
        } else if self.next.len() < 3 {
            self.next.push(cell);
        }
    }

    /// Up off the sand and into its chamber at once, the straw dropped: a falcon is stooping. In again
    /// after `wait` seconds, when the colony gives it something to do.
    pub fn flush(&mut self, wait: f64) {
        if self.inside {
            return;
        }
        self.legs.clear();
        self.next.clear();
        self.u = 1.0;
        self.straws = 0;
        self.push(Leg::Fly {
            to: self.home,
            ret: false,
        });
        self.push(Leg::Enter);
        self.push(Leg::Wait { s: wait });
    }

    /// Lines its chamber from inside (at night): a straw tugged in at its mouth.
    pub fn line(&mut self, cell: usize) {
        if self.legs.len() < 4 {
            self.push(Leg::Poke { cell });
        }
    }

    pub fn idle(&self) -> bool {
        self.legs.is_empty()
    }

    /// One step of `dt`; what it did goes in `out`.
    pub fn run(&mut self, dt: f64, out: &mut Vec<Did>) {
        self.poking = (self.poking - dt * 3.0).max(0.0);
        self.heard = (self.heard - dt).max(0.0);
        if self.legs.is_empty() {
            self.flying = false;
            if let Some(c) = (!self.next.is_empty()).then(|| self.next.remove(0)) {
                self.errand(c);
            }
            return;
        }
        if self.u >= 1.0 || self.dur <= 0.0 {
            self.begin(out);
        }
        let leg = self.legs[0];
        self.u = (self.u + dt / self.dur.max(1e-3)).min(1.0);
        match leg {
            Leg::Fly { to, .. } | Leg::Away { to } => {
                self.flying = true;
                self.pos = arc(self.from, to, self.u);
                if (to[0] - self.from[0]).abs() > 0.05 {
                    self.face = (to[0] - self.from[0]).signum();
                }
            }
            Leg::Poke { .. } => {
                self.flying = false;
                self.poking = (std::f64::consts::PI * self.u * 2.0).sin().abs();
            }
            _ => self.flying = false,
        }
        if self.u >= 1.0 {
            self.finish(leg, out);
            self.legs.remove(0);
            self.u = 1.0;
            self.dur = 0.0;
            if self
                .legs
                .iter()
                .all(|l| matches!(l, Leg::Fly { ret: true, .. } | Leg::Pick))
                && !self.next.is_empty()
            {
                let c = self.next.remove(0);
                let picking = matches!(self.legs.first(), Some(Leg::Pick));
                self.legs.truncate(usize::from(picking));
                let has = self.straws > 0 || picking;
                self.errand_with(c, has);
            }
        }
    }

    fn begin(&mut self, out: &mut Vec<Did>) {
        self.from = self.pos;
        self.u = 0.0;
        self.dur = match self.legs[0] {
            Leg::Fly { to, .. } | Leg::Away { to } => {
                let d = ((to[0] - self.pos[0]).powi(2) + (to[1] - self.pos[1]).powi(2)).sqrt();
                if !self.flying && d > 0.2 {
                    out.push(Did::TookOff {
                        who: self.who,
                        at: self.pos,
                    });
                }
                (d / 3.6).clamp(0.25, 2.2)
            }
            Leg::Poke { .. } => 0.42,
            Leg::Pick => 0.3,
            Leg::Wait { s } => s.clamp(0.05, 30.0),
            Leg::Enter | Leg::Leave => 0.25,
        };
        if let Leg::Enter = self.legs[0] {
            self.pos = self.home;
        }
    }

    fn finish(&mut self, leg: Leg, out: &mut Vec<Did>) {
        match leg {
            Leg::Poke { cell } => {
                if self.straws > 0 || self.inside {
                    out.push(Did::Wove {
                        who: self.who,
                        cell,
                        at: self.pos,
                    });
                }
                self.straws = self.straws.saturating_sub(1);
            }
            Leg::Pick => {
                self.straws = self.bunch();
                out.push(Did::Picked { who: self.who });
            }
            Leg::Enter => self.inside = true,
            Leg::Leave => self.inside = false,
            Leg::Away { .. } => self.gone = true,
            Leg::Fly { .. } | Leg::Wait { .. } => {}
        }
    }
}

/// A flight from `a` to `b`, `u` of the way: an arc that rises over the middle, as small birds bound.
pub fn arc(a: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let lift = (d * 0.28).min(1.1);
    let e = u * u * (3.0 - 2.0 * u);
    let bound =
        0.04 * (u * std::f64::consts::TAU * (d * 1.2).max(1.0)).sin() * (d > 0.6) as u8 as f64;
    [
        a[0] + (b[0] - a[0]) * e,
        a[1] + (b[1] - a[1]) * e + lift * 4.0 * u * (1.0 - u) + bound,
    ]
}

/// The colony: its birds and what they choose to do.
pub struct Colony {
    pub birds: Vec<Bird>,
    rng: Rng,
}

/// How many of the colony's weavers are about.
pub const COLONY: usize = 22;

/// Where the colony's birds sit when they aren't building: on the nest's top and the limbs.
fn roosts() -> Vec<[f64; 2]> {
    let mut v = Vec::new();
    for k in 0..9 {
        let x = -2.0 + 4.0 * k as f64 / 8.0;
        if let Some((_, top)) = nest::outline(x) {
            v.push([x, top + 0.03]);
        }
    }
    v.extend([[-3.0, 4.15], [3.0, 4.3], [-2.65, 4.8], [2.75, 5.0]]);
    v
}

impl Colony {
    pub fn new() -> Colony {
        let ent = nest::entrances();
        let mut rng = Rng::new(17);
        let mut birds = Vec::new();
        let roost = roosts();
        for i in 0..COLONY {
            let home = ent[(i * 5) % ent.len()];
            let mut b = Bird::new(Who::Colony, home, 1000 + i as u64);
            b.chamber = Some((i * 5) % ent.len());
            b.pos = roost[i % roost.len()];
            b.straws = u8::from(rng.unit() < 0.5);
            b.push(Leg::Wait {
                s: rng.unit() * 2.5,
            });
            birds.push(b);
        }
        Colony { birds, rng }
    }

    /// A falcon stooping from `perch`: every bird of the colony out under the nest (on the sand, or flying
    /// low) and every one sitting near the perch dives for its chamber, the colony's alarm. Others' birds
    /// and yours are their phones' and your finger's, and keep on.
    pub fn scatter(&mut self, perch: [f64; 2]) {
        for b in self.birds.iter_mut() {
            let near = (b.pos[0] - perch[0]).hypot(b.pos[1] - perch[1]) < 1.2;
            if b.pos[1] < 3.2 || near {
                let wait = 3.0 + 3.0 * self.rng.unit();
                b.flush(wait);
            }
        }
    }

    /// Gives each idle bird something to do: thatch a gap (or a cell that only wants tending), rest, or go
    /// in for the heat or the night. `gaps` are the cells still short of straw, `building` whether the
    /// colony builds (a switch).
    pub fn choose(&mut self, busy: f64, building: bool, gaps: &[usize], tend: &[usize]) {
        let roost = roosts();
        let n = self.birds.len();
        for i in 0..n {
            if !self.birds[i].idle() {
                continue;
            }
            let r = self.rng.unit();
            let b = &mut self.birds[i];
            let in_for = busy < 0.25 && r < 0.9 || r < (1.0 - busy) * 0.6;
            if in_for {
                if !b.inside {
                    let home = b.home;
                    b.push(Leg::Fly {
                        to: home,
                        ret: false,
                    });
                    b.push(Leg::Enter);
                }
                b.push(Leg::Wait {
                    s: 2.0 + 4.0 * self.rng.unit(),
                });
                continue;
            }
            if b.inside {
                b.push(Leg::Leave);
            }
            let r2 = self.rng.unit();
            if building && r2 < 0.75 {
                let pick = if !gaps.is_empty() && self.rng.unit() < 0.7 {
                    gaps[(self.rng.unit() * gaps.len() as f64) as usize % gaps.len()]
                } else if !tend.is_empty() {
                    tend[(self.rng.unit() * tend.len() as f64) as usize % tend.len()]
                } else {
                    continue;
                };
                b.errand(pick);
                // home is the roost it rests on, not its chamber, by day
                if let Some(Leg::Fly { to, .. }) = b.legs.last_mut() {
                    *to = roost[(self.rng.unit() * roost.len() as f64) as usize % roost.len()];
                }
            } else {
                let to = roost[(self.rng.unit() * roost.len() as f64) as usize % roost.len()];
                b.push(Leg::Fly { to, ret: false });
                b.push(Leg::Wait {
                    s: 1.0 + 3.0 * self.rng.unit(),
                });
            }
        }
    }
}

impl Default for Colony {
    fn default() -> Self {
        Colony::new()
    }
}
