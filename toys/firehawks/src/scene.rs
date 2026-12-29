//! What the painter lays on the glass for each painting, in fingertip dabs and brush strokes of oil: the
//! sky's haze and the sun through the smoke, the grass row by row down to the horizon (fewer, broader
//! strokes the farther away), the flames wiped back to the lamp's light, the black ground and its embers on
//! the ground glass; the smoke, the kites, the grasshoppers and the burning sticks on the upper glass.
//!
//! Each stroke goes on over the last painting at less than full strength (`Brush::rework`), so what the
//! painter doesn't reach this time stays from before, as it does on Petrov's glass.

use crate::birds::Doing;
use crate::fire::{Fire, State, CELL, COLS, HALF, KITE_UP, ROWS};
use crate::rng::{hash, Rng};
use crate::view::View;
use crate::world::World;
use toy_kit::paint::Painter;

/// Colours of the paint (straight RGB, as the lamp shows them through the glass).
const STRAW: [f32; 3] = [0.80, 0.66, 0.38];
const STRAW_PALE: [f32; 3] = [0.90, 0.80, 0.52];
const EARTH: [f32; 3] = [0.55, 0.33, 0.20];
const CHAR: [f32; 3] = [0.13, 0.10, 0.09];
const ASH: [f32; 3] = [0.38, 0.35, 0.33];
const EMBER: [f32; 3] = [0.85, 0.22, 0.06];
const FLAME_CORE: [f32; 3] = [1.0, 0.92, 0.62];
const FLAME: [f32; 3] = [0.98, 0.55, 0.16];
const FLAME_TIP: [f32; 3] = [0.75, 0.18, 0.06];
const SKY_HIGH: [f32; 3] = [0.40, 0.47, 0.58];
const HAZE: [f32; 3] = [0.82, 0.62, 0.45];
const SMOKE: [f32; 3] = [0.42, 0.38, 0.36];
const KITE: [f32; 3] = [0.20, 0.13, 0.09];
const KITE_PALE: [f32; 3] = [0.62, 0.46, 0.30];

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A painter's hand on one glass for one painting.
pub struct Brush<'a> {
    pub p: &'a mut Painter,
    pub rng: Rng,
    /// how much of the old painting a stroke covers (1 the first painting, less after)
    pub rework: f32,
    /// glass pixels a screen point
    pub ppp: f32,
}

impl Brush<'_> {
    /// A fingertip dab: a short smear from `a` toward `b`, `r` px wide.
    pub fn dab(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f32; 3], alpha: f32) {
        let j = r * 0.25;
        let a = [a[0] + self.rng.signed() * j, a[1] + self.rng.signed() * j];
        let b = [b[0] + self.rng.signed() * j, b[1] + self.rng.signed() * j];
        let soft = (r * 0.45).max(0.8) as f32;
        let a32 = [a[0] as f32, a[1] as f32];
        let b32 = [b[0] as f32, b[1] as f32];
        let alpha = (alpha * self.rework).clamp(0.0, 1.0);
        self.p
            .line(a32, b32, r as f32, soft, [c[0], c[1], c[2], alpha]);
    }

    /// Light: paint wiped away so the lamp shows through, warm.
    pub fn wipe(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f32; 3], strength: f32) {
        let soft = (r * 0.6).max(0.8) as f32;
        self.p.glow(
            [a[0] as f32, a[1] as f32],
            [b[0] as f32, b[1] as f32],
            r as f32,
            soft,
            [c[0], c[1], c[2], (strength * self.rework).clamp(0.0, 1.0)],
        );
    }
}

