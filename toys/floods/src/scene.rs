//! Where things are, and what is drawn on the paper and held: the view from the right bank at Niamey,
//! across the Niger to the town, the river running left (upstream, from Mali) to right, the Kennedy
//! bridge's long deck crossing downstream. The sky is a coloured card; the far bank, the near bank's sand
//! and the river are painted (`camera.wgsl`, and the wash here); the town, the bridge and the gauge's
//! plates up the bank are drawn once in pen on paper and photographed in every frame alike.

use crate::pen::{ink, Pen, BLACK};
use crate::river::{River, LOW, NX, NY, TOP};

/// Where the picture falls on this screen (px).
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    /// Pixels a point.
    pub k: f32,
    /// The far bank's top (the town stands on it), its waterline, the near waterline.
    pub far_top: f32,
    pub far_shore: f32,
    pub near_shore: f32,
}

/// The near waterline's place down the screen at low water and at the gauge's top (fractions of h).
const NEAR_LOW: f32 = 0.68;
const NEAR_HIGH: f32 = 0.88;

impl Layout {
    pub fn of(w: f32, h: f32, k: f32, level: f32) -> Layout {
        let (w, h, k) = (w.max(1.0), h.max(1.0), k.max(0.5));
        // a wide screen (an iPad on its side) keeps the river's proportions by its height
        let u = ((level - LOW) / (TOP - LOW)).clamp(0.0, 1.0);
        Layout {
            w,
            h,
            k,
            far_top: h * 0.285,
            far_shore: h * (0.335 - 0.012 * u),
            near_shore: h * (NEAR_LOW + (NEAR_HIGH - NEAR_LOW) * u),
        }
    }

    /// The near waterline at `level`.
    pub fn shore_at(&self, level: f32) -> f32 {
        let u = ((level - LOW) / (TOP - LOW)).clamp(0.0, 1.0);
        self.h * (NEAR_LOW + (NEAR_HIGH - NEAR_LOW) * u)
    }

    /// A place on the river's surface: `x` 0..1 across the screen, `v` 0 (far bank) to 1 (near bank).
    pub fn on_river(&self, x: f32, v: f32) -> [f32; 2] {
        let v = v.clamp(0.0, 1.0);
        [
            x * self.w,
            self.far_shore + (self.near_shore - self.far_shore) * v.powf(1.35),
        ]
    }

    /// How big a thing is at `v` across the river, against one at the near bank (the far bank is far).
    pub fn scale(&self, v: f32) -> f32 {
        0.32 + 0.68 * v.clamp(0.0, 1.0)
    }

    /// The width of the picture to size things by: the short side, so a wide screen doesn't make giants.
    pub fn unit(&self) -> f32 {
        self.w.min(self.h * 0.56)
    }
}

/// The water's colours: low water's grey-green, the red flood's laterite, the black flood's dark.
const LOWWATER: [f32; 3] = [0.38, 0.45, 0.40];
const RED: [f32; 3] = [0.70, 0.30, 0.14];
const DARK: [f32; 3] = [0.07, 0.10, 0.13];

pub fn water(red: f32, dark: f32) -> [f32; 3] {
    let mut c = LOWWATER;
    let d = dark.clamp(0.0, 1.0).powf(0.6);
    for i in 0..3 {
        c[i] = c[i] + (RED[i] - c[i]) * red;
        c[i] = c[i] + (DARK[i] - c[i]) * d;
    }
    c
}

/// The river washed onto the paper, a brushstroke a cell of the grid: the same strokes every drawing
/// (the brush's wander fixed by `seed`), their colours the water's.
pub fn wash(pen: &mut Pen, at: &Layout, river: &River) {
    let dx = 1.0 / NX as f32;
    for j in 0..NY {
        let v = (j as f32 + 0.5) / NY as f32;
        let v0 = j as f32 / NY as f32;
        let v1 = (j + 1) as f32 / NY as f32;
        let y0 = at.on_river(0.0, v0)[1];
        let y1 = at.on_river(0.0, v1)[1];
        let r = ((y1 - y0) * 0.95).max(1.5 * at.k);
        for i in 0..NX {
            let (red, dark) = river.dye(i, j);
            let mut c = water(red, dark);
            // the brush laid the paint unevenly
            let n = pen.rng.signed() * 0.035;
            c.iter_mut().for_each(|x| *x = (*x + n).clamp(0.0, 1.0));
            let x0 = (i as f32 + 0.1) * dx * at.w;
            let x1 = (i as f32 + 0.9) * dx * at.w;
            let y = at.on_river(0.0, v)[1] + pen.rng.signed() * 0.6 * at.k;
            pen.p.line([x0, y], [x1, y], r, 0.5 * r, ink(c, 1.0));
        }
    }
}

/// Mud-brick and whitewash, the town's two colours.
const BRICK: [f32; 3] = [0.72, 0.52, 0.34];
const WHITE: [f32; 3] = [0.92, 0.89, 0.80];
const LEAF: [f32; 3] = [0.20, 0.33, 0.18];

