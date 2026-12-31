//! The swarm's choice, as Seeley, Visscher and Passino measured it on Appledore Island (American Scientist,
//! 2006; Seeley and Visscher, Behav. Ecol. Sociobiol., 2003; Seeley et al., Science, 2012). No pictures here:
//! the scouts, their states and their clocks, so `examples/measure.rs` can run thousands of rounds headless.
//!
//! The rules, each a scout's own:
//! - a scout with no site searches, and sometimes finds one of the boxes;
//! - a scout back from her site dances for it; the first dance is long, and each return she dances fewer
//!   circuits (about 15 fewer a visit: here one drawn circuit stands for 15), until she stops; most then
//!   stop for good (80%), the rest are free to be recruited again;
//! - every circuit danced may send an uncommitted scout to that site, so the more dancing, the more scouts;
//! - scouts of one site head-butt the dancers of another (the stop signal), as hard as their group is big,
//!   and a dancer butted till her dance is gone gives up her site (the 2012 paper's model: she is uncommitted again);
//! - when 15 or more scouts are at one box at once (the quorum), its scouts go back and pipe: the swarm warms
//!   its flight muscles and, once warm, lifts off and flies there; if two boxes reach a quorum while it warms,
//!   it lifts, can't fly away and settles again.
//!
//! Time is compressed: hours of the real choice in about a minute.

/// How many boxes (one at each edge of the table).
pub const SITES: usize = 4;
/// Scouts in the swarm (a real swarm of 10,000 has a few hundred).
pub const SCOUTS: usize = 200;
/// Scouts at one box at the same time that start the piping.
pub const QUORUM: usize = 15;
/// A first dance's circuits (each drawn circuit stands for 15 real ones: 90 for a good site).
pub const FIRST_DANCE: u8 = 6;
/// Seconds a drawn circuit takes.
pub const CIRCUIT: f64 = 0.75;
/// Seconds from the quorum's piping to liftoff (an hour or more, really).
pub const WARM: f64 = 5.0;

/// The rules a switch can turn off, by index.
pub const RULES: [&str; 3] = [
    "Stop signals",
    "Each dance shorter than the last",
    "Quorum at the box",
];
pub const STOPS: usize = 0;
pub const SHORTEN: usize = 1;
pub const QUORUM_RULE: usize = 2;

/// A small, fast, seeded random source.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f64) as usize).min(n.saturating_sub(1))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// on the cluster with no site (free to be recruited)
    Free,
    /// on the cluster, finished: she won't dance again this round
    Done,
    /// flying out to her site
    Out,
    /// at the box
    At,
    /// flying back to the swarm
    Back,
    /// dancing on the swarm
    Dance,
}

#[derive(Clone, Copy, Debug)]
pub struct Scout {
    pub state: State,
    pub site: u8,
    /// seconds left in this state (a flight's or a visit's), or until the next circuit (a dance)
    pub left: f64,
    /// how long this state lasts in all (for drawing a flight's progress)
    pub span: f64,
    /// circuits in her next dance, and left in this one
    pub next: u8,
    pub circuits: u8,
    /// where on the cluster she dances (angle, and 0..1 out from its middle)
    pub at: [f64; 2],
    /// her own lane through the air, −1..1, and her own look
    pub lane: f64,
    pub seed: u32,
    /// seconds since she was head-butted (for drawing it), large when not
    pub butted: f64,
    /// which site's scout butted her
    pub by: u8,
}

/// Something that happened this step, for the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a circuit's waggle run for `site` (`player`: a finger danced it)
    Waggle { site: usize, player: bool },
    /// a scout of `by` head-butted dancer `scout`, of `site`
    Stop {
        site: usize,
        by: usize,
        scout: usize,
        finger: bool,
    },
    /// a scout was sent to `site` by a dance
    Recruit { site: usize },
    /// a scout piped on the cluster for `site`
    Pipe { site: usize },
    /// the swarm lifted off for `site` (None: two quorums, it can't go)
    Liftoff { site: Option<usize> },
}

/// Where the swarm is in its round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Swarm {
    /// hanging on the mount, choosing
    Choosing,
    /// piping for `site`: warming, `since` seconds ago; `split` if another reached a quorum meanwhile
    Warming {
        site: usize,
        since: f64,
        split: Option<usize>,
    },
    /// in the air for `site` (or milling, unable to go, for a split), `since` seconds ago
    Flying { site: Option<usize>, since: f64 },
}

