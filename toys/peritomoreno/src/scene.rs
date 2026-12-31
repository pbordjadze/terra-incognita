//! The scene, scratched, bleached and inked onto one frame of film: the Perito Moreno's front seen from the
//! walkways on the Península de Magallanes, where the ice touches the peninsula's shore. Left, the front
//! running off toward the Andes; right, the peninsula's lenga forest and the walkways; beyond the ice, the
//! dammed Brazo Rico standing high against its far shore; in front, the Canal de los Témpanos, low. The
//! tunnel opens at the foot of the ice by the shore and the Brazo Rico pours out of it toward you.
//!
//! On film nothing covers anything: a region is only what the hand bleaches and inks inside its outline,
//! so every region below knows what lies in front of it (`Look`).

use crate::dam::{Block, ARCH_X, ICE};
use crate::needle::{Hand, ICE as BLUE, LENGA, MILK, STRAW, VIOLET};
use crate::water;
use std::f64::consts::{FRAC_PI_2, TAU};

/// Where the ice touches the shore, and the main lake's surface (design points).
pub const SHORE_X: f64 = 292.0;
pub const WATER_Y: f64 = 600.0;
/// Design points a metre.
pub const K: f64 = 3.2;
/// The seracs' spacing along the crest (design points).
pub const SERAC: f64 = 8.0;

/// What a frame shows: the dam's state when this frame was made, and the time.
#[derive(Clone, Debug, Default)]
pub struct Pose {
    pub t: f64,
    pub head: f64,
    pub surge: f64,
    pub front: f64,
    pub arch: f64,
    pub half: f64,
    pub pillar: f64,
    pub moved: f64,
    pub flow: f64,
    pub moving: bool,
    /// seconds since the roof fell (while the channel is open)
    pub fell: f64,
    pub blocks: Vec<Block>,
    /// splashes: where (design x), how big (m), and how long ago (s)
    pub splashes: Vec<[f64; 3]>,
}

pub(crate) fn hash(x: f64) -> f64 {
    let s = (x * 12.9898).sin() * 43_758.545;
    s - s.floor()
}

/// A smooth bumpy line through hashed knots `gap` apart.
pub(crate) fn bumps(x: f64, gap: f64, seed: f64) -> f64 {
    let i = (x / gap).floor();
    let f = x / gap - i;
    let w = f * f * (3.0 - 2.0 * f);
    let a = hash(i + seed * 17.0);
    let b = hash(i + 1.0 + seed * 17.0);
    a + (b - a) * w
}

/// A slab of ice: a jagged outline (design points) and its middle, how far it reaches, and whether it is
/// still falling (then it cuts its own place out of the ice behind it, a dark crack round it).
pub struct Slab {
    pub c: [f64; 2],
    pub r: f64,
    pub pts: Vec<[f64; 2]>,
    pub falling: bool,
}

