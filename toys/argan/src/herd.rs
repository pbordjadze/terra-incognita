//! The goats and what they eat. A goat on bare ground climbs: up the trunk in a leap, then branch to
//! branch in hops, out to where it stands against the sky, to the fruit; it stretches its neck for what
//! hangs above it, eats, and moves on. Full, it comes down, walks out onto the ground in front of the tree
//! (lower on the screen is nearer), lies and chews the cud, spitting out the stones as it does (Delibes
//! et al. 2017); a spat stone that lands well may come up as a seedling. With grass below, goats stay on
//! the ground and graze. The rules a reader can switch: `RULES`.

use crate::rng::Rng;
use crate::tree::{Tree, FORK};

pub const RULES: [&str; 3] = ["Bare ground below", "Fruit ripens", "Spit the stones"];
pub const BARE: usize = 0;
pub const RIPENS: usize = 1;
pub const SPIT: usize = 2;

/// The ground goats walk on, either side of the trunk (m).
pub const GROUND: (f64, f64) = (-2.1, 2.1);
/// Fruit hangs only where the screen shows it (m either side of the trunk).
pub(crate) const SEEN: f64 = 2.55;
const MAX_FRUIT: usize = 40;
const MAX_DROPS: usize = 24;
const MAX_NUTS: usize = 24;
pub(crate) const MAX_SEEDLINGS: usize = 6;
/// The ground in front of the tree where goats lie and graze: lower on the screen is nearer (m). Its
/// near edge keeps a standing goat's back well below the ground's edge, on the earth in front of the trunk.
pub const FIELD: (f64, f64) = (-2.0, -0.9);
/// A leap's reach between branches (m).
pub(crate) const REACH: f64 = 1.35;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Ground,
    Node(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Walk(f64),
    Node(usize),
    Down(f64),
    /// eat the fruit with this id, pick up the fallen one with this id
    Eat(u32),
    Pick(u32),
    Lie,
    Graze,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Stand {
        until: f64,
    },
    Walk {
        to: f64,
    },
    Hop {
        from: [f64; 2],
        to: At,
        x: f64,
        t: f64,
        dur: f64,
    },
    Browse {
        fruit: u32,
        until: f64,
    },
    Pick {
        drop: u32,
        until: f64,
    },
    Leaves {
        node: usize,
        until: f64,
    },
    Lie {
        until: f64,
        spit: f64,
    },
    Graze {
        until: f64,
    },
}

#[derive(Clone, Debug)]
pub struct Goat {
    pub at: At,
    /// where its hooves are (m)
    pub pos: [f64; 2],
    /// how near it walks on the ground (m, 0 at the trunk's foot, below it nearer)
    pub lane: f64,
    pub act: Act,
    pub route: Vec<Step>,
    pub face: f64,
    pub size: f64,
    pub horns: u8,
    pub fed: u32,
    /// how many fruit fill this goat (each its own)
    pub full: u32,
    /// stones still to spit
    pub stones: u32,
    /// when it last bleated and last spat a stone, and its gait's phase
    pub bleat: f64,
    pub spat: f64,
    pub gait: f64,
    /// where its head is reaching (m), if anywhere
    pub reach: Option<[f64; 2]>,
    pub rng: Rng,
}

#[derive(Clone, Copy, Debug)]
pub struct Fruit {
    pub id: u32,
    pub node: usize,
    pub off: [f64; 2],
    /// grows in from 0 to 1
    pub ripe: f64,
    pub claimed: bool,
}

/// A fruit on the ground (shaken down), or a stone in flight or landed.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub id: u32,
    pub p: [f64; 2],
    pub v: [f64; 2],
    /// the ground it lands on (m)
    pub floor: f64,
    pub landed: Option<f64>,
    pub claimed: bool,
}

/// A leaf shaken loose, fluttering down: where, its drift, its flutter's phase, when it landed.
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub p: [f64; 2],
    pub vx: f64,
    pub ph: f64,
    pub floor: f64,
    pub landed: Option<f64>,
}

const MAX_LEAVES: usize = 90;

#[derive(Clone, Copy, Debug)]
pub struct Seedling {
    pub x: f64,
    pub y: f64,
    pub born: f64,
}

