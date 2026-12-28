//! The picture, laid piece by piece on the brown paper: Sherbrooke's forest (mountain ash trunks, tree
//! ferns, the floor), each bird's log and mound, and between the two birds the machine's main roll, where
//! each call is sewn on as it is sung, as its two graphs, and carried under a tone arm. Each player's
//! things are laid in their seat's own frame (`bird::Xf`), the right way up for them.

use crate::bird::Xf;
use crate::calls::{self, Mode, CALLS};
use crate::paper::{ellipse, hash, Sheet, Table};

pub const KRAFT: [f32; 4] = [0.56, 0.43, 0.30, 1.0];
const ROLL: [f32; 4] = [0.74, 0.62, 0.46, 1.0];
const FLOOR: [f32; 4] = [0.36, 0.26, 0.18, 1.0];
const LITTER: [f32; 4] = [0.29, 0.21, 0.15, 1.0];
const DIRT: [f32; 4] = [0.66, 0.50, 0.33, 1.0];
const LOG: [f32; 4] = [0.45, 0.39, 0.33, 1.0];
const MOSS: [f32; 4] = [0.36, 0.46, 0.24, 1.0];
const FERN: [f32; 4] = [0.28, 0.40, 0.22, 1.0];
const FERN_DARK: [f32; 4] = [0.20, 0.30, 0.17, 1.0];
const ASH: [f32; 4] = [0.80, 0.78, 0.71, 1.0];
const BARK: [f32; 4] = [0.50, 0.40, 0.31, 1.0];
const CARD: [f32; 4] = [0.92, 0.88, 0.78, 1.0];
pub const PINK: [f32; 4] = [0.90, 0.62, 0.64, 1.0];
const THREAD: [f32; 4] = [0.93, 0.92, 0.86, 0.95];
const DISC_BLUE: [f32; 4] = [0.34, 0.47, 0.70, 1.0];
const DISC_WHITE: [f32; 4] = [0.95, 0.95, 0.92, 1.0];
const HOLE: [f32; 4] = [0.20, 0.14, 0.09, 1.0];

/// The papers the four calls' pitch graphs are cut from: mauve and green as on the machine (its pitch
/// graphs were "mauve and greenish paper"), and a blue and a black for the other two.
pub const CALL_PAPER: [[f32; 4]; CALLS] = [
    [0.47, 0.64, 0.42, 1.0],
    [0.63, 0.48, 0.68, 1.0],
    [0.45, 0.60, 0.80, 1.0],
    [0.24, 0.23, 0.25, 1.0],
];

/// Each player's colour: his leg bands' (Sherbrooke's males are colour-banded, Dalziell et al. 2022), and
/// so his cards' ribbon, his half of the roll, his thread and his score: red for the near bird, yellow for
/// the far.
pub const BANDS: [[f32; 4]; 2] = [[0.80, 0.20, 0.15, 1.0], [0.96, 0.78, 0.16, 1.0]];

fn mix(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
        a[3] + (b[3] - a[3]) * k,
    ]
}

/// One seat's layout, in its own frame (points: x across from the player's left, y from their edge in).
#[derive(Clone, Copy, Debug)]
pub struct Lay {
    pub across: f32,
    pub deep: f32,
}

/// The roll's half on this side: its depth.
pub const BAND: f32 = 58.0;
/// A call's piece on the roll, its width.
pub const PIECE: f32 = 52.0;
/// A score mark's radius (points).
pub const MARK: f32 = 16.0;

