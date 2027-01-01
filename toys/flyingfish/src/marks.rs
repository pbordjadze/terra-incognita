//! The chase's events as the poster cartoon marks them: a crest's touch bursts like a printed star, a fish
//! that comes down without its tail goes in with a comic column of water and its bubbles, a catch is a
//! jagged burst of ink held for a beat. And the score, kept in the world: a string of pennants across the
//! top of the card, one for each float passed (the best round's count waiting in outline), and a
//! Speightstown fishing boat riding at the best round's distance, its fisherman's flag the mark to beat.

use crate::cel::Sheet;
use crate::figures::Frame;
use crate::game::Mark;
use crate::paint::{hash, Picture};
use crate::palette::*;
use std::f32::consts::{PI, TAU};

/// A star of `n` points about `c`, its points at `r` and its notches at `r * notch`, turned by `turn`
/// radians; `jag` roughens the points (a cut, not a drawn star).
fn star(c: [f32; 2], r: f32, notch: f32, n: usize, turn: f32, jag: u64, buf: &mut Vec<[f32; 2]>) {
    buf.clear();
    for i in 0..n * 2 {
        let a = turn + i as f32 / (n * 2) as f32 * TAU;
        let k = if i % 2 == 0 {
            1.0 - 0.3 * hash(jag * 31 + i as u64)
        } else {
            notch
        };
        buf.push([c[0] + r * k * a.cos(), c[1] + r * k * a.sin()]);
    }
}

/// What lies behind the animals: the crest's sunburst and the catch's ink.
pub fn behind(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    for (i, sp) in p.splashes.iter().enumerate() {
        let age = sp.age as f32;
        let at_sea = v.px(sp.x, p.sea.height(sp.x, p.t));
        match sp.mark {
            Mark::Crest if age < 0.4 => {
                let c = [at_sea[0], at_sea[1] - 0.5 * v.s];
                let r = (1.3 + 2.2 * age) * v.s;
                star(c, r, 0.5, 9, 0.2 + age, i as u64, buf);
                s.fill(buf, SUN_PALE, 1.0 - age * 1.5);
                star(c, r * 0.62, 0.55, 9, 0.55 + age, i as u64 + 7, buf);
                s.fill(buf, SUN, 0.9 - age * 1.8);
            }
            Mark::Catch if age < 0.6 => {
                let c = v.px(sp.x, sp.y);
                let r = (1.9 + 0.5 * age) * v.s;
                star(c, r, 0.45, 11, 0.1, i as u64 + 3, buf);
                s.fill(buf, INK, 1.0);
                star(c, r * 0.7, 0.5, 11, 0.38, i as u64 + 5, buf);
                s.fill(buf, FLOAT_RED, 1.0);
            }
            _ => {}
        }
    }
}

