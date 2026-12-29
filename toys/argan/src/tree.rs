//! The argan tree (Argania spinosa): a short twisted trunk forking low into a few long limbs that spread
//! wide, gnarled, their outer twigs thorny and drooping, the crown wider than the tree is tall. It is a
//! graph of nodes a goat can stand on, each with its parent towards the trunk: a goat's way from one to
//! another is up to where their branches meet and out again. Its limbs sway on springs when shaken.

use crate::rng::Rng;

#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// where it rests (m, the trunk's foot at the origin, y up)
    pub rest: [f64; 2],
    pub parent: Option<usize>,
    /// the branch's thickness here (m)
    pub w: f64,
    /// which limb it is on (its sway), and how far out along the tree (0 the foot, 1 a tip)
    pub limb: usize,
    pub out: f64,
    /// a twig's end, where the leaves and the fruit are
    pub tip: bool,
}

/// The fork: where the limbs leave the trunk (a goat's first leap from the ground lands here).
pub const FORK: usize = 2;
const LIMBS: usize = 5;

pub struct Tree {
    pub nodes: Vec<Node>,
    /// the nodes a goat can stand on with nothing of the crown above it: out against the sky
    pub open: Vec<bool>,
    /// each limb's sway (m at its tip) and its speed
    sway: [f64; LIMBS],
    vel: [f64; LIMBS],
    /// the breeze's own slow push
    t: f64,
    /// how far each node is borne down by the goats standing on it or beyond it (m), and how fast
    sag: Vec<f64>,
    sag_v: Vec<f64>,
    /// the weight on each node now (a goat's size), set each step
    pub load: Vec<f64>,
    want: Vec<f64>,
    mark: Vec<bool>,
    /// a finger holding the crown: where along it, and how far it has carried it (m)
    hold: Option<(f64, f64)>,
}

impl Tree {
    pub fn new(seed: u64) -> Tree {
        let mut r = Rng::new(seed);
        let mut nodes = vec![
            Node {
                rest: [0.0, 0.0],
                parent: None,
                w: 0.62,
                limb: 0,
                out: 0.0,
                tip: false,
            },
            Node {
                rest: [0.18, 0.75],
                parent: Some(0),
                w: 0.5,
                limb: 0,
                out: 0.08,
                tip: false,
            },
            Node {
                rest: [-0.05, 1.45],
                parent: Some(1),
                w: 0.44,
                limb: 0,
                out: 0.15,
                tip: false,
            },
        ];
        // the limbs: their angle from upright (rad) and length (m), spreading wide as an argan's do
        let limbs = [
            (-0.98, 3.5),
            (-0.48, 3.3),
            (0.05, 3.0),
            (0.55, 3.4),
            (1.0, 3.4),
        ];
        for (li, &(ang, len)) in limbs.iter().enumerate() {
            let a = ang + r.signed() * 0.08;
            branch(&mut nodes, &mut r, FORK, li, a, len, 0.2, 0.15, 0);
        }
        boughs(&mut nodes);
        let n = nodes.len();
        Tree {
            open: open(&nodes),
            nodes,
            sway: [0.0; LIMBS],
            vel: [0.0; LIMBS],
            t: 0.0,
            sag: vec![0.0; n],
            sag_v: vec![0.0; n],
            load: vec![0.0; n],
            want: vec![0.0; n],
            mark: vec![false; n],
            hold: None,
        }
    }

    /// Where node `i` is now, swayed (m).
    pub fn at(&self, i: usize) -> [f64; 2] {
        let n = &self.nodes[i.min(self.nodes.len() - 1)];
        let k = ((n.out - 0.15) / 0.85).clamp(0.0, 1.0);
        let s = self.sway[n.limb] * k * k;
        let sag = self.sag.get(i).copied().unwrap_or(0.0);
        [n.rest[0] + s, n.rest[1] - 0.18 * s.abs() * k - sag]
    }

    /// Bends the branches under the goats on them (`load`): a loaded node goes down most, the wood
    /// towards the trunk less, and what grows beyond it rides down with it; on springs, so a landing bounces.
    fn bend(&mut self, dt: f64) {
        self.want.iter_mut().for_each(|w| *w = 0.0);
        for l in 0..self.nodes.len() {
            let w = self.load[l];
            if w <= 0.0 {
                continue;
            }
            let nl = self.nodes[l];
            // thinner wood gives more
            let give = 0.04 * w * nl.out * nl.out * (0.08 / nl.w).min(1.5);
            let mut a = Some(l);
            while let Some(i) = a {
                let k = (self.nodes[i].out / nl.out.max(1e-3)).clamp(0.0, 1.0);
                self.want[i] += give * k * k;
                a = self.nodes[i].parent;
            }
            // beyond it: every node whose way to the trunk passes through `l` (parents come first)
            self.mark.iter_mut().for_each(|m| *m = false);
            self.mark[l] = true;
            for i in l + 1..self.nodes.len() {
                if let Some(p) = self.nodes[i].parent {
                    if self.mark[p] {
                        self.mark[i] = true;
                        self.want[i] += give;
                    }
                }
            }
        }
        for i in 0..self.nodes.len() {
            let a = -160.0 * (self.sag[i] - self.want[i].min(0.08)) - 9.0 * self.sag_v[i];
            self.sag_v[i] += a * dt;
            self.sag[i] += self.sag_v[i] * dt;
        }
    }

