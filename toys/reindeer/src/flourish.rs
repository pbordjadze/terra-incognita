//! How a go ends, as a lightning sketch ends: the hand wipes a space clear on the board above the
//! landing with the cloth and chalks one large drawing there, stroke by stroke, so the ending reads at a
//! glance. The herd over: a doe standing on Kvaløya, drawn with care (her contour, the white of her
//! neck's mane and rump, her joints and hooves, her spring antlers). Lost to the tide: the tide itself,
//! a great curl of running water carrying three heads down the sound. Turned back: the mill, the herd
//! running round and round on the shore.

use crate::chalk::{Hand, Mark};
use crate::sim::End;
use crate::view::View;
use crate::water::Water;

/// The space the cloth clears for the ending: its middle and half its size (px).
pub fn patch(v: &View, w: &Water) -> ([f64; 2], [f64; 2]) {
    let (wd, ht) = (v.size[0], v.size[1]);
    let beach = v.px([w.beach, w.far(w.beach)])[0];
    let half = [0.3 * wd.min(ht * 0.6), 0.1 * ht];
    let x = beach.clamp(half[0] + 0.03 * wd, wd - half[0] - 0.03 * wd);
    ([x, 0.14 * ht], half)
}

/// The cloth's strokes clearing the patch, from `a` to `b` of the way (0..1): rows back and forth.
pub fn clearing(v: &View, w: &Water, a: f64, b: f64) -> Vec<Mark> {
    let (c, half) = patch(v, w);
    let rows = 5.0;
    let band = 2.0 * half[1] / rows;
    let steps = 20;
    let mut out = Vec::with_capacity(steps);
    for i in 0..steps {
        let u0 = a + (b - a) * i as f64 / steps as f64;
        let u1 = a + (b - a) * (i + 1) as f64 / steps as f64;
        let pt = |u: f64| {
            let r = (u * rows).floor().min(rows - 1.0);
            let f = u * rows - r;
            let f = if r as i64 % 2 == 0 { f } else { 1.0 - f };
            [
                c[0] - half[0] + 2.0 * half[0] * f,
                c[1] - half[1] + (r + 0.5) * band,
            ]
        };
        let (p, q) = (pt(u0), pt(u1));
        if (p[1] - q[1]).abs() > band * 0.5 {
            continue;
        }
        out.push(Mark {
            a: [p[0] as f32, p[1] as f32],
            b: [q[0] as f32, q[1] as f32],
            r: (band * 0.68) as f32,
            k: 0.0,
        });
    }
    out
}

/// The ending's drawing in the cleared patch; `dir` is the way the tide ran (+1 or -1).
pub fn ending(h: &mut Hand, v: &View, w: &Water, end: End) {
    let (c, half) = patch(v, w);
    let dir = if w.tide < 0.0 { -1.0 } else { 1.0 };
    let u = (2.0 * half[0] / 15.0).min(2.0 * half[1] / 14.0);
    match end {
        End::Across => {
            // she faces up the sound, the way she was led
            let feet = [c[0] + 0.5 * u * dir, c[1] + half[1] - 0.8 * u];
            ground(h, feet, u);
            doe(h, feet, u, -dir);
        }
        End::Swept => curl(h, c, u, dir),
        End::Milled => mill(h, c, u),
    }
}

/// The fell under her: a line of ground and a few tussocks.
fn ground(h: &mut Hand, feet: [f64; 2], u: f64) {
    h.poly(
        &[
            [feet[0] - 7.0 * u, feet[1] + 0.3 * u],
            [feet[0] - 2.0 * u, feet[1] - 0.1 * u],
            [feet[0] + 3.0 * u, feet[1] + 0.1 * u],
            [feet[0] + 7.0 * u, feet[1] + 0.5 * u],
        ],
        1.1,
        0.7,
    );
    for x in [-6.0, -3.2, 4.1, 6.0] {
        let b = [feet[0] + x * u, feet[1] + 0.2 * u];
        for s in [-1.0, 0.0, 1.0] {
            h.line(b, [b[0] + s * 0.35 * u, b[1] - 0.8 * u], 0.6, 0.55);
        }
    }
}

