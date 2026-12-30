//! The plates that aren't goats, on their three runners. Nearest the screen, sharp and black: the argan's
//! trunk, limbs and thorny twigs, the fruit (windows of gel), the ground's edge and the bank at the front,
//! stones and tufts, the seedlings and the spat stones. The crown's leaves are a plate of their own, cut
//! to the branches and riding with them, on the middle runner behind the wood and so grey. On the
//! middle runner, grey: a rise of ground. On the far runner, palest and softest: the walls and towers of
//! Essaouira and the far trees. The sky, the hazy plain and the bare earth in front of the tree are
//! painted on the glass (`screen.wgsl`).

use crate::figure::{View, GROUND_AT};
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
    /// stones on the earth: where (m), how big, how long for its height
    stones: Vec<[f64; 4]>,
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
            // a clump of small leaves about each leafy node, hanging a little below it, so the crown is
            // the branches' own and a goat on an open perch stands on top of it
            if n.out > 0.35 {
                let big = if n.tip { 1.15 } else { 1.0 };
                let off = [r.signed() * 0.05, -0.08];
                let rad = [
                    big * (0.34 + 0.2 * n.out) * r.range(0.9, 1.1),
                    big * (0.22 + 0.1 * n.out) * r.range(0.9, 1.1),
                ];
                clumps.push((i, blob(&mut r, off, rad, 64, 0.1)));
            }
            if n.tip {
                for _ in 0..2 {
                    let a: f64 = r.range(-1.6, 1.6);
                    let l = r.range(0.2, 0.4);
                    twigs.push((i, [a.sin() * l, a.cos() * l * 0.7 - 0.1]));
                }
            }
        }
        let stones = (0..16)
            .map(|_| {
                [
                    r.range(-3.0, 3.0),
                    r.range(-2.0, -0.05),
                    r.range(0.025, 0.07),
                    r.range(0.9, 1.6),
                ]
            })
            .collect();
        Crown {
            clumps,
            twigs,
            far: far_plates(&mut r),
            mid: mid_plates(),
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
        // the leaves: their own plate on a runner a little behind the wood, so grey and a little soft,
        // cut close and riding on the branches as they sway
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(64);
        for (n, outline) in &self.clumps {
            let c = tree.at(*n);
            pts.clear();
            pts.extend(outline.iter().map(|o| v.px([c[0] + o[0], c[1] + o[1]])));
            z.plate(&pts, Plane::Mid, FEATHER[1] * 0.7 * ppp, 1.0);
        }
        self.draw_wood(z, v, tree, ppp);
        self.draw_ground(z, v, herd, t, ppp);
    }

    fn draw_wood(&self, z: &mut Zinc, v: &View, tree: &Tree, ppp: f32) {
        let f = FEATHER[0] * ppp;
        let s = v.s as f32;
        for (i, n) in tree.nodes.iter().enumerate() {
            let Some(p) = n.parent else { continue };
            let (mut a, b) = (tree.at(p), tree.at(i));
            let mut wa = tree.nodes[p].w as f32 * s;
            if p == 0 {
                // the trunk starts inside its foot, so its slanted end never shows below the ground
                a = [a[0] + (b[0] - a[0]) * 0.2, a[1] + (b[1] - a[1]) * 0.2];
                wa += (n.w as f32 * s - wa) * 0.2;
            }
            let wb = n.w as f32 * s;
            z.strip(v.px(a), v.px(b), wa, wb, Plane::Near, f);
            z.disc(v.px(b), wb * 0.5, Plane::Near, f);
        }
        let pts = foot(tree).map(|p| v.px(p));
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
        let bottom = v.world([0.0, v.o[1] * 2.0 + 4000.0])[1];
        let low = v.world([0.0, v.o[1] / GROUND_AT])[1];
        let (x0, x1) = (
            v.world([-50.0, 0.0])[0],
            v.world([v.o[0] * 2.0 + 50.0, 0.0])[0],
        );
        // the ground's edge where the trunk stands, a thin dark line; the earth is painted below it
        let n = 40;
        let mut g = Vec::with_capacity(2 * n + 2);
        for i in 0..=n {
            let x = x0 + (x1 - x0) * i as f64 / n as f64;
            g.push(v.px([x, 0.02 * (x * 2.1).sin() + 0.015 * (x * 5.3 + 1.0).sin()]));
        }
        for i in (0..=n).rev() {
            let x = x0 + (x1 - x0) * i as f64 / n as f64;
            g.push(v.px([x, -0.05 - 0.02 * (x * 3.7).sin()]));
        }
        z.plate(&g, Plane::Near, f, 1.0);
        // the bank at the front, nearest of all
        g.clear();
        for i in 0..=n {
            let x = x0 + (x1 - x0) * i as f64 / n as f64;
            g.push(v.px([
                x,
                low + 0.3 + 0.08 * (x * 1.4 + 2.0).sin() + 0.04 * (x * 4.1).sin(),
            ]));
        }
        g.push(v.px([x1, bottom]));
        g.push(v.px([x0, bottom]));
        z.plate(&g, Plane::Near, f, 1.0);
        for st in &self.stones {
            let c = v.px([st[0], st[1]]);
            let h = st[2] as f32 * s;
            let w = h * st[3] as f32;
            let pts = [
                [c[0] - w, c[1]],
                [c[0] - w * 0.6, c[1] - h * 0.8],
                [c[0] + w * 0.3, c[1] - h],
                [c[0] + w, c[1]],
                [c[0] + w * 0.4, c[1] + h * 0.15],
            ];
            z.plate(&pts, Plane::Near, f, 1.0);
        }
        // tufts on the edge and the bank: dry stubs on bare ground; when the rains come, grass
        for (y0, k0) in [(-0.01, 0u64), (low + 0.3, 50)] {
            let mut x = x0 + 0.1;
            let mut k = k0;
            while x < x1 {
                k += 1;
                let y = if k0 == 0 {
                    y0
                } else {
                    y0 + 0.08 * (x * 1.4 + 2.0).sin() + 0.04 * (x * 4.1).sin() - 0.02
                };
                let h = 0.05 + herd.grass * (0.18 + 0.1 * ((k * 7919) % 13) as f64 / 13.0);
                tuft(z, v, [x, y], h, 0.04 * herd.grass * (t * 1.3 + x).sin(), f);
                x += 0.23 + 0.11 * ((k * 31) % 5) as f64 / 5.0;
            }
        }
        // after rain, grass across the earth in front too
        if herd.grass > 0.05 {
            for k in 0..28u64 {
                let x = -2.9 + 5.8 * ((k * 7919 + 13) % 97) as f64 / 97.0;
                let y = -0.1 - 1.9 * ((k * 104_729 + 5) % 89) as f64 / 89.0;
                let h = herd.grass * (0.1 + 0.06 * ((k * 31) % 7) as f64 / 7.0);
                tuft(z, v, [x, y], h, 0.03 * herd.grass * (t * 1.3 + x).sin(), f);
            }
        }
        for sd in &herd.seedlings {
            let grown = ((herd.t - sd.born) / 16.0).clamp(0.05, 1.0);
            seedling(z, v, [sd.x, sd.y], grown, f);
        }
        for d in &herd.nuts {
            z.disc(v.px(d.p), 0.03 * s, Plane::Near, f);
        }
    }

    /// The fruit: ripe argan fruit as windows of yellow gel in zinc rims, on the tree and fallen.
    pub fn draw_fruit(&self, z: &mut Zinc, v: &View, tree: &Tree, herd: &Herd, ppp: f32) {
        let f = FEATHER[0] * ppp;
        let s = v.s as f32;
        for fr in &herd.fruit {
            let p = herd.fruit_pos(tree, fr);
            let r = 0.028 * s * (fr.ripe as f32).sqrt();
            // a hair of a stalk, then the fruit: a small olive, a window of gel the light comes through
            z.strip(
                v.px([p[0], p[1] + 0.1]),
                v.px([p[0], p[1] + 0.02]),
                0.008 * s,
                0.006 * s,
                Plane::Near,
                f,
            );
            olive(z, v.px(p), r, Plane::Gel, f);
        }
        // leaves shaken loose, rocking as they fall
        for l in &herd.leaves {
            let a = if l.landed.is_some() {
                0.3
            } else {
                0.9 * l.ph.sin()
            };
            leaf(z, v.px(l.p), a as f32, 0.045 * s, 0.017 * s, f);
        }
        // fallen, it is a dark olive on the earth; still falling, the light is through it
        for d in &herd.drops {
            let plane = if d.landed.is_some() {
                Plane::Near
            } else {
                Plane::Gel
            };
            olive(z, v.px([d.p[0], d.p[1] + 0.03]), 0.028 * s, plane, f);
        }
    }
}

