//! The plates that aren't goats, on their three runners. Nearest the screen, sharp and black: the argan's
//! trunk, limbs and thorny twigs, the fruit (windows of gel), the near ground, its stones and tufts, the
//! seedlings and the spat stones. On the middle runner, grey: the crown's leaves (so a goat reads against
//! them), a rise of ground, a smaller argan and the herder with his staff. On the far runner, palest and
//! softest: the walls and towers of Essaouira on the coast and the far trees. The sky and the sea are
//! painted on the glass (`screen.wgsl`).

use crate::figure::View;
use crate::herd::Herd;
use crate::rng::Rng;
use crate::tree::Tree;
use crate::zinc::{Plane, Zinc};

/// How soft each runner's shadow is, in points (the flame's width, seen from nearer the lamp).
pub const FEATHER: [f32; 3] = [0.9, 3.0, 6.5];

/// The leaves, cut once: a ragged clump of small leaves at each outer node.
pub struct Crown {
    /// node, then the outline about it (m)
    clumps: Vec<(usize, Vec<[f64; 2]>)>,
    /// twigs at the tips: from the node, a direction and length (m), and thorn sides
    twigs: Vec<(usize, [f64; 2])>,
    /// the far plane's and middle runner's outlines (m), fixed
    pub far: Vec<Vec<[f64; 2]>>,
    pub mid: Vec<Vec<[f64; 2]>>,
    stones: Vec<[f64; 3]>,
}

fn blob(r: &mut Rng, c: [f64; 2], rad: [f64; 2], n: usize, jag: f64) -> Vec<[f64; 2]> {
    let ph = r.unit() * 6.0;
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let wob = 0.8 + 0.13 * (a * 3.0 + ph).sin() + 0.09 * (a * 7.0 + ph * 2.0).sin();
            // the leaves at the edge: soft, rounded lobes, as tin snips cut them
            let leaf = 1.0
                + jag * (0.5 + 0.5 * (a * 11.0 + ph * 3.0).sin())
                + 0.4 * jag * (a * 17.0 + ph).sin();
            let k = wob * leaf;
            [c[0] + rad[0] * k * a.cos(), c[1] + rad[1] * k * a.sin()]
        })
        .collect()
}

impl Crown {
    pub fn new(tree: &Tree) -> Crown {
        let mut r = Rng::new(77);
        let mut clumps = Vec::new();
        let mut twigs = Vec::new();
        for (i, n) in tree.nodes.iter().enumerate() {
            if n.out > 0.4 {
                let big = if n.tip { 0.62 } else { 0.48 };
                let off = [r.signed() * 0.15, 0.1 + r.unit() * 0.15];
                let rad = [big * r.range(0.85, 1.2), big * r.range(0.5, 0.7)];
                clumps.push((i, blob(&mut r, off, rad, 72, 0.07)));
            }
            if n.tip {
                for _ in 0..2 {
                    let a: f64 = r.range(-1.6, 1.6);
                    let l = r.range(0.2, 0.4);
                    twigs.push((i, [a.sin() * l, a.cos() * l * 0.7 - 0.1]));
                }
            }
        }
        let stones = (0..14)
            .map(|_| [r.range(-3.0, 3.0), r.range(0.03, 0.09), r.range(0.6, 1.4)])
            .collect();
        Crown {
            clumps,
            twigs,
            far: far_plates(&mut r),
            mid: mid_plates(&mut r),
            stones,
        }
    }

    /// Everything behind the goats.
    pub fn draw_back(&self, z: &mut Zinc, v: &View, tree: &Tree, herd: &Herd, t: f64, ppp: f32) {
        let px = |p: &[f64; 2]| v.px(*p);
        for plate in &self.far {
            let pts: Vec<[f32; 2]> = plate.iter().map(px).collect();
            z.plate(&pts, Plane::Far, FEATHER[2] * ppp, 1.0);
        }
        for plate in &self.mid {
            let pts: Vec<[f32; 2]> = plate.iter().map(px).collect();
            z.plate(&pts, Plane::Mid, FEATHER[1] * ppp, 1.0);
        }
        herder(z, v, t, ppp);
        // the leaves, on the middle runner so the goats show black against them
        for (n, outline) in &self.clumps {
            let c = tree.at(*n);
            let pts: Vec<[f32; 2]> = outline
                .iter()
                .map(|o| v.px([c[0] + o[0], c[1] + o[1]]))
                .collect();
            z.plate(&pts, Plane::Mid, FEATHER[1] * ppp, 0.9);
        }
        self.draw_wood(z, v, tree, ppp);
        self.draw_ground(z, v, herd, t, ppp);
    }

