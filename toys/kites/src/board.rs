//! The background painting, on board in poster colour, under the cels: the January sky over Ahmedabad's
//! old city, deepest where the two halves meet overhead and hazy gold down at each roof's horizon; the
//! city's roofline along each horizon (flat-roofed pol houses, a mosque's dome and minarets, a temple's
//! spire); and each player's own terrace with its whitewashed parapet. It is painted once and holds still,
//! as a background did under the rostrum camera; the kites and the fliers are on cels above it.
//!
//! Flat colour areas with a dry brush's ragged edge, no ink line: the cartoon unit's backgrounds were
//! painted, the characters inked. Its colours are a little darker than mixed, seen through the cels above.

use crate::pen::{rgb, Pen, Rng};
use crate::sky::World;

const SKY: [[f32; 4]; 5] = [
    rgb(58, 128, 182),
    rgb(92, 158, 196),
    rgb(146, 193, 205),
    rgb(205, 213, 190),
    rgb(236, 205, 150),
];
const FAR: [f32; 4] = rgb(190, 160, 170);
const FAR_SHADE: [f32; 4] = rgb(168, 138, 156);
const NEAR: [f32; 4] = rgb(208, 138, 104);
const NEAR_SHADE: [f32; 4] = rgb(170, 100, 82);
const WINDOW: [f32; 4] = rgb(92, 56, 64);
const WALL: [f32; 4] = rgb(238, 226, 200);
const WALL_SHADE: [f32; 4] = rgb(214, 196, 168);
const COPING: [f32; 4] = rgb(176, 84, 58);
const FLOOR: [f32; 4] = rgb(196, 150, 110);
const JAALI: [f32; 4] = rgb(120, 70, 60);

/// Through the cels above: three sheets of acetate dim the board a little.
fn through(c: [f32; 4]) -> [f32; 4] {
    [c[0] * 0.95, c[1] * 0.95, c[2] * 0.96, 1.0]
}

/// A ragged edge: `n` points along the across at depth `y` (seat-local), wandering by `rag` points.
fn ragged(w: &World, y: f64, rag: f64, rng: &mut Rng, n: usize) -> Vec<[f64; 2]> {
    let mut v = Vec::with_capacity(n + 1);
    let mut d = 0.0;
    for i in 0..=n {
        d = d * 0.6 + rng.signed() * rag;
        v.push([w.across * i as f64 / n as f64, y + d]);
    }
    v
}

/// Paints the whole board.
pub fn paint(p: &mut Pen, w: &World) {
    let (a, deep) = (w.across, w.deep);
    p.boil = 0.0;
    // the deepest blue overhead, the whole board first
    p.paint(
        &[
            [-2.0, -2.0],
            [a + 2.0, -2.0],
            [a + 2.0, deep + 2.0],
            [-2.0, deep + 2.0],
        ],
        through(SKY[0]),
    );
    for seat in 0..2 {
        let mut rng = Rng::new(11);
        // the bands toward the horizon, each lighter, laid from the middle outward
        let edges = [0.44, 0.36, 0.28, 0.215];
        for (k, &e) in edges.iter().enumerate() {
            let top = ragged(w, deep * e, deep * 0.006, &mut rng, 18);
            let mut pts = vec![[a + 2.0, -2.0], [-2.0, -2.0]];
            pts.extend(top);
            let pts: Vec<[f64; 2]> = pts.iter().map(|&q| w.of_seat(seat, q)).collect();
            // a band is a fan from the edge's corner: paint it in strips so the ragged top stays its own
            strips(p, &pts, through(SKY[k + 1]));
        }
        brush_marks(p, w, seat, &mut rng);
        for (x, y, r) in [(0.2, 0.30, 1.0), (0.78, 0.37, 0.75), (0.45, 0.45, 0.6)] {
            cloud(p, w, seat, [w.across * x, deep * y], r * w.across * 0.055);
        }
        roofline(
            p,
            w,
            seat,
            &mut rng,
            deep * 0.19,
            deep * 0.05,
            FAR,
            FAR_SHADE,
            0.55,
        );
        roofline(
            p,
            w,
            seat,
            &mut rng,
            deep * 0.155,
            deep * 0.05,
            NEAR,
            NEAR_SHADE,
            1.0,
        );
        landmarks(p, w, seat);
        terrace(p, w, seat, &mut rng);
    }
}

/// A polygon whose first two points are the edge's corners and the rest its ragged top, painted as a
/// strip of quads (each convex).
fn strips(p: &mut Pen, pts: &[[f64; 2]], c: [f32; 4]) {
    let (c1, c0) = (pts[0], pts[1]);
    let top = &pts[2..];
    let n = top.len();
    for i in 0..n - 1 {
        let u0 = i as f64 / (n - 1) as f64;
        let u1 = (i + 1) as f64 / (n - 1) as f64;
        let b0 = [c0[0] + (c1[0] - c0[0]) * u0, c0[1] + (c1[1] - c0[1]) * u0];
        let b1 = [c0[0] + (c1[0] - c0[0]) * u1, c0[1] + (c1[1] - c0[1]) * u1];
        p.paint(&[b0, b1, top[i + 1], top[i]], c);
    }
}

