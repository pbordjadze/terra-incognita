//! One drawing on the light box: the night round the stage on the cliff at Uluwatu, the floor, the lamp and
//! its fire at the centre, the table's passages held as three oil lamps round it (one tally for the whole
//! table: the kecak is played together), the circle's two rows of men, and for each seat its strip: coloured
//! plastic once someone sits there, only pencilled till then, with its own three counts drawn as rings of one
//! size and the pulse's disc, filled in the player's colour, sliding along under them. A count called true
//! fills and bursts in the player's colour; a count missed stays hollow, smudged. Each drawing is made whole
//! from the chant as it stands (`State`), as each sheet was drawn whole over the one before.

use crate::game::{Ring, HELD, MEN, SEATS};
use crate::hand::{Figure, Hand, FLAME, HEART, SEAT};
use crate::men::{man, Pose};
use std::f64::consts::TAU;

/// Who keeps a part now, as the drawing shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kept {
    /// the circle chants it: inked, uncoloured
    #[default]
    Circle,
    /// a person: their men on their colour
    Person,
    /// nobody: left in pencil
    Quiet,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Part {
    pub kept: Kept,
    /// its own counts of the cycle
    pub counts: [bool; MEN],
    pub men: [f64; MEN],
    pub hits: [f64; MEN],
    pub gaps: [f64; MEN],
    pub clashes: [f64; MEN],
    /// someone has sat at this seat this match: its strip is coloured
    pub sat: bool,
    /// the part's arms (the back row's), and the fire's answer toward it
    pub lift: f64,
    pub answer: f64,
}

/// What one drawing shows.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub parts: [Part; SEATS],
    /// the pulse (fractional), so the ring on the counts slides between them
    pub pos: f64,
    /// the fire (0..1, 1 the top; past it at the end of a held passage) and the most it reached this
    /// passage
    pub fire: f64,
    pub peak: f64,
    pub sway: f64,
    /// the end of a passage: everyone's arms (0..1), then lying back (0..1)
    pub all_up: f64,
    pub back: f64,
    /// passages held in a row, and how new the last flame is (1 just drawn .. 0)
    pub held: u32,
    pub fresh: f64,
    /// the match's end held (all three): every lamp blazing, and how far into its triumph (0..1)
    pub won: bool,
    pub glory: f64,
    pub picture: u64,
}

/// The rows: the back row's place (a fraction of the ring) and its men a seat; the counts' row.
const BACK_ROW: f64 = 0.74;
const BACK_MEN: usize = 4;
/// The table's three lamps round the fire (a fraction of the fire's top), and their angles.
const LAMPS: f64 = 1.12;
const LAMP_AT: [f64; HELD as usize] = [0.25 * TAU, 0.25 * TAU + TAU / 3.0, 0.25 * TAU - TAU / 3.0];

/// The size of a front-row man (points): the shortest gap between two of them, a little more.
fn man_size(ring: &Ring) -> f64 {
    let mut gap = f64::INFINITY;
    for i in 0..SEATS {
        let (a, b) = (ring.at(ring.man(i, 0), 1.0), ring.at(ring.man(i, 1), 1.0));
        gap = gap.min((a[0] - b[0]).hypot(a[1] - b[1]));
    }
    (gap * 2.05).clamp(14.0, 140.0)
}

