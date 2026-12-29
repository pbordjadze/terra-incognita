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

/// The sky's grade from a roof's horizon (depth as a share of the whole, 0.1) up to overhead (0.5, where
/// the two halves meet): a winter haze, gold at the roofs, into a clear, dusty blue. Blended wet, so it has
/// no edge anywhere.
const SKY: [(f64, [f32; 4]); 6] = [
    (0.10, rgb(236, 214, 174)),
    (0.17, rgb(222, 214, 190)),
    (0.22, rgb(186, 206, 210)),
    (0.30, rgb(154, 192, 214)),
    (0.40, rgb(136, 182, 212)),
    (0.50, rgb(128, 176, 210)),
];
// the far roofs, lost in the haze: a shade off the sky behind them
const FAR: [f32; 4] = rgb(214, 196, 178);
const FAR_SHADE: [f32; 4] = rgb(200, 180, 166);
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

/// The sky's colour at depth `f` (a share of the whole depth, from a roof's edge).
pub fn sky_at(f: f64) -> [f32; 4] {
    let f = f.clamp(SKY[0].0, SKY[SKY.len() - 1].0);
    for k in 0..SKY.len() - 1 {
        let ((f0, c0), (f1, c1)) = (SKY[k], SKY[k + 1]);
        if f <= f1 {
            let u = ((f - f0) / (f1 - f0)) as f32;
            let u = u * u * (3.0 - 2.0 * u);
            return through([
                c0[0] + (c1[0] - c0[0]) * u,
                c0[1] + (c1[1] - c0[1]) * u,
                c0[2] + (c1[2] - c0[2]) * u,
                1.0,
            ]);
        }
    }
    through(SKY[SKY.len() - 1].1)
}

/// Paints the whole board.
pub fn paint(p: &mut Pen, w: &World) {
    let (a, deep) = (w.across, w.deep);
    p.boil = 0.0;
    // overhead's blue, the whole board first
    p.paint(
        &[
            [-2.0, -2.0],
            [a + 2.0, -2.0],
            [a + 2.0, deep + 2.0],
            [-2.0, deep + 2.0],
        ],
        sky_at(0.5),
    );
    for seat in 0..2 {
        graded_sky(p, w, seat);
    }
    let mut rng = Rng::new(29);
    sponge(p, w, &mut rng);
    for &(x, y, r) in &CLOUDS {
        cloud(
            p,
            [w.across * x, deep * y],
            r * w.across.min(deep * 0.6) * 0.06,
        );
    }
    for seat in 0..2 {
        let mut rng = Rng::new(11);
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

/// Where the clouds are (shares of across and of the whole depth, and size): over both roofs and across
/// the middle, where the two halves' sky is one.
const CLOUDS: [(f64, f64, f64); 6] = [
    (0.20, 0.33, 0.9),
    (0.78, 0.41, 0.7),
    (0.50, 0.50, 1.1),
    (0.16, 0.58, 0.7),
    (0.80, 0.66, 0.9),
    (0.30, 0.74, 0.6),
];

/// One half's sky, graded from its roofs' haze up to overhead in thin strips, each blended across its
/// depth into the next, so the grade has no edge.
fn graded_sky(p: &mut Pen, w: &World, seat: usize) {
    const N: usize = 24;
    let (y0, y1) = (0.10, 0.5);
    for k in 0..N {
        let fa = y0 + (y1 - y0) * k as f64 / N as f64;
        let fb = y0 + (y1 - y0) * (k + 1) as f64 / N as f64;
        let (ca, cb) = (sky_at(fa), sky_at(fb));
        let q = |x: f64, f: f64| w.of_seat(seat, [x, w.deep * f]);
        p.paint_graded(
            &[
                q(-2.0, fa),
                q(w.across + 2.0, fa),
                q(w.across + 2.0, fb + 0.0005),
                q(-2.0, fb + 0.0005),
            ],
            &[ca, ca, cb, cb],
        );
    }
}

/// The grade's paint isn't perfectly even: a sponge dabbed over it leaves a fine mottle, a shade either
/// way of the sky where it lands, and the same in every direction (no brush's direction to read as a
/// current).
fn sponge(p: &mut Pen, w: &World, rng: &mut Rng) {
    let n = ((w.across * w.deep) / 900.0).clamp(80.0, 900.0) as usize;
    for _ in 0..n {
        let f = 0.16 + rng.uniform() * 0.68;
        let x = w.across * rng.uniform();
        let c = sky_at(if f > 0.5 { 1.0 - f } else { f });
        let lift = 1.0 + rng.signed() as f32 * 0.035;
        let c = [c[0] * lift, c[1] * lift, c[2] * lift, 0.55];
        p.disc([x, w.deep * f], 1.5 + rng.uniform() * 3.0, c, 0.0);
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

/// A winter cloud seen from below, in two flats: a grey-blue shadow, then the cream lit lobes over it,
/// set a little off it toward the low sun, the edge left by the brush.
fn cloud(p: &mut Pen, c: [f64; 2], r: f64) {
    let lobes = [
        (-1.4, 0.0, 0.6),
        (-0.6, 0.45, 0.8),
        (0.3, 0.55, 0.95),
        (1.2, 0.2, 0.7),
        (0.6, -0.4, 0.75),
        (-0.5, -0.35, 0.7),
    ];
    let shade = through(rgb(184, 198, 214));
    let lit = through(rgb(238, 236, 226));
    for (dx, dy, k, col) in [(0.18, -0.14, 1.0, shade), (-0.06, 0.05, 0.86, lit)] {
        for &(u, v, s) in &lobes {
            let at = [c[0] + (u + dx) * r, c[1] + (v + dy) * r];
            p.disc(at, s * r * k, col, 0.0);
        }
    }
}
