//! The land in paint: laid whole once on a fresh canvas (`prime`), then, every frame, the parts the herd and
//! the river move over painted again (`refresh`), so the canvas keeps the traces of the frames before.

use crate::herd::{Rng, GULLY, GULLY_W, H_FAR, H_NEAR, RAMP, RAMP_W, Z_FOOT, Z_LIP, Z_NEAR};
use crate::scene::{cover, ground, paint, rows, surface, Pen, Surface, View};

/// The trees on the far plain: (x, z, height m, crown m). Desert dates and acacias on the plain behind
/// the herd, out of its way.
const TREES: [(f64, f64, f64, f64); 5] = [
    (-26.0, 140.0, 7.0, 7.0),
    (9.0, 115.0, 6.0, 5.5),
    (31.0, 190.0, 8.0, 8.0),
    (-60.0, 260.0, 7.0, 9.0),
    (18.0, 300.0, 9.0, 9.0),
];

/// The clouds: centre (fraction of width, fraction of the sky's height), size (fraction of width).
const CLOUDS: [(f32, f32, f32); 4] = [
    (0.18, 0.28, 0.22),
    (0.62, 0.18, 0.3),
    (0.88, 0.52, 0.16),
    (0.42, 0.62, 0.12),
];

/// Lays the whole land on a fresh canvas.
pub fn prime(pen: &mut Pen, v: &View) {
    let (w, h) = (v.w as f32, v.h as f32);
    pen.dry = 0.0;
    cover(pen, v, [0.0, 0.0, w, h], 1.0, 0.0);
    pen.dry = 0.25;
    // and again, broken, so the ground isn't flat: the second coat lets the first show through
    cover(pen, v, [0.0, 0.0, w, h], 0.45, 0.0);
    clouds(pen, v);
    hills(pen, v);
    for t in TREES {
        tree(pen, v, t);
    }
    cut(pen, v);
    near_bank(pen, v);
    near_grass(pen, v, 1.0);
}

/// Paints the ground back, thinly, over what moves: so what was painted there before fades over seconds
/// rather than going at once, as on a canvas painted over again and again. The river is painted back
/// fastest (it runs), the plain the herd stands on slower, the banks slowest, so the mud carried down the
/// slide and up the ramp builds up over the crossings and only slowly weathers.
pub fn refresh(pen: &mut Pen, v: &View, t: f64, frame: i64) {
    let r = rows(v);
    let back = v.px(0.0, 120.0, H_FAR)[1];
    let w = v.w as f32;
    cover(
        pen,
        v,
        [0.0, back, w, r[0] + 0.25 * v.scale(Z_LIP) as f32],
        PLAIN_BACK,
        0.0,
    );
    let drift = t as f32 * CLOUD_DRIFT;
    thinly(pen, PLAIN_BACK, |pen| {
        near_shadows(pen, v, drift);
        haze(pen, v, t);
    });
    cover(
        pen,
        v,
        [0.0, r[1] - 2.0, w, r[2] + 2.0],
        RIVER_BACK,
        t * 0.9,
    );
    // the banks a band at a time, taking turns
    // (their own marks, the strata and runnels, laid again as thinly, so the weather takes only the mud)
    let k = BANK_BACK * 6.0;
    match frame.rem_euclid(6) {
        0 => {
            cover(pen, v, [0.0, r[0], w, r[1]], k, 0.0);
            thinly(pen, k, |pen| cut(pen, v));
        }
        3 => {
            cover(pen, v, [0.0, r[2], w, v.h as f32], k, 0.0);
            thinly(pen, k, |pen| near_bank(pen, v));
        }
        1 | 4 => weather(pen, v, t, back),
        _ => {}
    }
    lip(pen, v);
    current_marks(pen, v, t);
}

/// Lays what `paint` lays, each stroke only `k` as thick.
fn thinly(pen: &mut Pen, k: f32, paint: impl FnOnce(&mut Pen)) {
    let from = pen.out.len();
    paint(pen);
    for s in &mut pen.out[from..] {
        s.color[3] *= k;
    }
}

