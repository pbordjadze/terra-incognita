//! The screen's picture: close on one seam of the nest. The far leaf above, its lower edge across the
//! frame; the near leaf below, its edge a gap away and rising as the ants win; across the gap the chains,
//! each ant gripping the waist of the one in front, the front one's jaws in the near leaf's edge, the back
//! ones standing on the far leaf. Behind, the forest sketched in chalk; in the corner the rain cloud drawn
//! stroke by stroke as the rain comes, and a tally of nests built.

use crate::ant::{ant, larva, Pose};
use crate::chalk;
use crate::dye::{Dye, LEAF, LEAF_OLD};
use crate::sim::{Ant, Nest, Stage, Who, RAIN_AT, SLOTS_MAX};
use crate::stand::{hash, Kind, Stand};

/// Where things are on this screen.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub size: [f32; 2],
    /// An ant's length, px.
    pub a: f32,
    /// The far leaf's edge, at the middle.
    pub seam: f32,
    pub slots: usize,
    pub ppp: f32,
}

impl Layout {
    pub fn new(size: [u32; 2], ppp: f32) -> Layout {
        let (w, h) = (size[0].max(1) as f32, size[1].max(1) as f32);
        let wide = w >= h;
        let a = if wide {
            (w / 14.0).min(h / 8.6)
        } else {
            (w / 4.6).min(h / 9.0)
        };
        // low enough that the longest chain, reaching across the widest gap, keeps its back ant on the screen
        let seam = (3.8 * a + 0.03 * h).max(h * if wide { 0.3 } else { 0.42 });
        let slots = ((w * 0.8 / (1.45 * a)).floor() as usize).clamp(3, SLOTS_MAX);
        Layout {
            size: [w, h],
            a,
            seam,
            slots,
            ppp,
        }
    }

    pub fn slot_x(&self, i: usize, n: usize) -> f32 {
        let (x0, x1) = (0.11 * self.size[0], 0.89 * self.size[0]);
        x0 + (i as f32 + 0.5) * (x1 - x0) / n.max(1) as f32
    }

    fn u(&self, x: f32) -> f32 {
        (x / self.size[0] - 0.5) * 2.0
    }

    /// The far leaf's lower edge: a long gentle curve, rising toward its ends.
    pub fn edge_f(&self, x: f32) -> f32 {
        let u = self.u(x);
        self.seam - 0.09 * self.size[1] * u.powi(4) + 0.01 * self.size[1] * (u * 2.3 + 0.4).sin()
    }

    /// The near leaf's edge with the gap at `gap` ant lengths: falling away at its ends.
    pub fn edge_m(&self, x: f32, gap: f32) -> f32 {
        let u = self.u(x);
        self.edge_f(x)
            + gap * self.a
            + 0.11 * self.size[1] * u.powi(4)
            + 0.006 * self.size[1] * (u * 3.1 + 1.1).sin()
    }
}

/// What the screen is showing, besides the nest.
pub struct View<'a> {
    pub nest: &'a Nest,
    /// Each player's ant's chalk number.
    pub number: &'a dyn Fn(Who) -> Option<u8>,
    pub t: f32,
    pub frame: f32,
    /// Seconds since this nest began (for the opening sketch).
    pub since_begin: f32,
    pub forest: &'a [Vec<[f32; 2]>],
    pub cloud: &'a [Vec<[f32; 2]>],
    pub steady: bool,
}

