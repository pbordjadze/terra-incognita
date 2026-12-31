//! What each ringer reads at their own rope, painted on card in the set's own way: their blow coming as a
//! card disc swelling at their hands, and their good blows as tally marks in their colour on a card stuck to
//! the wall beside the rope, five-barred gates as a belfry's chalk tallies are; and the brush-lettered
//! numerals the rose uses (`rose.rs` is the row and the garland).
//!
//! Everything here is laid fresh each placement (`scene::moving`), sized from the screen's short side so it
//! reads at arm's length on a phone and across a table on an iPad.

use crate::cut::{bar, ellipse, Kind, Look, Stand, CARD, INK};
use crate::game::COLOURS;
use crate::scene::{self, BellPose, View};
use std::f32::consts::{PI, TAU};

/// The band's petals and cues: the plain card, lightly washed.
pub const BAND: [f32; 3] = [0.93, 0.89, 0.77];
pub const GOLD: [f32; 3] = [0.86, 0.67, 0.27];

pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A hundredth of the screen's short side, in pixels.
pub fn unit(v: &View) -> f32 {
    0.01 * v.size[0].min(v.size[1])
}

/// A numeral `d` (1 to 8) as a sign-writer's brush letters it: strokes of ink, `h` pixels tall, centred on
/// `at`, its top turned to `up` (the angle of the direction its top points).
pub fn numeral(st: &mut Stand, d: usize, at: [f32; 2], h: f32, up: f32, look: Look) {
    let strokes = digit(d);
    // the glyph's own frame: x across (0..0.6), y down (0..1), centred
    let (s, co) = (up + PI * 0.5).sin_cos();
    let place = |p: [f32; 2]| {
        let (x, y) = ((p[0] - 0.3) * h, (p[1] - 0.5) * h);
        [at[0] + co * x - s * y, at[1] + s * x + co * y]
    };
    let w = 0.13 * h;
    for line in strokes {
        for pair in line.windows(2) {
            let (a, b) = (place(pair[0]), place(pair[1]));
            st.painted(&bar(a, b, w), a, 0.0, look);
        }
        for &p in line.iter() {
            let q = place(p);
            st.painted(&ellipse(q, [w * 0.5, w * 0.5], 6, 0.0), q, 0.0, look);
        }
    }
}

/// The strokes of each numeral, in a box 0.6 wide and 1 tall, y down.
fn digit(d: usize) -> &'static [&'static [[f32; 2]]] {
    match d {
        1 => &[
            &[[0.12, 0.22], [0.34, 0.0], [0.34, 1.0]],
            &[[0.1, 1.0], [0.56, 1.0]],
        ],
        2 => &[&[
            [0.04, 0.2],
            [0.2, 0.02],
            [0.42, 0.02],
            [0.57, 0.2],
            [0.53, 0.42],
            [0.04, 1.0],
            [0.6, 1.0],
        ]],
        3 => &[&[
            [0.04, 0.12],
            [0.3, 0.0],
            [0.55, 0.15],
            [0.5, 0.38],
            [0.24, 0.48],
            [0.55, 0.6],
            [0.58, 0.85],
            [0.3, 1.0],
            [0.03, 0.9],
        ]],
        4 => &[&[[0.46, 1.0], [0.46, 0.0], [0.02, 0.68], [0.6, 0.68]]],
        5 => &[&[
            [0.56, 0.0],
            [0.12, 0.0],
            [0.07, 0.44],
            [0.34, 0.37],
            [0.58, 0.55],
            [0.58, 0.82],
            [0.32, 1.0],
            [0.03, 0.9],
        ]],
        6 => &[&[
            [0.52, 0.04],
            [0.26, 0.07],
            [0.07, 0.4],
            [0.05, 0.78],
            [0.28, 1.0],
            [0.52, 0.9],
            [0.57, 0.66],
            [0.32, 0.5],
            [0.06, 0.62],
        ]],
        7 => &[&[[0.02, 0.0], [0.6, 0.0], [0.24, 1.0]]],
        _ => &[&[
            [0.3, 0.47],
            [0.08, 0.32],
            [0.1, 0.1],
            [0.3, 0.0],
            [0.5, 0.1],
            [0.52, 0.32],
            [0.3, 0.47],
            [0.05, 0.68],
            [0.08, 0.92],
            [0.3, 1.0],
            [0.52, 0.92],
            [0.56, 0.68],
            [0.3, 0.47],
        ]],
    }
}