/// How thickly the ground is laid back over each part a frame (12 a second).
const PLAIN_BACK: f32 = 0.035;
const RIVER_BACK: f32 = 0.07;
const BANK_BACK: f32 = 0.006;

/// How thickly the sky and the far plain are laid again, each of their turns (4 a second), and how fast the
/// clouds go over (a share of the canvas's width a second).
const SKY_BACK: f32 = 0.06;
const CLOUD_DRIFT: f32 = 0.004;

/// The sky and the plain far off, laid again thinly: the clouds a little further on each time, their
/// shadows going over the plain under them, the hills and trees laid again as thinly so they stay. What
/// was painted before shows through for some seconds, so a cloud leaves a soft wake as it goes.
fn weather(pen: &mut Pen, v: &View, t: f64, back: f32) {
    let w = v.w as f32;
    cover(pen, v, [0.0, 0.0, w, back], SKY_BACK, 0.0);
    let drift = t as f32 * CLOUD_DRIFT;
    thinly(pen, SKY_BACK, |pen| {
        clouds_at(pen, v, drift);
        shadows(pen, v, drift);
        hills(pen, v);
        for tr in TREES {
            tree(pen, v, tr);
        }
    });
}

/// The clouds' shadows on the far plain: long soft darkenings, under each cloud and going with it.
fn shadows(pen: &mut Pen, v: &View, drift: f32) {
    for (k, (cx, _, size)) in CLOUDS.iter().enumerate() {
        let u = (cx + 0.15 + drift).rem_euclid(1.3) - 0.15;
        let z = 260.0 + 220.0 * k as f64;
        let x = v.x_at((u * v.w as f32) as f64, z);
        let p = v.px(x, z, H_FAR);
        let len = size * v.w as f32 * 0.6;
        let col = mix3(paint::HILLS, paint::GRASS_DRY, 0.35);
        pen.dab(p, 0.0, len, len * 0.05, col, 0.5);
    }
}

/// The clouds' shadows going over the plain the herd stands on, nearer and wider than the far ones.
fn near_shadows(pen: &mut Pen, v: &View, drift: f32) {
    for (k, (cx, _, size)) in CLOUDS.iter().enumerate().take(3) {
        let u = (cx + 0.4 + 2.5 * drift).rem_euclid(1.6) - 0.3;
        let z = 62.0 + 16.0 * k as f64;
        let x = v.x_at((u * v.w as f32) as f64, z);
        let s = v.scale(z) as f32;
        let len = size * v.w as f32 * 0.9;
        pen.dab(v.px(x, z, H_FAR), 0.0, len, 7.0 * s, paint::SHADE, 1.0);
    }
}

/// The dust the wind lifts off the dry plain between the herd and the hills: long low veils going over on
/// the wind, laid thinly with the weather so they build, drift and thin.
fn haze(pen: &mut Pen, v: &View, t: f64) {
    for k in 0..5 {
        let z = 55.0 + 14.0 * k as f64;
        let x = (2.3 * k as f64 + 0.9 * t * (1.0 + 0.2 * k as f64)).rem_euclid(80.0) - 40.0;
        let s = v.scale(z) as f32;
        let lift = 0.6 + 0.4 * (0.3 * t + k as f64).sin();
        let p = v.px(x, z, H_FAR + 0.8 + 0.6 * lift);
        pen.dab(p, 0.02, 22.0 * s, 4.0 * s, paint::HAZE, 1.0);
    }
}

fn clouds(pen: &mut Pen, v: &View) {
    clouds_at(pen, v, 0.0);
}

