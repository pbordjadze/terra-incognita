//! One go: a river of Andasibe-Mantadia seeded from the go's number, its far bank's trees and reeds, the
//! snags standing out of the water, where the mayflies dance, and the afternoon's wind. World units are
//! metres: x across the river from the near tree's foot, y up from the water.
//!
//! Each go is a little harder than the last: the river wider (9 m, then 2 m more a go, up to the 25 m
//! the longest measured bridge lines crossed), fewer stout branches on the far bank, the wind weaker on
//! average and gustier, its gusts turning, and from the fourth go some afternoons rain.

use crate::ink::Rng;

/// What a line can snag on, and how it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// a stout branch: the line reels tight and stays tight
    Branch,
    /// a leafy twig: it bends and lets go when the spider reels in
    Leafy,
    /// a reed or a sapling: it holds but sways, so the bridge stays slack
    Reed,
}

/// A piece of something the silk can catch on: a segment in metres.
#[derive(Clone, Copy, Debug)]
pub struct Snag {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub kind: Kind,
}

/// A tree on the far bank: its trunk from `foot` up `tall`, and its branches as polylines toward the water.
#[derive(Clone, Debug)]
pub struct Tree {
    pub foot: [f64; 2],
    pub tall: f64,
    pub crown: f64,
    pub branches: Vec<(Vec<[f64; 2]>, Kind)>,
}

/// Something standing out of the water, which a dropped line can anchor to: a reed clump or a dead snag.
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub x: f64,
    pub top: f64,
    pub kind: Kind,
}

/// The afternoon's wind (m/s along x toward the far bank; up along y): a mean and three gusts that
/// travel across the river at `travel`, so a gust is seen coming over the water before it arrives.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub mean: f64,
    pub amp: f64,
    pub w: [f64; 4],
    pub ph: [f64; 4],
    pub travel: f64,
}

/// The longest go's river (m): the longest bridge line measured was 25.5 m.
pub const MAX_RIVER: f64 = 22.0;
/// The near tree: its trunk leans out over the water this much a metre up.
pub const LEAN: f64 = 0.045;
/// The perch's lowest and highest point on the near trunk (m above the water).
pub const PERCH: [f64; 2] = [2.0, 15.0];
/// The near tree's height (m).
pub const NEAR_TALL: f64 = 18.5;

impl Wind {
    /// The wind at `p` at `t` (s): `gusts` off leaves the mean alone.
    pub fn at(&self, p: [f64; 2], t: f64, gusts: bool) -> [f64; 2] {
        let tt = t - p[0] / self.travel;
        // wind grows with height over the water (the log profile, roughly)
        let h = 0.55 + 0.45 * (p[1].max(0.0) / 12.0).min(1.0);
        let mut u = self.mean;
        let mut v = 0.0;
        if gusts {
            let g = 0.62 * (self.w[0] * tt + self.ph[0]).sin()
                + 0.3 * (self.w[1] * tt + self.ph[1]).sin()
                + 0.22 * (self.w[2] * tt + self.ph[2]).sin();
            u += self.amp * g;
            v = 0.18 * (self.w[3] * tt + self.ph[3]).sin();
        }
        [u * h, v]
    }
}

/// The seeded river.
#[derive(Clone, Debug)]
pub struct Go {
    pub n: u32,
    pub seed: u64,
    /// the river's width (m), from the near tree's foot to the far bank's edge
    pub w: f64,
    pub trees: Vec<Tree>,
    pub reeds: Vec<Post>,
    pub posts: Vec<Post>,
    pub snags: Vec<Snag>,
    /// where the mayflies dance (x, m)
    pub swarm: f64,
    pub wind: Wind,
    pub rain: bool,
}