impl Slab {
    pub fn of(b: &Block, water: f64) -> Slab {
        let falling = b.wet < 0.0;
        let c = [
            SHORE_X + b.x * K,
            if falling {
                WATER_Y - b.y * K
            } else {
                water + 4.0 - b.vy * b.wet * 3.0
            },
        ];
        let r = 0.6 * b.size * K / if falling { 1.0 } else { 1.0 + 0.4 * b.wet };
        let squash = if falling { 1.0 } else { 0.5 };
        Slab::shape(c, r, b.seed as f64 * 0.37, b.turn, squash, falling)
    }
    /// A slab of broken ice: a block with its corners knocked off and its faces notched where it split
    /// (half-length `r`, its depth less), turned `turn`, squashed `squash` up and down (afloat, seen flat).
    pub fn shape(c: [f64; 2], r: f64, seed: f64, turn: f64, squash: f64, falling: bool) -> Slab {
        let (s, co) = turn.sin_cos();
        let deep = 0.5 + 0.35 * hash(seed * 2.3);
        let corners = [[1.0, deep], [-1.0, deep], [-1.0, -deep], [1.0, -deep]];
        let mut pts = Vec::with_capacity(20);
        for (i, k) in corners.iter().enumerate() {
            let fi = i as f64;
            let next = corners[(i + 1) % 4];
            // the corner, knocked off on some
            let cut = 0.12 + 0.3 * hash(seed + fi * 1.7);
            let at = |u: f64| [k[0] + (next[0] - k[0]) * u, k[1] + (next[1] - k[1]) * u];
            pts.push(at(cut * 0.5));
            // the face split unevenly: notches and spurs along it
            let nrm = [(next[1] - k[1]) * 0.5, -(next[0] - k[0]) * 0.5];
            for j in 0..3 {
                let fj = j as f64;
                let u = cut * 0.5
                    + (1.0 - cut) * (fj + 0.3 + 0.4 * hash(seed * 1.3 + fi * 3.0 + fj)) / 3.0;
                let m = at(u);
                let out = (hash(seed * 3.7 + fi * 5.0 + fj * 1.9) - 0.5) * 0.36;
                pts.push([m[0] + nrm[0] * out, m[1] + nrm[1] * out]);
            }
            pts.push(at(1.0 - cut * 0.5));
        }
        let pts = pts
            .into_iter()
            .map(|p| {
                let (x, y) = (p[0] * r, p[1] * r * squash);
                [c[0] + x * co - y * s, c[1] + x * s + y * co]
            })
            .collect();
        Slab { c, r, pts, falling }
    }
    /// Inside its outline, grown by `grow` (1: as drawn).
    pub fn holds(&self, q: [f64; 2], grow: f64) -> bool {
        let rr = self.r * grow;
        if (q[0] - self.c[0]).abs() > rr || (q[1] - self.c[1]).abs() > rr {
            return false;
        }
        let q = [
            self.c[0] + (q[0] - self.c[0]) / grow,
            self.c[1] + (q[1] - self.c[1]) / grow,
        ];
        let mut inside = false;
        let n = self.pts.len();
        for i in 0..n {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            if (a[1] > q[1]) != (b[1] > q[1])
                && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
            {
                inside = !inside;
            }
        }
        inside
    }
}

/// Points the far water climbs for each metre of the dammed arm's rise.
pub const LIFT: f64 = 2.6;

/// The geometry of this frame: every outline, and so what lies in front of what.
pub struct Look<'a> {
    pub p: &'a Pose,
    pub water: f64,
    pub lake: f64,
    pub slabs: Vec<Slab>,
}