/// The sky: broad horizontal strokes from the high blue down to the fire's orange haze, and the sun, a
/// dull red disc in the smoke.
pub fn sky(b: &mut Brush, v: &View, burning: f32, t: f64) {
    let rows = 14;
    for i in 0..rows {
        let u = i as f64 / (rows - 1) as f64;
        let y = v.horizon * u;
        let c = mix(SKY_HIGH, HAZE, (u * u) as f32 * (0.6 + 0.4 * burning));
        let r = v.horizon / rows as f64 * 0.9;
        let mut x = -r;
        while x < v.w + r {
            let len = r * (2.0 + b.rng.unit() * 2.0);
            let tilt = b.rng.signed() * r * 0.15;
            b.dab([x, y + tilt], [x + len, y - tilt], r, c, 0.28);
            x += len * 0.8;
        }
    }
    // the sun low over the fire, ahead and to the left, dull through the smoke
    let sun = [v.w * 0.3 + (t * 0.01).sin() * 2.0, v.horizon * 0.55];
    let r = v.w * 0.045;
    b.dab(sun, sun, r, [0.93, 0.48, 0.24], 0.35);
    b.wipe(sun, sun, r * 0.7, [0.6, 0.3, 0.12], 0.25);
}

/// The ground, from the haze to the screen's foot: every cell a dab of its state's paint, the far ones
/// gathered, flames stood up and wiped back to the lamp.
pub fn ground(b: &mut Brush, v: &View, fire: &Fire, t: f64) {
    let far = fire.row0 + ROWS as i64 - 1;
    // the far plain, past the last row the painter works, is haze down to the horizon
    let far_y = v
        .project(0.0, 0.0, (far as f64 + 1.0) * CELL)
        .map_or(v.horizon + 4.0, |p| p[1]);
    let band = (far_y - v.horizon).max(2.0);
    let mut x = -band;
    while x < v.w + band {
        let len = band * (3.0 + b.rng.unit() * 3.0);
        let y = v.horizon + band * (0.3 + 0.5 * b.rng.unit());
        b.dab(
            [x, y],
            [x + len, y],
            band * 0.75,
            mix(HAZE, CHAR, 0.18),
            0.5,
        );
        x += len * 0.7;
    }
    let near = ((v.z + 1.0) / CELL).floor() as i64;
    for r in (near.max(fire.row0)..=far).rev() {
        let z = (r as f64 + 0.5) * CELL;
        let s = v.scale(z);
        let cell_px = CELL * s;
        // the farther the row, the more cells one dab stands for (and every other row is skipped)
        let step = (2.6 / cell_px).ceil().max(1.0) as usize;
        if step > 1 && r.rem_euclid(step.min(4) as i64) != 0 {
            continue;
        }
        let haze = (((z - v.z) / (CELL * ROWS as f64)).powf(1.1) as f32 * 1.1).min(0.92);
        let mut c = 0;
        while c < COLS {
            let x = (c as f64 + 0.5) * CELL - HALF;
            let Some(p) = v.project(x, 0.0, z) else {
                c += step;
                continue;
            };
            if p[0] < -cell_px * 2.0 || p[0] > v.w + cell_px * 2.0 {
                c += step;
                continue;
            }
            let cell = *fire.cell(r, c);
            // a near cell is several smaller dabs scattered over it, so no grid shows
            let n = if cell_px > 40.0 {
                3
            } else if cell_px > 16.0 {
                2
            } else {
                1
            };
            let k = n as f64;
            let w = cell_px * step as f64 * 0.8 / k.sqrt();
            let h = (cell_px * step.min(4) as f64 * 0.26 / k.sqrt()).max(0.8);
            for _ in 0..n {
                let q = if n > 1 {
                    let (dx, dz) = (b.rng.signed() * 0.5 * CELL, b.rng.signed() * 0.5 * CELL);
                    v.project(x + dx, 0.0, z + dz).unwrap_or(p)
                } else {
                    p
                };
                dab_cell(b, v, &cell, q, [w, h], haze, [x, z], r, c, t);
            }
            c += step;
        }
    }
}