impl Lay {
    /// Button `k`'s rectangle: x, y, w, h.
    pub fn button(&self, k: usize) -> [f32; 4] {
        let margin = (self.across * 0.06).clamp(14.0, 60.0);
        let gap = (self.across * 0.025).clamp(6.0, 16.0);
        let w = ((self.across - 2.0 * margin - 3.0 * gap) / 4.0).min(120.0);
        let total = 4.0 * w + 3.0 * gap;
        let x0 = (self.across - total) * 0.5;
        let h = (self.deep * 0.2).clamp(40.0, 96.0);
        [x0 + k as f32 * (w + gap), 30.0, w, h]
    }
    /// Which button a point (seat frame) is on, if any (a generous margin round each).
    pub fn button_at(&self, q: [f32; 2]) -> Option<usize> {
        (0..CALLS).find(|&k| {
            let [x, y, w, h] = self.button(k);
            q[0] >= x - 5.0 && q[0] <= x + w + 5.0 && q[1] >= y - 22.0 && q[1] <= y + h + 12.0
        })
    }
    /// The floor's far edge (its top for this player).
    pub fn horizon(&self) -> f32 {
        let top = self.button(0)[1] + self.button(0)[3];
        (self.deep * 0.5)
            .max(top + 70.0)
            .min(self.deep - BAND - 50.0)
    }
    pub fn scale(&self) -> f32 {
        (self.across / 393.0)
            .min(self.deep / 400.0)
            .clamp(0.45, 1.6)
    }
    /// Where a bird stands: on the log (singing a recital) or his mound (dancing).
    /// Between the buttons and the floor's far edge: where the birds stand.
    fn stage(&self, f: f32) -> f32 {
        let top = self.button(0)[1] + self.button(0)[3];
        top + (self.horizon() - top) * f
    }
    pub fn perch(&self) -> [f32; 2] {
        [self.across * 0.4, self.stage(0.5)]
    }
    pub fn mound(&self) -> [f32; 2] {
        [self.across * 0.58, self.stage(0.28)]
    }
    /// Score mark `i`'s middle: a row beside the bird's head, under the roll.
    pub fn mark(&self, i: usize) -> [f32; 2] {
        let gap = 2.0 * MARK + 10.0;
        [
            self.across * 0.86 - gap * (2 - i.min(2)) as f32,
            self.deep - BAND - MARK - 14.0,
        ]
    }
    /// The tone arm's place along the roll.
    pub fn arm_x(&self) -> f32 {
        self.across * 0.5
    }
}

/// A rectangle's corners in the seat's frame, onto the screen.
fn rect(xf: &Xf, x: f32, y: f32, w: f32, h: f32) -> [[f32; 2]; 4] {
    [
        xf.px([x, y]),
        xf.px([x + w, y]),
        xf.px([x + w, y + h]),
        xf.px([x, y + h]),
    ]
}

/// The whole sheet: brown wrapping paper under everything.
pub fn sheet(t: &mut Table, size: [f32; 2]) {
    let [w, h] = size;
    let q = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
    t.piece(&q, Sheet::Kraft, KRAFT, 1.0, 0.0, 0.0);
}

/// The mountain ash behind both birds, standing across the whole screen (each trunk a strip of pale paper
/// with ribbons of bark hanging off it), placed so the two halves are the same turned round.
pub fn trunks(t: &mut Table, size: [f32; 2], o: &mut Vec<[f32; 2]>) {
    let [w, h] = size;
    let long = w.max(h);
    let wide = w > h;
    for (i, f, girth) in [
        (0, 0.11f32, 34.0f32),
        (1, 0.40, 18.0),
        (2, 0.60, 18.0),
        (3, 0.89, 34.0),
    ] {
        let g = girth * t.ppp * (w.min(h) / (393.0 * t.ppp)).clamp(0.6, 1.8);
        let at = f * if wide { h } else { w };
        o.clear();
        let lean = (hash(i as f32, 2.0) - 0.5) * 0.04 * long;
        for k in 0..=6 {
            let s = k as f32 / 6.0;
            let x = at + lean * (s - 0.5) - g * 0.5 * (1.0 - 0.15 * s);
            o.push(if wide { [s * long, x] } else { [x, s * long] });
        }
        for k in (0..=6).rev() {
            let s = k as f32 / 6.0;
            let x = at + lean * (s - 0.5) + g * 0.5 * (1.0 - 0.15 * s);
            o.push(if wide { [s * long, x] } else { [x, s * long] });
        }
        let pts = std::mem::take(o);
        t.piece(&pts, Sheet::Paper, ASH, 3.0 + i as f32, 1.2, 0.5);
        *o = pts;
        // ribbons of shed bark
        for r in 0..5 {
            let s0 = hash(i as f32, r as f32 + 0.5);
            let y = s0 * long;
            let x = at + lean * (s0 - 0.5) + (hash(r as f32, 9.0) - 0.5) * g * 0.6;
            let len = (0.03 + 0.05 * hash(r as f32, i as f32)) * long;
            let path = if wide {
                [[y, x], [y + len * 0.5, x + 3.0], [y + len, x - 2.0]]
            } else {
                [[x, y], [x + 3.0, y + len * 0.5], [x - 2.0, y + len]]
            };
            t.strip(
                &path,
                4.0,
                1.5,
                Sheet::Paper,
                BARK,
                20.0 + r as f32 + 7.0 * i as f32,
                0.5,
            );
        }
    }
}

