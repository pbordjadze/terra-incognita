//! The cels: everything that moves, inked on the front of clear sheets and painted flat on the back, laid
//! over the painted background and drawn anew for every drawing: the clouds and their rain, the lagoon and
//! the river (their water, their light, their surface), the sand wet under the water table, the eggs in the
//! sand, the water fleas, the fish and the traíra, the rings of the rain and the sand on the wind.

use crate::background::SAND_CUT;
use crate::brush::{Brush, INK};
use crate::life::{Lagoon, Wolf};
use crate::sim::{Weather, CLAY};
use crate::stage::{ground, river_banks, shores, SILL};

// The lagoon's paint a deep blue-green the stock barely sees, so the water prints all but black against the
// white sand; the wet sand a middle grey.
pub const WATER: [f32; 3] = [0.06, 0.18, 0.26];
pub const WATER_DEEP: [f32; 3] = [0.02, 0.07, 0.13];
pub const WET_SAND: [f32; 3] = [0.90, 0.86, 0.76];
pub const SILVER: [f32; 3] = [0.80, 0.84, 0.86];
pub const OLIVE: [f32; 3] = [0.54, 0.50, 0.30];
pub const EGG: [f32; 3] = [0.52, 0.36, 0.22];
pub const FLEA: [f32; 3] = [0.93, 0.82, 0.60];
const CLOUD: [f32; 3] = [0.98, 0.98, 0.97];
const CLOUD_DARK: [f32; 3] = [0.62, 0.64, 0.70];

/// What one drawing shows: the time (for the surface's waves) and whether the hand is steady (Reduce
/// Motion draws the same line each time).
pub struct Drawing<'w> {
    pub w: &'w Weather,
    pub f: &'w crate::field::Field,
    pub l: &'w Lagoon,
    pub t: f64,
}

pub fn draw(b: &mut Brush, d: &Drawing) {
    d.f.draw(b, d.w);
    crate::soil::wet_sand(b, d.w);
    if !d.w.on[CLAY] {
        crate::soil::cracks(b, d.t);
    }
    crate::soil::mud(b, d.w);
    river(b, d);
    lagoon(b, d);
    eggs(b, d.l);
    wolf(b, d);
    for f in &d.l.fish {
        fish(b, f.p, f.v, f.tail, f.stranded, 0.48);
    }
    fleas(b, d.l);
    // the sand's surface inked again over the water and the wet sand, as the background's line is under them
    let (x0, x1) = crate::background::span(&b.st);
    let line: Vec<[f64; 2]> = (0..=((x1 - x0) / 0.08) as usize)
        .map(|k| {
            let x = x0 + k as f64 * 0.08;
            [x, ground(x)]
        })
        .collect();
    b.ink(&line, 1.8);
    surface(b, d);
    ripples(b, d.w);
    grains(b, d.w);
    rain(b, d.w);
    for c in &d.w.clouds {
        cloud(
            b,
            c.x,
            c.y,
            c.size * c.grown.clamp(0.0, 1.0),
            c.rain,
            c.seed,
        );
    }
}

/// The water body over the hollow at `level`, as a polygon: its surface across, down the ground's profile.
fn water_poly(level: f64, l: f64, r: f64) -> Vec<[f64; 2]> {
    let mut poly = Vec::with_capacity(80);
    poly.push([l, level]);
    poly.push([r, level]);
    let n = 48;
    for i in 0..=n {
        let x = r - (r - l) * i as f64 / n as f64;
        poly.push([x, ground(x).min(level)]);
    }
    poly
}

fn lagoon(b: &mut Brush, d: &Drawing) {
    let w = d.w;
    if w.level <= 0.02 {
        return;
    }
    let lvl = if w.joined {
        w.level.max(w.river)
    } else {
        w.level
    };
    let (l, mut r) = shores(lvl.min(SILL - 0.001));
    if w.joined {
        r = river_banks(lvl, crate::background::span(&b.st).1).1;
    }
    let poly = water_poly(lvl, l, r);
    water(b, &poly, lvl);
    // shafts of light from the surface, slanting with the sun and narrowing as they go down
    for k in 0..3 {
        let x = l + (r - l) * (0.22 + 0.27 * k as f64) + 0.12 * (d.t * 0.4 + k as f64).sin();
        let len = (lvl * 0.65).min(2.6);
        let wid = 0.16 + 0.05 * (k as f64 * 1.3).sin();
        let a = [x, lvl - 0.05];
        let c = [x - 0.35 * len, lvl - len];
        if ground(c[0]) < c[1] {
            let col = mix3(WATER, [0.8, 0.93, 0.94], 0.12);
            b.fill(&[a, [a[0] + wid, a[1]], [c[0] + wid * 0.2, c[1]]], col);
        }
    }
}