/// What lies in front: the spray, the spokes, the column of a fish gone in and its bubbles.
pub fn front(s: &mut Sheet, p: &Picture) {
    let v = &p.view;
    for sp in p.splashes {
        let q = v.px(sp.x, p.sea.height(sp.x, p.t));
        let age = sp.age as f32;
        let (drops, speed) = match sp.mark {
            Mark::Touch => (6, 2.6),
            Mark::Crest => (12, 5.0),
            Mark::Plop => (9, 4.0),
            Mark::Tired => (6, 2.6),
            Mark::Catch => (10, 4.5),
        };
        if sp.mark == Mark::Crest && age < 0.45 {
            // the poster's spokes of spray, thrown out all round from where the tail went in
            let r0 = (0.35 + 2.6 * age) * v.s;
            let r1 = r0 + (1.2 - 2.2 * age).max(0.2) * v.s;
            for i in 0..12 {
                let a = PI * (0.92 + i as f32 / 11.0 * 1.16);
                let (c, sn) = (a.cos(), a.sin());
                let w = v.ppp * (3.2 - 5.0 * age).max(0.8);
                s.ink(
                    &[
                        [q[0] + r0 * c, q[1] - 0.3 * v.s + r0 * sn],
                        [q[0] + r1 * c, q[1] - 0.3 * v.s + r1 * sn],
                    ],
                    false,
                    FOAM,
                    &|j| if j == 0 { w } else { w * 0.35 },
                );
            }
        }
        if matches!(sp.mark, Mark::Crest | Mark::Touch) && age < 0.9 {
            // a ring of foam spreading on the water
            let rx = (0.4 + if sp.mark == Mark::Crest { 3.2 } else { 1.6 } * age) * v.s;
            let mut ring = [[0.0f32; 2]; 20];
            for (k, pt) in ring.iter_mut().enumerate() {
                let a = k as f32 / 20.0 * TAU;
                *pt = [q[0] + rx * a.cos(), q[1] + 0.14 * rx * a.sin()];
            }
            s.ink(&ring, true, FOAM, &|_| v.ppp * 1.6 * (1.0 - age / 0.9));
        }
        if matches!(sp.mark, Mark::Plop | Mark::Tired) {
            column(s, p, q, age, sp.mark == Mark::Plop);
        }
        // drops thrown up and falling back
        for i in 0..drops {
            let a = (0.12 + 0.76 * i as f32 / (drops - 1) as f32) * PI;
            let sp0 = speed * (0.7 + 0.5 * hash(i as u64 + 1));
            let dx = sp0 * a.cos() * age;
            let dy = sp0 * a.sin() * age - 4.9 * age * age;
            if dy < -0.1 {
                continue;
            }
            let r = (0.1 * v.s).max(1.5 * v.ppp) * (1.0 - age / 2.5);
            s.disc([q[0] + dx * v.s, q[1] - dy * v.s], r, FOAM, 1.0);
        }
    }
}

/// A fish gone in without its tail: a column of water stands up and falls back, and its bubbles come up.
fn column(s: &mut Sheet, p: &Picture, q: [f32; 2], age: f32, big: bool) {
    let v = &p.view;
    let tall = if big { 2.2 } else { 1.0 };
    let u = (age / 0.7).min(1.0);
    let h = tall * (PI * u).sin() * v.s;
    if h > 1.0 {
        let w = 0.22 * v.s * (1.0 + 0.6 * u);
        s.fill(
            &[
                [q[0] - w, q[1]],
                [q[0] - w * 0.55, q[1] - h * 0.7],
                [q[0] - w * 0.2, q[1] - h],
                [q[0] + w * 0.3, q[1] - h * 0.92],
                [q[0] + w * 0.6, q[1] - h * 0.65],
                [q[0] + w, q[1]],
            ],
            FOAM,
            1.0,
        );
        // its crown: a drop on top, on its way off
        s.disc(
            [q[0] + 0.1 * w, q[1] - h - 0.2 * v.s * u],
            0.13 * v.s,
            FOAM,
            1.0,
        );
    }
    // the bubbles: rings coming up from where it went in, one after another
    for k in 0..5 {
        let t = age - 0.25 - k as f32 * 0.18;
        if !(0.0..1.4).contains(&t) {
            continue;
        }
        let y = q[1] + (1.3 - 0.95 * t) * v.s;
        if y < q[1] + 0.1 * v.s {
            continue;
        }
        let x = q[0] - 0.4 * v.s + 0.3 * v.s * (t * 7.0 + k as f32).sin();
        let r = (0.08 + 0.05 * hash(k as u64 + 40)) * v.s;
        let mut ring = [[0.0f32; 2]; 10];
        for (i, pt) in ring.iter_mut().enumerate() {
            let a = i as f32 / 10.0 * TAU;
            *pt = [x + r * a.cos(), y + r * a.sin()];
        }
        s.ink(&ring, true, FOAM, &|_| v.ppp * 0.9);
    }
}