/// One seat's ground: the forest floor, the understory, a tree fern, the bird's log and his mound.
pub fn ground(t: &mut Table, xf: &Xf, lay: &Lay, seed: f32, o: &mut Vec<[f32; 2]>) {
    let hz = lay.horizon();
    let s = lay.scale();
    // the understory: ferns' fronds in a dark band along the floor's far edge
    o.clear();
    o.push(xf.px([-10.0, 0.0]));
    let n = 28;
    for i in 0..=n {
        let x = lay.across * i as f32 / n as f32;
        let tip = if i % 2 == 0 { 26.0 } else { 6.0 };
        o.push(xf.px([x, hz + tip * s * (0.6 + 0.8 * hash(seed, i as f32))]));
    }
    o.push(xf.px([lay.across + 10.0, 0.0]));
    let pts = std::mem::take(o);
    t.piece(&pts, Sheet::Paper, FERN_DARK, seed + 1.0, 0.8, 0.3);
    // the floor itself
    let mut floor = Vec::with_capacity(32);
    floor.push(xf.px([-10.0, -10.0]));
    for i in 0..=12 {
        let x = lay.across * i as f32 / 12.0;
        floor.push(xf.px([x, hz - 4.0 + 8.0 * hash(seed + 2.0, i as f32)]));
    }
    floor.push(xf.px([lay.across + 10.0, -10.0]));
    t.piece(&floor, Sheet::Kraft, FLOOR, seed + 2.0, 1.0, 0.5);
    *o = pts;
    litter(t, xf, lay, seed);
    fern(t, xf, [lay.across * 0.9, hz - 8.0 * s], s, seed + 4.0);
    // the mound: a circle of bare earth he keeps scratched clean
    let m = lay.mound();
    let mut e = Vec::with_capacity(24);
    ellipse_in(xf, [m[0], m[1] - 2.0 * s], [60.0 * s, 13.0 * s], &mut e);
    t.piece(&e, Sheet::Kraft, DIRT, seed + 5.0, 0.6, 0.8);
    // the log he sings from, a little mossed
    let p = lay.perch();
    let log = [
        xf.px([p[0] - 92.0 * s, p[1] - 15.0 * s]),
        xf.px([p[0] + 70.0 * s, p[1] - 11.0 * s]),
        xf.px([p[0] + 74.0 * s, p[1] + 1.0 * s]),
        xf.px([p[0] - 90.0 * s, p[1] - 1.0 * s]),
    ];
    t.piece(&log, Sheet::Paper, LOG, seed + 6.0, 1.6, 0.6);
    let moss = [
        xf.px([p[0] - 60.0 * s, p[1] - 2.0 * s]),
        xf.px([p[0] - 20.0 * s, p[1] - 0.5 * s]),
        xf.px([p[0] - 35.0 * s, p[1] + 3.0 * s]),
    ];
    t.piece(&moss, Sheet::Paper, MOSS, seed + 7.0, 0.3, 0.6);
}

fn ellipse_in(xf: &Xf, c: [f32; 2], r: [f32; 2], out: &mut Vec<[f32; 2]>) {
    ellipse(c, r, 20, 0.0, out);
    for p in out.iter_mut() {
        *p = xf.px(*p);
    }
}

/// The floor's leaves and sticks: small scraps of darker paper.
fn litter(t: &mut Table, xf: &Xf, lay: &Lay, seed: f32) {
    let hz = lay.horizon();
    let top = lay.button(0)[1] + lay.button(0)[3] + 8.0;
    for i in 0..14 {
        let x = lay.across * hash(seed, i as f32 + 0.3);
        let y = top + (hz - top - 10.0) * hash(seed + 1.0, i as f32);
        let a = hash(seed + 2.0, i as f32) * 3.0;
        let l = 6.0 + 8.0 * hash(seed + 3.0, i as f32);
        let (sn, c) = a.sin_cos();
        let path = [xf.px([x, y]), xf.px([x + c * l, y + sn * l * 0.5])];
        t.strip(
            &path,
            2.5,
            1.0,
            Sheet::Paper,
            LITTER,
            seed + 10.0 + i as f32,
            0.2,
        );
    }
}