pub struct Hive {
    pub scouts: Vec<Scout>,
    pub swarm: Swarm,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    rng: Rng,
    /// circuits danced for each site in the last seconds (for consensus, when the quorum rule is off)
    recent: [f64; SITES],
    /// seconds since the swarm last settled after a split (it doesn't pipe again at once)
    calm: f64,
}

/// How often a free scout sets off and finds a box on her own (a second).
const FIND: f64 = 0.004;
/// The chance one circuit sends a free scout (when all are free; less as they're taken).
const RECRUIT: f64 = 0.27;
/// The chance a finger's circuit sends one (a dancer at her most eager).
const RECRUIT_FINGER: f64 = 0.4;
/// Stop signals a second given to a dancer for each rival scout on the cluster.
const STOP_RATE: f64 = 0.016;
/// Circuits one head-butt cuts from a dance.
const BUTT: u8 = 2;
/// What share of the dancers who finish stop for good.
const QUIT: f64 = 0.8;

impl Hive {
    pub fn new(seed: u64) -> Hive {
        let mut rng = Rng::new(seed);
        let scouts = (0..SCOUTS)
            .map(|_| Scout {
                state: State::Free,
                site: 0,
                left: 0.0,
                span: 1.0,
                next: 0,
                circuits: 0,
                at: [0.0, 0.0],
                lane: rng.signed(),
                seed: (rng.unit() * 4.0e9) as u32,
                butted: 99.0,
                by: 0,
            })
            .collect();
        Hive {
            scouts,
            swarm: Swarm::Choosing,
            on: [true; 3],
            events: Vec::with_capacity(64),
            rng,
            recent: [0.0; SITES],
            calm: 99.0,
        }
    }

    /// A fresh swarm on the mount: every scout free again (the switches stay as they are).
    pub fn fresh(&mut self, seed: u64) {
        let on = self.on;
        *self = Hive::new(seed);
        self.on = on;
    }

    fn flight(&mut self) -> f64 {
        2.0 * (0.8 + 0.4 * self.rng.unit())
    }

    fn visit(&mut self) -> f64 {
        4.0 * (0.75 + 0.5 * self.rng.unit())
    }

    /// Scout `i` sets off for `site` (found or recruited): her first dance will be a full one.
    fn send(&mut self, i: usize, site: usize) {
        let f = self.flight();
        let s = &mut self.scouts[i];
        s.state = State::Out;
        s.site = site as u8;
        s.left = f;
        s.span = f;
        s.next = FIRST_DANCE;
    }

    /// A free scout, at random (None when none is free).
    fn free_one(&mut self) -> Option<usize> {
        let n = self.scouts.len();
        let start = self.rng.below(n);
        (0..n)
            .map(|k| (start + k * 37) % n)
            .find(|&i| self.scouts[i].state == State::Free)
    }

    pub fn free(&self) -> usize {
        self.scouts
            .iter()
            .filter(|s| s.state == State::Free)
            .count()
    }

    /// Scouts at each box now.
    pub fn at(&self) -> [usize; SITES] {
        let mut n = [0; SITES];
        for s in &self.scouts {
            if s.state == State::At {
                n[s.site as usize % SITES] += 1;
            }
        }
        n
    }

    /// Somewhere on the cluster's face for a new dance (angle, fraction of the radius): the best of a few
    /// places tried, the one farthest from every dance going on, so the dances spread over the swarm and a
    /// finger can pick out one.
    fn room(&mut self) -> [f64; 2] {
        let xy = |a: [f64; 2]| [a[0].cos() * a[1], a[0].sin() * a[1]];
        let mut best = [0.0, 0.5];
        let mut far = -1.0;
        for _ in 0..8 {
            let c = [
                self.rng.unit() * std::f64::consts::TAU,
                0.15 + 0.75 * self.rng.unit().sqrt(),
            ];
            let p = xy(c);
            let near = self
                .scouts
                .iter()
                .filter(|o| o.state == State::Dance)
                .map(|o| {
                    let q = xy(o.at);
                    (p[0] - q[0]).hypot(p[1] - q[1])
                })
                .fold(f64::INFINITY, f64::min);
            if near > far {
                far = near;
                best = c;
            }
        }
        best
    }