/// A doe standing side on, drawn as carefully as a sketch artist's set piece: `feet` is the ground
/// under her middle, `u` the size of one unit (px; she is about 13 long and 13 high to her antlers'
/// tips), `dir` the way her head is (+1 right, -1 left).
pub fn doe(h: &mut Hand, feet: [f64; 2], u: f64, dir: f64) {
    doe_body(h, feet, u, dir);
    doe_head(h, feet, u, dir);
    doe_near_legs(h, feet, u, dir);
}

/// The far legs, her back, rump, belly, chest, neck and mane.
fn doe_body(h: &mut Hand, feet: [f64; 2], u: f64, dir: f64) {
    let q = |x: f64, y: f64| [feet[0] + dir * x * u, feet[1] - y * u];
    let line = |h: &mut Hand, pts: &[(f64, f64)], w: f64, k: f64| {
        let p: Vec<[f64; 2]> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        h.poly(&p, w, k);
    };
    // the far legs first, lighter, behind her
    line(
        h,
        &[(2.2, 3.7), (1.9, 2.1), (2.1, 0.7), (2.4, 0.05)],
        0.9,
        0.55,
    );
    line(
        h,
        &[
            (-3.4, 4.0),
            (-2.9, 2.9),
            (-3.8, 1.9),
            (-3.6, 0.6),
            (-3.2, 0.05),
        ],
        0.9,
        0.55,
    );
    // her back, from the rump over the loins to the withers, and her rump falling to the thigh
    line(
        h,
        &[
            (-5.0, 6.1),
            (-3.2, 6.6),
            (-0.5, 6.4),
            (1.6, 6.7),
            (2.7, 7.1),
        ],
        1.3,
        0.97,
    );
    line(
        h,
        &[
            (-5.0, 6.1),
            (-5.6, 5.5),
            (-5.7, 4.6),
            (-5.2, 3.7),
            (-4.4, 3.3),
        ],
        1.2,
        0.95,
    );
    // the belly, deep in a winter coat, up to the chest
    line(
        h,
        &[(-3.9, 3.5), (-1.6, 3.0), (0.8, 3.1), (2.6, 3.5), (3.5, 4.1)],
        1.2,
        0.92,
    );
    // the chest's front rising to the throat
    line(h, &[(3.5, 4.1), (4.0, 5.0), (4.3, 6.0)], 1.2, 0.92);
    // the neck: its crest to the poll, the throat to the jaw
    line(h, &[(2.7, 7.1), (3.7, 8.0), (4.6, 8.7)], 1.2, 0.95);
    line(h, &[(4.3, 6.0), (4.9, 6.9), (5.5, 7.5)], 1.1, 0.9);
    // the white mane under her neck: the chalk's side in short falling strokes
    for i in 0..6 {
        let f = f64::from(i) / 5.0;
        let a = q(3.9 + 1.3 * f, 5.3 + 1.9 * f);
        h.line(a, [a[0] - dir * 0.25 * u, a[1] + 0.9 * u], 0.8, 0.8);
    }
}

/// Her head, ear and antlers.
fn doe_head(h: &mut Hand, feet: [f64; 2], u: f64, dir: f64) {
    let q = |x: f64, y: f64| [feet[0] + dir * x * u, feet[1] - y * u];
    let line = |h: &mut Hand, pts: &[(f64, f64)], w: f64, k: f64| {
        let p: Vec<[f64; 2]> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        h.poly(&p, w, k);
    };
    // the head: forehead, the long face, the broad hairy muzzle, the chin and jaw
    line(
        h,
        &[
            (4.6, 8.7),
            (5.4, 8.9),
            (6.3, 8.4),
            (7.1, 7.8),
            (7.3, 7.3),
            (6.8, 7.1),
            (6.1, 7.2),
            (5.5, 7.5),
        ],
        1.1,
        0.95,
    );
    h.dot(q(7.0, 7.5), 0.8, 0.9);
    h.dot(q(5.7, 8.4), 0.9, 0.97);
    // the ear, laid back
    line(h, &[(4.9, 8.9), (4.1, 9.5), (4.4, 9.0)], 0.9, 0.85);
    // her antlers: a doe keeps hers through the spring; two beams back and up, a brow tine forward,
    // a tine at the bend and the top's little palm
    for (off, k) in [((0.5, -0.2), 0.55), ((0.0, 0.0), 0.95)] {
        let o = |x: f64, y: f64| (x + off.0, y + off.1);
        line(
            h,
            &[
                o(4.9, 9.0),
                o(4.6, 10.1),
                o(4.0, 11.3),
                o(4.1, 12.3),
                o(4.8, 13.0),
            ],
            0.95,
            k,
        );
        line(h, &[o(4.75, 9.7), o(5.6, 10.1), o(6.0, 10.7)], 0.8, k);
        line(h, &[o(4.2, 11.0), o(5.0, 11.5)], 0.75, k * 0.95);
        line(h, &[o(4.25, 12.5), o(3.6, 13.1)], 0.7, k * 0.9);
        line(h, &[o(4.6, 12.8), o(5.4, 12.6)], 0.7, k * 0.9);
    }
}

