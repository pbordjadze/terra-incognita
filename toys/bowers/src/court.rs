//! The bower's cels: the court, a mat of straw before the avenue, and the avenue's two walls of sticks.
//!
//! The court is painted as a cel painter paints a large prop, in flat tones laid one over another from the
//! back of the cel: first the shadow it casts on the floor (the mat stands a few centimetres proud of the
//! litter), then the straw in its shade tone over the whole lumpy shape, the body tone over most of it
//! toward the light, and a pale patch where the sun falls fullest. Over the tones the straw itself is
//! drawn stem by stem, each with the thin shade it casts, laid as the male lays them, pointing back into
//! his avenue; a few dark twigs among them and stems straying over the rim, so the mat has no drawn edge
//! at all, only the shadow under it and its stems. The light comes from the top left of the screen, as on
//! the plate.

use crate::game::{Game, Rng};
use toy_kit::paint::Painter;
use toy_kit::seats::Seat;

pub type Rgba = [f32; 4];

const STICK: Rgba = [0.64, 0.54, 0.35, 1.0];
const STICK_DARK: Rgba = [0.38, 0.31, 0.20, 1.0];
const STICK_LINE: Rgba = [0.30, 0.22, 0.12, 1.0];
/// the court's tones: its cast shadow, the straw in shade, its body and where the sun falls
const CAST: Rgba = [0.05, 0.035, 0.01, 0.5];
const SHADE: Rgba = [0.50, 0.41, 0.22, 1.0];
const BODY: Rgba = [0.71, 0.61, 0.36, 1.0];
const SUN: Rgba = [0.79, 0.69, 0.43, 1.0];
/// the stems' colours: pale straw, golden, grey and weathered, and the brown of the old ones
const STEMS: [Rgba; 5] = [
    [0.88, 0.80, 0.54, 1.0],
    [0.80, 0.67, 0.38, 1.0],
    [0.70, 0.65, 0.50, 1.0],
    [0.92, 0.86, 0.64, 1.0],
    [0.60, 0.49, 0.28, 1.0],
];
const STEM_SHADE: Rgba = [0.25, 0.18, 0.07, 0.35];
/// where the light comes from, on the screen (a unit step toward it)
const TOWARD_SUN: [f32; 2] = [-0.53, -0.85];

/// Paints in screen pixels from a seat's own frame (points).
struct Brush<'a> {
    seat: &'a Seat,
    ppp: f64,
}

impl Brush<'_> {
    fn at(&self, q: [f64; 2]) -> [f32; 2] {
        let v = self.seat.to_screen(q);
        [(v[0] * self.ppp) as f32, (v[1] * self.ppp) as f32]
    }
}

fn shift(p: [f32; 2], d: [f32; 2], k: f32) -> [f32; 2] {
    [p[0] + d[0] * k, p[1] + d[1] * k]
}

/// The court's rim at angle `a`: how far out (1 an ellipse's), lumpy as a mat is, its own for each seat.
fn rim(a: f64, ph: [f64; 3]) -> f64 {
    1.0 + 0.09 * (2.0 * a + ph[0]).sin()
        + 0.07 * (3.0 * a + ph[1]).sin()
        + 0.04 * (5.0 * a + ph[2]).sin()
}

