//! The ceiling's rose, which shows the row: each place a petal, clockwise from the top, coloured and numbered
//! by the bell that struck there. Where two bells trade places from the row before, each petal swings across
//! from its old place to its new as it is struck, and an inked arrow joins the pair while the row lasts, so
//! the swaps are seen. A blow struck out of its time tears its petal and turns it over, grey side up, with a
//! blot of ink. Round the rose, the garland is the table's score: an arc gilded for each touch held. A touch
//! lost turns the garland to soot and the petals come off one by one and fall into the chamber.
//!
//! The rose is as large as the screen allows, larger on a phone for its share of the short side; its petals
//! lie between the ropes as the ropes come down past it (each petal's span is the gap between two ropes as
//! the screen shows them), and the garland's arcs break where the ropes go through.

use crate::cut::{ellipse, hash, Kind, Look, Stand, CARD, INK};
use crate::game::COLOURS;
use crate::marks::{ease, numeral, BAND, GOLD};
use crate::scene::{angle, Pose, View};
use crate::tower::N;
use std::f32::consts::{PI, TAU};

/// A petal not yet struck in this row; the garland's bare wood; a torn petal's grey back; soot.
const UNLIT: [f32; 3] = [0.6, 0.45, 0.32];
const BARE: [f32; 3] = [0.38, 0.26, 0.17];
const BACK: [f32; 3] = [0.52, 0.5, 0.5];
const SOOT: [f32; 3] = [0.2, 0.19, 0.2];
/// A lost touch's petals as they fall: the card gone cold and grey-blue.
const SLATE: [f32; 3] = [0.36, 0.4, 0.47];
/// How long a petal takes to swing across to its new place (s).
const SWAP_S: f32 = 0.45;

/// Where the rose is: its centre and radius (pixels), and each place's angle and half the gap it has.
pub struct Layout {
    pub c: [f32; 2],
    pub r: f32,
    pub at: [f32; N],
    pub gap: [f32; N],
}

/// Rope `b`'s direction from the middle as the screen shows it (screen angles, y down).
fn rope_dir(v: &View, b: usize) -> f32 {
    let a = angle(b);
    (a.sin() * v.f[1]).atan2(a.cos() * v.f[0])
}

pub fn layout(v: &View, big: f32) -> Layout {
    let short = v.size[0].min(v.size[1]);
    let long = v.size[0].max(v.size[1]);
    // a phone's rose takes more of its short side than an iPad's
    let tall = ((long / short.max(1.0) - 1.33) / 0.83).clamp(0.0, 1.0);
    let r = short * (0.2 + 0.045 * tall) * (1.0 + 0.15 * ease(big));
    let mut at = [0.0; N];
    let mut gap = [0.0; N];
    for k in 0..N {
        // place k lies between ropes 3 + k and 4 + k: the lead between the 4th's and the 5th's, at the top
        let lo = rope_dir(v, (3 + k) % N);
        let g = (rope_dir(v, (4 + k) % N) - lo).rem_euclid(TAU);
        at[k] = lo + 0.5 * g;
        gap[k] = 0.5 * g;
    }
    Layout { c: v.c, r, at, gap }
}

/// From angle `a` to `b` by `u`, the short way round.
fn turn_to(a: f32, b: f32, u: f32) -> f32 {
    let d = (b - a + PI).rem_euclid(TAU) - PI;
    a + d * u
}

/// The rose: the garland, the petals of the row and their numbers, the swaps' arrows, the boss.
pub fn rose(st: &mut Stand, v: &View, pose: &Pose) {
    let l = layout(v, pose.big);
    let (c, r) = (l.c, l.r);
    garland(st, &l, pose);
    if pose.lost <= 0.0 && pose.big < 0.05 {
        swaps(st, &l, pose);
    }
    // the petals swinging across go on last, over the places they pass
    let moving = |k: usize| {
        let p = pose.places[k];
        p.lit && p.from != k && p.from < N && p.age < SWAP_S
    };
    for k in (0..N).filter(|&k| !moving(k)) {
        place(st, &l, pose, k);
    }
    for k in (0..N).filter(|&k| moving(k)) {
        place(st, &l, pose, k);
    }
    let boss = ellipse(c, [r * 0.26, r * 0.26], 18, 0.0);
    st.piece(&boss, c, 0.0, Look::wash([0.35, 0.45, 0.32], 61.0).ink(1.1));
    // the lead's place marked with a brass pin
    let lead = l.at[0];
    st.pin(
        [c[0] + 0.34 * r * lead.cos(), c[1] + 0.34 * r * lead.sin()],
        1.6,
    );
}

