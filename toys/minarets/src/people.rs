//! The living things on the sheet, and the courtyard: the caretaker in the left lantern, the bell in the
//! right one, the pines, the graves and the visitors looking up.

use crate::pencil::Pencil;
use crate::scene::{bell_tilt, keeper_head, Frame, HALF, HEAD, HOOK, OPEN};

/// The caretaker, head and shoulders in the lantern's arch: dark hair and moustache, a waistcoat over his
/// shirt. Shaking, his hands grip the jambs and his arms straighten and bend with each push; resting, he
/// leans on the sill with his arms folded and watches the courtyard.
pub fn keeper(p: &mut Pencil, f: Frame, lean: f64, effort: f64) {
    let h = keeper_head(lean);
    let at = |q: [f64; 2]| f.at(q);
    p.circle(at(h), HEAD, 1.2, 0.9);
    // hair: a dark cap
    let hair = |q: [f64; 2]| {
        let d = [(q[0] - h[0]) / HEAD, (q[1] - h[1]) / HEAD];
        d[0] * d[0] + d[1] * d[1] < 1.0 && d[1] > 0.25 - 0.2 * d[0]
    };
    hatch_in(
        p,
        f,
        [h[0] - HEAD, h[1]],
        [h[0] + HEAD, h[1] + HEAD],
        1.2,
        &hair,
        0.85,
    );
    // eyes, moustache, the shade of his cheek
    for s in [-1.0, 1.0] {
        p.circle(at([h[0] + s * 0.07, h[1] + 0.02]), 0.018, 1.4, 0.9);
    }
    p.path(
        &[
            at([h[0] - 0.08, h[1] - 0.08]),
            at([h[0], h[1] - 0.06]),
            at([h[0] + 0.08, h[1] - 0.08]),
        ],
        2.0,
        0.9,
    );
    // shoulders and waistcoat
    let neck = [h[0] * 0.8, h[1] - HEAD - 0.03];
    let sl = [neck[0] - 0.32, neck[1] - 0.08];
    let sr = [neck[0] + 0.32, neck[1] - 0.08];
    p.path(&[at(sl), at(neck), at(sr)], 1.2, 0.85);
    p.line(at(sl), at([sl[0] + 0.02, OPEN[0]]), 1.1, 0.8);
    p.line(at(sr), at([sr[0] - 0.02, OPEN[0]]), 1.1, 0.8);
    let vest = |q: [f64; 2]| {
        q[1] < neck[1] - 0.04 && (q[0] - neck[0]).abs() > 0.06 && (q[0] - neck[0]).abs() < 0.3
    };
    hatch_in(p, f, [sl[0], OPEN[0]], [sr[0], neck[1]], 1.5, &vest, 0.5);
    if effort > 0.15 {
        // shaking: hands on the jambs, the elbows working
        let bend = 0.08 * (1.0 - effort.abs()) + 0.06 * lean;
        for (s, sh) in [(-1.0, sl), (1.0, sr)] {
            let hand = [s * 0.47, h[1] + 0.02];
            let elbow = [
                (sh[0] + hand[0]) * 0.5,
                (sh[1] + hand[1]) * 0.5 - bend - 0.05,
            ];
            p.path(&[at(sh), at(elbow), at(hand)], 1.2, 0.85);
            p.circle(at(hand), 0.045, 1.0, 0.85);
        }
    } else {
        // resting: arms folded on the sill
        let y = OPEN[0] + 0.08;
        p.path(
            &[at(sl), at([sl[0] + 0.04, y + 0.06]), at([sr[0] - 0.1, y])],
            1.2,
            0.85,
        );
        p.path(
            &[at(sr), at([sr[0] - 0.04, y + 0.06]), at([sl[0] + 0.1, y])],
            1.2,
            0.85,
        );
    }
}

/// Hatching in a tower's own metres, upright: a figure's shading in a leaning lantern.
fn hatch_in(
    p: &mut Pencil,
    f: Frame,
    lo: [f64; 2],
    hi: [f64; 2],
    gap: f64,
    inside: &dyn Fn([f64; 2]) -> bool,
    dark: f64,
) {
    crate::scene::tower_hatch(p, f, lo, hi, 1.2, gap, inside, &|_| dark);
}