    fn draw_wood(&self, z: &mut Zinc, v: &View, tree: &Tree, ppp: f32) {
        let f = FEATHER[0] * ppp;
        let s = v.s as f32;
        for (i, n) in tree.nodes.iter().enumerate() {
            let Some(p) = n.parent else { continue };
            let (a, b) = (tree.at(p), tree.at(i));
            let wa = tree.nodes[p].w as f32 * s;
            let wb = n.w as f32 * s;
            z.strip(v.px(a), v.px(b), wa, wb, Plane::Near, f);
            z.disc(v.px(b), wb * 0.5, Plane::Near, f);
        }
        // the trunk's foot flares into its roots
        let foot = [
            [-0.62, -0.02],
            [-0.42, 0.04],
            [-0.3, 0.14],
            [-0.24, 0.32],
            [-0.22, 0.55],
            [0.27, 0.55],
            [0.3, 0.3],
            [0.4, 0.13],
            [0.56, 0.04],
            [0.78, -0.02],
            [0.78, -0.1],
            [-0.62, -0.1],
        ];
        let pts: Vec<[f32; 2]> = foot.iter().map(|p| v.px(*p)).collect();
        z.plate(&pts, Plane::Near, f, 1.0);
        for (n, d) in &self.twigs {
            let a = tree.at(*n);
            let b = [a[0] + d[0], a[1] + d[1]];
            z.strip(v.px(a), v.px(b), 0.03 * s, 0.008 * s, Plane::Near, f);
            // a thorn, swept forward, as the argan's (spinosa) are
            {
                let q = [a[0] + d[0] * 0.5, a[1] + d[1] * 0.5];
                let side = if d[0] > 0.0 { 1.0 } else { -1.0 };
                let tip = [
                    q[0] + d[0] * 0.25 - d[1] * 0.18 * side,
                    q[1] + d[1] * 0.25 + d[0] * 0.18 * side,
                ];
                z.strip(v.px(q), v.px(tip), 0.012 * s, 0.002 * s, Plane::Near, f);
            }
        }
    }

    fn draw_ground(&self, z: &mut Zinc, v: &View, herd: &Herd, t: f64, ppp: f32) {
        let f = FEATHER[0] * ppp;
        let s = v.s as f32;
        let bottom = v.world([0.0, v.o[1] + 4000.0])[1];
        let mut g = Vec::with_capacity(64);
        let (x0, x1) = (
            v.world([-50.0, 0.0])[0],
            v.world([v.o[0] * 2.0 + 50.0, 0.0])[0],
        );
        let n = 40;
        for i in 0..=n {
            let x = x0 + (x1 - x0) * i as f64 / n as f64;
            let y = 0.03 * (x * 2.1).sin() + 0.02 * (x * 5.3 + 1.0).sin() - 0.03;
            g.push(v.px([x, y]));
        }
        g.push(v.px([x1, bottom]));
        g.push(v.px([x0, bottom]));
        z.plate(&g, Plane::Near, f, 1.0);
        for st in &self.stones {
            let c = v.px([st[0], 0.0]);
            let w = st[1] as f32 * s * st[2] as f32;
            let h = st[1] as f32 * s;
            let pts = [
                [c[0] - w, c[1] + 2.0],
                [c[0] - w * 0.6, c[1] - h * 0.8],
                [c[0] + w * 0.3, c[1] - h],
                [c[0] + w, c[1] + 2.0],
            ];
            z.plate(&pts, Plane::Near, f, 1.0);
        }
        // tufts: dry stubs on bare ground; when the rains come, grass
        let mut x = x0 + 0.1;
        let mut k = 0u64;
        while x < x1 {
            k += 1;
            let h = 0.05 + herd.grass * (0.18 + 0.1 * ((k * 7919) % 13) as f64 / 13.0);
            let sway = 0.04 * herd.grass * (t * 1.3 + x).sin();
            for b in [-1.0, 0.0, 1.0] {
                let base = [x + b * 0.03, -0.01];
                let tip = [x + b * 0.06 + sway, h * (1.0 - 0.25 * b * b)];
                z.strip(v.px(base), v.px(tip), 0.025 * s, 0.003 * s, Plane::Near, f);
            }
            x += 0.23 + 0.11 * ((k * 31) % 5) as f64 / 5.0;
        }
        for sd in &herd.seedlings {
            seedling(z, v, sd.x, ((herd.t - sd.born) / 30.0).clamp(0.05, 1.0), f);
        }
        for d in &herd.nuts {
            z.disc(v.px(d.p), 0.035 * s, Plane::Near, f);
        }
    }

