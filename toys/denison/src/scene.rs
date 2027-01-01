//! Cape Denison drawn on the board, as a cartoonist would set it for a topical: the ice sheet's edge across
//! the top against the sky, the slope falling toward you and down to the right, the cape's rock ridges with
//! the expedition's hut in its valley, its anemometer mast, Boat Harbour and Commonwealth Bay at the bottom.
//! The wind runs down the fall line, from the top left to the bottom right (`FALL`).

use crate::chalk::Chalk;

/// The fall line on the board (unit vector, y up): the way the wind runs.
pub const FALL: [f64; 2] = [0.850_0, -0.526_8];

/// Where a point lies along the fall line, and across it.
pub fn along(p: [f64; 2]) -> f64 {
    p[0] * FALL[0] + p[1] * FALL[1]
}
pub fn across(p: [f64; 2]) -> f64 {
    -p[0] * FALL[1] + p[1] * FALL[0]
}

/// The ice sheet's edge against the sky (its height at `x`).
pub fn skyline(x: f64) -> f64 {
    6.9 - 0.17 * x + 0.22 * (0.8 * x + 0.3).sin() + 0.08 * (2.1 * x).sin()
}

/// The shore: land above, the bay below; Boat Harbour cuts in by the hut.
pub fn shore(x: f64) -> f64 {
    let harbour = (x - 1.9) / 0.75;
    -4.7 - 0.14 * x + 0.75 * (-harbour * harbour).exp() + 0.1 * (1.7 * x).sin()
}

/// What lies at a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Sky,
    Ice,
    Sea,
}

pub fn ground(p: [f64; 2]) -> Ground {
    if p[1] > skyline(p[0]) {
        Ground::Sky
    } else if p[1] < shore(p[0]) {
        Ground::Sea
    } else {
        Ground::Ice
    }
}

/// The hut: its front's bottom left corner, front width, wall height, the side's depth (a vector) and the
/// roof's rise.
pub const HUT: [f64; 2] = [-0.6, -3.05];
pub const HUT_W: f64 = 2.3;
pub const HUT_H: f64 = 0.8;
pub const HUT_D: [f64; 2] = [0.95, 0.5];
pub const HUT_ROOF: f64 = 1.35;
/// The anemometer mast: its foot and its top.
pub const MAST: [f64; 2] = [2.75, -2.75];
pub const MAST_TOP: [f64; 2] = [2.75, -0.95];
/// The sun, low in the north-west of a winter's noon, veiled by drift.
pub const SUN: [f64; 2] = [3.0, 9.3];

/// The hut's corners: front bottom left, front bottom right, back bottom right, and the tops, and the
/// roof's peak.
pub fn hut_corners() -> ([[f64; 2]; 3], [[f64; 2]; 4], [f64; 2]) {
    let [x, y] = HUT;
    let f0 = [x, y];
    let f1 = [x + HUT_W, y];
    let b1 = [f1[0] + HUT_D[0], f1[1] + HUT_D[1]];
    let t = |p: [f64; 2]| [p[0], p[1] + HUT_H];
    let b0 = [x + HUT_D[0], y + HUT_D[1]];
    let tops = [t(f0), t(f1), t(b1), t(b0)];
    let mid = [
        (tops[0][0] + tops[2][0]) * 0.5,
        (tops[0][1] + tops[2][1]) * 0.5 + HUT_ROOF,
    ];
    ([f0, f1, b1], tops, mid)
}

/// The cape's two rock ridges either side of the hut's valley (they run with the wind, as the real
/// four run south-south-east to north-north-west).
fn ridges() -> [Vec<[f64; 2]>; 3] {
    [
        vec![
            [-5.6, -2.3],
            [-4.4, -1.5],
            [-3.2, -1.9],
            [-2.1, -2.9],
            [-1.6, -3.8],
            [-2.6, -4.2],
            [-4.4, -4.1],
            [-5.6, -3.7],
        ],
        vec![
            [3.4, -1.6],
            [4.3, -1.2],
            [5.6, -1.6],
            [5.8, -4.9],
            [4.6, -5.2],
            [3.6, -4.4],
            [3.2, -3.1],
        ],
        vec![
            [-9.5, -1.0],
            [-7.6, -0.4],
            [-6.4, -1.2],
            [-6.0, -3.4],
            [-7.5, -4.0],
            [-9.5, -3.6],
        ],
    ]
}

/// Draws the whole setting on the board, once.
pub fn draw_board(c: &mut Chalk) {
    let half = c.board.half();
    let (x0, x1) = (-half[0] - 1.0, half[0] + 1.0);
    sky(c, x0, x1);
    ice(c, x0, x1);
    footing(c);
    rocks(c);
    hut(c);
    sea(c, x0, x1, -half[1] - 0.5);
}

