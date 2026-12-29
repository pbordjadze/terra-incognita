//! One olive tree of a traditional grove near Jaén, in metres (x to the right, y up from the ground, z the
//! depth across the net under it: 0 its back edge, 1 its front): a gnarled trunk on two or three feet, a
//! crown of leaf masses that sway when the tree is shaken, and its olives hanging from them in clusters,
//! each as ripe as it is. A ripe olive's stalk holds it less (SOURCES.md: the pull an olive takes to come
//! off falls as it ripens), so a shake that brings the black ones down leaves the green ones on.

/// How many olives a tree carries here, and what they weigh in all (kg): about 30 kg is a fair crop for an
/// old tree of the traditional groves (chosen: SOURCES.md).
pub const OLIVES: usize = 240;
pub const CROP_KG: f32 = 30.0;

/// The crown's extent (m).
pub const CROWN_HALF: f32 = 2.1;
pub const CROWN_LOW: f32 = 1.5;
pub const CROWN_TOP: f32 = 5.2;

/// How ripe an olive is: green, turning (purple, the envero) or black.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ripe {
    Green = 0,
    Turning = 1,
    Black = 2,
}

/// The shaking (g) each ripeness takes to start letting go: a hand's shake is 1 to 3 g.
pub fn hold(r: Ripe) -> f32 {
    match r {
        Ripe::Black => 0.55,
        Ripe::Turning => 1.25,
        Ripe::Green => 2.25,
    }
}

/// The same hold for every olive, when the ripe don't let go first.
pub const HOLD_SAME: f32 = 0.75;

pub struct Rng(pub u64);

impl Rng {
    pub fn unit(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// A leaf mass of the crown: its centre and size (m), how far it swings for a given shake, its own phase.
#[derive(Clone, Copy, Debug)]
pub struct Mass {
    pub c: [f32; 2],
    pub r: f32,
    pub reach: f32,
    pub phase: f32,
    /// how dark its leaves are (the crown is lighter on top, where the sun is)
    pub shade: f32,
}

/// A limb: a stroke of the trunk or a branch, from `a` to `b`, `w` thick (m).
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub w: f32,
    /// how much of the crown's swing it takes (0 at the foot)
    pub give: [f32; 2],
}

/// Where an olive is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Tree,
    Falling,
    Net,
    Crate,
    Ground,
}

#[derive(Clone, Copy, Debug)]
pub struct Olive {
    /// where it hangs, at rest, and the mass it hangs from
    pub home: [f32; 2],
    pub mass: usize,
    pub ripe: Ripe,
    /// how much past its hold it takes (s of shaking) before it goes
    pub need: f32,
    pub hold: f32,
    pub stress: f32,
    pub at: At,
    /// x, height, depth across the net
    pub p: [f32; 3],
    pub v: [f32; 3],
    pub size: f32,
    pub turn: f32,
    /// let go in a player's round (the picker's olives are his: they count for no one)
    pub mine: bool,
}

pub struct Tree {
    pub masses: Vec<Mass>,
    pub limbs: Vec<Limb>,
    pub olives: Vec<Olive>,
    /// the crown's swing now (m, at a mass whose reach is 1) and its velocity
    pub sway: [f32; 2],
    pub sway_v: [f32; 2],
    pub clock: f32,
}

impl Tree {
    pub fn new(seed: u64) -> Tree {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let limbs = limbs(&mut r);
        let masses = crown(&mut r);
        let mut olives = Vec::with_capacity(OLIVES);
        // in clusters along the shoots: a handful at a time, on the outside of the masses
        while olives.len() < OLIVES {
            let m = (r.unit() * masses.len() as f32) as usize % masses.len();
            let mass = masses[m];
            let a = r.range(0.0, std::f32::consts::TAU);
            let d = mass.r * r.range(0.3, 0.95);
            let c = [
                mass.c[0] + d * a.cos() * 1.05,
                mass.c[1] + d * a.sin() * 0.75,
            ];
            let n = 2 + (r.unit() * 4.0) as usize;
            // the sunny outside of the crown ripens first
            let sun = ((c[1] - CROWN_LOW) / (CROWN_TOP - CROWN_LOW)).clamp(0.0, 1.0);
            for _ in 0..n.min(OLIVES - olives.len()) {
                let u = r.unit() + 0.25 * sun - 0.1;
                let ripe = if u > 0.58 {
                    Ripe::Black
                } else if u > 0.3 {
                    Ripe::Turning
                } else {
                    Ripe::Green
                };
                let home = [c[0] + r.range(-0.12, 0.12), c[1] + r.range(-0.12, 0.06)];
                olives.push(Olive {
                    home,
                    mass: m,
                    ripe,
                    need: r.range(0.08, 0.7),
                    hold: hold(ripe) * r.range(0.85, 1.2),
                    stress: 0.0,
                    at: At::Tree,
                    p: [home[0], home[1], r.range(0.15, 0.85)],
                    v: [0.0; 3],
                    size: r.range(0.85, 1.15),
                    turn: r.range(-0.6, 0.6),
                    mine: false,
                });
            }
        }
        Tree {
            masses,
            limbs,
            olives,
            sway: [0.0; 2],
            sway_v: [0.0; 2],
            clock: 0.0,
        }
    }