/// The small bell hung in the right lantern's arch, swinging from its hook: dark bronze against the sky that
/// shows through the open lantern, and, for a moment after it strikes, the strokes an animator draws for a
/// ring (`ring`: 1 just struck, fading to 0).
pub fn bell(p: &mut Pencil, f: Frame, angle: f64, ring: f64) {
    let hook = HOOK;
    // drawn on a longer cord than it has, so its swing shows at this size
    let a = bell_tilt(angle);
    let (s, c) = a.sin_cos();
    let along = |d: f64, x: f64| [hook[0] + d * s + x * c, hook[1] - d * c + x * s];
    p.line(f.at(hook), f.at(along(0.1, 0.0)), 0.9, 0.85);
    let rim = 0.46;
    // its profile: half its width at each depth below the hook
    let half = |d: f64| 0.06 + 0.15 * ((d - 0.1) / (rim - 0.1)).clamp(0.0, 1.0).powf(0.8);
    let mut pts: Vec<[f64; 2]> = (0..=6)
        .map(|k| {
            let d = 0.1 + (rim - 0.1) * k as f64 / 6.0;
            f.at(along(d, -half(d)))
        })
        .collect();
    pts.extend((0..=6).rev().map(|k| {
        let d = 0.1 + (rim - 0.1) * k as f64 / 6.0;
        f.at(along(d, half(d)))
    }));
    pts.push(pts[0]);
    p.path(&pts, 1.2, 0.9);
    let inside = |q: [f64; 2]| {
        let r = [q[0] - hook[0], q[1] - hook[1]];
        let d = r[0] * s - r[1] * c;
        let x = r[0] * c + r[1] * s;
        d > 0.1 && d < rim && x.abs() < half(d)
    };
    let (lo, hi) = ([-0.35, hook[1] - 0.55], [0.35, hook[1]]);
    hatch_in(p, f, lo, hi, 1.1, &inside, 0.85);
    crate::scene::tower_hatch(p, f, lo, hi, 2.2, 1.4, &inside, &|_| 0.7);
    p.circle(f.at(along(rim + 0.035, 0.0)), 0.035, 0.9, 0.85);
    // the ring: short strokes either side of the lantern, longer and darker the fresher the stroke
    if ring > 0.05 {
        let y = hook[1] - 0.3;
        for side in [-1.0, 1.0] {
            for (k, dy) in [-0.22, 0.0, 0.22].iter().enumerate() {
                let r0 = 0.95 + 0.06 * k as f64;
                let len = 0.18 + 0.22 * ring;
                p.line(
                    f.at([side * r0, y + dy]),
                    f.at([side * (r0 + len), y + dy * 1.6]),
                    0.9,
                    0.5 + 0.35 * ring,
                );
            }
        }
    }
}

