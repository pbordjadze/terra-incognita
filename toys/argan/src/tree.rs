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
        Tree {
            open: open(&nodes),
            nodes,
            sway: [0.0; LIMBS],
            vel: [0.0; LIMBS],
            t: 0.0,
        }
    }

    /// Where node `i` is now, swayed (m).
    pub fn at(&self, i: usize) -> [f64; 2] {
        let n = &self.nodes[i.min(self.nodes.len() - 1)];
        let k = ((n.out - 0.15) / 0.85).clamp(0.0, 1.0);
        let s = self.sway[n.limb] * k * k;
        [n.rest[0] + s, n.rest[1] - 0.18 * s.abs() * k]
    }

    /// The tree's limbs on their springs, and the breeze.
    pub fn run(&mut self, dt: f64) {
        self.t += dt;
        for l in 0..LIMBS {
            let breeze = 0.035 * (self.t * (0.31 + 0.07 * l as f64) + l as f64 * 1.7).sin();
            let k = 26.0 + 4.0 * l as f64;
            let a = -k * (self.sway[l] - breeze) - 2.2 * self.vel[l];
            self.vel[l] += a * dt;
            self.sway[l] += self.vel[l] * dt;
            self.sway[l] = self.sway[l].clamp(-0.6, 0.6);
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

    /// The top of the wood under `x` near node `n` (m): the branches through `n` and its parent, raised by
    /// half their thickness; of those that span `x`, the one nearest `y`. Where a hoof stands.
    pub fn surface(&self, n: usize, x: f64, y: f64) -> Option<f64> {
        let n = n.min(self.nodes.len() - 1);
        let mut best: Option<(f64, f64)> = None;
        let mut seg = |a: usize, b: usize| {
            let (pa, pb) = (self.at(a), self.at(b));
            let (lo, hi) = (pa[0].min(pb[0]), pa[0].max(pb[0]));
            if hi - lo < 0.04 || x < lo - 0.03 || x > hi + 0.03 {
                return;
            }
            let k = ((x - pa[0]) / (pb[0] - pa[0])).clamp(0.0, 1.0);
            let w = self.nodes[a].w + (self.nodes[b].w - self.nodes[a].w) * k;
            let top = pa[1] + (pb[1] - pa[1]) * k + 0.42 * w;
            let d = (top - y).abs();
            if d < 0.5 && best.is_none_or(|b| d < b.0) {
                best = Some((d, top));
            }
        };
        if let Some(p) = self.nodes[n].parent {
            seg(p, n);
            if let Some(pp) = self.nodes[p].parent {
                seg(pp, p);
            }
        }
        for (c, node) in self.nodes.iter().enumerate() {
            if node.parent == Some(n) {
                seg(n, c);
            }
        }
        best.map(|b| b.1)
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
