//! The flume, on cels as `cels.rs`: a madake culm split down its length, seen from the front and a
//! little above. Its far half's pale inside shows over the water; its near half is the round green skin,
//! lit along its shoulder and darkening under, its cut edge pale along the top, ringed at each node
//! (whose walls inside are knocked out so the water runs). Three lengths are laid each into the next,
//! the upper one's cut end pale across its wall, and the last one's open end, a crescent round its dark
//! hollow, pours into the tub. It rests in the forks of bamboo poles crossed and lashed.

use crate::cels::{add, shade, trough, Brush, Moment, INK, INK_C};
use crate::flume::{Flume, LENGTH};
use crate::look::View;

pub const BAMBOO: [f32; 4] = [0.44, 0.54, 0.25, 1.0];
pub const BAMBOO_DARK: [f32; 4] = [0.28, 0.34, 0.15, 1.0];
pub const BAMBOO_LIGHT: [f32; 4] = [0.70, 0.78, 0.48, 1.0];
pub const WATER: [f32; 4] = [0.16, 0.31, 0.46, 1.0];
const INSIDE: [f32; 4] = [0.74, 0.68, 0.48, 1.0];
const CUT: [f32; 4] = [0.96, 0.93, 0.78, 1.0];
const ROPE: [f32; 4] = [0.80, 0.72, 0.54, 1.0];
/// Where one length of bamboo lies into the next (fractions along the flume).
const JOINTS: [f64; 2] = [0.355, 0.68];
/// The near wall's cut edge and its round underside, across the flume (in trough half-widths).
const EDGE: f64 = -0.62;
const UNDER: f64 = -1.24;

/// The flume's stands: two bamboo poles crossed under the trough and lashed with rope where they cross,
/// their feet splayed on the boards, their tops a fork rising either side of the culm.
pub fn stands(b: &mut Brush, v: &View, f: &Flume) {
    let ground = v.h() * 0.76;
    let w = trough(v);
    let r = v.stage().1 * 0.0085;
    for (i, s) in [0.07, 0.5, 0.93].into_iter().enumerate() {
        let top = v.at(s, f.shown());
        let spread = v.stage().1 * (0.055 + 0.006 * i as f64);
        let cross = [top[0], (top[1] + w * 1.7).min(ground - r * 6.0)];
        let rise = w * 1.5;
        for e in [-1.0, 1.0] {
            let foot = [top[0] + e * spread, ground + (e * 0.7 + i as f64 * 0.4) * r];
            let k = ((cross[1] - (top[1] - rise)) / (foot[1] - cross[1]).max(1.0)).min(1.2);
            let head = [
                cross[0] + (cross[0] - foot[0]) * k,
                cross[1] + (cross[1] - foot[1]) * k,
            ];
            b.part(foot, head, r * 1.08, r * 0.9, BAMBOO_DARK);
            b.wash(
                add(foot, [-0.5, 0.0], r * 0.4),
                add(head, [-0.5, 0.0], r * 0.4),
                r * 0.22,
                r * 0.2,
                [0.50, 0.58, 0.32, 0.8],
            );
            // its nodes, and the cut at its top
            for kk in [0.22, 0.5, 0.78] {
                let p = [
                    foot[0] + (head[0] - foot[0]) * kk,
                    foot[1] + (head[1] - foot[1]) * kk,
                ];
                b.line(
                    [p[0] - r * 1.1, p[1]],
                    [p[0] + r * 1.1, p[1]],
                    r * 0.22,
                    INK_C,
                );
            }
            b.disc(head, r * 0.55, CUT);
        }
        // the rope's lashing where they cross: turns round both poles
        for k in 0..4 {
            let y = cross[1] + (k as f64 - 1.5) * r * 0.8;
            b.line(
                [cross[0] - r * 1.7, y - r * 0.5],
                [cross[0] + r * 1.7, y + r * 0.5],
                r * 0.5 + INK * 0.6,
                INK_C,
            );
            b.line(
                [cross[0] - r * 1.7, y - r * 0.5],
                [cross[0] + r * 1.7, y + r * 0.5],
                r * 0.42,
                ROPE,
            );
        }
    }
}

