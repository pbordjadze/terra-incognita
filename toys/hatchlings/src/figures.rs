//! The near half of a drawing: the black sand of Tortuguero and the wash running up it, the nests, the
//! tracks, the hatchlings themselves (dark backs, the white edges of their flippers catching the light as
//! they row), the moment each reaches the water, the lights that lead them astray, and the dune's creepers
//! along the foot of the frame.

use crate::beach::{hash, Camera, Lamp, Surf, SHORE};
use crate::hatch::{Hatchery, Hatchling, State, TRACK};
use crate::scene::{
    mix, shade, Pen, Rgb, Rows, GOLD, LAVENDER, MIDNIGHT, MOSS, MUTED, NIGHT, NIGHT2, NIGHT3,
    OUTLINE, PAPER, PLUM, ROSE,
};

/// A hatchling reaching the water: the wash floods out round it and two gold sparkles pop at its edge.
#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub at: [f32; 2],
    pub t0: f64,
}
pub const FILL_S: f32 = 1.3;

/// The light falling on the sand now: the torch under the finger (its pool) and the village's windows
/// behind (their warm wash), each 0..1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Light {
    pub torch: Option<([f32; 2], f32)>,
    pub windows: f32,
}

/// The sand, row by row from the foot of the frame out to the water: black volcanic sand under a dim sky,
/// glossy where the last wash wet it, and the wash itself, a sheet of the sky's light with a lace of foam
/// at its edge.
pub fn sand(pen: &mut Pen, cam: &Camera, rows: &Rows, surf: &Surf, t: f64, light: &Light) {
    let half = cam.w * 0.5 / cam.f;
    for (j, &(y, step)) in rows.sand.iter().enumerate().rev() {
        let Some((_, depth)) = cam.ground(cam.x, y) else {
            continue;
        };
        let px_m = cam.scale(depth);
        let len_px = (step * 4.6).clamp(6.0 * pen.ppp, 56.0 * pen.ppp);
        let dx = len_px / px_m * 0.72;
        let reach = half * depth + dx;
        let (i0, i1) = (
            ((cam.x - reach) / dx).floor() as i32,
            ((cam.x + reach) / dx).ceil() as i32,
        );
        let wet = ((y - (SHORE - 2.2)) / 1.9).clamp(0.0, 1.0);
        // the sand nearer the sea catches more of the bright sky; the foot of the frame, under the dune, the least
        let lift = ((y - 0.6) / (SHORE - 0.6)).clamp(0.0, 1.0);
        let warm = light.windows * (1.0 - y / 4.5).clamp(0.0, 1.0);
        if let (Some((a, _)), Some((c, _))) =
            (cam.ground(cam.x - reach, y), cam.ground(cam.x + reach, y))
        {
            // the row's ground, laid flat first
            let under = mix(
                shade(mix(NIGHT3, PLUM, 0.12), 0.8 + 0.5 * lift),
                LAVENDER,
                0.1 * lift,
            );
            let col = mix(
                mix(under, mix(MIDNIGHT, LAVENDER, 0.3), wet * wet * 0.7),
                mix(ROSE, PAPER, 0.3),
                warm * 0.4,
            );
            pen.line(
                a,
                c,
                (step * 0.75 / pen.ppp).max(1.0),
                col,
                1.0,
                0.0,
                19_000.0 + j as f32,
            );
        }
        for i in i0..i1 {
            let key = 20_000.0 + j as f32 * 97.0 + i as f32;
            let x = (i as f32 + hash(j as f32, 77.0) + 0.6 * hash(key, 1.0)) * dx
                + pen.j(key, 1.0) * dx * 0.1;
            let long = 0.55 + 0.85 * hash(key, 6.0);
            let edge = surf.edge(x, t);
            let yy = y + pen.j(key, 2.0) * step / px_m * 0.3;
            let (col, alpha) = if yy > edge {
                // the wash: water a few centimetres deep, holding the sky's light
                let k = ((yy - edge) / 0.5).clamp(0.0, 1.0);
                (
                    mix(mix(LAVENDER, PAPER, 0.35), shade(LAVENDER, 0.8), k),
                    0.85,
                )
            } else {
                // black volcanic sand, painted in the night's darks: plum, midnight and grey touches
                let hue = hash(key, 3.0);
                let tint = if hue < 0.45 {
                    mix(NIGHT3, PLUM, 0.2)
                } else if hue < 0.8 {
                    mix(NIGHT3, MIDNIGHT, 0.28)
                } else {
                    mix(NIGHT3, OUTLINE, 0.22)
                };
                let dry = mix(
                    shade(tint, (0.75 + 0.6 * lift) * (0.95 + 0.3 * hash(key, 9.0))),
                    LAVENDER,
                    0.12 * lift,
                );
                let gloss = mix(
                    MIDNIGHT,
                    mix(LAVENDER, PAPER, 0.2),
                    0.45 + 0.4 * hash(key, 4.0),
                );
                (
                    mix(
                        mix(dry, gloss, wet * wet * 0.8),
                        mix(ROSE, PAPER, 0.3),
                        warm * 0.55,
                    ),
                    0.93,
                )
            };
            // the strokes swing a little, as a hand sweeping across the sand
            let tilt = ((hash(key, 8.0) - 0.5) * 0.6 + pen.j(key, 3.0) * 0.05) * dx * long;
            let a = cam.ground(x - dx * 0.65 * long, yy - tilt);
            let c = cam.ground(x + dx * 0.65 * long, yy + tilt);
            if let (Some((a, _)), Some((c, _))) = (a, c) {
                let m = [
                    (a[0] + c[0]) * 0.5,
                    (a[1] + c[1]) * 0.5 + pen.j(key, 4.0) * step * 0.3,
                ];
                pen.lay(
                    a,
                    m,
                    c,
                    (step * 0.58 / pen.ppp).max(0.9),
                    col,
                    alpha,
                    0.45,
                    key,
                );
            }
            if (yy - edge).abs() < step / px_m * 0.9 && yy > SHORE - 3.0 {
                lace(pen, cam, x, edge, dx, step, key);
            }
        }
    }
}