/// Water painted on the cel: a brush's strokes, darker the deeper they lie under the surface at `lvl`.
fn water(b: &mut Brush, poly: &[[f64; 2]], lvl: f64) {
    b.wash(
        poly,
        |p, nudge| {
            let deep = ((lvl - p[1]) / 3.2).clamp(0.0, 1.0) as f32;
            mix3(
                WATER,
                WATER_DEEP,
                (deep + 0.12 * nudge as f32).clamp(0.0, 1.0),
            )
        },
        0.13,
        0x3A7E,
    );
}

pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The river in its channel beyond the saddle, running toward you out of the dunes.
fn river(b: &mut Brush, d: &Drawing) {
    let w = d.w;
    let (_, x1) = crate::background::span(&b.st);
    let lvl = w.river;
    // its water from where it meets the saddle's far side to the screen's edge
    let (l, r) = river_banks(lvl, x1);
    if r <= l {
        return;
    }
    let poly = water_poly(lvl, l, r);
    water(b, &poly, lvl);
    // its current: little curls carried along
    for k in 0..5 {
        let u = ((d.t * 0.12 + k as f64 * 0.21).fract() * (r - l)) + l;
        let y = lvl - 0.25 - 0.3 * (k % 3) as f64;
        if y > ground(u) + 0.1 {
            b.ink_col(
                &[[u, y], [u + 0.18, y + 0.05], [u + 0.3, y]],
                0.8,
                [0.85, 0.95, 0.95],
                0.9,
            );
        }
    }
}

/// The surface: an inked line with small waves across the lagoon (and the river), a light line under it.
fn surface(b: &mut Brush, d: &Drawing) {
    let w = d.w;
    let mut runs: Vec<Vec<[f64; 2]>> = Vec::new();
    if w.level > 0.02 {
        let lvl = if w.joined {
            w.level.max(w.river)
        } else {
            w.level
        };
        let (l, mut r) = shores(lvl.min(SILL - 0.001));
        if w.joined {
            r = river_banks(lvl, crate::background::span(&b.st).1).1;
        }
        runs.push(wave_line(l, r, lvl, d.t, w.wind));
    }
    if !w.joined {
        let lvl = w.river;
        let (l, r) = river_banks(lvl, crate::background::span(&b.st).1);
        runs.push(wave_line(l, r, lvl, d.t, w.wind));
    }
    for run in runs {
        if run.len() < 2 {
            continue;
        }
        let under: Vec<[f64; 2]> = run.iter().map(|p| [p[0], p[1] - 0.07]).collect();
        b.ink_col(&under, 1.3, [0.85, 0.95, 0.96], 1.0);
        b.ink(&run, 1.5);
    }
}

fn wave_line(l: f64, r: f64, lvl: f64, t: f64, wind: f64) -> Vec<[f64; 2]> {
    let n = ((r - l) / 0.12).ceil().clamp(2.0, 120.0) as usize;
    let amp = 0.025 + 0.05 * wind;
    (0..=n)
        .map(|i| {
            let x = l + (r - l) * i as f64 / n as f64;
            [x, lvl + amp * (x * 6.0 - t * 3.0).sin()]
        })
        .collect()
}

/// The resting eggs in the sand: small dark saddles (ephippia), one or two eggs showing in each, each its
/// own size and shape and lying its own way.
fn eggs(b: &mut Brush, l: &Lagoon) {
    for e in &l.eggs {
        egg(b, e.p, e.seed);
    }
}