/// A soft tree fern: a short trunk and a crown of fronds, each frond a zigzag cut of green paper.
fn fern(t: &mut Table, xf: &Xf, foot: [f32; 2], s: f32, seed: f32) {
    let top = [foot[0] - 4.0 * s, foot[1] + 70.0 * s];
    let trunk = [
        xf.px(foot),
        xf.px([foot[0] - 2.0 * s, foot[1] + 35.0 * s]),
        xf.px(top),
    ];
    t.strip(&trunk, 12.0 * s, 9.0 * s, Sheet::Paper, BARK, seed, 0.8);
    let mut frond = [[0.0f32; 2]; 19];
    for f in 0..7 {
        let a = 0.25 + 2.65 * f as f32 / 6.0;
        let len = (44.0 + 14.0 * hash(seed, f as f32)) * s;
        let (dx, dy) = (a.cos(), a.sin());
        // a frond arches: out, then down at its tip
        for (i, q) in frond.iter_mut().enumerate().take(10) {
            let u = i as f32 / 9.0;
            let w = (1.0 - u) * 7.0 * s * if i % 2 == 0 { 1.0 } else { 0.35 };
            let x = top[0] + dx * len * u;
            let y = top[1] + dy * len * u - 18.0 * s * u * u;
            *q = xf.px([x - dy * w, y + dx * w]);
        }
        for i in 0..9 {
            let u = 1.0 - i as f32 / 9.0;
            let w = (1.0 - u) * 7.0 * s * if i % 2 == 0 { 0.35 } else { 1.0 };
            let x = top[0] + dx * len * u;
            let y = top[1] + dy * len * u - 18.0 * s * u * u;
            frond[10 + i] = xf.px([x + dy * w, y - dx * w]);
        }
        t.piece(&frond, Sheet::Paper, FERN, seed + 1.0 + f as f32, 0.7, 0.2);
    }
}

/// A call's two graphs cut as paper at `x, y`, `w` wide: the strength graph (pink, `hs` tall) under the
/// pitch graph (its colour, `hp` tall at its highest), their top edges the curves.
#[allow(clippy::too_many_arguments)] // a graph is its call, where it lies and its two heights
pub fn graphs(
    t: &mut Table,
    xf: &Xf,
    mode: Mode,
    k: usize,
    [x, y, w]: [f32; 3],
    [hs, hp]: [f32; 2],
    tone: f32,
    seed: f32,
    o: &mut Vec<[f32; 2]>,
) {
    let n = 40;
    let shade = |c: [f32; 4]| {
        [
            c[0] * tone + KRAFT[0] * (1.0 - tone),
            c[1] * tone + KRAFT[1] * (1.0 - tone),
            c[2] * tone + KRAFT[2] * (1.0 - tone),
            c[3],
        ]
    };
    o.clear();
    o.push(xf.px([x, y]));
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let (_, st) = calls::graph(mode, k, u);
        o.push(xf.px([x + w * u, y + 1.5 + st * hs]));
    }
    o.push(xf.px([x + w, y]));
    let pts = std::mem::take(o);
    t.piece(&pts, Sheet::Paper, shade(PINK), seed, 0.5, 0.15);
    let y1 = y + hs * 0.6;
    o.clear();
    o.push(xf.px([x, y1]));
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let (p, _) = calls::graph(mode, k, u);
        o.push(xf.px([x + w * u, y1 + 3.0 + p * hp]));
    }
    o.push(xf.px([x + w, y1]));
    t.piece(
        o,
        Sheet::Paper,
        shade(CALL_PAPER[k % CALLS]),
        seed + 0.5,
        0.9,
        0.15,
    );
    let _ = pts;
}

/// A button: a card of stiff paper with the call's graphs sewn on, standing on a tab of its player's
/// colour. `tone` 1 bright (his turn) to 0.5 (waiting); `stand` 0 lying flat to 1 raised off the paper
/// (his turn: press me); `fold` 0 standing to 1 folded flat away (the call he may not add); `press` 0..1
/// as it is pushed down; `hint` 0..1 how far it rises to say "this one next", `bob` -1..1 its pulse.
pub struct Button {
    pub k: usize,
    pub mode: Mode,
    pub tone: f32,
    pub stand: f32,
    pub fold: f32,
    pub press: f32,
    pub hint: f32,
    pub bob: f32,
    pub band: [f32; 4],
}

