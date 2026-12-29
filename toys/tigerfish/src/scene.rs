//! One drawing of the dam, in ink: the panel's ruled border, the far bank's sandstone koppies and a baobab,
//! the evening sun and the sky ruled over as it sets, the lake hatched darker with depth and the other
//! tigerfish cruising deep in it, the swallows, the tigerfish, its splashes, and the round's marks
//! (`marks.rs`). What the hand draws for each is here; `pen.rs` is the hand.

use crate::game::{Drop, Ripple, LENGTH};
use crate::marks::{self, Tally};
use crate::pen::Pen;
use std::f64::consts::TAU;

/// A swallow as the drawing shows it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bird {
    pub p: [f64; 2],
    pub dir: f64,
    /// wingbeat phase (turns), and how steeply it is climbing (-1..1)
    pub beat: f64,
    pub climb: f64,
}

/// Everything a drawing needs, taken from the hunt when the drawing is due.
#[derive(Clone, Default)]
pub struct Pose {
    pub birds: Vec<Bird>,
    pub fish: [f64; 2],
    pub angle: f64,
    pub airborne: bool,
    pub caught: bool,
    /// the fish's mouth open (0..1)
    pub gape: f64,
    pub drops: Vec<Drop>,
    pub ripples: Vec<Ripple>,
    /// this round's marks, the best's, and whether a round is being played
    pub score: u32,
    pub best: u32,
    /// the sun's height (0 on the hills, 1 high)
    pub sun: f64,
    /// a catch's burst: where, and how long ago (s)
    pub burst: Option<([f64; 2], f64)>,
    pub streak: u32,
    /// the fish's speed, for its speed lines (m/s)
    pub speed: f64,
    /// the catch's held beat: how long the fish hangs with its bird (s)
    pub hold: f64,
    /// a mark on its way to the tally: from where, and how far along (0..1)
    pub flier: Option<([f64; 2], f64)>,
    /// the jaws' snap on nothing: where, how long ago (s)
    pub snap: Option<([f64; 2], f64)>,
    /// the evening: 0 the sun high, 1 on the hills
    pub dusk: f64,
    /// no round running: the tally's marks are the last round's
    pub ghost: bool,
    /// the fish winded after a miss: how much of its rest is still to come (0..1)
    pub winded: f64,
    /// the film's clock (s), for what drifts: the clouds, the fish deep down
    pub t: f64,
}

/// The far bank's line: low bush-covered rises and a flat-topped sandstone koppie (m, x along the shore).
fn bank(x: f64) -> f64 {
    let rise = 0.16 + 0.06 * (x * 1.7 + 0.7).sin() + 0.03 * (x * 4.3 + 1.9).sin();
    // the koppie: a mesa with a cliff on each side, its top a little uneven
    let d = (x + 0.75).abs();
    let mesa = if d < 0.42 {
        0.52 + 0.02 * (x * 9.0).sin()
    } else if d < 0.5 {
        0.52 * (0.5 - d) / 0.08 + rise * (d - 0.42) / 0.08
    } else {
        0.0
    };
    rise.max(mesa)
}