/// The town on the far bank, drawn in pen once: flat-roofed houses, a minaret, palms and neem trees, a
/// water tower.
pub fn town(pen: &mut Pen, at: &Layout) {
    let base = at.far_top + 2.0 * at.k;
    let u = at.unit() / 390.0 * 1.45;
    let mut x = -10.0 * at.k;
    let mut n = 0u32;
    while x < at.w + 20.0 * at.k {
        n += 1;
        let r = pen.rng.uniform();
        let wdt = (14.0 + 26.0 * pen.rng.uniform()) * u;
        if r < 0.22 {
            tree(pen, [x + wdt * 0.5, base], u, n.is_multiple_of(3));
        } else {
            let tall = (8.0 + 12.0 * pen.rng.uniform()) * u;
            house(pen, x, wdt, base, tall, n.is_multiple_of(4));
        }
        // the mosque's minaret, a little left of the middle
        if n == 9 {
            minaret(pen, [x + wdt + 6.0 * u, base], u);
            x += 12.0 * u;
        }
        if n == 15 {
            tower(pen, [x + wdt + 8.0 * u, base], u);
            x += 14.0 * u;
        }
        x += wdt + (1.0 + 4.0 * pen.rng.uniform()) * u;
    }
}

fn house(pen: &mut Pen, x: f32, w: f32, base: f32, tall: f32, white: bool) {
    let c = if white { WHITE } else { BRICK };
    let k = pen.k;
    let top = base - tall;
    // the wall, filled in strokes, then outlined
    let mut y = top + tall * 0.25;
    while y < base {
        pen.band([x + 1.0, y], [x + w - 1.0, y], tall * 0.25, c, 1.0);
        y += tall * 0.35;
    }
    pen.line(
        &[[x, base], [x, top], [x + w, top], [x + w, base]],
        0.7 * k,
        BLACK,
    );
    // the parapet's spouts and a dark door or window
    pen.stroke(
        [x - 1.5 * k, top + 1.0 * k],
        [x + 1.5 * k, top + 1.5 * k],
        0.6 * k,
        BLACK,
    );
    let d = [x + w * 0.35, base - tall * 0.45];
    pen.band(d, [d[0], base - 1.0], (w * 0.08).max(0.8 * k), BLACK, 0.9);
}

fn tree(pen: &mut Pen, foot: [f32; 2], u: f32, palm: bool) {
    let k = pen.k;
    if palm {
        // a doum palm: a thin trunk, a fan of fronds
        let top = [foot[0] + 1.5 * u, foot[1] - 30.0 * u];
        pen.stroke(foot, top, 0.8 * k, BLACK);
        for a in 0..7 {
            let t = -2.6 + a as f32 * 0.37;
            let tip = [
                top[0] + t.cos() * 11.0 * u,
                top[1] + t.sin() * 8.0 * u + 4.0 * u,
            ];
            pen.stroke(top, tip, 0.7 * k, BLACK);
        }
    } else {
        // a neem: a dark round crown on a short trunk
        let c = [foot[0], foot[1] - 15.0 * u];
        pen.stroke(foot, c, 1.0 * k, BLACK);
        for _ in 0..6 {
            let q = [
                c[0] + pen.rng.signed() * 8.0 * u,
                c[1] + pen.rng.signed() * 5.0 * u,
            ];
            pen.blot(q, 6.5 * u, LEAF, 1.0);
        }
    }
}

fn minaret(pen: &mut Pen, foot: [f32; 2], u: f32) {
    let k = pen.k;
    let top = foot[1] - 44.0 * u;
    let mut y = foot[1] - 2.0 * u;
    while y > top {
        pen.band(
            [foot[0], y],
            [foot[0], (y - 6.0 * u).max(top)],
            3.0 * u,
            WHITE,
            1.0,
        );
        y -= 6.0 * u;
    }
    pen.line(
        &[
            [foot[0] - 3.5 * u, foot[1]],
            [foot[0] - 3.0 * u, top],
            [foot[0] + 3.0 * u, top],
            [foot[0] + 3.5 * u, foot[1]],
        ],
        0.6 * k,
        BLACK,
    );
    // the gallery and the little dome with its crescent
    pen.stroke(
        [foot[0] - 5.5 * u, top + 9.0 * u],
        [foot[0] + 5.5 * u, top + 9.0 * u],
        0.7 * k,
        BLACK,
    );
    pen.blot([foot[0], top - 2.0 * u], 3.2 * u, [0.34, 0.55, 0.46], 1.0);
    pen.ring([foot[0], top - 8.0 * u], 2.0 * u, 0.5 * k, BLACK, 1.0);
}

fn tower(pen: &mut Pen, foot: [f32; 2], u: f32) {
    let k = pen.k;
    let top = foot[1] - 34.0 * u;
    pen.stroke(
        [foot[0] - 4.0 * u, foot[1]],
        [foot[0] - 2.0 * u, top + 6.0 * u],
        0.6 * k,
        BLACK,
    );
    pen.stroke(
        [foot[0] + 4.0 * u, foot[1]],
        [foot[0] + 2.0 * u, top + 6.0 * u],
        0.6 * k,
        BLACK,
    );
    pen.band(
        [foot[0] - 6.0 * u, top],
        [foot[0] + 6.0 * u, top],
        4.0 * u,
        WHITE,
        1.0,
    );
    pen.line(
        &[
            [foot[0] - 7.0 * u, top + 4.0 * u],
            [foot[0] - 7.0 * u, top - 4.0 * u],
            [foot[0] + 7.0 * u, top - 4.0 * u],
            [foot[0] + 7.0 * u, top + 4.0 * u],
        ],
        0.6 * k,
        BLACK,
    );
}