/// The inside of the split culm (its far half, pale, lit where it rises to its cut edge) and the water
/// running in its hollow, thinner the faster it runs, the light on it carried at its speed.
pub fn trough_back(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    let sl = f.shown();
    let (a, z) = (v.at(-0.01, sl), v.at(1.0, sl));
    let (d, n) = View::along(sl);
    let w = trough(v);
    let len = v.stage().1 * 0.94;
    // the far half: its cut edge, then its inside, darker down into the hollow
    b.line(
        add(a, n, w * 0.62),
        add(z, n, w * 0.62),
        w * 0.11 + INK,
        INK_C,
    );
    b.line(add(a, n, w * 0.62), add(z, n, w * 0.62), w * 0.1, CUT);
    b.line(
        add(a, n, w * 0.1),
        add(z, n, w * 0.1),
        w * 0.48,
        shade(INSIDE),
    );
    b.wash(
        add(a, n, w * 0.36),
        add(z, n, w * 0.36),
        w * 0.16,
        w * 0.14,
        INSIDE,
    );
    // the water in the hollow: deep and slow, or thin and quick (the same water let in)
    let depth = (w * 0.42 * (1.25 / f.water.max(0.5)).sqrt()).clamp(w * 0.3, w * 0.48);
    let wc = -0.22 * w;
    b.line(add(a, n, wc), add(z, n, wc), depth, WATER);
    b.wash(
        add(a, n, wc + depth * 0.4),
        add(z, n, wc + depth * 0.4),
        depth * 0.35,
        depth * 0.35,
        [0.34, 0.52, 0.66, 0.6],
    );
    // the light on the water: long soft glints fixed to the water, so they run at its speed, and longer
    // the faster it runs
    let spacing = 0.07;
    let run = f.t * f.water / LENGTH;
    let streak = (f.water / LENGTH * 0.3).clamp(0.02, 0.09);
    let mut s = run.rem_euclid(spacing) - spacing;
    while s < 1.0 {
        let k = (s / spacing - run / spacing).round();
        let lane = ((k * 1.37).sin() * 0.35 + 0.1) * depth + wc;
        let s0 = s.clamp(0.0, 1.0);
        let s1 = (s + streak * (0.6 + 0.4 * (k * 2.1).sin().abs())).clamp(0.0, 1.0);
        if s1 > s0 {
            let p = add(v.at(s0, sl), n, lane);
            let q = add(v.at(s1, sl), n, lane + depth * 0.1);
            b.wash(p, q, depth * 0.06, depth * 0.2, [0.80, 0.90, 0.97, 0.32]);
        }
        s += spacing;
    }
    // where the water drops from one length into the next: a pale lip, foaming a little
    for j in JOINTS {
        let p = v.at(j, sl);
        let wob = ((m.drawing as f64) * 1.9 + j * 20.0).sin() * 0.2;
        let o = add(p, d, 0.012 * len);
        b.wash(
            add(o, n, wc - depth * 0.5),
            add(o, n, wc + depth * (0.6 + wob)),
            depth * 0.2,
            depth * 0.25,
            [0.86, 0.93, 0.98, 0.55],
        );
    }
}

