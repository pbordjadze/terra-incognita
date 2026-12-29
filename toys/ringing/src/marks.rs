//! What the ringers read, painted on card in the set's own way: the row being struck as the ceiling rose's
//! petals (each place a petal, clockwise from the top, coloured and numbered by the bell that struck there,
//! knocked askew when it struck out of its time), the table's score as the garland round the rose (an arc
//! gilded for each touch held), each bell's blow coming as a card disc swelling at its ringer's hands, and
//! each ringer's good blows as tally marks in their colour on a card pinned by their rope, five-barred gates
//! as a belfry's chalk tallies are.
//!
//! Everything here is laid fresh each placement (`scene::moving`), sized from the screen's short side so it
//! reads at arm's length on a phone and across a table on an iPad.

use crate::cut::{bar, ellipse, Kind, Look, Stand, CARD, INK};
use crate::game::COLOURS;
use crate::scene::{BellPose, Pose, View, HC, ROSE, RR};
use crate::tower::N;
use std::f32::consts::{PI, TAU};

/// The band's petals: the plain card, lightly washed.
const BAND: [f32; 3] = [0.93, 0.89, 0.77];
/// An empty arc of the garland: the bare wood it will be gilded on.
/// A petal not yet struck in this row.
const UNLIT: [f32; 3] = [0.6, 0.45, 0.32];
const BARE: [f32; 3] = [0.38, 0.26, 0.17];
const GOLD: [f32; 3] = [0.86, 0.67, 0.27];

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A hundredth of the screen's short side, in pixels.
fn unit(v: &View) -> f32 {
    0.01 * v.size[0].min(v.size[1])
}

/// The angle of place `k` round the rose: the lead at the top, clockwise (screen angles, y down).
pub fn place_angle(k: usize) -> f32 {
    TAU * k as f32 / N as f32 - PI * 0.5
}

/// The rose: the garland, the petals of the row and their numbers, the boss.
pub fn rose(st: &mut Stand, v: &View, pose: &Pose) {
    let c = v.at([0.0, 0.0, HC]);
    // as large as the ropes' holes leave room for, its garland just inside them
    let room = (0..N)
        .map(|b| {
            let a = crate::scene::angle(b);
            let h = v.at([RR * a.cos(), RR * a.sin(), HC]);
            (h[0] - c[0]).hypot(h[1] - c[1]) - v.width(0.14, HC)
        })
        .fold(f32::MAX, f32::min);
    let r = (room / 1.22).max(v.width(ROSE, HC) * 0.6) * (1.0 + 0.55 * ease(pose.big));
    garland(st, c, r, pose);
    for k in 0..N {
        let p = pose.places[k];
        let bell = p.bell.min(N - 1);
        if !p.lit {
            // not struck yet in this row: the bare petal
            let a = place_angle(k);
            st.piece(
                &petal(c, r * 0.92, a),
                c,
                a,
                Look::wash(UNLIT, 50.0 + k as f32).ink(0.8).wet(0.6),
            );
            continue;
        }
        let claimed = pose.bells[bell].claimed;
        let pop = 1.0 + 0.22 * (1.0 - p.age / 0.35).max(0.0);
        // a blow struck out of its time knocks its petal askew
        let askew = if p.good { 0.0 } else { 0.28 };
        let a = place_angle(k) + askew;
        let pts = petal(c, r * pop, a);
        let mut col = if claimed { COLOURS[bell] } else { BAND };
        // a touch struck badly: the rose goes dull as its gold comes off
        let dull = 0.75 * ease(pose.lost);
        for (c, u) in col.iter_mut().zip(UNLIT) {
            *c += (u - *c) * dull;
        }
        st.piece(
            &pts,
            c,
            a,
            Look::wash(col, 50.0 + k as f32)
                .ink(if claimed { 1.6 } else { 1.0 })
                .wet(0.6),
        );
        let at = [
            c[0] + 0.64 * r * pop * a.cos(),
            c[1] + 0.64 * r * pop * a.sin(),
        ];
        let look = if claimed {
            Look::wash(CARD, 60.0 + k as f32).kind(Kind::Card).ink(0.0)
        } else {
            Look::wash(INK, 60.0 + k as f32).kind(Kind::Ink).ink(0.0)
        };
        // upright for whoever reads it from the edge it points to: its top towards the middle
        numeral(st, bell + 1, at, 0.3 * r * pop, a + PI * 0.5, look);
    }
    let boss = ellipse(c, [r * 0.26, r * 0.26], 18, 0.0);
    st.piece(&boss, c, 0.0, Look::wash([0.35, 0.45, 0.32], 61.0).ink(1.1));
    // the lead's place marked with a brass pin
    let lead = place_angle(0);
    st.pin(
        [c[0] + 0.34 * r * lead.cos(), c[1] + 0.34 * r * lead.sin()],
        1.6,
    );
}