/// The clouds, gone `drift` of the canvas's width on (round again past its edge).
fn clouds_at(pen: &mut Pen, v: &View, drift: f32) {
    let sky = v.hz as f32;
    for (k, (cx, cy, size)) in CLOUDS.iter().enumerate() {
        let cx = (cx + 0.15 + drift).rem_euclid(1.3) - 0.15;
        let (cx, cy, size) = (cx * v.w as f32, cy * sky, size * v.w as f32);
        let mut rng = Rng::new(31 + k as u64);
        for _ in 0..40 {
            let dx = (rng.s() as f32) * size * 0.5;
            let dy = (rng.s() as f32).abs() * -size * 0.22 + size * 0.06;
            let low = (dy / (size * 0.1)).clamp(0.0, 1.0);
            let col = mix3(paint::CLOUD, paint::CLOUD_BELLY, low as f64 * 0.8);
            let len = size * (0.18 + 0.12 * rng.f() as f32);
            pen.dab([cx + dx, cy + dy], 0.0, len, size * 0.07, col, 0.85);
        }
    }
}

fn hills(pen: &mut Pen, v: &View) {
    // the far side's low hills, blue with distance: a long ridge laid in flat strokes
    let base = v.px(0.0, 2500.0, H_FAR)[1];
    let mut rng = Rng::new(5);
    let p = v.ppp as f32;
    let w = v.w as f32;
    for k in 0..3 {
        let mut x = -30.0;
        while x < w + 30.0 {
            let u = x / w;
            let hgt = (10.0 + 7.0 * (u * 4.2 + k as f32).sin() + 5.0 * (u * 11.0).sin())
                * p
                * (1.0 - 0.3 * k as f32);
            let y = base - hgt * (0.3 + 0.35 * k as f32);
            let col = mix3(
                paint::HILLS,
                paint::SKY_LOW,
                0.15 * k as f64 + 0.2 * rng.f(),
            );
            pen.dab([x, y], 0.0, 26.0 * p, hgt * 0.4 + 2.0 * p, col, 0.75);
            x += 15.0 * p;
        }
    }
}

fn tree(pen: &mut Pen, v: &View, (x, z, hgt, crown): (f64, f64, f64, f64)) {
    let s = v.scale(z) as f32;
    let foot = v.px(x, z, H_FAR);
    let top = v.px(x, z, H_FAR + hgt * 0.75);
    pen.line(foot, top, 0.25 * s, [0.22, 0.17, 0.13], 1.0, 0.2);
    let mut rng = Rng::new((x * 7.0 + z) as u64);
    for _ in 0..26 {
        let dx = rng.s() * crown * 0.5;
        let dy = hgt * 0.78 + rng.f() * hgt * 0.25 * (1.0 - (dx / crown).abs() * 1.4).max(0.2);
        let p = v.px(x + dx, z, H_FAR + dy);
        let col = mix3(paint::BUSH, [0.36, 0.42, 0.2], rng.f() * 0.6);
        pen.dab(p, 0.0, 0.9 * s, 0.35 * s, col, 0.95);
    }
}

