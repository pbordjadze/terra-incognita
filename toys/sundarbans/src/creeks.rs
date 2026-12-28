//! The forest's ground for one go: a river along the foot of the panel and creeks branching up from it
//! into the mangroves, each shoaling as it goes (its bed rising from below low water at the mouth to above
//! the neap's high water at its head), with mud banks either side and the forest floor above the highest
//! tide. Laid out from a seed, so a go is never the one before (`Map::new`).
//!
//! The grid is `GX` by `GY` cells, the river at the bottom. Heights are metres against the mean sea level;
//! the tide (`go.rs`) rises and falls about that.

/// The grid: cells across and down.
pub const GX: usize = 64;
pub const GY: usize = 120;
/// The forest floor (m): above the highest spring tide.
pub const FOREST: f32 = 2.6;
/// The top of the mud banks (m), where the pneumatophores stand thickest.
pub const BANK: f32 = 1.5;
/// The river's bed (m), deep at every tide.
pub const RIVER: f32 = -4.5;
/// The row the river's near bank stands at.
pub const RIVER_ROW: f32 = 103.0;

/// A small, seeded random stream (xorshift), the same on every platform.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn u(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Uniform in `a..b`.
    pub fn in_(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.u()
    }
}

/// One point on a creek's middle line.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub p: [f32; 2],
    /// the bed here (m) and the channel's half width (cells)
    pub bed: f32,
    pub hw: f32,
    /// upstream, as a unit vector
    pub dir: [f32; 2],
    /// how far along the creeks from the river (cells), and the highest bed on the way (m)
    pub dist: f32,
    pub sill: f32,
    pub parent: Option<usize>,
}

/// A tree of the forest floor: where its foot stands (cells), its kind and a number for its shape.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub p: [f32; 2],
    pub kind: TreeKind,
    pub shape: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TreeKind {
    /// Heritiera fomes, the forest's own tree: a round crown
    Sundari,
    /// Nypa fruticans, the golpata palm, fronds from the mud at the creek's edge
    Golpata,
    /// Ceriops, the goran: a low shrub
    Goran,
}

pub struct Map {
    /// the bed (m) of every cell, row by row
    pub bed: Vec<f32>,
    /// a shoal's sand (0..1) and the upstream direction of the nearest creek
    pub sand: Vec<f32>,
    pub up: Vec<[f32; 2]>,
    pub nodes: Vec<Node>,
    pub trees: Vec<Tree>,
    /// places on the mud where crabs and mudskippers live, and where a tiger walked
    pub mud: Vec<[f32; 2]>,
    pub pugs: Vec<[f32; 3]>,
    /// chital, the spotted deer, grazing on the forest floor
    pub deer: Vec<[f32; 3]>,
}

fn idx(x: usize, y: usize) -> usize {
    y * GX + x
}

impl Map {
    /// The ground for a go: `seed` lays it out, `reach` (0..1) how far up the creeks run.
    pub fn new(seed: u64, reach: f32, shoal: bool) -> Map {
        let mut r = Rng::new(seed);
        let mut m = Map {
            bed: vec![FOREST; GX * GY],
            sand: vec![0.0; GX * GY],
            up: vec![[0.0, -1.0]; GX * GY],
            nodes: Vec::with_capacity(256),
            trees: Vec::with_capacity(400),
            mud: Vec::with_capacity(64),
            pugs: Vec::with_capacity(8),
            deer: Vec::with_capacity(4),
        };
        m.lay_floor(&mut r);
        m.lay_creeks(&mut r, reach);
        m.carve();
        if shoal {
            m.shoal(&mut r);
        }
        m.plant(&mut r);
        m.find_mud(&mut r);
        m
    }