/// The dry brush's streaks across the sky, a shade off the band they're on.
fn brush_marks(p: &mut Pen, w: &World, seat: usize, rng: &mut Rng) {
    for _ in 0..34 {
        let y = w.deep * (0.2 + rng.uniform() * 0.3);
        let x = w.across * rng.uniform();
        let len = 30.0 + rng.uniform() * 90.0;
        let t = ((y / w.deep - 0.2) / 0.3).clamp(0.0, 1.0);
        let k = (4.0 - t * 4.0).round() as usize;
        let mut c = SKY[k.min(4)];
        let lift = if rng.uniform() > 0.5 { 1.05 } else { 0.95 };
        c = [c[0] * lift, c[1] * lift, c[2] * lift, 0.35];
        let a = w.of_seat(seat, [x, y]);
        let b = w.of_seat(seat, [x + len, y + rng.signed() * 2.0]);
        p.line_c(a, b, 1.5 + rng.uniform() * 2.5, c);
    }
}

/// A row of flat-roofed houses along the horizon: tops up to `top` above `base`.
#[allow(clippy::too_many_arguments)] // a painter's few choices for one row, named where it's called
fn roofline(
    p: &mut Pen,
    w: &World,
    seat: usize,
    rng: &mut Rng,
    base: f64,
    top: f64,
    c: [f32; 4],
    shade: [f32; 4],
    windows: f64,
) {
    let mut x = -10.0;
    let c = through(c);
    let shade = through(shade);
    while x < w.across + 10.0 {
        let wd = 16.0 + rng.uniform() * 30.0;
        let h = top * (0.35 + rng.uniform() * 0.65);
        let q = |u: f64, v: f64| w.of_seat(seat, [x + u, base + v]);
        p.paint(&[q(0.0, -40.0), q(wd, -40.0), q(wd, h), q(0.0, h)], c);
        // the side away from the afternoon sun, a darker flat
        p.paint(
            &[q(wd * 0.78, -40.0), q(wd, -40.0), q(wd, h), q(wd * 0.78, h)],
            shade,
        );
        // a parapet's lip, a water tank or a little chhatri on some roofs
        let r = rng.uniform();
        if r < 0.25 {
            p.paint(
                &[
                    q(wd * 0.3, h),
                    q(wd * 0.6, h),
                    q(wd * 0.6, h + 6.0),
                    q(wd * 0.3, h + 6.0),
                ],
                shade,
            );
        } else if r < 0.4 {
            let cx = wd * 0.5;
            p.paint(
                &[
                    q(cx - 5.0, h),
                    q(cx + 5.0, h),
                    q(cx + 5.0, h + 5.0),
                    q(cx, h + 9.0),
                    q(cx - 5.0, h + 5.0),
                ],
                shade,
            );
        }
        if windows > 0.7 {
            let rows = (h / 11.0).floor() as i32;
            for j in 0..rows.min(3) {
                let v = h - 7.0 - j as f64 * 10.0;
                if v < 2.0 {
                    break;
                }
                let mut u = 3.0;
                while u + 4.0 < wd * 0.75 {
                    if rng.uniform() < 0.7 {
                        p.paint(
                            &[q(u, v - 4.0), q(u + 3.5, v - 4.0), q(u + 3.5, v), q(u, v)],
                            WINDOW,
                        );
                    }
                    u += 7.0;
                }
            }
        }
        x += wd - 1.0;
    }
}

