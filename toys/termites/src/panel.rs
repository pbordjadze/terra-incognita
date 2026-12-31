//! The display: a vacuum fluorescent panel made for this one game, as Bandai's FL tabletop games each had
//! their own. Every picture it can show is a fixed segment, a phosphor-coated anode laid on the glass in
//! the factory, lit or dark and never anything else: the sun has seven places along its arc, a worker a
//! few places and two poses, the comb's every lobe three versions (sound, browned, furred). Their colours are
//! their phosphors' and the filters printed over them (the cyan of zinc oxide, a red-orange, green, blue
//! and yellow, as MAME's notes list the FL games' colours). Nothing moves smoothly: things step from one
//! segment to the next.
//!
//! Units: the panel is 100 wide and 210 tall, y down. `Panel::new` lays out every segment once.

use crate::mound::DOORS;

/// A phosphor colour, as seen lit (straight RGB, 0..1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Cyan,
    Red,
    Green,
    Blue,
    Yellow,
}

impl Ink {
    pub fn rgb(self) -> [f32; 3] {
        // MAME's VFD colours (hh_ucom4.cpp): #80fff8, #ff4820, #50ff30, #4840ff, #ffff48
        match self {
            Ink::Cyan => [0.50, 1.0, 0.97],
            Ink::Red => [1.0, 0.28, 0.13],
            Ink::Green => [0.31, 1.0, 0.19],
            Ink::Blue => [0.32, 0.30, 1.0],
            Ink::Yellow => [1.0, 1.0, 0.28],
        }
    }
}

/// One stroke of a segment's anode: a round-ended bar from `a` to `b`, half as wide as `r` (or a ring).
#[derive(Clone, Copy, Debug)]
pub struct Cap {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    /// a ring's width (0: a filled bar)
    pub ring: f32,
}

/// A segment: its strokes (a range of `Panel::caps`) and its phosphor.
#[derive(Clone, Debug)]
pub struct Seg {
    pub from: usize,
    pub to: usize,
    pub ink: Ink,
    /// how bright this anode came out of the factory (0.8..1): no two are quite the same
    pub gain: f32,
    /// how plainly its unlit phosphor shows (the sky's thinner anodes show less)
    pub ghost: f32,
    /// its height on the panel (the middle of its strokes), for the program's opening sweep
    pub y: f32,
}

/// Where things are, in panel units.
pub const W: f32 = 100.0;
pub const H: f32 = 210.0;
pub const GROUND: f32 = 112.0;
pub const NEST: [f32; 2] = [50.0, 171.0];
pub const NEST_R: [f32; 2] = [43.0, 32.0];

/// How much larger things in the nest are drawn than the first layout's.
pub const NS: f32 = 1.65;
/// Each tunnel's place.
pub const DOOR_AT: [[f32; 2]; DOORS] = [
    [50.0, 42.5],
    [36.1, 74.0],
    [67.8, 90.0],
    [34.2, 118.5],
    [50.0, 124.0],
    [65.8, 118.5],
];
/// Steps of air drawn along each channel, and the sun's places across the sky.
pub const STEPS: usize = 5;
pub const SUNS: usize = 7;
pub const MOONS: usize = 4;
pub const MUSHROOMS: usize = 10;
pub const CLOUDS: usize = 3;
/// Frames of the stale air's drifting haze.
pub const STALE_FRAMES: usize = 3;
/// Steps of the chimney's air carried on down into the nest, to the combs.
pub const NEST_STEPS: usize = 2;
pub const CARRY: usize = 9;

/// The mound's skin, from the left foot over the spire to the right.
pub const SKIN: [[f32; 2]; 13] = [
    [22.3, GROUND],
    [26.9, 97.0],
    [32.2, 81.0],
    [37.5, 65.0],
    [42.7, 52.0],
    [46.7, 44.0],
    [50.0, 40.5],
    [53.3, 44.0],
    [57.3, 52.0],
    [62.5, 65.0],
    [67.8, 81.0],
    [73.1, 97.0],
    [77.7, GROUND],
];