/// The far bank's cut: dark strata, the pale worn slide where they go down, scored by hooves.
fn cut(pen: &mut Pen, v: &View) {
    let mut rng = Rng::new(9);
    let reach = v.w * 0.5 * Z_LIP / v.f + 2.0;
    let mut x = -reach;
    while x < reach {
        let top = v.px(x, Z_LIP, H_FAR);
        let foot = v.px(x + 0.2 * rng.s(), Z_FOOT, 0.0);
        let s = v.scale(Z_LIP) as f32;
        let gully = ((x - GULLY).abs() < GULLY_W) as u8 as f64;
        // the runnels the rain cut down the face
        let col = mix3(paint::CUT_DARK, paint::CUT, rng.f() * 0.5 + 0.2 * gully);
        if gully == 0.0 && rng.f() < 0.18 {
            let mid = [
                (top[0] + foot[0]) * 0.5 + 0.1 * s * rng.s() as f32,
                (top[1] + foot[1]) * 0.5,
            ];
            pen.curve([top, mid, foot], 0.06 * s, col, 0.45, 0.8);
        }
        x += 0.35;
    }
    // the strata: bands of paler and darker earth along the face
    for band in 0..9 {
        let u = 0.08 + 0.1 * band as f64 + 0.03 * rng.s();
        let col = if band % 2 == 0 {
            paint::CUT_PALE
        } else {
            paint::CUT_DARK
        };
        let mut x = -reach;
        while x < reach {
            if (x - GULLY).abs() > GULLY_W {
                let p = v.px(x, Z_FOOT + 1.6 * u, H_FAR * u);
                let s = v.scale(Z_LIP) as f32;
                pen.dab(p, 0.03 * rng.s() as f32, 1.4 * s, 0.05 * s, col, 0.35);
            }
            x += 0.9 + 0.6 * rng.f();
        }
    }
    // hoof-scored mud down the slide
    for _ in 0..30 {
        let x = GULLY + rng.s() * GULLY_W * 0.8;
        let u = rng.f();
        let p = v.px(x, Z_FOOT + 1.6 * u, H_FAR * u);
        let s = v.scale(Z_LIP) as f32;
        pen.dab(
            p,
            1.4 + 0.3 * rng.s() as f32,
            0.5 * s,
            0.06 * s,
            paint::MUD,
            0.7,
        );
    }
}

/// The lip: the overhang of grass and the thicket at its ends, painted again each frame over the herd's
/// trampling (always the same strokes, so it holds still).
fn lip(pen: &mut Pen, v: &View) {
    let mut rng = Rng::new(17);
    let reach = v.w * 0.5 * Z_LIP / v.f + 2.0;
    let s = v.scale(Z_LIP) as f32;
    let mut x = -reach;
    while x < reach {
        let gap = (x - GULLY).abs() < GULLY_W + 2.5 || (x - GULLY).abs() < 7.0 && rng.f() < 0.7;
        let p = v.px(x, Z_LIP, H_FAR - 0.1);
        let r = rng.f();
        if !gap {
            let col = mix3(paint::GRASS, paint::GRASS_DRY, r);
            pen.dab(p, 0.1 * rng.s() as f32, 0.7 * s, 0.09 * s, col, 0.9);
        }
        // the thicket's dark bushes far from the crossing
        if (x - GULLY).abs() > 10.0 && r < 0.5 {
            let q = v.px(x, Z_LIP + 0.3, H_FAR + 0.6 + 0.6 * rng.f());
            pen.dab(
                q,
                0.0,
                1.0 * s,
                0.4 * s,
                mix3(paint::BUSH, paint::GRASS_GREEN, rng.f() * 0.4),
                0.95,
            );
        }
        x += 0.45;
    }
}

/// The current's marks on the water: lighter streaks and darker swirls drifting downstream, faster
/// mid-river, and now and then a tuft of grass or a stick carried along. Laid each frame where they are
/// now over where they were, so each trails its own smear down the stream.
fn current_marks(pen: &mut Pen, v: &View, t: f64) {
    let mut rng = Rng::new(23);
    for k in 0..120 {
        let z = Z_NEAR + 0.4 + rng.f() * (Z_FOOT - Z_NEAR - 0.8);
        let reach = v.w * 0.5 * z / v.f + 3.0;
        let speed = crate::herd::current(z) * (0.85 + 0.3 * rng.f());
        let x = (rng.s() * reach + t * speed).rem_euclid(2.0 * reach) - reach;
        let s = v.scale(z) as f32;
        let p = v.px(x, z, 0.0);
        let r = rng.f();
        let dark = k % 4 == 0;
        let col = if dark {
            mix3(paint::WATER_DEEP, paint::MUD, 0.4 * r)
        } else {
            mix3(paint::WATER_GLINT, paint::WATER, 0.25 + 0.4 * r)
        };
        // a ripple wavers as it goes
        let ang = 0.08 * ((t * 1.3 + r * 9.0).sin()) as f32;
        let alpha = if dark { 0.35 } else { 0.55 };
        pen.dab(
            p,
            ang,
            (0.9 + 1.6 * r as f32) * s,
            0.035 * s + 0.6,
            col,
            alpha,
        );
    }
    // the drift: tufts and sticks, carried at the current's speed
    for _ in 0..6 {
        let z = Z_NEAR + 3.0 + rng.f() * (Z_FOOT - Z_NEAR - 6.0);
        let reach = v.w * 0.5 * z / v.f + 3.0;
        let x = (rng.s() * reach + t * crate::herd::current(z)).rem_euclid(2.0 * reach) - reach;
        let s = v.scale(z) as f32;
        let p = v.px(x, z, 0.05);
        let col = mix3(paint::CUT_DARK, paint::GRASS, rng.f() * 0.6);
        pen.dab(p, 0.2 * rng.s() as f32, 0.6 * s, 0.06 * s + 0.6, col, 0.85);
    }
}

