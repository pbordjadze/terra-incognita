//! The ground cut away, as a technical film showed it: the beds in the conventions of a geological
//! section (clay as rows of dashes, sand as a stipple, the oil sand darker), dragged down around the
//! pipe; the pipe of mud breccia rising from the chamber of mud far below, branching to the little
//! gryphon and the salse; the gas in it as white paper slugs moved up a step every drawing, and
//! dashed arrows beside it the way the period's diagrams drew a flow. Not to scale.

use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::mud::{Kind, GAS};
use crate::scene::{Shot, INK};

/// Where the pipe branches to the little vents, as a depth (0 the cut's top, 1 its foot).
const BRANCH: f32 = 0.42;
/// The chamber's middle, as a depth.
const CHAMBER: f32 = 0.9;

/// The beds from the top down: where each starts (depth), its paper and its ink.
const BEDS: [(f32, f32, Ink, f32); 6] = [
    (0.0, 0.74, Ink::Clay, 0.35),
    (0.14, 0.86, Ink::Sand, 0.35),
    (0.3, 0.68, Ink::Clay, 0.4),
    (0.47, 0.52, Ink::Sand, 0.7),
    (0.62, 0.7, Ink::Clay, 0.35),
    (0.78, 0.5, Ink::Clay, 0.5),
];

fn sag(s: &Shot, x: f32, d: f32) -> f32 {
    let at = &s.at;
    let k = (x - at.cx) / (0.42 * at.w);
    0.07 * (at.h - at.face) * d.min(0.85) * (-k * k).exp()
}

/// Where the pipe's middle is at depth `d` (it leans and swells a little, the way real ones do).
pub fn pipe(s: &Shot, d: f32) -> [f32; 2] {
    let at = &s.at;
    [
        at.cx + at.ppm * (0.18 * (d * 5.0).sin() * d),
        at.deep(d * CHAMBER),
    ]
}

/// Where a slug going to vent `vent` is at depth `d`.
fn path(s: &Shot, vent: usize, d: f32) -> [f32; 2] {
    if vent == 0 || d >= BRANCH {
        return pipe(s, d);
    }
    let from = pipe(s, BRANCH);
    let to = [s.at.vent(s.mud, vent)[0], s.at.face];
    let u = 1.0 - d / BRANCH;
    [
        from[0] + (to[0] - from[0]) * u,
        from[1] + (to[1] - from[1]) * u,
    ]
}

/// The section's still pieces: the beds, the pipes and the block's edge (laid once, `Stand::still`).
pub fn ground(s: &Shot, st: &mut Stand) {
    beds(s, st);
    pipes(s, st);
    let at = &s.at;
    // the block's front edge, a ruled line of ink
    st.flat(
        &bar([0.0, at.face], [at.w, at.face], 2.2 * at.ppp),
        [0.0, at.face],
        0.0,
        Look::plain(INK, 3.0),
        1.0,
    );
}

/// The section's moving pieces: the chamber swelling, the gas, the arrows.
pub fn lay(s: &Shot, st: &mut Stand) {
    chamber(s, st);
    pocket(s, st);
    slugs(s, st);
    arrows(s, st);
}

fn beds(s: &Shot, st: &mut Stand) {
    let at = &s.at;
    let n = 24;
    for (k, &(d0, tone, ink, inked)) in BEDS.iter().enumerate() {
        let d1 = BEDS.get(k + 1).map_or(1.05, |b| b.0);
        let mut out = Vec::with_capacity(2 * n + 2);
        for i in 0..=n {
            let x = at.w * i as f32 / n as f32;
            out.push([
                x,
                at.deep(d0)
                    + sag(s, x, d0)
                    + if k == 0 {
                        0.0
                    } else {
                        3.0 * (x * 0.013 + k as f32).sin() * at.ppp
                    },
            ]);
        }
        for i in (0..=n).rev() {
            let x = at.w * i as f32 / n as f32;
            out.push([x, at.deep(d1) + sag(s, x, d1) + 4.0 * at.ppp]);
        }
        let top = at.deep(d0);
        if k == 0 {
            st.flat(
                &out,
                [0.0, top],
                0.0,
                Look::inked(tone, ink, inked, 200.0 + k as f32),
                1.0,
            );
        } else {
            st.piece(
                &out,
                [0.0, top],
                0.0,
                Look::inked(tone, ink, inked, 200.0 + k as f32),
            );
        }
    }
}