/// The three channels' paths (outer left, chimney, outer right), bottom to top.
pub fn channel(i: usize) -> [[f32; 2]; 2] {
    match i {
        0 => [[33.5, 113.0], [45.5, 57.0]],
        1 => [[50.0, 121.0], [50.0, 56.0]],
        _ => [[66.5, 113.0], [54.5, 57.0]],
    }
}

#[derive(Default)]
pub struct Ids {
    pub sun: Vec<usize>,
    pub moon: Vec<usize>,
    pub stars: Vec<usize>,
    /// three rows of four streaks
    pub wind: Vec<usize>,
    pub cloud: Vec<usize>,
    /// [channel][up?][warm?][step]
    pub air: Vec<usize>,
    /// the chimney's steps in the nest: [up?][warm?][step]
    pub nest_air: Vec<usize>,
    pub open: Vec<usize>,
    pub plug: Vec<usize>,
    /// [door][pose]
    pub digger: Vec<usize>,
    /// [door][pose]
    pub pellet: Vec<usize>,
    /// [comb][lobe][state: sound, brown, weed]
    pub lobe: Vec<usize>,
    /// [worker][pose]
    pub worker: Vec<usize>,
    /// [soldier][pose: head up, head down]
    pub soldier: Vec<usize>,
    /// what is going wrong at each comb: [comb][frame] for the heat's shimmer and the stale haze, [comb]
    /// for the frost and the dry cracks
    pub heat: Vec<usize>,
    pub stale: Vec<usize>,
    pub cold: Vec<usize>,
    pub crack: Vec<usize>,
    /// the lost comb carried out: [place] (a worker with a brown lump)
    pub carry: Vec<usize>,
    /// the weed's stalks: [comb][height]
    pub stalk: Vec<usize>,
    pub mushroom: Vec<usize>,
    /// mushrooms fruiting on the mound at a day survived
    pub fruit: Vec<usize>,
}

impl Ids {
    pub fn air(&self, ch: usize, up: bool, warm: bool, step: usize) -> usize {
        self.air[((ch * 2 + up as usize) * 2 + warm as usize) * STEPS + step]
    }
    pub fn nest_air(&self, up: bool, warm: bool, step: usize) -> usize {
        self.nest_air[((up as usize) * 2 + warm as usize) * NEST_STEPS + step]
    }
    pub fn lobe(&self, comb: usize, lobe: usize, state: usize) -> usize {
        self.lobe[(comb * 5 + lobe) * 3 + state]
    }
}

pub struct Panel {
    pub caps: Vec<Cap>,
    pub segs: Vec<Seg>,
    pub ids: Ids,
}

/// A builder's hand: strokes go into the segment being made.
struct Make {
    caps: Vec<Cap>,
    segs: Vec<Seg>,
    open: usize,
    ghost: f32,
}

impl Make {
    fn bar(&mut self, a: [f32; 2], b: [f32; 2], r: f32) {
        self.caps.push(Cap { a, b, r, ring: 0.0 });
    }
    fn dot(&mut self, c: [f32; 2], r: f32) {
        self.bar(c, c, r);
    }
    fn ring(&mut self, c: [f32; 2], r: f32, w: f32) {
        self.caps.push(Cap {
            a: c,
            b: c,
            r,
            ring: w,
        });
    }
    fn path(&mut self, pts: &[[f32; 2]], r: f32) {
        for w in pts.windows(2) {
            self.bar(w[0], w[1], r);
        }
    }
    /// Closes the strokes since the last segment into one, of `ink`.
    fn seg(&mut self, ink: Ink) -> usize {
        let n = self.segs.len();
        // a factory's spread of brightness, fixed per anode
        let h = ((n as u32).wrapping_mul(2654435761) >> 16) & 0xff;
        let caps = &self.caps[self.open..];
        let y =
            caps.iter().map(|c| (c.a[1] + c.b[1]) * 0.5).sum::<f32>() / caps.len().max(1) as f32;
        self.segs.push(Seg {
            from: self.open,
            to: self.caps.len(),
            ink,
            gain: 0.82 + 0.18 * h as f32 / 255.0,
            ghost: self.ghost,
            y,
        });
        self.open = self.caps.len();
        n
    }
}

