//! The screen's picture: close on one seam of the nest. The far leaf above, its lower edge across the
//! frame; the near leaf below, its edge a gap away and rising as the ants win; across the gap the chains,
//! each ant gripping the waist of the one in front, the front one's jaws in the near leaf's edge, the back
//! ones standing on the far leaf. Behind, the forest sketched in chalk; in the corner the rain cloud drawn
//! stroke by stroke as the rain comes, and a tally of nests built.

use crate::ant::{ant, larva, Pose};
use crate::dye::{self, Dye, LEAF, LEAF_OLD};
use crate::sim::{Ant, Going, Nest, Stage, Who, CHAIN_MAX, GO_FOR, SHIFT_FOR, SLOTS_MAX};
use crate::stand::{hash, Kind, Stand};
use crate::{chalk, hand, marks};

/// Seconds into a woven seam's beat when it starts to slide off the stand (before it, the stitched moment).
pub const SLIDE_AT: f32 = 2.2;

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
        // close enough on a TV that the ants read from a sofa
        let a = if wide {
            (w / 12.5).min(h / 7.4)
        } else {
            (w / 4.6).min(h / 9.0)
        };
        let slots = ((w * 0.8 / (1.45 * a)).floor() as usize).clamp(3, SLOTS_MAX);
        let mut l = Layout {
            size: [w, h],
            a,
            seam: 0.0,
            slots,
            ppp,
        };
        l.frame(1.5);
        l
    }

    /// The stand moved to keep the gap (`gap` ant lengths wide) in the middle of the picture: the chains
    /// above it, the near leaf only a strip below, and never so low that a chain's back ant leaves the top.
    pub fn frame(&mut self, gap: f32) {
        let (a, h) = (self.a, self.size[1]);
        let gap = if gap.is_finite() {
            gap.clamp(0.0, 4.0)
        } else {
            1.5
        };
        let mid = 0.5 * h + 0.5 * (3.7 - gap) * a + 0.04 * h;
        self.seam = mid.min(0.8 * h - gap * a).max(3.7 * a + 0.03 * h);
    }

    pub fn slot_x(&self, i: usize, n: usize) -> f32 {
        let (x0, x1) = (0.11 * self.size[0], 0.89 * self.size[0]);
        let step = (x1 - x0) / n.max(1) as f32;
        // set down by eye, not by ruler
        x0 + (i as f32 + 0.5) * step + (hash(i as f32, 23.0) - 0.5) * 0.22 * step.min(self.a)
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
    /// Alone: your ant is in the nest, and whether the hand shows the pull (with the YOU card) now.
    pub you: Option<bool>,
}

/// The whole close-up for one exposure.
pub fn close(st: &mut Stand, dye: &mut Dye, l: &Layout, v: &View, work: &mut Vec<[f32; 2]>) {
    let [w, h] = l.size;
    let nest = v.nest;
    st.board(l.size, 3.0 + (nest.built % 7) as f32);
    let (from, dfrom) = (st.verts.len(), dye.verts.len());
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
    near_leaf(st, dye, l, nest, [nest.gap, nest.gap0], &tugs, -shake);
    if matches!(nest.stage, Stage::Weave | Stage::Shift(_)) || nest.silk > 0.0 {
        silk(st, dye, l, nest, v);
    }
    let mut pen: Option<([f32; 2], bool)> = None;
    let mut mine = None;
    for (ci, c) in nest.chains.iter().enumerate() {
        if let Some(p) = chain(st, dye, l, nest, ci, &c.ants, &tugs, v, work, &mut mine) {
            if pen.is_none_or(|q| p.1 && !q.1) {
                pen = Some(p);
            }
        }
    }
    for g in &nest.going {
        goer(st, dye, l, nest, g, v, work);
    }
    if let (Some(hint), Some(p)) = (v.you, mine) {
        yours(st, dye, l, v, p, hint, work);
    }
    // the artist's hand inks a newcomer in
    if let Some((p, _)) = pen {
        hand::hand(st, dye, p, 1.5 * l.a, -0.5, true, 5.0);
    }
    // the woven seam slides up off the stand, the next seam's leaves up behind it into its place
    let slide = match nest.stage {
        Stage::Shift(s) => -h * ease(((s - SLIDE_AT) / (SHIFT_FOR - SLIDE_AT)).clamp(0.0, 1.0)),
        _ => 0.0,
    };
    if slide != 0.0 && !v.steady {
        st.slide(from, [0.0, slide]);
        dye.slide(dfrom, [0.0, slide]);
        if let Some(g) = nest.next_gap() {
            let (from, dfrom) = (st.verts.len(), dye.verts.len());
            far_leaf(st, dye, l, 0.0);
            near_leaf(st, dye, l, nest, [g, g], &[0.0; SLOTS_MAX], 0.0);
            st.slide(from, [0.0, slide + h]);
            dye.slide(dfrom, [0.0, slide + h]);
        }
    }
    crate::plan::corner(st, dye, l, v, work);
    // a new nest: the iris opens on it
    if nest.built > 0 && nest.seam == 0 && v.since_begin < 1.6 && !v.steady {
        let u = (v.since_begin / 1.6).clamp(0.0, 1.0);
        st.iris(l.size, [0.5 * w, 0.5 * h], w.hypot(h) * 0.6 * u.powf(1.4));
    }
}