/// The old city's landmarks on the horizon: a mosque's dome between two minarets, a temple's spire.
fn landmarks(p: &mut Pen, w: &World, seat: usize) {
    let (a, d) = (w.across, w.deep);
    let base = d * 0.165;
    let q = |x: f64, y: f64| w.of_seat(seat, [x, y]);
    let c = through(FAR);
    let s = through(FAR_SHADE);
    // the mosque, a third of the way along
    let mx = a * 0.2;
    let dome: Vec<[f64; 2]> = (0..=12)
        .map(|i| {
            let t = std::f64::consts::PI * i as f64 / 12.0;
            q(mx + 16.0 * t.cos(), base + 30.0 + 18.0 * t.sin())
        })
        .collect();
    p.paint(
        &[
            q(mx - 22.0, base),
            q(mx + 22.0, base),
            q(mx + 22.0, base + 31.0),
            q(mx - 22.0, base + 31.0),
        ],
        c,
    );
    p.paint(&dome, c);
    p.paint(
        &[
            q(mx, base + 47.0),
            q(mx + 1.5, base + 47.0),
            q(mx + 1.0, base + 55.0),
        ],
        s,
    );
    for side in [-1.0, 1.0] {
        let x = mx + side * 30.0;
        p.paint(
            &[
                q(x - 3.5, base),
                q(x + 3.5, base),
                q(x + 2.5, base + 70.0),
                q(x - 2.5, base + 70.0),
            ],
            s,
        );
        p.paint(
            &[
                q(x - 5.0, base + 46.0),
                q(x + 5.0, base + 46.0),
                q(x + 5.0, base + 49.0),
                q(x - 5.0, base + 49.0),
            ],
            c,
        );
        p.paint(
            &[
                q(x - 2.5, base + 70.0),
                q(x + 2.5, base + 70.0),
                q(x, base + 78.0),
            ],
            c,
        );
    }
    // a temple's shikhara, toward the right
    let tx = a * 0.84;
    p.paint(
        &[
            q(tx - 14.0, base),
            q(tx + 14.0, base),
            q(tx + 9.0, base + 40.0),
            q(tx, base + 50.0),
            q(tx - 9.0, base + 40.0),
        ],
        s,
    );
    p.paint(
        &[
            q(tx - 3.0, base + 48.0),
            q(tx + 3.0, base + 48.0),
            q(tx, base + 56.0),
        ],
        c,
    );
    p.line_c(
        q(tx, base + 56.0),
        q(tx, base + 66.0),
        0.8,
        through(NEAR_SHADE),
    );
    p.paint(
        &[
            q(tx, base + 66.0),
            q(tx + 7.0, base + 63.5),
            q(tx, base + 61.0),
        ],
        through(rgb(214, 96, 52)),
    );
}

/// The player's own terrace: the roof's floor at the edge, the whitewashed parapet beyond the flier with
/// its terracotta coping and a row of pierced holes.
fn terrace(p: &mut Pen, w: &World, seat: usize, rng: &mut Rng) {
    let (a, d) = (w.across, w.deep);
    let q = |x: f64, y: f64| w.of_seat(seat, [x, y]);
    let (y0, y1, y2) = (d * 0.045, d * 0.098, d * 0.108);
    p.paint(
        &[
            q(-2.0, -2.0),
            q(a + 2.0, -2.0),
            q(a + 2.0, y0 + 1.0),
            q(-2.0, y0 + 1.0),
        ],
        FLOOR,
    );
    // the floor's slabs
    for k in 1..5 {
        let x = a * k as f64 / 5.0 + rng.signed() * 6.0;
        p.line_c(q(x, -2.0), q(x + 8.0, y0), 0.8, rgb(170, 124, 90));
    }
    p.paint(
        &[q(-2.0, y0), q(a + 2.0, y0), q(a + 2.0, y1), q(-2.0, y1)],
        WALL,
    );
    p.paint(
        &[
            q(-2.0, y0),
            q(a + 2.0, y0),
            q(a + 2.0, y0 + 5.0),
            q(-2.0, y0 + 5.0),
        ],
        WALL_SHADE,
    );
    p.paint(
        &[q(-2.0, y1), q(a + 2.0, y1), q(a + 2.0, y2), q(-2.0, y2)],
        COPING,
    );
    let mut x = 10.0;
    while x < a - 6.0 {
        let (cx, cy) = (x, (y0 + y1) * 0.5 + 2.0);
        p.paint(
            &[
                q(cx, cy - 6.0),
                q(cx + 4.0, cy),
                q(cx, cy + 6.0),
                q(cx - 4.0, cy),
            ],
            JAALI,
        );
        x += 17.0;
    }
}

/// A winter cloud, in two flats: cream on top, a grey-violet underside, the edge left by the brush.
fn cloud(p: &mut Pen, w: &World, seat: usize, c: [f64; 2], r: f64) {
    let lobes = [
        (-1.5, 0.0, 0.55),
        (-0.7, 0.35, 0.8),
        (0.2, 0.5, 0.95),
        (1.1, 0.25, 0.7),
        (1.8, -0.05, 0.45),
    ];
    let shade = through(rgb(170, 184, 204));
    let top = through(rgb(232, 232, 222));
    for (k, col) in [(0.0, shade), (0.22, top)] {
        for &(u, v, s) in &lobes {
            let at = w.of_seat(seat, [c[0] + u * r, c[1] + (v + k) * r]);
            p.disc(at, s * r, col, 0.0);
        }
        // a flat foot
        let q = |u: f64, v: f64| w.of_seat(seat, [c[0] + u * r, c[1] + v * r]);
        p.paint(
            &[
                q(-1.9, -0.25 + k),
                q(2.1, -0.25 + k),
                q(2.1, 0.1 + k),
                q(-1.9, 0.1 + k),
            ],
            col,
        );
    }
}