/// The court of seat `s`: its tones, then its straw and twigs.
pub fn court(p: &mut Painter, g: &Game, s: usize, ppp: f64) {
    let b = &g.bowers[s];
    let br = Brush { seat: &b.seat, ppp };
    let k = ppp as f32;
    let [cx, cy] = b.court;
    let [rx, ry] = b.reach;
    let mut r = Rng::new(0x5AA ^ s as u64);
    let ph = [r.unit() * 6.3, r.unit() * 6.3, r.unit() * 6.3];
    // a place on the mat: `u` across and `v` deep in -1..1 of its lumpy shape, `fill` of the way out
    let place = |u: f64, v: f64, fill: f64| -> [f64; 2] {
        let a = v.atan2(u);
        let m = rim(a, ph) * fill;
        [cx + u * rx * 0.92 * m, cy + v * ry * 0.86 * m]
    };
    // one tone: a broad stroke across the mat's middle and blobs round its rim, `inset` of the way out
    let tone = |p: &mut Painter, inset: f64, off: [f32; 2], soft: f32, col: Rgba| {
        let lobe = (ry * 0.34 * inset.sqrt()) as f32 * k;
        let body = (ry * 0.80 * inset) as f32 * k;
        let l = shift(br.at([cx - (rx - ry) * inset, cy]), off, k);
        let rr = shift(br.at([cx + (rx - ry) * inset, cy]), off, k);
        p.line(l, rr, body, soft, col);
        for n in 0..36 {
            let a = n as f64 / 36.0 * std::f64::consts::TAU;
            let c = place(
                a.cos(),
                a.sin(),
                inset * 0.96 - 0.3 * (lobe as f64 / k as f64) / ry,
            );
            p.disc(shift(br.at(c), off, k), lobe, soft, col);
        }
    };
    // its shadow on the floor, away from the sun; then the shade, the body toward the light, the sun patch
    let away = [-TOWARD_SUN[0], -TOWARD_SUN[1]];
    tone(p, 1.02, [away[0] * 5.0, away[1] * 5.0], 5.0 * k, CAST);
    tone(p, 1.0, [0.0, 0.0], 1.4 * k, SHADE);
    tone(
        p,
        0.95,
        [TOWARD_SUN[0] * 4.5, TOWARD_SUN[1] * 4.5],
        2.0 * k,
        BODY,
    );
    sun_patch(p, &br, place, k);
    straw(p, &br, b.bower, place, s, k);
}

/// Where the sun falls fullest on the mat: a pale, irregular patch toward the light, broken by the
/// canopy into two or three pools.
fn sun_patch(p: &mut Painter, br: &Brush, place: impl Fn(f64, f64, f64) -> [f64; 2], k: f32) {
    // which way is toward the sun in the seat's own frame
    let o = br.at([0.0, 0.0]);
    let x = br.at([1.0, 0.0]);
    let y = br.at([0.0, 1.0]);
    let dot = |q: [f32; 2]| (q[0] - o[0]) * TOWARD_SUN[0] + (q[1] - o[1]) * TOWARD_SUN[1];
    let (su, sv) = (dot(x).signum() as f64, dot(y).signum() as f64);
    for (u, v, f, rr) in [
        (0.35, 0.3, 0.75, 13.0),
        (0.05, 0.45, 0.6, 10.0),
        (0.55, -0.05, 0.7, 9.0),
    ] {
        let c = br.at(place(u * su, v * sv, f));
        p.disc(c, rr * k, 6.0 * k, SUN);
        let c2 = br.at(place((u - 0.18) * su, (v - 0.12) * sv, f));
        p.disc(c2, rr * 0.7 * k, 6.0 * k, SUN);
    }
}

/// The straw, stem by stem, each with its shade; a few dark twigs; stems straying over the rim.
fn straw(
    p: &mut Painter,
    br: &Brush,
    bower: [f64; 2],
    place: impl Fn(f64, f64, f64) -> [f64; 2],
    s: usize,
    k: f32,
) {
    let mut r = Rng::new(0x57A ^ s as u64);
    let mouth = [bower[0], bower[1] + 30.0];
    let shade = [-TOWARD_SUN[0] * 0.9 * k, -TOWARD_SUN[1] * 0.9 * k];
    let stem = |p: &mut Painter, c: [f64; 2], len: f64, wide: f32, col: Rgba, r: &mut Rng| {
        // laid every which way, a few more of them pointing back toward the avenue's mouth
        let toward = (c[1] - mouth[1]).atan2(c[0] - mouth[0]);
        let a = if r.unit() < 0.4 {
            toward + 0.4 * r.signed()
        } else {
            r.unit() * std::f64::consts::PI
        };
        let bend = 0.35 * r.signed();
        let d = [a.cos() * len * 0.5, a.sin() * len * 0.5];
        let e = [(a + bend).cos() * len * 0.5, (a + bend).sin() * len * 0.5];
        let (p0, p1, p2) = (
            br.at([c[0] - d[0], c[1] - d[1]]),
            br.at(c),
            br.at([c[0] + e[0], c[1] + e[1]]),
        );
        for (q0, q1) in [(p0, p1), (p1, p2)] {
            p.line(
                [q0[0] + shade[0], q0[1] + shade[1]],
                [q1[0] + shade[0], q1[1] + shade[1]],
                wide * 1.1,
                1.0 * k,
                STEM_SHADE,
            );
        }
        for (q0, q1) in [(p0, p1), (p1, p2)] {
            p.line(q0, q1, wide, 0.7 * k, col);
        }
    };
    for n in 0..220 {
        let (u, v) = unit_disc(&mut r);
        // most on the mat, the last ones straying over its rim
        let fill = if n >= 200 {
            1.0 + 0.08 * r.unit()
        } else {
            0.97
        };
        let c = place(u, v, fill);
        let len = 7.0 + 9.0 * r.unit();
        let col = STEMS[(r.unit() * 5.0) as usize % 5];
        stem(p, c, len, (0.45 + 0.3 * r.unit() as f32) * k, col, &mut r);
    }
    for _ in 0..6 {
        let (u, v) = unit_disc(&mut r);
        let c = place(u, v, 0.9);
        let len = 14.0 + 12.0 * r.unit();
        let wide = (0.9 + 0.4 * r.unit() as f32) * k;
        let col = if r.unit() < 0.5 { STICK_DARK } else { STICK };
        stem(p, c, len, wide, col, &mut r);
        // a side shoot
        let c2 = [c[0] + 4.0 * r.signed(), c[1] + 3.0 * r.signed()];
        stem(p, c2, len * 0.4, wide * 0.7, col, &mut r);
    }
}