pub fn egg(b: &mut Brush, p: [f64; 2], seed: u64) {
    let mut r = crate::sim::Rng::new(seed);
    let s = 0.04 + 0.035 * r.unit();
    let long = 1.25 + 0.6 * r.unit();
    let tilt = r.signed() * 0.7;
    // a saddle: one side rounder than the other, its back a little hollowed
    let bulge = 0.15 + 0.25 * r.unit();
    let (sn, cs) = tilt.sin_cos();
    let rot = |q: [f64; 2]| [p[0] + q[0] * cs - q[1] * sn, p[1] + q[0] * sn + q[1] * cs];
    let pts: Vec<[f64; 2]> = (0..12)
        .map(|k| {
            let a = k as f64 / 12.0 * std::f64::consts::TAU;
            let back = if a.sin() > 0.0 {
                1.0 - bulge * a.sin() * a.sin() * 0.6
            } else {
                1.0 + bulge * 0.3
            };
            rot([s * long * a.cos(), s * a.sin() * back])
        })
        .collect();
    let shade = 0.85 + 0.3 * r.unit() as f32;
    b.fill(&pts, [EGG[0] * shade, EGG[1] * shade, EGG[2] * shade]);
    b.ink_loop(&pts, 0.6 + 0.3 * r.unit());
    let er = s * b.st.s / b.st.ppp * (0.28 + 0.12 * r.unit());
    let two = r.unit() < 0.7;
    for side in [-1.0, 1.0] {
        if side > 0.0 && !two {
            continue;
        }
        let at = if two {
            side * (0.45 + 0.2 * r.unit())
        } else {
            0.1 * r.signed()
        };
        b.dot(rot([s * long * at, -s * 0.05]), er, [0.85, 0.7, 0.4], 1.0);
    }
}

/// The water fleas: a rounded shell, a big dark eye, and two branched antennae that row.
fn fleas(b: &mut Brush, l: &Lagoon) {
    for f in &l.fleas {
        let s = 0.25 * f.size;
        let p = f.p;
        // tipped forward a little, upside down when dead
        let tip = if f.dead > 0.0 {
            2.6
        } else {
            -0.35 + f.v[0] * 0.2
        };
        let rot = |q: [f64; 2]| -> [f64; 2] {
            let (sn, cs) = tip.sin_cos();
            [p[0] + q[0] * cs - q[1] * sn, p[1] + q[0] * sn + q[1] * cs]
        };
        let shell: Vec<[f64; 2]> = (0..14)
            .map(|k| {
                let a = k as f64 / 14.0 * std::f64::consts::TAU;
                // the shell's spine at the back
                let spine = if (a - 4.0).abs() < 0.3 { 0.35 } else { 0.0 };
                rot([s * (0.55 + spine) * a.cos(), s * 0.75 * a.sin() - s * 0.1])
            })
            .collect();
        let col = if f.dead > 0.0 { [0.7, 0.7, 0.68] } else { FLEA };
        b.fill(&shell, col);
        b.ink_loop(&shell, 0.9);
        // a cartoon's eye: white, inked round, its pupil looking the way it goes
        let er = s * b.st.s / b.st.ppp * 0.24;
        let eye = rot([s * 0.3, s * 0.42]);
        b.dot(eye, er * 1.25, INK, 1.0);
        b.dot(eye, er, [1.0, 1.0, 0.98], 1.0);
        let look = if f.v[0] < 0.0 { -0.3 } else { 0.3 };
        b.dot(
            [eye[0] + look * s * 0.3, eye[1] + 0.05 * s],
            er * 0.55,
            INK,
            1.0,
        );
        if f.dead > 0.0 {
            continue;
        }
        // the antennae: up and back at rest, swept down in a stroke
        let sweep = 0.2 + 1.1 * f.stroke;
        for side in [-1.0, 1.0] {
            let base = rot([s * 0.3, s * 0.55]);
            let a = 1.2 + side * 0.4 + sweep * 0.5;
            let mid = [
                base[0] + s * 0.9 * (a + tip).cos(),
                base[1] + s * 0.9 * (a + tip).sin(),
            ];
            b.ink(&[base, mid], 0.7);
            for k in [-0.35, 0.35] {
                let a2 = a + k - sweep * 0.3;
                b.ink(
                    &[
                        mid,
                        [
                            mid[0] + s * 0.55 * (a2 + tip).cos(),
                            mid[1] + s * 0.55 * (a2 + tip).sin(),
                        ],
                    ],
                    0.55,
                );
            }
        }
    }
}