    /// A finger on the crown at `x` that has carried it `dx` (m) since it went down; `None` when it lets go.
    pub fn hold(&mut self, h: Option<(f64, f64)>) {
        self.hold = h;
    }

    /// The top of the wood under `x`, between `hi` and `lo` (m): the highest branch there that isn't
    /// too steep to stand on. Where a hoof goes.
    pub fn wood(&self, x: f64, hi: f64, lo: f64) -> Option<f64> {
        let mut best: Option<f64> = None;
        for (i, n) in self.nodes.iter().enumerate() {
            let Some(p) = n.parent else { continue };
            let (pa, pb) = (self.at(p), self.at(i));
            let dx = pb[0] - pa[0];
            if dx.abs() < 0.05 {
                continue;
            }
            let slope = (pb[1] - pa[1]) / dx;
            if slope.abs() > 1.1 {
                continue;
            }
            let k = (x - pa[0]) / dx;
            if !(0.0..=1.0).contains(&k) {
                continue;
            }
            let w = self.nodes[p].w + (n.w - self.nodes[p].w) * k;
            let top = pa[1] + (pb[1] - pa[1]) * k + 0.5 * w / (1.0 + slope * slope).sqrt();
            if top <= hi && top >= lo && best.is_none_or(|b| top > b) {
                best = Some(top);
            }
        }
        best
    }

    /// The tree's limbs on their springs, and the breeze.
    pub fn run(&mut self, dt: f64) {
        self.t += dt;
        self.bend(dt);
        for l in 0..LIMBS {
            let breeze = 0.035 * (self.t * (0.31 + 0.07 * l as f64) + l as f64 * 1.7).sin();
            let mut k = 26.0 + 4.0 * l as f64;
            let mut want = breeze;
            if let Some((x, dx)) = self.hold {
                // held, the limbs nearest the finger go with it, the rest some of the way
                let near = (-(self.limb_x(l) - x).powi(2) / 3.0).exp();
                want += (dx * (0.45 + 0.5 * near)).clamp(-0.7, 0.7);
                k = 70.0;
            }
            let a = -k * (self.sway[l] - want)
                - if self.hold.is_some() { 9.0 } else { 1.3 } * self.vel[l];
            self.vel[l] += a * dt;
            self.sway[l] += self.vel[l] * dt;
            self.sway[l] = self.sway[l].clamp(-0.8, 0.8);
            self.vel[l] = self.vel[l].clamp(-6.0, 6.0);
        }
    }

    /// A push on the limb nearest `x` (m/s at its tip); the others feel some of it.
    pub fn shake(&mut self, x: f64, v: f64) {
        for l in 0..LIMBS {
            let lx = self.limb_x(l);
            let near = (-(lx - x).powi(2) / 2.0).exp();
            self.vel[l] += v * (0.25 + 0.75 * near);
        }
    }

    /// How hard the tree is moving now (for the leaves' rustle).
    pub fn stir(&self) -> f64 {
        self.vel.iter().map(|v| v.abs()).sum::<f64>()
    }

    fn limb_x(&self, l: usize) -> f64 {
        let (mut sum, mut n) = (0.0, 0.0);
        for nd in self.nodes.iter().filter(|nd| nd.limb == l && nd.tip) {
            sum += nd.rest[0];
            n += 1.0;
        }
        if n > 0.0 {
            sum / n
        } else {
            0.0
        }
    }

    /// Whether a goat of size `s` facing `face` could stand at node `i` with wood under both its front
    /// and its hind hooves.
    pub fn seat(&self, i: usize, face: f64, s: f64) -> bool {
        let p = self.at(i);
        let find = |dx: f64| self.wood(p[0] + dx * s * face, p[1] + 0.3 * s, p[1] - 0.4 * s);
        // and near level: on a steep branch a goat stood up its slope reads as rearing
        match (find(0.24), find(-0.35)) {
            (Some(a), Some(b)) => {
                (a - b).abs() < 0.2 * s && find(0.2).is_some() && find(-0.38).is_some()
            }
            _ => false,
        }
    }

    /// The nodes from `a` to `b` along the branches, `a` left out and `b` last.
    pub fn path(&self, a: usize, b: usize, out: &mut Vec<usize>) {
        out.clear();
        let up = |mut i: usize| {
            let mut v = vec![i];
            while let Some(p) = self.nodes[i].parent {
                v.push(p);
                i = p;
            }
            v
        };
        let (ua, ub) = (up(a), up(b));
        // their meeting: the first of a's ancestors that is one of b's
        let meet = ua.iter().copied().find(|x| ub.contains(x)).unwrap_or(0);
        for &x in ua.iter().skip(1) {
            out.push(x);
            if x == meet {
                break;
            }
        }
        if a == meet {
            out.clear();
        }
        let down: Vec<usize> = ub.iter().copied().take_while(|&x| x != meet).collect();
        out.extend(down.iter().rev());
    }
}