/// The direction to the centre from `p`.
fn inward(ring: &Ring, p: [f64; 2]) -> [f64; 2] {
    let d = [ring.centre[0] - p[0], ring.centre[1] - p[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    [d[0] / l, d[1] / l]
}

/// The radius of the fire's top (points).
fn top(ring: &Ring) -> f64 {
    0.5 * ring.axes[0].min(ring.axes[1])
}

/// The night round the stage, the floor's edge and the sea under the cliff.
fn ground(h: &mut Hand, ring: &Ring, size: [f64; 2]) {
    // the dark brushed in round the stage, heavier the further out
    for (k, &(s, dark)) in [(1.42, 0.2), (1.72, 0.28), (2.1, 0.34), (2.6, 0.4)]
        .iter()
        .enumerate()
    {
        let n = 40;
        let w = 0.2 * ring.axes[0].min(ring.axes[1]) * (1.0 + 0.5 * k as f64);
        for j in 0..n {
            let a0 = TAU * (j as f64 + 0.2 * h.rng.signed()) / n as f64;
            let a1 = a0 + TAU / n as f64 * 1.1;
            let (p, q) = (ring.at(a0, s), ring.at(a1, s));
            h.tone(p, q, w, dark);
        }
    }
    // the floor's edge, and a ring worn round the lamp
    let c = ring.centre;
    h.stray = 0.9;
    for (s, w, d) in [(1.33, 0.9, 0.8), (0.55, 0.5, 0.35)] {
        h.ring(c, [ring.axes[0] * s, ring.axes[1] * s], w, d, 0);
    }
    // the sea under the cliff, to the west (the top): short waves drawn as two strokes each
    let edge = ring.centre[1] - ring.axes[1] * 1.45;
    let n = ((size[0] / 34.0) as usize).clamp(6, 60);
    for k in 0..n * 3 {
        let row = (k / n) as f64;
        let x = (k % n) as f64 / n as f64 * size[0] + 14.0 * h.rng.signed() + row * 9.0;
        let y = edge - 18.0 - row * 26.0 + 5.0 * h.rng.signed();
        if y < 4.0 {
            continue;
        }
        let w = 7.0 + 3.0 * h.rng.unit();
        h.ink([x - w, y + 2.0], [x, y - 1.5], 0.6, 0.8);
        h.ink([x, y - 1.5], [x + w, y + 2.0], 0.6, 0.8);
    }
}

/// The lamp at the centre and its fire, as tall as the chant has made it; round it the fire's top drawn
/// dashed, and a ring where it reached this passage.
fn fire(h: &mut Hand, ring: &Ring, s: &State) {
    let c = ring.centre;
    let top = top(ring);
    let base = top * 0.13;
    let reach = base + (top - base) * s.fire.max(0.0);
    h.stray = 0.5;
    // the top, boldly dashed; the most it reached this passage, a heavy line with a tone out to the top so
    // the gap still to climb reads at a glance
    h.ring(c, [top, top], 1.5, 0.95, 24);
    if s.peak > 0.02 && s.peak < 0.999 {
        let r = base + (top - base) * s.peak;
        let n = 36;
        for j in 0..n {
            let (a0, a1) = (TAU * j as f64 / n as f64, TAU * (j as f64 + 1.1) / n as f64);
            let m = 0.5 * (r + top);
            let p = [c[0] + a0.cos() * m, c[1] + a0.sin() * m];
            let q = [c[0] + a1.cos() * m, c[1] + a1.sin() * m];
            h.tone(p, q, 0.5 * (top - r).max(0.5), 0.09);
        }
        h.ring(c, [r, r], 1.3, 0.95, 0);
    }
    // each tongue a chain of strokes, wide at the lamp and thinning to its tip, bent a little;
    let mut segs: [([f64; 2], [f64; 2], f64); 96] = [([0.0; 2], [0.0; 2], 0.0); 96];
    let mut n = 0;
    // each tongue's length, width and bend breathe smoothly from drawing to drawing (a fire redrawn at
    // random every frame would flicker past what is safe to watch)
    let t = s.picture as f64;
    let mut tongue = |a: f64, len: f64, wide: f64, segs: &mut [([f64; 2], [f64; 2], f64); 96]| {
        let bend = 0.3 * (t * 0.23 + a * 2.3).sin();
        let mut last = c;
        for j in 1..=4 {
            let u = j as f64 / 4.0;
            let ang = a + bend * u * u;
            let p = [c[0] + ang.cos() * len * u, c[1] + ang.sin() * len * u];
            if n < segs.len() {
                segs[n] = (last, p, wide * (1.0 - 0.8 * u));
                n += 1;
            }
            last = p;
        }
    };
    let tongues = 9;
    for k in 0..tongues {
        let kf = k as f64;
        let a = TAU * (kf + 0.12 * (t * 0.17 + kf).sin()) / tongues as f64;
        let len = reach * (0.85 + 0.15 * (t * 0.31 + kf * 1.7).sin());
        let wide = base * (1.45 + 0.2 * (t * 0.27 + kf * 2.9).sin());
        tongue(a, len, wide, &mut segs);
    }
    // a true call answered: a tongue thrown out toward the arc that made it
    for (i, part) in s.parts.iter().enumerate() {
        if part.answer < 0.08 {
            continue;
        }
        let p = ring.at(ring.along(i, 0.5), 1.0);
        let a = (p[1] - c[1]).atan2(p[0] - c[0]);
        tongue(a, reach + top * 0.22 * part.answer, base, &mut segs);
    }
    let segs = &segs[..n];
    for &(a, b, w) in segs {
        h.ink(a, b, w + 0.9, 0.95);
    }
    for &(a, b, w) in segs {
        h.paper(a, b, w, FLAME, 1.0);
    }
    for &(a, b, w) in segs {
        let mid = [a[0] + (b[0] - a[0]) * 0.5, a[1] + (b[1] - a[1]) * 0.5];
        if (a[0] - c[0]).hypot(a[1] - c[1]) < reach * 0.45 {
            h.paper(a, mid, w * 0.5, HEART, 1.0);
        }
    }
    // the lamp's stone, inked round
    h.dot(c, base * 0.9, 0.95);
    h.paper(c, c, base * 0.55, HEART, 1.0);
}

/// Each seat's piece of plastic: a strip cut along its arc, outside the men, its cut edges showing. A seat
/// nobody has sat at is only pencilled: no plastic laid yet.
fn strips(h: &mut Hand, ring: &Ring, s: &State) {
    let n = 18;
    for (i, tint) in SEAT.iter().enumerate() {
        let sat = s.parts[i].sat;
        h.lay(if sat { 0.7 } else { 0.0 });
        if sat {
            for j in 0..n {
                let (u0, u1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
                let (a0, a1) = (ring.along(i, u0 + 0.01), ring.along(i, u1 - 0.01));
                let [s0, s1] = ring.strip(a0);
                let mid = 0.5 * (s0 + s1);
                let (p, q) = (ring.at(a0, mid), ring.at(a1, mid));
                let (inner, outer) = (ring.at(a0, s0), ring.at(a0, s1));
                let w = 0.5 * (outer[0] - inner[0]).hypot(outer[1] - inner[1]);
                h.plastic(p, q, w, *tint, 0.82);
            }
        }
        for edge in 0..2 {
            for j in 0..n {
                let (u0, u1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
                let (a0, a1) = (ring.along(i, u0), ring.along(i, u1));
                let (p, q) = (
                    ring.at(a0, ring.strip(a0)[edge]),
                    ring.at(a1, ring.strip(a1)[edge]),
                );
                if sat {
                    h.on_plastic(p, q, 0.35, 0.35);
                } else {
                    h.pencil(p, q, 0.5);
                }
            }
        }
        // the ends of the strip
        for u in [0.0, 1.0] {
            let a = ring.along(i, u);
            let [s0, s1] = ring.strip(a);
            if sat {
                h.on_plastic(ring.at(a, s0), ring.at(a, s1), 0.35, 0.35);
            } else {
                h.pencil(ring.at(a, s0), ring.at(a, s1), 0.5);
            }
        }
    }
}

/// The men of one seat's arc, back row then front.
fn arc_men(h: &mut Hand, ring: &Ring, s: &State, i: usize, size: f64) {
    let part = &s.parts[i];
    let tint = SEAT[i];
    let tone = [0.72, 0.64, 0.56];
    let mul = |a: [f32; 3], b: [f32; 3], k: f32| {
        [
            a[0] * (1.0 - k + k * b[0]),
            a[1] * (1.0 - k + k * b[1]),
            a[2] * (1.0 - k + k * b[2]),
        ]
    };
    let lean = 0.22 * (s.sway + i as f64 * 0.5).sin();
    let sketch = part.kept == Kept::Quiet && s.all_up < 0.5;
    for k in 0..BACK_MEN {
        let a = ring.along(i, (k as f64 + 0.5) / BACK_MEN as f64);
        let at = ring.at(a, BACK_ROW);
        let f = Figure {
            at,
            up: inward(ring, at),
            size: size * 0.82,
        };
        let pose = Pose {
            lift: part.lift.max(s.all_up) * (0.85 + 0.15 * h.rng.unit()),
            lean,
            back: s.back,
            call: 0.0,
            skin: mul(tone, [0.85, 0.85, 0.85], 1.0),
            cloth: [0.92, 0.9, 0.86],
            sketch,
        };
        man(h, f, pose, (i * 40 + k + 200) as u64);
    }
    for k in 0..MEN {
        let a = ring.man(i, k);
        let at = ring.at(a, 1.0);
        let f = Figure {
            at,
            up: inward(ring, at),
            size,
        };
        let lit = part.men[k] as f32;
        let (skin, cloth) = match part.kept {
            Kept::Person => (
                mul(tone, tint, 0.75 + 0.25 * lit),
                mul([0.95, 0.94, 0.9], tint, 0.6),
            ),
            _ => (tone, [0.95, 0.94, 0.9]),
        };
        let pose = Pose {
            lift: part.men[k].max(s.all_up),
            lean,
            back: s.back,
            call: if part.kept == Kept::Person {
                part.hits[k]
            } else {
                0.0
            },
            skin,
            cloth,
            sketch,
        };
        man(h, f, pose, (i * 40 + k) as u64);
    }
}

/// A smudge: a thumb's grey smear over `p`, `k` of it left (0..1).
fn smudge(h: &mut Hand, p: [f64; 2], r: f64, k: f64) {
    let k = k as f32;
    for j in 0..3 {
        let d = (j as f64 - 1.0) * r * 0.45;
        h.tone(
            [p[0] - r * 1.1, p[1] + d - r * 0.25],
            [p[0] + r * 1.1, p[1] + d + r * 0.25],
            r * 0.4,
            0.3 * k,
        );
    }
}

/// The counts on a seat's strip: its own three, each a ring of one size, and under them the pulse's disc
/// sliding along the strip. A count called true fills and bursts in the player's colour; one missed stays
/// hollow, smudged; a tap off its counts smudges where the pulse was.
fn counts(h: &mut Hand, ring: &Ring, s: &State, i: usize, size: f64) {
    let part = &s.parts[i];
    let mid = ring.along(i, 0.5);
    let [s0, s1] = ring.strip(mid);
    let across = (ring.at(mid, s1)[0] - ring.at(mid, s0)[0])
        .hypot(ring.at(mid, s1)[1] - ring.at(mid, s0)[1]);
    let big = (size * 0.16).clamp(6.0, 15.0).min(across * 0.24);
    h.stray = 0.3;
    let at = |k: usize| {
        let a = ring.man(i, k);
        ring.at(a, ring.row(a))
    };
    pulse(h, ring, s, i, big);
    for k in 0..MEN {
        let p = at(k);
        let clash = part.clashes[k];
        if clash > 0.1 {
            smudge(h, p, big * 0.9, clash);
        }
        if !part.counts[k] {
            continue;
        }
        if !part.sat {
            h.pencil(p, p, big * 0.14);
            draw_ring_pencil(h, p, big);
            continue;
        }
        let hit = part.hits[k];
        let gap = part.gaps[k];
        if gap > 0.1 {
            smudge(h, p, big, gap);
        }
        h.ring(p, [big, big], 1.1, 0.95, 0);
        if hit > 0.1 {
            // filled, and a burst of the player's colour thrown out round it
            h.dot(p, big * (0.85 + 0.15 * hit), 0.95);
            let n = 10;
            for j in 0..n {
                let a = TAU * (j as f64 + 0.5 * (k % 2) as f64) / n as f64;
                let (r0, r1) = (big * 1.3, big * (1.7 + 2.8 * hit));
                let q0 = [p[0] + a.cos() * r0, p[1] + a.sin() * r0];
                let q1 = [p[0] + a.cos() * r1, p[1] + a.sin() * r1];
                let w = big * 0.3 * (0.6 + 0.4 * hit);
                h.ink(q0, q1, w + 1.2, 0.95);
                h.paper(q0, q1, w, SEAT[i], 1.0);
            }
        }
    }
}

/// The pulse on seat `i`'s strip: a disc filled in the player's colour (in pencil till someone sits there),
/// sliding from count to count under the three circles, so it plainly lands on them.
fn pulse(h: &mut Hand, ring: &Ring, s: &State, i: usize, big: f64) {
    // a disc sliding from count to count, along every strip at once
    let x = s.pos.rem_euclid(MEN as f64);
    let k = x.floor() as usize % MEN;
    let f = x - x.floor();
    // it rests on each count and hurries between (so its place on a count is plain)
    let f = f * f * (3.0 - 2.0 * f);
    let (u0, u1) = (
        (k as f64 + 0.5) / MEN as f64,
        (((k + 1) % MEN) as f64 + 0.5) / MEN as f64,
    );
    let u = if k + 1 == MEN {
        // the last count to the first: the disc jumps back to its player's left
        if f < 0.5 {
            u0
        } else {
            u1
        }
    } else {
        u0 + (u1 - u0) * f
    };
    let a = ring.along(i, u);
    let p = ring.at(a, ring.row(a));
    let r = big * 1.6;
    if s.parts[i].sat {
        let tint = SEAT[i];
        let deep = [tint[0] * 0.5, tint[1] * 0.5, tint[2] * 0.5];
        h.paper(p, p, r, deep, 1.0);
        h.ring(p, [r, r], 1.8, 0.95, 0);
    } else {
        h.tone(p, p, r, 0.16);
        draw_ring_pencil(h, p, r);
    }
}

/// A ring in pencil, round in short strokes.
fn draw_ring_pencil(h: &mut Hand, c: [f64; 2], r: f64) {
    let n = 20;
    for j in 0..n {
        let (a0, a1) = (TAU * j as f64 / n as f64, TAU * (j as f64 + 1.0) / n as f64);
        h.pencil(
            [c[0] + a0.cos() * r, c[1] + a0.sin() * r],
            [c[0] + a1.cos() * r, c[1] + a1.sin() * r],
            0.6,
        );
    }
}

/// A lamp's size (points): its dish, and its flame unlit.
fn lamp_unit(ring: &Ring) -> f64 {
    (top(ring) * 0.34).clamp(18.0, 64.0)
}

/// Lamp `k`'s place, its flame's length (points) and whether it is lit: the newest a moment bigger, all
/// three huge at the match.
fn lamp(ring: &Ring, s: &State, k: usize) -> ([f64; 2], f64, bool) {
    let a = LAMP_AT[k];
    let top = top(ring);
    let at = [
        ring.centre[0] + a.cos() * top * LAMPS,
        ring.centre[1] + a.sin() * top * LAMPS,
    ];
    let lit = (k as u32) < s.held;
    let newest = lit && k + 1 == s.held as usize;
    let grow = if s.won {
        1.25 + 0.95 * s.glory
    } else if newest {
        1.25 + 0.6 * s.fresh
    } else {
        1.25
    };
    (at, lamp_unit(ring) * grow, lit)
}

/// The warm light each lit lamp throws on the floor, under the men.
fn lamp_glows(h: &mut Hand, ring: &Ring, s: &State) {
    for (k, &a) in LAMP_AT.iter().enumerate() {
        let (at, l, lit) = lamp(ring, s, k);
        if lit {
            let mid = [at[0] + a.cos() * l * 0.5, at[1] + a.sin() * l * 0.5];
            h.glow(mid, l * 1.0, l * 0.6, HEART, 0.35 + 0.25 * s.glory as f32);
        }
    }
}

/// The clay of the lamps' dishes, lit and still to light.
const CLAY: [f32; 3] = [0.66, 0.4, 0.22];
const PALE_CLAY: [f32; 3] = [0.52, 0.46, 0.41];

/// The table's passages held: three oil lamps round the fire, one tally for everyone, each a clay dish
/// with its wick away from the fire. Still to light, a dull grey dish with a dark wick and no flame; lit
/// when a passage is held, its flame tall and bright with a glow round it, the newest bigger for a moment;
/// at the match all three blaze, huge.
fn lamps(h: &mut Hand, ring: &Ring, s: &State) {
    let unit = lamp_unit(ring);
    for (k, &a) in LAMP_AT.iter().enumerate() {
        let up = [a.cos(), a.sin()];
        let side = [-up[1], up[0]];
        let (at, l, lit) = lamp(ring, s, k);
        // the dish stays its size; only the flame grows
        let d = unit * 0.5;
        let foot = [at[0] - up[0] * d * 0.2, at[1] - up[1] * d * 0.2];
        let mv = |p: [f64; 2], u: f64, v: f64| {
            [
                p[0] + up[0] * u + side[0] * v,
                p[1] + up[1] * u + side[1] * v,
            ]
        };
        // the dish: a bowl seen from the side, its rim across, its foot behind; its clay dull and its wick
        // dark till it is lit
        let (rim_a, rim_b) = (mv(foot, 0.0, -d), mv(foot, 0.0, d));
        let (bowl_a, bowl_b) = (
            mv(foot, -d * 0.45, -d * 0.62),
            mv(foot, -d * 0.45, d * 0.62),
        );
        let wick = mv(foot, d * 0.2, 0.0);
        let clay = if lit { CLAY } else { PALE_CLAY };
        h.ink(rim_a, rim_b, d * 0.42 + 1.4, 0.95);
        h.ink(bowl_a, bowl_b, d * 0.5 + 1.4, 0.95);
        h.paper(rim_a, rim_b, d * 0.42, clay, 1.0);
        h.paper(bowl_a, bowl_b, d * 0.5, clay, 1.0);
        h.ink(
            mv(foot, -d * 0.95, -d * 0.3),
            mv(foot, -d * 0.95, d * 0.3),
            1.6,
            0.9,
        );
        h.ink(mv(foot, -d * 0.05, 0.0), wick, 2.0, 0.95);
        // a tongue of flame from the wick: wide low, narrowing to its tip, leaning as it burns
        let lean = if lit {
            (0.12 + 0.1 * s.glory) * (s.picture as f64 * 0.3 + k as f64 * 2.1).sin()
        } else {
            0.0
        };
        let n = 6;
        let mut pts = [[0.0f64; 2]; 7];
        for (j, q) in pts.iter_mut().enumerate() {
            let u = j as f64 / n as f64;
            *q = mv(wick, l * 1.2 * u, lean * u * u * l);
        }
        let w = |j: usize| {
            let u = j as f64 / n as f64;
            l * 0.36 * (1.0 - u).powf(0.7) * (0.55 + 0.45 * (u * 3.0).min(1.0)) + 0.6
        };
        if !lit {
            // waiting to be lit: no flame yet
            continue;
        }
        for j in 0..n {
            h.ink(pts[j], pts[j + 1], w(j) + 1.2, 0.95);
        }
        for j in 0..n {
            h.paper(pts[j], pts[j + 1], w(j), FLAME, 1.0);
        }
        for j in 0..n - 2 {
            h.paper(pts[j], pts[j + 1], w(j) * 0.55, HEART, 1.0);
        }
        h.paper(pts[0], pts[1], w(0) * 0.25, [1.0, 0.98, 0.88], 1.0);
    }
}

/// Makes the whole drawing.
pub fn paint(h: &mut Hand, ring: &Ring, s: &State, size: [f64; 2]) {
    let man = man_size(ring);
    ground(h, ring, size);
    strips(h, ring, s);
    fire(h, ring, s);
    lamp_glows(h, ring, s);
    h.stray = 0.45;
    for i in 0..SEATS {
        arc_men(h, ring, s, i, man);
    }
    lamps(h, ring, s);
    for i in 0..SEATS {
        counts(h, ring, s, i, man);
    }
}