/// Bell `b`'s blow coming: a card disc at its ringer's hands swelling to its ring as the moment comes. A
/// ringer's own is in their colour, with a small disc of it always at the hands to say whose the rope is;
/// the band's is the plain card, smaller.
pub fn cue(st: &mut Stand, v: &View, b: usize, bp: &BellPose) {
    let g = v.grip(b);
    let u = unit(v);
    let k = ease(bp.cue);
    if bp.own {
        let col = COLOURS[b];
        let full = 7.0 * u;
        if k > 0.0 {
            // the ring it swells to, inked on the card beneath
            ring(st, g, full, 0.5 * u, 90.0 + b as f32);
        }
        let r = (2.4 + 4.6 * k) * u;
        st.piece(
            &ellipse(g, [r, r], 20, 0.0),
            g,
            0.0,
            Look::wash(col, 91.0 + b as f32).ink(1.4).wet(0.4),
        );
        // pinned to the sally where it passes the hands, and tied to it by a cord while the rope is up
        let (s0, s1) = {
            let e = scene::rope_end(bp);
            (e + scene::SALLY[0], e + scene::SALLY[1])
        };
        let z = scene::HAND_Z.clamp(s0, s1);
        let on = v.at(scene::rope_point(b, z, bp.sway));
        let (dx, dy) = (on[0] - g[0], on[1] - g[1]);
        let d = dx.hypot(dy);
        if d > r {
            let edge = [g[0] + dx / d * r, g[1] + dy / d * r];
            let cord = Look::wash(INK, 93.0 + b as f32).kind(Kind::Ink).ink(0.0);
            st.painted(&bar(edge, on, 0.45 * u), edge, 0.0, cord);
            st.pin(on, 0.35 * u / v.ppp);
        }
        st.pin(g, 0.55 * u / v.ppp);
    } else if k > 0.0 {
        let r = 3.8 * u * k;
        st.painted(
            &ellipse(g, [r, r], 16, 0.0),
            g,
            0.0,
            Look::wash(BAND, 92.0 + b as f32).ink(0.8).wet(0.2),
        );
    }
}

/// An inked ring of radius `r`, its line `w` pixels wide.
fn ring(st: &mut Stand, c: [f32; 2], r: f32, w: f32, seed: f32) {
    let n = 18;
    for i in 0..n {
        let (a0, a1) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
        let p0 = [c[0] + r * a0.cos(), c[1] + r * a0.sin()];
        let p1 = [c[0] + r * a1.cos(), c[1] + r * a1.sin()];
        st.painted(
            &bar(p0, p1, w),
            p0,
            0.0,
            Look::wash(INK, seed).kind(Kind::Ink).ink(0.0),
        );
    }
}

/// Gates in a row on a card, and rows on it.
const GATES: usize = 2;
const ROWS: usize = 4;

/// Where bell `b`'s ringer's card goes: on the wall beside their rope, in the gap between it and the next
/// rope clockwise, nearer their own; its outward direction, its distance from the middle and how wide it may
/// be (pixels).
fn card_spot(v: &View, b: usize) -> ([f32; 2], f32, f32) {
    let dir = |k: usize| {
        let g = v.grip(k % crate::tower::N);
        let d = [g[0] - v.c[0], g[1] - v.c[1]];
        let l = d[0].hypot(d[1]).max(1e-3);
        ([d[0] / l, d[1] / l], l)
    };
    let ((d0, l0), (d1, _)) = (dir(b), dir(b + 1));
    let a0 = d0[1].atan2(d0[0]);
    let gap = (d1[1].atan2(d1[0]) - a0).rem_euclid(TAU);
    let a = a0 + 0.42 * gap;
    let r = 0.63 * l0;
    ([a.cos(), a.sin()], r, 0.34 * gap * r)
}

/// The card's centre moved, if it must, to keep it clear of the rose (its petals at their widest, torn or
/// popped, and the garland) and wholly on the screen, `half` its half-extents across and along `out`.
fn card_clear(v: &View, out: [f32; 2], r: f32, half: [f32; 2], big: f32) -> [f32; 2] {
    let rose = crate::rose::layout(v, big).r * 1.32 + 1.5 * unit(v);
    let r = r.max(rose + half[1]);
    let mut o = [v.c[0] + out[0] * r, v.c[1] + out[1] * r];
    // its extent on the screen's axes, the card's frame being turned to `out`
    let ext = [
        half[0] * out[1].abs() + half[1] * out[0].abs(),
        half[0] * out[0].abs() + half[1] * out[1].abs(),
    ];
    let m = 1.5 * unit(v);
    for i in 0..2 {
        let (lo, hi) = (ext[i] + m, v.size[i] - ext[i] - m);
        if lo < hi {
            o[i] = o[i].clamp(lo, hi);
        }
    }
    o
}