/// Which nodes are open: out in the crown, with no other leafy node where a goat standing there would
/// have its body, so it shows against the sky and not against the leaves. (Goats stand on twigs; any
/// branch bears one.)
fn open(nodes: &[Node]) -> Vec<bool> {
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            n.out > 0.3
                && !nodes.iter().enumerate().any(|(j, m)| {
                    let (dx, dy) = (m.rest[0] - n.rest[0], m.rest[1] - n.rest[1]);
                    j != i && m.out > 0.35 && dx.abs() < 0.4 && dy > 0.3 && dy < 1.0
                })
        })
        .collect()
}

/// The crown's top is twigs reaching up, and nothing a goat could stand on; an argan's crown is flat on
/// top, its upper boughs level and grazed. So from a few of the top twigs a bough runs out level, gently
/// arched: a goat stands at its middle, hind hooves on one half and front hooves on the other.
fn boughs(nodes: &mut Vec<Node>) {
    let mut from: Vec<usize> = Vec::new();
    let mut order: Vec<usize> = (0..nodes.len())
        .filter(|&i| {
            let n = &nodes[i];
            n.out >= 0.8 && n.rest[1] > 3.4 && n.rest[0].abs() < 2.0
        })
        .collect();
    // the highest first
    order.sort_by(|&a, &b| nodes[b].rest[1].total_cmp(&nodes[a].rest[1]));
    for i in order {
        let p = nodes[i].rest;
        if from.len() < 6
            && from.iter().all(|&j| {
                let q = nodes[j].rest;
                (q[0] - p[0]).abs() > 0.95 || (q[1] - p[1]).abs() > 0.9
            })
        {
            from.push(i);
        }
    }
    for (k, &i) in from.iter().enumerate() {
        let n = nodes[i];
        let d = if n.rest[0].abs() > 0.3 {
            n.rest[0].signum()
        } else if k % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        nodes[i].w = nodes[i].w.max(0.055);
        nodes[i].tip = false;
        let c1 = [n.rest[0] + 0.45 * d, n.rest[1] + 0.05];
        let c2 = [c1[0] + 0.42 * d, c1[1] - 0.07];
        let at = nodes.len();
        nodes.push(Node {
            rest: c1,
            parent: Some(i),
            w: 0.048,
            limb: n.limb,
            out: n.out,
            tip: false,
        });
        nodes.push(Node {
            rest: c2,
            parent: Some(at),
            w: 0.035,
            limb: n.limb,
            out: n.out,
            tip: true,
        });
    }
}

/// Grows one branch from `from`: a few gnarled segments, side branches, and a drooping thorny tip.
#[allow(clippy::too_many_arguments)] // a recursive grower: each argument is the branch's own state
fn branch(
    nodes: &mut Vec<Node>,
    r: &mut Rng,
    from: usize,
    limb: usize,
    ang: f64,
    len: f64,
    w0: f64,
    out0: f64,
    depth: u32,
) {
    let segs = if depth == 0 { 5 } else { 3 };
    let step = len / segs as f64;
    let mut at = from;
    let mut a = ang;
    for s in 0..segs {
        let f = (s + 1) as f64 / segs as f64;
        // gnarled: each segment turns a little; out along the limb they droop under their own weight
        a += r.signed() * if depth == 0 { 0.4 } else { 0.32 };
        let droop = if a.abs() > 0.7 { 0.12 * f } else { 0.0 };
        let p = nodes[at].rest;
        let dir = [a.sin(), a.cos() - droop * 2.2];
        let mut q = [p[0] + dir[0] * step, p[1] + dir[1] * step];
        q[1] = q[1].clamp(1.0, 5.9);
        let w = (w0 * (1.0 - 0.75 * f)).max(0.035);
        let out = out0 + (1.0 - out0) * f * if depth == 0 { 0.8 } else { 1.0 };
        let tip = s + 1 == segs;
        nodes.push(Node {
            rest: q,
            parent: Some(at),
            w,
            limb,
            out,
            tip: tip || (depth > 0 && s + 2 == segs && r.unit() < 0.5),
        });
        at = nodes.len() - 1;
        if depth < 2 && s + 1 < segs && r.unit() < if depth == 0 { 0.85 } else { 0.5 } {
            let side = if r.unit() < 0.5 { -1.0 } else { 1.0 };
            let ba = a + side * r.range(0.45, 0.85);
            let bl = len * r.range(0.32, 0.5) * (1.0 - 0.2 * f);
            branch(nodes, r, at, limb, ba, bl, w * 0.8, out, depth + 1);
        }
    }
}