    /// One circuit danced for `site`: it may send a free scout there.
    fn circuit(&mut self, site: usize, chance: f64, player: bool) {
        self.recent[site] += 1.0;
        self.events.push(Event::Waggle { site, player });
        let free = self.free() as f64 / SCOUTS as f64;
        if self.rng.unit() < chance * free.sqrt() {
            if let Some(i) = self.free_one() {
                self.send(i, site);
                self.events.push(Event::Recruit { site });
            }
        }
    }

    /// A finger dances a circuit for `site` (a tap on that player's side).
    pub fn finger_dance(&mut self, site: usize) {
        if matches!(self.swarm, Swarm::Flying { .. }) {
            return;
        }
        self.circuit(site % SITES, RECRUIT_FINGER, true);
    }

    /// Scout `i`, dancing, is head-butted by a scout of `by`: her dance ends, and her next is shorter.
    pub fn stop(&mut self, i: usize, by: usize) -> bool {
        self.butt(i, by, true)
    }

    fn butt(&mut self, i: usize, by: usize, finger: bool) -> bool {
        let Some(s) = self.scouts.get_mut(i) else {
            return false;
        };
        if s.state != State::Dance || s.site as usize == by {
            return false;
        }
        // each butt cuts her dance short by two circuits; one that ends it leaves her uncommitted (the
        // paper's model: stop signals turn committed scouts back into uncommitted ones)
        s.butted = 0.0;
        s.by = by as u8;
        if s.circuits <= BUTT {
            s.circuits = 0;
            s.next = 0;
            s.state = State::Free;
        } else {
            s.circuits -= BUTT;
        }
        let site = s.site as usize;
        self.events.push(Event::Stop {
            site,
            by,
            scout: i,
            finger,
        });
        true
    }