/// The whole close-up for one exposure.
pub fn close(st: &mut Stand, dye: &mut Dye, l: &Layout, v: &View, work: &mut Vec<[f32; 2]>) {
    let [w, h] = l.size;
    let nest = v.nest;
    st.board(l.size, 3.0 + (nest.built % 7) as f32);
    let place = |p: [f32; 2]| [p[0] * w, p[1] * h];
    let sketch = (v.since_begin / 3.0).clamp(0.0, 1.0);
    chalk::sketch(st, work, v.forest, place, 3.0 * l.ppp, 0.5, sketch, 40.0);
    let shake = if matches!(nest.stage, Stage::Rain(_)) && !v.steady {
        0.04 * l.a * (v.t * 9.0).sin()
    } else {
        0.0
    };
    far_leaf(st, dye, l, shake);
    let tugs = tugs(l, nest);
    near_leaf(st, dye, l, nest, &tugs, -shake);
    if matches!(nest.stage, Stage::Weave | Stage::Shift(_)) || nest.silk > 0.0 {
        silk(st, dye, l, nest, v);
    }
    for (ci, c) in nest.chains.iter().enumerate() {
        chain(st, dye, l, nest, ci, &c.ants, &tugs, v, work);
    }
    // the rain cloud in the corner, drawn as the rain comes; then the rain
    let upto = match nest.stage {
        Stage::Rain(_) | Stage::Done(_) => 1.0,
        _ => ((nest.clock - (RAIN_AT - 60.0)) / 60.0).clamp(0.0, 1.0),
    };
    let box_ = [
        0.015 * w,
        0.02 * h,
        0.14 * w.min(h * 1.6),
        0.09 * w.min(h * 1.6),
    ];
    let at = |p: [f32; 2]| [box_[0] + p[0] * box_[2], box_[1] + p[1] * box_[3]];
    if upto > 0.0 {
        chalk::sketch(st, work, v.cloud, at, 2.4 * l.ppp, 0.85, upto, 70.0);
    }
    let r = nest.rain();
    if matches!(nest.stage, Stage::Rain(_)) {
        chalk::rain(st, dye, l.size, v.frame, r, l.ppp);
    } else if upto >= 1.0 {
        chalk::rain(st, dye, [box_[2], box_[3] * 2.0], v.frame, 0.1, l.ppp);
    }
    let th = 0.05 * h.min(w);
    chalk::tally(
        st,
        nest.built,
        [box_[0] + 0.1 * box_[2], box_[1] + box_[3] * 1.35],
        th,
        9.0,
    );
}

fn leaf_look(tone: f32, len: f32, seed: f32) -> [f32; 4] {
    [tone, Kind::Leaf as u32 as f32, len, seed]
}

fn far_leaf(st: &mut Stand, dye: &mut Dye, l: &Layout, shake: f32) {
    let [w, h] = l.size;
    let mut o: Vec<[f32; 2]> = Vec::with_capacity(64);
    o.push([0.3 * w, -0.05 * h]);
    o.push([1.05 * w, -0.05 * h]);
    for k in 0..=40 {
        let x = 1.05 * w - k as f32 / 40.0 * 1.02 * w;
        o.push([x, l.edge_f(x) + shake]);
    }
    let x0 = 0.03 * w;
    let y0 = l.edge_f(x0);
    for k in 1..8 {
        let u = k as f32 / 8.0;
        o.push([x0 + (0.3 * w - x0) * u * u, y0 + (-0.05 * h - y0) * u]);
    }
    let len = 0.95 * w.max(h * 0.6);
    let origin = [-0.12 * w, l.seam - 0.2 * len];
    st.piece(&o, origin, -0.03, leaf_look(0.92, len, 1.0));
    dye.wash(&o, LEAF, 0.85, 0.006 * w, 1.0);
}

/// How hard each chain's bite tugs the near leaf's edge up, px.
fn tugs(l: &Layout, nest: &Nest) -> [f32; SLOTS_MAX] {
    let mut t = [0.0; SLOTS_MAX];
    let need = nest.need();
    for (i, c) in nest.chains.iter().enumerate().take(SLOTS_MAX) {
        if c.run() >= need && nest.on[0] | (nest.gap <= 1.05) {
            let e: f32 = c.ants.iter().take(c.run()).map(|a| a.effort).sum::<f32>()
                / c.ants.len().max(1) as f32;
            t[i] = 0.16 * l.a * e.min(1.2);
        }
    }
    t
}