pub fn draw(pen: &mut Pen, pose: &Pose) {
    let sh = pen.sheet;
    let m = sh.margin();
    // what lies inside the panel's border, in metres either side of the middle
    let half = sh.inner();
    let (w, h) = (sh.size[0], sh.size[1]);
    pen.rule_px([m, m], [w - m, m], 1.4);
    pen.rule_px([w - m, m], [w - m, h - m], 1.4);
    pen.rule_px([w - m, h - m], [m, h - m], 1.4);
    pen.rule_px([m, h - m], [m, m], 1.4);
    let tally = Tally::of(&sh);
    let top = sh.world([0.0, m])[1];
    evening(pen, pose, half, top);
    sun(pen, pose.sun, half);
    clouds(pen, half, pose.t);
    far_bank(pen, half);
    tally.draw(pen, pose.score, pose.best, pose.ghost);
    let bottom = sh.world([0.0, h - m])[1];
    // (the lake's close rows traced with a steadier hand: boiling as hard as the rest, they would flicker)
    let hand = pen.wobble;
    pen.wobble = 0.5;
    water(pen, pose, half, bottom);
    deep(pen, pose.t, half, bottom);
    pen.wobble = hand;
    for r in &pose.ripples {
        ripple(pen, r);
    }
    for b in &pose.birds {
        if b.p[0].abs() < half - 0.1 {
            swallow(pen, b, 1.0);
        }
    }
    if let Some((at, age)) = pose.burst {
        marks::star(pen, at, age, pose.hold, pose.streak);
    }
    fish(pen, pose);
    if pose.winded > 0.0 && !pose.airborne {
        bubbles(pen, pose);
    }
    if pose.caught && pose.airborne {
        held(pen, pose);
    }
    for d in &pose.drops {
        if d.p[0].abs() < half {
            drop(pen, d);
        }
    }
    if let Some((at, age)) = pose.snap {
        marks::snap(pen, at, age, pose.angle.cos().signum());
    }
    if let Some((from, u)) = pose.flier {
        marks::flier(pen, from, tally.spot(pose.score), u);
    }
}

/// The evening coming on as the cartoonist draws it: the sky ruled over with fine level lines from the top
/// down, closer and lower as the sun goes.
fn evening(pen: &mut Pen, pose: &Pose, half: f64, top: f64) {
    if pose.dusk < 0.05 {
        return;
    }
    let low = top - pose.dusk * (top - 1.5);
    let sun = sun_at(pose.sun, half);
    let gap = 12.0 - 4.0 * pose.dusk;
    pen.hatch([-half, low], [half, top], 0.0, gap, 0.45, &|p| {
        let broken = ((p[0] * 7.3 + p[1] * 31.0).sin() + (p[0] * 2.1 - p[1] * 13.0).sin()) > -1.1;
        let near_sun = (p[0] - sun[0]).hypot(p[1] - sun[1]) < 0.42;
        // thinning out downwards: the lowest rows only here and there
        let fade = (p[1] - low) / (top - low).max(0.1);
        broken && !near_sun && (fade > 0.35 || (p[0] * 5.0 + p[1] * 40.0).sin() > 0.3)
    });
}

/// Other tigerfish down in the deep water, cruising: shadows crosshatched over the lake's strokes.
fn deep(pen: &mut Pen, t: f64, half: f64, bottom: f64) {
    for (k, (y, rate, ph)) in [(-1.55, 0.11, 0.4), (-1.95, 0.08, 2.6), (-1.3, 0.06, 4.4)]
        .iter()
        .enumerate()
    {
        if *y < bottom + 0.15 {
            continue;
        }
        let a = t * rate + ph;
        let x = half * 0.75 * a.sin();
        let dir = a.cos().signum();
        let l = LENGTH * (0.8 - 0.1 * k as f64);
        let c = [x, *y + 0.03 * (t * 0.7 + ph).sin()];
        let inside = move |p: [f64; 2]| {
            let u = (p[0] - c[0]) * dir / l;
            let v = (p[1] - c[1]) / (l * 0.2);
            let body = u * u / 0.25 + v * v < 1.0;
            // the forked tail behind it
            let tail = u < -0.45 && u > -0.7 && v.abs() < (-0.45 - u) * 4.0 + 0.2;
            body || tail
        };
        pen.hatch(
            [c[0] - l, c[1] - l * 0.3],
            [c[0] + l, c[1] + l * 0.3],
            0.9,
            3.0,
            0.5,
            &inside,
        );
        pen.hatch(
            [c[0] - l, c[1] - l * 0.3],
            [c[0] + l, c[1] + l * 0.3],
            2.3,
            3.5,
            0.45,
            &inside,
        );
    }
}

