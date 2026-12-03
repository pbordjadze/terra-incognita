//! The backgrounds: artwork painted once and shot again for every frame, each its own pass. The sky, a
//! low sun at midnight in the southern summer (when the fieldwork is done), the summit cone of Erebus
//! with its plume and its lava lake's glow, the snow plateau, and the cut through the ice and the rock
//! under it. The paintings never change between frames (they are the same artwork); only where they sit on
//! the pegs and how the lamp falls does.

use crate::brush::{mix, scale, Brush};
use crate::plume::{cone, Plume, CRATER};
use crate::rng::{hash, Rng};
use crate::sim::surface;

/// Where the far plateau meets the foot of the summit (world m).
pub const HORIZON: f64 = 1.2;
/// The sun, low in the south at midnight, just above the summit's shoulder (world m, the backdrop).
pub const SUN: [f64; 2] = [-7.0, 6.6];
/// Where the ice gives way to the volcano's rock (m below the snow).
pub const ROCK: f64 = -6.2;

const GOLD: [f64; 3] = [1.0, 0.62, 0.32];
const ROSE: [f64; 3] = [0.6, 0.38, 0.52];
const NIGHT: [f64; 3] = [0.08, 0.1, 0.27];
const LAVA: [f64; 3] = [1.0, 0.36, 0.08];

/// The sky: dabbed brush marks, gold low by the sun through rose to the deep blue overhead.
pub fn sky(b: &mut Brush) {
    let [l, r, _, top] = b.sheet.bounds();
    let mut rng = Rng::new(11);
    let span = (top - HORIZON).max(1.0);
    let rows = 16;
    let h = span / rows as f64;
    for k in 0..rows {
        let f = (k as f64 + 0.5) / rows as f64;
        let c = if f < 0.3 {
            mix(GOLD, ROSE, f / 0.3)
        } else {
            mix(ROSE, NIGHT, ((f - 0.3) / 0.6).min(1.0))
        };
        let lum = 0.3 - 0.22 * f;
        let mut x = l - 1.5;
        while x < r + 1.5 {
            let w = 1.6 + 2.2 * rng.unit();
            let y = HORIZON + f * span + rng.signed() * h * 0.35;
            let near = (-((x - SUN[0]).powi(2) + (y - SUN[1]).powi(2)) / 40.0).exp();
            let c2 = scale(c, lum * (0.8 + 0.4 * rng.unit()) * (1.0 + 1.6 * near));
            let tilt = rng.signed() * 0.25;
            b.wash([x, y - tilt], [x + w, y + tilt], h * 0.9, c2);
            x += w * 0.7;
        }
    }
}

/// The low sun and its light in the haze.
pub fn sun(b: &mut Brush) {
    b.dab(SUN, 0.42, 0.1, [3.0, 2.4, 1.6]);
    b.dab(SUN, 1.2, 1.0, [0.6, 0.38, 0.18]);
    b.dab(SUN, 4.0, 3.5, [0.2, 0.11, 0.05]);
}

/// The summit cone: card held against the sky, then its snow and dark rock in strokes laid along the
/// slope, warm on the sun's side and blue in its own shade.
pub fn summit(b: &mut Brush, plume: &Plume) {
    let [l, r, _, _] = b.sheet.bounds();
    b.matte_between(|_| HORIZON - 0.6, cone, l - 0.5, r + 0.5);
    let mut rng = Rng::new(23);
    let mut x = l - 0.5;
    while x < r + 0.5 {
        let top = cone(x);
        let d = x - CRATER[0];
        let slope = (cone(x + 0.1) - cone(x - 0.1)) / 0.2;
        // the sun is behind it: the face is in its own shade, a little warmer toward the sun
        let warm = (-d / 8.0).clamp(0.0, 1.0);
        let mut y = top - 0.2 - rng.unit() * 0.6;
        while y > HORIZON {
            let snow = hash((x * 13.0) as i64 as u32 ^ (y * 7.0) as i64 as u32, 3) > 0.35;
            let c = if snow {
                mix([0.1, 0.12, 0.26], [0.3, 0.22, 0.3], warm)
            } else {
                mix([0.05, 0.05, 0.1], [0.12, 0.08, 0.1], warm)
            };
            let len = 1.2 + 1.8 * rng.unit();
            let dx = len / (1.0 + slope * slope).sqrt();
            let e = [x - dx * slope.signum(), y - (dx * slope).abs()];
            b.wash([x, y], e, 0.45, scale(c, 0.55));
            y -= 0.7 + 1.0 * rng.unit();
        }
        x += 0.35 + 0.2 * rng.unit();
    }
    // the skyline toward the sun, lit from behind: a rim of gold
    let mut x = l - 0.5;
    while x < CRATER[0] + 1.0 {
        let near = (-((x - SUN[0]).powi(2)) / 18.0).exp();
        let c = scale(GOLD, 0.25 + 1.4 * near);
        b.light(
            [x, cone(x) - 0.06],
            [x + 0.25, cone(x + 0.25) - 0.06],
            0.045,
            0.05,
            c,
        );
        x += 0.25;
    }
    // the rim, lit from the lake within
    let k = plume.glow * 0.35 + plume.flash * 0.9;
    b.light(
        [CRATER[0] - 0.7, CRATER[1] - 0.1],
        [CRATER[0] + 0.7, CRATER[1] - 0.1],
        0.06,
        0.1,
        scale(LAVA, 1.6 * k),
    );
    b.dab([CRATER[0], CRATER[1] + 0.3], 0.8, 0.7, scale(LAVA, 0.4 * k));
}