#[allow(clippy::too_many_arguments)] // a cell's dab is all of these: its paint, its place and its size
fn dab_cell(
    b: &mut Brush,
    v: &View,
    cell: &crate::fire::Cell,
    p: [f64; 2],
    size: [f64; 2],
    haze: f32,
    at: [f64; 2],
    r: i64,
    c: usize,
    t: f64,
) {
    let [w, h] = size;
    let tone = cell.tone;
    // a stroke longer than its cell and thinner than its row, so neighbours run together into the
    // horizontal smears a fingertip leaves on glass, not a cell's rounded blob
    let a = [p[0] - w * 0.8, p[1]];
    let e = [p[0] + w * 0.8, p[1] + b.rng.signed() * h * 0.25];
    let h = h * 0.7;
    match cell.state {
        State::Grass => {
            let mut g = mix(
                EARTH,
                mix(STRAW, STRAW_PALE, tone),
                (cell.fuel * 1.6).min(1.0),
            );
            g = mix(g, HAZE, haze);
            if h > 5.0 {
                // near, the grass is dragged on in streaks, as the far grass is
                let mid = [p[0], p[1] + b.rng.signed() * h * 0.2];
                b.finger(
                    &[a, mid, e],
                    h * 1.8,
                    h * 1.4,
                    g,
                    mix(g, STRAW_PALE, 0.25),
                    0.45,
                );
            } else {
                b.dab(a, e, h, g, 0.42);
            }
            // grass stands: a few fine upright strokes, near enough to see, darker and paler than the ground
            if cell.fuel > 0.3 && h > 2.5 {
                let blades = if h > 8.0 { 3 } else { 1 };
                for k in 0..blades {
                    let up = h * (0.8 + cell.fuel as f64 * 2.2) * (0.7 + 0.5 * b.rng.unit());
                    let x = p[0] + b.rng.signed() * w * 0.45;
                    let y = p[1] + b.rng.signed() * h * 0.3;
                    let g2 = if k % 2 == 0 {
                        mix(g, [0.45, 0.33, 0.16], 0.45)
                    } else {
                        mix(g, STRAW_PALE, 0.4)
                    };
                    let lean = b.rng.signed() * up * 0.25 + up * 0.1;
                    b.dab([x, y], [x + lean, y - up], (h * 0.09).max(0.6), g2, 0.35);
                }
            }
        }
        State::Burning { heat, .. } => burning(b, v, cell, p, size, at, r, c, t, heat),
        State::Black { age } => {
            let ash = (age / 30.0).clamp(0.0, 1.0);
            let g = mix(mix(CHAR, ASH, ash * 0.6), HAZE, haze * 0.8);
            if h > 5.0 {
                // near, the black ground is dragged on with the finger, its streaks showing
                let mid = [p[0], p[1] + b.rng.signed() * h * 0.2];
                b.finger(&[a, mid, e], h * 2.0, h * 1.6, g, g, 0.5);
            } else {
                b.dab(a, e, h, g, 0.45);
            }
            // the last embers: rare short smears, dying in seconds
            if age < 4.0 && b.rng.unit() < 0.15 {
                let q = [
                    p[0] + b.rng.signed() * w * 0.4,
                    p[1] + b.rng.signed() * h * 0.3,
                ];
                let l = w * 0.25;
                b.dab(
                    q,
                    [q[0] + l, q[1]],
                    (h * 0.2).max(0.5),
                    EMBER,
                    0.5 * (1.0 - age / 4.0),
                );
            }
        }
    }
}