/// The sun's radius, and its centre for its height (0 on the hills, 1 high; m). It sets between the koppie
/// and the baobab, behind neither, and at the end of the round it is going down behind the far bank, only
/// its top showing.
const SUN_R: f64 = 0.2;
fn sun_at(sun: f64, half: f64) -> [f64; 2] {
    let x = half * 0.18;
    [x, bank(x) + 0.08 - SUN_R + sun * 2.1]
}

fn sun(pen: &mut Pen, sun: f64, half: f64) {
    let c = sun_at(sun, half);
    let r = SUN_R;
    // its disc traced round, and what the bank hides of it not drawn: the hills stand in front
    let n = 40;
    let mut run: Vec<[f64; 2]> = Vec::with_capacity(n + 1);
    for k in 0..=n {
        let a = 0.3 + k as f64 / n as f64 * TAU * 1.04;
        let p = [c[0] + r * a.cos(), c[1] + r * a.sin()];
        if p[1] > bank(p[0]) + 0.012 {
            run.push(p);
        } else {
            if run.len() > 1 {
                pen.nib(&run, 1.2);
            }
            run.clear();
        }
    }
    if run.len() > 1 {
        pen.nib(&run, 1.2);
    }
    // rays, the cartoonist's dashes
    let n = 14;
    for k in 0..n {
        let a = k as f64 / n as f64 * TAU + 0.13;
        let (r0, r1) = (r + 0.06, r + 0.14 + 0.07 * ((k % 2) as f64));
        let p0 = [c[0] + a.cos() * r0, c[1] + a.sin() * r0];
        let p1 = [c[0] + a.cos() * r1, c[1] + a.sin() * r1];
        if p0[1] > bank(p0[0]) + 0.04 && p1[1] > bank(p1[0]) + 0.02 {
            pen.line(p0, p1, 0.9);
        }
    }
}

/// Two fair-weather cumulus, as a cartoonist inks them: a scalloped top over a flat base, solid (paper
/// laid over what is behind, so a cloud hides the sun and the cloud behind it), the belly shaded with a
/// few level strokes and a curl where two heaps meet.
fn clouds(pen: &mut Pen, half: f64, t: f64) {
    // drifting along the sky on the evening's breeze, off one side and in at the other; the far one first
    let span = 2.0 * half + 1.6;
    let along = |x0: f64, rate: f64| (x0 + t * rate + half + 0.8).rem_euclid(span) - half - 0.8;
    for (cx, cy, wd) in [
        (along(half * 0.5, 0.05), 2.75, 0.48),
        (along(-half * 0.2, 0.08), 1.95, 0.62),
    ] {
        cloud(pen, [cx, cy], wd, half);
    }
}