impl<'a> Look<'a> {
    pub fn new(p: &'a Pose) -> Look<'a> {
        let water = WATER_Y - p.surge * K * 0.7;
        Look {
            p,
            water,
            lake: 398.0 - p.head * LIFT,
            slabs: p.blocks.iter().map(|b| Slab::of(b, water)).collect(),
        }
    }
    /// The far water's edge at x: the arm's level, ruffled by the wind and the swell running along it.
    pub fn lake_y(&self, x: f64) -> f64 {
        let t = self.p.t;
        self.lake + 1.8 * (x * 0.045 + t * 0.8).sin() + 1.0 * (x * 0.12 - t * 1.9).sin()
    }
    /// The ice front's top: seracs moving right with the ice.
    pub fn ice_top(&self, x: f64) -> f64 {
        let u = x - self.p.moved * K * 0.25;
        let base = WATER_Y - ICE * K + 6.0;
        // seracs: towers broken apart by the crevasses, sharp-topped, each its own height
        let i = (u / SERAC).floor();
        let f = u / SERAC - i;
        let tall = 5.0 + 20.0 * hash(i * 1.31 + 7.0);
        let spike = tall * (1.0 - (2.0 * f - 1.0).abs()).powf(0.5);
        base + 8.0 - 10.0 * bumps(u, 26.0, 1.0) - spike + 10.0 * ((x - SHORE_X) / 60.0).max(0.0)
    }
    /// The peninsula's slope (its surface, design y) at x.
    pub fn slope(&self, x: f64) -> f64 {
        let rise = (x - SHORE_X + 6.0).max(0.0) * 3.0;
        // a rounded summit, not a ramp
        let top = 250.0;
        let y = WATER_Y - rise;
        let y = if y < top + 60.0 {
            top + 60.0 - (top + 60.0 - y).min(80.0) * 0.75
        } else {
            y
        };
        y - 6.0 * bumps(x, 18.0, 3.0)
    }
    /// The glacier's surface behind its front, rising toward the mountains.
    pub fn body_top(&self, x: f64) -> f64 {
        312.0 + (x + 40.0).max(0.0) * 0.36 - 5.0 * bumps(x, 22.0, 4.0)
    }
    pub fn ridge(&self, x: f64) -> f64 {
        let peaks = 70.0 * (-(x - 120.0).powi(2) / 2600.0).exp()
            + 50.0 * (-(x - 300.0).powi(2) / 1800.0).exp()
            + 35.0 * (-(x + 20.0).powi(2) / 1500.0).exp();
        285.0 - peaks - 18.0 * bumps(x, 30.0, 5.0)
    }
    pub fn hills(&self, x: f64) -> f64 {
        345.0 - 48.0 * bumps(x, 64.0, 6.0) - 0.08 * (x - 200.0)
    }

    /// The seep's mouth at the foot of a shut dam (its half-width in points), 0 when there is none.
    pub fn seep_hole(&self) -> f64 {
        if self.p.front < 0.0 || self.p.arch > 3.0 {
            return 0.0;
        }
        let k = (self.p.head / 18.0).min(1.4) + self.p.arch * 0.35;
        26.0 + 14.0 * k
    }
    /// The tunnel's mouth: in the ice, by the shore (a half ellipse on the water), or the seep's.
    pub fn in_tunnel(&self, q: [f64; 2]) -> bool {
        if self.p.front < 0.0 {
            return false;
        }
        let ax = SHORE_X + ARCH_X * K;
        let hole = self.seep_hole();
        let (hw, ah) = (
            (self.p.half * K).max(hole),
            (self.p.arch * K).max(hole * 0.8),
        );
        if hw <= 0.0 {
            return false;
        }
        let dx = (q[0] - ax) / hw.max(0.1);
        let dy = (WATER_Y - q[1]) / ah.max(0.1);
        q[1] <= self.water + 2.0 && dx * dx + dy * dy < 1.0
    }
    /// The ice front: left of its edge (or the pillar left on the shore), between its top and the water
    /// or the shore it rests on.
    pub fn in_ice(&self, q: [f64; 2]) -> bool {
        let edge = self.edge();
        let floor = if q[0] > SHORE_X - 6.0 {
            self.slope(q[0]).min(self.water)
        } else {
            self.water
        };
        let pillar = self.p.front < 0.0
            && q[0] > SHORE_X - self.p.pillar * K
            && q[0] < SHORE_X + 60.0
            && q[1] > self.ice_top(q[0]) + 34.0;
        let body = q[0] < edge && q[1] > self.ice_top(q[0]);
        (body || pillar) && q[1] < floor && !self.in_tunnel(q) && !self.behind_slab(q)
    }
    /// Where a falling slab is, with the crack round it: the ice behind is left dark.
    pub fn behind_slab(&self, q: [f64; 2]) -> bool {
        self.slabs.iter().any(|s| s.falling && s.holds(q, 1.2))
    }
    /// The ice's right edge: against the peninsula's slope while the dam stands, the front's cliff when
    /// there is a gap.
    pub fn edge(&self) -> f64 {
        if self.p.front >= 0.0 {
            SHORE_X + 60.0 + self.p.front * K
        } else {
            SHORE_X + self.p.front * K
        }
    }
    /// The channel after the roof has fallen, between the front and the wall left on the shore.
    pub fn in_gap(&self, q: [f64; 2]) -> bool {
        self.p.front < 0.0
            && q[0] > self.edge()
            && q[0] < SHORE_X - self.p.pillar * K
            && q[1] > self.ice_top(q[0]) + 6.0
            && q[1] < self.water
    }
    pub fn in_pen(&self, q: [f64; 2]) -> bool {
        q[1] > self.slope(q[0]) && q[1] < self.water && !self.in_ice(q) && !self.in_tunnel(q)
    }
    /// The glacier's upper surface, above the front.
    pub fn in_body(&self, q: [f64; 2]) -> bool {
        q[1] > self.body_top(q[0]) && q[1] <= self.ice_top(q[0]) + 1.0 && q[0] < SHORE_X - 20.0
    }
    fn hidden(&self, q: [f64; 2]) -> bool {
        self.in_body(q)
            || self.in_ice(q)
            || self.in_pen(q)
            || self.in_tunnel(q)
            || self.in_gap(q)
            || self.behind_slab(q)
            || q[1] > self.water
    }
    pub fn in_lake(&self, q: [f64; 2]) -> bool {
        q[1] > self.lake_y(q[0]) && !self.hidden(q)
    }
    pub fn in_hills(&self, q: [f64; 2]) -> bool {
        q[1] > self.hills(q[0]) && q[1] <= self.lake_y(q[0]) && !self.hidden(q)
    }
    pub fn in_mountains(&self, q: [f64; 2]) -> bool {
        q[1] > self.ridge(q[0]) && !self.in_hills(q) && !self.in_lake(q) && !self.hidden(q)
    }
}

/// The frame, back to front (on film the order only matters for which scratch crosses which).
pub fn draw(h: &mut Hand, p: &Pose) {
    let look = Look::new(p);
    let [x0, x1] = h.f.span_x();
    let [y0, y1] = h.f.span_y();
    let (x0, x1, y0, y1) = (x0 - 4.0, x1 + 4.0, y0 - 4.0, y1 + 4.0);
    sky(h, &look, [x0, y0], [x1, 330.0]);
    mountains(h, &look, x0, x1);
    far_side(h, &look, x0, x1);
    body(h, &look, x0);
    peninsula(h, &look, x1);
    front(h, &look, x0);
    water::tunnel(h, &look);
    water::gap(h, &look);
    water::seep(h, &look);
    water::canal(h, &look, [x0, look.water], [x1, y1]);
    water::blocks(h, &look);
    water::splashes(h, &look);
}

/// A dusk sky: the film left black but for a band of light washed in behind the mountains, inked straw and
/// rose, and the wind's long lens clouds scratched in.
fn sky(h: &mut Hand, l: &Look, lo: [f64; 2], hi: [f64; 2]) {
    let open = |q: [f64; 2]| q[1] < l.ridge(q[0]);
    let glow = |q: [f64; 2]| open(q) && q[1] > 160.0 + 40.0 * bumps(q[0], 60.0, 2.0);
    h.bleach([lo[0], 150.0], hi, 0.03, 5.0, 0.42, &glow);
    h.bleach([lo[0], 210.0], hi, 0.03, 5.0, 0.3, &glow);
    let line = |x: f64| 212.0 + 22.0 * bumps(x, 45.0, 13.0);
    h.ink([lo[0], 140.0], hi, 0.03, 8.0, STRAW, 0.6, &|q| {
        open(q) && q[1] > line(q[0])
    });
    h.ink([lo[0], 140.0], hi, 0.03, 8.0, VIOLET, 0.45, &|q| {
        open(q) && q[1] <= line(q[0]) + 14.0
    });
    // the clouds, a few scratched ellipses each, drifting east on the wind
    for (cx, cy, w) in [
        (80.0, 150.0, 120.0),
        (290.0, 95.0, 90.0),
        (200.0, 205.0, 70.0),
        (40.0, 60.0, 60.0),
    ] {
        let drift = (l.p.t * 0.8) % 60.0;
        for k in 0..3 {
            let rw = w * (1.0 - 0.22 * k as f64);
            let rh = 6.0 - 1.5 * k as f64;
            let pts: Vec<[f64; 2]> = (0..=16)
                .map(|i| {
                    let a = i as f64 / 16.0 * TAU;
                    [
                        cx + drift + rw * a.cos(),
                        cy - 4.0 * k as f64 + rh * a.sin(),
                    ]
                })
                .collect();
            h.scratch(&pts, 0.7);
        }
    }
    let _ = lo;
}

fn mountains(h: &mut Hand, l: &Look, x0: f64, x1: f64) {
    let ridge: Vec<[f64; 2]> = (0..=((x1 - x0) / 5.0) as usize)
        .map(|i| {
            let x = x0 + i as f64 * 5.0;
            [x, l.ridge(x)]
        })
        .collect();
    h.scratch(&ridge, 1.2);
    // snow down the slopes: scratched in lines, a pale blue ink over the black
    let snow = |q: [f64; 2]| l.in_mountains(q) && q[1] < l.ridge(q[0]) + 40.0;
    h.ink([x0, 150.0], [x1, 350.0], 1.25, 6.0, BLUE, 0.35, &snow);
    let mut x = x0;
    while x < x1 {
        let y = l.ridge(x) + 2.0;
        let len = 8.0 + 26.0 * hash(x * 0.37);
        if l.in_mountains([x, y + 3.0]) {
            let lean = if hash(x * 3.1) > 0.5 { 1.15 } else { 1.95 };
            h.tick([x, y], lean + 0.2 * hash(x), len, 0.5);
        }
        x += 6.5;
    }
}

/// Beyond the ice: the Brazo Rico's far shore and its water, high or low.
fn far_side(h: &mut Hand, l: &Look, x0: f64, x1: f64) {
    let hills = |q: [f64; 2]| l.in_hills(q);
    h.ink([x0, 280.0], [x1, 420.0], 0.3, 7.0, LENGA, 0.6, &hills);
    let ridge: Vec<[f64; 2]> = (0..=((x1 - x0) / 6.0) as usize)
        .map(|i| {
            let x = x0 + i as f64 * 6.0;
            [x, l.hills(x)]
        })
        .filter(|q| !l.in_body(*q))
        .collect();
    for w in ridge.windows(2) {
        h.scratch(w, 0.7);
    }
    // the far forest: little trees in rows, the lower ones standing in the water when it is high
    let mut x = x0;
    let mut row = 0;
    while x < x1 {
        let top = l.hills(x);
        let y = top + 7.0 + 34.0 * hash(x * 1.3);
        let q = [x, y];
        if l.in_hills(q) {
            tree(h, q, 5.0 + 3.0 * hash(x), 0.5);
        } else if l.in_lake(q) && y < l.lake + 14.0 {
            // drowned: only the top shows
            h.tick([x, l.lake_y(x) + 0.5], -FRAC_PI_2, 3.5, 0.5);
        }
        x += 3.5 + 3.0 * hash(x + row as f64);
        row += 1;
    }
    let lake = |q: [f64; 2]| l.in_lake(q);
    let (lo, hi) = ([x0, l.lake - 2.0], [x1, WATER_Y]);
    // its water washed in broken rows, the swell's lines between them left dark
    let frame = (l.p.t * 24.0).floor();
    let rows = |q: [f64; 2]| {
        let row = ((q[1] - l.lake) / 2.6).floor();
        lake(q) && hash(row * 1.7 + (q[0] / 26.0 + row * 0.4).floor() * 0.31) > 0.38
    };
    h.bleach(lo, hi, 0.0, 2.0, 0.3, &rows);
    h.ink(lo, hi, 0.0, 5.0, MILK, 0.6, &lake);
    // the high water's edge along the hills, and wind on the arm
    let edge: Vec<[f64; 2]> = (0..=((x1 - x0) / 6.0) as usize)
        .map(|i| {
            let x = x0 + i as f64 * 6.0;
            [x, l.lake_y(x)]
        })
        .filter(|q| l.in_lake([q[0], q[1] + 2.0]))
        .collect();
    // scratched hard and wavering, so the line is seen to climb the hills while the dam holds
    for w in edge.windows(2) {
        let j = hash(w[0][0] * 0.37 + frame * 0.11) - 0.5;
        h.scratch(&[w[0], [w[1][0], w[1][1] + j]], 1.4);
    }
    // what the rising water lifts off the shore: drift and broken ice riding its edge
    for k in 0..28 {
        let kf = k as f64;
        let x = x0 + (x1 - x0) * hash(kf * 2.17) + l.p.t * 2.0 * (hash(kf * 0.3) - 0.5);
        if l.in_lake([x, l.lake_y(x) + 2.0]) {
            let y = l.lake_y(x) + 1.0 + 2.0 * hash(kf * 5.0);
            h.tick(
                [x, y],
                0.2 * (hash(kf) - 0.5),
                3.0 + 6.0 * hash(kf * 1.1),
                1.0,
            );
            if hash(kf * 3.3) > 0.6 {
                h.prick([x + 4.0, y - 1.0], 1.3);
            }
        }
    }
    // the band just under it, the water's newest strip, bleached brighter
    let fresh = |q: [f64; 2]| lake(q) && q[1] < l.lake_y(q[0]) + 5.0;
    h.bleach(lo, [hi[0], l.lake + 8.0], 0.0, 1.6, 0.45, &fresh);
    for k in 0..14 {
        let y = l.lake + 4.0 + 3.0 * k as f64;
        let x = x0 + (x1 - x0) * hash(k as f64 * 3.1 + (l.p.t * 8.0).floor() * 0.01);
        if l.in_lake([x, y]) {
            h.scratch(&[[x, y], [x + 8.0 + 8.0 * hash(k as f64), y]], 0.45);
        }
    }
}

/// A lenga: a trunk and its tilted branches, scratched in five strokes.
fn tree(h: &mut Hand, foot: [f64; 2], tall: f64, w: f64) {
    h.tick(foot, -FRAC_PI_2, tall, w);
    for k in 0..2 {
        let y = foot[1] - tall * (0.4 + 0.25 * k as f64);
        h.tick([foot[0], y], -2.4, tall * 0.4, w * 0.8);
        h.tick([foot[0], y - 1.0], -0.74, tall * 0.4, w * 0.8);
    }
}

/// The glacier's surface above the front, going back to the icefield: crevasse rows coming toward you,
/// scratched on black, a thin wash of bleach and blue between them.
fn body(h: &mut Hand, l: &Look, x0: f64) {
    let inb = |q: [f64; 2]| l.in_body(q);
    let (lo, hi) = ([x0, 300.0], [SHORE_X, 420.0]);
    h.bleach(lo, hi, 0.15, 4.0, 0.3, &inb);
    h.ink(lo, hi, 0.15, 6.0, BLUE, 0.55, &inb);
    // the rows: closer together the further back, moving forward as the ice flows
    let flow = if l.p.moving { l.p.t * 0.05 } else { 0.0 };
    for k in 0..12 {
        let f = ((k as f64 + flow) % 12.0) / 12.0;
        let depth = f * f;
        let mut x = x0;
        let mut pts = Vec::new();
        while x < SHORE_X {
            let y = l.body_top(x)
                + depth * (l.ice_top(x) - l.body_top(x))
                + 2.0 * bumps(x, 7.0, k as f64);
            if l.in_body([x, y]) && hash(x * 0.1 + k as f64) > 0.12 {
                pts.push([x, y]);
            } else {
                if pts.len() > 1 {
                    h.scratch(&pts, 0.4 + 0.5 * depth);
                }
                pts.clear();
            }
            x += 7.0;
        }
        if pts.len() > 1 {
            h.scratch(&pts, 0.4 + 0.5 * depth);
        }
    }
}

fn peninsula(h: &mut Hand, l: &Look, x1: f64) {
    let inp = |q: [f64; 2]| l.in_pen(q);
    let (lo, hi) = ([SHORE_X - 20.0, 230.0], [x1, l.water]);
    // the forest's ink lies over the whole slope, and shows only where the needle has opened the black
    h.ink(lo, hi, -0.9, 6.0, LENGA, 0.8, &inp);
    // the shore's line and its rocks
    let shore: Vec<[f64; 2]> = (0..=((x1 - SHORE_X + 20.0) / 6.0) as usize)
        .map(|i| {
            let x = SHORE_X - 6.0 + i as f64 * 6.0;
            [x, l.slope(x)]
        })
        .filter(|q| !l.in_ice([q[0], q[1] + 3.0]))
        .collect();
    h.scratch(&shore, 1.0);
    // the forest, row on row up the slope
    let mut y = l.water - 6.0;
    let mut r = 0;
    while y > 240.0 {
        let mut x = SHORE_X + (y - l.water).abs() / 3.0 + 4.0 * hash(r as f64);
        while x < x1 {
            if l.in_pen([x, y]) && l.in_pen([x, y - 9.0]) && !walkway_at(x, y) {
                tree(h, [x, y], 9.0 + 4.0 * hash(x * y), 0.6);
            }
            x += 8.0 + 4.0 * hash(x + y);
        }
        y -= 9.0;
        r += 1;
    }
    walkway(h, l);
}

/// The walkways' path across the slope (design points): two runs and a landing.
const WALK: [[f64; 2]; 4] = [
    [318.0, 578.0],
    [352.0, 552.0],
    [372.0, 560.0],
    [430.0, 520.0],
];

fn walkway_at(x: f64, y: f64) -> bool {
    WALK.windows(2).any(|w| {
        let (a, b) = (w[0], w[1]);
        if x < a[0] - 4.0 || x > b[0] + 4.0 {
            return false;
        }
        let u = ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
        let wy = a[1] + (b[1] - a[1]) * u;
        (y - wy).abs() < 13.0
    })
}

/// The walkways and the people on them, watching.
fn walkway(h: &mut Hand, l: &Look) {
    h.scratch(&WALK, 1.0);
    let rail: Vec<[f64; 2]> = WALK.iter().map(|q| [q[0], q[1] - 6.0]).collect();
    h.scratch(&rail, 0.6);
    for w in WALK.windows(2) {
        for k in 0..5 {
            let u = k as f64 / 5.0;
            let q = [
                w[0][0] + (w[1][0] - w[0][0]) * u,
                w[0][1] + (w[1][1] - w[0][1]) * u,
            ];
            h.tick(q, -FRAC_PI_2, 6.0, 0.5);
        }
    }
    // the watchers: more of them while the water roars
    let crowd = 4 + (l.p.flow / 2500.0).min(8.0) as usize;
    for k in 0..crowd {
        let u = hash(k as f64 * 7.7);
        let x = 320.0 + 108.0 * u;
        let i = if x < 352.0 {
            0
        } else if x < 372.0 {
            1
        } else {
            2
        };
        let (a, b) = (WALK[i], WALK[i + 1]);
        let v = ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
        let y = a[1] + (b[1] - a[1]) * v - 1.0;
        h.tick([x, y], -FRAC_PI_2, 6.5, 0.75);
        h.prick([x, y - 8.0], 1.3);
    }
}

/// The front: a wall of bleached, blue-inked ice, its crevasses scratched down it and moving with it.
fn front(h: &mut Hand, l: &Look, x0: f64) {
    let ini = |q: [f64; 2]| l.in_ice(q);
    let (lo, hi) = ([x0, 360.0], [SHORE_X + 40.0, l.water]);
    h.bleach(lo, hi, FRAC_PI_2, 2.6, 0.85, &ini);
    h.ink(lo, hi, FRAC_PI_2, 4.0, BLUE, 0.5, &ini);
    // the deep blue low on the face and in the shade by the shore
    h.ink(lo, hi, FRAC_PI_2, 6.0, VIOLET, 0.3, &|q| {
        ini(q) && q[1] > l.water - 46.0 - 8.0 * bumps(q[0], 14.0, 12.0)
    });
    // the crevasses, each moving right with the ice
    let shift = (l.p.moved * K * 0.25) % 9.0;
    let mut x = x0 - 9.0 + shift;
    let edge = l.edge();
    while x < edge.max(SHORE_X) + 30.0 {
        let k = ((x - shift) / 9.0).round();
        let top = l.ice_top(x);
        let len = 30.0 + 120.0 * hash(k * 1.7);
        let start = top + 4.0 + 20.0 * hash(k * 2.3);
        let mut pts = Vec::with_capacity(20);
        let mut y = start;
        while y < start + len {
            let q = [x + 2.0 * (hash(k + y * 0.1) - 0.5), y];
            if l.in_ice(q) {
                pts.push(q);
            } else {
                break;
            }
            y += 12.0;
        }
        if pts.len() > 1 {
            h.scratch(&pts, 0.5 + 0.5 * hash(k * 5.1));
        }
        x += 9.0;
    }
    seracs(h, l, x0, edge);
    // the face's foot at the water, cut by the waves
    let foot: Vec<[f64; 2]> = (0..=((edge - x0) / 6.0).max(0.0) as usize)
        .map(|i| [x0 + i as f64 * 6.0, l.water - 1.5])
        .filter(|q| l.in_ice([q[0], q[1] - 2.0]))
        .collect();
    h.scratch(&foot, 0.8);
}

/// The crest broken into seracs: a deep crevasse inked dark down from each notch between two towers, and
/// the towers' sharp tops scratched.
fn seracs(h: &mut Hand, l: &Look, x0: f64, edge: f64) {
    let u0 = l.p.moved * K * 0.25;
    let first = ((x0 - u0) / SERAC).floor();
    let last = ((edge - u0) / SERAC).ceil();
    let mut i = first;
    while i <= last {
        let xn = u0 + i * SERAC;
        // a crevasse in some notches only, each its own depth
        if hash(i * 4.3 + 1.0) < 0.4 {
            i += 1.0;
            continue;
        }
        let top = l.ice_top(xn);
        let deep = 12.0 + 40.0 * hash(i * 2.7 + 3.0);
        let w = 1.6 + 1.6 * hash(i * 0.9);
        let crack = |q: [f64; 2]| {
            let d = (q[1] - top) / deep;
            d > -0.2 && d < 1.0 && (q[0] - xn).abs() < w * (1.0 - d) && l.in_ice(q)
        };
        let (lo, hi) = ([xn - w - 1.0, top - 6.0], [xn + w + 1.0, top + deep]);
        h.ink(lo, hi, FRAC_PI_2, 1.5, LENGA, 0.9, &crack);
        h.ink(lo, hi, FRAC_PI_2, 1.5, BLUE, 0.9, &crack);
        i += 1.0;
    }
    let tops: Vec<[f64; 2]> = (0..=((edge - x0) / 1.5).max(0.0) as usize)
        .map(|i| {
            let x = x0 + i as f64 * 1.5;
            [x, l.ice_top(x)]
        })
        .collect();
    h.scratch(&tops, 1.1);
}
