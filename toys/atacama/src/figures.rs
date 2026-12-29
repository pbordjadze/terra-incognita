//! The figures, as Cristiani made his: drawn in black line on white card, cut out, and joined where they
//! move with a knot of thread, so a limb turns about its knot and the rest of the figure stays as cut.
//! Where a face changed he cut several heads and swapped them; so does a flower here: its bud, its half-
//! open head, its open one and its head gone over are four cut pieces, not one stretched (`Head`).
//!
//! Each piece's card is a grey, as the orthochromatic film saw it: blind to red, so a red añañuca prints
//! near black, the yellow form of the pata de guanaco darker than the purple, the blue suspiro pale.

use crate::bloom::Kind;
use crate::cut::{ellipse, Ink, Look, Stand};
use std::f32::consts::{PI, TAU};

/// The card a kind's petals were cut from (its grey on orthochromatic film).
pub fn petal_tone(kind: Kind) -> f32 {
    match kind {
        Kind::Purple => 0.66,
        Kind::Yellow => 0.52,
        Kind::Ananuca => 0.16,
        Kind::Suspiro => 0.86,
    }
}

/// A stalk and leaf's card (green, mid-grey on the film); the ink's black; a knot of thread.
pub const GREEN: f32 = 0.44;
pub const INK: f32 = 0.06;

/// Each kind's stencil dye (a multiplier on the print, twice the sheet): the pata de guanaco's magenta
/// and yellow, the añañuca's red, the suspiro's white.
pub fn dye(kind: Kind, h: Head) -> Option<[f32; 3]> {
    let c = match kind {
        Kind::Purple => [1.5, 0.45, 1.25],
        Kind::Yellow => [1.25, 1.5, 0.3],
        Kind::Ananuca => [1.9, 0.55, 0.5],
        Kind::Suspiro => [1.0, 1.1, 1.35],
    };
    let k = match h {
        Head::Open | Head::Half => 1.0,
        Head::Over => 0.55,
        Head::Bud | Head::Dry => return None,
    };
    Some(c.map(|v| 1.0 + (v - 1.0) * k))
}

/// Which cut head is on the stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    Bud,
    Half,
    Open,
    Over,
    Dry,
}

/// The outline of one head, `r` its open radius (px), facing the eye a little from above.
pub fn head(kind: Kind, h: Head, c: [f32; 2], r: f32, turn: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    let (petals, notch) = match kind {
        Kind::Ananuca => (6, 0.0),
        Kind::Suspiro => (5, 0.25),
        _ => (5, 0.45),
    };
    let (rr, squash, depth) = match h {
        Head::Bud => (0.24f32, 2.4f32, 0.1f32),
        Head::Half => (0.68, 1.15, 0.35),
        Head::Open => (1.0, 0.62, 1.0),
        Head::Over => (0.72, 0.7, 0.55),
        Head::Dry => (0.4, 1.2, 0.3),
    };
    // a small head is cut in fewer snips
    let per = if r > 12.0 { 4 } else { 3 };
    let n = petals * per;
    for k in 0..n {
        let a = turn + TAU * k as f32 / n as f32;
        // each petal a lobe: wide at its tip, notched in its middle (Cistanthe's broad petals)
        let ph = (k % per) as f32 / per as f32;
        let lobe = (ph * PI).sin();
        let mut rad = r * rr * (1.0 - depth * 0.55 + depth * 0.55 * lobe);
        if per == 4 && k % 4 == 2 {
            rad *= 1.0 - notch * depth * 0.4;
        }
        if kind == Kind::Ananuca && h == Head::Open {
            // a lily's trumpet seen from the side: longer up than across
            rad *= 1.0 + 0.35 * a.sin().abs();
        }
        out.push([
            c[0] + rad * a.cos(),
            c[1] + rad * a.sin() * squash.min(1.0) * 0.85,
        ]);
    }
    if h == Head::Bud || h == Head::Dry {
        // a bud stands up: stretch it upward
        for p in out.iter_mut() {
            p[1] = c[1] + (p[1] - c[1]) * squash;
            p[0] = c[0] + (p[0] - c[0]) * 0.6;
        }
    }
}

