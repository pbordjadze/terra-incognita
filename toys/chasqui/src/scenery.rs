//! The ground a page is drawn on, in the manner of the Nueva corónica's landscapes: mountains as rows of
//! rounded peaks outlined in pen with short strokes down their sides, snow lines on the far ones, the
//! road a firm line with tufts of grass along it, terraces stepped down the slope, fields in furrows, a
//! river as a wavy double line, the sun and moon with faces. Each layer is its own cutting: it covers
//! what is behind it with its paper and is slid along at its own distance as the camera follows the
//! runner (near layers fast, far ones slow), as cuttings were slid under the camera between frames.

use crate::ink::{Ink, Pen, INK, PAPER};
use crate::road::{Kind, Rng, Stage, LEN};

/// The page's geometry: the frame inside the margins, and where the world is in it.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub w: f32,
    pub h: f32,
    /// The ruled frame (left, top, right, bottom), pixels.
    pub l: f32,
    pub t: f32,
    pub r: f32,
    pub b: f32,
    /// Pixels a unit (a figure's height).
    pub k: f32,
    /// The camera: the world point drawn at `anchor` (x along the stage, y height).
    pub cam: [f32; 2],
    pub anchor: [f32; 2],
    /// The pen's width for a plain line.
    pub pen: f32,
}

impl Frame {
    pub fn new(w: f32, h: f32, cam: [f32; 2]) -> Frame {
        let m = (w * 0.05).max(8.0);
        let l = m;
        let r = w - m;
        let t = h * 0.135;
        let b = h - m * 1.9;
        let k = (r - l) / 2.0;
        Frame {
            w,
            h,
            l,
            t,
            r,
            b,
            k,
            cam,
            anchor: [l + (r - l) * 0.4, t + (b - t) * 0.64],
            pen: (w / 420.0).max(1.4),
        }
    }

    /// A world point (x along the stage, y up) on the page, at a layer's distance (1 near, less far).
    pub fn at(&self, x: f32, y: f32, depth: f32) -> [f32; 2] {
        [
            self.anchor[0] + (x - self.cam[0]) * self.k * depth,
            self.anchor[1] - (y - self.cam[1]) * self.k * depth,
        ]
    }

    /// The world x at a page x, for the near layer.
    pub fn world_x(&self, px: f32) -> f32 {
        self.cam[0] + (px - self.anchor[0]) / self.k
    }
}

/// The sky: the sun with its face crossing the frame through the day, the moon after dark, the night's
/// hatching drawn over the sky as the light goes.
pub fn sky(ink: &mut Ink, f: &Frame, day: f32, light: f32, seed: f32) {
    let s = day.clamp(0.0, 1.1);
    let cx = f.l + (f.r - f.l) * (0.08 + 0.84 * s.min(1.0));
    let arc = (s.min(1.0) * std::f32::consts::PI).sin();
    // low at sunrise and sunset, high over the page at noon
    let cy = f.t + (f.b - f.t) * (0.5 - 0.44 * arc);
    let r = (f.r - f.l) * 0.07;
    if light < 0.98 {
        // night comes on as close strokes across the sky
        let dark = 1.0 - light;
        let gap = f.pen * (2.6 + 9.0 * (1.0 - dark));
        let mut y = f.t + gap;
        let mut g = Rng(7);
        while y < f.t + (f.b - f.t) * 0.55 {
            let wob = g.range(-0.5, 0.5) * f.pen;
            ink.alpha = dark.min(1.0);
            ink.line(
                &[[f.l, y + wob], [f.r, y - wob]],
                f.pen * (0.5 + 0.7 * dark),
                INK,
                Pen::hand(y),
            );
            y += gap;
        }
        ink.alpha = 1.0;
    }
    if light > 0.02 {
        sun(ink, [cx, cy], r, f.pen, seed);
    } else {
        moon(
            ink,
            [f.l + (f.r - f.l) * 0.7, f.t + (f.b - f.t) * 0.12],
            r * 0.8,
            f.pen,
            seed,
        );
    }
}