fn sky(c: &mut Chalk, x0: f64, x1: f64) {
    c.press = 0.55;
    c.circle(SUN, 0.62, 2.6);
    // a few short rays, as a cartoonist marks a sun
    c.press = 0.45;
    for k in 0..9 {
        let a = 0.35 + k as f64 * std::f64::consts::TAU / 9.0;
        let (ca, sa) = (a.cos(), a.sin());
        c.line(
            [SUN[0] + 0.82 * ca, SUN[1] + 0.82 * sa],
            [SUN[0] + 1.1 * ca, SUN[1] + 1.1 * sa],
            1.8,
        );
    }
    // the ice sheet's edge, the strongest line on the board
    c.press = 1.0;
    let pts: Vec<[f64; 2]> = (0..=80)
        .map(|i| {
            let x = x0 + (x1 - x0) * i as f64 / 80.0;
            [x, skyline(x)]
        })
        .collect();
    c.stroke(&pts, 4.2);
}

fn ice(c: &mut Chalk, x0: f64, x1: f64) {
    // the slope's long rolls, closer together toward the skyline (it falls away from you)
    c.press = 0.38;
    for k in 1..9 {
        let d = 0.35 * (k as f64).powf(1.45);
        let pts: Vec<[f64; 2]> = (0..=40)
            .map(|i| {
                let x = x0 + (x1 - x0) * i as f64 / 40.0;
                let y = skyline(x) - d + 0.15 * (0.5 * x + k as f64).sin() - 0.12 * d * x / 5.0;
                [x, y]
            })
            .filter(|p| p[1] > shore(p[0]) + 0.6)
            .collect();
        c.stroke(&pts, 1.5);
    }
    // sastrugi: the ridges the wind carves in the snow, all lying along it
    c.press = 0.5;
    let n = ((x1 - x0) * 22.0) as usize;
    for _ in 0..n {
        let p = [x0 + (x1 - x0) * c.rng.unit(), -3.0 + 10.5 * c.rng.unit()];
        if p[1] > skyline(p[0]) - 0.15 || p[1] < shore(p[0]) + 0.3 {
            continue;
        }
        let near = ((skyline(p[0]) - p[1]) / 9.0).clamp(0.2, 1.0);
        let len = (0.25 + 0.5 * c.rng.unit()) * near;
        let q = [p[0] + FALL[0] * len, p[1] + FALL[1] * len];
        c.line(p, q, 1.3 + 0.6 * near);
    }
}

/// The drift crest the men haul along: a firm chalk line of packed snow under their boots, running up into
/// the wind along their whole way, its face shaded below.
fn footing(c: &mut Chalk) {
    let [a, b] = crate::men::PATH;
    let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let up = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
    let down = [up[1], -up[0]];
    let at = |k: f64, drop: f64| {
        [
            a[0] + up[0] * k + down[0] * drop,
            a[1] + up[1] * k + down[1] * drop,
        ]
    };
    // from below the sledge's last place to past the leader's first
    let (k0, k1) = (-4.1, len + 2.0);
    let n = 40;
    let crest: Vec<[f64; 2]> = (0..=n)
        .map(|i| {
            let k = k0 + (k1 - k0) * i as f64 / n as f64;
            // a firm line under the boots, a little lumpy, dropping away at both ends
            let ends = ((k - k0) / 0.9).min((k1 - k) / 0.9).min(1.0);
            at(k, 0.03 * (3.1 * k).sin() + 0.12 * (1.0 - ends))
        })
        .collect();
    c.press = 1.0;
    c.stroke(&crest, 3.0);
    let face: Vec<[f64; 2]> = (0..=n)
        .rev()
        .map(|i| {
            let k = k0 + (k1 - k0) * i as f64 / n as f64;
            let ends = ((k - k0) / 1.4).min((k1 - k) / 1.4).min(1.0);
            at(k, 0.08 + 0.5 * ends + 0.08 * (1.7 * k + 1.0).sin())
        })
        .collect();
    let mut shade = crest.clone();
    shade.extend(face);
    c.press = 0.7;
    c.hatch(&shade, 1.15, 0.08, 1.3);
}

