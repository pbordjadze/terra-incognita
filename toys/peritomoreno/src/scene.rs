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
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Where the ice touches the shore, and the main lake's surface (design points).
pub const SHORE_X: f64 = 292.0;
pub const WATER_Y: f64 = 600.0;
/// Design points a metre.
pub const K: f64 = 3.2;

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
    pub blocks: Vec<Block>,
    /// splashes: where (design x), how big (m), and how long ago (s)
    pub splashes: Vec<[f64; 3]>,
}

fn hash(x: f64) -> f64 {
    let s = (x * 12.9898).sin() * 43_758.545;
    s - s.floor()
}

/// A smooth bumpy line through hashed knots `gap` apart.
fn bumps(x: f64, gap: f64, seed: f64) -> f64 {
    let i = (x / gap).floor();
    let f = x / gap - i;
    let w = f * f * (3.0 - 2.0 * f);
    let a = hash(i + seed * 17.0);
    let b = hash(i + 1.0 + seed * 17.0);
    a + (b - a) * w
}

/// The geometry of this frame: every outline, and so what lies in front of what.
pub struct Look<'a> {
    pub p: &'a Pose,
    pub water: f64,
    pub lake: f64,
}

impl<'a> Look<'a> {
    pub fn new(p: &'a Pose) -> Look<'a> {
        Look {
            p,
            water: WATER_Y - p.surge * K * 0.7,
            lake: 398.0 - p.head * 2.4,
        }
    }
    /// The ice front's top: seracs moving right with the ice.
    pub fn ice_top(&self, x: f64) -> f64 {
        let u = x - self.p.moved * K * 0.25;
        let base = WATER_Y - ICE * K + 6.0;
        base - 16.0 * bumps(u, 13.0, 1.0) - 8.0 * bumps(u, 4.5, 2.0)
            + 10.0 * ((x - SHORE_X) / 60.0).max(0.0)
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
        352.0 - 30.0 * bumps(x, 70.0, 6.0) - 0.08 * (x - 200.0)
    }

    /// The tunnel's mouth: in the ice, by the shore (a half ellipse on the water).
    pub fn in_tunnel(&self, q: [f64; 2]) -> bool {
        if self.p.front < 0.0 || self.p.arch <= 0.0 {
            return false;
        }
        let ax = SHORE_X + ARCH_X * K;
        let (hw, ah) = (self.p.half * K, self.p.arch * K);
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
        (body || pillar) && q[1] < floor && !self.in_tunnel(q)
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
            || q[1] > self.water
    }
    pub fn in_lake(&self, q: [f64; 2]) -> bool {
        q[1] > self.lake && !self.hidden(q)
    }
    pub fn in_hills(&self, q: [f64; 2]) -> bool {
        q[1] > self.hills(q[0]) && q[1] <= self.lake && !self.hidden(q)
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
    tunnel(h, &look);
    gap(h, &look);
    canal(h, &look, [x0, look.water], [x1, y1]);
    blocks(h, &look);
    splashes(h, &look);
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
            h.tick([x, l.lake + 0.5], -FRAC_PI_2, 3.5, 0.5);
        }
        x += 3.5 + 3.0 * hash(x + row as f64);
        row += 1;
    }
    let lake = |q: [f64; 2]| l.in_lake(q);
    let (lo, hi) = ([x0, l.lake - 2.0], [x1, WATER_Y]);
    h.bleach(lo, hi, 0.0, 3.5, 0.42, &lake);
    h.ink(lo, hi, 0.0, 5.0, MILK, 0.6, &lake);
    // the high water's edge along the hills, and wind on the arm
    let edge: Vec<[f64; 2]> = (0..=((x1 - x0) / 6.0) as usize)
        .map(|i| [x0 + i as f64 * 6.0, l.lake])
        .filter(|q| l.in_lake([q[0], q[1] + 2.0]))
        .collect();
    for w in edge.windows(2) {
        h.scratch(w, 0.9);
    }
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
        let mut pts = Vec::with_capacity(12);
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
    // the seracs along the top
    let tops: Vec<[f64; 2]> = (0..=((edge - x0) / 4.0).max(0.0) as usize)
        .map(|i| {
            let x = x0 + i as f64 * 4.0;
            [x, l.ice_top(x)]
        })
        .collect();
    h.scratch(&tops, 1.0);
    // the face's foot at the water, cut by the waves
    let foot: Vec<[f64; 2]> = (0..=((edge - x0) / 6.0).max(0.0) as usize)
        .map(|i| [x0 + i as f64 * 6.0, l.water - 1.5])
        .filter(|q| l.in_ice([q[0], q[1] - 2.0]))
        .collect();
    h.scratch(&foot, 0.8);
}