fn tug_at(l: &Layout, nest: &Nest, tugs: &[f32; SLOTS_MAX], x: f32) -> f32 {
    let n = nest.chains.len();
    (0..n.min(SLOTS_MAX))
        .map(|i| {
            let d = (x - l.slot_x(i, n)) / (0.45 * l.a);
            tugs[i] * (-d * d).exp()
        })
        .sum()
}

fn near_leaf(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    nest: &Nest,
    tugs: &[f32; SLOTS_MAX],
    shake: f32,
) {
    let [w, h] = l.size;
    let mut o: Vec<[f32; 2]> = Vec::with_capacity(64);
    for k in 0..=44 {
        let x = -0.05 * w + k as f32 / 44.0 * 1.1 * w;
        let y = l.edge_m(x, nest.gap) - tug_at(l, nest, tugs, x) + shake;
        o.push([x, y.min(1.06 * h)]);
    }
    o.push([1.05 * w, 1.05 * h]);
    o.push([-0.05 * w, 1.05 * h]);
    let len = 0.9 * w.max(h * 0.6);
    let rest = l.edge_m(0.5 * w, nest.gap0);
    // the sheet's own coordinates are the leaf at rest: its veins stretch as the edge is hauled up
    let lift = (nest.gap0 - nest.gap) * l.a;
    let origin = [1.12 * w, rest + 0.2 * len + lift];
    st.piece(
        &o,
        origin,
        std::f32::consts::PI + 0.04,
        leaf_look(0.86, len, 2.0),
    );
    dye.wash(&o, LEAF_OLD, 0.85, 0.006 * w, 2.0);
}

/// The larvae's silk across the shut seam, and the minor workers carrying them along it.
fn silk(st: &mut Stand, dye: &mut Dye, l: &Layout, nest: &Nest, v: &View) {
    let [w, _] = l.size;
    let (x0, x1) = (0.05 * w, 0.95 * w);
    let front = x0 + (x1 - x0) * nest.silk;
    let step = 0.22 * l.a;
    let mut pts = Vec::with_capacity(256);
    let mut x = x0;
    let mut k = 0;
    while x < front && pts.len() < 400 {
        let mid = (l.edge_f(x) + l.edge_m(x, nest.gap)) * 0.5;
        let s = if k % 2 == 0 { -1.0 } else { 1.0 };
        pts.push([x, mid + s * (0.16 * l.a + 0.04 * l.a * hash(k as f32, 5.0))]);
        x += step * (0.8 + 0.4 * hash(k as f32, 6.0));
        k += 1;
    }
    if pts.len() >= 2 {
        // the silk is white on the print: the colourist's brush goes round it
        let mid = |p: &[f32; 2]| (l.edge_f(p[0]) + l.edge_m(p[0], nest.gap)) * 0.5;
        let mut band: Vec<[f32; 2]> = pts
            .iter()
            .step_by(2)
            .map(|p| [p[0], mid(p) - 0.2 * l.a])
            .collect();
        band.extend(
            pts.iter()
                .rev()
                .step_by(2)
                .map(|p| [p[0], mid(p) + 0.2 * l.a]),
        );
        dye.wash(&band, [1.0, 1.0, 1.0], 0.45, 0.02 * l.a, 88.0);
        st.chalk(&pts, 2.6 * l.ppp, 1.0, 77.0, Kind::Silk, 1.0);
        // a second pass, the sheet thickening behind the front
        for k in 1..3 {
            let o = k as f32 * 0.06 * l.a;
            let back: Vec<[f32; 2]> = pts.iter().map(|p| [p[0] + o, p[1] + 0.5 * o]).collect();
            st.chalk(
                &back,
                1.6 * l.ppp,
                0.8,
                78.0 + k as f32,
                Kind::Silk,
                (nest.silk * 1.4 - 0.2 * k as f32).clamp(0.0, 1.0),
            );
        }
    }
    if matches!(nest.stage, Stage::Weave) {
        for j in 0..2 {
            let x = (front - j as f32 * 1.3 * l.a).max(x0);
            let y = l.edge_f(x) - 0.42 * l.a;
            let walk = v.t * 2.0 + j as f32 * 0.3;
            let pose = Pose {
                walk,
                t: v.t,
                scale: 0.72,
                tone: 0.9,
                seed: 900 + j,
                ..Pose::default()
            };
            ant(st, dye, [x, y], [1.0, 0.0], l.a, pose);
            larva(
                st,
                [x + 0.48 * l.a, y + 0.12 * l.a],
                [1.0, 0.0],
                l.a,
                5.0 + j as f32,
            );
        }
    }
}