/// One small leaf at `c` (px), turned `a` (rad, screen's y down), `hl` long either side of `c` and `hw` wide.
fn leaf(z: &mut Zinc, c: [f32; 2], a: f32, hl: f32, hw: f32, f: f32) {
    let (sn, cs) = a.sin_cos();
    let pts = [
        [c[0] - cs * hl, c[1] - sn * hl],
        [
            c[0] - cs * hl * 0.3 - sn * hw,
            c[1] - sn * hl * 0.3 + cs * hw,
        ],
        [c[0] + cs * hl, c[1] + sn * hl],
        [
            c[0] - cs * hl * 0.3 + sn * hw,
            c[1] - sn * hl * 0.3 - cs * hw,
        ],
    ];
    z.plate(&pts, Plane::Near, f, 1.0);
}

/// An olive's shape, longer than wide, hanging.
fn olive(z: &mut Zinc, c: [f32; 2], r: f32, plane: Plane, f: f32) {
    if r < 0.5 {
        return;
    }
    let mut pts = [[0.0f32; 2]; 14];
    for (i, p) in pts.iter_mut().enumerate() {
        let a = i as f32 / 14.0 * std::f32::consts::TAU;
        // a little fuller at the bottom than at the stalk
        let k = 1.0 + 0.12 * a.sin();
        *p = [c[0] + r * 0.95 * k * a.cos(), c[1] + r * 1.4 * a.sin()];
    }
    z.plate(&pts, plane, f, 1.0);
}