/// A lambari-like silver fish of `len` (world), heading along `v`, its tail at phase `tail`; on its side and
/// still when stranded.
pub fn fish(b: &mut Brush, p: [f64; 2], v: [f64; 2], tail: f64, stranded: f64, len: f64) {
    let dir = if v[0] < 0.0 { -1.0 } else { 1.0 };
    let pitch = if stranded > 0.0 {
        0.0
    } else {
        (v[1] / v[0].abs().max(0.4)).clamp(-0.5, 0.5)
    };
    let wag = if stranded > 0.0 {
        0.0
    } else {
        (tail * std::f64::consts::TAU).sin() * 0.35
    };
    let at = |u: f64, y: f64| -> [f64; 2] {
        // u along the body from tail (-0.5) to nose (0.5), y across; the tail end swings
        let swing = wag * (0.5 - u).max(0.0).powi(2) * len;
        let x = u * len * dir;
        let yy = y * len + swing;
        [p[0] + x - yy * pitch * dir * 0.0, p[1] + yy + x * pitch]
    };
    let half = |u: f64| 0.19 * (1.0 - (2.0 * u).powi(2)).max(0.0).sqrt() * (1.0 - 0.3 * u);
    let mut body: Vec<[f64; 2]> = Vec::with_capacity(28);
    for k in 0..=12 {
        let u = -0.42 + 0.92 * k as f64 / 12.0;
        body.push(at(u, half(u)));
    }
    for k in (0..=12).rev() {
        let u = -0.42 + 0.92 * k as f64 / 12.0;
        body.push(at(u, -half(u) * 0.85));
    }
    let tail_fin = [
        at(-0.4, 0.0),
        at(-0.62, 0.16),
        at(-0.56, 0.0),
        at(-0.62, -0.16),
    ];
    let col = if stranded > 0.0 {
        [0.72, 0.72, 0.7]
    } else {
        SILVER
    };
    b.fill(&tail_fin, mix3(col, OLIVE, 0.25));
    b.ink_loop(&tail_fin, 0.8);
    b.fill(&body, col);
    // the back darker, and the lambari's two dark marks: one behind the gill, one at the tail
    let back: Vec<[f64; 2]> = (0..=10)
        .map(|k| {
            let u = -0.38 + 0.8 * k as f64 / 10.0;
            at(u, half(u) * 0.95)
        })
        .chain((0..=10).rev().map(|k| {
            let u = -0.38 + 0.8 * k as f64 / 10.0;
            at(u, half(u) * 0.35)
        }))
        .collect();
    b.fill(&back, mix3(col, OLIVE, 0.55));
    let r = len * b.st.s / b.st.ppp;
    b.dot(at(0.18, 0.04), r * 0.05, INK, 0.9);
    b.dot(at(-0.36, 0.0), r * 0.04, INK, 0.9);
    b.ink_loop(&body, 0.9);
    b.dot(at(0.34, 0.05), r * 0.05, INK, 1.0);
    b.dot(at(0.34, 0.05), r * 0.04, [1.0, 1.0, 0.98], 1.0);
    b.dot(at(0.355, 0.05), r * 0.022, INK, 1.0);
    if stranded > 0.0 {
        b.ink(&[at(0.3, 0.12), at(0.4, 0.02)], 0.6);
    }
}