    fn lay_floor(&mut self, r: &mut Rng) {
        let a = r.in_(0.0, std::f32::consts::TAU);
        for y in 0..GY {
            for x in 0..GX {
                let fx = x as f32;
                let wob = (fx * 0.13 + a).sin() * 1.2 + (fx * 0.31 + a * 2.0).sin() * 0.5;
                let edge = RIVER_ROW + wob;
                let fy = y as f32;
                let b = if fy > edge + 2.5 {
                    RIVER
                } else if fy > edge {
                    // the river's own bank: mud shelving down into the deep
                    let k = (fy - edge) / 2.5;
                    BANK - (BANK - RIVER) * k * k
                } else if fy > edge - 2.0 {
                    BANK + (FOREST - BANK) * (edge - fy) / 2.0
                } else {
                    FOREST + 0.1 * ((fx * 0.7 + fy * 0.4 + a).sin())
                };
                self.bed[idx(x, y)] = b;
                self.up[idx(x, y)] = [0.0, -1.0];
            }
        }
    }

    /// The creeks: two or three mouths on the river, each a walk upstream that meanders and branches.
    fn lay_creeks(&mut self, r: &mut Rng, reach: f32) {
        let mouths = if r.u() < 0.5 { 2 } else { 3 };
        let span = GX as f32 - 16.0;
        for i in 0..mouths {
            let x = 8.0 + span * (i as f32 + r.in_(0.25, 0.75)) / mouths as f32;
            let n = self.nodes.len();
            self.nodes.push(Node {
                p: [x, RIVER_ROW + 1.0],
                bed: -2.4,
                hw: 4.3,
                dir: [0.0, -1.0],
                dist: 0.0,
                sill: -2.4,
                parent: None,
            });
            let len = r.in_(85.0, 115.0) * (0.55 + 0.45 * reach);
            self.walk(r, n, len, 0);
        }
    }

    fn walk(&mut self, r: &mut Rng, from: usize, len: f32, depth: u32) {
        let step = 2.4;
        let mut at = from;
        let mut ang = self.nodes[from].dir[1].atan2(self.nodes[from].dir[0]);
        let mut gone = 0.0;
        let first = self.nodes.len();
        let start = self.nodes[from].p;
        while gone < len && self.nodes.len() < 240 {
            let n = self.nodes[at];
            // meander about the way up, kept off the panel's edges
            ang += r.in_(-0.45, 0.45);
            let pull = -std::f32::consts::FRAC_PI_2 - ang;
            ang += pull * 0.18;
            let mut d = [ang.cos(), ang.sin()];
            if n.p[0] < 6.0 && d[0] < 0.0 || n.p[0] > GX as f32 - 6.0 && d[0] > 0.0 {
                d[0] = -d[0];
                ang = d[1].atan2(d[0]);
            }
            let p = [n.p[0] + d[0] * step, n.p[1] + d[1] * step];
            if p[1] < 5.0 || p[0] < 3.0 || p[0] > GX as f32 - 3.0 {
                break;
            }
            // a creek ends before it runs into another (away from where it branched)
            let crowded = self.nodes[..first].iter().any(|o| {
                let near = (o.p[0] - p[0]).hypot(o.p[1] - p[1]) < 7.0;
                near && (o.p[0] - start[0]).hypot(o.p[1] - start[1]) > 9.0
            });
            if crowded {
                break;
            }
            let dist = n.dist + step;
            // the bed rises up the creek; the channel narrows
            let bed = n.bed + 0.042 * step + r.in_(-0.02, 0.03);
            let hw = (n.hw - 0.03 * step).max(1.5);
            let k = self.nodes.len();
            self.nodes.push(Node {
                p,
                bed,
                hw,
                dir: d,
                dist,
                sill: n.sill.max(bed),
                parent: Some(at),
            });
            at = k;
            gone += step;
            if depth < 2 && gone > 10.0 && r.u() < 0.11 {
                let side = if r.u() < 0.5 { -1.0 } else { 1.0 };
                let a2 = ang + side * r.in_(0.6, 1.0);
                self.nodes[k].dir = [a2.cos(), a2.sin()];
                let l2 = (len - gone) * r.in_(0.4, 0.8);
                self.walk(r, k, l2, depth + 1);
                self.nodes[k].dir = d;
            }
        }
    }

