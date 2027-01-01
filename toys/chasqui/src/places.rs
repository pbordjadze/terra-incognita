//! What makes each page its own place on the road north (SOURCES.md): Huánuco Pampa's plateau, high and
//! cold, its rows of round storehouses (qollqas) on the slope, snow coming down; the hot springs by
//! Cajamarca steaming in their pools below the road; the far north, the Tomebamba's river under the road
//! and a great snow mountain standing over the range, llamas grazing below the road that look up as the
//! runner passes, as the road goes on toward Quito. Drawn in the
//! chronicle's manner, each a cutting of its own; the snow and the steam are pieces moved a drawing at a
//! time.

use crate::figure::nudge;
use crate::ink::{At, Cut, Ink, Pen, INK, PAPER};
use crate::road::Rng;
use crate::scenery::Frame;

/// The page x's height on a polyline (between its samples).
fn y_at(line: &[[f32; 2]], x: f32) -> f32 {
    if line.len() < 2 {
        return line.first().map_or(0.0, |p| p[1]);
    }
    let i = line.partition_point(|p| p[0] < x).clamp(1, line.len() - 1);
    let (a, b) = (line[i - 1], line[i]);
    let s = ((x - a[0]) / (b[0] - a[0]).max(1e-3)).clamp(0.0, 1.0);
    a[1] + (b[1] - a[1]) * s
}

/// Rows of round storehouses along a ridge (its top line), a few to a hill, slid with it.
pub fn qollqas(ink: &mut Ink, f: &Frame, ridge: &[[f32; 2]], depth: f32, seed: u64) {
    let k = f.k * depth.max(0.3);
    let gap = k * 0.42;
    let shift = (f.cam[0] * depth * f.k).rem_euclid(gap * 9.0);
    let mut x = f.l - shift;
    let mut i = 0u64;
    while x < f.r + gap {
        let mut g = Rng(seed ^ (i.wrapping_mul(0x9e37) + 11));
        // in rows of five or six, a gap between the rows
        if i % 8 < 6 {
            let top = y_at(ridge, x);
            for row in 0..2 {
                let base = [
                    x + row as f32 * gap * 0.5,
                    top + k * (0.32 + 0.3 * row as f32),
                ];
                qollqa(ink, base, k * g.range(0.36, 0.42), f.pen * 0.8);
            }
        }
        x += gap;
        i += 1;
    }
}

/// A storehouse: a round wall of stone, its door, a cone of thatch.
fn qollqa(ink: &mut Ink, base: [f32; 2], s: f32, w: f32) {
    let pen = Pen::hand(base[0]);
    let (half, wall) = (s * 0.36, s * 0.4);
    let (x0, x1, top) = (base[0] - half, base[0] + half, base[1] - wall);
    ink.fill(&[[x0, base[1]], [x1, base[1]], [x1, top], [x0, top]], PAPER);
    ink.line(
        &[[x0, base[1]], [x0, top], [x1, top], [x1, base[1]]],
        w * 1.2,
        INK,
        pen,
    );
    ink.line(
        &[[x0, top + wall * 0.5], [x1, top + wall * 0.5]],
        w * 0.6,
        INK,
        pen,
    );
    let d = s * 0.08;
    ink.fill(
        &[
            [base[0] - d, base[1]],
            [base[0] + d, base[1]],
            [base[0] + d, base[1] - wall * 0.6],
            [base[0] - d, base[1] - wall * 0.6],
        ],
        INK,
    );
    let apex = [base[0], top - s * 0.45];
    let (el, er) = (
        [x0 - s * 0.08, top + s * 0.03],
        [x1 + s * 0.08, top + s * 0.03],
    );
    ink.fill(&[apex, er, el], PAPER);
    for u in [0.3, 0.5, 0.7] {
        ink.line(
            &[apex, [el[0] + (er[0] - el[0]) * u, el[1]]],
            w * 0.6,
            INK,
            pen,
        );
    }
    ink.line(&[el, apex, er, el], w * 1.1, INK, pen);
}

/// Snow coming down over the plateau: flakes cut small, set a little further down each drawing.
pub fn snow(ink: &mut Ink, f: &Frame, t: f32) {
    let d = (t * 12.0).floor();
    let mut g = Rng(0x5a0);
    let pen = Pen::hand(4.0);
    for i in 0..70 {
        let x0 = g.range(f.l, f.r);
        let speed = g.range(0.05, 0.1) * (f.b - f.t);
        let y = f.t + ((g.f() * (f.b - f.t) + d / 12.0 * speed) % (f.b - f.t));
        let x = x0 + (d * 0.3 + i as f32).sin() * f.k * 0.03 - f.cam[0] * f.k * 0.15;
        let x = f.l + (x - f.l).rem_euclid(f.r - f.l);
        let r = f.pen * g.range(1.2, 2.4);
        ink.dot([x, y], r + f.pen * 0.7, INK);
        ink.dot([x, y], r, PAPER);
        if i % 3 == 0 {
            ink.line(&[[x - r * 1.6, y], [x + r * 1.6, y]], f.pen * 0.5, INK, pen);
        }
    }
}