/// What happened this step, for the sound.
#[derive(Clone, Copy, Debug)]
pub enum Ev {
    Land {
        x: f64,
        y: f64,
        big: f64,
    },
    Bite {
        x: f64,
    },
    Spit {
        x: f64,
    },
    Ripen {
        x: f64,
        y: f64,
        n: u32,
    },
    Bleat {
        x: f64,
        kid: bool,
    },
    Sprout {
        x: f64,
    },
    /// a fruit hitting the ground
    Thud {
        x: f64,
    },
}

pub struct Herd {
    pub goats: Vec<Goat>,
    pub fruit: Vec<Fruit>,
    pub drops: Vec<Fall>,
    pub nuts: Vec<Fall>,
    pub seedlings: Vec<Seedling>,
    pub leaves: Vec<Leaf>,
    pub on: [bool; 3],
    /// grass below, grown from 0 to 1 when the ground isn't bare
    pub grass: f64,
    pub events: Vec<Ev>,
    pub t: f64,
    pub(crate) rng: Rng,
    next_fruit: f64,
    ids: u32,
    pub(crate) scratch: Vec<usize>,
    /// the open perches, where a goat shows against the sky
    pub(crate) perch: Vec<usize>,
}

impl Herd {
    pub fn new(tree: &Tree) -> Herd {
        let rng = Rng::new(31);
        // seven goats: three billies with long horns, three does, a kid
        let kinds = [
            (0.86, 2u8),
            (0.8, 1),
            (0.84, 2),
            (0.78, 1),
            (0.88, 2),
            (0.56, 0),
            (0.8, 1),
        ];
        let goats = kinds
            .iter()
            .enumerate()
            .map(|(i, &(size, horns))| Goat {
                at: At::Ground,
                pos: [GROUND.0 + 5.0 * (i as f64 + 0.5) / 7.0, -1.0],
                lane: -1.0,
                act: Act::Stand { until: 0.0 },
                route: Vec::with_capacity(32),
                face: if i % 2 == 0 { 1.0 } else { -1.0 },
                size,
                horns,
                fed: 0,
                full: 6 + (i as u32 * 5) % 6,
                stones: 0,
                bleat: -10.0,
                spat: -10.0,
                gait: 0.3 * i as f64,
                reach: None,
                rng: Rng::new(100 + i as u64),
            })
            .collect();
        let mut h = Herd {
            goats,
            fruit: Vec::with_capacity(MAX_FRUIT),
            drops: Vec::with_capacity(MAX_DROPS),
            nuts: Vec::with_capacity(MAX_NUTS),
            // two of last year's stones already up
            seedlings: vec![
                Seedling {
                    x: -0.88,
                    y: -1.42,
                    born: -40.0,
                },
                Seedling {
                    x: 0.88,
                    y: -1.45,
                    born: -9.0,
                },
            ],
            leaves: Vec::with_capacity(MAX_LEAVES),
            on: [true; 3],
            grass: 0.0,
            events: Vec::with_capacity(64),
            t: 0.0,
            rng,
            next_fruit: 0.0,
            ids: 0,
            scratch: Vec::with_capacity(64),
            perch: Vec::new(),
        };
        h.perch = h.perches(tree);
        for _ in 0..18 {
            h.grow_fruit(tree, None, 1.0);
        }
        h.opening(tree);
        h
    }

    /// The opening: four up the tree, each on its own limb and out against the sky, apart; one lying
    /// chewing in front, a kid and a doe about the ground.
    fn opening(&mut self, tree: &Tree) {
        let h = self;
        let mut perches: Vec<usize> = Vec::with_capacity(4);
        for l in [0, 4, 1, 3] {
            let best = h
                .perch
                .iter()
                .copied()
                .filter(|&n| tree.nodes[n].limb == l)
                .filter(|&n| perches.iter().all(|&m| apart(tree.at(m), tree.at(n))))
                .min_by(|&a, &b| {
                    (tree.nodes[a].out - 0.65)
                        .abs()
                        .total_cmp(&(tree.nodes[b].out - 0.65).abs())
                });
            perches.extend(best);
        }
        for (i, g) in h.goats.iter_mut().enumerate() {
            if let Some(&n) = perches.get(i) {
                g.at = At::Node(n);
                g.pos = tree.at(n);
                if !tree.seat(n, g.face, g.size) {
                    g.face = -g.face;
                }
                g.act = Act::Stand {
                    until: 0.25 * i as f64,
                };
            } else if i == 6 {
                g.act = Act::Lie {
                    until: 30.0,
                    spit: 0.4,
                };
                g.stones = 5;
                g.pos = [0.0, -1.8];
                g.lane = -1.8;
                g.face = 1.0;
            } else if i == 5 {
                g.pos = [-1.75, -1.74];
                g.lane = -1.74;
            } else if i == 4 {
                g.pos = [-1.75, -0.58];
                g.lane = -0.58;
            }
        }
    }