/// Where each ant of a chain is, and how it stands.
#[allow(clippy::too_many_arguments)] // (one chain's drawing reads all of what the frame shows)
fn chain(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    nest: &Nest,
    ci: usize,
    ants: &[Ant],
    tugs: &[f32; SLOTS_MAX],
    v: &View,
    work: &mut Vec<[f32; 2]>,
) {
    let n = nest.chains.len();
    let x = l.slot_x(ci, n);
    let a = l.a;
    let yf = l.edge_f(x);
    let ym = l.edge_m(x, nest.gap) - tug_at(l, nest, tugs, x);
    let need = if nest.on[0] { nest.need() } else { 1 };
    let run = ants.iter().take_while(|a| a.grips()).count();
    let reach =
        run >= need && (nest.on[0] || nest.gap <= 1.05) && !matches!(nest.stage, Stage::Rain(_));
    let walk_in = |age: f32| ((0.8 - age) / 0.8).clamp(0.0, 1.0);
    let brink = !nest.on[0] && !reach;
    let wide = (l.size[0] * 0.78 / n.max(1) as f32 * 0.8 / ants.len().max(1) as f32).min(0.55 * a);
    let moving = if v.steady { 0.0 } else { 1.0 };
    let swing = moving * (v.t * 1.3 + ci as f32).sin();
    for (k, ant_) in ants.iter().enumerate() {
        let spot = Spot {
            x,
            yf,
            ym,
            need,
            k,
            len: ants.len(),
            ci,
            wide,
        };
        let (mut cx, mut cy, hang) = if brink {
            spot.brink(l)
        } else if reach {
            spot.reach(a)
        } else {
            spot.hang(a, swing)
        };
        if !ant_.grips() && !brink {
            cx += 0.28 * a;
        }
        // a newcomer walks in from up the leaf
        let wi = walk_in(ant_.age);
        cy -= wi * 2.5 * a;
        cx += wi * 0.6 * a * if ci.is_multiple_of(2) { 1.0 } else { -1.0 };
        let player = ant_.player();
        let pose = Pose {
            pull: ant_.effort.min(1.0) * if reach { 1.0 } else { 0.3 },
            hang: if brink { 0.6 } else { hang },
            limp: if ant_.grips() || brink { 0.0 } else { 1.0 },
            walk: if wi > 0.0 { v.t * 2.5 } else { 0.0 },
            t: v.t,
            // each card cut by hand: no two quite the same size
            scale: 0.93 + 0.1 * hash(ant_.seed as f32, 17.0),
            tone: if player { 0.97 } else { 0.86 },
            seed: ant_.seed,
        };
        let jitter = moving * (hash(v.frame, ant_.seed as f32) - 0.5) * 0.03 * a * ant_.effort;
        // and none quite square on the line
        let tilt = (hash(ant_.seed as f32, 19.0) - 0.5) * if brink { 0.7 } else { 0.1 };
        ant(
            st,
            dye,
            [cx + jitter, cy],
            [tilt.sin(), tilt.cos()],
            a,
            pose,
        );
        mark(st, dye, l, ant_, (v.number)(ant_.who), [cx, cy], work);
    }
}