fn sun(ink: &mut Ink, c: [f32; 2], r: f32, pen: f32, seed: f32) {
    let p = Pen::hand(seed);
    ink.dot(c, r, PAPER);
    for i in 0..16 {
        let a = i as f32 / 16.0 * std::f32::consts::TAU;
        let (sa, ca) = a.sin_cos();
        if i % 2 == 0 {
            ink.line(
                &[
                    [c[0] + ca * r * 1.15, c[1] + sa * r * 1.15],
                    [c[0] + ca * r * 1.6, c[1] + sa * r * 1.6],
                ],
                pen,
                INK,
                p,
            );
        } else {
            let pts: Vec<[f32; 2]> = (0..6)
                .map(|k| {
                    let d = 1.15 + k as f32 * 0.09;
                    let wob = ((k as f32) * 2.4).sin() * 0.07;
                    let aa = a + wob;
                    [c[0] + aa.cos() * r * d, c[1] + aa.sin() * r * d]
                })
                .collect();
            ink.line(&pts, pen * 0.9, INK, p);
        }
    }
    ink.circle(c, r, pen * 1.3, INK, p);
    face(ink, c, r, pen, p);
}

fn face(ink: &mut Ink, c: [f32; 2], r: f32, pen: f32, p: Pen) {
    ink.line(
        &[
            [c[0] - r * 0.45, c[1] - r * 0.25],
            [c[0] - r * 0.15, c[1] - r * 0.22],
        ],
        pen,
        INK,
        p,
    );
    ink.line(
        &[
            [c[0] + r * 0.15, c[1] - r * 0.22],
            [c[0] + r * 0.45, c[1] - r * 0.25],
        ],
        pen,
        INK,
        p,
    );
    ink.dot([c[0] - r * 0.3, c[1] - r * 0.12], pen * 1.2, INK);
    ink.dot([c[0] + r * 0.3, c[1] - r * 0.12], pen * 1.2, INK);
    ink.line(
        &[
            [c[0], c[1] - r * 0.1],
            [c[0] - r * 0.08, c[1] + r * 0.15],
            [c[0] + r * 0.05, c[1] + r * 0.18],
        ],
        pen,
        INK,
        p,
    );
    ink.line(
        &[
            [c[0] - r * 0.25, c[1] + r * 0.42],
            [c[0], c[1] + r * 0.5],
            [c[0] + r * 0.25, c[1] + r * 0.42],
        ],
        pen,
        INK,
        p,
    );
}

fn moon(ink: &mut Ink, c: [f32; 2], r: f32, pen: f32, seed: f32) {
    let p = Pen::hand(seed + 3.0);
    ink.dot(c, r * 1.4, INK);
    ink.dot(c, r, PAPER);
    ink.circle(c, r, pen * 1.2, INK, p);
    face(ink, c, r, pen, p);
}