pub fn button(t: &mut Table, xf: &Xf, lay: &Lay, b: &Button, o: &mut Vec<[f32; 2]>) {
    let [x, y, w, h] = lay.button(b.k);
    let h = h * (1.0 - 0.72 * b.fold);
    let stand = (b.stand * (1.0 - b.press) * (1.0 - b.fold)).clamp(0.0, 1.0);
    let rise = b.hint * (5.0 + 2.5 * b.bob);
    // how far the card is off the paper: its edge shows below it, its shadow falls longer
    let up = 3.0 * stand + rise;
    let lift = 0.5 + 3.0 * stand + 0.8 * rise;
    let tone = b.tone * (1.0 - 0.45 * b.fold);
    // the tab it stands on: a tongue of the player's colour showing below the card, toward him
    let tab = [
        xf.px([x + w * 0.3, y + 4.0]),
        xf.px([x + w * 0.36, y - 9.0]),
        xf.px([x + w * 0.64, y - 9.0]),
        xf.px([x + w * 0.7, y + 4.0]),
    ];
    let band = mix(KRAFT, b.band, 0.45 + 0.55 * tone);
    t.piece(&tab, Sheet::Paper, band, 50.0 + b.k as f32, 0.7, 0.4);
    let shade = 0.55 + 0.45 * tone;
    let c = [CARD[0] * shade, CARD[1] * shade, CARD[2] * shade, 1.0];
    if up > 0.3 {
        // the card's thickness, seen as it stands off the paper
        let edge = rect(xf, x, y, w, up + 1.0);
        let e = [c[0] * 0.62, c[1] * 0.6, c[2] * 0.56, 1.0];
        t.piece(&edge, Sheet::Paper, e, 64.0 + b.k as f32, 0.6, 0.3);
    }
    let card = rect(xf, x, y + up, w, h);
    t.piece(&card, Sheet::Paper, c, 60.0 + b.k as f32, lift, 0.4);
    let pad = w * 0.08;
    graphs(
        t,
        xf,
        b.mode,
        b.k,
        [x + pad, y + up + pad * 0.6, w - 2.0 * pad],
        [h * 0.16, h * 0.62],
        tone,
        70.0 + b.k as f32,
        o,
    );
    // the stitch that holds them to the card, in his colour while it is his turn
    let sy = y + up + pad * 0.35;
    let thread = mix(THREAD, b.band, stand);
    t.stitch(
        xf.px([x + pad, sy]),
        xf.px([x + w - pad, sy]),
        1.0 + 0.8 * stand,
        thread,
        b.k as f32,
    );
    if b.hint > 0.05 {
        // "this one": a running stitch of his thread round the card
        let a = 0.4 + 0.6 * b.hint;
        let th = [b.band[0], b.band[1], b.band[2], a];
        let (x0, y0, x1, y1) = (x - 4.0, y + up - 4.0, x + w + 4.0, y + up + h + 4.0);
        for (p, q) in [
            ([x0, y0], [x1, y0]),
            ([x1, y0], [x1, y1]),
            ([x1, y1], [x0, y1]),
            ([x0, y1], [x0, y0]),
        ] {
            t.stitch(xf.px(p), xf.px(q), 2.4, th, 80.0 + b.k as f32);
        }
    }
}

/// The player's ribbon the cards stand on, and a stitched thread from it, up his side, to his half of the
/// roll: what is his, tied together.
pub fn ribbon(t: &mut Table, xf: &Xf, lay: &Lay, band: [f32; 4], seed: f32) {
    let [x0, y, _, h] = lay.button(0);
    let [x3, _, w, _] = lay.button(CALLS - 1);
    let (a, b) = (x0 - 14.0, x3 + w + 14.0);
    let r = [
        xf.px([a, y + h * 0.3]),
        xf.px([b, y + h * 0.3]),
        xf.px([b + 6.0, y + h * 0.5]),
        xf.px([b, y + h * 0.7]),
        xf.px([a, y + h * 0.7]),
        xf.px([a - 6.0, y + h * 0.5]),
    ];
    t.piece(&r, Sheet::Paper, band, seed, 0.8, 0.3);
    t.stitch(
        xf.px([a + 2.0, y + h * 0.5]),
        xf.px([b - 2.0, y + h * 0.5]),
        1.0,
        THREAD,
        seed + 1.0,
    );
    // the tether: from the ribbon's end, up beside the floor, to the roll
    let tx = (b + 4.0).min(lay.across - 8.0);
    let path = [
        [tx, y + h * 0.5],
        [tx + 3.0, lay.horizon() * 0.6 + y * 0.4],
        [tx - 2.0, lay.deep - BAND - 40.0],
        [tx, lay.deep - BAND + 2.0],
    ];
    for i in 0..path.len() - 1 {
        t.stitch(
            xf.px(path[i]),
            xf.px(path[i + 1]),
            2.4,
            band,
            seed + 2.0 + i as f32,
        );
    }
}