/// An umbrella pine of the courtyard: a leaning trunk forking into limbs, and its crown in flat layers of
/// needles, dark underneath where the light doesn't reach, edged with short scalloped strokes.
pub fn pine(p: &mut Pencil, foot: [f64; 2], height: f64, lean: f64) {
    let top = [foot[0] + lean, foot[1] + height];
    let fork = [foot[0] + lean * 0.55, foot[1] + height * 0.68];
    // the trunk: two edges, shaded between on the left
    for dx in [-0.18, 0.18] {
        p.path(
            &[[foot[0] + dx * 1.3, foot[1]], [fork[0] + dx, fork[1]]],
            1.4,
            0.8,
        );
    }
    p.hatch(
        [foot[0].min(fork[0]) - 0.3, foot[1]],
        [foot[0].max(fork[0]) + 0.3, fork[1]],
        1.3,
        1.6,
        0.9,
        &|q| {
            let u = ((q[1] - foot[1]) / (fork[1] - foot[1])).clamp(0.0, 1.0);
            let cx = foot[0] + (fork[0] - foot[0]) * u;
            q[0] > cx - 0.22 && q[0] < cx + 0.05
        },
        &|_| 0.6,
    );
    // limbs up into the crown
    for (dx, dy) in [(-1.1, -0.2), (0.1, 0.6), (1.0, -0.1)] {
        let end = [top[0] + dx, top[1] + dy];
        let mid = [
            (fork[0] + end[0]) * 0.5 + dx * 0.3,
            (fork[1] + end[1]) * 0.5,
        ];
        p.path(&[fork, mid, end], 1.2, 0.75);
    }
    // the crown: flat clouds of needles, the lower ones wider
    let layers = [
        (0.0, 0.0, 1.9, 0.7),
        (-1.0, 0.9, 1.6, 0.55),
        (0.9, 0.8, 1.4, 0.5),
        (0.0, 1.5, 1.2, 0.45),
    ];
    for (dx, dy, rx, ry) in layers {
        let c = [top[0] + dx, top[1] + dy];
        let blob = |q: [f64; 2]| {
            let x = (q[0] - c[0]) / rx;
            let y = (q[1] - c[1]) / ry;
            let edge = 1.0 + 0.12 * (x * 9.0).sin();
            x * x + y * y < edge
        };
        p.hatch(
            [c[0] - rx * 1.2, c[1] - ry * 1.2],
            [c[0] + rx * 1.2, c[1] + ry * 1.2],
            1.25,
            1.3,
            1.0,
            &blob,
            &|q| 0.35 + 0.5 * ((c[1] + ry * 0.4 - q[1]) / ry).clamp(0.0, 1.0),
        );
        p.hatch(
            [c[0] - rx * 1.2, c[1] - ry * 1.2],
            [c[0] + rx * 1.2, c[1] + ry * 0.2],
            2.5,
            1.6,
            0.9,
            &blob,
            &|q| 0.55 * ((c[1] - q[1]) / ry).clamp(0.0, 1.0),
        );
        // the needles' edge: little loops along the top
        let n = (rx * 5.0) as usize;
        for k in 0..n {
            let a = std::f64::consts::PI * (0.05 + 0.9 * k as f64 / n as f64);
            let q = [c[0] - rx * a.cos(), c[1] + ry * a.sin()];
            let r = 0.16 + 0.1 * p.rng.unit();
            let pts: Vec<[f64; 2]> = (0..=7)
                .map(|j| {
                    let b = std::f64::consts::PI * j as f64 / 7.0;
                    [q[0] - r * b.cos(), q[1] + 0.7 * r * b.sin()]
                })
                .collect();
            p.path(&pts, 0.8, 0.55);
        }
    }
}

/// The courtyard: the ground's line, a path to the iwan, a few gravestones, and the low wall.
pub fn courtyard(p: &mut Pencil, bottom: f64) {
    // the path to the door, its edges converging on the iwan
    for s in [-1.0, 1.0] {
        p.line([s * 1.6, -0.3], [s * 4.5, bottom], 0.9, 0.5);
    }
    // the ground's tone: light, level strokes, closer together toward us
    let mut y = -0.6;
    while y > bottom {
        let x0 = -9.0 + 3.0 * p.rng.unit();
        let mut x = x0;
        while x < 9.0 {
            let len = 0.3 + 1.0 * p.rng.unit();
            let near = ((y - 0.0) / bottom).clamp(0.0, 1.0);
            if p.rng.unit() < 0.3 + 0.45 * near {
                let tilt = 0.04 * p.rng.signed();
                p.line([x, y], [x + len, y + tilt], 0.6, 0.18 + 0.12 * near);
            }
            x += len + 0.3 + 0.6 * p.rng.unit();
        }
        y -= 0.3 + 0.25 * p.rng.unit();
    }
    // the pines' shade pooled on the ground
    for (cx, cy, rx, ry) in [(-6.6, -2.2, 2.6, 0.8), (6.8, -3.0, 2.3, 0.7)] {
        let pool = |q: [f64; 2]| ((q[0] - cx) / rx).powi(2) + ((q[1] - cy) / ry).powi(2) < 1.0;
        p.hatch(
            [cx - rx, cy - ry],
            [cx + rx, cy + ry],
            0.1,
            1.5,
            0.8,
            &pool,
            &|q| 0.45 * (1.0 - ((q[0] - cx) / rx).powi(2)).max(0.0),
        );
    }
    // gravestones, low and leaning, to the sides
    for (x, y, w) in [
        (-5.5, -1.6, 0.5),
        (-4.3, -2.6, 0.45),
        (5.0, -1.9, 0.55),
        (6.2, -3.0, 0.5),
    ] {
        let h = 0.35;
        p.path(
            &[
                [x - w, y],
                [x - w, y + h],
                [x + w, y + h + 0.05],
                [x + w, y],
            ],
            1.0,
            0.7,
        );
        p.hatch(
            [x - w, y],
            [x + w, y + h],
            1.2,
            2.4,
            0.8,
            &|q| q[0] < x - w * 0.2,
            &|_| 0.4,
        );
    }
    // the low wall across the foot of the picture
    let wy = bottom + 0.9;
    p.line([-9.0, wy], [9.0, wy], 1.3, 0.75);
    p.line([-9.0, wy - 0.45], [9.0, wy - 0.45], 0.9, 0.55);
    let mut x = -8.8;
    while x < 9.0 {
        p.line([x, wy - 0.45], [x, wy], 0.6, 0.45);
        x += 0.9 + 0.3 * p.rng.unit();
    }
    let _ = HALF;
}