/// A range of mountains at a distance (`depth` 0..1), its ridge from humps laid by `seed`; `snow` draws
/// the far ones' snow lines.
pub fn range(
    ink: &mut Ink,
    f: &Frame,
    depth: f32,
    base: f32,
    tall: f32,
    seed: u64,
    snow: bool,
) -> Vec<[f32; 2]> {
    let mut g = Rng(seed);
    let spacing = 1.5 + g.f();
    let n = 9;
    // humps (centre in the layer's own units, height, width), repeating along the road
    let humps: Vec<(f32, f32, f32)> = (0..n)
        .map(|i| {
            (
                i as f32 * spacing + g.range(-0.3, 0.3),
                tall * g.range(0.55, 1.0),
                spacing * g.range(0.55, 0.8),
            )
        })
        .collect();
    let period = n as f32 * spacing;
    let u_at = |px: f32| f.cam[0] * depth + (px - f.anchor[0]) / f.k;
    let ridge = |u: f32| {
        let mut h = 0.0f32;
        for (c, hh, w) in &humps {
            let d = (u - c).rem_euclid(period);
            let d = d.min(period - d) / w;
            h = h.max(hh * (1.0 - d * d).max(0.0).sqrt());
        }
        h
    };
    let y0 = f.anchor[1] - (base - f.cam[1] * depth) * f.k * depth.max(0.25);
    let step = (f.w / 90.0).max(4.0);
    let mut top = Vec::with_capacity(100);
    let mut x = f.l - step;
    while x <= f.r + step {
        top.push([x, y0 - ridge(u_at(x)) * f.k * 0.55]);
        x += step;
    }
    let bottom: Vec<[f32; 2]> = top.iter().map(|p| [p[0], f.b + 4.0]).collect();
    ink.band(&top, &bottom, PAPER);
    let pen = Pen::hand(seed as f32 * 0.001);
    ink.line(&top, f.pen * 1.2, INK, pen);
    // short strokes down each peak's shaded side (where the ridge falls to the right), a row or two deep
    for i in (1..top.len()).step_by(2) {
        let fallr = top[i][1] - top[i - 1][1];
        if fallr <= 0.2 * step * 0.1 {
            continue;
        }
        let slope = (fallr / step).min(3.0);
        let len = f.k * (0.05 + 0.05 * slope.min(1.5));
        for row in 0..2 {
            let o = row as f32 * f.k * 0.06 + f.pen * 2.0;
            let a = [top[i][0] - o * 0.3, top[i][1] + o];
            ink.line(&[a, [a[0] - len * 0.35, a[1] + len]], f.pen * 0.8, INK, pen);
        }
    }
    if snow {
        for (c, hh, w) in &humps {
            if *hh <= tall * 0.75 {
                continue;
            }
            for rep in -1..=1 {
                let cu = c + rep as f32 * period;
                let px = f.anchor[0] + (cu - f.cam[0] * depth) * f.k;
                if px < f.l - w * f.k || px > f.r + w * f.k {
                    continue;
                }
                let peak_y = y0 - hh * f.k * 0.55;
                let sy = peak_y + (y0 - peak_y) * 0.22;
                let pts: Vec<[f32; 2]> = (0..7)
                    .map(|i| {
                        let s = i as f32 / 6.0 - 0.5;
                        [
                            px + s * w * f.k * 0.5,
                            sy + (i as f32 * 2.1).sin() * f.k * 0.02 + s.abs() * f.k * 0.12,
                        ]
                    })
                    .collect();
                ink.line(&pts, f.pen * 0.9, INK, pen);
            }
        }
    }
    top
}

/// The near ground: the road along the stage's heights, what lies below it by the page's kind, and the
/// rope bridge where it crosses the gorge.
pub fn ground(ink: &mut Ink, f: &Frame, st: &Stage, t: f32, sway: f32) {
    let step = (f.w / 120.0).max(3.0);
    let pen = Pen::hand(st.seed as f32 * 1e-6);
    let mut road: Vec<[f32; 2]> = Vec::with_capacity(160);
    let mut x = f.l - step;
    let bridge = st.bridge;
    // the ground's cutting: everything under the road is its paper (the gorge cut out of it)
    let mut segs: Vec<Vec<[f32; 2]>> = vec![Vec::new()];
    while x <= f.r + step {
        let wx = f.world_x(x);
        let on = bridge.is_some_and(|(a, b)| wx > a && wx < b);
        let p = f.at(wx, st.height(wx.clamp(-LEN, 2.0 * LEN)), 1.0);
        if on {
            if !segs.last().is_some_and(|s| s.is_empty()) {
                segs.push(Vec::new());
            }
        } else if let Some(s) = segs.last_mut() {
            s.push(p);
        }
        road.push(p);
        x += step;
    }
    for s in segs.iter().filter(|s| s.len() > 1) {
        let bottom: Vec<[f32; 2]> = s.iter().map(|p| [p[0], f.b + 4.0]).collect();
        ink.band(s, &bottom, PAPER);
        under(ink, f, st, s, t, pen);
        crate::fore::paving(ink, f, s, st.seed, pen);
        ink.line(s, f.pen * 2.2, INK, pen);
        tufts(ink, f, s, st.seed, pen);
    }
    if let Some((a, b)) = bridge {
        gorge(ink, f, st, a, b, t, sway, pen);
    }
    crate::fore::bank(ink, f, st.seed);
}