/// Pools of the hot springs below the road, their water ruled in lines, steam curling up from them.
pub fn springs(ink: &mut Ink, f: &Frame, road: &[[f32; 2]], t: f32, pen: Pen) {
    let k = f.k;
    let cell = 1.6 * k;
    let off = (f.cam[0] * k).rem_euclid(cell);
    let mut x = f.l - off - cell;
    let mut col = ((f.cam[0] * k - off) / cell).round() as i64;
    let d = (t * 12.0).floor();
    while x < f.r + cell {
        let mut g = Rng(0x5b ^ (col as u64).wrapping_mul(0x9e37_79b9));
        let c = [
            x + cell * g.range(0.3, 0.7),
            y_at(road, x + cell * 0.5) + k * g.range(0.5, 0.8),
        ];
        let (rx, ry) = (k * g.range(0.32, 0.5), k * 0.1);
        let rim: Vec<[f32; 2]> = (0..=20)
            .map(|i| {
                let a = i as f32 / 20.0 * std::f32::consts::TAU;
                [c[0] + rx * a.cos(), c[1] + ry * a.sin()]
            })
            .collect();
        // the pool's stone kerb, then its water
        ink.fill(&rim, PAPER);
        ink.line(&rim, f.pen * 1.6, INK, pen);
        for j in 1..3 {
            let yy = c[1] - ry + j as f32 * ry * 0.66;
            let w = rx * (1.0 - ((yy - c[1]) / ry).powi(2)).max(0.0).sqrt() * 0.8;
            ink.line(&[[c[0] - w, yy], [c[0] + w, yy]], f.pen * 0.6, INK, pen);
        }
        // steam: curls rising from the water, a new set of pieces every other drawing
        for s in 0..3 {
            let age = ((d / 12.0) * 0.5 + s as f32 / 3.0 + g.f()).fract();
            let base = [c[0] + (s as f32 - 1.0) * rx * 0.5, c[1] - ry];
            let pts: Vec<[f32; 2]> = (0..10)
                .map(|i| {
                    let u = i as f32 / 9.0;
                    let up = (age * 1.1 + u * 0.7) * k;
                    let sway = ((u * 5.0 + age * 6.0 + s as f32).sin()) * k * 0.06;
                    [base[0] + sway, base[1] - up]
                })
                .collect();
            ink.alpha = 1.0 - age * 0.8;
            ink.line(&pts, f.pen * 1.4, INK, pen);
        }
        ink.alpha = 1.0;
        x += cell;
        col += 1;
    }
}

/// A great snow mountain standing over the far range: a broad cone, its glaciers struck down from the top,
/// a band of cloud across its waist.
pub fn volcano(ink: &mut Ink, f: &Frame, t: f32) {
    let k = f.k;
    let fw = f.r - f.l;
    let cx = f.l + fw * 0.62 - f.cam[0] * k * 0.04;
    let base = f.anchor[1] - k * 0.9;
    let top = f.t + (f.b - f.t) * 0.12;
    let half = fw * 0.55;
    let pen = Pen::hand(9.0);
    let flank = |s: f32| {
        // low slopes at the bottom, steeper toward the top
        let u = s.abs();
        top + (base - top) * u.powf(1.6)
    };
    let mut ridge: Vec<[f32; 2]> = (0..=40)
        .map(|i| {
            let s = i as f32 / 20.0 - 1.0;
            [cx + s * half, flank(s)]
        })
        .collect();
    ridge[20][1] -= k * 0.02;
    ink.cut(Cut::layer(f.pen, 9.0), |ink| {
        let bottom: Vec<[f32; 2]> = ridge.iter().map(|p| [p[0], f.b + 4.0]).collect();
        ink.band(&ridge, &bottom, PAPER);
        ink.line(&ridge, f.pen * 1.4, INK, pen);
    });
    // the glaciers: the snow's edge ragged across the upper slopes, and strokes down from the top
    let snow: Vec<[f32; 2]> = (0..=16)
        .map(|i| {
            let s = i as f32 / 8.0 - 1.0;
            let s = s * 0.42;
            let y = flank(s) + k * (0.08 + 0.06 * (i as f32 * 1.9).sin().abs());
            [cx + s * half, y]
        })
        .collect();
    ink.line(&snow, f.pen * 1.0, INK, pen);
    for i in 0..9 {
        let s = (i as f32 / 8.0 - 0.5) * 0.7;
        let a = [cx + s * half, flank(s) + f.pen * 2.0];
        ink.line(
            &[a, [a[0] + s * k * 0.1, a[1] + k * 0.12]],
            f.pen * 0.7,
            INK,
            pen,
        );
    }
    // a band of cloud across its waist, drifting a little each drawing
    let d = (t * 6.0).floor();
    let cy = top + (base - top) * 0.5;
    for j in 0..3 {
        let x0 = cx - half * 0.7 + j as f32 * half * 0.45 + nudge(d, j as f32) * k * 0.02;
        let pts: Vec<[f32; 2]> = (0..=12)
            .map(|i| {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 12.0);
                [
                    x0 + half * 0.25 * (1.0 + a.cos()),
                    cy + j as f32 * k * 0.05 + a.sin() * k * 0.09,
                ]
            })
            .collect();
        let mut fill = pts.clone();
        fill.push(pts[0]);
        ink.fill(&fill, PAPER);
        ink.line(&pts, f.pen * 0.9, INK, pen);
    }
}