/// The tunnel: dark inside, the Brazo Rico's light at its far end, and its water pouring out toward you.
fn tunnel(h: &mut Hand, l: &Look) {
    if l.p.front < 0.0 || l.p.arch <= 0.0 {
        return;
    }
    let ax = SHORE_X + ARCH_X * K;
    let (hw, ah) = (l.p.half * K, l.p.arch * K);
    // the arch's edge, scratched hard
    let arch: Vec<[f64; 2]> = (0..=24)
        .map(|i| {
            let a = PI * i as f64 / 24.0;
            [ax - hw * a.cos(), WATER_Y - ah * a.sin()]
        })
        .filter(|q| q[1] <= l.water + 1.0)
        .collect();
    h.scratch(&arch, 1.3);
    // the far mouth: smaller, higher, its water standing at the Brazo Rico's level
    let far_h = ah * 0.42;
    let far_w = hw * 0.42;
    let far_y = (WATER_Y - l.p.head * K * 0.5).min(l.water);
    let in_far = |q: [f64; 2]| {
        let dx = (q[0] - ax) / far_w.max(0.1);
        let dy = (far_y - q[1]) / far_h.max(0.1);
        dx * dx + dy * dy < 1.0 && q[1] <= far_y
    };
    let (lo, hi) = ([ax - hw, WATER_Y - ah], [ax + hw, l.water]);
    h.bleach(lo, hi, 0.0, 2.0, 0.75, &in_far);
    h.ink(lo, hi, 0.0, 3.0, MILK, 0.45, &in_far);
    // the water: a white race from the far mouth down to the near, frames apart moving toward you
    let rush = (l.p.flow / 9000.0).clamp(0.08, 1.0);
    let foam = |q: [f64; 2]| {
        let u = ((q[1] - far_y) / (l.water - far_y).max(1.0)).clamp(0.0, 1.0);
        let w = far_w + (hw - far_w) * u;
        let band = (l.water - far_y) * (0.25 + 0.5 * rush) + 6.0;
        q[1] > l.water - band * (1.0 - ((q[0] - ax) / w.max(1.0)).powi(2)).max(0.0)
            && (q[0] - ax).abs() < w * (0.6 + 0.4 * rush)
            && l.in_tunnel(q)
    };
    h.bleach(lo, hi, 0.0, 2.2, 0.55 + 0.4 * rush, &foam);
    h.ink(lo, hi, 0.0, 4.0, MILK, 0.25, &foam);
    let n = (6.0 + 22.0 * rush) as usize;
    for k in 0..n {
        let s = hash(k as f64 * 3.3);
        let ph = (l.p.t * (0.9 + 1.4 * rush) + s) % 1.0;
        let y = far_y + (l.water - far_y) * ph;
        let x = ax + (s - 0.5) * 2.0 * (far_w + (hw - far_w) * ph) * 0.8;
        h.scratch(&[[x, y], [x + (x - ax) * 0.08, y + 6.0 + 14.0 * rush]], 0.7);
    }
}