/// What lies below the road, by the page's kind.
fn under(ink: &mut Ink, f: &Frame, st: &Stage, road: &[[f32; 2]], t: f32, pen: Pen) {
    let k = f.k;
    match st.kind {
        Kind::Terraces => {
            terraces(ink, f, road, pen);
        }
        Kind::Valley => {
            fields(ink, f, st, road, pen);
        }
        Kind::Puna => {
            for p in road.iter().step_by(9) {
                for d in 1..4 {
                    tuft(
                        ink,
                        [p[0] + d as f32 * 7.0, p[1] + d as f32 * 0.35 * k],
                        f.k * 0.07,
                        f.pen,
                        pen,
                    );
                }
            }
        }
        Kind::Springs => {
            crate::places::springs(ink, f, road, t, pen);
        }
        Kind::Volcano => {
            river(ink, f, road_y(road, f.l + (f.r - f.l) * 0.5) + 1.1 * k, pen);
            for p in road.iter().step_by(7) {
                tuft(ink, [p[0], p[1] + 0.5 * k], f.k * 0.08, f.pen, pen);
            }
        }
        Kind::Bridge => {
            for (i, p) in road.iter().enumerate().step_by(4) {
                let l = 0.2 * k + (i % 3) as f32 * 0.08 * k;
                ink.line(
                    &[
                        [p[0], p[1] + 0.15 * k],
                        [p[0] - 0.1 * k, p[1] + 0.15 * k + l],
                    ],
                    f.pen * 0.7,
                    INK,
                    pen,
                );
            }
        }
    }
}
/// Terraces stepped down the slope: each a level top, a riser of fitted stones, a step down.
fn terraces(ink: &mut Ink, f: &Frame, road: &[[f32; 2]], pen: Pen) {
    let k = f.k;
    // terraces stepped down the slope: each a level top, a riser of fitted stones, a step down
    let seg = 0.8 * k;
    let off = (f.cam[0] * k).rem_euclid(seg);
    for row in 1..8 {
        let drop = row as f32 * 0.34 * k;
        let mut x = f.l - off - seg;
        let mut prev: Option<[f32; 2]> = None;
        while x < f.r + seg {
            let y = road_y(road, x + seg * 0.5) + drop;
            let a = [x, y];
            let b = [x + seg, y];
            if let Some(p) = prev {
                ink.line(&[p, a], f.pen * 1.0, INK, pen);
            }
            ink.line(&[a, b], f.pen * 1.2, INK, pen);
            // the riser's stones, under the level
            for j in 0..4 {
                let sx = x + (j as f32 + 0.5 * (row % 2) as f32) * seg * 0.25;
                ink.line(
                    &[
                        [sx, y + 0.06 * k],
                        [sx + seg * 0.11, y + 0.075 * k],
                        [sx + seg * 0.2, y + 0.06 * k],
                    ],
                    f.pen * 0.7,
                    INK,
                    pen,
                );
            }
            prev = Some(b);
            x += seg;
        }
    }
}