/// The score: a string of pennants across the top of the card, as a fishing village strings them for a
/// regatta. Each float passed raises one in red; the best round's count waits in plain outline; past the
/// best, they are gold. The newest swings.
pub fn bunting(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    let per_row = 10usize;
    let rows = 3usize;
    let best = (p.best / crate::game::FLOAT_EVERY).floor().max(0.0) as usize;
    let shown = (p.floats as usize).max(best).min(per_row * rows);
    let rows_used = shown.div_ceil(per_row).max(1);
    let span = v.w * 0.9;
    let gap = span / per_row as f32;
    let (pw, ph) = (gap * 0.78, gap * 0.95);
    let x0 = v.w * 0.05;
    for row in 0..rows_used {
        let y0 = v.h * 0.045 + row as f32 * (ph + gap * 0.5);
        let sag = gap * 0.35;
        let line_y = |x: f32| {
            let u = (x - x0) / span;
            y0 + sag * 4.0 * u * (1.0 - u)
        };
        buf.clear();
        for k in 0..=12 {
            let x = x0 + span * k as f32 / 12.0;
            buf.push([x, line_y(x)]);
        }
        s.ink(buf, false, INK, &|_| v.ppp * 0.7);
        for i in 0..per_row {
            let n = row * per_row + i;
            if n >= shown {
                break;
            }
            let passed = n < p.floats as usize;
            let cx = x0 + gap * (i as f32 + 0.5);
            let top = line_y(cx);
            let newest = passed && n + 1 == p.floats as usize;
            // the newest swings on the line, and is cut a size larger for a moment
            let age = p.float_age as f32;
            let (swing, grow) = if newest && age < 1.2 {
                let d = (1.0 - age / 1.2).max(0.0);
                (0.5 * d * (age * 14.0).sin(), 1.0 + 0.45 * d * d)
            } else {
                (0.0, 1.0)
            };
            let (sw, sh) = (pw * grow, ph * grow);
            let (sn, cs) = swing.sin_cos();
            let tip = [cx + sh * sn, top + sh * cs];
            let pts = [
                [cx - sw * 0.5 * cs, top + sw * 0.5 * sn],
                [cx + sw * 0.5 * cs, top - sw * 0.5 * sn],
                tip,
            ];
            let col = if !passed {
                CARD
            } else if best > 0 && n >= best {
                MAHI_GOLD
            } else {
                FLOAT_RED
            };
            if passed {
                let off = |q: [f32; 2]| [q[0] + v.off[0], q[1] + v.off[1]];
                s.fill(&pts.map(off), col, 1.0);
            }
            s.ink(&pts, true, INK, &|_| v.ppp * if passed { 0.6 } else { 0.9 });
        }
        // the boat's gold flag hung where the best ends: the pennants to win before it
        if best > 0 && best <= per_row * rows && (best - 1) / per_row == row {
            let i = (best - 1) % per_row;
            let cx = x0 + gap * (i as f32 + 1.0);
            let top = line_y(cx);
            let wave = if p.passed_best {
                0.35 * (p.t as f32 * 7.0).sin()
            } else {
                0.0
            };
            let pole_top = [cx + ph * 0.4 * wave, top - ph * 0.9];
            s.ink(&[[cx, top + ph * 0.6], pole_top], false, POLE, &|_| {
                v.ppp * 1.4
            });
            let flutter = 0.1 * ph * (p.t as f32 * 5.0).sin();
            let flag = [
                pole_top,
                [pole_top[0] + ph * 0.95, pole_top[1] + ph * 0.22 + flutter],
                [pole_top[0] + ph * 0.6, pole_top[1] + ph * 0.38],
                [pole_top[0] + ph * 0.95, pole_top[1] + ph * 0.6 + flutter],
                [pole_top[0], pole_top[1] + ph * 0.6],
            ];
            s.fill(
                &flag.map(|q| [q[0] + v.off[0], q[1] + v.off[1]]),
                MAHI_GOLD,
                1.0,
            );
            s.ink(&flag, true, INK, &|_| v.ppp * 0.7);
        }
    }
}