fn rocks(c: &mut Chalk) {
    for (k, r) in ridges().iter().enumerate() {
        c.press = 0.95;
        c.outline(r, 2.4);
        // the rock's face shaded in one direction, as a quick hand does, a little denser to the lee
        c.press = 0.5;
        c.hatch(r, 1.25 + 0.08 * k as f64, 0.15, 1.2);
    }
    // boulders and moraine strewn in the valley: a lumpy outline each, its lee side shaded
    c.press = 0.75;
    for _ in 0..14 {
        let p = [-1.8 + 5.2 * c.rng.unit(), -4.6 + 2.6 * c.rng.unit()];
        if p[1] < shore(p[0]) + 0.15 || in_hut(p) {
            continue;
        }
        let r = 0.1 + 0.16 * c.rng.unit();
        let lumps: Vec<f64> = (0..9).map(|_| 0.75 + 0.4 * c.rng.unit()).collect();
        let pts: Vec<[f64; 2]> = (0..9)
            .map(|i| {
                let a = std::f64::consts::PI * i as f64 / 8.0;
                let rr = r * lumps[i];
                [p[0] - rr * a.cos(), p[1] + rr * 0.7 * a.sin()]
            })
            .collect();
        c.stroke(&pts, 1.6);
        c.line([p[0] - r, p[1]], [p[0] + r, p[1]], 1.3);
        c.press = 0.45;
        c.hatch(&pts, 1.2, 0.07, 1.0);
        c.press = 0.75;
    }
}

fn in_hut(p: [f64; 2]) -> bool {
    p[0] > HUT[0] - 0.3
        && p[0] < HUT[0] + HUT_W + HUT_D[0] + 0.2
        && p[1] > HUT[1] - 0.3
        && p[1] < HUT[1] + HUT_H + HUT_ROOF + 0.6
}

fn hut(c: &mut Chalk) {
    let (base, tops, peak) = hut_corners();
    // the drift banked against the windward wall, and the snow on the lee
    c.press = 0.8;
    let bank: Vec<[f64; 2]> = (0..=14)
        .map(|i| {
            let t = i as f64 / 14.0;
            [
                HUT[0] - 1.6 + 2.0 * t,
                HUT[1] - 0.15 + 0.75 * (t * 2.6).sin().max(0.0) * t,
            ]
        })
        .collect();
    c.stroke(&bank, 2.0);
    c.press = 1.0;
    // the walls
    c.line(base[0], base[1], 2.6);
    c.line(base[1], base[2], 2.4);
    c.line(base[0], tops[0], 2.4);
    c.line(base[1], tops[1], 2.4);
    c.line(base[2], tops[2], 2.2);
    c.line(tops[0], tops[1], 2.2);
    c.line(tops[1], tops[2], 2.0);
    // the roof, low and pyramidal, its eaves out past the walls (the verandahs)
    let eave = |p: [f64; 2], out: [f64; 2]| [p[0] + out[0], p[1] + out[1]];
    let e0 = eave(tops[0], [-0.3, -0.12]);
    let e1 = eave(tops[1], [0.3, -0.12]);
    let e2 = eave(tops[2], [0.3, 0.05]);
    c.stroke(&[e0, e1, e2], 2.4);
    c.line(e0, peak, 2.6);
    c.line(e1, peak, 2.6);
    c.line(e2, peak, 2.2);
    // the roof's shingles on its front face, and the side in shadow
    c.press = 0.45;
    c.hatch(&[e0, e1, peak], 0.05, 0.16, 1.2);
    c.press = 0.6;
    c.hatch(&[base[1], base[2], tops[2], tops[1]], 1.4, 0.13, 1.3);
    // the door and a window
    c.press = 0.9;
    let d0 = [HUT[0] + 0.5, HUT[1]];
    c.stroke(
        &[
            d0,
            [d0[0], d0[1] + 0.6],
            [d0[0] + 0.36, d0[1] + 0.6],
            [d0[0] + 0.36, d0[1]],
        ],
        2.0,
    );
    let w0 = [HUT[0] + 1.35, HUT[1] + 0.32];
    c.outline(
        &[
            w0,
            [w0[0] + 0.45, w0[1]],
            [w0[0] + 0.45, w0[1] + 0.3],
            [w0[0], w0[1] + 0.3],
        ],
        1.6,
    );
    // a stovepipe, and the ropes that hold the roof down
    c.line(
        [peak[0] + 0.25, peak[1] - 0.25],
        [peak[0] + 0.25, peak[1] + 0.2],
        2.2,
    );
    c.press = 0.5;
    c.line(peak, [HUT[0] - 1.1, HUT[1] + 0.05], 1.1);
    c.line(peak, [HUT[0] + HUT_W + 1.3, HUT[1] + 0.2], 1.1);
    // the anemometer mast and its stays
    c.press = 0.9;
    c.line(MAST, MAST_TOP, 2.2);
    c.press = 0.45;
    c.line(MAST_TOP, [MAST[0] - 0.7, MAST[1] - 0.05], 1.0);
    c.line(MAST_TOP, [MAST[0] + 0.6, MAST[1] + 0.1], 1.0);
}