fn cloud(pen: &mut Pen, c: [f64; 2], wd: f64, half: f64) {
    // its heaps: centres along the base and radii, the middle ones biggest
    let heaps: [(f64, f64); 5] = [
        (-0.8, 0.2),
        (-0.42, 0.33),
        (0.0, 0.42),
        (0.4, 0.3),
        (0.78, 0.19),
    ];
    let top = |x: f64| -> f64 {
        heaps.iter().fold(0.0f64, |m, &(u, r)| {
            let (hx, r) = (c[0] + u * wd, r * wd);
            let d = (x - hx) / r;
            if d.abs() < 1.0 {
                m.max(r * 0.35 + r * 0.9 * (1.0 - d * d).sqrt())
            } else {
                m
            }
        })
    };
    let (x0, x1) = (c[0] - wd * 1.0, c[0] + wd * 0.97);
    let (a, b) = (x0.max(-half), x1.min(half));
    if b < a + 0.05 {
        return;
    }
    let n = 40;
    let line: Vec<[f64; 2]> = (0..=n)
        .map(|k| {
            let x = a + (b - a) * k as f64 / n as f64;
            [x, c[1] + top(x).max(0.02)]
        })
        .collect();
    let mut poly = line.clone();
    poly.push([b, c[1]]);
    poly.push([a, c[1]]);
    pen.paper(&poly);
    pen.nib(&line, 1.1);
    pen.line([a, c[1]], [b, c[1]], 0.8);
    // the belly in shade: level strokes along the bottom, shorter as they go up
    for (k, f) in [0.06, 0.13, 0.2].iter().enumerate() {
        let y = c[1] + wd * f;
        let inset = wd * (0.15 + 0.22 * k as f64);
        let (mut l, mut r) = ((x0 + inset).max(a), (x1 - inset * 1.3).min(b));
        // kept inside the outline
        let rise = y - c[1] + 0.015;
        while l < r && top(l) < rise {
            l += 0.01;
        }
        while r > l && top(r) < rise {
            r -= 0.01;
        }
        if r > l + 0.04 {
            pen.line([l, y], [r, y], 0.5);
        }
    }
    // a curl where two heaps meet
    for &(u, r) in &heaps[1..4] {
        let x = c[0] + (u - 0.18) * wd;
        if x > a && x < b {
            let y = c[1] + top(x) - r * wd * 0.35;
            pen.arc([x, y], [r * wd * 0.3, r * wd * 0.28], 0.4, 0.38, 0.6);
        }
    }
}

fn far_bank(pen: &mut Pen, half: f64) {
    let n = 70;
    let pts: Vec<[f64; 2]> = (0..=n)
        .map(|k| {
            let x = -half + 2.0 * half * k as f64 / n as f64;
            [x, bank(x)]
        })
        .collect();
    pen.nib(&pts, 1.0);
    // the koppie's face: hatched on the side away from the sun, its ledges ruled across
    pen.hatch([-1.3, 0.0], [-0.3, 0.6], 1.15, 4.5, 0.6, &|p| {
        p[1] < bank(p[0]) - 0.02 && p[1] > 0.03 && p[0] < -0.62
    });
    for y in [0.22, 0.38] {
        pen.line([-1.2, y], [-0.36, y + 0.01], 0.5);
    }
    // the bush along the foot of the bank: a scalloped dark line
    let mut x = -half;
    let mut k = 0;
    while x < half {
        let w = 0.05 + 0.03 * ((k * 7) % 3) as f64;
        let y = 0.0;
        pen.arc(
            [x + w, y + 0.02],
            [w, 0.035 + 0.02 * ((k % 2) as f64)],
            0.0,
            0.5,
            0.8,
        );
        x += 2.0 * w;
        k += 1;
    }
    baobab(pen, [half * 0.55, bank(half * 0.55) - 0.03]);
}

/// A baobab on the bank: the great swollen trunk and its crown of bare, root-like branches.
fn baobab(pen: &mut Pen, foot: [f64; 2]) {
    let (x, y) = (foot[0], foot[1]);
    let (wb, wt, ht) = (0.11, 0.07, 0.34);
    let trunk = [
        [x - wb, y],
        [x - wb * 1.05, y + ht * 0.3],
        [x - wt, y + ht],
        [x + wt, y + ht],
        [x + wb * 1.08, y + ht * 0.35],
        [x + wb, y],
    ];
    pen.nib(
        &[trunk[0], trunk[1], trunk[2], trunk[3], trunk[4], trunk[5]],
        1.2,
    );
    // its bark's folds, and the shade on the side away from the sun
    pen.hatch([x - wb, y], [x + wb, y + ht], 1.45, 3.0, 0.5, &|p| {
        p[0] < x - 0.02 && (p[0] - x).abs() < wb - 0.01 - (p[1] - y) * 0.1 && p[1] < y + ht
    });
    let top = [x, y + ht];
    for (a, l) in [
        (0.5, 0.26),
        (0.95, 0.3),
        (1.45, 0.28),
        (1.95, 0.3),
        (2.5, 0.25),
    ] {
        let e = [top[0] + f64::cos(a) * l, top[1] + f64::sin(a) * l * 0.7];
        let mid = [
            top[0] + f64::cos(a) * l * 0.5,
            top[1] + f64::sin(a) * l * 0.3 + 0.03,
        ];
        pen.nib(&[[top[0] + f64::cos(a) * 0.04, top[1]], mid, e], 1.6);
        for s in [-0.6, 0.5] {
            let f = [e[0] + f64::cos(a + s) * 0.08, e[1] + f64::sin(a + s) * 0.08];
            pen.line(e, f, 0.8);
        }
    }
}

