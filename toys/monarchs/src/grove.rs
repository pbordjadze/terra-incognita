//! The grove: oyamel firs (Abies religiosa) on the slope at El Rosario, seen from among their trunks, in
//! design points (a frame `W` by `H`, y down; the screen covers it and crops what doesn't fit). Three cels,
//! as Back laid his frosted cels one over another: the far firs in the mist, the middle firs in tiers, and
//! the near trunks with their drooping boughs. Every bough (middle and near) has its places to hang:
//! columns along its underside, each a stack of rows, which the monarchs fill (`swarm.rs`), and it sags
//! under the weight they add.

use crate::rng::Rng;

/// The design frame (points).
pub const W: f32 = 390.0;
pub const H: f32 = 844.0;
/// The cels, back to front.
pub const FAR: u8 = 0;
pub const MID: u8 = 1;
pub const NEAR: u8 = 2;

/// A monarch hanging closed, in design points on a near bough (wings about 10 cm across; a near trunk
/// about half a metre): the spacing of a bough's columns and rows.
pub const COL: f32 = 2.2;
pub const ROW: f32 = 2.2;
/// The first of the rows that are places among the needles (four of them).
pub const NEEDLES: usize = 32;

pub struct Trunk {
    pub x: f32,
    /// Its foot (below the frame for the near ones) and its top.
    pub base: f32,
    pub top: f32,
    /// Half its width at the foot and at the top.
    pub hw: [f32; 2],
    /// How far its middle bows out of true (points, + right).
    pub bend: f32,
    pub cel: u8,
}

impl Trunk {
    /// Half the trunk's width at height `y`.
    pub fn half(&self, y: f32) -> f32 {
        let u = ((y - self.top) / (self.base - self.top)).clamp(0.0, 1.0);
        self.hw[1] + (self.hw[0] - self.hw[1]) * u * u.sqrt()
    }
    /// The trunk's middle at height `y`: no fir grows quite true.
    pub fn cx(&self, y: f32) -> f32 {
        let u = ((y - self.top) / (self.base - self.top)).clamp(-0.2, 1.2);
        self.x + self.bend * (4.0 * u * (1.0 - u) + 0.09 * (u * 9.0).sin())
    }
    /// The angle of the trunk's line at height `y` (down it).
    pub fn along(&self, y: f32) -> f32 {
        let dx = self.cx(y + 1.0) - self.cx(y - 1.0);
        2.0f32.atan2(dx)
    }
}

pub struct Bough {
    pub trunk: usize,
    pub cel: u8,
    /// Where it leaves the trunk, which way (+1 right), how far it reaches, how it rises then sags.
    pub root: [f32; 2],
    pub side: f32,
    pub len: f32,
    pub rise: f32,
    pub sag: f32,
    /// A kink along it (points): no two boughs alike.
    pub kink: f32,
    /// The needles' depth at the root (points), and the scale of everything on it (1 near).
    pub thick: f32,
    pub scale: f32,
    /// Each column's deepest row, and which rows are taken (a bit a row; rows 32 to 35 are places among
    /// the needles themselves, for one alone).
    pub rows: Vec<u8>,
    pub taken: Vec<u64>,
    /// How far each column is from the middle of its cluster (columns): a cluster draws in as it hangs.
    pub toward: Vec<f32>,
    /// How many hang on it now, and how far its tip has sagged under them (points, eased).
    pub load: u32,
    pub droop: f32,
}