fn lerp(a: [f32; 2], b: [f32; 2], u: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

fn add(a: [f32; 2], d: [f32; 2]) -> [f32; 2] {
    [a[0] + d[0], a[1] + d[1]]
}

/// A termite worker at `p`, facing `f` (±1), in `pose` 0 or 1 (legs swapped): head, thorax, abdomen, legs.
fn worker(m: &mut Make, p: [f32; 2], f: f32, pose: usize, s: f32) {
    let head = add(p, [1.5 * f * s, -0.15 * s]);
    m.dot(head, 0.62 * s);
    m.bar(
        add(p, [0.5 * f * s, 0.0]),
        add(p, [0.2 * f * s, 0.0]),
        0.45 * s,
    );
    m.bar(
        add(p, [-0.6 * f * s, 0.15 * s]),
        add(p, [-1.6 * f * s, 0.25 * s]),
        0.7 * s,
    );
    let k = if pose == 0 { 1.0 } else { -1.0 };
    for (i, dx) in [-0.5f32, 0.4, 1.0].iter().enumerate() {
        let swing = if i % 2 == 0 { k } else { -k } * 0.45;
        let top = add(p, [dx * f * s, 0.35 * s]);
        m.bar(top, add(top, [(swing + 0.1) * f * s, 1.0 * s]), 0.18 * s);
    }
}

/// A soldier: a big dark-red head with mandibles, raised (pose 0) or struck down on the floor (pose 1).
fn soldier(m: &mut Make, p: [f32; 2], f: f32, pose: usize) -> (usize, usize) {
    let s = 1.6;
    m.bar(
        add(p, [-0.4 * f * s, 0.2 * s]),
        add(p, [-1.8 * f * s, 0.35 * s]),
        0.75 * s,
    );
    m.bar(
        add(p, [0.1 * f * s, 0.0]),
        add(p, [0.6 * f * s, 0.0]),
        0.42 * s,
    );
    for dx in [-0.9f32, 0.0, 0.7] {
        let top = add(p, [dx * f * s, 0.35 * s]);
        m.bar(top, add(top, [0.25 * f * s, 1.0 * s]), 0.17 * s);
    }
    let body = m.seg(Ink::Cyan);
    let drop = if pose == 0 { -0.9 } else { 0.55 };
    let head = add(p, [1.7 * f * s, drop * s]);
    m.bar(head, add(head, [0.5 * f * s, 0.0]), 0.85 * s);
    let jaw = add(head, [1.3 * f * s, 0.1 * s]);
    m.bar(jaw, add(jaw, [0.9 * f * s, -0.4 * s]), 0.16 * s);
    m.bar(jaw, add(jaw, [0.9 * f * s, 0.45 * s]), 0.16 * s);
    let head = m.seg(Ink::Red);
    (body, head)
}

impl Panel {
    pub fn new() -> Panel {
        let mut m = Make {
            caps: Vec::with_capacity(1400),
            segs: Vec::with_capacity(420),
            open: 0,
            ghost: 0.45,
        };
        let mut ids = Ids::default();
        sky(&mut m, &mut ids);
        m.ghost = 1.0;
        air(&mut m, &mut ids);
        doors(&mut m, &mut ids);
        garden(&mut m, &mut ids);
        colony(&mut m, &mut ids);
        endings(&mut m, &mut ids);
        Panel {
            caps: m.caps,
            segs: m.segs,
            ids,
        }
    }
}

impl Default for Panel {
    fn default() -> Self {
        Panel::new()
    }
}

/// The sun's place for step `i` of `SUNS` (6 am .. 6 pm), the moon's likewise.
pub fn sun_at(i: usize) -> [f32; 2] {
    let a = std::f32::consts::PI * i as f32 / (SUNS - 1) as f32;
    [50.0 - 41.0 * a.cos(), 86.0 - 66.0 * a.sin()]
}

fn sky(m: &mut Make, ids: &mut Ids) {
    for i in 0..SUNS {
        let c = sun_at(i);
        m.dot(c, 3.2);
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4 + 0.2;
            let (s, co) = a.sin_cos();
            m.bar(
                add(c, [co * 5.0, s * 5.0]),
                add(c, [co * 6.9, s * 6.9]),
                0.45,
            );
        }
        ids.sun.push(m.seg(Ink::Red));
    }
    // the moon: a crescent at five places across the night
    for i in 0..MOONS {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / MOONS as f32;
        let c = [50.0 - 38.0 * a.cos(), 80.0 - 58.0 * a.sin()];
        let pts: Vec<[f32; 2]> = (0..=6)
            .map(|k| {
                let t = -1.3 + 2.6 * k as f32 / 6.0;
                [c[0] - 3.0 * t.cos(), c[1] + 3.0 * t.sin()]
            })
            .collect();
        m.path(&pts, 0.75);
        let inner: Vec<[f32; 2]> = (0..=4)
            .map(|k| {
                let t = -1.0 + 2.0 * k as f32 / 4.0;
                [c[0] - 1.6 * t.cos() - 0.4, c[1] + 2.3 * t.sin()]
            })
            .collect();
        m.path(&inner, 0.45);
        ids.moon.push(m.seg(Ink::Yellow));
    }
    let stars = [
        [12.0, 20.0],
        [24.0, 32.0],
        [37.0, 16.0],
        [63.0, 22.0],
        [79.0, 14.0],
        [88.0, 34.0],
        [70.0, 40.0],
    ];
    for s in stars {
        m.bar(add(s, [-1.0, 0.0]), add(s, [1.0, 0.0]), 0.3);
        m.bar(add(s, [0.0, -1.0]), add(s, [0.0, 1.0]), 0.3);
        ids.stars.push(m.seg(Ink::Cyan));
    }
    // the afternoon's wind: a row of streaks, lit one after another as a gust crosses
    for row in 0..1 {
        let y = 56.0 + row as f32 * 13.0;
        for k in 0..4 {
            let x = 6.0 + k as f32 * 24.0 + row as f32 * 4.0;
            let x = if (24.0..76.0).contains(&(x + 6.0)) {
                x + 50.0
            } else {
                x
            };
            m.path(
                &[
                    [x, y],
                    [x + 7.0, y - 0.6],
                    [x + 10.0, y - 2.2],
                    [x + 9.0, y - 3.8],
                ],
                0.4,
            );
            ids.wind.push(m.seg(Ink::Cyan));
        }
    }
    // a cloud at three places, crossing at noon
    for k in 0..CLOUDS {
        let c = [20.0 + k as f32 * 30.0, 21.0];
        for (dx, r) in [(-4.5f32, 2.8f32), (0.0, 4.0), (4.6, 3.0)] {
            m.ring(add(c, [dx, if r > 3.5 { -1.0 } else { 0.4 }]), r, 0.55);
        }
        m.bar(add(c, [-7.0, 3.3]), add(c, [7.4, 3.3]), 0.4);
        ids.cloud.push(m.seg(Ink::Blue));
    }
}