/// The lake: its surface a line, broken where the light lies on it, and below it rows of short freehand
/// strokes, closer as it deepens; nothing over the fish, so it stands white in the dark water.
fn water(pen: &mut Pen, pose: &Pose, half: f64, bottom: f64) {
    let n = 40;
    let mut pts = Vec::with_capacity(n + 1);
    for k in 0..=n {
        let x = -half + 2.0 * half * k as f64 / n as f64;
        pts.push([x, 0.01 * (x * 11.0).sin()]);
        if k % 9 == 8 {
            pen.nib(&pts, 1.3);
            pts.clear();
        }
    }
    pen.nib(&pts, 1.3);
    let fish = pose.fish;
    let a = pose.angle;
    let glade = 0.35 * pose.dusk * pose.dusk;
    let sx = half * 0.18;
    let clear = |p: [f64; 2]| {
        if glade > 0.01 {
            // the low sun's path on the water, left as paper, breaking up as it comes nearer
            let w = glade * (0.25 + 0.6 * -p[1]);
            let wob = 0.06 * (p[1] * 41.0).sin();
            if (p[0] - sx - wob).abs() < w && (p[1] * 57.0).sin() > -0.4 {
                return false;
            }
        }
        let d = [p[0] - fish[0], p[1] - fish[1]];
        let u = d[0] * a.cos() + d[1] * a.sin();
        let v = -d[0] * a.sin() + d[1] * a.cos();
        (u / (LENGTH * 0.7)).powi(2) + (v / (LENGTH * 0.24)).powi(2) > 1.0
    };
    let ppp = pen.sheet.ppp;
    // the rows' breaks traced from the same master each drawing (only the hand's wobble is new), so the
    // lake's texture shimmers rather than jumps
    let mut lay = crate::rng::Rng::new(0x5C40DA);
    let s = pen.sheet.s;
    let mut y = -0.06;
    let mut row = 0u32;
    while y > bottom + 0.02 {
        // the rows close up with depth: the gaps are the light
        let depth = -y;
        let gap = (11.0 - 5.0 * (depth / 1.6).min(1.0)) * ppp / s;
        let mut x = -half + lay.unit() * 0.1;
        while x < half {
            let len = (0.06 + 0.3 * lay.unit()) * (1.0 + depth);
            let e = (x + len).min(half);
            let skip = 0.03 + 0.12 * lay.unit() * (1.0 - (depth / 1.4).min(0.9));
            // a stroke broken where it would cross the fish
            let mut start: Option<f64> = None;
            let mut u = x;
            while u <= e {
                let ok = clear([u, y]);
                match (start, ok) {
                    (None, true) => start = Some(u),
                    (Some(s0), false) => {
                        pen.line([s0, y], [u, y], 0.55);
                        start = None;
                    }
                    _ => {}
                }
                u += 0.02;
            }
            if let Some(s0) = start {
                let tilt = 0.004 * lay.signed();
                pen.line([s0, y], [e, y + tilt], 0.55);
            }
            x = e + skip;
        }
        y -= gap;
        row += 1;
        if row > 400 {
            break;
        }
    }
}