/// The wash's leading edge: a thin, broken line of foam.
fn lace(pen: &mut Pen, cam: &Camera, x: f32, edge: f32, dx: f32, step: f32, key: f32) {
    let a = cam.ground(x - dx * 0.6, edge + 0.02);
    let c = cam.ground(x + dx * 0.6, edge - 0.02);
    if let (Some((a, _)), Some((c, _))) = (a, c) {
        let m = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5 - step * 0.2];
        pen.lay(
            a,
            m,
            c,
            (step * 0.3 / pen.ppp).max(0.7),
            PAPER,
            0.9,
            0.6,
            key + 0.3,
        );
    }
}

/// A nest: a hollow in the sand, its rim thrown up, its floor dark.
pub fn nests(pen: &mut Pen, cam: &Camera, hy: &Hatchery) {
    for n in &hy.nests {
        let Some((c, depth)) = cam.ground(n.at[0], n.at[1]) else {
            continue;
        };
        let m = cam.scale(depth);
        let r = 0.17 * m;
        let open = (n.age / 1.5).clamp(0.0, 1.0);
        let key = 30_000.0 + n.id as f32 * 13.0;
        for k in 0..9 {
            let a = k as f32 / 9.0 * 6.283 + pen.j(key + k as f32, 1.0) * 0.2;
            let p = [c[0] + a.cos() * r * 1.05, c[1] + a.sin() * r * 0.42];
            let col = mix(NIGHT3, OUTLINE, 0.25 + 0.2 * hash(key, k as f32));
            pen.dab(
                p,
                r * 0.55 / pen.ppp,
                a + 1.57,
                (r * 0.08 / pen.ppp).max(0.8),
                col,
                0.7,
                key + k as f32,
            );
        }
        // the hollow's floor, dark, in a few round touches
        for k in 0..4 {
            let a = k as f32 * 1.57 + 0.4;
            let p = [c[0] + a.cos() * r * 0.35, c[1] + a.sin() * r * 0.15];
            pen.dab(
                p,
                r * 0.7 / pen.ppp,
                a * 0.3,
                r * 0.22 * open / pen.ppp + 0.5,
                NIGHT,
                0.9,
                key + 20.0 + k as f32,
            );
        }
    }
}