/// The traíra: long, round-headed, olive with dark blotches, a big mouth; curled in its mud pocket asleep.
fn wolf(b: &mut Brush, d: &Drawing) {
    let t = &d.l.wolf;
    match t.state {
        Wolf::Asleep | Wolf::Digging(_) => {
            // its pocket in the damp mud: a darker hollow in the sand
            let c = crate::life::BURROW;
            let pocket: Vec<[f64; 2]> = (0..18)
                .map(|k| {
                    let a = k as f64 / 18.0 * std::f64::consts::TAU;
                    [c[0] + 0.1 + 0.88 * a.cos(), c[1] - 0.02 + 0.3 * a.sin()]
                })
                .collect();
            b.fill(&pocket, [0.27, 0.18, 0.12]);
            b.ink_loop(&pocket, 0.8);
            if let Wolf::Digging(u) = t.state {
                // the sand it throws up as it digs
                for k in 0..6 {
                    let a = k as f64 * 1.1 + t.tail;
                    b.dot(
                        [
                            t.p[0] + 0.4 * a.cos(),
                            t.p[1] + 0.5 + 0.3 * u * a.sin().abs(),
                        ],
                        1.8,
                        SAND_CUT,
                        1.0,
                    );
                }
                traira(b, t.p, [1.0, 0.8], t.tail, 0.0, 0.0, false);
            } else {
                // curled, its head toward its tail, its eye shut, breathing slowly; under water its
                // breath rises in a bubble now and then
                let breath = 0.02 * (d.t * 1.3).sin();
                traira(
                    b,
                    [t.p[0] + 0.1, t.p[1] - 0.08],
                    [1.0, 0.0],
                    0.0,
                    0.0,
                    0.1 + breath,
                    true,
                );
                let floor = ground(c[0] + 0.5);
                let top = d.w.water_at(c[0] + 0.5);
                if top > floor + 0.4 {
                    for i in 0..2 {
                        let u = (d.t * 0.3 + i as f64 * 0.5).fract();
                        let y = floor + (top - floor) * u;
                        let x = c[0] + 0.5 + 0.08 * (d.t * 3.0 + i as f64).sin();
                        let r = 1.6 + 2.2 * u;
                        b.dot([x, y], r + 0.8, INK, 1.0);
                        b.dot([x, y], r, [0.85, 0.92, 0.95], 1.0);
                    }
                }
            }
        }
        Wolf::Awake => traira(b, t.p, t.v, t.tail, t.jaw, 0.0, false),
    }
}

#[allow(clippy::too_many_arguments)] // where, which way, its tail, its jaw, its curl, its eye
fn traira(b: &mut Brush, p: [f64; 2], v: [f64; 2], tail: f64, jaw: f64, curl: f64, shut: bool) {
    let len = 1.45;
    let dir = if v[0] < 0.0 { -1.0 } else { 1.0 };
    let wag = (tail * std::f64::consts::TAU * 0.6).sin() * 0.22;
    // u along the body from the tail's root (-0.5) to the snout (0.5); y across, in body lengths
    let at = |u: f64, y: f64| -> [f64; 2] {
        let back = (0.5 - u).max(0.0);
        let bend = curl * back * back * 2.2 + wag * back * back;
        let x = u * len * dir - curl * back * back * len * dir * 0.6;
        [p[0] + x, p[1] + (y + bend) * len]
    };
    // a long round body, a big blunt head, a narrow root to the tail
    let half = |u: f64| -> f64 {
        let body = 0.045 + 0.075 * (1.0 - ((u - 0.12) / 0.62).powi(2)).max(0.0);
        if u > 0.4 {
            body * (1.0 - ((u - 0.4) / 0.1).powi(2)).max(0.0).sqrt().max(0.35)
        } else {
            body
        }
    };
    let us: Vec<f64> = (0..=20).map(|k| -0.46 + 0.96 * k as f64 / 20.0).collect();
    let mut body: Vec<[f64; 2]> = us.iter().map(|&u| at(u, half(u))).collect();
    // the mouth: the lower jaw drops when it lunges
    let gape = 0.09 * jaw;
    body.push(at(0.5, 0.0));
    for &u in us.iter().rev() {
        let drop = if u > 0.3 { gape * (u - 0.3) * 5.0 } else { 0.0 };
        body.push(at(u, -half(u) * 0.92 - drop));
    }
    // the fins: a rounded tail, a tall round dorsal mid-back, a small anal fin, a pectoral by the head
    let fan: Vec<[f64; 2]> = (0..=8)
        .map(|k| {
            let a = -1.1 + 2.2 * k as f64 / 8.0;
            at(-0.46 - 0.15 * a.cos(), 0.15 * a.sin())
        })
        .chain([at(-0.44, -0.03), at(-0.44, 0.03)])
        .collect();
    let dorsal: Vec<[f64; 2]> = (0..=8)
        .map(|k| {
            let u = -0.08 + 0.24 * k as f64 / 8.0;
            let h = half(u) + 0.09 * (std::f64::consts::PI * k as f64 / 8.0).sin().powf(0.6);
            at(u, h)
        })
        .collect();
    let anal = [
        at(-0.3, -half(-0.3) * 0.8),
        at(-0.24, -half(-0.24) - 0.07),
        at(-0.15, -half(-0.15) * 0.8),
    ];
    let pect = [at(0.27, -0.03), at(0.15, -0.09), at(0.2, -0.02)];
    let fin_col = mix3(OLIVE, INK, 0.35);
    for f in [&fan[..], &dorsal[..], &anal[..]] {
        b.fill(f, fin_col);
        b.ink_loop(f, 0.9);
    }
    b.fill(&body, OLIVE);
    // its pale belly
    let belly: Vec<[f64; 2]> = us
        .iter()
        .filter(|u| (-0.35..0.45).contains(*u))
        .map(|&u| at(u, -half(u) * 0.88))
        .chain(
            us.iter()
                .rev()
                .filter(|u| (-0.35..0.45).contains(*u))
                .map(|&u| at(u, -half(u) * 0.2)),
        )
        .collect();
    b.fill(&belly, [0.80, 0.76, 0.58]);
    // its markings: dark saddles over the back, and lines running back from the eye
    for k in 0..5 {
        let u = -0.32 + k as f64 * 0.15;
        let w = 0.035 + 0.01 * (k % 2) as f64;
        let saddle = [
            at(u - w, half(u - w) * 0.95),
            at(u + w, half(u + w) * 0.95),
            at(u + w * 0.4, -half(u) * 0.1),
            at(u - w * 0.6, -half(u) * 0.05),
        ];
        b.fill(&saddle, [0.24, 0.21, 0.12]);
    }
    for y in [0.0, -0.035] {
        b.ink_col(
            &[at(0.38, y + 0.01), at(0.28, y - 0.01), at(0.2, y - 0.025)],
            1.0,
            [0.24, 0.21, 0.12],
            1.0,
        );
    }
    b.fill(&pect, fin_col);
    b.ink_loop(&pect, 0.8);
    b.ink_loop(&body, 1.4);
    face(b, &at, jaw, shut);
}