/// The near legs, joints, tail and rump.
fn doe_near_legs(h: &mut Hand, feet: [f64; 2], u: f64, dir: f64) {
    let q = |x: f64, y: f64| [feet[0] + dir * x * u, feet[1] - y * u];
    let line = |h: &mut Hand, pts: &[(f64, f64)], w: f64, k: f64| {
        let p: Vec<[f64; 2]> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        h.poly(&p, w, k);
    };
    // the near legs: the foreleg straight to its knee and the cannon, the hind leg's stifle and hock
    // bent back, each ending in a broad cloven hoof and the dew claw behind
    line(
        h,
        &[(3.0, 3.8), (3.2, 2.1), (3.0, 0.7), (3.4, 0.0), (2.7, 0.0)],
        1.1,
        0.95,
    );
    h.dot(q(2.7, 0.55), 0.6, 0.75);
    line(
        h,
        &[
            (-4.3, 4.3),
            (-3.6, 3.1),
            (-4.6, 1.9),
            (-4.4, 0.6),
            (-3.9, 0.0),
            (-4.6, 0.0),
        ],
        1.1,
        0.95,
    );
    h.dot(q(-4.6, 0.6), 0.6, 0.75);
    // the knee and hock pressed, as a careful sketch marks the joints
    h.dot(q(3.2, 2.1), 1.0, 0.9);
    h.dot(q(-4.6, 1.9), 1.0, 0.9);
    // her short tail and the white of her rump, rubbed in with the chalk's side
    line(h, &[(-5.4, 5.9), (-5.9, 5.3)], 0.9, 0.9);
    for i in 0..4 {
        let a = q(-5.3 + 0.25 * f64::from(i), 5.6 - 0.35 * f64::from(i));
        h.line(a, [a[0] + dir * 0.5 * u, a[1] + 0.6 * u], 1.2, 0.75);
    }
    // the flank's shading under the back, in slanting strokes
    for i in 0..7 {
        let x = -3.6 + 0.9 * f64::from(i);
        let a = q(x, 4.4);
        h.line(a, q(x + 0.5, 3.5), 0.6, 0.38);
    }
    // the shoulder's line
    line(h, &[(2.0, 6.4), (2.4, 5.1), (2.9, 4.2)], 0.6, 0.45);
}

