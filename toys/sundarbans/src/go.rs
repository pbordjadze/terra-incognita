//! One go: a single tide, low water to low water, over a fresh piece of the forest. The flood fills the
//! creeks and carries the boat up them; the crew rows to the giant honey bees' combs and smokes them off;
//! the ebb drains the creeks and carries the boat back down. Home in the river with honey is a win; a boat
//! still in a creek when the water under it is gone sits on the mud until the next flood lifts it.
//!
//! The tide is semidiurnal and its range is the moon's: the biggest at new and full moon (springs), about
//! half that at the quarters (neaps). Each go is a few days of the moon on from the last.

use crate::creeks::{Map, Rng, BANK, GX, GY, RIVER_ROW};
use crate::tiger::Tiger;

/// The rules, as their switches name them.
pub const RULES: [&str; 3] = [
    "The tide rises and falls",
    "The tide carries the boat",
    "The moon sets how high",
];

/// The boat's draught (m): the water it needs under it.
pub const DRAFT: f32 = 0.45;
/// Rowing (cells a second) and the tide's stream at its strongest.
const ROW: f32 = 7.5;
const STREAM: f32 = 1.5;
/// A tide's length, low water to low water, in a go's seconds (the real one is 12 h 25 min).
pub const PERIOD: f32 = 88.0;
/// The spring and neap tides' amplitude (m, half the range).
const SPRING: f32 = 2.2;
const NEAP: f32 = 1.2;
/// Days of the moon from one go to the next, and its month.
const DAYS_A_GO: f32 = 3.7;
const MONTH: f32 = 29.53;
/// How long the smoke must be held at a comb before it can be cut (s).
const SMOKING: f32 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// out in the creeks
    Rowing,
    /// on the mud, since this go time; `low` when low water came, `afloat` when lifted again
    Stranded {
        at: f32,
        low: Option<f32>,
        afloat: Option<f32>,
    },
    /// back in the river with honey, rowing away downstream
    Home { at: f32 },
    /// low water came and the boat floats, with nothing
    Slack { at: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Hive {
    pub p: [f32; 2],
    /// the creek's point it hangs over
    pub node: usize,
    /// where the boat must come to smoke it, and how near (cells)
    pub stand: [f32; 2],
    pub reach: f32,
    pub smoke: f32,
    pub taken: bool,
    pub size: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Critter {
    pub p: [f32; 2],
    pub bed: f32,
    /// how far out of its burrow (0..1)
    pub out: f32,
    pub skipper: bool,
    pub seed: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Boat {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub heading: f32,
    /// the oars' stroke (cycles) and how hard they pull (0..1)
    pub oar: f32,
    pub pull: f32,
    /// how far it lists on the mud (0..1)
    pub list: f32,
    /// how fast it really moves (cells a second)
    pub speed: f32,
}

/// What happened this step, for the sound.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    pub strokes: u32,
    pub cut: u32,
    pub grounded: bool,
    pub home: bool,
    pub scrape: bool,
    pub plops: u32,
    pub tiger: bool,
    pub lifted: bool,
    /// high water: the tide has turned
    pub turn: bool,
}

pub struct Go {
    pub n: u32,
    pub map: Map,
    pub hives: Vec<Hive>,
    pub critters: Vec<Critter>,
    /// the moon's age (days) and the tide's amplitude now and for this moon
    pub moon: f32,
    pub amp: f32,
    amp_aim: f32,
    /// the go's clock (s) and the tide's phase (0 low water, 0.5 high, 1 low again)
    pub t: f32,
    pub phi: f32,
    pub level: f32,
    /// how fast the water moves (m a go second), and from 0 (low) to 1 (high)
    pub rate: f32,
    pub boat: Boat,
    pub phase: Phase,
    pub combs: u32,
    /// the combs brought home before this go
    pub tally: u32,
    pub left_river: bool,
    turned: bool,
    /// the evening's gold over the panel (0..1)
    pub gold: f32,
    pub on: [bool; 3],
    /// Dakshin Rai's tiger, in the forest above the creeks
    pub tiger: Tiger,
    /// the crew rows themselves for the opening's first seconds, to this point
    lead: Option<[f32; 2]>,
    rng: Rng,
}

impl Go {
    pub fn new(n: u32, on: [bool; 3]) -> Go {
        let seed = 0x5EED_0000 + n as u64 * 7919;
        let mut rng = Rng::new(seed ^ 0xB0A7);
        let moon = (n as f32 * DAYS_A_GO) % MONTH;
        let reach = (0.75 + 0.08 * n as f32).min(1.0);
        let shoal = n >= 3 && n % 2 == 1;
        let map = Map::new(seed, reach, shoal);
        let amp = amplitude(moon, on[2]);
        let mut go = Go {
            n,
            map,
            hives: Vec::with_capacity(4),
            critters: Vec::with_capacity(40),
            moon,
            amp,
            amp_aim: amp,
            t: 0.0,
            phi: 0.0,
            level: 0.0,
            rate: 0.0,
            boat: Boat::default(),
            phase: Phase::Rowing,
            combs: 0,
            tally: 0,
            left_river: false,
            turned: false,
            gold: 0.0,
            on,
            tiger: Tiger::at([GX as f32 * 0.5, 6.0]),
            lead: None,
            rng: Rng::new(seed ^ 0xC0FFEE),
        };
        go.place_hives(&mut rng);
        let near = go
            .hives
            .first()
            .map(|h| h.p)
            .unwrap_or([GX as f32 * 0.5, 50.0]);
        go.tiger = Tiger::new(&go.map, near);
        go.place_critters();
        // the go opens on the young flood, the creeks' lower reaches already filling
        let open = ((-0.35 * amp).max(-2.4 + DRAFT + 0.3) / -amp).clamp(-1.0, 1.0);
        go.phi = (open.acos() / std::f32::consts::TAU).max(0.05);
        go.level = go.tide_at(go.phi);
        go.start_boat();
        go
    }

    /// The water the boat needs (m) to come home from where it is: its creek's highest bed on the way
    /// down to the river, or its own, and its draught. In the river, setting out, the water it will need
    /// at the first comb still hanging.
    pub fn need(&self) -> f32 {
        let b = self.boat.p;
        if self.map.in_river(b) {
            return match self.first_hive() {
                Some(h) if self.combs == 0 && matches!(self.phase, Phase::Rowing) => {
                    self.need_at(h.stand)
                }
                _ => -10.0,
            };
        }
        self.need_at(b)
    }

    fn need_at(&self, b: [f32; 2]) -> f32 {
        let near = self
            .map
            .nodes
            .iter()
            .min_by(|x, y| {
                let dx = (x.p[0] - b[0]).hypot(x.p[1] - b[1]);
                let dy = (y.p[0] - b[0]).hypot(y.p[1] - b[1]);
                dx.total_cmp(&dy)
            })
            .map(|n| n.sill)
            .unwrap_or(-10.0);
        near.max(self.map.at(b)) + DRAFT
    }

    pub fn tide_at(&self, phi: f32) -> f32 {
        -self.amp * (phi * std::f32::consts::TAU).cos()
    }

    /// The combs, in the forest at the creeks' edges where the boat can reach them on this tide, farther
    /// up as the goes go on.
    fn place_hives(&mut self, r: &mut Rng) {
        let n = self.n;
        let count = match n {
            0 => 1,
            1 | 2 => 2,
            _ => 3,
        };
        let dmin = (8.0 + 5.0 * n as f32).min(42.0);
        let dmax = (26.0 + 14.0 * n as f32).min(95.0);
        let mut picked: Vec<(usize, [f32; 2])> = Vec::new();
        for pass in 0..3 {
            let (lo, hi) = match pass {
                0 => (dmin, dmax),
                1 => (4.0, dmax),
                _ => (0.0, 999.0),
            };
            let mut cands: Vec<usize> = (0..self.map.nodes.len())
                .filter(|&i| {
                    let nd = &self.map.nodes[i];
                    nd.dist >= lo && nd.dist <= hi && self.fair(nd.sill, nd.dist)
                })
                .collect();
            // shuffle, then take those far enough from the others
            for i in (1..cands.len()).rev() {
                let j = (r.u() * (i + 1) as f32) as usize % (i + 1);
                cands.swap(i, j);
            }
            for c in cands {
                if picked.len() >= count {
                    break;
                }
                let p = self.map.nodes[c].p;
                let apart = picked.iter().all(|&(k, _)| {
                    let q = self.map.nodes[k].p;
                    (p[0] - q[0]).hypot(p[1] - q[1]) > 12.0
                });
                if apart {
                    if let Some(site) = self.site(c, r.u() < 0.5) {
                        picked.push((c, site));
                    }
                }
            }
            if picked.len() >= count {
                break;
            }
        }
        for (k, p) in picked {
            let nd = self.map.nodes[k];
            self.hives.push(Hive {
                p,
                node: k,
                stand: nd.p,
                reach: nd.hw + 2.4,
                smoke: 0.0,
                taken: false,
                size: r.in_(0.85, 1.15),
            });
        }
    }

    /// Where a comb can hang over a creek's point: on the bank's forest, on either side.
    fn site(&self, k: usize, left: bool) -> Option<[f32; 2]> {
        let nd = self.map.nodes[k];
        let side = if left { 1.0 } else { -1.0 };
        for s in [side, -side] {
            let nrm = [-nd.dir[1] * s, nd.dir[0] * s];
            for off in [2.0, 2.6, 3.2] {
                let d = nd.hw + off;
                let p = [nd.p[0] + nrm[0] * d, nd.p[1] + nrm[1] * d];
                let inside = p[0] > 2.0 && p[0] < GX as f32 - 2.0 && p[1] > 3.0;
                if inside && self.map.at(p) > BANK + 0.3 {
                    return Some(p);
                }
            }
        }
        None
    }

    /// Whether a crew rowing from the river can reach a place whose way in is no shallower than `sill`,
    /// `dist` along the creeks, and get back, while the tide is high enough.
    fn fair(&self, sill: f32, dist: f32) -> bool {
        let x = -(sill + DRAFT + 0.3) / self.amp;
        if x <= -1.0 {
            return false;
        }
        let opens = x.clamp(-1.0, 1.0).acos() / std::f32::consts::TAU;
        let window = (1.0 - 2.0 * opens) * PERIOD;
        window > 2.0 * dist / ROW + 7.0
    }

    fn place_critters(&mut self) {
        for (i, &p) in self.map.mud.iter().enumerate().take(36) {
            self.critters.push(Critter {
                p,
                bed: self.map.at(p),
                out: 0.0,
                skipper: i % 3 == 2,
                seed: (i as f32 * 0.618).fract(),
            });
        }
    }

    fn start_boat(&mut self) {
        // in the river below the mouth of the first comb's creek
        let aim = self
            .hives
            .first()
            .map(|h| h.stand)
            .unwrap_or([GX as f32 * 0.5, 80.0]);
        let mouth = self
            .map
            .nodes
            .iter()
            .filter(|n| n.parent.is_none())
            .min_by(|a, b| (a.p[0] - aim[0]).abs().total_cmp(&(b.p[0] - aim[0]).abs()))
            .map(|n| n.p)
            .unwrap_or([GX as f32 * 0.5, RIVER_ROW]);
        let x = (mouth[0]
            + if mouth[0] < GX as f32 * 0.5 {
                6.0
            } else {
                -6.0
            })
        .clamp(4.0, GX as f32 - 4.0);
        self.boat = Boat {
            p: [x, RIVER_ROW + 7.0],
            v: [(mouth[0] - x) * 0.3, -2.0],
            heading: -1.2,
            ..Boat::default()
        };
        self.lead = Some([mouth[0], mouth[1] - 4.0]);
    }

    pub fn depth(&self, p: [f32; 2]) -> f32 {
        self.level - self.map.at(p)
    }

    /// Whether the boat can be in a place: water enough under it, and inside the panel.
    fn floats(&self, p: [f32; 2]) -> bool {
        p[0] > 1.0
            && p[0] < GX as f32 - 1.0
            && p[1] > 1.0
            && p[1] < GY as f32 - 1.0
            && self.depth(p) >= DRAFT + 0.05
    }

    /// The creek's middle from the river up to the first comb still hanging (cells).
    pub fn way_in(&self) -> Vec<[f32; 2]> {
        let mut way = Vec::new();
        let Some(h) = self.first_hive().or(self.hives.first()) else {
            return way;
        };
        let mut k = Some(h.node);
        while let Some(i) = k {
            way.push(self.map.nodes[i].p);
            k = self.map.nodes[i].parent;
        }
        way.reverse();
        way
    }

    pub fn first_hive(&self) -> Option<&Hive> {
        self.hives.iter().find(|h| !h.taken)
    }

    /// Whether the go is over and the scroll can turn to the next panel.
    pub fn over(&self) -> bool {
        match self.phase {
            Phase::Rowing => false,
            Phase::Stranded { afloat, at, .. } => {
                afloat.is_some_and(|a| self.t - a > 1.8) || self.t - at > 40.0
            }
            Phase::Home { at } => self.t - at > 6.5,
            Phase::Slack { at } => self.t - at > 3.0,
        }
    }

    /// One step: `finger` the cell the reader steers toward, if a finger is down.
    pub fn step(&mut self, dt: f32, finger: Option<[f32; 2]>) -> Heard {
        let mut heard = Heard::default();
        let dt = dt.clamp(0.0, 0.1);
        if finger.is_some() {
            self.lead = None;
        }
        self.t += dt;
        self.amp_aim = amplitude(self.moon, self.on[2]);
        self.amp += (self.amp_aim - self.amp).clamp(-0.4 * dt, 0.4 * dt);
        self.step_tide(dt);
        heard.turn = self.turned;
        match self.phase {
            Phase::Rowing => {
                self.row(dt, finger, &mut heard);
                self.smoke(dt, &mut heard);
                self.judge(&mut heard);
            }
            Phase::Stranded { .. } => self.wait(&mut heard),
            Phase::Home { .. } => self.away(dt),
            Phase::Slack { .. } => {
                self.boat.pull *= 0.95;
            }
        }
        self.step_critters(dt, &mut heard);
        let boat = match self.phase {
            Phase::Stranded {
                at, afloat: None, ..
            } if self.t - at > 1.5 => Some(self.boat.p),
            _ => None,
        };
        if boat.is_some() && self.tiger.walking == 0.0 && self.tiger.sit >= 1.0 {
            let d =
                (self.tiger.p[0] - self.tiger.lair[0]).hypot(self.tiger.p[1] - self.tiger.lair[1]);
            heard.tiger |= d < 0.1;
        }
        self.tiger.step(dt, boat);
        let gold = match self.phase {
            Phase::Stranded { .. } => 0.7,
            Phase::Home { .. } => 0.6,
            _ => 0.35 * smooth(0.72, 1.0, self.phi),
        };
        self.gold += (gold - self.gold) * (dt * 0.6).min(1.0);
        heard
    }

    fn step_tide(&mut self, dt: f32) {
        // stranded, the hours on the mud pass quickly, as a story's do
        let speed = match self.phase {
            Phase::Stranded { low: None, .. } => 2.5,
            Phase::Stranded { low: Some(l), .. } if self.t - l > 7.0 => 4.0,
            Phase::Stranded { .. } => 0.0,
            _ => 1.0,
        };
        let before_phi = self.phi;
        self.phi += dt / PERIOD * speed;
        self.turned = before_phi < 0.5 && self.phi >= 0.5 && matches!(self.phase, Phase::Rowing);
        let stranded = matches!(self.phase, Phase::Stranded { .. });
        let before = self.level;
        if self.on[0] || stranded {
            self.level = self.tide_at(self.phi);
        }
        self.rate = if dt > 0.0 {
            (self.level - before) / dt
        } else {
            0.0
        };
    }

    fn row(&mut self, dt: f32, finger: Option<[f32; 2]>, heard: &mut Heard) {
        let b = self.boat;
        let aim = finger.or(self.lead);
        if self.lead.is_some() && self.t > 2.6 {
            self.lead = None;
        }
        let mut want = [0.0, 0.0];
        if let Some(a) = aim {
            let d = [a[0] - b.p[0], a[1] - b.p[1]];
            let l = d[0].hypot(d[1]);
            if l > 0.3 && l.is_finite() {
                let s = ROW * (l / 2.5).min(1.0);
                want = [d[0] / l * s, d[1] / l * s];
            }
        }
        let k = (dt * 3.0).min(1.0);
        let mut v = [
            b.v[0] + (want[0] - b.v[0]) * k,
            b.v[1] + (want[1] - b.v[1]) * k,
        ];
        let stream = self.stream(b.p);
        let go = [v[0] + stream[0], v[1] + stream[1]];
        let to = [b.p[0] + go[0] * dt, b.p[1] + go[1] * dt];
        let p = if self.floats(to) {
            to
        } else if self.floats([to[0], b.p[1]]) {
            v[1] *= 0.3;
            [to[0], b.p[1]]
        } else if self.floats([b.p[0], to[1]]) {
            v[0] *= 0.3;
            [b.p[0], to[1]]
        } else if let Some(q) = self.along(b.p, go, dt) {
            q
        } else {
            if want[0].hypot(want[1]) > 2.0 && b.v[0].hypot(b.v[1]) > 1.5 {
                heard.scrape = true;
            }
            v = [v[0] * 0.3, v[1] * 0.3];
            b.p
        };
        let speed = want[0].hypot(want[1]);
        let mut boat = self.boat;
        if dt > 0.0 {
            let moved = (p[0] - b.p[0]).hypot(p[1] - b.p[1]) / dt;
            boat.speed += (moved - boat.speed) * (dt * 5.0).min(1.0);
        }
        boat.p = p;
        boat.v = v;
        let moving = go[0].hypot(go[1]);
        if moving > 0.4 {
            let h = go[1].atan2(go[0]);
            let mut d = h - boat.heading;
            while d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            }
            while d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            boat.heading += d * (dt * 4.0).min(1.0);
        }
        boat.pull += ((speed / ROW).min(1.0) - boat.pull) * (dt * 4.0).min(1.0);
        let before = boat.oar;
        boat.oar += dt * (0.4 + 0.9 * boat.pull) * if boat.pull > 0.05 { 1.0 } else { 0.0 };
        if boat.oar.floor() > before.floor() {
            heard.strokes += 1;
        }
        self.boat = boat;
        if !self.map.in_river(p) {
            self.left_river = true;
        }
    }

    /// Blocked by a bank: slide along the creek instead, up or down it as the boat was heading.
    fn along(&self, p: [f32; 2], go: [f32; 2], dt: f32) -> Option<[f32; 2]> {
        let up = self.map.up_at(p);
        let k = go[0] * up[0] + go[1] * up[1];
        let sp = go[0].hypot(go[1]) * 0.7;
        if sp < 0.3 {
            return None;
        }
        let s = if k >= 0.0 { sp } else { -sp };
        let q = [p[0] + up[0] * s * dt, p[1] + up[1] * s * dt];
        self.floats(q).then_some(q)
    }

    /// The tide's stream: up the creeks on the flood, down them on the ebb, along the river.
    fn stream(&self, p: [f32; 2]) -> [f32; 2] {
        if !self.on[1] {
            return [0.0, 0.0];
        }
        let full = self.amp * std::f32::consts::TAU / PERIOD;
        let k = (self.rate / full.max(1e-3)).clamp(-1.0, 1.0) * STREAM;
        if self.map.in_river(p) {
            return [-k * 0.6, 0.0];
        }
        let up = self.map.up_at(p);
        [up[0] * k, up[1] * k]
    }

    fn smoke(&mut self, dt: f32, heard: &mut Heard) {
        let b = self.boat;
        let slow = b.speed < 6.0;
        for h in &mut self.hives {
            if h.taken {
                continue;
            }
            let near = (b.p[0] - h.stand[0]).hypot(b.p[1] - h.stand[1]) < h.reach
                || (b.p[0] - h.p[0]).hypot(b.p[1] - h.p[1]) < h.reach;
            if near && slow {
                h.smoke += dt;
                if h.smoke >= SMOKING {
                    h.taken = true;
                    self.combs += 1;
                    heard.cut += 1;
                }
            } else {
                h.smoke = (h.smoke - dt * 0.7).max(0.0);
            }
        }
    }

    fn judge(&mut self, heard: &mut Heard) {
        let p = self.boat.p;
        let river = self.map.in_river(p);
        if river && self.combs > 0 && self.left_river {
            self.phase = Phase::Home { at: self.t };
            heard.home = true;
        } else if !river && self.depth(p) < DRAFT && self.rate <= 0.0 {
            self.phase = Phase::Stranded {
                at: self.t,
                low: None,
                afloat: None,
            };
            self.boat.v = [0.0, 0.0];
            heard.grounded = true;
            self.gather_round();
        } else if self.phi >= 1.0 || self.t > PERIOD * 1.4 {
            self.phase = Phase::Slack { at: self.t };
        }
    }

    /// Stranded: crabs come out on the mud round the boat.
    fn gather_round(&mut self) {
        let b = self.boat.p;
        for (i, c) in self.critters.iter_mut().enumerate().take(8) {
            let a = i as f32 * 0.785 + self.rng.in_(-0.3, 0.3);
            let r = self.rng.in_(2.6, 5.0);
            c.p = [b[0] + a.cos() * r, b[1] + a.sin() * r * 0.8];
            c.bed = self.map.at(c.p);
            c.out = 0.0;
        }
    }

    fn wait(&mut self, heard: &mut Heard) {
        let Phase::Stranded { at, low, afloat } = self.phase else {
            return;
        };
        let mut low = low;
        let mut afloat = afloat;
        self.boat.list += (1.0 - self.boat.list) * 0.03;
        self.boat.pull *= 0.9;
        if low.is_none() && self.phi >= 1.0 {
            low = Some(self.t);
        }
        if low.is_some() && afloat.is_none() && self.depth(self.boat.p) > DRAFT + 0.15 {
            afloat = Some(self.t);
            heard.lifted = true;
        }
        if afloat.is_some() {
            self.boat.list *= 0.9;
        }
        self.phase = Phase::Stranded { at, low, afloat };
    }

    /// Home: the boat rows out to the river's middle below the creeks and rests there, the told panel of
    /// a win, the comb held up and the honey set down in its pot.
    fn away(&mut self, dt: f32) {
        let b = &mut self.boat;
        let aim = [GX as f32 * 0.5, RIVER_ROW + 8.0];
        let k = (dt * 2.0).min(1.0);
        let pull = [(aim[0] - b.p[0]) * 1.2, (aim[1] - b.p[1]) * 1.2];
        let cap = ROW / pull[0].hypot(pull[1]).max(ROW);
        b.v[0] += (pull[0] * cap - b.v[0]) * k;
        b.v[1] += (pull[1] * cap - b.v[1]) * k;
        b.p = [b.p[0] + b.v[0] * dt, b.p[1] + b.v[1] * dt];
        b.speed = b.v[0].hypot(b.v[1]);
        if b.speed > 1.0 {
            b.heading += (b.v[1].atan2(b.v[0]) - b.heading).clamp(-dt * 3.0, dt * 3.0);
        } else {
            // at rest, level, facing the way it came
            let level = if b.heading.cos() < 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            };
            b.heading += (level - b.heading) * k;
        }
        b.pull = (b.speed / ROW).min(1.0);
        b.oar += dt * 1.3 * b.pull;
    }

    /// How far into the win's told panel (0 rowing out .. 1 at rest), if home.
    pub fn home_rest(&self) -> Option<f32> {
        match self.phase {
            Phase::Home { at } => Some(((self.t - at - 1.2) / 1.2).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    fn step_critters(&mut self, dt: f32, heard: &mut Heard) {
        let stranded = matches!(self.phase, Phase::Stranded { .. });
        let boat = self.boat.p;
        for c in &mut self.critters {
            let dry = self.level < c.bed - 0.1;
            let near = (c.p[0] - boat[0]).hypot(c.p[1] - boat[1]) < 3.0 && !stranded;
            let aim = if dry && !near { 1.0 } else { 0.0 };
            let rate = if aim > c.out {
                if stranded {
                    0.9
                } else {
                    0.3
                }
            } else {
                2.5
            };
            let before = c.out;
            c.out += (aim - c.out).clamp(-rate * dt, rate * dt);
            if c.skipper && before < 0.5 && c.out >= 0.5 {
                heard.plops += 1;
            }
        }
        if stranded && self.rng.u() < dt * 1.2 {
            heard.plops += 1;
        }
    }

    pub fn save(&self) -> String {
        format!("{} {}", self.n, self.combs)
    }
}

/// The tide's amplitude at a moon's age: springs at new and full moon, neaps at the quarters.
fn amplitude(moon: f32, by_moon: bool) -> f32 {
    if !by_moon {
        return SPRING;
    }
    let c = (moon / MONTH * std::f32::consts::TAU).cos().abs();
    NEAP + (SPRING - NEAP) * c
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every go ends by itself with nobody rowing, and the first goes all have a comb to reach.
    #[test]
    fn every_go_ends_alone_and_has_honey() {
        for n in 0..12 {
            let mut g = Go::new(n, [true; 3]);
            assert!(!g.hives.is_empty(), "go {n} has no comb");
            let mut s = 0.0;
            while !g.over() {
                g.step(1.0 / 30.0, None);
                s += 1.0 / 30.0;
                assert!(s < 200.0, "go {n} never ended: {:?}", g.phase);
            }
        }
    }

    /// Rowing straight to the first comb and back wins the first go.
    #[test]
    fn the_first_go_can_be_won() {
        let mut g = Go::new(0, [true; 3]);
        let h = g.hives[0];
        // the creek's points from the comb down to the river
        let mut path = vec![h.node];
        while let Some(p) = g.map.nodes[*path.last().unwrap()].parent {
            path.push(p);
        }
        let mut s = 0.0;
        while !g.over() && s < 150.0 {
            let b = g.boat.p;
            // row to the next point along the creek, up to the comb and back down
            let aim = if g.combs == 0 {
                let i = path
                    .iter()
                    .rposition(|&k| {
                        let p = g.map.nodes[k].p;
                        (p[0] - b[0]).hypot(p[1] - b[1]) < 3.0
                    })
                    .map(|i| i.saturating_sub(1))
                    .unwrap_or(path.len() - 1);
                g.map.nodes[path[i]].p
            } else {
                let i = path
                    .iter()
                    .rposition(|&k| {
                        let p = g.map.nodes[k].p;
                        (p[0] - b[0]).hypot(p[1] - b[1]) < 3.0
                    })
                    .map(|i| (i + 1).min(path.len() - 1))
                    .unwrap_or(0);
                let p = g.map.nodes[path[i]].p;
                if i == path.len() - 1 {
                    [p[0], RIVER_ROW + 8.0]
                } else {
                    p
                }
            };
            g.step(1.0 / 30.0, Some(aim));
            s += 1.0 / 30.0;
        }
        assert!(
            matches!(g.phase, Phase::Home { .. }),
            "{:?} after {s} s",
            g.phase
        );
    }

    #[test]
    fn neaps_are_smaller_than_springs() {
        assert!(amplitude(7.4, true) < amplitude(0.0, true) - 0.5);
        assert_eq!(amplitude(7.4, false), SPRING);
    }
}