fn ripple(pen: &mut Pen, r: &Ripple) {
    let k = r.age / 1.6;
    if r.rings {
        // a belly flop: rings spreading flat on the surface, seen from the bank
        for j in 0..3 {
            let u = k - j as f64 * 0.12;
            if u > 0.0 {
                let rx = (0.1 + 0.55 * u) * r.size;
                pen.arc(
                    [r.x, -0.02],
                    [rx, rx * 0.1],
                    0.0,
                    1.0,
                    0.9 * (1.0 - u).max(0.3),
                );
            }
        }
    }
    let w = (0.08 + 0.5 * k) * r.size;
    let hgt = 0.04 * r.size * (1.0 - k);
    for j in 0..2 {
        let o = j as f64 * 0.12 * r.size;
        let ww = w + o;
        pen.nib(
            &[
                [r.x - ww - 0.05, 0.0],
                [r.x - ww * 0.5, hgt * 0.6],
                [r.x - ww * 0.15, 0.0],
            ],
            0.7,
        );
        pen.nib(
            &[
                [r.x + ww * 0.15, 0.0],
                [r.x + ww * 0.5, hgt * 0.6],
                [r.x + ww + 0.05, 0.0],
            ],
            0.7,
        );
    }
    // a big one throws up a crown of water first: a fan of sheets curling outward, then falling
    if r.size > 0.55 && r.age < 0.5 {
        let u = r.age / 0.5;
        let up = (u * std::f64::consts::PI).sin() * 0.32 * r.size;
        for i in 0..7 {
            let f = (i as f64 - 3.0) / 3.0;
            let base = [r.x + f * 0.09 * r.size, 0.0];
            let lean = f * (0.12 + 0.2 * u) * r.size;
            let tip = [base[0] + lean, up * (1.0 - 0.35 * f.abs())];
            let mid = [base[0] + lean * 0.3, tip[1] * 0.6];
            pen.nib(
                &[base, mid, tip, [tip[0] + lean * 0.25, tip[1] - 0.03]],
                1.1,
            );
        }
    }
}

fn drop(pen: &mut Pen, d: &Drop) {
    if d.age < 0.0 {
        // a feather, drifting: a little curl
        let p = d.p;
        pen.nib(
            &[
                [p[0] - 0.03, p[1] + 0.01],
                [p[0], p[1] - 0.01],
                [p[0] + 0.03, p[1] + 0.015],
            ],
            0.8,
        );
        return;
    }
    let v = d.v;
    let sp = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-3);
    // a drop of water: a teardrop drawn in outline, its round head leading and paper inside (a solid black
    // one reads as a fly)
    let l = (0.035 + 0.015 * sp).min(0.08);
    let (ux, uy) = (v[0] / sp, v[1] / sp);
    let r = 0.016;
    let tail = [d.p[0] - ux * l, d.p[1] - uy * l];
    let side = |s: f64| [d.p[0] - uy * r * s, d.p[1] + ux * r * s];
    let head = [d.p[0] + ux * r, d.p[1] + uy * r];
    pen.nib(&[tail, side(1.0), head, side(-1.0), tail], 0.55);
}