/// A burning cell: its foot dragged dark and ember-red, and its flames, each a tongue dragged up from the
/// grass, flickering and leaning with the wind toward the kite (down the glass).
#[allow(clippy::too_many_arguments)] // one cell's place, size and clock, as dab_cell has them
fn burning(
    b: &mut Brush,
    v: &View,
    cell: &crate::fire::Cell,
    p: [f64; 2],
    size: [f64; 2],
    at: [f64; 2],
    r: i64,
    c: usize,
    t: f64,
    heat: f32,
) {
    let [w, h] = size;
    let a = [p[0] - w * 0.8, p[1]];
    let e = [p[0] + w * 0.8, p[1] + b.rng.signed() * h * 0.25];
    let h = h * 0.7;
    let s = v.scale(at[1]);
    let base = mix(CHAR, EMBER, heat * 0.6);
    let mid = [p[0], p[1] + b.rng.signed() * h * 0.2];
    b.finger(&[a, mid, e], h * 1.6, h * 1.2, base, CHAR, 0.5);
    // flames: tongues from the grass up, each a dab of red-orange with its core wiped back to the
    // lamp, flickering and leaning with the wind toward the kite (down the glass)
    let tongues = if w > 10.0 {
        3
    } else if w > 4.0 {
        2
    } else {
        1
    };
    for k in 0..tongues {
        let seed = hash(r, c as i64 * 7 + k, 3) * 40.0;
        let flick = 0.7 + 0.3 * (t * (9.0 + k as f64 * 2.3) + seed).sin();
        let top = cell.flame().max(0.3) * s * flick * (0.6 + 0.6 * hash(r, c as i64, k as u64));
        let foot = [
            p[0] + (k as f64 - 1.0) * w * 0.3 + b.rng.signed() * w * 0.15,
            p[1],
        ];
        tongue(
            b,
            foot,
            top,
            (w * 0.16).max(0.7).min(top * 0.2 + 0.7),
            heat,
            t,
            seed,
        );
    }
    b.wipe(
        [p[0] - w * 0.4, p[1]],
        [p[0] + w * 0.4, p[1]],
        h * 0.4,
        FLAME,
        0.05 * heat,
    );
}

/// A flame's tongue: dragged up a path that licks from side to side, white-hot at the foot, narrowing
/// through orange to a dark red tip that breaks off.
fn tongue(b: &mut Brush, foot: [f64; 2], top: f64, rw: f64, heat: f32, t: f64, seed: f64) {
    // the flame as one upward drag of the finger: hot paint at the foot, thinning to a dark-red tip that
    // curls with the flicker
    let n = 5;
    let mut path = [[0.0; 2]; 6];
    path[0] = foot;
    for (i, q) in path.iter_mut().enumerate().skip(1) {
        let u = i as f64 / n as f64;
        let wave = (t * 7.0 + seed - u * 4.0).sin() * top * 0.12 * u;
        *q = [foot[0] + wave + top * 0.06 * u, foot[1] - top * u];
    }
    b.finger(&path[..3], rw * 1.1, rw * 0.9, FLAME_CORE, FLAME, 0.7);
    b.finger(&path[2..], rw * 0.9, rw * 0.25, FLAME, FLAME_TIP, 0.6);
    // the lamp through the thinnest paint, along the flame, not round its foot
    b.wipe(path[1], path[3], rw * 0.3, FLAME, 0.3 * heat);
    // now and then a scrap of flame breaks off the tip
    if (t * 5.0 + seed).sin() > 0.6 {
        let last = path[n];
        let q = [last[0] + rw * 0.4, last[1] - top * 0.15];
        b.dab(
            q,
            [q[0] + rw * 0.3, q[1] - rw * 0.5],
            rw * 0.3,
            FLAME_TIP,
            0.6,
        );
    }
}

/// Smoke as a fingertip leaves it: three soft rising smears, leaning with the wind, never a hard-edged blob.
fn smear(b: &mut Brush, q: [f64; 2], r: f64, c: [f32; 3], alpha: f32) {
    let alpha = (alpha * b.rework).clamp(0.0, 1.0);
    for k in 0..3 {
        let u = k as f64 - 1.0;
        let a = [
            q[0] + u * r * 0.55 + b.rng.signed() * r * 0.2,
            q[1] + u.abs() * r * 0.25 + b.rng.signed() * r * 0.15,
        ];
        let e = [a[0] + r * 0.5, a[1] - r * (0.35 + 0.2 * b.rng.unit())];
        let w = r * (0.5 - 0.12 * u.abs());
        b.p.line(
            [a[0] as f32, a[1] as f32],
            [e[0] as f32, e[1] as f32],
            w as f32,
            (w * 1.1) as f32,
            [c[0], c[1], c[2], alpha * 0.8],
        );
    }
}