    /// Each stretch of creek cut into the floor: its bed in the middle, the bank's mud either side.
    fn carve(&mut self) {
        for i in 0..self.nodes.len() {
            let b = self.nodes[i];
            let Some(pa) = b.parent else { continue };
            let a = self.nodes[pa];
            let reach = a.hw.max(b.hw) + 3.8;
            let x0 = (a.p[0].min(b.p[0]) - reach).floor().max(0.0) as usize;
            let x1 = ((a.p[0].max(b.p[0]) + reach).ceil() as usize).min(GX - 1);
            let y0 = (a.p[1].min(b.p[1]) - reach).floor().max(0.0) as usize;
            let y1 = ((a.p[1].max(b.p[1]) + reach).ceil() as usize).min(GY - 1);
            let ab = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
            let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-4);
            let up = [ab[0] / l2.sqrt(), ab[1] / l2.sqrt()];
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let c = [x as f32 + 0.5, y as f32 + 0.5];
                    let t =
                        (((c[0] - a.p[0]) * ab[0] + (c[1] - a.p[1]) * ab[1]) / l2).clamp(0.0, 1.0);
                    let q = [a.p[0] + ab[0] * t, a.p[1] + ab[1] * t];
                    let d = ((c[0] - q[0]).powi(2) + (c[1] - q[1]).powi(2)).sqrt();
                    let cb = a.bed + (b.bed - a.bed) * t;
                    let hw = a.hw + (b.hw - a.hw) * t;
                    let v = if d < hw {
                        let k = d / hw;
                        cb + (BANK - cb) * k * k
                    } else {
                        BANK + (FOREST - BANK) * ((d - hw) / 3.4).min(1.0)
                    };
                    let j = idx(x, y);
                    if v < self.bed[j] {
                        self.bed[j] = v;
                        self.up[j] = up;
                    }
                }
            }
        }
    }

    /// A bar of sand across one creek: the bed there stands a metre higher, and everything above it
    /// has the bar for its sill.
    fn shoal(&mut self, r: &mut Rng) {
        let c: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| self.nodes[i].dist > 14.0 && self.nodes[i].dist < 30.0)
            .collect();
        if c.is_empty() {
            return;
        }
        let k = c[(r.u() * c.len() as f32) as usize % c.len()];
        let n = self.nodes[k];
        let lift = 1.1;
        for y in 0..GY {
            for x in 0..GX {
                let d =
                    ((x as f32 + 0.5 - n.p[0]).powi(2) + (y as f32 + 0.5 - n.p[1]).powi(2)).sqrt();
                if d < n.hw + 1.2 {
                    let j = idx(x, y);
                    let w = 1.0 - (d / (n.hw + 1.2)).powi(2);
                    let v = self.bed[j] + lift * w;
                    if v > self.bed[j] && self.bed[j] < BANK {
                        self.bed[j] = v.min(BANK);
                        self.sand[j] = w;
                    }
                }
            }
        }
        // the sill of every node above the bar
        let bar = n.bed + lift;
        for i in 0..self.nodes.len() {
            let mut p = Some(i);
            while let Some(j) = p {
                if j == k {
                    self.nodes[i].sill = self.nodes[i].sill.max(bar);
                    break;
                }
                p = self.nodes[j].parent;
            }
        }
    }

    /// The forest on the floor: sundari inland, golpata at the creeks' edges, goran between.
    fn plant(&mut self, r: &mut Rng) {
        let gap = 4.8;
        let mut y = 1.5;
        while y < RIVER_ROW + 1.0 {
            let mut x = 1.0 + r.u() * gap;
            while x < GX as f32 - 0.5 {
                let p = [x + r.in_(-0.9, 0.9), y + r.in_(-0.9, 0.9)];
                let b = self.at(p);
                if b > FOREST - 0.15 {
                    let near = self.lowest_near(p, 3.0);
                    let kind = if near < BANK + 0.3 && r.u() < 0.6 {
                        TreeKind::Golpata
                    } else if r.u() < 0.22 {
                        TreeKind::Goran
                    } else {
                        TreeKind::Sundari
                    };
                    self.trees.push(Tree {
                        p,
                        kind,
                        shape: r.u(),
                    });
                }
                x += gap * r.in_(0.8, 1.2);
            }
            y += gap * 0.8;
        }
        self.trees.sort_by(|a, b| a.p[1].total_cmp(&b.p[1]));
    }

    fn find_mud(&mut self, r: &mut Rng) {
        let mut tries = 0;
        while self.mud.len() < 48 && tries < 4000 {
            tries += 1;
            let p = [r.in_(2.0, GX as f32 - 2.0), r.in_(4.0, RIVER_ROW + 2.0)];
            let b = self.at(p);
            if b > -1.6 && b < BANK + 0.4 {
                self.mud.push(p);
            }
        }
        let mut tries = 0;
        while self.deer.len() < 3 && tries < 400 {
            tries += 1;
            let p = [r.in_(6.0, GX as f32 - 6.0), r.in_(8.0, 60.0)];
            if self.lowest_near(p, 3.5) > FOREST - 0.2 {
                self.deer.push([p[0], p[1], r.u()]);
            }
        }
        // a tiger crossed the mud of one creek's upper reach in the night
        let far: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| self.nodes[i].dist > 40.0)
            .collect();
        if let Some(&k) = far.get((r.u() * far.len() as f32) as usize) {
            let n = self.nodes[k];
            let side = [-n.dir[1], n.dir[0]];
            for s in 0..5 {
                let f = s as f32 - 2.0;
                let o = n.hw * 0.9 + if s % 2 == 0 { 0.4 } else { -0.4 };
                self.pugs.push([
                    n.p[0] + n.dir[0] * f * 1.3 + side[0] * o,
                    n.p[1] + n.dir[1] * f * 1.3 + side[1] * o,
                    n.dir[1].atan2(n.dir[0]),
                ]);
            }
        }
    }

    /// The bed at a point (cells), between the cells' centres.
    pub fn at(&self, p: [f32; 2]) -> f32 {
        let x = (p[0] - 0.5).clamp(0.0, GX as f32 - 1.001);
        let y = (p[1] - 0.5).clamp(0.0, GY as f32 - 1.001);
        if !x.is_finite() || !y.is_finite() {
            return FOREST;
        }
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let a = self.bed[idx(i, j)] * (1.0 - fx) + self.bed[idx(i + 1, j)] * fx;
        let b = self.bed[idx(i, j + 1)] * (1.0 - fx) + self.bed[idx(i + 1, j + 1)] * fx;
        a * (1.0 - fy) + b * fy
    }

    /// Upstream at a point (the nearest creek's way up).
    pub fn up_at(&self, p: [f32; 2]) -> [f32; 2] {
        let x = (p[0].max(0.0) as usize).min(GX - 1);
        let y = (p[1].max(0.0) as usize).min(GY - 1);
        self.up[idx(x, y)]
    }

    fn lowest_near(&self, p: [f32; 2], r: f32) -> f32 {
        let mut lo = FOREST;
        for k in 0..8 {
            let a = k as f32 * 0.785;
            lo = lo.min(self.at([p[0] + a.cos() * r, p[1] + a.sin() * r]));
        }
        lo
    }

    /// Whether a point is in the river itself.
    pub fn in_river(&self, p: [f32; 2]) -> bool {
        p[1] > RIVER_ROW + 0.8
    }

    /// The cells as the field uploads them: the bed, the sand, a number for the pneumatophores' density.
    pub fn cells(&self, out: &mut Vec<[f32; 4]>) {
        out.clear();
        for y in 0..GY {
            for x in 0..GX {
                let j = idx(x, y);
                let b = self.bed[j];
                // the breathing roots stand thickest on the high mud by the forest
                let roots = ((b - 0.2) / (BANK - 0.2)).clamp(0.0, 1.0);
                out.push([b, self.sand[j], roots, 0.0]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creeks_shoal_upstream_and_the_river_is_deep() {
        for seed in 0..20 {
            let m = Map::new(seed, 1.0, seed % 3 == 0);
            assert!(m.nodes.len() > 20, "seed {seed}: {} nodes", m.nodes.len());
            for n in &m.nodes {
                if let Some(p) = n.parent {
                    assert!(n.sill >= m.nodes[p].sill - 1e-4);
                }
            }
            assert!(m.at([30.0, 115.0]) < -4.0);
            assert!(!m.trees.is_empty());
        }
    }
}