/// A barn swallow from the side: the steel-blue back and wings inked solid, the white belly left as paper,
/// the rufous throat dark (the period's film saw red as black), the long forked tail.
fn swallow(pen: &mut Pen, b: &Bird, size: f64) {
    let s = 0.14 * size;
    let d = b.dir;
    let tilt = b.climb * 0.45;
    let at = |u: f64, v: f64| {
        let (c, sn) = (tilt.cos(), tilt.sin());
        let x = u * c - v * sn;
        let y = u * sn + v * c;
        [b.p[0] + d * x * s, b.p[1] + y * s]
    };
    // the white belly kept clean of the bank behind; the back and crown, solid; the belly an outline
    pen.paper(&[
        at(1.0, 0.0),
        at(0.6, -0.24),
        at(-0.6, -0.14),
        at(-0.85, 0.03),
        at(0.2, 0.2),
    ]);
    pen.fill(&[
        at(1.0, 0.02),
        at(0.8, 0.2),
        at(0.3, 0.24),
        at(-0.5, 0.14),
        at(-0.8, 0.04),
        at(0.2, 0.02),
    ]);
    pen.nib(
        &[
            at(1.02, 0.0),
            at(0.7, -0.2),
            at(0.0, -0.24),
            at(-0.6, -0.1),
            at(-0.85, 0.02),
        ],
        0.9,
    );
    pen.fill(&[at(0.98, -0.02), at(0.62, -0.17), at(0.55, -0.02)]);
    // the tail's streamers, forked
    pen.nib(&[at(-0.8, 0.05), at(-1.5, 0.12), at(-2.3, 0.22)], 0.9);
    pen.nib(&[at(-0.8, 0.0), at(-1.5, -0.08), at(-2.2, -0.16)], 0.9);
    // the wing: a long swept crescent, four drawings a beat (up, back, down, through)
    let tip = match (b.beat.fract() * 4.0).floor() as i32 {
        0 => [-0.5, 1.9],
        1 => [-1.6, 0.5],
        2 => [-0.6, -1.5],
        _ => [-1.5, -0.2],
    };
    let mid = [0.15 + tip[0] * 0.35, 0.12 + tip[1] * 0.5];
    let back = [-0.2 + tip[0] * 0.45, 0.06 + tip[1] * 0.38];
    pen.fill(&[
        at(0.4, 0.12),
        at(mid[0] + 0.1, mid[1]),
        at(tip[0], tip[1]),
        at(back[0], back[1]),
        at(-0.15, 0.08),
    ]);
}

/// The swallow in the fish's jaws, wings flailing, drawn a size up so it reads at a glance (the
/// cartoonist's licence: the thing that matters is drawn big).
fn held(pen: &mut Pen, pose: &Pose) {
    let a = pose.angle;
    // held across the middle, its body out ahead of the jaws, not hidden in them
    let m = [
        pose.fish[0] + a.cos() * 0.62 * LENGTH,
        pose.fish[1] + a.sin() * 0.62 * LENGTH - 0.02,
    ];
    // the wings flung up and down in turn, eight times a second: its widest shapes
    let up = (pose.t * 8.0).fract() < 0.5;
    swallow(
        pen,
        &Bird {
            p: m,
            dir: a.cos().signum(),
            beat: if up { 0.1 } else { 0.6 },
            climb: -0.35,
        },
        1.45,
    );
}

/// A winded fish blowing bubbles as it gets its wind back at its lie: a string of rings rising from its
/// gills, fewer as the rest runs out, so the reader sees it isn't ready.
fn bubbles(pen: &mut Pen, pose: &Pose) {
    let gill = [pose.fish[0] + 0.12 * pose.angle.cos(), pose.fish[1] + 0.06];
    let n = (1.0 + 4.0 * pose.winded).round() as usize;
    for k in 0..n {
        // each bubble's own clock, rising from the gill to the surface and starting again
        let u = (pose.t * 1.3 + k as f64 * 0.23).fract();
        let y = gill[1] + u * (-gill[1] - 0.04);
        if y > -0.04 {
            continue;
        }
        let x = gill[0] + 0.035 * (pose.t * 5.0 + k as f64 * 1.7).sin() * u;
        let r = 0.018 + 0.02 * u;
        pen.arc([x, y], [r, r], 0.0, 1.0, 0.8);
    }
}