/// A flower: its stalk from the ground at `foot` to its head at `top`, a leaf or two, the head cut
/// with its black line round it, and its heart. `r` is the open head's radius in px; `seed` the card's.
#[allow(clippy::too_many_arguments)] // a figure's place, size, kind, cut head, sway and card
pub fn flower(
    st: &mut Stand,
    work: &mut Vec<[f32; 2]>,
    kind: Kind,
    h: Head,
    foot: [f32; 2],
    top: [f32; 2],
    r: f32,
    seed: f32,
) {
    let big = r > 9.0 * st.ppp;
    let shadow = r > 7.0 * st.ppp;
    // the stalk: two strips of card, knotted at the knee
    let knee = [
        foot[0] + (top[0] - foot[0]) * 0.45 + r * 0.08,
        foot[1] + (top[1] - foot[1]) * 0.5,
    ];
    let w = (r * 0.16).max(0.6 * st.ppp);
    let stalk = if h == Head::Dry { 0.3 } else { GREEN };
    if r > 2.5 * st.ppp {
        if big {
            for (a, b) in [(foot, knee), (knee, top)] {
                let q = crate::cut::bar(a, b, w);
                st.fan(mid(a, b), &q, 0.0, Look::plain(stalk, seed), 1.0, shadow);
                // the stalk covers the stencils of the heads behind it: no dye on it
                crate::stencil::cut(&mut st.dye, mid(a, b), &q, [1.0; 3]);
            }
        } else {
            let q = crate::cut::bar(foot, top, w);
            st.fan(
                mid(foot, top),
                &q,
                0.0,
                Look::plain(stalk, seed),
                1.0,
                shadow,
            );
            if r > 5.0 * st.ppp {
                crate::stencil::cut(&mut st.dye, mid(foot, top), &q, [1.0; 3]);
            }
        }
        // a leaf at the foot
        if r > 8.0 * st.ppp && h != Head::Dry {
            leaf(
                st,
                work,
                foot,
                r * 0.8,
                if seed.fract() < 0.5 { -0.5 } else { 0.5 } + PI,
                seed,
            );
        }
    }
    let turn = (seed * 7.0).fract() * TAU;
    let tone = match h {
        Head::Dry => 0.34,
        Head::Over => petal_tone(kind) * 0.8 + 0.12,
        Head::Bud => GREEN * 0.7 + petal_tone(kind) * 0.3,
        _ => petal_tone(kind),
    };
    if r > 3.0 * st.ppp {
        // the black line drawn round it before it was cut: cut a hair outside the line
        head(kind, h, top, r + 1.8 * st.ppp, turn, work);
        tilt(work, top, seed);
        st.fan(top, work, 0.0, Look::plain(INK, seed), 1.0, shadow);
    }
    head(kind, h, top, r, turn, work);
    tilt(work, top, seed);
    let ink = if big { Ink::Veins } else { Ink::None };
    st.fan(
        top,
        work,
        turn,
        Look::inked(tone, ink, 0.8, seed),
        1.0,
        false,
    );
    if let Some(col) = dye(kind, h) {
        crate::stencil::cut(&mut st.dye, top, work, col);
    }
    if matches!(h, Head::Open | Head::Over) && r > 4.0 * st.ppp {
        // the heart: a ring of stamens, cut from darker card
        let hr = r * if kind == Kind::Ananuca { 0.18 } else { 0.26 };
        let heart = ellipse(top, [hr, hr * 0.62], 8, seed);
        st.fan(
            top,
            &heart,
            0.0,
            Look::inked(0.24, Ink::Dots, 1.0, seed),
            1.0,
            false,
        );
    }
}

/// Some heads turned on their stalks: squashed toward the eye and leaning, the same for the head and
/// its line.
fn tilt(work: &mut [[f32; 2]], c: [f32; 2], seed: f32) {
    if crate::cut::hash(seed, 8.0) > 0.45 {
        return;
    }
    let s = 0.5 + 0.4 * crate::cut::hash(seed, 9.0);
    let shear = (crate::cut::hash(seed, 10.0) - 0.5) * 0.8;
    for p in work.iter_mut() {
        let dy = (p[1] - c[1]) * s;
        p[0] += dy * shear;
        p[1] = c[1] + dy;
    }
}

/// A stalk the guanaco has cropped: a short strip of card, bitten off at a slant.
pub fn stub(st: &mut Stand, foot: [f32; 2], top: [f32; 2], r: f32, seed: f32) {
    let w = (r * 0.16).max(0.6 * st.ppp);
    let end = [
        foot[0] + (top[0] - foot[0]) * 0.35,
        foot[1] + (top[1] - foot[1]) * 0.35,
    ];
    let q = crate::cut::bar(foot, end, w);
    st.fan(
        mid(foot, end),
        &q,
        0.0,
        Look::plain(GREEN, seed),
        1.0,
        false,
    );
}

/// Petals dropped round a flower gone over (`t` how far through it is): more of them as it goes, each
/// a loose snip of its card on the sand, its colour fading.
pub fn petals(st: &mut Stand, kind: Kind, foot: [f32; 2], r: f32, t: f32, seed: f32) {
    if r < 4.0 * st.ppp {
        return;
    }
    let n = ((t * 5.0) as usize + 1).min(4);
    let col = dye(kind, Head::Over);
    for k in 0..n {
        let f = seed + k as f32 * 7.3;
        let c = [
            foot[0] + (crate::cut::hash(f, 1.0) - 0.5) * r * 2.6,
            foot[1] + (crate::cut::hash(f, 2.0) - 0.3) * r * 0.5,
        ];
        let p = ellipse(c, [r * 0.24, r * 0.1], 6, crate::cut::hash(f, 3.0) * PI);
        st.fan(
            c,
            &p,
            0.0,
            Look::plain(petal_tone(kind) * 0.85 + 0.1, f),
            1.0,
            false,
        );
        if let Some(col) = col {
            crate::stencil::cut(&mut st.dye, c, &p, col);
        }
    }
}