/// Fields in furrows down the slope, a tree here and there, the river along the valley floor.
fn fields(ink: &mut Ink, f: &Frame, st: &Stage, road: &[[f32; 2]], pen: Pen) {
    let k = f.k;
    // fields in furrows down the slope, a tree here and there, the river along the valley floor
    let floor = road.iter().map(|p| p[1]).fold(f32::MIN, f32::max) + 1.3 * k;
    let cell = 0.9 * k;
    let off = (f.cam[0] * k).rem_euclid(cell);
    let mut x = f.l - off - cell;
    let mut col = ((f.cam[0] * k - off) / cell).round() as i64;
    while x < f.r + cell {
        let top = road_y(road, x + cell * 0.5) + 0.25 * k;
        let mut g = Rng(st.seed ^ (col as u64).wrapping_mul(0x9e37_79b9));
        let mut y = top;
        while y < floor - 0.2 * k {
            let h = g.range(0.22, 0.34) * k;
            let rim = [
                [x + 2.0, y],
                [x + cell - 2.0, y],
                [x + cell - 2.0, y + h],
                [x + 2.0, y + h],
                [x + 2.0, y],
            ];
            ink.line(&rim, f.pen * 0.9, INK, pen);
            let slant = if g.f() < 0.5 { 0.0 } else { 0.12 * k };
            let n = 4 + (g.f() * 3.0) as usize;
            for j in 1..n {
                let fx = x + cell * j as f32 / n as f32;
                ink.line(
                    &[[fx, y + 3.0], [fx + slant * 0.3, y + h - 3.0]],
                    f.pen * 0.6,
                    INK,
                    pen,
                );
            }
            if g.f() < 0.25 {
                tree(
                    ink,
                    [x + cell * g.range(0.2, 0.8), y + 2.0],
                    0.28 * k,
                    f.pen,
                    pen,
                );
            }
            y += h;
        }
        x += cell;
        col += 1;
    }
    river(ink, f, floor + 0.1 * k, pen);
}

/// The road's height on the page at a page x (between its samples).
fn road_y(road: &[[f32; 2]], x: f32) -> f32 {
    let i = road
        .partition_point(|p| p[0] < x)
        .clamp(1, road.len().max(2) - 1);
    if road.len() < 2 {
        return road.first().map_or(0.0, |p| p[1]);
    }
    let (a, b) = (road[i - 1], road[i]);
    let s = ((x - a[0]) / (b[0] - a[0]).max(1e-3)).clamp(0.0, 1.0);
    a[1] + (b[1] - a[1]) * s
}

fn river(ink: &mut Ink, f: &Frame, y: f32, pen: Pen) {
    for off in [0.0, 0.12] {
        let pts: Vec<[f32; 2]> = (0..40)
            .map(|i| {
                let x = f.l + (f.r - f.l) * i as f32 / 39.0;
                [
                    x,
                    y + off * f.k + ((x + f.cam[0] * f.k) * 0.02).sin() * f.k * 0.03,
                ]
            })
            .collect();
        ink.line(&pts, f.pen, INK, pen);
    }
}

fn tufts(ink: &mut Ink, f: &Frame, road: &[[f32; 2]], seed: u64, pen: Pen) {
    for (i, p) in road.iter().enumerate() {
        let wx = f.world_x(p[0]);
        let cell = (wx * 2.0).floor() as i64;
        let mut g = Rng(seed ^ (cell as u64).wrapping_mul(0x9e37));
        if i % 2 == 0 && g.f() < 0.45 {
            tuft(ink, [p[0], p[1] - f.pen], f.k * 0.06, f.pen, pen);
        }
    }
}

/// A tree as the chronicle draws one: a straight trunk and a round crown scribbled in.
fn tree(ink: &mut Ink, base: [f32; 2], h: f32, w: f32, pen: Pen) {
    ink.line(&[base, [base[0], base[1] - h * 0.6]], w * 1.4, INK, pen);
    let c = [base[0], base[1] - h * 0.8];
    ink.dot(c, h * 0.3, PAPER);
    ink.circle(c, h * 0.3, w, INK, pen);
    for i in 0..5 {
        let a = i as f32 * 1.3;
        let p = [c[0] + a.cos() * h * 0.15, c[1] + a.sin() * h * 0.15];
        ink.line(
            &[
                p,
                [p[0] + h * 0.08, p[1] - h * 0.04],
                [p[0] + h * 0.12, p[1] + h * 0.03],
            ],
            w * 0.7,
            INK,
            pen,
        );
    }
}