/// The Kennedy bridge downstream (1970): its deck runs from the far bank out of the picture on the right,
/// on piers standing in the river; the river climbs them as it rises.
pub fn bridge(pen: &mut Pen, at: &Layout, level: f32) {
    let k = at.k;
    let u = at.unit() / 390.0;
    // the deck from the far bank (x 0.66) to past the right edge, nearer as it goes
    let a = [at.w * 0.64, at.far_top + 4.0 * u];
    let b = [
        at.w * 1.08,
        at.far_shore + (at.near_shore - at.far_shore) * 0.28,
    ];
    let n = 9;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let d = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let sc = 0.35 + 0.65 * t;
        // the low-water surface under the pier, and how far up the pier the river now stands
        let foot = d[1] + (20.0 + 6.0 * (1.0 - t)) * u * sc;
        let rise = (level - LOW) * 2.6 * u * sc;
        let wet = foot - rise;
        if wet > d[1] + 1.5 * k {
            pen.band(
                [d[0], d[1]],
                [d[0], wet],
                1.6 * u * sc,
                [0.55, 0.52, 0.48],
                1.0,
            );
            pen.stroke(
                [d[0] - 2.5 * u * sc, wet],
                [d[0] + 2.5 * u * sc, wet],
                0.5 * k,
                BLACK,
            );
        }
    }
    // the deck: two pen lines and the parapet's posts
    let thick = |t: f32| (2.0 + 4.0 * t) * u;
    for s in [0.0f32, 1.0] {
        pen.stroke(
            [a[0], a[1] + s * thick(0.0)],
            [b[0], b[1] + s * thick(1.0)],
            0.7 * k,
            BLACK,
        );
    }
    for i in 0..28 {
        let t = i as f32 / 27.0;
        let d = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        pen.stroke(d, [d[0], d[1] - thick(t) * 0.8], 0.35 * k, BLACK);
    }
}

/// A pirogue pulled up on the near bank, its pole laid across it, a net drying on two stakes beside it.
pub fn beached(pen: &mut Pen, at: &Layout) {
    let k = at.k;
    let u = at.unit() / 390.0 * 1.9;
    let y = at.h * 0.955;
    if y < at.near_shore + 30.0 * u {
        return;
    }
    let (x0, x1) = (at.w * 0.52, at.w * 0.52 + 80.0 * u);
    let hull = [0.30, 0.17, 0.09];
    let mut top = [[0.0f32; 2]; 9];
    for (s, q) in top.iter_mut().enumerate() {
        let t = s as f32 / 8.0;
        let end = (2.0 * t - 1.0).abs();
        *q = [x0 + (x1 - x0) * t, y - 4.0 * u - end.powi(4) * 4.0 * u];
    }
    for s in 0..8 {
        let t = (s as f32 + 0.5) / 8.0;
        let depth = 4.0 * u * (1.0 - (2.0 * t - 1.0).powi(4));
        let (a, c) = (top[s], top[s + 1]);
        pen.band(
            [a[0], a[1] + depth * 0.5],
            [c[0], c[1] + depth * 0.5],
            depth * 0.7 + u,
            hull,
            1.0,
        );
    }
    pen.line(&top, 0.55 * k, BLACK);
    pen.stroke(
        [x0 - 10.0 * u, y - 8.0 * u],
        [x1 + 6.0 * u, y - 3.0 * u],
        0.55 * k,
        [0.25, 0.17, 0.10],
    );
    // the net on its stakes
    let (s0, s1) = ([at.w * 0.1, y], [at.w * 0.1 + 60.0 * u, y + 2.0 * u]);
    for s in [s0, s1] {
        pen.stroke(s, [s[0], s[1] - 26.0 * u], 0.6 * k, BLACK);
    }
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let x = s0[0] + (s1[0] - s0[0]) * t;
        let sag = 4.0 * u * (1.0 - (2.0 * t - 1.0).powi(2));
        pen.stroke(
            [x, s0[1] - 25.0 * u + sag],
            [x + 2.0 * u, s0[1] - 6.0 * u],
            0.3 * k,
            BLACK,
        );
    }
    for r in 0..4 {
        let yy = s0[1] - 24.0 * u + r as f32 * 5.0 * u;
        let mut pts = [[0.0f32; 2]; 9];
        for (i, p) in pts.iter_mut().enumerate() {
            let t = i as f32 / 8.0;
            *p = [
                s0[0] + (s1[0] - s0[0]) * t,
                yy + 4.0 * u * (1.0 - (2.0 * t - 1.0).powi(2)),
            ];
        }
        pen.line(&pts, 0.3 * k, BLACK);
    }
}