    fn id(&mut self) -> u32 {
        self.ids = self.ids.wrapping_add(1);
        self.ids
    }

    /// The nodes a goat can stand on and be seen.
    fn perches(&self, tree: &Tree) -> Vec<usize> {
        (FORK..tree.nodes.len())
            .filter(|&i| {
                let n = &tree.nodes[i];
                n.rest[0].abs() < SEEN - 0.4
                    && tree.open[i]
                    && (tree.seat(i, 1.0, 0.88) || tree.seat(i, -1.0, 0.88))
            })
            .collect()
    }

    /// One new fruit on a twig's end near `near` (any, if none), already as ripe as `ripe`.
    pub fn grow_fruit(
        &mut self,
        tree: &Tree,
        near: Option<[f64; 2]>,
        ripe: f64,
    ) -> Option<[f64; 2]> {
        if self.fruit.len() >= MAX_FRUIT {
            return None;
        }
        let tips = tree.nodes.iter().enumerate().filter(|(i, n)| {
            n.tip && n.rest[0].abs() < SEEN && self.stand_near(tree, *i).is_some()
        });
        let node = match near {
            Some(p) => tips
                .min_by(|a, b| dist(a.1.rest, p).total_cmp(&dist(b.1.rest, p)))
                .map(|(i, _)| i),
            None => {
                let v: Vec<usize> = tips.map(|(i, _)| i).collect();
                (!v.is_empty()).then(|| v[(self.rng.bits() % v.len() as u64) as usize])
            }
        }?;
        let off = [self.rng.signed() * 0.25, self.rng.range(-0.12, 0.22)];
        let id = self.id();
        self.fruit.push(Fruit {
            id,
            node,
            off,
            ripe,
            claimed: false,
        });
        let p = tree.at(node);
        Some([p[0] + off[0], p[1] + off[1]])
    }

    pub fn fruit_pos(&self, tree: &Tree, f: &Fruit) -> [f64; 2] {
        let p = tree.at(f.node);
        [p[0] + f.off[0], p[1] + f.off[1]]
    }

    fn fruit_index(&self, id: u32) -> Option<usize> {
        self.fruit.iter().position(|f| f.id == id)
    }

    /// A finger on the tree at `p` (m): the twig nearest ripens a handful, and the nearest goats come.
    pub fn ripen(&mut self, tree: &Tree, p: [f64; 2]) {
        let mut n = 0;
        let mut at = p;
        for _ in 0..5 {
            if self.fruit.len() >= MAX_FRUIT {
                // the oldest fruit no goat is after makes room
                if let Some(i) = self.fruit.iter().position(|f| !f.claimed) {
                    self.fruit.remove(i);
                }
            }
            if let Some(q) = self.grow_fruit(tree, Some(p), 0.0) {
                at = q;
                n += 1;
            }
        }
        self.events.push(Ev::Ripen {
            x: at[0],
            y: at[1],
            n,
        });
        // the two nearest goats free to come, come
        let mut near: Vec<(f64, usize)> = self
            .goats
            .iter()
            .enumerate()
            .filter(|(_, g)| !matches!(g.act, Act::Lie { .. } | Act::Hop { .. }))
            .map(|(i, g)| (dist(g.pos, at), i))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let t = self.t;
        for &(_, i) in near.iter().take(2) {
            self.release(i);
            let g = &mut self.goats[i];
            g.fed = g.fed.min(2);
            g.act = Act::Stand { until: t + 0.15 };
        }
    }