/// The traíra's face: the mouth's line, the eye high on the head (a lid's curve asleep), the teeth when it gapes.
fn face(b: &mut Brush, at: &dyn Fn(f64, f64) -> [f64; 2], jaw: f64, shut: bool) {
    b.ink(&[at(0.5, -0.005), at(0.4, -0.02)], 1.0);
    let r = b.st.s / b.st.ppp;
    if shut {
        // a sleeper's eye: a lid's curve
        b.ink(&[at(0.40, 0.045), at(0.42, 0.035), at(0.445, 0.045)], 1.1);
    } else {
        b.dot(at(0.42, 0.04), r * 0.032, [0.92, 0.78, 0.32], 1.0);
        b.dot(at(0.425, 0.04), r * 0.018, INK, 1.0);
    }
    if jaw > 0.2 {
        for k in 0..5 {
            let u = 0.36 + k as f64 * 0.028;
            let q = at(u, -0.01);
            b.ink(&[q, [q[0], q[1] - 0.035]], 0.7);
        }
    }
}

fn ripples(b: &mut Brush, w: &Weather) {
    for r in &w.ripples {
        if r.on_water {
            let k = r.age / 1.1;
            let rx = 0.08 + 0.45 * k * r.big;
            let ry = rx * 0.18;
            let pts: Vec<[f64; 2]> = (0..=12)
                .map(|i| {
                    let a = std::f64::consts::PI * (1.0 + i as f64 / 12.0);
                    [r.x + rx * a.cos(), r.y - ry * a.sin() + 0.01]
                })
                .collect();
            b.ink_col(&pts, 0.8 * (1.0 - k), INK, (1.0 - k) as f32);
        } else {
            // a splash on the sand: a little crown
            for s in [-1.0, 0.0, 1.0] {
                b.ink(&[[r.x, r.y], [r.x + s * 0.06, r.y + 0.08]], 0.6);
            }
        }
    }
}

fn grains(b: &mut Brush, w: &Weather) {
    for g in &w.grains {
        let tail = [g.p[0] - g.v[0] * 0.05, g.p[1] - g.v[1] * 0.05];
        b.ink_col(
            &[tail, g.p],
            0.9,
            [0.85, 0.8, 0.7],
            (1.0 - g.age / 2.5) as f32,
        );
    }
}