impl Bough {
    /// The bough's line `s` (0 root .. 1 tip) of the way out, with its sag under load.
    pub fn at(&self, s: f32) -> [f32; 2] {
        [
            self.root[0] + self.side * s * self.len,
            self.root[1] - self.rise * s * (1.0 - s) * 4.0
                + (self.sag + self.droop) * s * s
                + self.kink * (s * 6.0).sin() * s,
        ]
    }
    /// The share of the way out of column `c`.
    pub fn s_of(&self, c: usize) -> f32 {
        0.06 + 0.9 * (c as f32 + 0.5) / self.rows.len() as f32
    }
    /// The needles' depth at `s`.
    pub fn depth(&self, s: f32) -> f32 {
        self.thick * (1.0 - 0.65 * s)
    }
    /// Where a monarch hangs in column `c`, row `r`: under the needles, each row below the one before.
    pub fn slot(&self, c: usize, r: usize) -> [f32; 2] {
        let s = self.s_of(c);
        let p = self.at(s);
        if r >= NEEDLES {
            let k = (r - NEEDLES) as f32;
            return [p[0], p[1] + self.depth(s) * (-0.3 + 0.22 * k)];
        }
        let h = crate::rng::hash((c as u32) << 8 ^ r as u32 ^ (self.root[1] as u32) << 16);
        let jx = ((h & 255) as f32 / 255.0 - 0.5) * 1.6;
        let jy = (((h >> 8) & 255) as f32 / 255.0 - 0.5) * 1.0;
        // a cluster draws in as it hangs, toward its point
        let pull = (r as f32 * 0.03).min(0.6) * self.toward[c] * COL;
        [
            p[0] + (jx + pull) * self.scale,
            p[1] + self.depth(s) * 0.3 + (r as f32 + 0.5 + jy) * ROW * self.scale,
        ]
    }
    pub fn count(&self, c: usize) -> u32 {
        (self.taken[c] & 0xffff_ffff).count_ones()
    }
    /// The capacity in all.
    pub fn room(&self) -> u32 {
        self.rows.iter().map(|&r| r as u32).sum()
    }
}

/// A far fir: a misty cone.
pub struct Fir {
    pub x: f32,
    pub base: f32,
    pub top: f32,
    pub hw: f32,
}

pub struct Grove {
    pub trunks: Vec<Trunk>,
    pub boughs: Vec<Bough>,
    pub firs: Vec<Fir>,
    /// The slope's far edge (where the floor begins) and the stream's line across it.
    pub floor: f32,
    pub stream: f32,
}

impl Grove {
    pub fn new(seed: u32) -> Grove {
        let mut rng = Rng::new(seed);
        let mut g = Grove {
            trunks: Vec::new(),
            boughs: Vec::new(),
            firs: Vec::new(),
            floor: 668.0,
            stream: 778.0,
        };
        for i in 0..20 {
            let x = -40.0 + i as f32 * 25.0 + rng.range(-12.0, 12.0);
            g.firs.push(Fir {
                x,
                base: 690.0 + rng.range(-10.0, 10.0),
                top: rng.range(170.0, 380.0),
                hw: rng.range(48.0, 72.0),
            });
        }
        for &(x, top, hw) in &[
            (-6.0, 30.0, 70.0),
            (96.0, -30.0, 92.0),
            (178.0, 90.0, 58.0),
            (392.0, 60.0, 66.0),
        ] {
            g.mid_fir(&mut rng, x, top, hw);
        }
        // one great fir near, off the middle; a slim one at the left, further off
        for &(x, hw0, hw1, bend, first, side) in &[
            (24.0, 11.0, 6.0, 7.0, 150.0, 1.0),
            (282.0, 46.0, 22.0, -30.0, -6.0, -1.0),
        ] {
            g.near_tree(&mut rng, x, [hw0, hw1], bend, [first, side]);
        }
        g
    }

    /// A middle fir: a slim trunk and its boughs in tiers both ways, longer lower down.
    fn mid_fir(&mut self, rng: &mut Rng, x: f32, top: f32, hw: f32) {
        let base = 722.0 + rng.range(-8.0, 8.0);
        let t = self.trunks.len();
        self.trunks.push(Trunk {
            x,
            base,
            top,
            hw: [6.0, 1.2],
            bend: rng.range(-6.0, 6.0),
            cel: MID,
        });
        let tiers = 9;
        for k in 0..tiers {
            let u = (k as f32 + 0.6) / tiers as f32;
            let y = top + (base - 40.0 - top) * u + rng.range(-8.0, 8.0);
            for side in [-1.0, 1.0] {
                let reach = hw * (0.25 + 0.75 * u) * rng.range(0.6, 1.2);
                let cx = self.trunks[t].cx(y);
                let b = Bough {
                    trunk: t,
                    cel: MID,
                    root: [cx, y + rng.range(-5.0, 5.0)],
                    side,
                    len: reach,
                    rise: reach * rng.range(-0.02, 0.12),
                    sag: reach * rng.range(0.18, 0.5),
                    kink: rng.range(-2.0, 2.0),
                    thick: 15.0 + 9.0 * u,
                    scale: 0.55,
                    rows: Vec::new(),
                    taken: Vec::new(),
                    toward: Vec::new(),
                    load: 0,
                    droop: 0.0,
                };
                self.add_bough(b, rng, 16.0);
            }
        }
    }