/// One ant's place in its chain, for working out where it stands.
struct Spot {
    x: f32,
    yf: f32,
    ym: f32,
    need: usize,
    k: usize,
    len: usize,
    ci: usize,
    wide: f32,
}

impl Spot {
    /// No ant holds another: each stands alone at the far leaf's edge, reaching into the gap.
    fn brink(&self, l: &Layout) -> (f32, f32, f32) {
        let kf = self.k as f32;
        let cx = self.x + (kf - 0.5 * (self.len as f32 - 1.0)) * self.wide;
        let cy = l.edge_f(cx) - 0.25 * l.a + 0.12 * l.a * hash(kf, self.ci as f32);
        (cx, cy, 0.0)
    }

    /// Across the gap: the front one's jaws in the near leaf, the rest back up the far one.
    fn reach(&self, a: f32) -> (f32, f32, f32) {
        let (k, kf, need) = (self.k, self.k as f32, self.need);
        let front = self.ym - 0.45 * a;
        let back = self.yf - 0.3 * a;
        let sp = if need > 1 {
            ((front - back) / (need - 1) as f32).clamp(0.92 * a, 1.05 * a)
        } else {
            0.8 * a
        };
        if k < need {
            let cy = front - kf * sp;
            (self.x, cy, if cy > self.yf { 1.0 } else { 0.0 })
        } else {
            let cy = front - (need - 1) as f32 * sp - (kf - need as f32 + 1.0) * 0.95 * a;
            (self.x, cy, 0.0)
        }
    }

    /// Hanging from the far leaf, short of the near one, swinging.
    fn hang(&self, a: f32, swing: f32) -> (f32, f32, f32) {
        let down = self.len - 1 - self.k;
        let cy = (self.yf - 0.3 * a + down as f32 * 0.95 * a).min(self.ym - 0.75 * a);
        let cx = self.x + swing * 0.12 * a * down as f32;
        (cx, cy, if cy > self.yf { 1.0 } else { 0.0 })
    }
}

/// A player's ant is marked: its number chalked beside it, or a ring round a finger's own.
fn mark(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    ant_: &Ant,
    number: Option<u8>,
    c: [f32; 2],
    work: &mut Vec<[f32; 2]>,
) {
    let a = l.a;
    let alpha = if ant_.grips() { 0.95 } else { 0.5 };
    match ant_.who {
        Who::Pad(_) => {
            if let Some(n) = number {
                // a card tag cut round, its number inked: the colourist leaves it white
                let digits = if n >= 10 { 2.0 } else { 1.0 };
                let th = 0.4 * a;
                let tc = [c[0] + 0.5 * a, c[1] - 0.05 * a];
                let tag = crate::stand::ellipse(
                    tc,
                    [0.2 * a + 0.13 * a * (digits - 1.0), 0.27 * a],
                    0.0,
                    16,
                );
                st.piece(
                    &tag,
                    tc,
                    0.0,
                    [
                        if ant_.grips() { 0.97 } else { 0.7 },
                        Kind::Paper as u32 as f32,
                        0.0,
                        600.0 + f32::from(n),
                    ],
                );
                dye.wash(&tag, [1.0, 1.0, 1.0], 1.0, 0.03 * a, f32::from(n));
                let w = th * 0.62 * digits * 1.05;
                chalk::number(
                    st,
                    work,
                    u32::from(n),
                    [tc[0] - 0.5 * w, tc[1] - 0.5 * th],
                    th,
                    alpha,
                    ant_.seed as f32,
                    Kind::Ink,
                );
            }
        }
        Who::Hand => {
            let ring: Vec<[f32; 2]> = (0..=24)
                .map(|k| {
                    let t = k as f32 / 24.0 * std::f32::consts::TAU + 0.3;
                    [c[0] + 0.42 * a * t.cos(), c[1] + 0.6 * a * t.sin()]
                })
                .collect();
            st.chalk(&ring, 0.06 * a, alpha, 3.0, Kind::Chalk, 0.96);
        }
        Who::Colony(_) => {}
    }
}