/// The upper glass: smoke, the other kites, grasshoppers, sticks, sparks; then the reader's kite and its
/// shadow.
pub fn upper(b: &mut Brush, v: &View, w: &World, t: f64) {
    for p in &w.life.puffs {
        let Some(q) = v.project(p.x, p.y, p.z) else {
            continue;
        };
        let r = p.r * v.scale(p.z);
        // smoke nearing the camera goes over it, thinning
        let near = ((p.z - v.z - 14.0) / 40.0).clamp(0.0, 1.0) as f32;
        let fade = (1.0 - p.age / 18.0).clamp(0.0, 1.0) as f32 * near;
        let lit = (1.0 - p.y / 12.0).clamp(0.0, 1.0) as f32;
        let c = mix(
            mix(SMOKE, [0.22, 0.2, 0.2], p.dark as f32),
            [0.85, 0.5, 0.3],
            lit * 0.5,
        );
        let young = (p.age / 1.5).min(1.0) as f32;
        let a = 0.2 * fade * young;
        // a smear too faint to see is not laid, and none is wider than a fifth of the glass (a wide one
        // costs the GPU its whole area, and near smoke is faded to nothing anyway)
        if a < 0.015 {
            continue;
        }
        smear(b, q, r.min(v.w * 0.2), c, a);
    }
    for h in &w.life.hoppers {
        let Some(q) = v.project(h.x, h.y + 0.15, h.z) else {
            continue;
        };
        // drawn three times their size, or a phone would show them as specks (`SOURCES.md`)
        // (and never larger than a fingertip's dab, however near)
        let s = (v.scale(h.z) * 3.0).min(v.w * 0.25);
        let r = (0.02 * s).max(0.9);
        let len = 0.07 * s;
        let e = [q[0] + len, q[1] - len * 0.3];
        // a dark edge under the pale body, so it reads on straw and on black ground alike
        b.dab(
            [q[0], q[1] + r * 0.5],
            [e[0], e[1] + r * 0.5],
            r * 0.9,
            [0.16, 0.12, 0.06],
            0.7,
        );
        b.dab(q, e, r * 0.8, [0.64, 0.5, 0.24], 0.95);
        // the head, a darker knob at the front, and the big hind leg folded up over the body: a thin
        // stroke up to the knee and back down to the foot
        b.dab(
            e,
            [e[0] + len * 0.15, e[1] - len * 0.05],
            r * 0.8,
            [0.45, 0.36, 0.16],
            0.95,
        );
        let hip = [q[0] + len * 0.35, q[1] - len * 0.1];
        let jump = if h.y > 0.05 { 0.6 } else { 0.0 };
        let knee = [
            q[0] - len * (0.05 + jump * 0.3),
            q[1] - len * (0.45 - jump * 0.3),
        ];
        let foot = [
            q[0] - len * (0.25 + jump * 0.5),
            q[1] + len * (0.05 + jump * 0.2),
        ];
        let leg = (r * 0.35).max(0.5);
        b.dab(hip, knee, leg, [0.3, 0.22, 0.1], 0.9);
        b.dab(knee, foot, leg * 0.8, [0.3, 0.22, 0.1], 0.9);
        if h.y > 0.05 {
            // the hind wings' flash in flight, red-orange, spread above the body
            let fl = (0.05 * s).max(1.2);
            let m = [q[0] + len * 0.45, q[1] - len * 0.2];
            for side in [-1.0, 1.0] {
                b.dab(
                    m,
                    [m[0] - fl * 0.3, m[1] - fl * (0.6 + 0.3 * side)],
                    r * 0.7,
                    [0.92, 0.38, 0.14],
                    0.8,
                );
            }
        }
    }
    others(b, v, w, t);
    crate::marks::marks(b, v, w);
    me(b, v, w, t);
}