/// A piece of a call sewn on the roll: which, how far along the roll (0 at the tone arm), and whether it
/// was a wrong copy (torn).
#[derive(Clone, Copy, Debug)]
pub struct Sewn {
    pub k: u8,
    pub mode: Mode,
    pub wrong: bool,
    pub seq: u32,
}

/// The roll's half on this side, its pieces, and the tone arm reading the one under it.
/// His half is tinted toward his colour and edged on his side with a selvage of it.
pub fn roll(
    t: &mut Table,
    xf: &Xf,
    lay: &Lay,
    (pieces, at): (&[Sewn], f32),
    color: [f32; 4],
    o: &mut Vec<[f32; 2]>,
) {
    let y0 = lay.deep - BAND;
    let band = rect(xf, -20.0, y0, lay.across + 40.0, BAND + 2.0);
    t.piece(&band, Sheet::Kraft, mix(ROLL, color, 0.16), 90.0, 1.4, 0.3);
    let edge = rect(xf, -20.0, y0 - 1.0, lay.across + 40.0, 7.0);
    t.piece(&edge, Sheet::Paper, color, 92.0, 0.8, 0.4);
    t.stitch(
        xf.px([0.0, y0 + 2.5]),
        xf.px([lay.across, y0 + 2.5]),
        1.0,
        THREAD,
        91.0,
    );
    let ax = lay.arm_x();
    let mut arm_y = y0 + 14.0;
    for p in pieces {
        let off = p.seq as f32 - at;
        let x = ax + off * PIECE;
        if x > ax + PIECE || x + PIECE < -10.0 {
            continue;
        }
        let tone = if p.wrong { 0.55 } else { 1.0 };
        graphs(
            t,
            xf,
            p.mode,
            p.k as usize,
            [x, y0 + 7.0, PIECE - 3.0],
            [10.0, BAND - 26.0],
            tone,
            100.0 + p.seq as f32,
            o,
        );
        if p.wrong {
            tear(t, xf, x, y0, p.seq as f32, o);
        }
        if (0.0..1.0).contains(&-off) {
            let u = -off;
            let (pp, _) = calls::graph(p.mode, p.k as usize, u);
            arm_y = y0 + 7.0 + 6.0 + 3.0 + pp * (BAND - 26.0);
        }
    }
    // the tone arm: a strip from its pivot, a blue-and-white disc riding the edge
    let pivot = [ax + 46.0, lay.deep - 4.0];
    let disc = [ax, arm_y + 4.0];
    t.strip(
        &[xf.px(pivot), xf.px(disc)],
        3.0,
        2.2,
        Sheet::Paper,
        LOG,
        95.0,
        1.2,
    );
    disc_at(t, xf, disc, 6.5, 96.0, o);
}