    /// How far mass `m` has swung from rest now (m).
    pub fn offset(&self, m: usize) -> [f32; 2] {
        let k = self.masses.get(m).map_or(0.0, |m| m.reach);
        let ph = self.masses.get(m).map_or(0.0, |m| m.phase);
        let wob = (self.clock * 7.0 + ph).sin() * 0.25;
        [
            (self.sway[0] * (1.0 + wob)) * k,
            (self.sway[1] + self.sway[0].abs() * wob * 0.3) * k,
        ]
    }

    /// The crown's swing, driven by a shake of `level` g (strokes about four a second) and a breeze.
    pub fn swing(&mut self, level: f32, dt: f32) {
        self.clock += dt;
        // a stiff old crown: about 2.5 Hz of its own, well damped, pushed at the hand's rhythm
        let w0 = std::f32::consts::TAU * 2.5;
        let push = (self.clock * std::f32::consts::TAU * 4.0).sin() * level * 0.09;
        let breeze = (self.clock * 0.7).sin() * 0.012 + (self.clock * 1.9).sin() * 0.006;
        let target = [push + breeze, push.abs() * -0.25];
        for i in 0..2 {
            let a = w0 * w0 * (target[i] - self.sway[i]) - 2.0 * 0.35 * w0 * self.sway_v[i];
            self.sway_v[i] += a * dt;
            self.sway[i] += self.sway_v[i] * dt;
            self.sway[i] = self.sway[i].clamp(-0.4, 0.4);
        }
    }

    /// Where an olive on the tree is now.
    pub fn hanging(&self, o: &Olive) -> [f32; 2] {
        let d = self.offset(o.mass);
        [o.home[0] + d[0], o.home[1] + d[1]]
    }

    pub fn left(&self) -> usize {
        self.olives.iter().filter(|o| o.at == At::Tree).count()
    }
}

/// The trunk: one short, thick, twisted bole, split low into two or three arms (the groves' "feet"), and
/// the branches fanning up from them into the crown.
fn limbs(r: &mut Rng) -> Vec<Limb> {
    let mut out = Vec::new();
    let mut p = [r.range(-0.05, 0.05), 0.0];
    let mut w = 0.52;
    for k in 0..3 {
        let q = [p[0] + r.range(-0.1, 0.1), p[1] + 0.28];
        let g = k as f32 / 8.0;
        out.push(Limb {
            a: p,
            b: q,
            w,
            give: [g * 0.1, (g + 0.12) * 0.1],
        });
        p = q;
        w *= 0.92;
    }
    let arms = 2 + usize::from(r.unit() > 0.45);
    for f in 0..arms {
        let u = f as f32 / (arms - 1) as f32 - 0.5;
        let mut a = [p[0] + u * 0.2, p[1]];
        let mut aw = w * 0.62;
        let lean = u * 1.1 + r.range(-0.12, 0.12);
        // each arm in knotted runs, bending outward
        for k in 0..3 {
            let q = [
                a[0] + lean * 0.42 + r.range(-0.1, 0.1),
                a[1] + 0.42 + r.range(0.0, 0.1),
            ];
            let g = 0.1 + k as f32 * 0.12;
            out.push(Limb {
                a,
                b: q,
                w: aw,
                give: [g, g + 0.12],
            });
            a = q;
            aw *= 0.85;
        }
        for b in 0..2 {
            let ang = lean * 0.7 + (b as f32 - 0.5) * 0.8 + r.range(-0.15, 0.15);
            let len = r.range(0.9, 1.5);
            let q = [a[0] + ang.sin() * len, a[1] + ang.cos() * len * 0.9];
            out.push(Limb {
                a,
                b: q,
                w: aw * 0.6,
                give: [0.45, 0.9],
            });
        }
    }
    out
}

/// The crown: a few big leaf masses over a low dome, wider than tall, as the groves prune them for the
/// pole: a low row of four, three over them, two on top.
fn crown(r: &mut Rng) -> Vec<Mass> {
    let mut out = Vec::new();
    let rows: [(f32, &[f32], f32); 3] = [
        (2.35, &[-1.5, -0.52, 0.5, 1.5], 0.78),
        (3.45, &[-1.0, 0.02, 1.02], 0.86),
        (4.4, &[-0.5, 0.56], 0.74),
    ];
    for (row, &(y, xs, rad)) in rows.iter().enumerate() {
        for &x in xs {
            let c = [x + r.range(-0.14, 0.14), y + r.range(-0.12, 0.12)];
            let h = (c[1] - CROWN_LOW) / (CROWN_TOP - CROWN_LOW);
            out.push(Mass {
                c,
                r: rad * r.range(0.82, 1.15),
                reach: 0.35 + 0.65 * h + 0.15 * x.abs(),
                phase: r.range(0.0, std::f32::consts::TAU),
                // the low front row in the deepest shade, the middle row behind it, the top in the sun
                shade: [0.75, 0.45, 0.1][row] + r.range(0.0, 0.15),
            });
        }
    }
    // painted from the back: the middle row, the top, then the low row in front
    let order = |m: &Mass| {
        if m.c[1] < 2.9 {
            2
        } else if m.c[1] > 4.0 {
            1
        } else {
            0
        }
    };
    out.sort_by_key(order);
    out
}