/// Every hatchling's track: a faint furrow in the sand from the nest, the way it went.
pub fn tracks(pen: &mut Pen, cam: &Camera, hy: &Hatchery) {
    for (i, h) in hy.all.iter().enumerate() {
        if matches!(h.state, State::Gone | State::Emerging(_)) || h.tracked < 2 {
            continue;
        }
        let n = h.tracked.min(TRACK);
        let start = h.tracked - n;
        let mut prev: Option<[f32; 2]> = None;
        for k in (start..h.tracked).step_by(2) {
            let p = h.track[k % TRACK];
            if p[1] > SHORE - 0.3 {
                prev = None;
                continue;
            }
            let Some((s, depth)) = cam.ground(p[0], p[1]) else {
                continue;
            };
            if let Some(q) = prev {
                let w = (0.012 * cam.scale(depth) / pen.ppp).max(0.5);
                pen.line(
                    q,
                    s,
                    w,
                    shade(MUTED, 0.42),
                    0.3,
                    0.5,
                    40_000.0 + i as f32 * 31.0 + k as f32,
                );
            }
            prev = Some(s);
        }
    }
}

/// The torch's pool on the sand and the windows' wash behind: warm light, painted in rings out from it.
pub fn lights(pen: &mut Pen, cam: &Camera, light: &Light) {
    let Some((at, k)) = light.torch else { return };
    for ring in (0..6).rev() {
        let r = 0.05 + ring as f32 * 0.055;
        let fade = (1.0 - ring as f32 / 6.0).powf(1.5) * k;
        let arcs = 6 + ring * 2;
        for a in 0..arcs {
            let key = 50_000.0 + ring as f32 * 19.0 + a as f32;
            let t0 = a as f32 / arcs as f32 * 6.283 + pen.j(key, 1.0) * 0.15;
            let t1 = t0 + 6.283 / arcs as f32 * 1.3;
            let p = |t: f32| {
                cam.ground(at[0] + t.cos() * r, at[1] + t.sin() * r)
                    .map(|g| g.0)
            };
            if let (Some(a0), Some(am), Some(a1)) = (p(t0), p((t0 + t1) * 0.5), p(t1)) {
                let depth = cam.ground(at[0], at[1]).map(|g| g.1).unwrap_or(2.0);
                let w = 0.04 * cam.scale(depth) / pen.ppp;
                let col = mix(ROSE, PAPER, 0.35 + 0.5 * fade);
                pen.lay(a0, am, a1, w, col, 0.25 + 0.6 * fade, 0.4, key);
            }
        }
    }
}

