//! One drawing on the light box: the night round the stage on the cliff at Uluwatu, the floor, the lamp and
//! its fire at the centre, the circle's two rows of men, and for each seat its piece of plastic, with the
//! cycle's eight counts inked on it, its own three of them big, a ring sliding along them on the pulse, and
//! the table's passages held, as small flames at the player's edge. Each drawing is made whole from the
//! chant as it stands (`State`), as each sheet was drawn whole over the one before.

use crate::game::{Ring, Seats, HELD, MEN, SEATS};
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
    /// the match's end held (all three): every flame big
    pub won: bool,
    pub picture: u64,
}

/// The rows: the back row's place (a fraction of the ring) and its men a seat; the counts' row.
const BACK_ROW: f64 = 0.74;
const BACK_MEN: usize = 4;
const COUNTS: f64 = 1.13;
const FLAMES: f64 = 1.19;
const STRIP: [f64; 2] = [1.06, 1.32];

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
    h.ring(c, [top, top], 0.7, 0.9, 18);
    if s.peak > 0.02 && s.peak < 0.999 {
        let r = base + (top - base) * s.peak;
        h.ring(c, [r, r], 0.45, 0.75, 0);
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

/// Each seat's piece of plastic: a strip cut along its arc, outside the men, its cut edges showing.
fn strips(h: &mut Hand, ring: &Ring) {
    for (i, tint) in SEAT.iter().enumerate() {
        h.lay(0.7);
        let n = 18;
        for j in 0..n {
            let (u0, u1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
            let (a0, a1) = (ring.along(i, u0 + 0.01), ring.along(i, u1 - 0.01));
            let mid = 0.5 * (STRIP[0] + STRIP[1]);
            let (p, q) = (ring.at(a0, mid), ring.at(a1, mid));
            let (inner, outer) = (ring.at(a0, STRIP[0]), ring.at(a0, STRIP[1]));
            let w = 0.5 * (outer[0] - inner[0]).hypot(outer[1] - inner[1]);
            h.plastic(p, q, w, *tint, 0.82);
        }
        for s in STRIP {
            for j in 0..n {
                let (u0, u1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
                let (p, q) = (ring.at(ring.along(i, u0), s), ring.at(ring.along(i, u1), s));
                h.on_plastic(p, q, 0.35, 0.35);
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

/// The counts on a seat's plastic: a small dot for each pulse, a big one for each of its own, and the
/// ring that slides along them on the pulse. A count kept true bursts; a count missed is left hollow.
fn counts(h: &mut Hand, ring: &Ring, s: &State, i: usize, size: f64) {
    let part = &s.parts[i];
    let big = (size * 0.12).clamp(3.5, 12.0);
    h.stray = 0.3;
    for k in 0..MEN {
        let p = ring.at(ring.man(i, k), COUNTS);
        if !part.counts[k] {
            h.dot(p, big * 0.28, 0.9);
            continue;
        }
        if part.kept == Kept::Quiet || part.gaps[k] > 0.35 {
            h.ring(p, [big, big], 0.7, 0.95, 0);
        } else {
            h.dot(p, big, 0.95);
        }
        let burst = part.hits[k];
        if burst > 0.1 {
            for j in 0..8 {
                let a = TAU * j as f64 / 8.0;
                let (r0, r1) = (big * 1.5, big * (1.6 + 1.3 * burst));
                let q0 = [p[0] + a.cos() * r0, p[1] + a.sin() * r0];
                let q1 = [p[0] + a.cos() * r1, p[1] + a.sin() * r1];
                h.ink(q0, q1, 0.6, 0.9);
            }
        }
    }
    // the pulse: a ring sliding from count to count, along every arc at once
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
        // the last count to the first: the ring jumps back to its player's left
        if f < 0.5 {
            u0
        } else {
            u1
        }
    } else {
        u0 + (u1 - u0) * f
    };
    let p = ring.at(ring.along(i, u), COUNTS);
    h.ring(p, [big * 1.75, big * 1.75], 0.9, 0.95, 0);
}

/// The table's passages held, on every seat's plastic, the side nearest its player: a small flame each,
/// inked when held, pencilled while still to hold; the newest drawn big for a moment, every one at the
/// match's end.
fn flames(h: &mut Hand, ring: &Ring, seats: &Seats, s: &State, size: f64) {
    for i in 0..SEATS {
        let up = seats.seat(i).edge.up();
        // as big as the strip's width at its middle allows
        let mid = ring.along(i, 0.5);
        let (p0, p1) = (ring.at(mid, STRIP[0]), ring.at(mid, STRIP[1]));
        let across = (p1[0] - p0[0]).hypot(p1[1] - p0[1]);
        let unit = (size * 0.62).min(across * 0.78).clamp(9.0, 40.0);
        for k in 0..HELD as usize {
            // (between the count dots, an eighth of the arc apart)
            let u = 0.5 + (k as f64 - (HELD as f64 - 1.0) * 0.5) * 0.125;
            let at = ring.at(ring.along(i, u), FLAMES);
            let won = (k as u32) < s.held;
            let newest = won && k + 1 == s.held as usize;
            let grow = if s.won {
                1.3
            } else if newest {
                1.0 + 0.7 * s.fresh
            } else {
                1.0
            };
            let l = unit * grow;
            let foot = [at[0] - up[0] * l * 0.3, at[1] - up[1] * l * 0.3];
            let tip = [at[0] + up[0] * l * 0.5, at[1] + up[1] * l * 0.5];
            if won {
                h.ink(foot, tip, l * 0.2 + 0.8, 0.95);
                h.ink(foot, foot, l * 0.27 + 0.8, 0.95);
                h.paper(foot, tip, l * 0.18, FLAME, 1.0);
                h.paper(foot, foot, l * 0.24, FLAME, 1.0);
                h.paper(foot, foot, l * 0.11, HEART, 1.0);
            } else {
                h.ink(foot, tip, l * 0.2 + 1.0, 0.7);
                h.ink(foot, foot, l * 0.27 + 1.0, 0.7);
                h.paper(foot, tip, l * 0.2, SEAT[i], 1.0);
                h.paper(foot, foot, l * 0.27, SEAT[i], 1.0);
            }
        }
    }
}

/// Makes the whole drawing.
pub fn paint(h: &mut Hand, ring: &Ring, seats: &Seats, s: &State, size: [f64; 2]) {
    let man = man_size(ring);
    ground(h, ring, size);
    strips(h, ring);
    fire(h, ring, s);
    h.stray = 0.45;
    for i in 0..SEATS {
        arc_men(h, ring, s, i, man);
    }
    for i in 0..SEATS {
        counts(h, ring, s, i, man);
    }
    flames(h, ring, seats, s, man);
}