/// A Speightstown day boat at the best round's distance: an open wooden boat painted bright, its
/// fisherman standing with a long pole and a gold flag. Past it, he waves the flag.
pub fn boat(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    if p.best < 1.0 {
        return;
    }
    let x = p.start + p.best;
    let at = v.px(x, p.sea.height(x, p.t));
    if at[0] < -4.0 * v.s || at[0] > v.w + 4.0 * v.s {
        return;
    }
    let pitch = (p.sea.slope(x, p.t) as f32).atan() * 0.8;
    let k = v.s.max(9.0 * v.ppp);
    let f = Frame {
        at,
        k,
        pitch,
        off: v.off,
        ppp: v.ppp,
        squash: 0.0,
    };
    fisherman(s, p, f, buf);
    let wl = (k * 0.015).clamp(0.6 * v.ppp, 2.0 * v.ppp);
    // the hull: white, a blue strake and a red one, its stem high
    for (uv, c) in [
        (
            [[-1.9, 0.6], [2.0, 0.78], [1.55, -0.2], [-1.6, -0.2]],
            FLAG_WHITE,
        ),
        (
            [[-1.9, 0.6], [2.0, 0.78], [1.88, 0.48], [-1.82, 0.36]],
            FISH_BACK,
        ),
        (
            [[-1.74, 0.12], [1.72, 0.12], [1.6, -0.02], [-1.66, -0.02]],
            FLOAT_RED,
        ),
    ] {
        paint(s, f, wl, &uv, c, buf);
    }
}

/// A flat shape in the frame `f`: its paint off the ink, and its ink line closed round it.
fn paint(s: &mut Sheet, f: Frame, wl: f32, uv: &[[f32; 2]], c: [f32; 3], buf: &mut Vec<[f32; 2]>) {
    buf.clear();
    buf.extend(uv.iter().map(|&[u, w]| f.q(u, w)));
    s.fill(buf, c, 1.0);
    buf.clear();
    buf.extend(uv.iter().map(|&[u, w]| f.p(u, w)));
    s.ink(buf, true, INK, &|_| wl);
}

/// The boat's fisherman, behind the gunwale: legs, a red shirt, a straw hat, and his pole with its gold
/// flag, waved once the fish is past.
fn fisherman(s: &mut Sheet, p: &Picture, f: Frame, buf: &mut Vec<[f32; 2]>) {
    let wl = (f.k * 0.015).clamp(0.6 * f.ppp, 2.0 * f.ppp);
    let paint = |s: &mut Sheet, uv: &[[f32; 2]], c: [f32; 3], buf: &mut Vec<[f32; 2]>| {
        paint(s, f, wl, uv, c, buf)
    };
    let wave = if p.passed_best {
        0.5 * (p.t as f32 * 7.0).sin()
    } else {
        0.08 * (p.t as f32 * 1.3).sin()
    };
    let foot = [0.4, 0.3];
    let hip = [0.42, 0.95];
    let neck = [0.4, 1.55];
    s.ink(
        &[f.p(foot[0], foot[1]), f.p(hip[0], hip[1])],
        false,
        INK,
        &|_| wl * 2.2,
    );
    paint(
        s,
        &[[0.25, 0.95], [0.6, 0.95], [0.58, 1.55], [0.26, 1.55]],
        FLOAT_RED,
        buf,
    );
    s.disc(f.q(neck[0], neck[1] + 0.18), 0.16 * f.k, MAHI_MOUTH, 1.0);
    paint(
        s,
        &[[0.1, 1.38 + 0.0], [0.7, 1.38], [0.52, 1.5], [0.26, 1.5]],
        WEED,
        buf,
    );
    // his pole and the flag: the mark to beat
    let hand = [0.75, 1.35];
    let (sa, ca) = (wave.sin(), wave.cos());
    let len = 2.4;
    let top = [hand[0] + len * sa, hand[1] + len * ca];
    s.ink(
        &[f.p(neck[0], 1.4), f.p(hand[0], hand[1])],
        false,
        INK,
        &|_| wl * 1.6,
    );
    s.ink(
        &[f.p(hand[0], hand[1]), f.p(top[0], top[1])],
        false,
        POLE,
        &|_| wl * 1.5,
    );
    let flutter = 0.12 * (p.t as f32 * 5.0).sin();
    paint(
        s,
        &[
            top,
            [top[0] + 1.1 * ca, top[1] - 0.3 + flutter - 1.1 * sa],
            [top[0] - 0.6 * sa, top[1] - 0.6 * ca],
        ],
        MAHI_GOLD,
        buf,
    );
}
