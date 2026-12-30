//! The backgrounds: artwork painted once and shot again for every frame, each its own pass. The sky, a
//! low sun at midnight in the southern summer (when the fieldwork is done), the summit cone of Erebus
//! with its plume and its lava lake's glow, the snow plateau, and the cut through the ice and the rock
//! under it down to the magma that feeds the vents. Every piece is cut card with a clean edge, lit from
//! behind: the light shows at its rims and through its thin places, never as a blur.

use crate::brush::{mix, scale, Brush};
use crate::plume::{cone, Plume, CRATER};
use crate::rng::{hash, Rng};
use crate::sim::{surface, World};

/// Where the far plateau meets the foot of the summit (world m).
pub const HORIZON: f64 = 1.2;
/// The sun, low in the south at midnight, just above the summit's shoulder (world m, the backdrop).
pub const SUN: [f64; 2] = [-7.0, 6.6];
/// Where the ice gives way to the volcano's rock (m below the snow).
pub const ROCK: f64 = -6.2;
/// Where the conduit rises through the rock (world x).
const CONDUIT: f64 = 0.8;

const GOLD: [f64; 3] = [1.0, 0.62, 0.32];
const ROSE: [f64; 3] = [0.6, 0.38, 0.52];
const NIGHT: [f64; 3] = [0.08, 0.1, 0.27];
const LAVA: [f64; 3] = [1.0, 0.36, 0.08];

/// The sky: the backlit painting behind everything, gold low by the sun through rose to deep blue, in
/// broad smooth bands of light across the whole frame.
pub fn sky(b: &mut Brush) {
    let [l, r, _, top] = b.sheet.bounds();
    let span = (top - HORIZON + 1.0).max(1.0);
    let rows = 28;
    let h = span / rows as f64;
    for k in 0..rows {
        let f = (k as f64 + 0.5) / rows as f64;
        let c = if f < 0.3 {
            mix(GOLD, ROSE, f / 0.3)
        } else {
            mix(ROSE, NIGHT, ((f - 0.3) / 0.6).min(1.0))
        };
        let y = HORIZON - 1.0 + f * span;
        let lum = 0.2 - 0.15 * f;
        // one stroke across the whole frame for each band, so no seam is printed down the sky
        b.light([l - 2.0, y], [r + 2.0, y], h * 0.5, h, scale(c, lum));
    }
    // the haze round the low sun, brighter toward it, in broad overlapping washes
    for (rad, k) in [(9.0, 0.08), (6.0, 0.1), (3.5, 0.12)] {
        b.dab(SUN, rad, rad, scale(GOLD, k));
    }
}

/// The low sun and its light in the haze.
pub fn sun(b: &mut Brush) {
    b.dab(SUN, 0.42, 0.02, [3.0, 2.4, 1.6]);
    b.dab(SUN, 1.1, 0.9, [0.45, 0.28, 0.13]);
}

/// The summit cone: one piece of card against the sky, snow gullies cut into it running down the slope,
/// its skyline lit from behind by the sun, and the crater's rim by the lake.
pub fn summit(b: &mut Brush, plume: &Plume) {
    let [l, r, _, _] = b.sheet.bounds();
    b.card_between(
        |_| HORIZON - 0.6,
        cone,
        l - 0.5,
        r + 0.5,
        |x| {
            let warm = (-(x - CRATER[0]) / 9.0).clamp(0.0, 1.0);
            mix([0.05, 0.05, 0.12], [0.1, 0.06, 0.11], warm)
        },
    );
    // the gullies: snow in a few of the cone's furrows, only a little paler than the rock, cut clean
    let mut rng = Rng::new(23);
    let mut x = l - 0.5;
    while x < r + 0.5 {
        let slope = (cone(x + 0.1) - cone(x - 0.1)) / 0.2;
        let mut p = [x, cone(x) - 0.25 - rng.unit() * 0.4];
        let len = 2.0 + 4.0 * rng.unit();
        let w = 0.04 + 0.06 * rng.unit();
        let c = scale([0.11, 0.1, 0.21], 0.75 + 0.25 * rng.unit());
        let mut done = 0.0;
        while done < len && p[1] > HORIZON {
            let dx = 0.5 / (1.0 + slope * slope).sqrt();
            let q = [
                p[0] - dx * slope.signum() + rng.signed() * 0.02,
                p[1] - (dx * slope).abs().max(0.25),
            ];
            // a gully is cut in the cone, so it stops short of the skyline
            if q[1] > cone(q[0]) - 0.15 || p[1] > cone(p[0]) - 0.15 {
                break;
            }
            b.card(p, q, w * (1.0 - done / len * 0.6), c);
            p = q;
            done += 0.5;
        }
        x += 1.1 + 0.9 * rng.unit();
    }
    // the skyline toward the sun, lit from behind: a rim of gold
    let mut x = l - 0.5;
    while x < CRATER[0] + 1.2 {
        let near = (-((x - SUN[0]).powi(2)) / 18.0).exp();
        b.rim(
            [x, cone(x) - 0.02],
            [x + 0.2, cone(x + 0.2) - 0.02],
            0.022,
            scale(GOLD, 0.35 + 1.6 * near),
        );
        x += 0.2;
    }
    // the rim, lit from the lake within
    let k = plume.glow * 0.35 + plume.flash * 0.9;
    b.rim(
        [CRATER[0] - 0.7, CRATER[1] - 0.08],
        [CRATER[0] + 0.7, CRATER[1] - 0.08],
        0.04,
        scale(LAVA, 1.8 * k),
    );
    b.dab([CRATER[0], CRATER[1] + 0.2], 0.5, 0.5, scale(LAVA, 0.3 * k));
}