    /// A near fir: its trunk through the frame and its boughs alternating sides, `first` the highest.
    fn near_tree(&mut self, rng: &mut Rng, x: f32, hw: [f32; 2], bend: f32, from: [f32; 2]) {
        let t = self.trunks.len();
        self.trunks.push(Trunk {
            x,
            base: 880.0,
            top: -80.0,
            hw,
            bend,
            cel: NEAR,
        });
        let big = hw[0] > 30.0;
        let [mut y, mut side] = from;
        while y < 700.0 {
            let half = self.trunks[t].half(y);
            let cx = self.trunks[t].cx(y);
            // the great fir's boughs reach across the frame, the far side's shorter
            let reach = if big && side < 0.0 { 300.0 } else { 150.0 };
            let len = rng.range(0.45, 1.0) * reach * (0.75 + 0.35 * (y / 700.0));
            let b = Bough {
                trunk: t,
                cel: NEAR,
                root: [cx + side * half * 0.6, y],
                side,
                len,
                rise: len * rng.range(-0.04, 0.14),
                sag: len * rng.range(0.12, 0.4),
                kink: rng.range(-5.0, 5.0),
                thick: rng.range(18.0, 32.0),
                scale: 1.0,
                rows: Vec::new(),
                taken: Vec::new(),
                toward: Vec::new(),
                load: 0,
                droop: 0.0,
            };
            self.add_bough(b, rng, 31.0);
            y += rng.range(34.0, 84.0);
            // mostly alternating, sometimes two the same way
            if rng.chance(0.75) {
                side = -side;
            }
        }
    }

    /// Lays out a bough's places: a few clusters along it, each a heavy pendant mass, deepest in its
    /// middle and rounding to a point; between them, only the places among the needles.
    fn add_bough(&mut self, mut b: Bough, rng: &mut Rng, deep: f32) {
        let cols = ((b.len * 0.9) / (COL * b.scale)).max(2.0) as usize;
        b.rows = vec![0; cols];
        b.taken = vec![0; cols];
        b.toward = vec![0.0; cols];
        let lobes = 1 + (b.len * b.scale / 75.0) as usize;
        for _ in 0..lobes.min(4) {
            let mid = rng.range(0.1, 0.85) * cols as f32;
            let hw = rng.range(3.0, 6.5) / b.scale.max(0.7);
            let depth = deep * rng.range(0.6, 1.0);
            for c in 0..cols {
                let d = (c as f32 + 0.5 - mid) / hw;
                if d.abs() >= 1.0 {
                    continue;
                }
                let r = (depth * (1.0 - d * d).powf(0.7)).clamp(0.0, 31.0) as u8;
                if r > b.rows[c] {
                    b.rows[c] = r;
                    b.toward[c] = mid - (c as f32 + 0.5);
                }
            }
        }
        self.boughs.push(b);
    }

    /// The floor's height at `x`, by depth: 0 at its far edge, 1 at the frame's foot.
    pub fn floor_at(&self, depth: f32) -> f32 {
        self.floor + (H - self.floor) * depth.clamp(0.0, 1.0)
    }

    /// The stream's line at `x`.
    pub fn stream_at(&self, x: f32) -> f32 {
        self.stream + 10.0 * (x / 61.0).sin() + 5.0 * (x / 23.0 + 1.0).sin()
    }

    /// The nearest trunk of cel `cel` to `p`, for a monarch crawling.
    pub fn nearest_trunk(&self, p: [f32; 2], cel: u8) -> usize {
        let mut best = (f32::MAX, 0);
        for (i, t) in self.trunks.iter().enumerate() {
            if t.cel != cel {
                continue;
            }
            let d = (t.cx(p[1]) - p[0]).abs();
            if d < best.0 {
                best = (d, i);
            }
        }
        best.1
    }

    /// Eases each bough's sag toward what its load bends it to.
    pub fn settle_load(&mut self, dt: f32) {
        for b in &mut self.boughs {
            let room = b.room().max(1) as f32;
            let want = b.len * 0.16 * (b.load as f32 / room);
            b.droop += (want - b.droop) * (dt * 1.5).min(1.0);
        }
    }
}