fn rain(b: &mut Brush, w: &Weather) {
    for d in &w.drops {
        let tail = [d.p[0] - d.v[0] * 0.025, d.p[1] - d.v[1] * 0.025];
        b.ink_col(&[tail, d.p], 0.8, [0.45, 0.52, 0.62], 0.9);
    }
}

/// A rain cloud: puffs, white on top and grey beneath, inked round its outside.
fn cloud(b: &mut Brush, x: f64, y: f64, size: f64, rain: f64, seed: u64) {
    if size <= 0.05 {
        return;
    }
    // each cloud its own: how many puffs, how tall it heaps, how broad its belly, which side is higher
    let mut r = crate::sim::Rng::new(seed);
    let n = 4 + (r.unit() * 4.0) as usize;
    let heap = 0.7 + 0.6 * r.unit();
    let lean = r.signed() * 0.35;
    let broad = 0.65 + 0.3 * r.unit();
    let mut puffs: Vec<([f64; 2], f64)> = Vec::with_capacity(n);
    for k in 0..n {
        let u = (k as f64 + 0.3 * r.signed()) / (n - 1) as f64 - 0.5;
        let rad = size * (0.2 + 0.2 * r.unit()) * (1.0 - u.abs() * 0.9) * heap.sqrt();
        puffs.push((
            [
                x + u * size * 1.5 * broad,
                y + rad * 0.35
                    + size
                        * heap
                        * (0.2 * (1.0 - 2.0 * u.abs()) + 0.08 * r.signed() + lean * u * 0.3),
            ],
            rad.max(size * 0.08),
        ));
    }
    // each puff drawn round by hand: never a true circle, a little fuller here and flatter there
    let wob: Vec<[f64; 3]> = (0..n)
        .map(|_| [r.unit() * 6.3, r.unit() * 6.3, r.unit() * 6.3])
        .collect();
    let edge = |i: usize, a: f64| -> f64 {
        let w = wob[i];
        puffs[i].1
            * (1.0
                + 0.075 * (2.0 * a + w[0]).sin()
                + 0.05 * (3.0 * a + w[1]).sin()
                + 0.025 * (5.0 * a + w[2]).sin())
    };
    let dark = mix3(CLOUD, CLOUD_DARK, (0.3 + 0.7 * rain) as f32);
    // the grey belly beneath, the darker the more it rains, flat underneath, the white puffs over its top
    let bw = r.unit() * 6.3;
    let belly: Vec<[f64; 2]> = (0..28)
        .map(|k| {
            let a = k as f64 / 28.0 * std::f64::consts::TAU;
            let flat = if a.sin() < 0.0 { 0.55 } else { 1.0 };
            let lump = 1.0 + 0.06 * (3.0 * a + bw).sin();
            [
                x + size * 0.82 * broad * a.cos() * lump,
                y + size * 0.05 + size * (0.14 + 0.08 * heap) * a.sin() * flat * lump,
            ]
        })
        .collect();
    b.fill(&belly, dark);
    b.ink_loop(&belly, 1.1);
    for (i, (c, _)) in puffs.iter().enumerate() {
        let pts: Vec<[f64; 2]> = (0..48)
            .map(|k| {
                let a = k as f64 / 48.0 * std::f64::consts::TAU;
                let e = edge(i, a);
                [c[0] + e * a.cos(), c[1] + e * a.sin()]
            })
            .collect();
        b.fill(&pts, CLOUD);
    }
    // the outline: each puff's arc where no other covers it
    for (i, (c, _)) in puffs.iter().enumerate() {
        let mut run: Vec<[f64; 2]> = Vec::new();
        for k in 0..=64 {
            let a = k as f64 / 64.0 * std::f64::consts::TAU;
            let e = edge(i, a);
            let q = [c[0] + e * a.cos(), c[1] + e * a.sin()];
            let hidden = puffs.iter().enumerate().any(|(j, (o, _))| {
                let d = [q[0] - o[0], q[1] - o[1]];
                j != i && (d[0] * d[0] + d[1] * d[1]).sqrt() < edge(j, d[1].atan2(d[0])) - 0.01
            });
            if hidden {
                if run.len() > 1 {
                    b.ink(&run, 1.3);
                }
                run.clear();
            } else {
                run.push(q);
            }
        }
        if run.len() > 1 {
            b.ink(&run, 1.3);
        }
    }
}