    /// Lets go of whatever goat `i` was after, and its route.
    pub fn release(&mut self, i: usize) {
        let mut ids = [None, None];
        let g = &mut self.goats[i];
        match g.act {
            Act::Browse { fruit, .. } => ids[0] = Some(fruit),
            Act::Pick { drop, .. } => ids[1] = Some(drop),
            _ => {}
        }
        for s in &g.route {
            match *s {
                Step::Eat(id) => ids[0] = Some(id),
                Step::Pick(id) => ids[1] = Some(id),
                _ => {}
            }
        }
        g.route.clear();
        g.reach = None;
        if matches!(
            g.act,
            Act::Browse { .. } | Act::Pick { .. } | Act::Leaves { .. } | Act::Graze { .. }
        ) {
            g.act = Act::Stand { until: 0.0 };
        }
        for f in self.fruit.iter_mut().filter(|f| Some(f.id) == ids[0]) {
            f.claimed = false;
        }
        for d in self.drops.iter_mut().filter(|d| Some(d.id) == ids[1]) {
            d.claimed = false;
        }
    }

    /// A shake of the tree (`hard` about 1 for a good one) drops ripe fruit.
    pub fn shaken(&mut self, tree: &Tree, hard: f64) {
        // leaves shaken loose from the crown
        let n = (hard * 7.0) as usize;
        for _ in 0..n {
            if self.leaves.len() >= MAX_LEAVES {
                self.leaves.remove(0);
            }
            let k = (self.rng.bits() % tree.nodes.len() as u64) as usize;
            if tree.nodes[k].out < 0.45 || tree.nodes[k].rest[0].abs() > SEEN {
                continue;
            }
            let p = tree.at(k);
            let leaf = Leaf {
                p: [
                    p[0] + self.rng.signed() * 0.3,
                    p[1] - self.rng.range(0.0, 0.2),
                ],
                vx: self.rng.signed() * 0.5,
                ph: self.rng.unit() * 6.3,
                floor: self.rng.range(FIELD.0, 0.0),
                landed: None,
            };
            self.leaves.push(leaf);
        }
        let mut i = 0;
        while i < self.fruit.len() {
            let f = self.fruit[i];
            if !f.claimed && f.ripe > 0.8 && self.rng.unit() < 0.3 * hard.min(2.0) {
                let p = self.fruit_pos(tree, &f);
                self.fruit.remove(i);
                if self.drops.len() < MAX_DROPS {
                    let v = [self.rng.signed() * 0.7, self.rng.range(-0.2, 0.8)];
                    let floor = self.rng.range(FIELD.0, FIELD.1);
                    let id = self.id();
                    self.drops.push(Fall {
                        id,
                        p,
                        v,
                        floor,
                        landed: None,
                        claimed: false,
                    });
                }
            } else {
                i += 1;
            }
        }
    }

    pub fn run(&mut self, tree: &Tree, dt: f64) {
        self.t += dt;
        let target = if self.on[BARE] { 0.0 } else { 1.0 };
        self.grass += (target - self.grass) * (dt / 1.2).min(1.0);
        self.tend_fruit(tree, dt);
        self.fall(dt);
        self.flutter(dt);
        for i in 0..self.goats.len() {
            self.step_goat(tree, i, dt);
        }
        self.sprout();
    }

    fn tend_fruit(&mut self, tree: &Tree, dt: f64) {
        for f in &mut self.fruit {
            f.ripe = (f.ripe + dt / 0.6).min(1.0);
        }
        if self.t < self.next_fruit {
            return;
        }
        if self.on[RIPENS] {
            self.next_fruit = self.t + self.rng.range(0.6, 1.3);
            if self.fruit.len() < 22 {
                self.grow_fruit(tree, None, 0.0);
            }
        } else {
            // nothing new ripens, and what is left dries and falls
            self.next_fruit = self.t + 0.22;
            if let Some(i) = self.fruit.iter().position(|f| !f.claimed) {
                let f = self.fruit.remove(i);
                let p = self.fruit_pos(tree, &f);
                if self.drops.len() < MAX_DROPS {
                    let floor = self.rng.range(FIELD.0, FIELD.1);
                    let id = self.id();
                    self.drops.push(Fall {
                        id,
                        p,
                        v: [0.0, 0.0],
                        floor,
                        landed: None,
                        claimed: false,
                    });
                }
            }
        }
    }