/// The summit's plume, lit by the low sun on one side and the lake from below, and a burst's bombs.
pub fn plume(b: &mut Brush, p: &Plume) {
    for q in &p.puffs {
        let u = q.age / q.life;
        let a = (1.0 - u).powf(1.4) * (q.age * 2.0).min(1.0);
        let sunny = ((q.p[0] - SUN[0]).abs() / 14.0).min(1.0);
        let c = mix([1.0, 0.75, 0.55], [0.45, 0.42, 0.55], sunny);
        let low = (1.0 - (q.p[1] - CRATER[1]) / 4.0).clamp(0.0, 1.0);
        let fire = scale(LAVA, (p.glow * 0.4 + p.flash * 1.0) * low * 0.3);
        let col = [
            (c[0] * 0.08 + fire[0]) * a,
            (c[1] * 0.08 + fire[1]) * a,
            (c[2] * 0.08 + fire[2]) * a,
        ];
        b.dab(q.p, q.r * 0.45, q.r * 0.35, scale(col, 0.7));
    }
    for m in &p.bombs {
        // the shutter is open while it flies: a streak, not a dot
        let c = scale([1.0, 0.45 + 0.4 * m.heat, 0.12], 2.2 * m.heat);
        b.light(m.was, m.p, 0.06, 0.05, c);
    }
}

/// The far plateau between the summit's foot and the near snow.
pub fn plateau(b: &mut Brush) {
    let [l, r, _, _] = b.sheet.bounds();
    b.matte_between(|x| surface(x) - 0.3, |_| HORIZON, l - 0.5, r + 0.5);
    let mut rng = Rng::new(37);
    let rows = 6;
    for k in 0..rows {
        let f = (k as f64 + 0.5) / rows as f64;
        let mut x = l - 1.0;
        while x < r + 1.0 {
            let w = 1.2 + 2.0 * rng.unit();
            let y = surface(x) + 0.05 + f * (HORIZON - 0.1);
            let glare = (-((x - SUN[0]).powi(2)) / 30.0).exp() * f;
            let c = mix(
                [0.36, 0.4, 0.6],
                [1.0, 0.76, 0.58],
                0.25 + 0.45 * f + 0.4 * glare,
            );
            b.paint(
                [x, y],
                [x + w, y + rng.signed() * 0.05],
                0.13,
                scale(c, 0.35 + 0.2 * f),
            );
            x += w * 0.75;
        }
    }
}

/// The cut through the snow, the ice and the rock: card over everything below the surface, then the
/// ice's layers (the light comes a little way into the ice and goes blue), the rock under them, and the
/// heat of the volcano at the bottom.
pub fn section(b: &mut Brush, t: f64) {
    let [l, r, bottom, _] = b.sheet.bounds();
    b.matte_between(|_| bottom - 1.0, |x| surface(x) - 0.02, l - 0.5, r + 0.5);
    let mut rng = Rng::new(51);
    let mut d = -0.2;
    while d > ROCK {
        let f = (d / ROCK).clamp(0.0, 1.0);
        let band = 0.85 + 0.25 * hash((d * 100.0) as i64 as u32, 7);
        let c = mix([0.3, 0.55, 0.82], [0.05, 0.1, 0.22], f.powf(0.7));
        let mut x = l - 1.0;
        while x < r + 1.0 {
            let w = 3.0 + 3.0 * rng.unit();
            let y = surface(x) * (1.0 - f) + d + 0.12 * (x * 0.9 + d).sin();
            b.wash(
                [x, y],
                [x + w, y + rng.signed() * 0.1],
                0.5,
                scale(c, 0.3 * band),
            );
            x += w * 0.6;
        }
        d -= 0.45 + 0.15 * rng.unit();
    }
    // the rock, dark and broken, warmer the deeper
    let mut y = ROCK - 0.2;
    while y > bottom - 0.5 {
        let mut x = l - 1.0;
        while x < r + 1.0 {
            let w = 0.4 + 0.9 * rng.unit();
            let warm = ((ROCK - y) / 5.0).clamp(0.0, 1.0);
            let c = mix([0.09, 0.07, 0.1], [0.28, 0.1, 0.05], warm * warm);
            let a = [x, y + rng.signed() * 0.15];
            b.paint(a, [x + w, a[1] + rng.signed() * 0.35], 0.2, scale(c, 0.55));
            x += w * 0.8;
        }
        y -= 0.4 + 0.2 * rng.unit();
    }
    // the volcano's heat below, glowing up through the cracks in the rock, breathing
    let breathe = 0.85 + 0.15 * (t * 0.7).sin();
    let mut rng = Rng::new(61);
    let mut x = l - 1.0;
    while x < r + 1.0 {
        b.dab([x, bottom - 0.4], 1.4, 1.4, scale(LAVA, 0.22 * breathe));
        x += 1.3;
    }
    for _ in 0..40 {
        let p = [
            l + rng.unit() * (r - l),
            bottom + 0.2 + rng.unit().powi(2) * 2.4,
        ];
        let k = 1.0 - (p[1] - bottom) / 2.8;
        b.dab(
            p,
            0.04 + 0.08 * rng.unit(),
            0.08,
            scale(LAVA, 0.6 * k * breathe),
        );
    }
    // the surface's cut edge: the snow's crust in the low sun
    let mut x = l - 0.5;
    while x < r + 0.5 {
        let glare = (-((x - SUN[0]).powi(2)) / 40.0).exp();
        let c = mix([0.6, 0.6, 0.78], [1.2, 0.95, 0.75], 0.35 + 0.65 * glare);
        b.light(
            [x, surface(x)],
            [x + 0.35, surface(x + 0.35)],
            0.04,
            0.03,
            scale(c, 0.8),
        );
        x += 0.3;
    }
}