/// A tuft of grass (ichu): a few blades from one root.
fn tuft(ink: &mut Ink, at: [f32; 2], s: f32, w: f32, pen: Pen) {
    for b in 0..4 {
        let a = -0.7 + b as f32 * 0.45;
        ink.line(
            &[at, [at[0] + a * s, at[1] - s * (1.0 - a.abs() * 0.3)]],
            w * 0.7,
            INK,
            pen,
        );
    }
}

/// The gorge and its rope bridge: the cliffs falling to the river, the bridge's floor and hand ropes
/// sagging between the anchors, swinging when it is run on too hard.
#[allow(clippy::too_many_arguments)] // the page, the stage, the span, the hour and the swing: one drawing
fn gorge(ink: &mut Ink, f: &Frame, st: &Stage, a: f32, b: f32, t: f32, sway: f32, pen: Pen) {
    let k = f.k;
    let pa = f.at(a, st.height(a), 1.0);
    let pb = f.at(b, st.height(b), 1.0);
    let floor = f.b - 0.35 * k;
    // the cliffs: each its own cutting, a jagged face down to the river, its rock struck in strata
    for (edge, dir) in [(pa, -1.0f32), (pb, 1.0)] {
        let mut face = vec![edge];
        let mut g = Rng(st.seed ^ if dir > 0.0 { 3 } else { 5 });
        let rows = 7;
        for i in 1..=rows {
            let s = i as f32 / rows as f32;
            let y = edge[1] + (floor - edge[1]) * s;
            face.push([edge[0] + dir * (g.range(-0.1, 0.15) + s * 0.25) * k, y]);
        }
        let back = edge[0] + dir * 1.6 * k;
        let mut shape = face.clone();
        shape.push([back, floor]);
        shape.push([back, edge[1]]);
        let anchor = [edge[0] + dir * 0.8 * k, (edge[1] + floor) * 0.5];
        let mut fan = vec![anchor];
        fan.extend(shape.iter().copied());
        fan.push(shape[0]);
        ink.fill(&fan, PAPER);
        ink.line(&face, f.pen * 1.6, INK, pen);
        for i in 1..rows {
            let a = face[i];
            let len = g.range(0.25, 0.6) * k;
            ink.line(
                &[
                    [a[0] + dir * 0.04 * k, a[1] + 0.02 * k],
                    [a[0] + dir * len, a[1] + 0.05 * k],
                ],
                f.pen * 0.8,
                INK,
                pen,
            );
            ink.line(
                &[
                    [a[0] + dir * 0.1 * k, a[1] + 0.09 * k],
                    [a[0] + dir * (len * 0.6), a[1] + 0.11 * k],
                ],
                f.pen * 0.7,
                INK,
                pen,
            );
        }
    }
    river(ink, f, floor, pen);
    // the bridge: floor, two hand ropes, the hangers between
    let swing = sway * (t * 5.5).sin() * 0.07 * k;
    let n = 24;
    let pt = |s: f32, lift: f32| {
        let x = a + (b - a) * s;
        let p = f.at(x, st.height(x) + lift, 1.0);
        [p[0], p[1] + swing * (std::f32::consts::PI * s).sin()]
    };
    let deck: Vec<[f32; 2]> = (0..=n).map(|i| pt(i as f32 / n as f32, 0.0)).collect();
    let rope: Vec<[f32; 2]> = (0..=n).map(|i| pt(i as f32 / n as f32, 0.42)).collect();
    let rope2: Vec<[f32; 2]> = (0..=n)
        .map(|i| pt(i as f32 / n as f32, 0.4))
        .map(|p| [p[0] + 0.05 * k, p[1] - 0.03 * k])
        .collect();
    ink.line(&deck, f.pen * 2.6, INK, pen);
    ink.line(&rope, f.pen * 1.3, INK, pen);
    ink.line(&rope2, f.pen * 1.0, INK, pen);
    for i in 0..=n {
        ink.line(&[deck[i], rope[i]], f.pen * 0.6, INK, pen);
    }
    // the stone anchors at each end
    for (p, d) in [(pa, -1.0f32), (pb, 1.0)] {
        let q = [p[0] + d * 0.12 * k, p[1] - 0.3 * k];
        ink.fill(
            &[
                [p[0], p[1]],
                [q[0], q[1]],
                [q[0] + d * 0.12 * k, q[1]],
                [p[0] + d * 0.24 * k, p[1]],
            ],
            PAPER,
        );
        ink.line(
            &[
                [p[0], p[1]],
                q,
                [q[0] + d * 0.12 * k, q[1]],
                [p[0] + d * 0.24 * k, p[1]],
            ],
            f.pen * 1.2,
            INK,
            pen,
        );
    }
}