    /// The goat a finger at `p` (m) is on, if any.
    pub fn goat_at(&self, p: [f64; 2]) -> Option<usize> {
        self.goats
            .iter()
            .enumerate()
            .map(|(i, g)| (dist([g.pos[0], g.pos[1] + 0.5 * g.size], p) / g.size, i))
            .filter(|&(d, _)| d < 0.6)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    pub fn bleat(&mut self, i: usize) {
        if let Some(g) = self.goats.get_mut(i) {
            if self.t - g.bleat > 0.6 {
                g.bleat = self.t;
                self.events.push(Ev::Bleat {
                    x: g.pos[0],
                    kid: g.size < 0.8,
                });
            }
        }
    }

    fn step_goat(&mut self, tree: &Tree, i: usize, dt: f64) {
        let t = self.t;
        // a goat's feet stay on its branch as the branch sways
        if let At::Node(n) = self.goats[i].at {
            if !matches!(self.goats[i].act, Act::Hop { .. }) {
                self.goats[i].pos = tree.at(n);
            }
        }
        if t - self.goats[i].bleat > 12.0 && self.goats[i].rng.unit() < dt * 0.025 {
            self.bleat(i);
        }
        match self.goats[i].act {
            Act::Stand { until } => {
                if t >= until {
                    self.next(tree, i);
                }
            }
            Act::Walk { to } => self.walk(tree, i, to, dt),
            Act::Hop {
                from,
                to,
                x,
                t: t0,
                dur,
            } => self.hop(tree, i, (from, to, x), t0, dur),
            Act::Browse { fruit, until } => self.browse(tree, i, fruit, until),
            Act::Pick { drop, until } => self.pick(i, drop, until),
            Act::Leaves { node, until } => {
                let p = tree.at(node);
                let g = &mut self.goats[i];
                g.reach = Some([p[0] + g.face * 0.3, p[1] + 0.3]);
                if t >= until {
                    g.reach = None;
                    g.act = Act::Stand { until: t + 0.4 };
                }
            }
            Act::Lie { until, spit } => self.lie(i, until, spit),
            Act::Graze { until } => {
                let g = &mut self.goats[i];
                g.reach = Some([g.pos[0] + g.face * 0.6 * g.size, g.pos[1] + 0.04]);
                if t >= until || self.grass < 0.3 {
                    g.reach = None;
                    g.act = Act::Stand { until: t + 0.3 };
                }
            }
        }
    }

    /// A walk on the ground: across to `to`, and nearer or farther to its lane as it goes.
    fn walk(&mut self, tree: &Tree, i: usize, to: f64, dt: f64) {
        let g = &mut self.goats[i];
        let d = to - g.pos[0];
        let dy = g.lane - g.pos[1];
        let step = 1.1 * g.size.sqrt() * dt;
        if d.abs() > 1e-3 {
            g.face = d.signum();
        }
        g.gait += dt * 2.0 / g.size.sqrt();
        g.pos[1] += dy.clamp(-step, step);
        if d.abs() <= step {
            g.pos[0] = to;
            if dy.abs() <= step {
                g.act = Act::Stand { until: self.t };
                self.next(tree, i);
            }
        } else {
            g.pos[0] += step * d.signum();
        }
    }

    fn hop(&mut self, tree: &Tree, i: usize, leg: ([f64; 2], At, f64), t0: f64, dur: f64) {
        let (from, to, x) = leg;
        let t = self.t;
        let end = match to {
            At::Node(n) => tree.at(n),
            // a leap down lands by the trunk's foot; the goat walks out to its lane after
            At::Ground => [x, 0.0],
        };
        let k = ((t - t0) / dur).clamp(0.0, 1.0);
        let rise = (end[1] - from[1]).max(0.0) * 0.5 + 0.3;
        let g = &mut self.goats[i];
        g.pos = [
            from[0] + (end[0] - from[0]) * k,
            from[1] + (end[1] - from[1]) * k + 4.0 * rise * k * (1.0 - k),
        ];
        if k >= 1.0 {
            g.at = to;
            g.pos = end;
            let onward = matches!(g.route.first(), Some(Step::Node(_)));
            // on the way, straight on; arrived, it turns to stand the way the wood will take its hooves
            if let (At::Node(n), false) = (to, onward) {
                if !tree.seat(n, g.face, g.size) && tree.seat(n, -g.face, g.size) {
                    g.face = -g.face;
                }
            }
            let pause = if onward {
                g.rng.range(0.04, 0.12)
            } else {
                g.rng.range(0.15, 0.6)
            };
            g.act = Act::Stand { until: t + pause };
            self.events.push(Ev::Land {
                x: end[0],
                y: end[1],
                big: dist(from, end),
            });
        }
    }

    fn browse(&mut self, tree: &Tree, i: usize, id: u32, until: f64) {
        let t = self.t;
        let Some(k) = self.fruit_index(id) else {
            self.goats[i].reach = None;
            self.goats[i].act = Act::Stand { until: t };
            return;
        };
        let p = self.fruit_pos(tree, &self.fruit[k]);
        let g = &mut self.goats[i];
        g.reach = Some(p);
        let want = (p[0] - g.pos[0]).signum();
        // it turns to the fruit only where it can stand that way
        if (p[0] - g.pos[0]).abs() > 0.1 && want != g.face {
            let ok = match g.at {
                At::Node(n) => tree.seat(n, want, g.size),
                At::Ground => true,
            };
            if ok {
                g.face = want;
            }
        }
        if t >= until {
            g.reach = None;
            g.fed += 1;
            g.stones += 1;
            g.act = Act::Stand { until: t + 0.3 };
            let x = g.pos[0];
            self.fruit.remove(k);
            self.events.push(Ev::Bite { x });
        }
    }

    fn pick(&mut self, i: usize, id: u32, until: f64) {
        let t = self.t;
        let Some(k) = self.drops.iter().position(|d| d.id == id) else {
            self.goats[i].reach = None;
            self.goats[i].act = Act::Stand { until: t };
            return;
        };
        let p = self.drops[k].p;
        let g = &mut self.goats[i];
        g.reach = Some(p);
        if t >= until {
            g.reach = None;
            g.fed += 1;
            g.stones += 1;
            g.act = Act::Stand { until: t + 0.3 };
            let x = g.pos[0];
            self.drops.remove(k);
            self.events.push(Ev::Bite { x });
        }
    }

    fn lie(&mut self, i: usize, until: f64, spit: f64) {
        let t = self.t;
        let on = self.on[SPIT];
        let g = &mut self.goats[i];
        if on && t >= spit && g.stones > 0 {
            g.stones -= 1;
            g.spat = t;
            let mouth = [g.pos[0] + g.face * 0.62 * g.size, g.pos[1] + 0.4 * g.size];
            let v = [g.face * g.rng.range(1.2, 2.1), g.rng.range(1.3, 2.1)];
            let floor = (g.pos[1] + g.rng.signed() * 0.2).clamp(FIELD.0, FIELD.1);
            g.act = Act::Lie {
                until,
                spit: t + g.rng.range(1.6, 3.2),
            };
            if self.nuts.len() >= MAX_NUTS {
                self.nuts.remove(0);
            }
            let id = self.id();
            self.nuts.push(Fall {
                id,
                p: mouth,
                v,
                floor,
                landed: None,
                claimed: false,
            });
            self.events.push(Ev::Spit { x: mouth[0] });
        } else if t >= until {
            g.fed = 0;
            g.act = Act::Stand { until: t + 0.5 };
        }
    }
}

impl Goat {
    /// Where on the ground it is going: the last walk of its route, the walk it is on, or where it is.
    pub fn bound_x(&self) -> f64 {
        let queued = self.route.iter().rev().find_map(|s| match s {
            Step::Walk(x) => Some(*x),
            _ => None,
        });
        match (queued, self.act) {
            (Some(x), _) => x,
            (None, Act::Walk { to }) => to,
            _ => self.pos[0],
        }
    }
}

/// Two goats this far apart don't run together into one shadow.
pub fn apart(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() > 1.05 || (a[1] - b[1]).abs() > 0.85
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

#[cfg(test)]
#[path = "herd_tests.rs"]
mod herd_tests;