    /// The dancers now: (index, site, where on the cluster).
    pub fn dancers(&self) -> impl Iterator<Item = (usize, usize, [f64; 2])> + '_ {
        self.scouts
            .iter()
            .enumerate()
            .filter(|(_, s)| s.state == State::Dance)
            .map(|(i, s)| (i, s.site as usize, s.at))
    }

    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        let decay = (-dt / 6.0).exp();
        for r in &mut self.recent {
            *r *= decay;
        }
        self.calm += dt;
        match self.swarm {
            Swarm::Flying { site, since } => {
                self.swarm = Swarm::Flying {
                    site,
                    since: since + dt,
                };
                // a split swarm comes down again on its mount and goes on choosing
                if site.is_none() && since + dt > 5.0 {
                    self.swarm = Swarm::Choosing;
                    self.calm = 0.0;
                    self.recent = [0.0; SITES];
                } else {
                    return;
                }
            }
            Swarm::Warming { site, since, split } => {
                let since = since + dt;
                if since > WARM {
                    // split if the other box still holds its quorum as the swarm lifts
                    let at = self.at();
                    let split = split.filter(|&o| at[o] >= QUORUM - 2);
                    let to = if split.is_some() { None } else { Some(site) };
                    self.swarm = Swarm::Flying {
                        site: to,
                        since: 0.0,
                    };
                    self.events.push(Event::Liftoff { site: to });
                    if to.is_none() {
                        // the scouts who piped for either go back to their boxes; the rest wait on the cluster
                        for s in &mut self.scouts {
                            if s.state == State::Dance {
                                s.state = State::Done;
                            }
                        }
                    }
                    return;
                }
                self.swarm = Swarm::Warming { site, since, split };
                // the piping: a scout of the site at the cluster pipes now and then
                if self.rng.unit() < dt * 3.0 {
                    self.events.push(Event::Pipe { site });
                }
            }
            Swarm::Choosing => {}
        }
        self.scouts_run(dt);
        self.stops(dt);
        self.quorum();
    }

    fn scouts_run(&mut self, dt: f64) {
        let shorten = self.on[SHORTEN];
        for i in 0..self.scouts.len() {
            let mut s = self.scouts[i];
            s.butted += dt;
            match s.state {
                State::Free => {
                    if self.rng.unit() < FIND * dt {
                        let site = self.rng.below(SITES);
                        self.send(i, site);
                        continue;
                    }
                }
                State::Done => {}
                State::Out => {
                    s.left -= dt;
                    if s.left <= 0.0 {
                        s.state = State::At;
                        s.left = self.visit();
                        s.span = s.left;
                    }
                }
                State::At => {
                    s.left -= dt;
                    if s.left <= 0.0 {
                        s.state = State::Back;
                        s.left = self.flight();
                        s.span = s.left;
                    }
                }
                State::Back => {
                    s.left -= dt;
                    if s.left <= 0.0 {
                        if s.next == 0 {
                            s.state = if self.rng.unit() < QUIT {
                                State::Done
                            } else {
                                State::Free
                            };
                        } else {
                            s.state = State::Dance;
                            s.circuits = s.next;
                            s.next = if shorten { s.next - 1 } else { s.next };
                            s.left = CIRCUIT * (0.3 + 0.7 * self.rng.unit());
                            s.at = self.room();
                        }
                    }
                }
                State::Dance => {
                    s.left -= dt;
                    if s.left <= 0.0 {
                        if s.circuits > 0 {
                            s.circuits -= 1;
                            s.left += CIRCUIT;
                            self.scouts[i] = s;
                            self.circuit(s.site as usize, RECRUIT, false);
                            continue;
                        }
                        // her dance over: back to her box to see it again
                        let f = self.flight();
                        s.state = State::Out;
                        s.left = f;
                        s.span = f;
                    }
                }
            }
            self.scouts[i] = s;
        }
    }

    /// The scouts on the cluster head-butt the dancers of the other sites, as often as they're many.
    fn stops(&mut self, dt: f64) {
        if !self.on[STOPS] {
            return;
        }
        let mut home = [0usize; SITES];
        for s in &self.scouts {
            if matches!(s.state, State::Dance | State::Back)
                || (s.state == State::Out && s.left > 1.5)
            {
                home[s.site as usize % SITES] += 1;
            }
        }
        let all: usize = home.iter().sum();
        for i in 0..self.scouts.len() {
            let s = self.scouts[i];
            if s.state != State::Dance {
                continue;
            }
            let site = s.site as usize % SITES;
            let rivals = all - home[site];
            if rivals == 0 || self.rng.unit() >= STOP_RATE * rivals as f64 * dt {
                continue;
            }
            // which rival: as likely as her group is big
            let mut k = self.rng.below(rivals);
            let mut by = site;
            for (o, &n) in home.iter().enumerate() {
                if o == site {
                    continue;
                }
                if k < n {
                    by = o;
                    break;
                }
                k -= n;
            }
            self.butt(i, by, false);
        }
    }

    /// The quorum at a box (or, with the rule off, every dance for one site) starts the piping.
    fn quorum(&mut self) {
        let at = self.at();
        let ready: Vec<usize> = if self.on[QUORUM_RULE] {
            (0..SITES).filter(|&k| at[k] >= QUORUM).collect()
        } else {
            let all: f64 = self.recent.iter().sum();
            (0..SITES)
                .filter(|&k| all > 8.0 && self.recent[k] > 0.97 * all && at[k] >= 5)
                .collect()
        };
        match self.swarm {
            Swarm::Choosing if self.calm > 6.0 => {
                if let Some(&site) = ready.first() {
                    self.swarm = Swarm::Warming {
                        site,
                        since: 0.0,
                        split: None,
                    };
                    self.events.push(Event::Pipe { site });
                }
            }
            Swarm::Warming {
                site,
                since,
                split: None,
            } => {
                if let Some(&o) = ready.iter().find(|&&k| k != site) {
                    self.swarm = Swarm::Warming {
                        site,
                        since,
                        split: Some(o),
                    };
                    self.events.push(Event::Pipe { site: o });
                }
            }
            _ => {}
        }
    }

    /// Everything that must hold, for the monkey: no NaN, every clock finite.
    pub fn sane(&self) -> bool {
        self.scouts
            .iter()
            .all(|s| s.left.is_finite() && s.at[0].is_finite() && s.at[1].is_finite())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(seed: u64, on: [bool; 3]) -> (f64, Option<usize>) {
        let mut h = Hive::new(seed);
        h.on = on;
        let mut t = 0.0;
        while t < 600.0 {
            h.run(0.05);
            t += 0.05;
            for e in h.events.drain(..) {
                if let Event::Liftoff { site: Some(s) } = e {
                    return (t, Some(s));
                }
            }
        }
        (t, None)
    }

    #[test]
    fn a_swarm_left_alone_decides() {
        for seed in 1..8 {
            let (t, site) = round(seed, [true; 3]);
            assert!(site.is_some(), "seed {seed} never chose");
            assert!(t < 240.0, "seed {seed} took {t}");
        }
    }
}