/// A cut end of the culm, as the cartoonist cheats it round toward us: a pale crescent of cut wall from
/// the far half's edge down round the hollow and up to the near half's edge, the hollow dark inside it:
/// the open end where the water leaves.
fn crescent(b: &mut Brush, v: &View, at: [f64; 2], sl: f64) {
    let (d, n) = View::along(sl);
    let w = trough(v);
    let c = add(at, n, (UNDER - EDGE) * 0.5 * w);
    let rn = (-EDGE - UNDER) * 0.5 * w;
    let rd = w * 0.34;
    let pt = |phi: f64| add(add(c, n, rn * phi.sin()), d, rd * phi.cos());
    // from the far edge (at the top) round the upstream side and the bottom to the near edge
    let near = ((EDGE * w - (UNDER - EDGE) * 0.5 * w) / rn)
        .clamp(-1.0, 1.0)
        .asin();
    let (from, to) = (std::f64::consts::FRAC_PI_2, std::f64::consts::TAU + near);
    b.disc(c, rd.min(rn) * 0.9, [0.10, 0.12, 0.10, 1.0]);
    for i in 0..7 {
        let phi = from + (to - from) * (i as f64 + 0.5) / 7.0;
        b.line(c, pt(phi), w * 0.14, [0.10, 0.12, 0.10, 1.0]);
    }
    let steps = 14;
    for pass in 0..2 {
        for i in 0..steps {
            let p0 = pt(from + (to - from) * i as f64 / steps as f64);
            let p1 = pt(from + (to - from) * (i + 1) as f64 / steps as f64);
            if pass == 0 {
                b.line(p0, p1, w * 0.1 + INK, INK_C);
            } else {
                b.line(p0, p1, w * 0.1, CUT);
            }
        }
    }
}

/// The trough's near half: the culm's round green skin, lit along its shoulder and darker under, its cut
/// edge pale on top, ringed at its nodes; the cut ends of the lengths where they lie into each other,
/// and the open end at the foot.
pub fn trough_front(b: &mut Brush, v: &View, f: &Flume) {
    let sl = f.shown();
    let (a, z) = (v.at(-0.01, sl), v.at(1.0, sl));
    let (d, n) = View::along(sl);
    let w = trough(v);
    let len = v.stage().1 * 0.94;
    let mid = (EDGE + UNDER) * 0.5;
    let half = (EDGE - UNDER) * 0.5;
    b.part(
        add(a, n, mid * w),
        add(z, n, mid * w),
        half * w,
        half * w,
        BAMBOO,
    );
    // the skin's roundness: lit along its shoulder, shadowed underneath, a gloss on the light
    b.wash(
        add(a, n, (UNDER + 0.12) * w),
        add(z, n, (UNDER + 0.12) * w),
        w * 0.1,
        w * 0.12,
        [0.16, 0.20, 0.08, 0.7],
    );
    b.wash(
        add(a, n, (EDGE - 0.16) * w),
        add(z, n, (EDGE - 0.16) * w),
        w * 0.08,
        w * 0.1,
        BAMBOO_LIGHT,
    );
    b.wash(
        add(a, n, (EDGE - 0.2) * w),
        add(z, n, (EDGE - 0.2) * w),
        w * 0.015,
        w * 0.03,
        [0.95, 0.97, 0.88, 0.7],
    );
    // the cut edge, pale, along its top
    b.line(
        add(a, n, EDGE * w),
        add(z, n, EDGE * w),
        w * 0.08 + INK,
        INK_C,
    );
    b.line(add(a, n, EDGE * w), add(z, n, EDGE * w), w * 0.065, CUT);
    // nodes: a ring round the skin, a little proud of it, dark under a light ridge
    let mut s = 0.06;
    while s < 0.99 {
        let p = v.at(s, sl);
        b.part(
            add(p, n, (EDGE - 0.04) * w),
            add(p, n, (UNDER - 0.04) * w),
            w * 0.06,
            w * 0.06,
            BAMBOO_DARK,
        );
        let p2 = add(p, d, w * 0.1);
        b.line(
            add(p2, n, (EDGE - 0.08) * w),
            add(p2, n, (UNDER + 0.06) * w),
            w * 0.03,
            BAMBOO_LIGHT,
        );
        s += 0.15;
    }
    // where one length lies into the next: the upper one's cut end across its wall, a shadow under it
    for j in JOINTS {
        let p = add(v.at(j, sl), d, -0.004 * len);
        let q = add(p, d, w * 0.14);
        b.wash(
            add(q, n, (EDGE - 0.05) * w),
            add(q, n, (UNDER + 0.05) * w),
            w * 0.06,
            w * 0.08,
            [0.10, 0.12, 0.06, 0.7],
        );
        b.part(
            add(p, n, (EDGE + 0.06) * w),
            add(p, n, (UNDER - 0.02) * w),
            w * 0.075,
            w * 0.075,
            CUT,
        );
    }
    crescent(b, v, z, sl);
}