/// One hatchling: its dark carapace and head, four flippers rowing in diagonal pairs, the white trailing
/// edges of the flippers and the shell's margin catching the light.
pub fn hatchling(pen: &mut Pen, cam: &Camera, h: &Hatchling, i: usize, lamps: &[Lamp]) {
    let Some((c, depth)) = cam.ground(h.p[0], h.p[1]) else {
        return;
    };
    let m = cam.scale(depth);
    let len = 0.05 * h.size;
    let (sx, cy) = h.heading.sin_cos();
    let fwd = [sx, cy];
    let side = [cy, -sx];
    let at = |f: f32, s: f32| {
        let g = [
            h.p[0] + fwd[0] * f * len + side[0] * s * len,
            h.p[1] + fwd[1] * f * len + side[1] * s * len,
        ];
        cam.project([g[0], g[1], 0.008]).map(|q| q.0).unwrap_or(c)
    };
    let key = 60_000.0 + i as f32 * 53.0;
    let ppp = pen.ppp;
    let w = |k: f32| (k * len * m / ppp).max(0.45);
    let sunk = match h.state {
        State::Emerging(k) => (1.0 - k / 1.4).clamp(0.0, 1.0),
        _ => 0.0,
    };
    if let State::Sea(k) = h.state {
        // only the head and the wake show above the wash
        let fade = (1.0 - k / 2.2).clamp(0.0, 1.0);
        pen.line(
            at(-1.0, 0.0),
            at(0.4, 0.0),
            w(0.08),
            PAPER,
            0.6 * fade,
            0.6,
            key,
        );
        pen.dab(
            at(0.5, 0.0),
            0.25 * len * m / pen.ppp,
            h.heading,
            w(0.14),
            NIGHT,
            0.9 * fade,
            key + 1.0,
        );
        return;
    }
    shadow(pen, cam, h, c, m, lamps, key);
    // the stroke of each flipper: the front pair reaching forward and sweeping back, in step with the
    // opposite rear one
    let ph = h.gait.sin();
    for (s, phase) in [(1.0f32, ph), (-1.0, -ph)] {
        // the flipper's angle from straight ahead: reaching forward, then swept back along the shell
        let th = 1.7 + 0.7 * phase;
        let (ts, tc) = th.sin_cos();
        let shoulder = (0.2, 0.24 * s);
        let tip = (shoulder.0 + 0.68 * tc, shoulder.1 + s * 0.68 * ts);
        // bowed, its trailing edge behind
        let mid = (shoulder.0 + 0.35 * tc - 0.1, shoulder.1 + s * 0.35 * ts);
        let (a, b, t) = (
            at(shoulder.0, shoulder.1),
            at(mid.0, mid.1),
            at(tip.0, tip.1),
        );
        pen.lay(
            a,
            b,
            t,
            w(0.1),
            NIGHT2,
            0.95 * (1.0 - sunk * 0.5),
            0.15,
            key + 2.0 + s,
        );
        // the flipper's pale trailing edge
        let bt = at(tip.0 - 0.08, tip.1 - s * 0.02);
        pen.lay(
            at(shoulder.0 - 0.06, shoulder.1),
            at(mid.0 - 0.09, mid.1),
            bt,
            w(0.025),
            MUTED,
            0.55 * (1.0 - sunk),
            0.5,
            key + 4.0 + s,
        );
        let rth = 2.55 - 0.3 * phase;
        let hip = (-0.32, 0.17 * s);
        let rear = (hip.0 + 0.32 * rth.cos(), hip.1 + s * 0.32 * rth.sin());
        pen.line(
            at(hip.0, hip.1),
            at(rear.0, rear.1),
            w(0.06),
            NIGHT2,
            0.9 * (1.0 - sunk),
            0.2,
            key + 6.0 + s,
        );
    }
    // the carapace, the head, the margin
    pen.lay(
        at(-0.48, 0.0),
        at(-0.05, 0.02),
        at(0.4, 0.0),
        w(0.27),
        NIGHT,
        0.97,
        0.1,
        key + 8.0,
    );
    // the shell's pale margin, all round, and the sky's light on its wet back
    pen.lay(
        at(-0.5, 0.05),
        at(-0.05, 0.36),
        at(0.42, 0.08),
        w(0.03),
        MUTED,
        0.6,
        0.4,
        key + 10.0,
    );
    pen.lay(
        at(-0.5, -0.05),
        at(-0.05, -0.36),
        at(0.42, -0.08),
        w(0.03),
        MUTED,
        0.6,
        0.4,
        key + 10.5,
    );
    pen.lay(
        at(-0.3, -0.06),
        at(0.0, -0.1),
        at(0.25, -0.04),
        w(0.09),
        mix(LAVENDER, MIDNIGHT, 0.45),
        0.6,
        0.5,
        key + 9.0,
    );
    pen.dab(
        at(0.55, 0.0),
        0.2 * len * m / pen.ppp,
        h.heading,
        w(0.11),
        NIGHT2,
        0.95,
        key + 11.0,
    );
    if sunk > 0.0 {
        // still half in the sand: a spill of it over the back
        let col = mix(NIGHT3, PLUM, 0.15);
        pen.lay(
            at(-0.8, -0.5),
            at(-0.2, 0.0),
            at(-0.8, 0.5),
            w(0.5 * sunk),
            col,
            0.95 * sunk,
            0.4,
            key + 12.0,
        );
    }
}