/// A ringer's good blows this touch: five-barred gates in their colour on a card stuck with Blu-Tack to the
/// wall beside their rope (clear of the hands and the ropes), the right way up for them. When a touch is
/// held it is shown bigger, and the table's best striker's card is gilt-edged.
pub fn tally(st: &mut Stand, v: &View, b: usize, bp: &BellPose, big: f32) {
    if !bp.claimed {
        return;
    }
    let (out, r, room) = card_spot(v, b);
    let gate = 5.6;
    let half_units = 0.5 * GATES as f32 * gate + 0.6;
    // as large as the gap between the ropes lets it be
    let u = (room / half_units).min(unit(v) * 1.15) * (1.0 + 0.25 * ease(big));
    // the card's own frame: x across from the ringer's left, y towards the middle
    let xa = [out[1], -out[0]];
    let ya = [-out[0], -out[1]];
    let tall = 4.4 * u;
    let pitch = 1.15 * u;
    let gate = gate * u;
    let line = tall + 1.4 * u;
    let shown = (bp.good as usize).min(5 * GATES * ROWS);
    let rows = shown.div_ceil(5 * GATES).max(2);
    let half_w = half_units * u;
    let (y0, y1) = (
        -0.5 * rows as f32 * line - 0.2 * u,
        0.5 * rows as f32 * line,
    );
    // the Blu-Tack and a gilt edge stand a little proud of the card
    let o = card_clear(
        v,
        out,
        r,
        [half_w + 1.0 * u, 0.5 * (y1 - y0) + 1.6 * u],
        big,
    );
    let at = |x: f32, y: f32| [o[0] + xa[0] * x + ya[0] * y, o[1] + xa[1] * x + ya[1] * y];
    let card = |m: f32| {
        [
            at(-half_w - m, y0 - m),
            at(half_w + m, y0 - m),
            at(half_w + m, y1 + m),
            at(-half_w - m, y1 + m),
        ]
    };
    if bp.best && big > 0.0 {
        st.piece(
            &card(1.0 * u),
            o,
            0.0,
            Look::wash(GOLD, 100.0 + b as f32).kind(Kind::Gilt).ink(0.8),
        );
    }
    let col = COLOURS[b];
    let pale = [
        0.65 * CARD[0] + 0.35 * col[0],
        0.65 * CARD[1] + 0.35 * col[1],
        0.65 * CARD[2] + 0.35 * col[2],
    ];
    st.piece(
        &card(0.0),
        o,
        0.0,
        Look::wash(pale, 101.0 + b as f32).ink(1.2).wet(0.5),
    );
    let ink = Look::wash(
        [col[0] * 0.55, col[1] * 0.55, col[2] * 0.55],
        102.0 + b as f32,
    )
    .kind(Kind::Ink)
    .ink(0.0);
    let w = 0.6 * u;
    for m in 0..shown {
        let row = m / (5 * GATES);
        let in_row = m % (5 * GATES);
        let (gi, k) = (in_row / 5, in_row % 5);
        let x0 = -half_w + 0.6 * u + gi as f32 * gate + 0.7 * u;
        let yc = y1 - 0.7 * u - row as f32 * line - 0.5 * tall;
        let (a, z) = if k < 4 {
            let x = x0 + k as f32 * pitch;
            // a hand's marks are never quite upright
            let lean = 0.12 * u * (crate::cut::hash(b as f32, m as f32) - 0.5);
            (at(x - lean, yc - 0.5 * tall), at(x + lean, yc + 0.5 * tall))
        } else {
            (
                at(x0 - 0.5 * u, yc + 0.35 * tall),
                at(x0 + 3.0 * pitch + 0.5 * u, yc - 0.35 * tall),
            )
        };
        st.painted(&bar(a, z, w), a, 0.0, ink);
    }
    // stuck up with a lump of Blu-Tack at its top, as Smallfilms held its cut-outs
    blu_tack(st, at(0.0, y0 + 0.2 * u), 1.3 * u, b);
}

/// A thumbed lump of Blu-Tack: a squashed blue-grey blob, never quite round.
pub fn blu_tack(st: &mut Stand, c: [f32; 2], r: f32, seed: usize) {
    let n = 9;
    let lump: Vec<[f32; 2]> = (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32;
            let k = 0.75 + 0.4 * crate::cut::hash(seed as f32, i as f32 + 40.0);
            [c[0] + r * 1.3 * k * a.cos(), c[1] + r * k * a.sin()]
        })
        .collect();
    st.piece(
        &lump,
        c,
        0.0,
        Look::wash([0.42, 0.55, 0.72], 130.0 + seed as f32)
            .ink(0.6)
            .wet(0.1),
    );
}