/// One visitor standing in the courtyard, looking up (`kind`: 0 a man in a hat, 1 a woman in a chador,
/// 2 a child pointing up at the towers).
pub fn visitor(p: &mut Pencil, foot: [f64; 2], kind: u8, tall: f64) {
    let [x, y] = foot;
    let head = [x, y + tall - 0.12];
    match kind {
        1 => {
            // the chador: one drape from the crown to the ground, shaded on its left
            let pts = [
                [x - 0.32, y],
                [x - 0.22, y + tall * 0.6],
                [x - 0.12, y + tall - 0.05],
                [x, y + tall + 0.02],
                [x + 0.12, y + tall - 0.05],
                [x + 0.2, y + tall * 0.6],
                [x + 0.3, y],
            ];
            p.path(&pts, 1.1, 0.8);
            let inside = |q: [f64; 2]| {
                let u = ((q[1] - y) / tall).clamp(0.0, 1.0);
                (q[0] - x).abs() < 0.3 - 0.2 * u && q[1] > y && q[1] < y + tall
            };
            p.hatch(
                [x - 0.32, y],
                [x + 0.3, y + tall],
                1.25,
                2.0,
                0.9,
                &inside,
                &|_| 0.55,
            );
        }
        _ => {
            p.circle(head, 0.11, 1.0, 0.8);
            if kind == 0 {
                p.line(
                    [x - 0.17, head[1] + 0.06],
                    [x + 0.17, head[1] + 0.06],
                    1.3,
                    0.85,
                );
                p.path(
                    &[
                        [x - 0.09, head[1] + 0.06],
                        [x - 0.08, head[1] + 0.17],
                        [x + 0.08, head[1] + 0.17],
                        [x + 0.09, head[1] + 0.06],
                    ],
                    1.0,
                    0.8,
                );
            }
            let neck = [x, head[1] - 0.12];
            let hip = [x, y + tall * 0.47];
            // the coat or shirt, and legs
            p.path(
                &[
                    [x - 0.2, neck[1] - 0.05],
                    [x - 0.22, hip[1]],
                    [x + 0.22, hip[1]],
                    [x + 0.2, neck[1] - 0.05],
                    [x - 0.2, neck[1] - 0.05],
                ],
                1.0,
                0.75,
            );
            p.hatch(
                [x - 0.22, hip[1]],
                [x + 0.22, neck[1]],
                1.2,
                2.2,
                0.8,
                &|q| q[0] < x,
                &|_| 0.4,
            );
            p.line([x - 0.08, hip[1]], [x - 0.1, y], 1.2, 0.8);
            p.line([x + 0.08, hip[1]], [x + 0.11, y], 1.2, 0.8);
            if kind == 2 {
                // an arm up, pointing at the towers
                p.path(
                    &[
                        [x + 0.18, neck[1] - 0.08],
                        [x + 0.35, neck[1] + 0.15],
                        [x + 0.45, neck[1] + 0.42],
                    ],
                    1.0,
                    0.8,
                );
            } else {
                p.line(
                    [x - 0.2, neck[1] - 0.05],
                    [x - 0.24, hip[1] - 0.05],
                    0.9,
                    0.7,
                );
            }
        }
    }
    // the shadow at their feet
    p.line([x - 0.1, y - 0.02], [x + 0.55, y - 0.06], 1.6, 0.35);
}