/// A knot of thread where two pieces are sewn.
pub fn knot(st: &mut Stand, c: [f32; 2], r: f32, seed: f32) {
    // a small twist of dark thread: seen up close, not a dot on every joint
    let r = (r * 0.6).max(0.8 * st.ppp);
    let k = ellipse(c, [r, r], 6, seed);
    st.fan(c, &k, 0.0, Look::plain(INK + 0.1, seed), 1.0, false);
}

/// A leaf of the rosette: a long strip pointed at its end, its midrib drawn.
pub fn leaf(st: &mut Stand, work: &mut Vec<[f32; 2]>, at: [f32; 2], len: f32, a: f32, seed: f32) {
    work.clear();
    let (s, c) = a.sin_cos();
    for k in 0..10 {
        let t = k as f32 / 9.0;
        let side = if k < 5 { 1.0 } else { -1.0 };
        let tt = if k < 5 { t * 2.0 } else { 2.0 - t * 2.0 }.clamp(0.0, 1.0);
        let along = len * tt;
        let half = len * 0.17 * (tt * PI).sin() * side;
        work.push([
            at[0] + c * along - s * half,
            at[1] + (s * along + c * half) * 0.45,
        ]);
    }
    st.fan(
        [at[0] + c * len * 0.5, at[1] + s * len * 0.22],
        work,
        a,
        Look::inked(GREEN + 0.04, Ink::Leaf, 0.7, seed),
        1.0,
        len > 6.0 * st.ppp,
    );
}

/// A bee (an Andean bee, much bigger than life so it can be seen): a striped body sewn to two wings
/// that flap between two cut positions, one each drawing.
pub fn bee(st: &mut Stand, c: [f32; 2], r: f32, flap: bool, facing: f32, seed: f32) {
    let ppp = st.ppp;
    let r = r.max(2.2 * ppp);
    let lift = if flap { -0.9 } else { -0.25 };
    for side in [-1.0f32, 1.0] {
        let a = -PI / 2.0 + side * (0.5 + lift * 0.3);
        let wc = [
            c[0] + side * r * 0.3 + a.cos() * r * 0.7,
            c[1] + a.sin() * r * 0.9,
        ];
        let wing = ellipse(wc, [r * 0.55, r * 0.9], 8, a);
        st.fan(
            wc,
            &wing,
            a,
            Look::inked(0.9, Ink::Lines, 0.25, seed),
            0.75,
            false,
        );
    }
    let body = ellipse(c, [r * 1.05, r * 0.6], 10, 0.0);
    st.fan(
        c,
        &body,
        facing,
        Look::inked(0.22, Ink::Lines, 0.0, seed),
        1.0,
        true,
    );
    // its stripes: two pale bands across
    for k in [-0.25f32, 0.2] {
        let b = crate::cut::bar(
            [c[0] + k * r * facing.cos().signum(), c[1] - r * 0.5],
            [c[0] + k * r * facing.cos().signum(), c[1] + r * 0.5],
            r * 0.22,
        );
        st.fan(
            [c[0] + k * r, c[1]],
            &b,
            0.0,
            Look::plain(0.6, seed),
            1.0,
            false,
        );
    }
    crate::stencil::cut(&mut st.dye, c, &body, [1.0; 3]);
}

/// A rain cloud cut from grey card with its underside hatched, `w` px across.
pub fn cloud(st: &mut Stand, c: [f32; 2], w: f32, dark: f32, seed: f32) -> f32 {
    let mut pts = Vec::with_capacity(40);
    let n = 28;
    for k in 0..n {
        let a = TAU * k as f32 / n as f32;
        let bump = if a.sin() < 0.0 {
            1.0 + 0.22 * ((a * 5.0 + seed * 3.0).sin()).abs()
        } else {
            0.92
        };
        pts.push([
            c[0] + w * 0.5 * a.cos() * bump,
            c[1] + w * 0.2 * a.sin() * bump,
        ]);
    }
    // the drawn line round it first: the same card cut a hair larger, in ink
    let line = st.ppp * 1.6;
    let rim: Vec<[f32; 2]> = pts
        .iter()
        .map(|p| {
            let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            [p[0] + dx / l * line, p[1] + dy / l * line]
        })
        .collect();
    st.fan(c, &rim, 0.0, Look::plain(INK, seed), 1.0, false);
    st.piece(
        &pts,
        c,
        0.0,
        Look::inked(0.86 - 0.35 * dark, Ink::Lines, 0.5 * dark + 0.15, seed),
    );
    c[1] + w * 0.18
}

fn mid(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}