/// Place `k`'s petal: bare, struck (swinging across if it traded places, torn if out of time), or falling
/// off a lost touch's rose; its number and any blot.
fn place(st: &mut Stand, l: &Layout, pose: &Pose, k: usize) {
    let (c, r) = (l.c, l.r);
    let p = pose.places[k];
    let bell = p.bell.min(N - 1);
    let width = (0.7 * l.gap[k]).min(0.4);
    // a lost touch: each petal comes off in turn and falls towards the floor, nearer and larger
    let d = ((pose.lost - 0.07 * k as f32) / 0.5).clamp(0.0, 1.0);
    let fallen = d * d;
    let spin = (hash(k as f32, 9.0) - 0.5) * 5.0 * d;
    let cold = ease(pose.lost * 2.5);
    let mut a = l.at[k];
    let mut col = if !p.lit {
        UNLIT
    } else if pose.bells[bell].claimed {
        COLOURS[bell]
    } else {
        BAND
    };
    let mut reach = r * 0.92;
    let mut out = 0.0;
    let mut torn = false;
    // how far into a swing across (0 at either end, 1 midway), and which way its number steps aside
    let mut swing = 0.0;
    let mut aside = 0.0;
    if p.lit {
        let pop = 1.0 + 0.22 * (1.0 - p.age / 0.35).max(0.0);
        reach = r * pop;
        if p.from != k && p.from < N && p.age < SWAP_S {
            // trading places: it swings across from its place in the row before
            let u = p.age / SWAP_S;
            a = turn_to(l.at[p.from], l.at[k], ease(u));
            swing = (PI * u).sin();
            // the pair pass each other like two people in a doorway: the one coming up the row goes
            // outside, the one going down inside
            aside = if p.from == (k + N - 1) % N { 1.0 } else { -1.0 };
        }
        if !p.good {
            // struck out of its time: torn, knocked out of the rose and turned grey side up
            torn = true;
            // knocked askew, but never past the middle of the gap to its neighbour
            let knock = 0.45 * (hash(k as f32, p.age.floor()) - 0.2);
            a += knock.clamp(-0.5 * l.gap[k], 0.5 * l.gap[k]);
            out = 0.16 * r;
            col = BACK;
        }
    }
    for (x, s) in col.iter_mut().zip(SLATE) {
        *x += (s - *x) * cold;
    }
    let o = [
        c[0] + (out + 1.7 * r * fallen) * a.cos(),
        c[1] + (out + 1.7 * r * fallen) * a.sin(),
    ];
    let reach = reach * (1.0 + 1.4 * fallen);
    let mut pts = petal(o, reach, a, width);
    if torn {
        tear(&mut pts, k);
    }
    // a falling petal turns about its middle, its number with it
    let m = [o[0] + 0.6 * reach * a.cos(), o[1] + 0.6 * reach * a.sin()];
    let (sn, cs) = spin.sin_cos();
    let turned = |q: [f32; 2]| {
        let (x, y) = (q[0] - m[0], q[1] - m[1]);
        [m[0] + cs * x - sn * y, m[1] + sn * x + cs * y]
    };
    if spin != 0.0 {
        for q in pts.iter_mut() {
            *q = turned(*q);
        }
    }
    let inked = p.lit && pose.bells[bell].claimed;
    st.piece(
        &pts,
        o,
        a,
        Look::wash(col, 50.0 + k as f32)
            .ink(if inked { 1.6 } else { 1.0 })
            .wet(0.6),
    );
    if !p.lit {
        return;
    }
    let out_n = 0.64 + 0.2 * aside * swing;
    let at = turned([
        o[0] + out_n * reach * a.cos(),
        o[1] + out_n * reach * a.sin(),
    ]);
    let size = number_size(torn, swing, reach, out_n, l.gap[k]);
    let look = if pose.bells[bell].claimed && !torn {
        Look::wash(CARD, 60.0 + k as f32).kind(Kind::Card).ink(0.0)
    } else {
        Look::wash(INK, 60.0 + k as f32).kind(Kind::Ink).ink(0.0)
    };
    // upright for whoever reads it from the edge it points to: its top towards the middle
    numeral(st, bell + 1, at, size, a + spin + PI * 0.5, look);
    if torn {
        blot(
            st,
            turned([o[0] + reach * a.cos(), o[1] + reach * a.sin()]),
            r,
            k,
        );
    }
}

/// A petal's number's height (pixels), on a petal `reach` long, the number `out` of the way along it: a moving petal's drawn smaller (and
/// stepped aside, by its caller) so it clears its neighbour's as they pass, a torn one's smaller still, and
/// never wider than its own place's share of the ring, where the ropes crowd the petals together.
fn number_size(torn: bool, swing: f32, reach: f32, out: f32, gap: f32) -> f32 {
    let size = if torn {
        0.22
    } else {
        0.3 * (1.0 - 0.45 * swing)
    };
    (size * reach).min(2.0 * out * gap * reach)
}

/// A petal pointing along `a` from `c`, `r` pixels long, `w` its half-width (rad): a teardrop widest two
/// thirds out.
fn petal(c: [f32; 2], r: f32, a: f32, w: f32) -> Vec<[f32; 2]> {
    let n = 14;
    (0..n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let s = if t < 0.5 { t * 2.0 } else { 2.0 - t * 2.0 };
            let half = w * (PI * s).sin().max(0.0) * (1.0 - 0.3 * s);
            let dir = if t < 0.5 { 1.0 } else { -1.0 };
            let out = r * (0.3 + 0.7 * s);
            let ang = a + dir * half;
            [c[0] + out * ang.cos(), c[1] + out * ang.sin()]
        })
        .collect()
}