fn chamber(s: &Shot, st: &mut Stand) {
    let at = &s.at;
    let swell = 1.0 + 0.05 * (s.mud.surge - 1.0).min(5.0);
    let c = [at.cx, at.deep(CHAMBER + 0.04)];
    let r = [0.36 * at.w * swell, 0.1 * (at.h - at.face) * swell];
    st.piece(
        &ellipse(c, r, 28, 0.1),
        c,
        0.0,
        Look::inked(0.3, Ink::Breccia, 0.6, 220.0),
    );
}

fn pipes(s: &Shot, st: &mut Stand) {
    let at = &s.at;
    let n = 20;
    let half = |d: f32| at.ppm * (0.2 + 0.07 * (1.0 - d) + 0.03 * (d * 9.0).sin());
    let mut left = Vec::with_capacity(2 * n + 2);
    let mut right = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let d = i as f32 / n as f32;
        let c = pipe(s, d);
        left.push([c[0] - half(d), c[1]]);
        right.push([c[0] + half(d), c[1]]);
    }
    left.push([at.cx + half(1.0), at.deep(1.0)]);
    left.extend(right.into_iter().rev());
    let top = pipe(s, 0.0);
    left[0][1] = at.face;
    let last = left.len() - 1;
    left[last][1] = at.face;
    st.piece(
        &left,
        top,
        0.0,
        Look::inked(0.36, Ink::Breccia, 0.55, 230.0),
    );
    for vent in [1usize, 2] {
        let a = pipe(s, BRANCH);
        let b = [at.vent(s.mud, vent)[0], at.face];
        let w = at.ppm
            * if s.mud.vents[vent].kind == Kind::Salse {
                0.2
            } else {
                0.13
            };
        st.piece(
            &bar(a, b, w),
            a,
            0.0,
            Look::inked(0.38, Ink::Breccia, 0.5, 240.0 + vent as f32),
        );
    }

}

fn pocket(s: &Shot, st: &mut Stand) {
    let at = &s.at;
    let top = pipe(s, 0.0);
    let half0 = at.ppm * (0.2 + 0.07);
    // gas sealed in under a held crater: a white pocket at the pipe's top, swelling
    let v = &s.mud.vents[0];
    if v.held && v.gas > 0.0 {
        let r = (v.dome * 1.6 * at.ppm).min(half0 * 2.2);
        let c = [top[0], at.face + r * 0.6];
        st.piece(
            &ellipse(c, [r * 0.9, r * 0.6], 18, 0.0),
            c,
            0.0,
            Look::plain(0.97, 250.0),
        );
    }
}

fn slugs(s: &Shot, st: &mut Stand) {
    let at = &s.at;
    for g in &s.mud.slugs {
        let c = path(s, g.vent, g.depth);
        // they swell as they rise and the pressure on them falls
        let r = g.size.cbrt() * at.ppm * (0.55 + 0.6 * (1.0 - g.depth));
        let wob = 0.15 * (g.seed + s.mud.t * 3.0).sin();
        let c = [c[0] + wob * r, c[1]];
        let o = ellipse(c, [r * 0.8, r * 1.05], 12, g.seed);
        st.piece(&o, c, 0.0, Look::plain(0.97, 300.0 + g.seed));
    }
}

/// Dashed arrows up either side of the pipe, stepping up a dash each drawing, while gas comes.
fn arrows(s: &Shot, st: &mut Stand) {
    if !s.mud.on[GAS] {
        return;
    }
    let at = &s.at;
    let ink = Look::plain(INK, 5.0);
    let w = 1.6 * at.ppp;
    let dash = 0.045;
    let step = (s.drawing / 2) as f32 * 0.012 * s.mud.surge.min(4.0);
    for side in [-1.0f32, 1.0] {
        let off = side * at.ppm * 0.55;
        for k in 0..10 {
            let d = 1.0 - ((k as f32 * 0.1 + step) % 1.0);
            if !(0.08..0.8).contains(&d) {
                continue;
            }
            let p = pipe(s, d);
            let q = pipe(s, d - dash);
            let (a, b) = ([p[0] + off, p[1]], [q[0] + off, q[1]]);
            st.flat(&bar(a, b, w), a, 0.0, ink, 0.9);
            if k % 3 == 0 {
                let hs = 5.0 * at.ppp;
                let head = [
                    [b[0] - hs, b[1] + hs * 1.2],
                    [b[0], b[1] - hs * 0.3],
                    [b[0] + hs, b[1] + hs * 1.2],
                ];
                st.flat(&head, b, 0.0, ink, 0.9);
            }
        }
    }
    let _ = hash;
}