/// The other kites: far ones as two strokes, near ones dragged on whole; a carrying one with its stick.
fn others(b: &mut Brush, v: &View, w: &World, t: f64) {
    let mut kites: Vec<_> = w.life.kites.iter().collect();
    kites.sort_by(|a, b| b.z.total_cmp(&a.z));
    for k in kites {
        let Some(q) = v.project(k.x, k.y, k.z) else {
            continue;
        };
        let s = v.scale(k.z);
        let flap = (t * 7.0 + k.centre[0]).sin() * 0.15;
        if s * 1.4 < 26.0 {
            // far off, a kite is two strokes, as a painter puts a bird in a sky
            let span = (0.7 * s).max(2.0);
            let (cs, sn) = (k.bank.cos(), k.bank.sin());
            let c = if k.whistler { KITE_PALE } else { KITE };
            let r = (0.05 * s).max(0.55);
            for side in [-1.0, 1.0] {
                let mid = [
                    q[0] + side * span * 0.45 * cs,
                    q[1] + side * span * 0.45 * sn - span * (0.12 + flap),
                ];
                let end = [
                    q[0] + side * span * cs,
                    q[1] + side * span * sn + span * 0.05,
                ];
                b.dab(q, mid, r, c, 0.85);
                b.dab(mid, end, r * 0.7, c, 0.85);
            }
        } else {
            kite(b, q, s, k.bank + flap * 0.3, k.whistler, flap, 0.8);
        }
        if matches!(k.doing, Doing::Carry { .. } | Doing::Aim) {
            // the burning stick in its feet: a dark stick, its burning end a streak of flame trailing back
            // and sparks behind it
            let st = [q[0], q[1] + 0.25 * s];
            let w0 = (0.03 * s).max(0.9);
            b.dab(st, [st[0] + 0.3 * s, st[1] + 0.08 * s], w0, CHAR, 0.95);
            b.finger(
                &[
                    st,
                    [st[0] - 0.12 * s, st[1] + 0.12 * s],
                    [st[0] - 0.2 * s, st[1] + 0.3 * s],
                ],
                w0 * 3.0,
                w0,
                FLAME_CORE,
                FLAME_TIP,
                0.95,
            );
            b.wipe(st, st, 0.25 * s, FLAME, 0.5);
            for k in 0..3 {
                let d = 0.35 + 0.18 * k as f64 + 0.1 * b.rng.unit();
                let p = [
                    st[0] - 0.15 * s * d + b.rng.signed() * 0.05 * s,
                    st[1] + d * 0.5 * s,
                ];
                b.dab(p, [p[0], p[1] + 0.03 * s], (0.012 * s).max(0.6), FLAME, 0.8);
            }
        }
    }
}

/// The reader's kite, and its shadow on the grass under it (on the upper glass too: it moves with it).
fn me(b: &mut Brush, v: &View, w: &World, t: f64) {
    let run = &w.run;
    let s = v.scale(w.z);
    let bank = (-run.vx * 0.05).clamp(-0.7, 0.7);
    let (x, y, tumble) = match w.fell {
        Some(_) => {
            let f = run.since_over();
            (run.x, (KITE_UP - f * 2.5).max(0.1), f * 5.0)
        }
        None => (run.x, KITE_UP + (t * 1.3).sin() * 0.08, 0.0),
    };
    if let Some(g) = v.project(x, 0.0, w.z) {
        let sh = [g[0] - 0.6 * s, g[1]];
        b.dab(sh, [g[0] + 0.6 * s, g[1]], 0.06 * s, [0.1, 0.07, 0.05], 0.3);
    }
    let Some(q) = v.project(x, y, w.z) else {
        return;
    };
    // a new kite comes in from above
    let arrive = (1.0 - w.fresh / 0.8).clamp(0.0, 1.0);
    let q = [q[0], q[1] - arrive * arrive * v.h * 0.4];
    let flap = if run.heat() > 0.5 {
        (t * 9.0).sin() * 0.3
    } else {
        (t * 2.0).sin() * 0.06
    };
    kite(b, q, s, bank + tumble, false, flap, 1.0);
    // the chain's warmth: the light of the flames on its underside
    let heat = run.heat() as f32;
    if heat > 0.0 {
        b.wipe(
            [q[0] - 0.3 * s, q[1] + 0.05 * s],
            [q[0] + 0.3 * s, q[1] + 0.05 * s],
            0.08 * s,
            FLAME,
            0.2 * heat,
        );
    }
}