impl Go {
    pub fn new(n: u32, seed: u64) -> Go {
        let mut r = Rng::new(seed ^ (n as u64).wrapping_mul(0x51_7CC1_B727));
        let nf = n as f64;
        let w = (9.0 + 2.0 * nf + r.signed() * 0.8).clamp(8.0, MAX_RIVER);
        let stout = (0.8 - 0.1 * nf).max(0.35);
        let mut trees = Vec::new();
        let count = 3 + (r.unit() * 1.5) as usize;
        for k in 0..count {
            let u = (k as f64 + 0.3 + 0.4 * r.unit()) / count as f64;
            let foot = [w + 0.8 + 3.0 * u, 0.9 + 0.5 * r.unit()];
            let tall = 9.0 + 8.0 * r.unit();
            let mut branches = Vec::new();
            let nb = 2 + (r.unit() * 1.6) as usize;
            for j in 0..nb {
                let y0 = foot[1] + tall * (0.3 + 0.55 * (j as f64 + r.unit()) / nb as f64);
                let reach = foot[0] - (w - 2.6 + 2.8 * r.unit());
                let x0 = foot[0] + 0.03 * (y0 - foot[1]);
                let kind = if r.unit() < stout {
                    Kind::Branch
                } else {
                    Kind::Leafy
                };
                let droop = -0.25 + 0.5 * r.unit();
                let mut pts = Vec::new();
                for i in 0..=4 {
                    let s = i as f64 / 4.0;
                    pts.push([
                        x0 - reach.max(0.8) * s,
                        y0 + reach * droop * s + 0.4 * (s * 3.0).sin() * r.signed(),
                    ]);
                }
                branches.push((pts, kind));
            }
            trees.push(Tree {
                foot,
                tall,
                crown: 2.4 + 1.6 * r.unit(),
                branches,
            });
        }
        let reeds = (0..5)
            .map(|_| Post {
                x: w - 1.2 * r.unit(),
                top: 0.8 + 1.1 * r.unit(),
                kind: Kind::Reed,
            })
            .collect();
        let mut posts = Vec::new();
        let np = 2 + (r.unit() * (1.5 + (w / 12.0).min(1.5))) as usize;
        for k in 0..np {
            let x = 1.6 + (w - 3.2) * (k as f64 + 0.15 + 0.7 * r.unit()) / np as f64;
            let snag = r.unit() < 0.4;
            posts.push(Post {
                x,
                top: if snag {
                    1.6 + 1.4 * r.unit()
                } else {
                    0.6 + 0.7 * r.unit()
                },
                kind: if snag { Kind::Branch } else { Kind::Reed },
            });
        }
        let mark = swarm_mark(&posts, n, w, r.unit());
        let swarm = (mark + 0.8 * r.signed()).clamp(1.0, w - 1.0);
        let wind = Wind {
            mean: (1.75 - 0.16 * nf).max(0.55),
            amp: (0.55 + 0.28 * nf).min(2.3),
            w: [
                0.55 + 0.25 * r.unit() + 0.04 * nf,
                1.3 + 0.5 * r.unit(),
                2.7 + 0.8 * r.unit(),
                0.9 + 0.4 * r.unit(),
            ],
            ph: [
                r.unit() * std::f64::consts::TAU,
                r.unit() * std::f64::consts::TAU,
                r.unit() * std::f64::consts::TAU,
                r.unit() * std::f64::consts::TAU,
            ],
            travel: 6.0,
        };
        let rain = n >= 3 && r.unit() < 0.45;
        let mut go = Go {
            n,
            seed,
            w,
            trees,
            reeds,
            posts,
            snags: Vec::new(),
            swarm,
            wind,
            rain,
        };
        go.snags = go.make_snags();
        go
    }

    fn make_snags(&self) -> Vec<Snag> {
        let mut out = Vec::new();
        for t in &self.trees {
            for (pts, kind) in &t.branches {
                for (i, s) in pts.windows(2).enumerate() {
                    // the last piece of a leafy branch is its twig; the rest of it is wood
                    let k = if *kind == Kind::Leafy && i < pts.len() - 3 {
                        Kind::Branch
                    } else {
                        *kind
                    };
                    out.push(Snag {
                        a: s[0],
                        b: s[1],
                        kind: k,
                    });
                }
            }
            // the crown and trunk catch whatever reaches them
            let top = [t.foot[0] + 0.03 * t.tall, t.foot[1] + t.tall];
            out.push(Snag {
                a: t.foot,
                b: top,
                kind: Kind::Branch,
            });
            out.push(Snag {
                a: [top[0] - t.crown, top[1] - 0.4 * t.crown],
                b: [top[0] + t.crown, top[1] - 0.2 * t.crown],
                kind: Kind::Leafy,
            });
        }
        for p in self.reeds.iter().chain(self.posts.iter()) {
            out.push(Snag {
                a: [p.x, 0.0],
                b: [p.x + 0.1, p.top],
                kind: p.kind,
            });
        }
        out
    }

    /// The near trunk's middle at height `y`.
    pub fn trunk(y: f64) -> [f64; 2] {
        [LEAN * y, y]
    }

    /// The spinnerets of a spider perched at `y` on the near trunk, on its water side.
    pub fn spinneret(y: f64) -> [f64; 2] {
        let c = Go::trunk(y);
        [c[0] + 0.32, c[1]]
    }

    /// What a dropped line from `x` comes down on: the height it anchors at, and what holds it; none
    /// over open water.
    pub fn below(&self, x: f64) -> Option<(f64, Kind)> {
        let mut best: Option<(f64, Kind)> = None;
        for p in self.posts.iter().chain(self.reeds.iter()) {
            if (p.x - x).abs() < 0.45 && best.is_none_or(|b| p.top > b.0) {
                best = Some((p.top, p.kind));
            }
        }
        if x < 0.9 {
            // the near bank's roots and ferns
            best = Some((1.0, Kind::Branch));
        }
        if x > self.w - 0.2 {
            best = Some((1.1, Kind::Reed));
        }
        best
    }
}

/// The closest point on segment `a`..`b` to `p`, and its distance.
pub fn nearest(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> ([f64; 2], f64) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
    let u = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
    let q = [a[0] + d[0] * u, a[1] + d[1] * u];
    (q, (p[0] - q[0]).hypot(p[1] - q[1]))
}

/// The post the mayflies dance over: one of the things standing out of the water, and after the first
/// river one out in the far half, a walk along the bridge from her tree. `pick` 0..1 chooses among them.
fn swarm_mark(posts: &[Post], n: u32, w: f64, pick: f64) -> f64 {
    let far: Vec<f64> = posts
        .iter()
        .map(|p| p.x)
        .filter(|&x| n == 0 || x > 0.48 * w)
        .collect();
    let marks = if far.is_empty() {
        posts.iter().map(|p| p.x).collect()
    } else {
        far
    };
    marks
        .get((pick * marks.len() as f64) as usize % marks.len().max(1))
        .copied()
        .unwrap_or(w * 0.5)
}