/// Vapour as feathered strands drawn out along the way it moves, never round puffs.
pub fn strands(b: &mut Brush, p: [f64; 2], v: [f64; 2], r: f64, seed: u32, c: [f64; 3]) {
    let s = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-3);
    let d = [v[0] / s, v[1] / s];
    let n = [-d[1], d[0]];
    for k in 0..2 {
        let o = (hash(seed, 40 + k) - 0.5) * r * 0.9;
        let bend = (hash(seed, 50 + k) - 0.5) * r * 0.6;
        let a = [p[0] + n[0] * o, p[1] + n[1] * o];
        let m = [
            a[0] - d[0] * r * 0.7 + n[0] * bend,
            a[1] - d[1] * r * 0.7 + n[1] * bend,
        ];
        let e = [m[0] - d[0] * r * 0.7, m[1] - d[1] * r * 0.7];
        let w = r * (0.12 + 0.08 * hash(seed, 60 + k));
        b.light(a, m, w, w * 1.6, c);
        b.light(m, e, w * 0.7, w * 1.4, scale(c, 0.6));
    }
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
            (c[0] * 0.1 + fire[0]) * a,
            (c[1] * 0.1 + fire[1]) * a,
            (c[2] * 0.1 + fire[2]) * a,
        ];
        strands(b, q.p, q.v, q.r, q.seed, scale(col, 0.8));
    }
    for m in &p.bombs {
        // the shutter is open while it flies: a streak, not a dot
        let c = scale([1.0, 0.45 + 0.4 * m.heat, 0.12], 2.2 * m.heat);
        b.rim(m.was, m.p, 0.04, c);
    }
}

/// The far plateau between the summit's foot and the near snow: pale card, its far edge catching the sun,
/// and the field's farther towers standing on it, small, each with its thread of steam.
pub fn plateau(b: &mut Brush, _w: &World, t: f64) {
    let [l, r, _, _] = b.sheet.bounds();
    let far = |x: f64| HORIZON + 0.04 * (x * 0.7).sin();
    b.card_between(
        |x| surface(x) - 0.3,
        far,
        l - 0.5,
        r + 0.5,
        |x| {
            let glare = (-((x - SUN[0]).powi(2)) / 30.0).exp();
            mix([0.13, 0.14, 0.26], [0.3, 0.22, 0.22], glare)
        },
    );
    far_towers(b, far, t);
    // a nearer drift, a shade paler, cut along its crest
    let near = |x: f64| surface(x) + 0.35 + 0.12 * (x * 0.45 + 2.0).sin();
    b.card_between(
        |x| surface(x) - 0.3,
        near,
        l - 0.5,
        r + 0.5,
        |x| {
            let glare = (-((x - SUN[0]).powi(2)) / 30.0).exp();
            mix([0.18, 0.2, 0.36], [0.42, 0.32, 0.3], glare)
        },
    );
    let mut x = l - 0.5;
    while x < r + 0.5 {
        let glare = (-((x - SUN[0]).powi(2)) / 30.0).exp();
        b.rim(
            [x, far(x) - 0.02],
            [x + 0.3, far(x + 0.3) - 0.02],
            0.012,
            scale(GOLD, 0.15 + 0.9 * glare),
        );
        b.rim(
            [x, near(x) - 0.02],
            [x + 0.3, near(x + 0.3) - 0.02],
            0.012,
            scale([1.0, 0.85, 0.75], 0.12 + 0.6 * glare),
        );
        x += 0.3;
    }
}