/// The tide that took them: one great wave of running water rising and breaking over down the sound,
/// the fast water under it in long strokes, and three heads with their antlers carried along.
fn curl(h: &mut Hand, c: [f64; 2], u: f64, dir: f64) {
    let q = |x: f64, y: f64| [c[0] + dir * x * u, c[1] - y * u];
    let line = |h: &mut Hand, pts: &[(f64, f64)], w: f64, k: f64| {
        let p: Vec<[f64; 2]> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        h.poly(&p, w, k);
    };
    // the fast water: long strokes, pressed, each flicked back at its end
    for (i, y) in [-3.4, -4.4, -5.4].iter().enumerate() {
        let x0 = -7.0 + 0.8 * i as f64;
        let pts: Vec<(f64, f64)> = (0..=8)
            .map(|k| {
                let f = f64::from(k) / 8.0;
                (x0 + 13.0 * f, y + 0.35 * (f * 6.0 + i as f64).sin())
            })
            .collect();
        line(h, &pts, 1.1, 0.92 - 0.12 * i as f64);
        let (ex, ey) = pts[8];
        line(h, &[(ex, ey), (ex - 0.9, ey + 0.6)], 0.8, 0.8);
    }
    // the wave: its face rising from the run, the crest, and the lip curling over into its hollow
    line(
        h,
        &[
            (-7.0, -3.0),
            (-4.0, -2.3),
            (-1.6, -0.7),
            (0.4, 1.7),
            (1.9, 3.6),
            (3.5, 4.4),
            (5.0, 4.0),
            (5.8, 2.9),
            (5.5, 1.9),
            (4.6, 1.6),
            (4.1, 2.2),
            (4.5, 2.8),
        ],
        1.4,
        0.97,
    );
    // its face shaded with the chalk's side, and the foam's fingers off the crest
    for i in 0..6 {
        let f = f64::from(i) / 5.0;
        let (x, y) = (-2.0 + 4.6 * f, -0.9 + 4.6 * f.powf(0.8));
        line(h, &[(x + 0.2, y - 0.3), (x + 0.9, y - 1.0)], 0.6, 0.4);
    }
    for (x, y, dx, dy) in [
        (3.5, 4.4, 0.4, 1.0),
        (4.4, 4.3, 0.9, 0.8),
        (5.2, 3.8, 1.2, 0.3),
        (5.8, 2.9, 1.1, -0.4),
    ] {
        line(h, &[(x, y), (x + dx, y + dy)], 0.7, 0.85);
    }
    for i in 0..7 {
        let a = 0.2 + f64::from(i) * 0.22;
        h.dot(q(4.0 + 3.0 * a.cos(), 3.6 + 2.4 * a.sin()), 0.8, 0.7);
    }
    // three swimmers' heads carried on the run, the last nearly under the wave
    for (i, &(x, y)) in [(-5.8, -3.2), (-3.6, -2.9), (-0.2, -1.4)]
        .iter()
        .enumerate()
    {
        let s = 1.0 + 0.1 * i as f64;
        let neck = (x + 0.3 * s, y + 1.3 * s);
        line(h, &[(x - 0.6 * s, y), (x + 0.6 * s, y)], 0.7, 0.6);
        line(h, &[(x, y), neck], 1.0, 0.95);
        line(h, &[neck, (neck.0 + 1.0 * s, neck.1 - 0.5 * s)], 0.9, 0.9);
        for side in [-0.35, 0.35] {
            let b = (neck.0 + side * s, neck.1 + 0.2 * s);
            line(
                h,
                &[
                    b,
                    (b.0 - 0.4 * s, b.1 + 1.1 * s),
                    (b.0 - 0.1 * s, b.1 + 1.8 * s),
                ],
                0.7,
                0.85,
            );
        }
    }
}

/// The herd turned back: running round and round on the shore, drawn as the ring they run, its arrows
/// and the heads going round it.
fn mill(h: &mut Hand, c: [f64; 2], u: f64) {
    let ring = |a: f64, r: f64| [c[0] + r * u * a.cos(), c[1] + 0.55 * r * u * a.sin()];
    for (r, k) in [(6.0, 0.95), (4.6, 0.6)] {
        let pts: Vec<[f64; 2]> = (0..=36)
            .map(|i| ring(f64::from(i) / 36.0 * std::f64::consts::TAU * 0.92, r))
            .collect();
        h.poly(&pts, 1.2, k);
        // its arrow
        let end = pts[36];
        let back = pts[33];
        let d = [end[0] - back[0], end[1] - back[1]];
        let l = d[0].hypot(d[1]).max(1e-6);
        let (dx, dy) = (d[0] / l * 0.9 * u, d[1] / l * 0.9 * u);
        h.line(
            end,
            [end[0] - dx - dy * 0.7, end[1] - dy + dx * 0.7],
            1.0,
            k,
        );
        h.line(
            end,
            [end[0] - dx + dy * 0.7, end[1] - dy - dx * 0.7],
            1.0,
            k,
        );
    }
    // the reindeer going round it: a back and a lifted head with antlers each
    for i in 0..8 {
        let a = f64::from(i) / 8.0 * std::f64::consts::TAU;
        let p = ring(a, 5.3);
        let t = [-a.sin(), 0.55 * a.cos()];
        let back = [p[0] - t[0] * 0.9 * u, p[1] - t[1] * 0.9 * u];
        let head = [p[0] + t[0] * 0.9 * u, p[1] + t[1] * 0.9 * u - 0.9 * u];
        h.line(back, [p[0], p[1] - 0.3 * u], 1.0, 0.9);
        h.line([p[0], p[1] - 0.3 * u], head, 0.9, 0.9);
        h.line(head, [head[0] - 0.3 * u, head[1] - 0.9 * u], 0.7, 0.8);
        h.line(head, [head[0] + 0.3 * u, head[1] - 0.9 * u], 0.7, 0.8);
    }
}