/// After the roof falls: the channel between the front and the wall left on the shore, the arm still
/// pouring through while it is higher.
fn gap(h: &mut Hand, l: &Look) {
    if l.p.front >= 0.0 {
        return;
    }
    let left = l.edge();
    let right = SHORE_X - l.p.pillar * K;
    if right - left < 1.0 {
        return;
    }
    let ing = |q: [f64; 2]| l.in_gap(q);
    let (lo, hi) = ([left, 380.0], [right, l.water]);
    // the dark channel, its water inked to show where it is scratched; the far arm's light at its top
    h.ink(lo, hi, 0.0, 6.0, MILK, 0.7, &ing);
    let far = l.lake.max(l.ice_top((left + right) * 0.5) + 8.0);
    let band = 10.0 + l.p.head * 2.0;
    h.bleach(lo, hi, 0.0, 2.5, 0.55, &|q| ing(q) && q[1] < far + band);
    // the water running down the channel toward you, faster while the arm is higher
    let n = (8.0 + l.p.head * 2.0) as usize;
    let speed = 0.4 + 0.12 * l.p.head;
    for k in 0..n {
        let s = hash(k as f64 * 5.9);
        let ph = (l.p.t * speed + s) % 1.0;
        let x = left + (right - left) * (0.1 + 0.8 * hash(k as f64 * 1.7));
        let y = far + (l.water - far) * ph;
        h.scratch(
            &[[x, y], [x + (s - 0.5) * 2.0, y + 6.0 + 10.0 * ph]],
            0.5 + 0.5 * ph,
        );
    }
    // its walls, scratched
    h.scratch(&[[left, l.ice_top(left)], [left - 2.0, l.water]], 1.1);
    h.scratch(
        &[[right, l.ice_top(right) + 34.0], [right + 2.0, l.water]],
        1.0,
    );
}

/// The Canal de los Témpanos in front: dark water, milky where the light catches it, the ice mirrored in
/// it, and the fan of the outflow spreading toward you.
fn canal(h: &mut Hand, l: &Look, lo: [f64; 2], hi: [f64; 2]) {
    let frame = (l.p.t * 24.0).floor();
    let water = |q: [f64; 2]| q[1] > l.water;
    // the ink over all of it shows on the scratches; a thin wash where the light lies on the water
    h.ink(lo, hi, 0.0, 7.0, MILK, 0.7, &water);
    h.bleach(lo, hi, 0.0, 6.0, 0.12, &|q| {
        water(q) && bumps(q[0] * 0.3 + q[1], 14.0, 7.0) > 0.62
    });
    // the front's reflection: broken vertical washes under the ice
    let edge = SHORE_X + l.p.front.max(0.0) * K;
    let refl = |q: [f64; 2]| {
        q[1] > l.water + 2.0
            && q[1] < l.water + 30.0 + 80.0 * hash((q[0] / 4.0).floor())
            && q[0] < edge
            && hash((q[0] / 4.0).floor() * 1.7 + (q[1] / 9.0).floor() * 0.31 + frame * 0.013) > 0.45
    };
    h.bleach(
        [lo[0], l.water],
        [edge, l.water + 110.0],
        FRAC_PI_2,
        2.2,
        0.13,
        &refl,
    );
    h.ink(
        [lo[0], l.water],
        [edge, l.water + 110.0],
        FRAC_PI_2,
        4.0,
        BLUE,
        0.45,
        &refl,
    );
    // the ripples, scratched new every frame
    for k in 0..70 {
        let s = hash(k as f64 * 1.37 + frame * 0.013);
        let row = hash(k as f64 * 7.1);
        let y = l.water + 6.0 + (hi[1] - l.water) * row * row;
        let x = lo[0] + (hi[0] - lo[0]) * s;
        let len = 6.0 + 26.0 * row;
        h.scratch(&[[x, y], [x + len, y + 0.5]], 0.4 + 0.6 * row);
    }
    // the outflow: lines fanning out from the tunnel or the gap toward the viewer
    let src = if l.p.front >= 0.0 {
        SHORE_X + ARCH_X * K
    } else {
        SHORE_X + (l.p.front - l.p.pillar) * K * 0.5
    };
    let rush = (l.p.flow / 9000.0).clamp(0.0, 1.0);
    let n = (rush * 30.0) as usize;
    for k in 0..n {
        let s = hash(k as f64 * 2.7);
        let ph = (l.p.t * 0.7 + s) % 1.0;
        let ang = FRAC_PI_2 + (s - 0.5) * 2.2;
        let r = 10.0 + 220.0 * ph;
        let a = [
            src + ang.cos() * r * 1.4,
            l.water + 4.0 + ang.sin() * r * 0.8,
        ];
        let b = [a[0] + ang.cos() * 12.0, a[1] + ang.sin() * 8.0];
        h.scratch(&[a, b], 0.9 * (1.0 - ph) + 0.3);
    }
    // the boil where it comes out: curls of foam scratched in a heap, new every frame
    let curls = (rush * 60.0) as usize;
    for k in 0..curls {
        let a = hash(k as f64 * 1.3 + frame * 0.07) * TAU;
        let r = hash(k as f64 * 2.9 + frame * 0.11).sqrt();
        let c = [
            src + a.cos() * r * (30.0 + 70.0 * rush),
            l.water + 3.0 + (a.sin() * 0.5 + 0.5) * r * (10.0 + 40.0 * rush),
        ];
        let pts: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let b = a + i as f64 * 0.9;
                [c[0] + b.cos() * 3.5, c[1] + b.sin() * 2.0]
            })
            .collect();
        h.scratch(&pts, 0.8);
    }
}