/// Alone, while the hand shows the pull (until the first good pull, then after a long idle): your ant
/// pointed out with the YOU card on one side and the hand beside it on the other, never over it.
fn yours(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    v: &View,
    p: [f32; 2],
    hint: bool,
    work: &mut Vec<[f32; 2]>,
) {
    if hint && matches!(v.nest.stage, Stage::Pull | Stage::Weave) {
        marks::you(st, dye, l, p, work);
        // the card hangs toward the middle; the hand comes down on the other side
        let side = if p[0] < 0.5 * l.size[0] { -1.0 } else { 1.0 };
        crate::pad::show(st, dye, p, l.a, l.size[1], v.t, l.ppp, [0.8 * side, side]);
    }
}

fn ease(u: f32) -> f32 {
    u * u * (3.0 - 2.0 * u)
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
            // a player hauling drags the edge up toward them: the room can see whose pull it is
            t[i] = 0.12 * l.a * e.min(1.2) + 0.5 * l.a * strain(c.ants.iter().take(c.run()));
        }
    }
    t
}

/// How hard the players in a run are hauling, 0..1.
fn strain<'a>(ants: impl Iterator<Item = &'a Ant>) -> f32 {
    ants.filter(|a| a.player())
        .map(|a| a.effort)
        .fold(0.0, f32::max)
        .min(1.0)
}

fn tug_at(l: &Layout, nest: &Nest, tugs: &[f32; SLOTS_MAX], x: f32) -> f32 {
    let n = nest.chains.len();
    (0..n.min(SLOTS_MAX))
        .map(|i| {
            let d = (x - l.slot_x(i, n)) / (0.75 * l.a);
            tugs[i] * (-d * d).exp()
        })
        .sum()
}