/// A long shadow away from a lamp near enough to throw one.
fn shadow(
    pen: &mut Pen,
    cam: &Camera,
    h: &Hatchling,
    c: [f32; 2],
    m: f32,
    lamps: &[Lamp],
    key: f32,
) {
    for (k, l) in lamps.iter().enumerate() {
        let (dx, dy) = (h.p[0] - l.at[0], h.p[1] - l.at[1]);
        let d = (dx * dx + dy * dy).sqrt().max(0.05);
        let strength = (l.bright / 60.0 / (d * d + 0.3)).min(1.0);
        if strength < 0.08 {
            continue;
        }
        let reach = 0.05 + 0.12 * strength.sqrt();
        let end = [h.p[0] + dx / d * reach, h.p[1] + dy / d * reach];
        if let Some((e, _)) = cam.ground(end[0], end[1]) {
            pen.line(
                c,
                e,
                (0.016 * m / pen.ppp).max(0.6),
                NIGHT,
                0.3 * strength,
                0.6,
                key + 20.0 + k as f32,
            );
        }
    }
}

/// The hatchlings, farthest first.
pub fn hatchlings(
    pen: &mut Pen,
    cam: &Camera,
    hy: &Hatchery,
    lamps: &[Lamp],
    order: &mut Vec<(f32, usize)>,
) {
    order.clear();
    for (i, h) in hy.all.iter().enumerate() {
        if h.state != State::Gone {
            order.push((h.p[1], i));
        }
    }
    order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    for &(_, i) in order.iter() {
        hatchling(pen, cam, &hy.all[i], i, lamps);
    }
}

/// The fill moment: where a hatchling reaches the water, the wash floods out round it in lavender to
/// paper, and two gold sparkles pop at the flood's edge and fade.
pub fn fills(pen: &mut Pen, cam: &Camera, fills: &[Fill], t: f64) {
    for (n, f) in fills.iter().enumerate() {
        let age = (t - f.t0) as f32;
        if !(0.0..FILL_S).contains(&age) {
            continue;
        }
        let k = age / FILL_S;
        let Some((c, depth)) = cam.ground(f.at[0], f.at[1]) else {
            continue;
        };
        let m = cam.scale(depth);
        let r = (0.04 + 0.2 * (1.0 - (1.0 - k).powi(3))) * m;
        let key = 70_000.0 + n as f32 * 23.0 + f.t0 as f32;
        let col = mix(LAVENDER, PAPER, 0.3 + 0.5 * (1.0 - k));
        for a in 0..7 {
            let t0 = a as f32 / 7.0 * 6.283;
            let t1 = t0 + 1.1;
            let p = |t: f32| [c[0] + t.cos() * r, c[1] + t.sin() * r * 0.4];
            pen.lay(
                p(t0),
                p((t0 + t1) * 0.5),
                p(t1),
                (0.05 * m / pen.ppp).max(0.8),
                col,
                0.75 * (1.0 - k),
                0.5,
                key + a as f32,
            );
        }
        let pop =
            ((age - 0.15) / 0.2).clamp(0.0, 1.0) * (1.0 - ((age - 0.6) / 0.5).clamp(0.0, 1.0));
        if pop > 0.0 {
            for (s, side) in [(1.0f32, 0.3f32), (-1.0, 2.6)] {
                let p = [
                    c[0] + side.cos() * r * 1.1,
                    c[1] - (side.sin() * r * 0.45).abs() - r * 0.15 * s.max(0.0),
                ];
                sparkle(
                    pen,
                    p,
                    (3.0 + 2.5 * pop) * (m / 300.0).clamp(0.6, 1.6),
                    pop,
                    key + 10.0 + s,
                );
            }
        }
    }
}