/// The near bank: the dark cut and the ramp the herd has trodden into it.
fn near_bank(pen: &mut Pen, v: &View) {
    let mut rng = Rng::new(29);
    let reach = v.w * 0.5 * Z_NEAR / v.f + 2.0;
    let mut x = -reach;
    while x < reach {
        if (x - RAMP).abs() > RAMP_W {
            let foot = v.px(x, Z_NEAR, 0.0);
            let top = v.px(x + 0.1 * rng.s(), Z_NEAR - 0.9, H_NEAR);
            let s = v.scale(Z_NEAR) as f32;
            let col = mix3(paint::CUT_DARK, paint::MUD, rng.f() * 0.5);
            pen.line(foot, top, 0.22 * s, col, 0.9, 0.3);
            // the grass hanging over its top
            let q = v.px(x, Z_NEAR - 1.0, H_NEAR + 0.1);
            pen.dab(
                q,
                0.0,
                0.6 * s,
                0.08 * s,
                mix3(paint::NEAR, paint::GRASS_DRY, rng.f()),
                0.9,
            );
        }
        x += 0.3;
    }
    for _ in 0..140 {
        let x = RAMP + rng.s() * RAMP_W;
        let u = rng.f();
        let z = Z_NEAR - 5.0 * u;
        let p = v.px(x, z, H_NEAR * u.sqrt());
        let s = v.scale(z) as f32;
        let col = mix3(paint::MUD, paint::CUT_DARK, rng.f() * 0.6);
        pen.dab(p, 1.2 + 0.5 * rng.s() as f32, 0.35 * s, 0.05 * s, col, 0.7);
    }
}

/// The grass at our feet: tall blades, laid last over everything near.
pub fn near_grass(pen: &mut Pen, v: &View, alpha: f32) {
    let mut rng = Rng::new(41);
    let bottom = v.h as f32;
    for _ in 0..160 {
        let sx = rng.f() as f32 * v.w as f32;
        let sy = bottom - (rng.f() as f32).powi(2) * 0.09 * v.h as f32;
        let tall = (0.04 + 0.05 * rng.f() as f32) * v.h as f32;
        let lean = rng.s() as f32 * 0.35 * tall;
        let col = mix3(paint::NEAR, paint::GRASS_DRY, rng.f());
        let col = mix3(col, paint::NEAR_GREEN, rng.f() * 0.5);
        pen.curve(
            [
                [sx, sy],
                [sx + lean * 0.3, sy - tall * 0.6],
                [sx + lean, sy - tall],
            ],
            (1.2 + 1.6 * rng.f() as f32) * v.ppp as f32,
            col,
            alpha,
            0.55,
        );
    }
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f64) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0) as f32;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The ground's paint at a canvas point (for painting out a moved animal).
pub fn behind(v: &View, p: [f32; 2], r: f64) -> [f32; 3] {
    let s: Surface = surface(v, p[0] as f64, p[1] as f64);
    ground(s, v, p[1] as f64, r)
}