fn sea(c: &mut Chalk, x0: f64, x1: f64, bottom: f64) {
    // the shore, with the ice foot along it
    c.press = 0.95;
    let pts: Vec<[f64; 2]> = (0..=90)
        .map(|i| {
            let x = x0 + (x1 - x0) * i as f64 / 90.0;
            [x, shore(x)]
        })
        .collect();
    c.stroke(&pts, 2.6);
    c.press = 0.5;
    let foot: Vec<[f64; 2]> = pts.iter().map(|p| [p[0], p[1] - 0.18]).collect();
    c.stroke(&foot, 1.3);
    for &(b, w, h) in crate::sea::BERGS.iter() {
        berg(c, b, w, h);
    }
    // the water: short level strokes, longer and further apart nearer you
    c.press = 0.32;
    let n = ((x1 - x0) * 14.0) as usize;
    for _ in 0..n {
        let x = x0 + (x1 - x0) * c.rng.unit();
        let top = shore(x) - 0.4;
        let y = bottom + (top - bottom) * c.rng.unit().sqrt();
        if y > top {
            continue;
        }
        let near = ((top - y) / (top - bottom).max(1.0)).clamp(0.0, 1.0);
        let len = 0.15 + 0.55 * near * c.rng.unit() + 0.1;
        c.line([x, y], [x + len, y - 0.02], 1.0 + 0.7 * near);
    }
}

/// A tabular berg aground in the bay: a long flat table of ice, its cliff fluted where it calved and notched
/// at one end, the waterline chalked hard along its foot, and its reflection broken up by the chop below.
fn berg(c: &mut Chalk, b: [f64; 2], w: f64, h: f64) {
    let (x0, x1) = (b[0] - w * 0.5, b[0] + w * 0.5);
    let (yw, yt) = (b[1] - h * 0.5, b[1] + h * 0.5);
    let top: Vec<[f64; 2]> = (0..=12)
        .map(|i| {
            let x = x0 + 0.03 + (x1 - x0 - 0.03) * i as f64 / 12.0;
            [x, yt + 0.025 * (i as f64 * 2.3).sin()]
        })
        .collect();
    let mut cliff = vec![[x0, yw]];
    cliff.extend(top.iter().copied());
    cliff.extend([
        [x1, yt - 0.3 * h],
        [x1 + 0.1, yt - 0.38 * h],
        [x1 + 0.07, yw],
    ]);
    c.press = 0.95;
    c.stroke(&cliff, 2.4);
    // the table's top, seen a little from above: a sliver behind the front edge
    c.press = 0.55;
    let back: Vec<[f64; 2]> = top.iter().map(|p| [p[0] + 0.06, p[1] + 0.13]).collect();
    c.stroke(&back, 1.3);
    c.line([x0 + 0.03, yt], back[0], 1.2);
    // the fluting: upright strokes down the cliff, uneven in spacing and length
    let mut x = x0 + 0.08;
    let mut flutes = Vec::new();
    while x < x1 - 0.02 {
        let len = h * (0.35 + 0.6 * c.rng.unit());
        c.press = 0.35 + 0.25 * c.rng.unit();
        c.line([x, yt - 0.04], [x + 0.01, yt - 0.04 - len], 1.0);
        flutes.push((x, len));
        x += 0.07 + 0.12 * c.rng.unit();
    }
    // the waterline, hard, and a ripple of foam along it
    c.press = 0.9;
    let water: Vec<[f64; 2]> = (0..=16)
        .map(|i| {
            let x = x0 - 0.3 + (w + 0.7) * i as f64 / 16.0;
            [x, yw + 0.03 * (i as f64 * 1.9).sin()]
        })
        .collect();
    c.stroke(&water, 2.0);
    // the reflection: the flutes again, upside down, broken into dashes by the chop and fading away
    for &(fx, len) in &flutes {
        let mut d = 0.08;
        while d < len * 0.9 {
            let l = 0.05 + 0.1 * c.rng.unit();
            c.press = 0.32 * (1.0 - d / len).max(0.2);
            let jog = 0.03 * c.rng.signed();
            c.line([fx + jog, yw - d], [fx, yw - d - l], 0.9);
            d += l + 0.04 + 0.08 * c.rng.unit();
        }
    }
    // and the table's edge, mirrored and broken
    c.press = 0.3;
    let mut x = x0;
    while x < x1 {
        let l = 0.1 + 0.25 * c.rng.unit();
        let y = yw - (yt - yw) - 0.04 * c.rng.signed();
        c.line([x, y], [(x + l).min(x1), y], 1.1);
        x += l + 0.06 + 0.1 * c.rng.unit();
    }
}