/// The relay post: two huts on the rise (Garcilaso: "dos chozas"), their round walls of fitted stones and
/// their thatch.
pub fn huts(ink: &mut Ink, f: &Frame, x: f32, y: f32, seed: f32) {
    for (dx, size, lift) in [(0.55f32, 0.72, 0.18), (-0.15, 0.9, 0.0)] {
        let base = f.at(x + dx, y + lift, 1.0);
        let s = size * f.k;
        ink.keep_clear([base[0] - s * 0.55, base[1] - s, base[0] + s * 0.55, base[1]]);
        hut(
            ink,
            f,
            f.at(x + dx, y + lift, 1.0),
            size * f.k,
            seed + dx,
            f.pen,
        );
    }
}

pub fn hut(ink: &mut Ink, f: &Frame, base: [f32; 2], s: f32, seed: f32, w: f32) {
    let pen = Pen::hand(seed);
    let half = s * 0.42;
    let wall = s * 0.45;
    let x0 = base[0] - half;
    let x1 = base[0] + half;
    let top = base[1] - wall;
    ink.fill(&[[x0, base[1]], [x1, base[1]], [x1, top], [x0, top]], PAPER);
    // fitted stones: courses of arcs
    let mut row = 0;
    let mut y = base[1] - s * 0.08;
    while y > top + s * 0.03 {
        let mut x = x0 + if row % 2 == 0 { 0.0 } else { s * 0.08 };
        while x < x1 - s * 0.05 {
            let xe = (x + s * 0.15).min(x1);
            ink.line(
                &[[x, y], [(x + xe) * 0.5, y - s * 0.02], [xe, y]],
                w * 0.7,
                INK,
                pen,
            );
            x = xe;
        }
        y -= s * 0.09;
        row += 1;
    }
    // the door
    let d = s * 0.11;
    ink.fill(
        &[
            [base[0] - d, base[1]],
            [base[0] + d, base[1]],
            [base[0] + d * 0.8, base[1] - wall * 0.75],
            [base[0] - d * 0.8, base[1] - wall * 0.75],
        ],
        INK,
    );
    ink.line(
        &[[x0, base[1]], [x0, top], [x1, top], [x1, base[1]]],
        w * 1.3,
        INK,
        pen,
    );
    // the thatch: a cone, struck through with straw
    let apex = [base[0] + s * 0.03, top - s * 0.55];
    let eave_l = [x0 - s * 0.1, top + s * 0.04];
    let eave_r = [x1 + s * 0.1, top + s * 0.04];
    ink.fill(&[apex, eave_r, eave_l], PAPER);
    for i in 1..12 {
        let u = i as f32 / 12.0;
        let e = [eave_l[0] + (eave_r[0] - eave_l[0]) * u, eave_l[1]];
        ink.line(
            &[
                [
                    apex[0] + (e[0] - apex[0]) * 0.15,
                    apex[1] + (e[1] - apex[1]) * 0.15,
                ],
                e,
            ],
            w * 0.7,
            INK,
            pen,
        );
    }
    ink.line(&[eave_l, apex, eave_r, eave_l], w * 1.3, INK, pen);
    let _ = f;
}