/// A point evenly in the unit disc.
fn unit_disc(r: &mut Rng) -> (f64, f64) {
    let a = r.unit() * std::f64::consts::TAU;
    let d = r.unit().sqrt();
    (a.cos() * d, a.sin() * d)
}

/// The avenue's two walls, seen from its end as the player looks along it to the court: sticks pushed into
/// the floor in two parallel rows, curving in toward each other, the dark avenue between them; the far end
/// of each wall in its own shade behind the near, the inner faces painted.
pub fn walls(p: &mut Painter, g: &Game, s: usize, ppp: f64, ink: f32) {
    let b = &g.bowers[s];
    let seat = &b.seat;
    let px = |q: [f64; 2]| {
        let v = seat.to_screen(q);
        [(v[0] * ppp) as f32, (v[1] * ppp) as f32]
    };
    let k = ppp as f32;
    let [bx, by] = b.bower;
    let mut r = Rng::new(0xB0 ^ s as u64);
    p.line(
        px([bx - 26.0, by - 3.0]),
        px([bx + 26.0, by - 3.0]),
        10.0 * k,
        7.0 * k,
        crate::cels::SHADOW,
    );
    // the avenue seen down its length: dark, the court's straw showing at its far mouth
    p.line(
        px([bx, by]),
        px([bx, by + 34.0]),
        6.0 * k,
        3.0 * k,
        [0.13, 0.10, 0.07, 0.9],
    );
    p.disc(
        px([bx, by + 30.0]),
        3.5 * k,
        2.0 * k,
        [0.80, 0.70, 0.44, 0.8],
    );
    // far rows first, standing higher (further) and in shade
    for row in (0..4).rev() {
        let d = row as f64 / 3.0;
        let lift = 9.0 * d;
        let shade = 1.0 - 0.32 * d as f32;
        for side in [-1.0, 1.0] {
            for n in 0..10 {
                let u = n as f64 / 9.0;
                // a wall is a band of sticks from the avenue's edge outward
                let x0 = bx + side * (8.0 + 17.0 * u + 1.5 * r.signed()) * (1.0 - 0.1 * d);
                let tall = (64.0 - 20.0 * u + 7.0 * r.signed()) * (1.0 - 0.12 * d);
                let bend = -side * (6.0 + 5.0 * (1.0 - u) + 2.0 * r.signed());
                let a = px([x0, by + lift]);
                let m = px([x0 + bend * 0.35, by + lift + tall * 0.55]);
                let top = px([x0 + bend, by + lift + tall]);
                let c = match (n + row) % 4 {
                    1 => STICK_DARK,
                    3 => [0.74, 0.64, 0.44, 1.0],
                    _ => STICK,
                };
                let col = [c[0] * shade, c[1] * shade, c[2] * shade, 1.0];
                let wide = (1.0 + 0.6 * r.unit()) as f32 * k;
                p.line(a, m, wide + ink * k, 0.8, STICK_LINE);
                p.line(m, top, wide * 0.85 + ink * k, 0.8, STICK_LINE);
                p.line(a, m, wide, 0.8, col);
                p.line(m, top, wide * 0.85, 0.8, col);
                if u < 0.3 {
                    // the inner face, painted with chewed matter and saliva
                    p.line(a, m, wide * 0.6, 0.8, [0.27, 0.21, 0.16, 0.8]);
                }
            }
        }
    }
}