fn air(m: &mut Make, ids: &mut Ids) {
    for ch in 0..3 {
        let [lo, hi] = channel(ch);
        let d = [hi[0] - lo[0], hi[1] - lo[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let u = [d[0] / len, d[1] / len];
        let n = [-u[1], u[0]];
        for up in [false, true] {
            for warm in [false, true] {
                for s in 0..STEPS {
                    let c = lerp(lo, hi, (s as f32 + 0.5) / STEPS as f32);
                    // a chevron pointing the way the air goes; warm air drawn a little to one side of cool
                    let dir = if up { 1.0 } else { -1.0 };
                    let tip = add(c, [u[0] * 2.0 * dir, u[1] * 2.0 * dir]);
                    let back = [-u[0] * 2.0 * dir, -u[1] * 2.0 * dir];
                    let w = 3.0;
                    m.bar(
                        tip,
                        add(tip, [back[0] * 1.4 + n[0] * w, back[1] * 1.4 + n[1] * w]),
                        0.6,
                    );
                    m.bar(
                        tip,
                        add(tip, [back[0] * 1.4 - n[0] * w, back[1] * 1.4 - n[1] * w]),
                        0.6,
                    );
                    ids.air.push(m.seg(if warm { Ink::Red } else { Ink::Cyan }));
                }
            }
        }
    }
    // the chimney carried on down into the nest, to the combs: its chevrons lit in the nest's own warmth
    let (lo, hi) = ([50.0, 150.0], [50.0, 128.0]);
    for up in [false, true] {
        for warm in [false, true] {
            for s in 0..NEST_STEPS {
                let c = lerp(lo, hi, (s as f32 + 0.5) / NEST_STEPS as f32);
                let dir = if up { -1.0 } else { 1.0 };
                let tip = add(c, [0.0, 2.0 * dir]);
                m.bar(tip, add(tip, [3.0, -2.8 * dir]), 0.6);
                m.bar(tip, add(tip, [-3.0, -2.8 * dir]), 0.6);
                ids.nest_air
                    .push(m.seg(if warm { Ink::Red } else { Ink::Cyan }));
            }
        }
    }
}

fn doors(m: &mut Make, ids: &mut Ids) {
    for (i, &c) in DOOR_AT.iter().enumerate() {
        // open: a hollow ring, the hole through; plugged: the hole packed with pellets of wet soil, four
        // balls pressed into it (the ring's own place left dark round them)
        m.ring(c, 2.9, 0.75);
        ids.open.push(m.seg(Ink::Cyan));
        for d in [[-1.05f32, -0.95], [1.1, -0.85], [-0.95, 1.05], [1.05, 1.0]] {
            m.dot(add(c, d), 0.95);
        }
        ids.plug.push(m.seg(Ink::Red));
        // two builders at work beside it, in two poses, and the pellet of wet soil each carries
        let side = if c[0] < 50.0 { -1.0 } else { 1.0 };
        let side = if i == 0 || i == 4 { 1.0 } else { side };
        for pose in 0..2 {
            let a = add(
                c,
                [side * (5.2 + pose as f32 * 0.9), 2.0 - pose as f32 * 1.4],
            );
            worker(m, a, -side, pose, 0.95);
            let b = add(c, [-side * 4.6, -1.6 + pose as f32 * 1.0]);
            worker(m, b, side, 1 - pose, 0.85);
            ids.digger.push(m.seg(Ink::Cyan));
        }
        for pose in 0..2 {
            let p = add(
                c,
                [side * (3.0 + pose as f32 * 1.6), 0.8 - pose as f32 * 1.6],
            );
            m.dot(p, 0.85);
            ids.pellet.push(m.seg(Ink::Red));
        }
    }
}

/// The three fungus combs in the nest, each of five lobes, each lobe sound, browned or furred.
pub fn comb_at(c: usize) -> [f32; 2] {
    [[31.0, 185.0], [50.0, 189.0], [69.0, 185.0]][c]
}

fn lobe_at(c: usize, l: usize) -> [f32; 2] {
    let o = comb_at(c);
    let d = [
        [-3.6, 1.2],
        [-1.8, -1.9],
        [0.6, 0.6],
        [2.4, -1.6],
        [3.8, 1.4],
    ][l];
    add(o, [d[0] * NS, d[1] * NS])
}

fn garden(m: &mut Make, ids: &mut Ids) {
    for c in 0..3 {
        for l in 0..5 {
            let p = lobe_at(c, l);
            // sound: a plump lobe, its outline and the comb's folds inside it, as a segment's strokes
            let r = 1.75 * NS;
            m.ring(p, r, 0.42 * NS);
            m.path(
                &[
                    add(p, [-r * 0.55, 0.3]),
                    add(p, [-r * 0.2, -r * 0.35]),
                    add(p, [r * 0.15, 0.2]),
                    add(p, [r * 0.5, -r * 0.3]),
                ],
                0.32 * NS,
            );
            ids.lobe.push(m.seg(Ink::Yellow));
            // browned: shrunk and split
            m.bar(
                add(p, [-1.2 * NS, 0.3 * NS]),
                add(p, [-0.2 * NS, -0.9 * NS]),
                0.62 * NS,
            );
            m.bar(
                add(p, [0.3 * NS, 0.9 * NS]),
                add(p, [1.3 * NS, -0.2 * NS]),
                0.62 * NS,
            );
            ids.lobe.push(m.seg(Ink::Red));
            // furred: the weed fungus' threads standing out of it
            m.ring(p, 1.4 * NS, 0.4 * NS);
            for k in 0..5 {
                let a = k as f32 * 1.256 + l as f32;
                let (s, co) = a.sin_cos();
                m.bar(
                    add(p, [co * 1.85 * NS, s * 1.85 * NS]),
                    add(p, [co * 2.9 * NS, s * 2.9 * NS]),
                    0.22 * NS,
                );
            }
            ids.lobe.push(m.seg(Ink::Green));
        }
    }
    causes(m, ids);
}

/// What is going wrong, drawn at each comb, each its own shape: the heat's shimmer rising over it (red),
/// the chill's frost (blue), the stale air's mist lying over it (green), the drying's cracks in the floor
/// under it (red). Two frames of the shimmer and the mist, lit in turn, make them move.
fn causes(m: &mut Make, ids: &mut Ids) {
    for c in 0..3 {
        let o = comb_at(c);
        for f in 0..2 {
            for dx in [-5.5f32, 5.5] {
                let x = o[0] + dx + f as f32 * 0.9 - 0.45;
                let top = o[1] - 17.0 + f as f32 * 1.2;
                let pts: Vec<[f32; 2]> = (0..=6)
                    .map(|k| {
                        let y = o[1] - 8.5 - k as f32 * (o[1] - 8.5 - top) / 6.0;
                        let wob = if (k + f) % 2 == 0 { -0.75 } else { 0.75 };
                        [x + wob, y]
                    })
                    .collect();
                m.path(&pts, 0.42);
            }
            ids.heat.push(m.seg(Ink::Red));
        }
        // a six-armed frost star, its arms barbed
        let p = [o[0], o[1] - 12.5];
        for a in 0..3 {
            let t = a as f32 * std::f32::consts::FRAC_PI_3 + std::f32::consts::FRAC_PI_2;
            let (sn, co) = t.sin_cos();
            m.bar(
                add(p, [-co * 3.3, -sn * 3.3]),
                add(p, [co * 3.3, sn * 3.3]),
                0.36,
            );
            for end in [-1.0f32, 1.0] {
                let q = add(p, [end * co * 2.2, end * sn * 2.2]);
                for side in [-1.0f32, 1.0] {
                    let (s2, c2) = (t + side * 0.7).sin_cos();
                    m.bar(q, add(q, [end * c2 * 1.1, end * s2 * 1.1]), 0.26);
                }
            }
        }
        ids.cold.push(m.seg(Ink::Blue));
        // the stale air: a haze of fine dots hanging round the comb, three frames of it drifting slowly up
        for f in 0..STALE_FRAMES {
            for k in 0..9 {
                let h = ((k * 7 + c * 3) % 9) as f32 / 9.0;
                let x = o[0] - 8.0 + k as f32 * 2.0 + if k % 2 == 0 { 0.5 } else { -0.5 };
                let y = o[1] - 9.0 - h * 13.0 - f as f32 * 1.6;
                m.dot([x, y], 0.42);
            }
            ids.stale.push(m.seg(Ink::Green));
        }
        // the floor under the comb split as it dries
        let y = o[1] + 8.0;
        m.path(
            &[
                [o[0] - 7.0, y + 0.6],
                [o[0] - 4.0, y - 0.6],
                [o[0] - 1.5, y + 1.0],
                [o[0] + 1.5, y - 0.4],
                [o[0] + 4.5, y + 0.9],
                [o[0] + 7.0, y - 0.2],
            ],
            0.38,
        );
        m.path(&[[o[0] - 4.0, y - 0.6], [o[0] - 4.8, y + 2.6]], 0.3);
        m.path(&[[o[0] + 1.5, y - 0.4], [o[0] + 2.6, y + 2.8]], 0.3);
        ids.crack.push(m.seg(Ink::Red));
    }
}

fn colony(m: &mut Make, ids: &mut Ids) {
    // (the last two, near the walls, go deeper in when the colony is alarmed)
    let walkers = [
        ([29.0, 155.0], 1.0),
        ([69.0, 156.0], -1.0),
        ([50.0, 150.0], -1.0),
        ([40.0, 199.0], 1.0),
        ([13.0, 176.0], 1.0),
        ([86.0, 176.0], -1.0),
    ];
    for (p, f) in walkers {
        for pose in 0..2 {
            let q = add(p, [pose as f32 * f * 1.2, 0.0]);
            worker(m, q, f, pose, 1.3);
            ids.worker.push(m.seg(Ink::Cyan));
        }
    }
    let guards = [
        ([18.0, 160.0], 1.0),
        ([81.0, 160.0], -1.0),
        ([40.0, 145.0], -1.0),
    ];
    for (p, f) in guards {
        for pose in 0..2 {
            let (b, h) = soldier(m, p, f, pose);
            ids.soldier.push(b);
            ids.soldier.push(h);
        }
    }
}

fn endings(m: &mut Make, ids: &mut Ids) {
    // the lost comb carried out: from the nest up the chimney to the spire's top and down its side
    let route = [
        [50.0, 172.0],
        [50.0, 140.0],
        [50.0, 114.0],
        [50.0, 100.0],
        [50.0, 86.0],
        [50.0, 72.0],
        [50.0, 58.0],
        [51.5, 44.0],
        [57.0, 50.5],
    ];
    for (k, p) in route.iter().enumerate() {
        worker(m, add(*p, [-1.5, 2.6]), 1.0, k % 2, 0.95);
        m.seg(Ink::Cyan);
        m.dot(add(*p, [1.2, 0.2]), 1.5);
        m.dot(add(*p, [2.4, 1.1]), 1.0);
        let lump = m.seg(Ink::Red);
        ids.carry.push(lump);
    }
    // the weed's dark stalks rising from the furred combs
    for c in 0..3 {
        let o = comb_at(c);
        for k in 0..3 {
            let y0 = o[1] - 3.0 - k as f32 * 3.2;
            m.bar(
                [o[0] + 0.4 * k as f32, y0],
                [o[0] + 0.7 * k as f32 + 0.3, y0 - 2.4],
                0.42,
            );
            if k == 2 {
                m.bar([o[0] + 1.7, y0 - 2.4], [o[0] + 2.4, y0 - 3.6], 0.3);
            }
            ids.stalk.push(m.seg(Ink::Green));
        }
    }
    // mushrooms on the ground, one for each day the garden came through
    for k in 0..MUSHROOMS {
        let x = if k < 5 {
            19.0 - k as f32 * 3.6
        } else {
            81.0 + (k - 5) as f32 * 3.6
        };
        mushroom(m, [x, GROUND], 1.0);
        ids.mushroom.push(m.seg(Ink::Yellow));
    }
    for (k, x) in [44.0f32, 56.5, 38.5].iter().enumerate() {
        let y = SKIN_Y(*x) - 0.5;
        mushroom(m, [*x, y], 0.8 + 0.15 * k as f32);
        ids.fruit.push(m.seg(Ink::Yellow));
    }
}

/// Where the skin is, at `x`, on its left or right flank.
#[allow(non_snake_case)] // read as a function of the drawing, beside SKIN
fn SKIN_Y(x: f32) -> f32 {
    let pts = &SKIN;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
        if x >= lo && x <= hi && hi > lo {
            let u = (x - a[0]) / (b[0] - a[0]);
            return a[1] + (b[1] - a[1]) * u;
        }
    }
    GROUND
}

/// A Termitomyces mushroom standing at `p` (its foot): a tall stem, a peaked cap.
fn mushroom(m: &mut Make, p: [f32; 2], s: f32) {
    let top = add(p, [0.0, -4.6 * s]);
    m.bar(p, top, 0.5 * s);
    // the cap: a broad dome with the termite mushroom's pointed crown
    m.bar(
        add(top, [-2.3 * s, 0.2 * s]),
        add(top, [2.3 * s, 0.2 * s]),
        0.75 * s,
    );
    m.dot(add(top, [0.0, -0.7 * s]), 1.45 * s);
    m.dot(add(top, [0.0, -2.2 * s]), 0.55 * s);
}