/// Three blades of a tuft at `at` (m), `h` tall, swaying by `sway`.
fn tuft(z: &mut Zinc, v: &View, at: [f64; 2], h: f64, sway: f64, f: f32) {
    let s = v.s as f32;
    for b in [-1.0, 0.0, 1.0] {
        let base = [at[0] + b * 0.03, at[1]];
        let tip = [at[0] + b * 0.06 + sway, at[1] + h * (1.0 - 0.25 * b * b)];
        z.strip(v.px(base), v.px(tip), 0.025 * s, 0.003 * s, Plane::Near, f);
    }
}

/// A young argan, `grown` 0 to 1: a crooked stem, a twig or two, and a small round crown of its own, the
/// tree in little.
fn seedling(z: &mut Zinc, v: &View, at: [f64; 2], grown: f64, f: f32) {
    let s = v.s as f32;
    let (x, y0) = (at[0], at[1]);
    let h = 0.42 * grown;
    let mid = [x + 0.03 * grown, y0 + 0.55 * h];
    let top = [x - 0.02 * grown, y0 + h];
    let w = (0.035 * grown.sqrt()) as f32 * s;
    z.strip(v.px([x, y0]), v.px(mid), w, w * 0.7, Plane::Near, f);
    z.strip(v.px(mid), v.px(top), w * 0.7, w * 0.45, Plane::Near, f);
    // its crown: flat-topped and wider than tall, as the old tree's, in two or three lobes
    let r = 0.16 * grown + 0.03;
    let lobes: &[[f64; 3]] = if grown < 0.4 {
        &[[0.0, 0.0, 1.0]]
    } else {
        &[[-0.55, -0.15, 0.7], [0.5, -0.1, 0.75], [0.0, 0.12, 0.9]]
    };
    for l in lobes {
        let c = [top[0] + l[0] * r, top[1] + l[1] * r];
        let mut pts = [[0.0f32; 2]; 14];
        for (i, p) in pts.iter_mut().enumerate() {
            let a = i as f64 / 14.0 * std::f64::consts::TAU;
            let wob = 1.0 + 0.1 * (a * 5.0 + x * 7.0).sin();
            *p = v.px([
                c[0] + r * l[2] * wob * a.cos(),
                c[1] + r * l[2] * 0.6 * wob * a.sin(),
            ]);
        }
        z.plate(&pts, Plane::Near, f, 1.0);
    }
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
    hills.extend([[3.6, 0.0], [-0.6, 0.0]]);
    out.push(hills);
    // the town on the shore, to the left: a rampart, squared towers, houses, each its own plate, and the
    // crenels cut along the wall's top
    out.push(vec![
        [-3.6, 0.0],
        [-0.3, 0.0],
        [-0.3, 0.92],
        [-0.42, 1.08],
        [-3.6, 1.08],
    ]);
    for &(x0, x1, top) in &[(-2.45, -2.2, 1.62), (-1.25, -1.05, 1.44)] {
        out.push(vec![[x0, 1.0], [x1, 1.0], [x1, top], [x0, top]]);
    }
    let mut x = -3.2;
    while x < -2.6 {
        let top = 1.2 + 0.1 * r.unit();
        out.push(vec![[x, 1.0], [x + 0.16, 1.0], [x + 0.16, top], [x, top]]);
        x += 0.2;
    }
    let mut x = -3.55;
    while x < -0.5 {
        if !(-2.5..-2.15).contains(&x) && !(-1.3..-1.0).contains(&x) {
            out.push(vec![
                [x, 1.06],
                [x + 0.07, 1.06],
                [x + 0.07, 1.14],
                [x, 1.14],
            ]);
        }
        x += 0.14;
    }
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

/// The middle runner: a rise of ground behind the tree, down to the trunk's foot.
fn mid_plates() -> Vec<Vec<[f64; 2]>> {
    let mut rise = Vec::new();
    for i in 0..=30 {
        let x = -3.6 + 7.2 * i as f64 / 30.0;
        let y = 0.4 + 0.1 * (x * 0.9 - 0.4).sin() + 0.04 * (x * 2.9).sin();
        rise.push([x, y]);
    }
    rise.extend([[3.6, -0.02], [-3.6, -0.02]]);
    vec![rise]
}

/// The ground's top edge at `x` (m): the thin dark line the trunk and the herd stand on.
fn ground_top(x: f64) -> f64 {
    0.02 * (x * 2.1).sin() + 0.015 * (x * 5.3 + 1.0).sin()
}

const FOOT_K: usize = 7;

/// The trunk's foot: its two sides curving out from the trunk's own edges into roots that thin to
/// nothing along the ground's edge, and under them a sole hidden in the ground's line (m).
fn foot(tree: &Tree) -> [[f64; 2]; 2 * FOOT_K + 2] {
    let (a, b) = (tree.at(0), tree.at(1));
    let (ha, hb) = (tree.nodes[0].w * 0.5, tree.nodes[1].w * 0.5);
    let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2))
        .sqrt()
        .max(1e-6);
    let n = [-(b[1] - a[1]) / len, (b[0] - a[0]) / len];
    // a point on the trunk's edge (`side` 1 its left, -1 its right) a fraction `u` of the way up
    let edge = |side: f64, u: f64| {
        let h = (ha + (hb - ha) * u) * 0.97;
        [
            a[0] + (b[0] - a[0]) * u + side * n[0] * h,
            a[1] + (b[1] - a[1]) * u + side * n[1] * h,
        ]
    };
    let mut out = [[0.0; 2]; 2 * FOOT_K + 2];
    // up the left root and down the right, each flaring from the trunk's edge to a point on the ground
    for (side, spread) in [(1.0, 0.33), (-1.0, 0.46)] {
        let x_end = edge(side, 0.0)[0] - side * spread;
        let end_y = ground_top(x_end) - 0.006;
        for j in 0..FOOT_K {
            let u = 0.6 * j as f64 / (FOOT_K - 1) as f64;
            let e = edge(side, u);
            let w = (1.0 - u / 0.6).powf(2.4);
            let k = if side > 0.0 { j } else { 2 * FOOT_K - 1 - j };
            out[k] = [e[0] - side * spread * w, e[1] + (end_y - e[1]) * w * w];
        }
    }
    // the sole, inside the ground's line
    out[2 * FOOT_K] = [out[2 * FOOT_K - 1][0] - 0.15, -0.015];
    out[2 * FOOT_K + 1] = [out[0][0] + 0.15, -0.015];
    out
}