fn near_leaf(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    nest: &Nest,
    [gap, gap0]: [f32; 2],
    tugs: &[f32; SLOTS_MAX],
    shake: f32,
) {
    let [w, h] = l.size;
    let mut o: Vec<[f32; 2]> = Vec::with_capacity(64);
    for k in 0..=44 {
        let x = -0.05 * w + k as f32 / 44.0 * 1.1 * w;
        let y = l.edge_m(x, gap) - tug_at(l, nest, tugs, x) + shake;
        o.push([x, y.min(1.06 * h)]);
    }
    o.push([1.05 * w, 1.05 * h]);
    o.push([-0.05 * w, 1.05 * h]);
    let len = 0.9 * w.max(h * 0.6);
    let rest = l.edge_m(0.5 * w, gap0);
    // the sheet's own coordinates are the leaf at rest: its veins stretch as the edge is hauled up
    let lift = (gap0 - gap) * l.a;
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
        // woven: the silk flares white along the whole seam, then settles
        let flare = match nest.stage {
            Stage::Shift(s) if !v.steady => (1.0 - (s - 0.15).abs() / 0.9).clamp(0.0, 1.0),
            _ => 0.0,
        };
        dye.wash(&band, [1.0, 1.0, 1.0], 0.45 + 0.5 * flare, 0.02 * l.a, 88.0);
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
    if let Stage::Shift(s) = nest.stage {
        stitches(st, l, nest, if v.steady { 9.0 } else { s });
    }
    if matches!(nest.stage, Stage::Weave) {
        for j in 0..2 {
            let x = (front - j as f32 * 1.3 * l.a).max(x0);
            let y = l.edge_f(x) - 0.42 * l.a;
            let walk = v.t * 2.0 + j as f32 * 0.3;
            let pose = Pose {
                walk,
                scale: 0.72,
                ..Pose::worker(900 + j, v.t, v.frame)
            };
            ant(st, dye, [x, y], [1.0, 0.0], l.a, pose);
            larva(
                st,
                dye,
                [x + 0.48 * l.a, y + 0.12 * l.a],
                [1.0, 0.0],
                l.a,
                5.0 + j as f32,
            );
        }
    }
}