/// The blocks, falling and afloat: bleached, inked, outlined by the needle.
fn blocks(h: &mut Hand, l: &Look) {
    for b in &l.p.blocks {
        let c = [
            SHORE_X + b.x * K,
            if b.wet < 0.0 {
                WATER_Y - b.y * K
            } else {
                l.water + 4.0 - b.vy * b.wet * 3.0
            },
        ];
        let r = b.size
            * K
            * if b.wet < 0.0 {
                0.5
            } else {
                0.5 / (1.0 + 0.4 * b.wet)
            };
        let (s, co) = b.turn.sin_cos();
        let corner = |i: usize| {
            let a = i as f64 * FRAC_PI_2 + 0.2 * hash(b.seed as f64 + i as f64);
            let rr = r * (0.8 + 0.35 * hash(b.seed as f64 * 0.7 + i as f64));
            let (x, y) = (
                rr * a.cos(),
                rr * a.sin() * if b.wet < 0.0 { 1.0 } else { 0.55 },
            );
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        };
        let pts: Vec<[f64; 2]> = (0..=4).map(|i| corner(i % 4)).collect();
        let inside = |q: [f64; 2]| {
            (0..4).all(|i| {
                let (a, bq) = (pts[i], pts[i + 1]);
                (bq[0] - a[0]) * (q[1] - a[1]) - (bq[1] - a[1]) * (q[0] - a[0]) >= 0.0
            })
        };
        let (lo, hi) = (
            [c[0] - r * 1.5, c[1] - r * 1.5],
            [c[0] + r * 1.5, c[1] + r * 1.5],
        );
        h.bleach(lo, hi, 0.7, 2.2, 0.85, &inside);
        h.ink(lo, hi, 0.7, 3.0, BLUE, 0.6, &inside);
        h.scratch(&pts, 0.9);
    }
}

/// Splashes where blocks hit the water: spray pricked into the film and rings scratched round.
fn splashes(h: &mut Hand, l: &Look) {
    for s in &l.p.splashes {
        let (x, size, age) = (s[0], s[1], s[2]);
        let k = (size / 10.0).clamp(0.4, 2.5);
        if age < 1.2 {
            let n = (10.0 * k) as usize;
            for i in 0..n {
                let u = hash(x + i as f64 * 1.9);
                let v = hash(x * 0.3 + i as f64 * 4.1);
                let vx = (u - 0.5) * 60.0 * k;
                let vy = (50.0 + 70.0 * v) * k;
                let y = l.water - vy * age + 0.5 * 160.0 * age * age;
                if y < l.water {
                    h.prick([x + vx * age, y], 1.0 + 1.6 * v);
                }
            }
        }
        if age < 3.0 {
            let rr = (12.0 + 50.0 * age) * k;
            let pts: Vec<[f64; 2]> = (0..=18)
                .map(|i| {
                    let a = PI * i as f64 / 18.0;
                    [x - rr * a.cos(), l.water + 3.0 + rr * 0.22 * a.sin()]
                })
                .collect();
            h.scratch(&pts, 0.9 * (1.0 - age / 3.0) + 0.2);
        }
    }
}
