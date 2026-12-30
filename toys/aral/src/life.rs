//! What lives on the sea and what it leaves: Moynaq's fishing ships, afloat while the water is under them and
//! left on the sand when it goes; Aralsk's boats, out while the Small Aral is back at the harbour; the
//! fish themselves, which die as a basin's salt passes what they bear and come back when it freshens; and the
//! dust storms the wind lifts off the dry seabed, salt and all.

use crate::map::Map;
use crate::sea::{Sea, EAST, NORTH, WEST};

/// A ship's draught (m): shallower than this, it sits on the bottom.
const DRAUGHT: f32 = 2.5;
/// Fish a basin holds at most, and the area (km2) a fish stands for.
const FISH: [usize; 3] = [5, 4, 6];
const FISH_AREA: f64 = 1800.0;
const STORMS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happening {
    /// A ship came to rest on the sand, or floated off it.
    Aground(usize),
    Afloat(usize),
    /// A fish died, or one came back, in a basin.
    FishDied(usize),
    FishBack(usize),
    /// A storm rose off the seabed (its size, 0..1).
    Storm(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Ship {
    pub at: [f32; 2],
    pub heading: f32,
    /// 1 afloat, 0 aground, eased between.
    pub afloat: f32,
    pub aground: bool,
    /// How hard a finger set it rocking (0..1).
    pub rock: f32,
    pub seed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Boat {
    pub at: [f32; 2],
    pub to: [f32; 2],
    pub heading: f32,
    pub out: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub at: [f32; 2],
    pub dir: f32,
    pub basin: usize,
    /// 1 alive; falling to 0 as it dies, belly up.
    pub life: f32,
    pub dying: bool,
    pub phase: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Storm {
    pub at: [f32; 2],
    pub age: f32,
    pub life: f32,
    pub size: f32,
    pub seed: f32,
}

pub struct Life {
    pub ships: Vec<Ship>,
    pub boats: Vec<Boat>,
    pub fish: Vec<Fish>,
    pub storms: Vec<Storm>,
    pub happened: Vec<Happening>,
    /// Each basin's cells (indices), to place fish and storms in.
    cells: [Vec<u32>; 3],
    harbour: [f32; 2],
    rng: u32,
    storm_wait: f32,
    t: f32,
    /// Seconds since each gate was last worked (Amu's, then Syr's), for its swing.
    pub swung: [[f32; 4]; 2],
    /// Water let down a river by a gate shut: the river, the course point it left from, its age (s).
    pub pulses: Vec<(usize, usize, f32)>,
}

/// How long a pulse of water let down a river lasts (s).
pub const PULSE_LIFE: f32 = 2.4;

/// Where Moynaq's ships lay at anchor in 1960 (cells north of the town, in the old bay).
const SHIPS: [[f32; 2]; 4] = [[98.0, 552.0], [124.0, 538.0], [92.0, 524.0], [117.0, 508.0]];

impl Life {
    pub fn new(map: &Map, seed: u32) -> Life {
        let mut cells: [Vec<u32>; 3] = Default::default();
        for (i, &b) in map.basin.iter().enumerate() {
            if (1..=3).contains(&b) {
                cells[b as usize - 1].push(i as u32);
            }
        }
        let ships = SHIPS
            .iter()
            .enumerate()
            .map(|(i, &at)| Ship {
                at,
                heading: [-0.5, 0.3, -0.2, 0.6][i],
                afloat: 1.0,
                aground: false,
                rock: 0.0,
                seed: 3.0 + i as f32 * 7.0,
            })
            .collect();
        let harbour = [map.aralsk[0] - 7.0, map.aralsk[1] + 12.0];
        let boats = (0..2)
            .map(|i| Boat {
                at: [harbour[0] - 6.0 * i as f32, harbour[1] + 4.0 * i as f32],
                to: harbour,
                heading: 2.0,
                out: false,
            })
            .collect();
        Life {
            swung: [[9.0; 4]; 2],
            pulses: Vec::with_capacity(8),
            ships,
            boats,
            fish: Vec::with_capacity(16),
            storms: Vec::with_capacity(STORMS),
            happened: Vec::with_capacity(16),
            cells,
            harbour,
            rng: seed | 1,
            storm_wait: 3.0,
            t: 0.0,
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// A random cell of basin `b` that `ok` accepts (a few tries), at its centre.
    fn pick(&mut self, map: &Map, b: usize, ok: impl Fn([f32; 2]) -> bool) -> Option<[f32; 2]> {
        let n = self.cells[b].len();
        if n == 0 {
            return None;
        }
        for _ in 0..12 {
            let r = self.rand();
            let i = self.cells[b][((r * n as f32) as usize).min(n - 1)] as usize;
            let c = [(i % map.w) as f32 + 0.5, (i / map.w) as f32 + 0.5];
            if ok(c) {
                return Some(c);
            }
        }
        None
    }

    /// Gate `c` on river `r` was worked at course point `at`; shut, it lets a pulse of water down the river.
    pub fn gate(&mut self, r: usize, c: usize, at: usize, shut: bool) {
        if let Some(g) = self.swung.get_mut(r).and_then(|v| v.get_mut(c)) {
            *g = 0.0;
        }
        if shut && self.pulses.len() < 8 {
            self.pulses.push((r, at, 0.0));
        }
    }

    pub fn step(&mut self, map: &Map, sea: &Sea, dt: f32, calm: bool) {
        self.t += dt;
        for g in self.swung.iter_mut().flatten() {
            *g = (*g + dt).min(9.0);
        }
        for q in self.pulses.iter_mut() {
            q.2 += dt;
        }
        self.pulses.retain(|q| q.2 < PULSE_LIFE);
        self.ships(map, sea, dt);
        self.boats(map, sea, dt);
        self.fish(map, sea, dt);
        self.storms(map, sea, dt, calm);
    }

    fn ships(&mut self, map: &Map, sea: &Sea, dt: f32) {
        for (i, s) in self.ships.iter_mut().enumerate() {
            let deep = map.depth(s.at, &sea.level) > DRAUGHT;
            if deep == s.aground {
                s.aground = !deep;
                self.happened.push(if deep {
                    Happening::Afloat(i)
                } else {
                    Happening::Aground(i)
                });
            }
            let target = if deep { 1.0 } else { 0.0 };
            s.afloat += (target - s.afloat) * (1.0 - (-dt * 1.5).exp());
            s.rock *= (-dt * 1.2).exp();
        }
    }

    /// Aralsk's boats go out while the Small Aral's water is within reach of the town; they
    /// fish near the shore nearest the harbour, and lie on the sand there when there is nothing to go for.
    fn boats(&mut self, map: &Map, sea: &Sea, dt: f32) {
        // (before the dike the Small Aral stood at 40 m, too low and far for Aralsk's boats)
        // (the boats float off as soon as the water is back at the harbour; the fish follow as it freshens)
        let fishing = sea.level[NORTH] > 41.0;
        // the water nearest the harbour, looking down the bay
        let mut shore = None;
        for k in 0..40 {
            let c = [
                self.harbour[0] - 1.4 * k as f32,
                self.harbour[1] + 2.0 * k as f32,
            ];
            if map.depth(c, &sea.level) > 1.5 {
                shore = Some(c);
                break;
            }
        }
        let n = self.boats.len();
        for i in 0..n {
            let r = (self.rand(), self.rand());
            let b = &mut self.boats[i];
            let out = fishing && shore.is_some();
            b.out = out;
            let home = [
                self.harbour[0] - 6.0 * i as f32,
                self.harbour[1] + 4.0 * i as f32,
            ];
            if let (true, Some(s)) = (out, shore) {
                let d = (b.to[0] - b.at[0]).hypot(b.to[1] - b.at[1]);
                let wet = map.depth(b.to, &sea.level) > 1.0;
                if d < 2.0 || !wet || (b.to[0] - s[0]).hypot(b.to[1] - s[1]) > 30.0 {
                    let to = [s[0] - 4.0 + (r.0 - 0.5) * 34.0, s[1] + 8.0 + r.1 * 22.0];
                    b.to = if map.depth(to, &sea.level) > 1.0 {
                        to
                    } else {
                        s
                    };
                }
            } else {
                b.to = home;
            }
            let (dx, dy) = (b.to[0] - b.at[0], b.to[1] - b.at[1]);
            let d = dx.hypot(dy);
            if d > 0.3 {
                let v = if out { 16.0 } else { 14.0 } * dt;
                let k = (v / d).min(1.0);
                b.at = [b.at[0] + dx * k, b.at[1] + dy * k];
                b.heading = dy.atan2(dx);
            }
            if !(b.at[0].is_finite() && b.at[1].is_finite()) {
                b.at = home;
            }
        }
    }

    fn fish(&mut self, map: &Map, sea: &Sea, dt: f32) {
        // the living swim; a fish whose water is too salty, or gone, dies belly up
        let t = self.t;
        let mut died = [false; 3];
        for f in self.fish.iter_mut() {
            let depth = map.depth(f.at, &sea.level);
            if !f.dying && (!sea.fish_live(f.basin) || depth < 0.2) {
                f.dying = true;
                died[f.basin] = true;
            }
            if f.dying {
                f.life -= dt / 2.2;
                continue;
            }
            let ahead = [f.at[0] + f.dir.cos() * 3.0, f.at[1] + f.dir.sin() * 3.0];
            if map.depth(ahead, &sea.level) < 1.5 {
                let down = map.downhill(f.at);
                f.dir = if down != [0.0, 0.0] {
                    down[1].atan2(down[0])
                } else {
                    f.dir + 2.5
                };
            } else {
                f.dir += (f.phase * 3.1 + t * 0.7).sin() * dt * 0.6;
            }
            let v = 2.2 * dt;
            f.at = [f.at[0] + f.dir.cos() * v, f.at[1] + f.dir.sin() * v];
        }
        for (b, d) in died.iter().enumerate() {
            if *d {
                self.happened.push(Happening::FishDied(b));
            }
        }
        self.fish
            .retain(|f| f.life > 0.0 && f.at[0].is_finite() && f.at[1].is_finite());
        // a basin fresh enough fills back up with fish, one at a time
        for b in [NORTH, WEST, EAST] {
            if !sea.fish_live(b) {
                continue;
            }
            let area = map.hyps.area(b, sea.level[b]);
            let want = ((area / FISH_AREA).round() as usize).min(FISH[b]);
            let have = self
                .fish
                .iter()
                .filter(|f| f.basin == b && !f.dying)
                .count();
            if have < want && self.rand() < (dt * 1.5).min(1.0) {
                let level = sea.level;
                if let Some(at) = self.pick(map, b, |c| map.depth(c, &level) > 3.0) {
                    let dir = self.rand() * std::f32::consts::TAU;
                    let phase = self.rand() * 10.0;
                    self.fish.push(Fish {
                        at,
                        dir,
                        basin: b,
                        life: 1.0,
                        dying: false,
                        phase,
                    });
                    self.happened.push(Happening::FishBack(b));
                }
            }
        }
    }

    /// The wind lifts the dry seabed's salt in storms, more often the more seabed lies bare.
    fn storms(&mut self, map: &Map, sea: &Sea, dt: f32, calm: bool) {
        for s in self.storms.iter_mut() {
            s.age += dt;
            // the north-easterly carries them south-west
            let v = 9.0 * dt;
            s.at = [s.at[0] - 0.62 * v, s.at[1] + 0.78 * v];
        }
        self.storms.retain(|s| s.age < s.life);
        let full: f64 = (0..3)
            .map(|b| map.hyps.area(b, crate::sea::LEVEL_1960))
            .sum();
        let wet: f64 = (0..3).map(|b| map.hyps.area(b, sea.level[b])).sum();
        let bare = ((full - wet) / full.max(1.0)).clamp(0.0, 1.0) as f32;
        if calm || bare < 0.15 {
            return;
        }
        self.storm_wait -= dt * bare;
        if self.storm_wait > 0.0 || self.storms.len() >= STORMS {
            return;
        }
        self.storm_wait = 1.4 + self.rand() * 2.5;
        let b = if self.rand() < 0.75 { EAST } else { WEST };
        let level = sea.level;
        if let Some(at) = self.pick(map, b, |c| map.depth(c, &level) <= 0.0) {
            let size = 0.6 + 0.4 * self.rand();
            let seed = self.rand() * 100.0;
            let life = 4.0 + 2.0 * self.rand();
            self.storms.push(Storm {
                at,
                age: 0.0,
                life,
                size,
                seed,
            });
            self.happened.push(Happening::Storm(size * bare));
        }
    }

    /// Every fresh basin with its fish at once (the toy opens on a living sea).
    pub fn fill(&mut self, map: &Map, sea: &Sea) {
        for _ in 0..40 {
            self.fish(map, sea, 1.0);
        }
        self.happened.clear();
    }

    /// A finger on a ship sets it rocking (or, aground, ringing).
    pub fn knock(&mut self, i: usize) {
        if let Some(s) = self.ships.get_mut(i) {
            s.rock = 1.0;
        }
    }
}