    /// The fruit: ripe argan fruit as windows of yellow gel in zinc rims, on the tree and fallen.
    pub fn draw_fruit(&self, z: &mut Zinc, v: &View, tree: &Tree, herd: &Herd, ppp: f32) {
        let f = FEATHER[0] * ppp;
        let s = v.s as f32;
        for fr in &herd.fruit {
            let p = herd.fruit_pos(tree, fr);
            let stem = tree.at(fr.node);
            let r = 0.05 * s * (fr.ripe as f32).sqrt();
            // a short stalk from the twig toward the fruit
            let k = 0.35;
            let st = [p[0] + (stem[0] - p[0]) * k * 0.4, p[1] + 0.07];
            z.strip(v.px(st), v.px(p), 0.012 * s, 0.012 * s, Plane::Near, f);
            fruit(z, v.px(p), r, f);
        }
        for d in &herd.drops {
            fruit(z, v.px([d.p[0], d.p[1] + 0.05]), 0.05 * s, f);
        }
    }
}

fn fruit(z: &mut Zinc, c: [f32; 2], r: f32, f: f32) {
    if r < 0.5 {
        return;
    }
    // an olive's shape, a little longer than wide
    let mut rim = [[0.0f32; 2]; 14];
    let mut gel = [[0.0f32; 2]; 14];
    for i in 0..14 {
        let a = i as f32 / 14.0 * std::f32::consts::TAU;
        rim[i] = [c[0] + r * 1.15 * a.cos(), c[1] + r * 1.4 * a.sin()];
        gel[i] = [c[0] + r * 0.72 * a.cos(), c[1] + r * 0.98 * a.sin()];
    }
    z.plate(&rim, Plane::Near, f, 1.0);
    z.plate(&gel, Plane::Gel, f * 0.8, 1.0);
}

fn seedling(z: &mut Zinc, v: &View, x: f64, grown: f64, f: f32) {
    let s = v.s as f32;
    let h = 0.45 * grown;
    let top = [x, h];
    z.strip(
        v.px([x, 0.0]),
        v.px(top),
        0.03 * s,
        0.012 * s,
        Plane::Near,
        f,
    );
    let pairs = (1.0 + grown * 4.0) as usize;
    for k in 0..pairs {
        let y = h * (0.35 + 0.65 * (k + 1) as f64 / (pairs + 1) as f64);
        for side in [-1.0, 1.0] {
            let c = [x + side * 0.06 * grown.sqrt(), y + 0.02];
            let tip = [x + side * 0.13 * grown.sqrt(), y + 0.07];
            let pts = [
                v.px([x, y]),
                v.px(c),
                v.px(tip),
                v.px([x + side * 0.03, y + 0.06]),
            ];
            z.plate(&pts, Plane::Near, f, 1.0);
        }
    }
}