/// The cut through the snow, the ice and the rock: one solid mass of ice in strata, paler near the
/// surface where the light comes in and blue-black below, the snow's crust on top; under it the dark
/// broken rock, and the conduit bringing the magma's heat up to the vents.
pub fn section(b: &mut Brush, w: &World, t: f64) {
    let [l, r, bottom, _] = b.sheet.bounds();
    let (x0, x1) = (l - 0.5, r + 0.5);
    // the ice, top stratum first, each laid over the foot of the one above
    let tops = [0.0, -0.35, -0.9, -1.6, -2.4, -3.3, -4.2, -5.2];
    for (k, &d) in tops.iter().enumerate() {
        let next = tops.get(k + 1).copied().unwrap_or(ROCK - 0.3);
        let f = (-d / -ROCK).clamp(0.0, 1.0);
        let band = 0.9 + 0.2 * hash(k as u32, 7);
        let c = scale(
            mix([0.3, 0.5, 0.78], [0.04, 0.08, 0.2], f.powf(0.6)),
            0.42 * band,
        );
        let top = move |x: f64| stratum(x, d);
        let lo = move |x: f64| stratum(x, next);
        b.card_between(lo, top, x0, x1, |_| c);
    }
    // the snow on top, cut clean
    b.card_between(
        |x| surface(x) - 0.3,
        |x| surface(x) - 0.01,
        x0,
        x1,
        |x| {
            let glare = (-((x - SUN[0]).powi(2)) / 40.0).exp();
            mix([0.3, 0.32, 0.48], [0.48, 0.4, 0.42], glare)
        },
    );
    rock(b, bottom, x0, x1);
    magma(b, w, t, bottom);
    // the surface's cut edge: the snow's crust in the low sun
    let mut x = x0;
    while x < x1 {
        let glare = (-((x - SUN[0]).powi(2)) / 40.0).exp();
        let c = mix([0.6, 0.6, 0.78], [1.2, 0.95, 0.75], 0.35 + 0.65 * glare);
        b.rim(
            [x, surface(x)],
            [x + 0.3, surface(x + 0.3)],
            0.018,
            scale(c, 0.7),
        );
        x += 0.3;
    }
}

/// A stratum's top: following the snow's swell near the surface, flatter deeper down.
fn stratum(x: f64, d: f64) -> f64 {
    let f = (d / ROCK).clamp(0.0, 1.0);
    surface(x) * (1.0 - f) + d + 0.1 * (-d / 0.5).min(1.0) * (x * 0.9 + d * 3.0).sin() - 0.02
}

/// The rock: dark card, broken into blocks a shade apart, warmer the deeper.
fn rock(b: &mut Brush, bottom: f64, x0: f64, x1: f64) {
    let top = |x: f64| ROCK + 0.12 * (x * 1.7).sin() + 0.08 * (x * 4.1).sin();
    b.card_between(|_| bottom - 1.0, top, x0, x1, |_| [0.02, 0.018, 0.03]);
    let mut rng = Rng::new(51);
    let mut y = ROCK - 0.45;
    while y > bottom - 0.5 {
        let warm = ((ROCK - y) / 6.0).clamp(0.0, 1.0);
        let mut x = x0 - rng.unit();
        while x < x1 {
            let w = 0.6 + 1.1 * rng.unit();
            let a = [x + 0.06, y + rng.signed() * 0.08];
            let e = [x + w - 0.06, a[1] + rng.signed() * 0.18];
            let c = mix([0.06, 0.05, 0.08], [0.16, 0.07, 0.05], warm * warm);
            b.card(
                a,
                e,
                0.16 + 0.06 * rng.unit(),
                scale(c, 0.7 + 0.5 * rng.unit()),
            );
            x += w;
        }
        y -= 0.42 + 0.12 * rng.unit();
    }
}