/// A gold sparkle: two short crossing strokes and a dot.
pub fn sparkle(pen: &mut Pen, p: [f32; 2], size: f32, alpha: f32, key: f32) {
    pen.dab(p, size * 2.0, 0.0, 0.8, GOLD, alpha, key);
    pen.dab(p, size * 2.0, 1.5708, 0.8, GOLD, alpha, key + 0.5);
    pen.dab(
        p,
        size * 0.4,
        0.0,
        1.4,
        mix(GOLD, PAPER, 0.3),
        alpha,
        key + 0.7,
    );
}

/// The village's windows lit behind the dune: their warm light on the sand from behind us, and its glare
/// along the foot of the frame.
pub fn glare(pen: &mut Pen, cam: &Camera, k: f32) {
    if k <= 0.01 {
        return;
    }
    let p = pen.ppp;
    for r in 0..5 {
        let y = cam.h - (r as f32 + 0.3) * 30.0 * p;
        let fade = (1.0 - r as f32 / 5.0) * k;
        for i in 0..6 {
            let key = 80_000.0 + r as f32 * 11.0 + i as f32;
            let x = (i as f32 - 0.3 + pen.j(key, 1.0) * 0.2) * cam.w / 4.5;
            let col: Rgb = mix(ROSE, PAPER, 0.4 + 0.4 * fade);
            pen.lay(
                [x, y],
                [x + cam.w * 0.12, y - 6.0 * p],
                [x + cam.w * 0.26, y],
                14.0,
                col,
                0.3 * fade,
                0.55,
                key,
            );
        }
    }
}

/// The dune's creepers along the foot of the frame (beach morning glory): plum leaves on dark runners. Gone
/// when the dune is.
pub fn creepers(pen: &mut Pen, cam: &Camera, on: bool) {
    if !on {
        return;
    }
    let dx = 0.07;
    let reach = cam.w * 0.5 / cam.f * 1.4 + 0.3;
    let (i0, i1) = (
        ((cam.x - reach) / dx).floor() as i32,
        ((cam.x + reach) / dx).ceil() as i32,
    );
    for i in i0..i1 {
        let key = 90_000.0 + i as f32;
        let x = (i as f32 + hash(key, 1.0)) * dx;
        let y = 0.46 + 0.16 * hash(key, 2.0);
        let Some((c, depth)) = cam.ground(x, y) else {
            continue;
        };
        let m = cam.scale(depth);
        let leaf = 0.035 * (0.7 + 0.6 * hash(key, 3.0)) * m;
        let ang = -1.57 + pen.j(key, 4.0) * 0.5 + (hash(key, 5.0) - 0.5) * 1.4;
        let col = mix(shade(PLUM, 0.42), shade(MOSS, 0.3), hash(key, 6.0) * 0.6);
        // a two-lobed leaf, painted as two touches
        for s in [-1.0f32, 1.0] {
            let a = ang + s * 0.45;
            let tip = [c[0] + a.cos() * leaf, c[1] + a.sin() * leaf];
            pen.lay(
                c,
                [
                    c[0] + (a - s * 0.4).cos() * leaf * 0.8,
                    c[1] + (a - s * 0.4).sin() * leaf * 0.8,
                ],
                tip,
                leaf * 0.32 / pen.ppp,
                col,
                0.97,
                0.15,
                key + s,
            );
        }
        if hash(key, 7.0) < 0.5 {
            let n = cam
                .ground(x + dx * 1.3, y + 0.05 * hash(key, 8.0))
                .map(|g| g.0)
                .unwrap_or(c);
            pen.line(
                c,
                n,
                (leaf * 0.06 / pen.ppp).max(0.6),
                shade(PLUM, 0.35),
                0.9,
                0.3,
                key + 3.0,
            );
        }
    }
}