/// A torn edge: the card ripped across its outer half, in and out.
fn tear(pts: &mut [[f32; 2]], k: usize) {
    let n = pts.len();
    let m = pts
        .iter()
        .fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]);
    let m = [m[0] / n as f32, m[1] / n as f32];
    for (i, q) in pts.iter_mut().enumerate() {
        if (4..=10).contains(&i) {
            let bite = if i % 2 == 0 { 0.7 } else { 1.05 } + 0.15 * hash(k as f32, i as f32);
            *q = [m[0] + (q[0] - m[0]) * bite, m[1] + (q[1] - m[1]) * bite];
        }
    }
}

/// A splash of ink where a petal was struck out of its time.
fn blot(st: &mut Stand, at: [f32; 2], r: f32, k: usize) {
    let look = Look::wash(INK, 65.0 + k as f32).kind(Kind::Ink).ink(0.0);
    for j in 0..5 {
        let (h1, h2) = (
            hash(k as f32, 20.0 + j as f32),
            hash(k as f32, 30.0 + j as f32),
        );
        let a = TAU * h1;
        let d = r * 0.12 * h2 * (j > 0) as u8 as f32;
        let p = [at[0] + d * a.cos(), at[1] + d * a.sin()];
        let s = r * if j == 0 { 0.075 } else { 0.03 + 0.02 * h2 };
        st.painted(&ellipse(p, [s, s * 0.85], 9, a), p, 0.0, look);
    }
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

/// The swaps of the row being struck: an inked arrow, a head at each end, joining each pair of places
/// whose bells traded from the row before.
fn swaps(st: &mut Stand, l: &Layout, pose: &Pose) {
    let look = Look::wash(INK, 66.0).kind(Kind::Ink).ink(0.0);
    let w = 0.016 * l.r;
    for k in 0..N {
        let j = (k + 1) % N;
        let (p, q) = (pose.places[k], pose.places[j]);
        // the pair struck in this row, each where the other was
        if !(p.lit && q.lit && p.from == j && q.from == k) {
            continue;
        }
        let (a0, a1) = (l.at[k], turn_to(l.at[k], l.at[j], 1.0));
        // inked across the garland's wood, between the two petals
        let rr = 1.115 * l.r;
        let pad = 0.12 * (a1 - a0);
        let (b0, b1) = (a0 + pad, a1 - pad);
        st.painted(&arc(l.c, rr - w, rr + w, b0, b1), l.c, 0.0, look);
        for (tip, dir) in [(b0, -1.0f32), (b1, 1.0)] {
            let t = [l.c[0] + rr * tip.cos(), l.c[1] + rr * tip.sin()];
            // the head points along the arc, outward of its end
            let tan = tip + dir * PI * 0.5;
            let back = [t[0] - 0.09 * l.r * tan.cos(), t[1] - 0.09 * l.r * tan.sin()];
            let side = [0.06 * l.r * tip.cos(), 0.06 * l.r * tip.sin()];
            let head = [
                [t[0] + 0.03 * l.r * tan.cos(), t[1] + 0.03 * l.r * tan.sin()],
                [back[0] + side[0], back[1] + side[1]],
                [back[0] - side[0], back[1] - side[1]],
            ];
            st.painted(&head, t, 0.0, look);
        }
    }
}

/// The garland: eight arcs round the rose, broken where the ropes come down, gilded one a touch held; a
/// lost touch peels the gold and blackens the wood.
fn garland(st: &mut Stand, l: &Layout, pose: &Pose) {
    let (r0, r1) = (1.03 * l.r, 1.2 * l.r);
    let held = (pose.garland as usize).min(N);
    let soot = ease(pose.lost * 1.5);
    let mut wood = BARE;
    for (x, s) in wood.iter_mut().zip(SOOT) {
        *x += (s - *x) * soot;
    }
    for k in 0..N {
        let (a, half) = (l.at[k], l.gap[k] * 0.8);
        st.piece(
            &arc(l.c, r0, r1, a - half, a + half),
            l.c,
            0.0,
            Look::wash(wood, 70.0 + k as f32).kind(Kind::Wood).ink(1.0),
        );
        if k >= held {
            continue;
        }
        let mut g = if k + 1 == held { pose.gilding } else { 1.0 };
        g *= 1.0 - ease(pose.lost * 1.6);
        if g <= 0.01 {
            continue;
        }
        let (i0, i1) = (r0 + 0.12 * (r1 - r0), r1 - 0.12 * (r1 - r0));
        st.painted(
            &arc(l.c, i0, i1, a - half * g, a + half * g),
            l.c,
            0.0,
            Look::wash(GOLD, 80.0 + k as f32).kind(Kind::Gilt).ink(0.0),
        );
    }
}