/// The herder on the middle runner: a hooded djellaba and a staff, still but for his breath and his staff.
fn herder(z: &mut Zinc, v: &View, t: f64, ppp: f32) {
    let f = FEATHER[1] * ppp;
    let (x, y, h) = (-1.75, 0.45, 1.7);
    let b = 0.01 * (t * 1.6).sin();
    let body = [
        [-0.22, 0.0],
        [-0.2, 0.45],
        [-0.17, 0.72],
        [-0.12, 0.84],
        [-0.075, 0.95 + b],
        [-0.03, 1.0 + b],
        [0.04, 0.99 + b],
        [0.08, 0.93 + b],
        [0.085, 0.84],
        [0.15, 0.74],
        [0.2, 0.48],
        [0.23, 0.0],
    ];
    let pts: Vec<[f32; 2]> = body
        .iter()
        .map(|p| v.px([x + p[0] * h, y + p[1] * h]))
        .collect();
    z.plate(&pts, Plane::Mid, f, 1.0);
    let lean = 0.04 * (t * 0.4).sin();
    let top = [x + (0.32 + lean) * h, y + 1.12 * h];
    let s = v.s as f32;
    z.strip(
        v.px([x + 0.26 * h, y]),
        v.px(top),
        0.03 * s,
        0.025 * s,
        Plane::Mid,
        f,
    );
    z.strip(
        v.px([x + 0.08 * h, y + 0.7 * h]),
        v.px([x + (0.28 + lean) * h, y + 0.78 * h]),
        0.07 * s,
        0.05 * s,
        Plane::Mid,
        f,
    );
}

/// The far runner: the coast's low hills, Essaouira's ramparts and squared towers, and far trees.
fn far_plates(r: &mut Rng) -> Vec<Vec<[f64; 2]>> {
    let mut out = Vec::new();
    // the hills inland, to the right
    let mut hills = Vec::new();
    for i in 0..=24 {
        let x = -0.6 + 4.2 * i as f64 / 24.0;
        let y = 0.85 + 0.14 * (x * 1.3 + 0.5).sin() + 0.05 * (x * 3.7).sin();
        hills.push([x, y]);
    }
    hills.extend([[3.6, -0.5], [-0.6, -0.5]]);
    out.push(hills);
    // the town on the shore, to the left: a rampart with crenels, a squared tower or two, houses
    let mut town = vec![[-3.6, -0.5], [-3.6, 1.14]];
    let mut x = -3.6;
    while x < -0.4 {
        let top = if (-2.45..-2.2).contains(&x) {
            1.62
        } else if (-1.25..-1.05).contains(&x) {
            1.44
        } else if (-3.2..-2.6).contains(&x) {
            1.26 + 0.06 * r.unit()
        } else {
            1.14
        };
        town.extend([
            [x, top],
            [x, top + 0.05],
            [x + 0.07, top + 0.05],
            [x + 0.07, top],
        ]);
        x += 0.14;
    }
    town.extend([[-0.4, 1.0], [-0.3, 0.88], [-0.3, -0.5]]);
    out.push(town);
    for &(tx, th) in &[(0.7, 0.42), (1.9, 0.36), (2.8, 0.45)] {
        let base = 0.85 + 0.14 * (tx * 1.3 + 0.5_f64).sin();
        out.push(blob(
            r,
            [tx, base + th * 0.75],
            [th * 0.9, th * 0.45],
            24,
            0.05,
        ));
        out.push(vec![
            [tx - 0.03, base],
            [tx + 0.03, base],
            [tx + 0.02, base + th * 0.6],
            [tx - 0.02, base + th * 0.6],
        ]);
    }
    out
}

/// The middle runner: a rise of ground and a smaller argan out on it.
fn mid_plates(r: &mut Rng) -> Vec<Vec<[f64; 2]>> {
    let mut out = Vec::new();
    let mut rise = Vec::new();
    for i in 0..=30 {
        let x = -3.6 + 7.2 * i as f64 / 30.0;
        let y = 0.45 + 0.12 * (x * 0.9 - 0.4).sin() + 0.04 * (x * 2.9).sin();
        rise.push([x, y]);
    }
    rise.extend([[3.6, -0.3], [-3.6, -0.3]]);
    out.push(rise);
    let (tx, ty) = (2.35, 0.5);
    out.push(blob(r, [tx, ty + 1.05], [0.95, 0.5], 40, 0.08));
    out.push(vec![
        [tx - 0.1, ty],
        [tx + 0.12, ty],
        [tx + 0.08, ty + 0.85],
        [tx - 0.06, ty + 0.85],
    ]);
    out
}