/// The magma: a chamber's roof at the bottom of the cut, a conduit rising from it through the rock, and
/// hot cracks from its head to each vent's floor. Cut card glowing at its edges and its core.
fn magma(b: &mut Brush, w: &World, t: f64, bottom: f64) {
    let breathe = 0.85 + 0.15 * (t * 0.7).sin();
    let roof = |x: f64| bottom + 1.1 + 0.35 * (x * 0.6 + 0.5).sin() + 0.15 * (x * 1.9).sin();
    let [l, r, _, _] = b.sheet.bounds();
    b.card_between(
        |_| bottom - 1.0,
        roof,
        l - 0.5,
        r + 0.5,
        |_| scale([0.5, 0.1, 0.03], breathe),
    );
    // the conduit: a winding channel up from the chamber
    let head = ROCK - 1.0;
    let mut p = [CONDUIT, roof(CONDUIT) - 0.2];
    let n = 8;
    let mut path = Vec::with_capacity(n + 1);
    path.push(p);
    for k in 1..=n {
        let u = k as f64 / n as f64;
        let y = roof(CONDUIT) + (head - roof(CONDUIT)) * u;
        p = [
            CONDUIT + 0.35 * (u * 7.0).sin() + 0.15 * (u * 13.0).cos(),
            y,
        ];
        path.push(p);
    }
    for s in path.windows(2) {
        b.card(s[0], s[1], 0.32, scale([0.45, 0.08, 0.02], breathe));
    }
    for s in path.windows(2) {
        b.rim(s[0], s[1], 0.08, scale(LAVA, 0.9 * breathe));
    }
    // its edge on the chamber's roof, lit
    let mut x = l - 0.5;
    while x < r + 0.5 {
        b.rim(
            [x, roof(x)],
            [x + 0.25, roof(x + 0.25)],
            0.03,
            scale(LAVA, 1.1 * breathe),
        );
        x += 0.25;
    }
    // the cracks the heat finds up to each vent
    for v in &w.vents {
        let from = path[n];
        let to = [v.x, v.floor];
        let mut a = from;
        for k in 1..=6 {
            let u = k as f64 / 6.0;
            let jit = if k < 6 {
                (hash(v.seed, 70 + k) - 0.5) * 0.6
            } else {
                0.0
            };
            let e = [
                from[0] + (to[0] - from[0]) * u + jit,
                from[1] + (to[1] - from[1]) * u,
            ];
            let in_rock = a[1] < ROCK;
            let heat = (0.35 + 0.6 * v.flux) * breathe;
            b.card(a, e, 0.05, [0.02, 0.015, 0.02]);
            let c = if in_rock {
                scale(LAVA, 0.8 * heat)
            } else {
                scale([1.0, 0.7, 0.45], 0.25 * heat)
            };
            b.rim(a, e, 0.018, c);
            a = e;
        }
    }
}

/// The fumarole field's farther towers, out on the plateau toward the summit: dark card against the low
/// light, their sunward edge lit, a thread of steam off each. Where they stand, how tall and how they lean
/// is the field's own, the same every time.
fn far_towers(b: &mut Brush, ground: impl Fn(f64) -> f64, t: f64) {
    // (x, height, foot's half width, lean over its height) in world m: a few far, small and close to the
    // horizon, scattered unevenly
    const FIELD: [(f64, f64, f64, f64); 5] = [
        (-7.4, 1.6, 0.3, 0.15),
        (-4.9, 0.9, 0.22, -0.06),
        (-1.2, 2.3, 0.32, -0.3),
        (4.4, 1.2, 0.26, 0.12),
        (6.7, 1.9, 0.34, 0.3),
    ];
    for (k, &(x, h, r, lean)) in FIELD.iter().enumerate() {
        let foot = ground(x) - 0.15;
        let glare = (-((x - SUN[0]).powi(2)) / 30.0).exp();
        let c = mix([0.1, 0.12, 0.25], [0.2, 0.14, 0.18], glare);
        let rows = 7;
        let at = |u: f64| {
            let w = r * (1.0 - 0.45 * u) * (1.0 + 0.12 * (u * 9.0 + k as f64).sin());
            (x + lean * u, foot + h * u, w)
        };
        for j in 0..rows {
            let (u0, u1) = (j as f64 / rows as f64, (j + 1) as f64 / rows as f64);
            let (x0, y0, w0) = at(u0);
            let (x1, y1, w1) = at(u1);
            b.card([x0, y0], [x1, y1], w0.max(0.05), c);
            b.rim(
                [x0 - w0 + 0.02, y0],
                [x1 - w1 + 0.02, y1],
                0.01,
                scale(GOLD, 0.15 + 0.7 * glare),
            );
        }
        // its steam, a faint thread drawn up and away
        let (cx, cy, _) = at(1.0);
        for j in 0..3 {
            let f = (t * 0.15 + j as f64 / 3.0 + hash(k as u32, 9)).fract();
            let p = [cx + f * 0.9, cy + 0.1 + f * 1.6];
            let a = 0.05 * (1.0 - f) * (f * 5.0).min(1.0);
            strands(
                b,
                p,
                [0.4, 1.0],
                0.18 + 0.3 * f,
                k as u32 * 13 + j,
                scale([0.9, 0.8, 0.75], a),
            );
        }
    }
}