/// A petal pointing along `a` from `c`, `r` pixels long: a teardrop widest two thirds out.
fn petal(c: [f32; 2], r: f32, a: f32) -> Vec<[f32; 2]> {
    let n = 14;
    (0..n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let s = if t < 0.5 { t * 2.0 } else { 2.0 - t * 2.0 };
            let half = 0.36 * (PI * s).sin().max(0.0) * (1.0 - 0.3 * s);
            let dir = if t < 0.5 { 1.0 } else { -1.0 };
            let out = r * (0.3 + 0.7 * s);
            let ang = a + dir * half;
            [c[0] + out * ang.cos(), c[1] + out * ang.sin()]
        })
        .collect()
}

/// An arc of a ring round `c` between radii `r0` and `r1`, from angle `a0` to `a1`.
fn arc(c: [f32; 2], r0: f32, r1: f32, a0: f32, a1: f32) -> Vec<[f32; 2]> {
    let n = 10;
    let mut out = Vec::with_capacity(2 * n + 2);
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        out.push([c[0] + r1 * a.cos(), c[1] + r1 * a.sin()]);
    }
    for i in (0..=n).rev() {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        out.push([c[0] + r0 * a.cos(), c[1] + r0 * a.sin()]);
    }
    out
}

/// The garland: eight arcs round the rose, gilded one a touch held; the gold peeling back when one isn't.
fn garland(st: &mut Stand, c: [f32; 2], r: f32, pose: &Pose) {
    let (r0, r1) = (1.03 * r, 1.2 * r);
    let half = PI / N as f32 * 0.86;
    let held = (pose.garland as usize).min(N);
    for k in 0..N {
        let a = place_angle(k);
        st.piece(
            &arc(c, r0, r1, a - half, a + half),
            c,
            0.0,
            Look::wash(BARE, 70.0 + k as f32).kind(Kind::Wood).ink(1.0),
        );
        if k >= held {
            continue;
        }
        let mut g = if k + 1 == held { pose.gilding } else { 1.0 };
        g *= 1.0 - ease(pose.lost);
        if g <= 0.01 {
            continue;
        }
        let (i0, i1) = (r0 + 0.12 * (r1 - r0), r1 - 0.12 * (r1 - r0));
        st.painted(
            &arc(c, i0, i1, a - half * g, a + half * g),
            c,
            0.0,
            Look::wash(GOLD, 80.0 + k as f32).kind(Kind::Gilt).ink(0.0),
        );
    }
}

/// A numeral `d` (1 to 8) as a sign-writer's brush letters it: strokes of ink, `h` pixels tall, centred on
/// `at`, its top turned to `up` (the angle of the direction its top points).
fn numeral(st: &mut Stand, d: usize, at: [f32; 2], h: f32, up: f32, look: Look) {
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

/// Marks in a row before a gate's fifth is struck through, and gates in a row.
const GATES: usize = 3;
const ROWS: usize = 2;

/// A ringer's good blows this touch: five-barred gates in their colour on a card pinned by their rope, the
/// right way up for them. At the touch's end it is shown big, and the table's best striker's card is
/// gilt-edged.
pub fn tally(st: &mut Stand, v: &View, b: usize, bp: &BellPose, big: f32) {
    if !bp.claimed {
        return;
    }
    let u = unit(v) * (1.0 + 0.5 * ease(big));
    let g = v.grip(b);
    let (dx, dy) = (g[0] - v.c[0], g[1] - v.c[1]);
    let l = dx.hypot(dy).max(1e-3);
    let out = [dx / l, dy / l];
    // the card's own frame: x across from the ringer's left, y towards the middle
    let xa = [out[1], -out[0]];
    let ya = [-out[0], -out[1]];
    // clear of the cue's ring at the hands, the rows going out towards the ringer
    let mut o = [g[0] + out[0] * 8.5 * u, g[1] + out[1] * 8.5 * u];
    let tall = 4.4 * u;
    let pitch = 1.15 * u;
    let gate = 5.6 * u;
    let line = tall + 1.4 * u;
    let shown = (bp.good as usize).min(5 * GATES * ROWS);
    let rows = shown.div_ceil(5 * GATES).max(1);
    let half_w = 0.5 * GATES as f32 * gate + 0.6 * u;
    let (y0, y1) = (-(rows as f32) * line - 0.2 * u, 0.0);
    // kept on the screen: a card that would run off its edge comes in along its rope
    let margin = 1.5 * u;
    let mut over = 0.0f32;
    for (x, y) in [(-half_w, y0), (half_w, y0), (half_w, y1), (-half_w, y1)] {
        let p = [o[0] + xa[0] * x + ya[0] * y, o[1] + xa[1] * x + ya[1] * y];
        for (d, (q, lim)) in [(0usize, (p[0], v.size[0])), (1, (p[1], v.size[1]))] {
            let lo = margin - q;
            let hi = q - (lim - margin);
            let o_d = out[d].abs().max(0.2);
            over = over.max(lo.max(hi) / o_d);
        }
    }
    if over > 0.0 {
        o = [o[0] - out[0] * over, o[1] - out[1] * over];
    }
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
        let yc = -0.7 * u - row as f32 * line - 0.5 * tall;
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
    st.pin(at(0.0, -0.35 * u), 1.4);
}