/// The tigerfish: long and silver, its thin black stripes, the red forked tail (red is black on the
/// period's film), and its teeth.
fn fish(pen: &mut Pen, pose: &Pose) {
    let p = pose.fish;
    let a = pose.angle;
    let mirror = if a.cos() < 0.0 { -1.0 } else { 1.0 };
    let l = LENGTH;
    let at = move |u: f64, v: f64| {
        let v = v * mirror;
        [
            p[0] + (u * a.cos() - v * a.sin()) * l,
            p[1] + (u * a.sin() + v * a.cos()) * l,
        ]
    };
    let gape = pose.gape;
    // the paper behind it left clean: nothing drawn behind the fish shows through
    let body: Vec<[f64; 2]> = (0..=16)
        .map(|k| {
            let a = k as f64 / 16.0 * TAU;
            at(0.47 * a.cos(), 0.125 * a.sin())
        })
        .collect();
    pen.paper(&body);
    // the outline: the back, the head, the jaw open as it strikes, the belly
    let top: Vec<[f64; 2]> = (0..=10)
        .map(|k| {
            let u = -0.42 + 0.84 * k as f64 / 10.0;
            let t = (1.0 - (u / 0.46).powi(2)).max(0.0).sqrt();
            at(u, 0.12 * t + 0.01)
        })
        .collect();
    pen.nib(&top, 1.3);
    let snout = at(0.44, 0.02 + 0.03 * gape);
    let jaw = at(0.42, -0.03 - 0.07 * gape);
    let corner = at(0.3, -0.01);
    pen.nib(&[top[top.len() - 1], snout, corner], 1.2);
    pen.nib(&[corner, jaw], 1.2);
    let belly: Vec<[f64; 2]> = (0..=10)
        .map(|k| {
            let u = 0.36 - 0.78 * k as f64 / 10.0;
            let t = (1.0 - (u / 0.46).powi(2)).max(0.0).sqrt();
            at(u, -0.1 * t - 0.01)
        })
        .collect();
    pen.nib(&[jaw, belly[0]], 1.1);
    pen.nib(&belly, 1.2);
    // the teeth: conical, a row on each jaw
    for k in 0..4 {
        let u = 0.33 + k as f64 * 0.028;
        pen.line(
            at(u, 0.0 + 0.03 * gape * (u - 0.3) / 0.14),
            at(u + 0.008, -0.025),
            0.7,
        );
        pen.line(
            at(u, -0.02 - 0.06 * gape * (u - 0.3) / 0.14),
            at(u + 0.008, 0.005),
            0.7,
        );
    }
    pen.fill(&[
        at(0.27, 0.045),
        at(0.29, 0.06),
        at(0.31, 0.045),
        at(0.29, 0.03),
    ]);
    // the stripes: thin, black, along the flank
    for (k, v) in [0.065, 0.035, 0.005, -0.025, -0.055].iter().enumerate() {
        let u0 = -0.34 + 0.02 * k as f64;
        let u1 = 0.2 - 0.03 * (k as f64 - 2.0).abs();
        pen.nib(
            &[at(u0, v * 0.9), at((u0 + u1) * 0.5, *v), at(u1, v * 0.95)],
            0.6,
        );
    }
    // the gill's arc, the dorsal and the adipose fin
    pen.nib(&[at(0.22, 0.08), at(0.2, 0.0), at(0.22, -0.07)], 0.9);
    pen.fill(&[at(0.02, 0.12), at(-0.04, 0.24), at(-0.12, 0.11)]);
    pen.fill(&[at(-0.26, 0.08), at(-0.3, 0.12), at(-0.33, 0.065)]);
    // the forked tail, solid
    let sw = if pose.airborne {
        0.0
    } else {
        0.04 * (pose.fish[0] * 6.0).sin()
    };
    pen.fill(&[
        at(-0.42, 0.02),
        at(-0.62, 0.2 + sw),
        at(-0.55, 0.02),
        at(-0.62, -0.17 + sw),
        at(-0.42, -0.02),
    ]);
    if pose.airborne && pose.speed > 1.5 {
        // speed lines behind it, the cartoonist's
        for k in 0..3 {
            let v = (k as f64 - 1.0) * 0.08;
            let n = 0.15 + 0.08 * pose.speed.min(5.0);
            pen.line(at(-0.65, v), at(-0.65 - n, v), 0.6);
        }
    }
}