/// Where the far north's llamas graze below the road (stage x), the same on every phone.
const HERD: [f32; 4] = [5.2, 5.75, 6.5, 12.4];

/// A few llamas grazing on the slope below the road in the far north: they lift their heads to watch the
/// runner go by, and put them down again.
pub fn llamas(ink: &mut Ink, f: &Frame, height: impl Fn(f32) -> f32, runner: f32, t: f32) {
    for (i, x0) in HERD.iter().enumerate() {
        let mut g = Rng(0x11a3a ^ (i as u64 * 0x9e37 + 5));
        let x = x0 + g.range(-0.15, 0.15);
        let base = f.at(x, height(x) - g.range(0.32, 0.5), 1.0);
        if base[0] < f.l - f.k || base[0] > f.r + f.k {
            continue;
        }
        let s = f.k * g.range(0.6, 0.68);
        // heads up while he is near, a drawing at a time, each llama at its own moment
        let near = ((2.4 + g.range(-0.4, 0.4) - (runner - x).abs()) / 0.6).clamp(0.0, 1.0);
        let up = (near * 4.0).round() / 4.0;
        let mut at = At::new(base, s);
        at.flip = g.f() < 0.5;
        let seed = 30.0 + i as f32;
        // each a separate cutting, shifted by a hand between drawings
        at.o[0] += nudge((t * 24.0).floor(), seed) * s * 0.004;
        ink.cut(Cut::figure(s, seed), |ink| llama(ink, &at, up, f.pen, seed));
    }
}

/// A llama in profile, standing (`at` its feet, a unit its height at the ears), its head down to the
/// grass (`up` 0) or raised (1): long legs and neck, a deep woolly body, a short raised tail, the ears up.
fn llama(ink: &mut Ink, at: &At, up: f32, w: f32, seed: f32) {
    let pen = Pen::hand(seed);
    let leg = (at.s * 0.03).max(w * 1.5);
    // the legs, a pair at each end, the far one of each a little apart
    for (lx, lean) in [(-0.2, -0.02), (-0.13, 0.02), (0.12, -0.01), (0.19, 0.02)] {
        ink.line(&[at.p([lx, 0.42]), at.p([lx + lean, 0.0])], leg, INK, pen);
    }
    // the woolly body: an oval with a ragged edge of fleece
    let body: Vec<[f32; 2]> = (0..18)
        .map(|i| {
            let a = i as f32 / 18.0 * std::f32::consts::TAU;
            let r = 1.0 + 0.07 * ((i * 7) % 3) as f32;
            [0.01 + a.cos() * 0.27 * r, 0.47 + a.sin() * 0.14 * r]
        })
        .collect();
    ink.piece(at, &body, w * 1.2, PAPER, pen);
    // the tail, short and raised
    ink.line(
        &[at.p([-0.25, 0.53]), at.p([-0.32, 0.56]), at.p([-0.34, 0.5])],
        leg * 1.3,
        INK,
        pen,
    );
    // the fleece: a few curled strokes
    for i in 0..5 {
        let x = -0.17 + i as f32 * 0.075;
        let y = 0.46 + 0.04 * (i % 2) as f32;
        ink.line(
            &[
                at.p([x, y + 0.04]),
                at.p([x + 0.03, y]),
                at.p([x, y - 0.04]),
            ],
            w * 0.7,
            INK,
            pen,
        );
    }
    // the neck, up and watching or down to the grass, and the head with its ears
    let top = [0.3 + 0.12 * (1.0 - up), 0.24 + 0.62 * up];
    let neck = [
        [0.17, 0.5],
        [0.25 + 0.07 * (1.0 - up), 0.45 + 0.22 * up],
        top,
    ];
    let n: Vec<[f32; 2]> = neck.iter().map(|q| at.p(*q)).collect();
    let thick = at.s * 0.11;
    ink.line(&n, thick, INK, pen);
    ink.line(&n, thick - w * 2.4, PAPER, Pen::steady());
    let down = 1.0 - up;
    let snout = [top[0] + 0.13 - 0.04 * down, top[1] - 0.03 - 0.1 * down];
    let head = [
        [top[0] - 0.04, top[1] + 0.03],
        [top[0] + 0.04, top[1] + 0.04],
        snout,
        [snout[0] - 0.02, snout[1] - 0.025],
        [top[0] - 0.03, top[1] - 0.05],
    ];
    ink.piece(at, &head, w * 1.1, PAPER, pen);
    ink.dot(at.p([top[0] + 0.02, top[1] + 0.01]), w * 1.1, INK);
    for e in [-0.035, 0.005] {
        let base = [top[0] + e, top[1] + 0.03];
        let tip = [base[0] - 0.02 - 0.04 * down, base[1] + 0.09 - 0.03 * down];
        ink.line(&[at.p(base), at.p(tip)], w * 1.5, INK, pen);
    }
}