/// The stitched moment: the woven seam is cross-stitched in chalk from end to end, a stitch at a time, as a
/// tailor's tacking shows a seam done, and held a beat before the stand moves.
fn stitches(st: &mut Stand, l: &Layout, nest: &Nest, s: f32) {
    let [w, _] = l.size;
    let n = 13;
    let (x0, x1) = (0.08 * w, 0.92 * w);
    for k in 0..n {
        let u = (s / 1.1 - k as f32 / n as f32) * n as f32;
        if u <= 0.0 {
            break;
        }
        let x = x0 + (x1 - x0) * (k as f32 + 0.5) / n as f32;
        let mid = (l.edge_f(x) + l.edge_m(x, nest.gap)) * 0.5;
        let r = 0.3 * l.a * (0.9 + 0.2 * hash(k as f32, 41.0));
        let seed = 640.0 + 2.0 * k as f32;
        let one = [[x - r, mid - r], [x + r, mid + r]];
        let two = [[x + r, mid - r], [x - r, mid + r]];
        st.chalk(&one, 4.0 * l.ppp, 1.0, seed, Kind::Ink, u.min(1.0));
        if u > 1.0 {
            st.chalk(
                &two,
                4.0 * l.ppp,
                1.0,
                seed + 1.0,
                Kind::Ink,
                (u - 1.0).min(1.0),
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
    mine: &mut Option<[f32; 2]>,
) -> Option<([f32; 2], bool)> {
    let n = nest.chains.len();
    let x = l.slot_x(ci, n);
    let a = l.a;
    let yf = l.edge_f(x);
    let ym = l.edge_m(x, nest.gap) - tug_at(l, nest, tugs, x);
    let need = if nest.on[0] { nest.need() } else { 1 };
    let run = ants.iter().take_while(|a| a.grips()).count();
    let reach =
        run >= need && (nest.on[0] || nest.gap <= 1.05) && !matches!(nest.stage, Stage::Rain(_));
    let brink = !nest.on[0] && !reach;
    let wide = (l.size[0] * 0.78 / n.max(1) as f32 * 0.8 / ants.len().max(1) as f32).min(0.55 * a);
    let moving = if v.steady { 0.0 } else { 1.0 };
    let swing = moving * (v.t * (1.1 + 0.5 * hash(ci as f32, 3.0)) + ci as f32 * 2.1).sin();
    // a run of players hauling: the chain goes taut, stretches and trembles, and the chalk shows the effort
    let haul = if reach {
        strain(ants.iter().take(run))
    } else {
        0.0
    };
    let tremble = moving * haul * (hash(v.frame, ci as f32 + 0.5) - 0.5) * 0.08 * a;
    if haul > 0.3 && !matches!(nest.stage, Stage::Rain(_)) {
        marks::effort_lines(st, l, x, yf, ym, haul, v.frame, ci);
    }
    // between hauls a chain is never still: it bows and sags a little as the leaf breathes against it,
    // and goes straight and taut the moment the room hauls
    let slack = moving * (1.0 - haul);
    let sway = [
        slack * 0.1 * a * (v.t * (0.8 + 0.3 * hash(ci as f32, 7.0)) + ci as f32 * 1.7).sin(),
        slack * 0.06 * a * (0.5 + 0.5 * (v.t * 1.3 + ci as f32 * 0.9).sin()),
    ];
    // where each stands first, so the players' rings go down under the whole chain and their badges over it
    let mut at = [(0.0f32, 0.0f32, 0.0f32, 0.0f32); CHAIN_MAX];
    for (k, ant_) in ants.iter().enumerate().take(CHAIN_MAX) {
        let spot = Spot {
            x,
            yf,
            ym,
            need,
            k,
            len: ants.len(),
            ci,
            wide,
            sway,
        };
        at[k] = spot.place(l, [brink, reach], swing, tremble, ant_);
    }
    let chain = Placed { ants, at: &at, ci };
    chain.marks(st, dye, l, nest, v, work, false);
    let mut pen = None;
    for (k, ant_) in ants.iter().enumerate().take(CHAIN_MAX) {
        let (cx, cy, hang, wi) = at[k];
        let player = ant_.player();
        let number = (v.number)(ant_.who);
        let pose = pose_of(ant_, reach, brink, hang, wi, v, number);
        // and none quite square on the line
        let tilt = (hash(ant_.seed as f32, 19.0) - 0.5) * if brink { 0.7 } else { 0.16 };
        if ant_.who == Who::Hand {
            *mine = Some([cx, cy]);
        }
        if let Some(p) = ant(st, dye, [cx, cy], [tilt.sin(), tilt.cos()], a, pose) {
            if pen.is_none() || player {
                pen = Some((p, player));
            }
        }
    }
    chain.marks(st, dye, l, nest, v, work, true);
    pen
}

/// A chain's ants where they stand this exposure, for its players' marks.
struct Placed<'a> {
    ants: &'a [Ant],
    at: &'a [(f32, f32, f32, f32); CHAIN_MAX],
    ci: usize,
}

impl Placed<'_> {
    /// The players' rings (laid under the chain) or their badges (`over`, hung over it).
    #[allow(clippy::too_many_arguments)] // (the stand's buffers, the frame and which layer)
    fn marks(
        &self,
        st: &mut Stand,
        dye: &mut Dye,
        l: &Layout,
        nest: &Nest,
        v: &View,
        work: &mut Vec<[f32; 2]>,
        over: bool,
    ) {
        for (k, ant_) in self.ants.iter().enumerate().take(CHAIN_MAX) {
            if !ant_.player() {
                continue;
            }
            let (cx, cy, _, _) = self.at[k];
            let number = (v.number)(ant_.who);
            if over {
                marks::mark(st, dye, l, nest, ant_, number, [cx, cy], self.ci, v, work);
            } else {
                marks::backing(st, dye, l, [cx, cy], ant_.who, number, ant_.seed, 1.0);
            }
        }
    }
}

/// A player's ant whose phone went: it lets go where it hung and walks off up the far leaf, its ring and
/// badge going with it and fading, so the room sees who left and where.
fn goer(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    nest: &Nest,
    g: &Going,
    v: &View,
    work: &mut Vec<[f32; 2]>,
) {
    let a = l.a;
    let n = nest.chains.len().max(1);
    let x = l.slot_x(g.ci.min(n - 1), n);
    let u = (g.t / GO_FOR).clamp(0.0, 1.0);
    let k = g.k.min(4) as f32;
    let y0 = l.edge_f(x) - 0.3 * a + 0.95 * a * (k - 1.0).max(0.0);
    let side = if x < 0.5 * l.size[0] { -1.0 } else { 1.0 };
    let walk = ease(u);
    let c = [x + side * (0.35 * a + 0.9 * a * walk), y0 - 3.4 * a * walk];
    let fade = (1.0 - (u - 0.55) / 0.45).clamp(0.0, 1.0);
    let number = (v.number)(g.ant.who);
    if fade > 0.0 {
        marks::backing(st, dye, l, c, g.ant.who, number, g.ant.seed, fade);
    }
    // turned to face up the leaf, walking, and lifted off the stand at the last
    let turn = side * 0.5 * (1.0 - walk) + std::f32::consts::PI;
    let pose = Pose {
        walk: if v.steady { 0.0 } else { v.t * 3.0 },
        scale: 1.15,
        tone: 0.97,
        ink: fade.max(0.05),
        mark: number.map(dye::player),
        ..Pose::worker(g.ant.seed, v.t, v.frame)
    };
    if fade > 0.05 {
        ant(st, dye, c, [turn.sin(), turn.cos()], a, pose);
    }
    if let (Some(n), true) = (number, fade > 0.1) {
        let tc = [c[0] - side * 0.84 * a, c[1] - 0.15 * a];
        marks::badge(st, dye, work, tc, 0.44 * a, n, 0.95 * fade);
    }
}

/// How one ant of a chain stands this exposure, and how much of it the pen has drawn in.
fn pose_of(
    ant_: &Ant,
    reach: bool,
    brink: bool,
    hang: f32,
    walk_in: f32,
    v: &View,
    number: Option<u8>,
) -> Pose {
    let player = ant_.player();
    // the pen draws each in once it has walked on, the players' first
    let late = if player {
        0.0
    } else {
        0.5 * hash(ant_.seed as f32, 29.0)
    };
    let ink = if v.steady {
        1.0
    } else {
        ((ant_.age - 0.5 - late) / 1.1).clamp(0.0, 1.0)
    };
    Pose {
        pull: ant_.effort.min(1.0) * if reach { 1.0 } else { 0.3 },
        hang: if brink { 0.6 } else { hang },
        limp: if ant_.grips() || brink { 0.0 } else { 1.0 },
        walk: if walk_in > 0.0 { v.t * 2.5 } else { 0.0 },
        t: v.t,
        // each card cut by hand: no two quite the same size
        scale: if player {
            1.15
        } else {
            0.88 + 0.2 * hash(ant_.seed as f32, 17.0)
        },
        tone: if player { 0.97 } else { 0.86 },
        seed: ant_.seed,
        frame: v.frame,
        ink,
        mark: number.map(dye::player),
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
    /// Between hauls, how far the chain bows across and sags down at its middle, px.
    sway: [f32; 2],
}

impl Spot {
    /// Where the ant stands this exposure (x, y, how freely it hangs, how far it still has to walk in).
    fn place(
        &self,
        l: &Layout,
        [brink, reach]: [bool; 2],
        swing: f32,
        tremble: f32,
        ant_: &Ant,
    ) -> (f32, f32, f32, f32) {
        let a = l.a;
        let (mut cx, mut cy, hang) = if brink {
            self.brink(l)
        } else if reach {
            self.reach(a)
        } else {
            self.hang(a, swing)
        };
        cx += tremble * if self.k.is_multiple_of(2) { 1.0 } else { -0.6 };
        if !ant_.grips() && !brink {
            cx += 0.28 * a;
        }
        // a newcomer walks in from up the leaf
        let wi = ((0.8 - ant_.age) / 0.8).clamp(0.0, 1.0);
        cy -= wi * 2.5 * a;
        cx += wi * 0.6 * a * if self.ci.is_multiple_of(2) { 1.0 } else { -1.0 };
        (cx, cy, hang, wi)
    }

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
            // the front's jaws and the back's feet are held; the ants between give with the chain
            let f = (std::f32::consts::PI * (kf + 0.5) / need as f32).sin()
                * if need > 1 { 1.0 } else { 0.3 };
            let cy = front - kf * sp + self.sway[1] * f;
            (
                self.x + self.sway[0] * f,
                cy,
                if cy > self.yf { 1.0 } else { 0.0 },
            )
        } else {
            let cy = front - (need - 1) as f32 * sp - (kf - need as f32 + 1.0) * 0.95 * a;
            (self.x + 0.25 * self.sway[0], cy, 0.0)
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