/// A kite from behind and a little above, as a painter drags it on: each wing an arm raised forward to
/// the wrist and a hand swept back to the fingered tip, a slim body with a small pointed head, and the
/// long tail, forked (the black kite's) or square and paler (the whistling kite's).
fn kite(b: &mut Brush, q: [f64; 2], s: f64, bank: f64, whistler: bool, flap: f64, alpha: f32) {
    let (cs, sn) = (bank.cos(), bank.sin());
    let at = |dx: f64, dy: f64| {
        [
            q[0] + (dx * cs - dy * sn) * s,
            q[1] + (dx * sn + dy * cs) * s,
        ]
    };
    let body = if whistler { KITE_PALE } else { KITE };
    let under = mix(body, KITE_PALE, 0.35);
    let px = (0.01 * s).max(0.5);
    for side in [-1.0, 1.0] {
        let shoulder = at(side * 0.05, 0.0);
        let wrist = at(side * 0.36, -0.08 - flap * 0.4);
        let tip = at(side * 0.8, 0.05 - flap);
        // the arm: broad, its trailing edge a paler drag behind it
        b.finger(&[shoulder, wrist], px * 11.0, px * 9.0, body, body, alpha);
        b.finger(
            &[at(side * 0.08, 0.08), at(side * 0.34, 0.03 - flap * 0.4)],
            px * 7.0,
            px * 5.0,
            under,
            under,
            alpha * 0.8,
        );
        // the hand, swept back and narrowing
        b.finger(&[wrist, tip], px * 8.0, px * 3.0, body, body, alpha);
        // the fingered primaries, spread at the tip
        for k in 0..4 {
            let f = k as f64;
            let root = at(side * (0.62 + 0.03 * f), 0.0 + 0.03 * f - flap * 0.8);
            let end = at(side * (0.84 + 0.01 * f), 0.08 + 0.05 * f - flap);
            b.finger(&[root, end], px * 2.6, px * 1.0, body, body, alpha);
        }
    }
    // the body, slim; the head small and pointed, ahead (up the glass)
    b.finger(
        &[at(0.0, 0.1), at(0.0, -0.06)],
        px * 6.5,
        px * 5.0,
        body,
        body,
        alpha,
    );
    let head = mix(body, KITE_PALE, 0.5);
    b.finger(
        &[at(0.0, -0.05), at(0.0, -0.17)],
        px * 6.0,
        px * 1.5,
        head,
        head,
        alpha,
    );
    if whistler {
        b.finger(
            &[at(0.0, 0.08), at(0.0, 0.32)],
            px * 6.0,
            px * 8.0,
            body,
            under,
            alpha,
        );
    } else {
        for side in [-1.0, 1.0] {
            b.finger(
                &[at(0.0, 0.08), at(side * 0.04, 0.22), at(side * 0.1, 0.34)],
                px * 5.5,
                px * 2.5,
                body,
                body,
                alpha,
            );
        }
    }
}

/// After a run: the grasshoppers it took, painted in a row across the sky, and the reader's best as a
/// fainter row above.
pub fn tally(b: &mut Brush, v: &View, took: u32, best: u32, show: f32) {
    let gap = v.w * 0.035;
    let r = (v.w * 0.006).max(1.0);
    let rows = [
        (best, v.horizon * 0.25, 0.35),
        (took, v.horizon * 0.42, 0.9),
    ];
    for (n, y, a) in rows {
        let n = n.min(60);
        let per = ((v.w * 0.7) / gap) as u32;
        for i in 0..n {
            let (row, col) = (i / per.max(1), i % per.max(1));
            let x = v.w * 0.15 + col as f64 * gap;
            let y = y + row as f64 * gap * 0.8;
            b.dab(
                [x, y],
                [x + gap * 0.5, y - gap * 0.1],
                r,
                [0.22, 0.16, 0.08],
                a * show,
            );
        }
    }
}