/// A tear across a wrong piece and the roll under it: a ragged gap down to the dark below, the paper's
/// torn fibres pale along both its lips, and a corner of the piece folded back.
fn tear(t: &mut Table, xf: &Xf, x: f32, y0: f32, seed: f32, o: &mut Vec<[f32; 2]>) {
    const N: usize = 9;
    let mut left = [[0.0f32; 2]; N];
    let mut right = [[0.0f32; 2]; N];
    let mid = x + PIECE * 0.5;
    for i in 0..N {
        let y = y0 - 3.0 + (BAND + 6.0) * i as f32 / (N - 1) as f32;
        let j = (hash(seed, i as f32) - 0.5) * 16.0;
        let open = 4.0 + 3.0 * (std::f32::consts::PI * i as f32 / (N - 1) as f32).sin();
        left[i] = [mid + j - open - 2.0 * hash(seed + 1.0, i as f32), y];
        right[i] = [mid + j + open + 2.0 * hash(seed + 2.0, i as f32), y];
    }
    o.clear();
    o.extend(left.iter().map(|&p| xf.px(p)));
    o.extend(right.iter().rev().map(|&p| xf.px(p)));
    t.piece(o, Sheet::Paper, HOLE, seed, 0.0, 0.0);
    let fibre = [0.97, 0.95, 0.89, 0.95];
    for (k, lip) in [left, right].iter().enumerate() {
        let path: [[f32; 2]; N] = std::array::from_fn(|i| xf.px(lip[i]));
        t.strip(
            &path,
            2.6,
            1.8,
            Sheet::Tissue,
            fibre,
            seed + 3.0 + k as f32,
            0.0,
        );
    }
    // the corner of the right half, folded back on itself: the paper's pale back showing
    let c = right[N - 3];
    let flap = [
        xf.px(c),
        xf.px([c[0] + 15.0, c[1] + 5.0]),
        xf.px([c[0] + 5.0, c[1] + 15.0]),
    ];
    t.piece(
        &flap,
        Sheet::Paper,
        [0.88, 0.82, 0.70, 1.0],
        seed + 6.0,
        1.6,
        0.3,
    );
}

/// A blue-and-white disc (the machine's tone-strength discs were blue and white).
pub fn disc_at(t: &mut Table, xf: &Xf, c: [f32; 2], r: f32, seed: f32, o: &mut Vec<[f32; 2]>) {
    ellipse_in(xf, c, [r, r], o);
    t.piece(o, Sheet::Paper, DISC_BLUE, seed, 0.9, 0.0);
    ellipse_in(xf, c, [r * 0.55, r * 0.55], o);
    t.piece(o, Sheet::Paper, DISC_WHITE, seed + 1.0, 0.0, 0.0);
}

/// A punched hole in the paper (a score not yet won, a beat counted).
pub fn hole_at(t: &mut Table, xf: &Xf, c: [f32; 2], r: f32, o: &mut Vec<[f32; 2]>) {
    ellipse_in(xf, c, [r, r], o);
    t.piece(o, Sheet::Paper, HOLE, 7.0, 0.0, 0.0);
}

/// The patience left to the bird whose turn it is: a running stitch of his thread along his edge of the
/// roll, shortening as he waits.
pub fn patience(t: &mut Table, xf: &Xf, lay: &Lay, left: f32, color: [f32; 4]) {
    if left <= 0.0 {
        return;
    }
    let y = lay.deep - BAND + 9.0;
    let x0 = 16.0;
    let x1 = x0 + (lay.across - 32.0) * left.clamp(0.0, 1.0);
    let dark = [color[0] * 0.7, color[1] * 0.7, color[2] * 0.7, 1.0];
    t.stitch(xf.px([x0, y]), xf.px([x1, y]), 3.2, dark, 5.0);
}

