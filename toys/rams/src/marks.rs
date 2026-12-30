//! The players' marks, painted on each sheet in their ram's own colours (`ram::TEAM`): the score, a horn's
//! curl on a dark round for each round to win, filled in its ram's horn colour as it's won (painted in,
//! curling round, with a swell); and the mark under each thumb, a ring that curls full round as the ram
//! rears (full: it's up, and goes when let go) and trembles as the hold tires it. With no finger down it waits at the middle of its
//! half, pale, and fills as that side's own ram backs: hold here.

use crate::brush::{hex, mix, Hand};
use std::f64::consts::{PI, TAU};

/// A horn's curl: a spiral of strokes thinning as it winds in, painted as far as `upto` (0..1).
#[allow(clippy::too_many_arguments)] // where, how big, which way, its colours, how far
pub fn curl(
    h: &mut Hand,
    c: [f64; 2],
    r: f64,
    angle: f64,
    col: [f32; 3],
    under: [f32; 3],
    cover: f64,
    upto: f64,
) {
    let n = 14;
    let last = (upto.clamp(0.0, 1.0) * n as f64).ceil() as usize;
    let at = |k: usize| {
        let u = k as f64 / n as f64;
        let a = angle + 0.6 + u * 1.7 * PI;
        let rr = r * (1.0 - 0.55 * u);
        ([c[0] + a.cos() * rr, c[1] + a.sin() * rr], u)
    };
    h.wash = 1.0;
    h.rag = 0.12;
    h.dry = 0.0;
    for (pass, colour, wk) in [(0, under, 1.0), (1, col, 0.62)] {
        for k in 0..last {
            let ((p, u), (q, _)) = (at(k), at(k + 1));
            let w = (r * 0.34 * (1.0 - 0.6 * u) + 1.0) * wk;
            // the lit pass a little toward the curl's outside
            let o = if pass == 1 { 0.12 * r * (1.0 - u) } else { 0.0 };
            let (a0, a1) = (
                angle + 0.6 + u * 1.7 * PI,
                angle + 0.6 + (u + 1.0 / n as f64) * 1.7 * PI,
            );
            let p = [p[0] + a0.cos() * o, p[1] + a0.sin() * o];
            let q = [q[0] + a1.cos() * o, q[1] + a1.sin() * o];
            h.stroke(p, q, w, colour, cover);
        }
    }
}

/// A round wash of `col` (a disc the mark sits on).
pub fn disc(h: &mut Hand, c: [f64; 2], r: f64, col: [f32; 3], cover: f64, ppp: f64) {
    let pts: Vec<[f64; 2]> = (0..20)
        .map(|k| {
            let a = k as f64 / 20.0 * TAU;
            [c[0] + a.cos() * r, c[1] + a.sin() * r]
        })
        .collect();
    h.shape(&pts, [1.0, 0.0], (r * 0.3).max(ppp), |_, _| col, cover);
}

/// One score mark: its dark round, and its horn, ghosted until won, painted in as it's won (`since` the
/// win, s), swelling with the match's winner (`beat` 0..1).
#[allow(clippy::too_many_arguments)] // where, which way, whose, its state and the time
pub fn score(
    h: &mut Hand,
    c: [f64; 2],
    r: f64,
    angle: f64,
    team: [u32; 4],
    won: bool,
    since: f64,
    beat: f64,
    ppp: f64,
) {
    let (horn, horn_shade, dark) = (
        hex(team[2]),
        hex(team[3]),
        crate::brush::scale(hex(team[1]), 0.8),
    );
    // painted in over half a second, swelling as it lands
    let fresh = if won {
        (since / 0.45).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let swell = if won && since < 0.8 {
        0.35 * (PI * (since / 0.8)).sin()
    } else {
        0.0
    };
    let k = 1.0 + swell + 0.12 * beat;
    disc(h, c, r * 1.45 * k, mix(dark, hex(0x2a2420), 0.3), 0.92, ppp);
    if won {
        curl(h, c, r * k, angle, horn, horn_shade, 1.0, fresh);
    } else {
        // unwon: a ghost of the horn, barely lighter than its round, the same for both players (the
        // near one's amber mustn't read as won from the first frame)
        let ghost = mix(dark, hex(0x8a8070), 0.3);
        curl(
            h,
            c,
            r,
            angle,
            mix(ghost, horn, 0.1),
            mix(dark, ghost, 0.5),
            0.8,
            1.0,
        );
    }
}

/// The mark under a thumb (or waiting at its half's middle): a dark ring and, round it, the horn colour
/// curling as far as `k` (0..1) of the way round (full: the ram is up and goes when let go); it trembles
/// with the `strain` of a hold that is tiring it.
#[allow(clippy::too_many_arguments)] // where, how big, whose, how full, how tired, how strong, the time
pub fn thumb(
    h: &mut Hand,
    c: [f64; 2],
    r: f64,
    team: [u32; 4],
    k: f64,
    strain: f64,
    cover: f64,
    t: f64,
    ppp: f64,
) {
    let (horn, dark) = (hex(team[2]), hex(team[1]));
    let shake = (0.3 * k + 2.2 * strain * strain) * ppp;
    let c = [
        c[0] + (t * 47.0).sin() * shake,
        c[1] + (t * 39.0).cos() * shake,
    ];
    h.wash = 1.0;
    h.rag = 0.1;
    h.dry = 0.0;
    let n = 24;
    // waiting with no finger down, it is pale cream on a dark halo so it shows on the ochre rock
    let wait = ((1.0 - cover) * 2.2).clamp(0.0, 1.0);
    let cream = hex(0xf8f1df);
    if wait > 0.0 {
        for i in 0..n {
            let (a0, a1) = (
                i as f64 / n as f64 * TAU,
                (i + 1) as f64 / n as f64 * TAU + 0.2,
            );
            let p = |a: f64| [c[0] + a.cos() * r, c[1] + a.sin() * r];
            h.stroke(p(a0), p(a1), r * 0.2, dark, 0.55 * wait);
        }
    }
    for i in 0..n {
        let (a0, a1) = (
            i as f64 / n as f64 * TAU,
            (i + 1) as f64 / n as f64 * TAU + 0.2,
        );
        let p = |a: f64| {
            [
                c[0] + (a - PI * 0.5).cos() * r,
                c[1] + (a - PI * 0.5).sin() * r,
            ]
        };
        h.stroke(p(a0), p(a1), r * 0.11, mix(dark, cream, wait), 1.0);
    }
    let lit = (k.clamp(0.0, 1.0) * n as f64).round() as usize;
    for i in 0..lit {
        let u = i as f64 / n as f64;
        let (a0, a1) = (u * TAU, (i + 1) as f64 / n as f64 * TAU + 0.12);
        let p = |a: f64| {
            [
                c[0] + (a - PI * 0.5).cos() * r,
                c[1] + (a - PI * 0.5).sin() * r,
            ]
        };
        // thick where it starts, thinning as a horn does toward its tip
        h.stroke(
            p(a0),
            p(a1),
            r * (0.16 - 0.07 * u),
            mix(horn, cream, wait * 0.35),
            1.0,
        );
    }
}