/// One of a player's score marks beside his bird: a ring of his thread, round where a feather will go;
/// won, a disc of his colour with a lyrebird's tail feather cut and laid on it. `fill` 0 (not won) to 1,
/// `pop` 0..1 the beat it lands with (it arrives large and settles), `bob` a winner's nod.
pub fn mark(t: &mut Table, xf: &Xf, c: [f32; 2], color: [f32; 4], m: Mark, o: &mut Vec<[f32; 2]>) {
    let r = MARK;
    let n = 14;
    for i in 0..n {
        let a0 = std::f32::consts::TAU * i as f32 / n as f32;
        let a1 = std::f32::consts::TAU * (i as f32 + 0.55) / n as f32;
        let p = |a: f32| xf.px([c[0] + r * a.cos(), c[1] + r * a.sin()]);
        t.stitch(p(a0), p(a1), 2.4, color, 40.0 + i as f32);
    }
    if m.fill <= 0.0 {
        return;
    }
    let s = 1.0 + 0.45 * m.pop;
    let c = [c[0], c[1] + m.bob];
    ellipse_in(xf, c, [r * 0.92 * s, r * 0.92 * s], o);
    t.piece(o, Sheet::Paper, color, 300.0 + c[0], 1.2 + 2.0 * m.pop, 0.3);
    // the feather: a lyrate's broad curve with its pale windows, a fan of filaments beside it
    let lean = 0.5 + 0.6 * m.pop;
    let f = |u: f32, v: f32| {
        let (sn, cs) = lean.sin_cos();
        let (x, y) = (v * r * s, (u - 0.5) * 1.7 * r * s);
        xf.px([c[0] + x * cs - y * sn, c[1] + x * sn + y * cs])
    };
    for k in 0..4 {
        let v = -0.28 + 0.14 * k as f32;
        let path = [f(0.0, 0.0), f(0.45, v * 0.6), f(1.0, v + 0.05)];
        t.strip(
            &path,
            1.1,
            0.6,
            Sheet::Tissue,
            FILAMENT,
            320.0 + k as f32,
            0.2,
        );
    }
    let shaft = [f(0.0, 0.0), f(0.3, 0.12), f(0.65, 0.22), f(1.0, 0.1)];
    t.strip(&shaft, 2.0, 5.5, Sheet::Paper, LYRATE, 330.0 + c[0], 0.5);
    for w in 0..3 {
        let u = 0.42 + 0.2 * w as f32;
        let q = f(u, 0.18 + 0.03 * w as f32);
        ellipse_in(xf, [0.0, 0.0], [1.3, 1.3], o);
        let base = xf.px([0.0, 0.0]);
        for p in o.iter_mut() {
            *p = [p[0] - base[0] + q[0], p[1] - base[1] + q[1]];
        }
        t.piece(o, Sheet::Paper, WINDOW, 340.0 + w as f32, 0.0, 0.0);
    }
}

/// How a score mark stands now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mark {
    pub fill: f32,
    pub pop: f32,
    pub bob: f32,
}

const FILAMENT: [f32; 4] = [0.95, 0.94, 0.89, 1.0];
const LYRATE: [f32; 4] = [0.30, 0.22, 0.16, 1.0];
const WINDOW: [f32; 4] = [0.90, 0.80, 0.62, 1.0];

const FAR: [f32; 4] = [0.47, 0.36, 0.25, 1.0];
const FARTHER: [f32; 4] = [0.51, 0.40, 0.28, 1.0];

/// The forest behind, cut from two darker browns of the same wrapping paper: the gully's far slope and the
/// crowns of tree ferns along it.
pub fn far(t: &mut Table, xf: &Xf, lay: &Lay, seed: f32, o: &mut Vec<[f32; 2]>) {
    let hz = lay.horizon();
    let top = lay.deep - BAND - 6.0;
    let s = lay.scale();
    for (layer, color, rise) in [(0, FARTHER, 0.78f32), (1, FAR, 0.45)] {
        o.clear();
        o.push(xf.px([-10.0, hz - 10.0]));
        let n = 16;
        for i in 0..=n {
            let x = lay.across * i as f32 / n as f32;
            let h = hz + (top - hz) * rise * (0.75 + 0.5 * hash(seed + layer as f32, i as f32));
            o.push(xf.px([x, h]));
        }
        o.push(xf.px([lay.across + 10.0, hz - 10.0]));
        let pts = std::mem::take(o);
        t.piece(
            &pts,
            Sheet::Kraft,
            color,
            seed + 3.0 * layer as f32,
            0.6,
            1.2,
        );
        *o = pts;
    }
    // far tree ferns, a crown on a thin stem
    for i in 0..4 {
        let x = lay.across * (0.08 + 0.28 * i as f32 + 0.06 * hash(seed, i as f32 + 9.0));
        let y = hz + (top - hz) * (0.25 + 0.2 * hash(seed + 5.0, i as f32));
        let path = [xf.px([x, hz]), xf.px([x + 2.0, y])];
        t.strip(
            &path,
            4.0 * s,
            3.0 * s,
            Sheet::Paper,
            FAR,
            seed + 30.0 + i as f32,
            0.3,
        );
        o.clear();
        for k in 0..14 {
            let a = std::f32::consts::TAU * k as f32 / 14.0;
            let r = if k % 2 == 0 { 26.0 } else { 9.0 } * s;
            o.push(xf.px([x + 2.0 + r * a.cos(), y + 0.45 * r * a.sin()]));
        }
        t.piece(
            o,
            Sheet::Paper,
            [0.33, 0.36, 0.22, 1.0],
            seed + 40.0 + i as f32,
            0.4,
            0.4,
        );
    }
}
