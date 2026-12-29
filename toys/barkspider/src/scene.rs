//! The ink over the washes: the trees and the river sketched once a go (the same strokes every drawing,
//! so the setting stands still), and what moves drawn anew every drawing: the silk, the web, the insects,
//! the spider, the wind on the water, the rain. Sizes are true except where a thing would vanish: the
//! spider (about 2 cm) is drawn about twenty times larger and the insects about ten, as a sketcher draws a
//! detail in the margin larger, so a phone can show them.

use crate::bugs::Bug;
use crate::go::{Go, Kind, NEAR_TALL};
use crate::ink::{Pen, Rng, GRAPHITE, INK, WHITE};
use crate::play::{Phase, Play, SUNSET};
use crate::silk::{Line, State};
use crate::web::{Sort, Web};

/// The setting: the near tree and its bank, the far bank's trees, the reeds and snags, the waterline.
pub fn setting(p: &mut Pen, go: &Go) {
    p.touch = 0.8;
    near_tree(p);
    for t in &go.trees {
        let top = [t.foot[0] + 0.03 * t.tall, t.foot[1] + t.tall];
        p.line(t.foot, top, 1.4, 0.85);
        p.line(
            [t.foot[0] + 0.25, t.foot[1]],
            [top[0] + 0.1, top[1] - 1.0],
            1.0,
            0.6,
        );
        for (pts, kind) in &t.branches {
            // stout wood drawn heavy, a leafy twig thin with its leaves
            let heavy = if *kind == Kind::Branch { 1.25 } else { 0.8 };
            p.path(pts, heavy, 0.9);
            if *kind == Kind::Leafy {
                let tip = pts[pts.len() - 1];
                for k in 0..5 {
                    let a = k as f64 * 1.3;
                    let c = [tip[0] + 0.35 * a.cos(), tip[1] + 0.25 * a.sin()];
                    p.scribble(c, 0.18, 0.1, 1.0, 0.6, 0.8);
                }
            }
        }
        for _ in 0..2 {
            let c = [
                top[0] + t.crown * 0.6 * p.rng.signed(),
                top[1] - t.crown * 0.4 * p.rng.unit(),
            ];
            p.scribble(c, t.crown * 0.55, t.crown * 0.35, 1.0, 0.5, 0.35);
        }
        leaves(
            p,
            [top[0], top[1] - t.crown * 0.3],
            t.crown * 1.05,
            t.crown * 0.6,
            (t.crown * 16.0) as usize,
        );
    }
    p.touch = 0.9;
    for r in &go.reeds {
        reed(p, r.x, r.top);
    }
    for post in &go.posts {
        if post.kind == Kind::Reed {
            reed(p, post.x - 0.12, post.top * 0.9);
            reed(p, post.x, post.top);
            reed(p, post.x + 0.14, post.top * 0.8);
        } else {
            // a dead branch standing out of the water, forked
            p.line([post.x, -0.2], [post.x + 0.1, post.top], 1.4, 0.9);
            p.line(
                [post.x + 0.07, post.top * 0.7],
                [post.x + 0.45, post.top * 0.95],
                0.9,
                0.9,
            );
        }
    }
    // the waterline: a broken stroke, and the far bank's edge
    let mut x = -3.5;
    while x < go.w + 7.0 {
        let len = 0.6 + 1.6 * p.rng.unit();
        let dy = 0.02 * p.rng.signed();
        p.line([x, 0.0], [x + len, dy], 0.9, 0.7);
        x += len + 0.3 * p.rng.unit();
    }
    p.line([go.w - 0.3, 0.1], [go.w + 7.5, 1.0], 1.0, 0.8);
    p.touch = 1.0;
}

fn reed(p: &mut Pen, x: f64, top: f64) {
    let lean = 0.12 * p.rng.signed();
    p.path(
        &[[x, -0.1], [x + lean * 0.5, top * 0.6], [x + lean, top]],
        0.7,
        0.85,
    );
    p.line([x + lean, top], [x + lean + 0.04, top + 0.25], 1.4, 0.9);
}

fn near_tree(p: &mut Pen) {
    // the trunk's two sides, tapering as it climbs
    let side = |y: f64, s: f64| {
        let c = Go::trunk(y);
        [c[0] + s * (0.42 - 0.012 * y), c[1]]
    };
    let ys: Vec<f64> = (0..=12)
        .map(|k| -0.3 + k as f64 * NEAR_TALL / 12.0)
        .collect();
    let left: Vec<[f64; 2]> = ys.iter().map(|&y| side(y, -1.0)).collect();
    let right: Vec<[f64; 2]> = ys.iter().map(|&y| side(y, 1.0)).collect();
    p.path(&left, 1.0, 0.85);
    p.path(&right, 2.1, 0.95);
    // the bark: short broken strokes across the trunk, a bark spider's own ground
    for k in 0..34 {
        let y = 0.6 + k as f64 * 0.48 + 0.2 * p.rng.signed();
        let (a, b) = (side(y, -0.8), side(y + 0.05, 0.6 * p.rng.unit()));
        p.line(a, b, 0.6, 0.55);
    }
    // two branches up into its crown, the crown a loose scribble overhead
    let fork = Go::trunk(NEAR_TALL - 3.0);
    p.path(
        &[
            fork,
            [fork[0] + 1.6, fork[1] + 1.4],
            [fork[0] + 3.2, fork[1] + 1.9],
        ],
        1.0,
        0.85,
    );
    p.path(
        &[
            fork,
            [fork[0] - 1.2, fork[1] + 1.8],
            [fork[0] - 2.4, fork[1] + 2.2],
        ],
        1.0,
        0.85,
    );
    for k in 0..4 {
        let c = [
            -0.8 + 1.2 * k as f64,
            NEAR_TALL - 0.8 + 0.6 * p.rng.signed(),
        ];
        p.scribble(c, 1.3, 0.9, 1.0, 0.5, 0.35);
    }
    leaves(p, [0.6, NEAR_TALL - 0.6], 2.8, 1.5, 70);
    // the near bank, its roots and ferns
    p.path(
        &[[-3.8, 1.7], [-1.0, 1.1], [0.2, 0.5], [1.0, 0.0]],
        1.2,
        0.85,
    );
    for k in 0..9 {
        let x = -3.2 + 0.45 * k as f64;
        let y = 1.6 - 0.18 * k as f64;
        let tip = [x + 0.3 * p.rng.signed(), y + 0.5 + 0.3 * p.rng.unit()];
        p.line([x, y], tip, 0.6, 0.6);
    }
}

/// The wind on the water: cat's paws where a gust is crossing, little curls lying the way it blows.
pub fn wind_marks(p: &mut Pen, play: &Play, boil: u64) {
    let mut r = Rng::new(boil ^ 0x51DE);
    let w = play.go.w;
    let mut x = 0.6;
    while x < w {
        let u = play.wind([x, 0.5])[0];
        let n = ((u.abs() - 0.6) * 2.2).clamp(0.0, 4.0) as usize;
        for _ in 0..n {
            let y = -0.4 - 3.5 * r.unit();
            let a = [x + 0.3 * r.signed(), y];
            let len = 0.25 + 0.12 * u.abs().min(3.0);
            let b = [a[0] + len * u.signum(), a[1] + 0.06];
            p.line(a, b, 0.55, 0.45);
        }
        // the current's own ripples, calm or not
        if r.unit() < 0.5 {
            let y = -0.3 - 5.0 * r.unit();
            p.line([x, y], [x + 0.5, y + 0.02 * r.signed()], 0.45, 0.3);
        }
        x += 0.55;
    }
}

/// Silk: the line in the air, the light running along it, its fluffy free end.
pub fn line(p: &mut Pen, l: &Line, t: f64, light: f64) {
    let lost = match l.state {
        State::Lost(s) => Some(s),
        _ => None,
    };
    let taut = matches!(l.state, State::Taut(_));
    let fade = lost.map_or(1.0, |s| (1.0 - s / 9.0).clamp(0.0, 1.0));
    let weight = if taut { 1.25 } else { 1.05 };
    let mut last: Option<[f64; 2]> = None;
    for (i, q) in l.p.iter().enumerate() {
        // on the water the current carries it off toward us: down the page, spreading as it comes
        let q = match lost {
            Some(s) if q[1] <= 0.01 => [
                q[0] + 0.08 * s * (i as f64 * 0.7).sin(),
                -0.35 * s - 0.02 * s * s,
            ],
            _ => *q,
        };
        if let Some(a) = last {
            p.thread(a, q, weight, 0.85 * fade);
        }
        last = Some(q);
        // the low sun catches the silk here and there, and the catch runs along it
        let g = ((i as f64 * 0.9 - t * 3.0).sin() * 0.5 + 0.5).powi(6);
        if g > 0.25 {
            p.glint(q, 1.2 + 0.9 * g, g * fade * (0.5 + 0.5 * light));
        }
    }
    if l.state == State::Flying {
        let e = l.end();
        let mut r = Rng::new((t * 12.0) as u64);
        for _ in 0..5 {
            let b = [e[0] + 0.45 + 0.2 * r.signed(), e[1] + 0.35 * r.signed()];
            p.thread(e, b, 0.35, 0.6);
        }
    }
}

/// The tuft she lets out to feel the wind while a finger holds her.
pub fn tuft(p: &mut Pen, from: [f64; 2], wind: [f64; 2], t: f64) {
    let mut r = Rng::new((t * 12.0) as u64 ^ 0x7F7);
    let s = wind[0].abs().max(0.15);
    for k in 0..6 {
        let len = (0.4 + 0.9 * s.min(2.5)) * (0.6 + 0.4 * r.unit());
        let wag = 0.25 * r.signed() + 0.08 * (t * 6.0 + k as f64).sin();
        let b = [
            from[0] + len * wind[0].signum() * (1.0 - wag.abs()),
            from[1] - 0.25 * (1.0 - s.min(1.0)) + wag * len,
        ];
        p.thread(from, b, 0.35, 0.65);
    }
}

/// The web: its frame, radii and spiral as far as they're laid, giving when slack, torn by a dragonfly.
pub fn web(p: &mut Pen, w: &Web, t: f64) {
    let sway = w.slack * 0.12 * (t * 1.7).sin();
    let hub = [w.hub[0] + sway, w.hub[1] + sway * 0.3];
    let torn = w.torn.map(|s| s.min(4.0));
    let mut r = Rng::new(w.seed);
    // the vertical line, top to anchor
    p.thread(w.top, [hub[0], hub[1] + w.r], 0.6, 0.85);
    p.thread([hub[0], hub[1] - w.r], w.anchor, 0.6, 0.85);
    let n = w.spokes.len();
    let ends: Vec<[f64; 2]> = w
        .spokes
        .iter()
        .map(|&(a, l)| [hub[0] + l * a.cos(), hub[1] + l * a.sin()])
        .collect();
    let frame = (w.built.clamp(0.0, 1.0) * n as f64) as usize;
    for k in 0..frame.min(n) {
        let (a, b) = (ends[k], ends[(k + 1) % n]);
        if torn.is_some() && r.unit() < 0.5 {
            continue;
        }
        p.thread(a, b, 0.5, 0.8);
    }
    let radii = ((w.built - 1.0).clamp(0.0, 1.0) * n as f64) as usize;
    for (k, &e) in ends.iter().enumerate().take(radii.min(n)) {
        match torn {
            Some(s) if r.unit() < 0.6 => {
                // a broken radius blows loose from the hub
                let a = w.spokes[k].0 + 0.4 * s * r.signed();
                let l = w.spokes[k].1 * (0.4 + 0.3 * r.unit());
                p.thread(
                    e,
                    [e[0] - l * a.cos(), e[1] - l * a.sin() - 0.1 * s],
                    0.4,
                    0.7,
                );
            }
            _ => p.thread(hub, e, 0.45, 0.8),
        }
    }
    if torn.is_none() {
        spiral(p, w, hub);
    }
    for c in &w.caught {
        let q = [hub[0] + c.at[0], hub[1] + c.at[1]];
        if c.wrapped > 0.0 {
            // wrapped in silk: a white bundle, outlined
            p.blot(q, 0.045 + 0.025 * c.wrapped, 0.8);
            p.glint(q, 1.6 + 1.6 * c.wrapped, 1.0);
        } else {
            insect(p, q, c.sort, 0.0, (t * 9.0 + c.age).sin() * 0.5);
        }
    }
}

fn spiral(p: &mut Pen, w: &Web, hub: [f64; 2]) {
    let (outer, inner) = w.spiral();
    if outer - inner < 0.01 {
        return;
    }
    // a very open spiral, laid in turns a sixth of the radius apart, beaded with glue that catches light
    let gap = w.r / 6.5;
    let steps = (((outer - inner) / gap) * 24.0) as usize;
    let mut last: Option<[f64; 2]> = None;
    for i in 0..=steps.min(240) {
        let u = i as f64 / 24.0;
        let rad = outer - u * gap;
        let a = u * std::f64::consts::TAU;
        let q = [hub[0] + rad * a.cos(), hub[1] + rad * a.sin()];
        if let Some(l) = last {
            p.thread(l, q, 0.35, 0.65);
        }
        if i % 7 == 0 {
            p.glint(q, 0.6, 0.5);
        }
        last = Some(q);
    }
}

/// An insect, `scale` 0 for its usual drawn size; `flap` its wings' beat.
pub fn insect(p: &mut Pen, at: [f64; 2], sort: Sort, depth: f64, flap: f64) {
    let k = 1.15 / (1.0 + 0.12 * depth.max(-3.0)) / p.cam.zoom.powf(0.5);
    match sort {
        Sort::Mayfly => {
            let l = 0.16 * k;
            p.line(
                [at[0] - l * 0.5, at[1]],
                [at[0] + l * 0.5, at[1] + l * 0.1],
                1.0,
                0.95,
            );
            // the two long tails, and the wings held up
            p.thread(
                [at[0] - l * 0.5, at[1]],
                [at[0] - l * 1.6, at[1] - l * 0.6],
                0.4,
                0.8,
            );
            p.thread(
                [at[0] - l * 0.5, at[1]],
                [at[0] - l * 1.5, at[1] - l * 0.9],
                0.4,
                0.8,
            );
            // the wings held up together like a sail, catching the low sun
            let wy = l * (0.9 + 0.3 * flap);
            let tip = [at[0] - l * 0.15, at[1] + wy];
            p.line(at, tip, 0.8, 0.75);
            p.line(tip, [at[0] + l * 0.3, at[1] + l * 0.12], 0.6, 0.6);
            p.glint(
                [at[0] + l * 0.05, at[1] + wy * 0.55],
                0.9,
                0.55 + 0.3 * flap.abs(),
            );
        }
        Sort::Damselfly => {
            let l = 0.28 * k;
            p.line([at[0] - l, at[1]], [at[0] + l * 0.3, at[1]], 0.8, 0.9);
            p.blot([at[0] + l * 0.35, at[1]], 0.02 * k, 0.9);
            for s in [-1.0, 1.0] {
                p.line(
                    [at[0], at[1]],
                    [at[0] - l * 0.3, at[1] + s * l * (0.3 + 0.1 * flap)],
                    0.5,
                    0.6,
                );
            }
        }
        Sort::Dragonfly => {
            let l = 0.42 * k;
            p.line([at[0] - l, at[1]], [at[0] + l * 0.4, at[1]], 1.3, 0.95);
            p.blot([at[0] + l * 0.45, at[1]], 0.04 * k, 0.95);
            for (s, o) in [(-1.0, 0.1), (1.0, 0.1), (-1.0, -0.12), (1.0, -0.12)] {
                let base = [at[0] + l * o, at[1]];
                let tip = [base[0] - l * 0.15, base[1] + s * l * (0.55 + 0.25 * flap)];
                p.line(base, tip, 0.6, 0.7);
                p.glint(
                    [tip[0] * 0.5 + base[0] * 0.5, tip[1] * 0.5 + base[1] * 0.5],
                    0.8,
                    0.3,
                );
            }
        }
    }
}

pub fn bugs(p: &mut Pen, b: &[Bug], t: f64) {
    for bug in b {
        if bug.gone {
            continue;
        }
        let flap = (bug.phase * 25.0 + t).sin();
        insect(p, bug.p, bug.sort, bug.z, flap);
    }
}

/// Darwin's bark spider: a female, her abdomen humped like a knot of bark, eight legs; head up on the
/// trunk, hanging under a line elsewhere.
pub fn spider(p: &mut Pen, at: [f64; 2], up: bool, t: f64) {
    // drawn large to be seen on the whole page, nearer her true size in a close-up
    let s = 0.56 / p.cam.zoom.powf(0.75);
    let dir = if up { 1.0 } else { -1.0 };
    let abd = [at[0], at[1] - dir * s * 0.55];
    p.blot(abd, s * 0.5, 0.95);
    p.blot([abd[0] - s * 0.22, abd[1] + dir * s * 0.25], s * 0.2, 0.95);
    p.blot([abd[0] + s * 0.22, abd[1] + dir * s * 0.25], s * 0.2, 0.95);
    p.blot([at[0], at[1] + dir * s * 0.15], s * 0.28, 0.95);
    // a pale band across the abdomen, as on the real ones
    p.glint([abd[0], abd[1] - dir * s * 0.1], 1.1, 0.55);
    let step = (t * 8.0).sin() * 0.1;
    for k in 0..4 {
        let a = 0.5 + k as f64 * 0.42 + step * if k % 2 == 0 { 1.0 } else { -1.0 };
        for side in [-1.0, 1.0] {
            let knee = [
                at[0] + side * s * 0.75 * a.sin(),
                at[1] + dir * s * (0.5 * a.cos() + 0.25),
            ];
            let foot = [
                knee[0] + side * s * 0.45,
                knee[1] + dir * s * (0.55 * a.cos() - 0.35),
            ];
            p.line([at[0], at[1]], knee, 0.8, 0.95);
            p.line(knee, foot, 0.6, 0.9);
        }
    }
}

/// The sun's radius on the page (m of the river's world; drawn large, as a sketcher draws it).
pub const SUN_R: f64 = 1.1;

/// The sun, the go's clock: high over the far bank at four, it goes down behind the tallest far tree,
/// and when it is behind the trees the evening is over.
pub fn sun(go: &Go, light: f64) -> [f64; 2] {
    let tall = go
        .trees
        .iter()
        .max_by(|a, b| (a.foot[1] + a.tall).total_cmp(&(b.foot[1] + b.tall)));
    let (x, set) = tall.map_or((go.w + 2.5, 11.0), |t| {
        (
            t.foot[0] + 0.03 * t.tall,
            (t.foot[1] + t.tall - 0.8 * t.crown).clamp(7.0, 15.0),
        )
    });
    let u = (light - SUNSET) / (1.0 - SUNSET);
    [x - 0.6 * u, set + (19.5 - set) * u]
}

/// The silk's catch on the far side, the moment it happens: a knot inked hard, and a sketcher's burst of
/// short strokes round it; a twig that let go springs back.
pub fn snag(p: &mut Pen, play: &Play, t: f64) {
    let Some((at, t0, held)) = play.snag else {
        return;
    };
    let age = play.t - t0;
    if !(0.0..1.4).contains(&age) {
        return;
    }
    let fade = 1.0 - age / 1.4;
    let k = 1.0 / p.cam.zoom.sqrt();
    if held {
        p.blot(at, 0.09 * k, 0.95);
        p.glint(at, 2.4 * fade, fade);
        let mut r = Rng::new(7 + (t * 12.0) as u64);
        for i in 0..9 {
            let a = i as f64 / 9.0 * std::f64::consts::TAU + 0.2 * r.signed();
            let (r0, r1) = ((0.22 + 0.5 * age) * k, (0.45 + 0.7 * age) * k);
            p.line(
                [at[0] + r0 * a.cos(), at[1] + r0 * a.sin()],
                [at[0] + r1 * a.cos(), at[1] + r1 * a.sin()],
                0.9 + 0.5 * fade,
                0.9 * fade,
            );
        }
    } else {
        // the twig springs back: its quick arcs of motion
        for j in 0..3 {
            let rr = (0.3 + 0.18 * j as f64) * k;
            let pts: Vec<[f64; 2]> = (0..6)
                .map(|i| {
                    let a = 0.9 + 0.25 * i as f64;
                    [at[0] + rr * a.cos(), at[1] + rr * a.sin()]
                })
                .collect();
            p.path(&pts, 0.7, 0.8 * fade);
        }
    }
}

/// One small sketch of an insect, in screen pixels (`u` a point): for the evening's row across the top.
fn glyph(p: &mut Pen, c: [f64; 2], sort: Sort, u: f64, weight: f64, dark: f64) {
    let (body, wings) = match sort {
        Sort::Mayfly => (8.0, 1),
        Sort::Damselfly => (11.0, 2),
        Sort::Dragonfly => (13.0, 4),
    };
    let at = |x: f64, y: f64| [c[0] + x * u, c[1] + y * u];
    // the body, curved, thick at the thorax and thinning to the tail; the head a dot
    p.stroke_px(at(body * 0.55, -1.5), at(0.0, 0.0), weight * 2.0, dark);
    p.stroke_px(at(0.0, 0.0), at(-body, 1.5), weight * 1.1, dark);
    let (cl, a) = (p.colour, (dark * p.touch).clamp(0.0, 1.0) as f32);
    p.painter.disc(
        [
            at(body * 0.7, -1.8)[0] as f32,
            at(body * 0.7, -1.8)[1] as f32,
        ],
        (1.6 * u * weight.sqrt()) as f32,
        0.8,
        toy_kit::paint::pm([cl[0], cl[1], cl[2], a]),
    );
    if sort == Sort::Mayfly {
        // the three long tails, and the wings held up together like a sail
        for (dx, dy) in [(-12.0, -3.0), (-13.0, 1.5), (-11.5, 5.5)] {
            p.stroke_px(
                at(-body, 1.5),
                at(-body + dx, 1.5 + dy),
                weight * 0.45,
                dark,
            );
        }
        p.stroke_px(at(2.5, -1.0), at(-1.5, -14.0), weight * 0.9, dark);
        p.stroke_px(at(-1.5, -14.0), at(-5.0, -0.5), weight * 0.8, dark);
        p.stroke_px(at(0.0, -6.0), at(-3.0, -6.5), weight * 0.5, dark * 0.7);
        return;
    }
    for w in 0..wings {
        let x = if w < 2 { 2.0 } else { -2.5 };
        let s = if w % 2 == 0 { -1.0 } else { 1.0 };
        p.stroke_px(at(x, -0.5), at(x - 3.0, s * 9.0), weight * 0.8, dark);
    }
}

/// The evening's catch across the top of the page: one pencilled sketch for each insect the web must
/// hold before the sun goes, each inked over (with a fresh-ink gleam) the moment one is caught.
pub fn tally(p: &mut Pen, play: &Play, inked: &[f64; 9], t: f64, screen: [f64; 2]) {
    if matches!(play.phase, Phase::Turn(_)) {
        return;
    }
    let u = p.page.ppp * 1.2;
    let n = play.want.min(inked.len());
    let gap = 33.0 * u;
    let y = 68.0 * u;
    let x0 = screen[0] * 0.5 - gap * (n as f64 - 1.0) * 0.5;
    let (clip, touch) = (p.clip, p.touch);
    p.clip = f64::INFINITY;
    p.touch = 1.0;
    let won = matches!(play.phase, Phase::Won(_));
    for i in 0..n {
        let c = [x0 + gap * i as f64, y + 2.0 * u * ((i as f64 * 1.7).sin())];
        match play.got.get(i) {
            Some(&s) => {
                let age = t - inked[i];
                let swell = if (0.0..0.7).contains(&age) {
                    1.0 + 0.5 * (1.0 - age / 0.7)
                } else {
                    1.0
                };
                p.colour = INK;
                glyph(p, c, s, u * swell, 1.1, 1.0);
                if (0.0..0.7).contains(&age) || won {
                    let g = if won {
                        0.5 + 0.5 * (t * 5.0 + i as f64).sin()
                    } else {
                        1.0 - age / 0.7
                    };
                    p.painter.disc(
                        [c[0] as f32, (c[1] - 4.0 * u) as f32],
                        (3.5 * u * swell) as f32,
                        (2.5 * u) as f32,
                        [WHITE[0], WHITE[1], WHITE[2], (0.8 * g) as f32],
                    );
                }
            }
            None => {
                p.colour = GRAPHITE;
                glyph(p, c, Sort::Mayfly, u, 0.7, 0.85);
            }
        }
    }
    if let Phase::Won(s) = play.phase {
        // the row signed off: a quick flourish of the pen drawn under it
        let run = (s / 0.8).clamp(0.0, 1.0);
        let (a, b) = (x0 - 14.0 * u, x0 + gap * (n as f64 - 1.0) + 14.0 * u);
        let pts: Vec<[f64; 2]> = (0..=16)
            .map(|i| {
                let f = i as f64 / 16.0 * run;
                [
                    a + (b - a) * f,
                    y + 14.0 * u + 3.0 * u * (f * 9.0).sin() * (1.0 - f),
                ]
            })
            .collect();
        p.colour = INK;
        for w in pts.windows(2) {
            p.stroke_px(w[0], w[1], 1.4, 0.95);
        }
    }
    p.colour = INK;
    p.clip = clip;
    p.touch = touch;
}

/// The web lit when the evening's catch is made: the low sun running out along every radius in beads
/// of gouache, as the valiha's strings are played up.
pub fn lit(p: &mut Pen, w: &Web, s: f64) {
    let c = p.colour;
    p.colour = WHITE;
    let fade = (1.0 - (s - 3.2) / 1.3).clamp(0.0, 1.0);
    for (k, &(a, l)) in w.spokes.iter().enumerate() {
        let run = (s * 1.4 - k as f64 * 0.04).clamp(0.0, 1.0);
        let tip = [w.hub[0] + l * run * a.cos(), w.hub[1] + l * run * a.sin()];
        p.thread(w.hub, tip, 0.9, 0.9 * fade);
        for j in 0..4 {
            let f = (run - j as f64 * 0.18).clamp(0.0, 1.0);
            if f <= 0.0 {
                continue;
            }
            let q = [w.hub[0] + l * f * a.cos(), w.hub[1] + l * f * a.sin()];
            p.glint(q, 1.2 + 0.8 * (1.0 - j as f64 * 0.25), 0.95 * fade);
        }
    }
    // the spiral's turns lit after the radii
    let turns = ((s - 0.8) * 1.6).clamp(0.0, 1.0);
    let gap = w.r / 6.5;
    let steps = ((w.r * 0.65 / gap) * 24.0 * turns) as usize;
    let mut last: Option<[f64; 2]> = None;
    for i in 0..=steps.min(200) {
        let u = i as f64 / 24.0;
        let rad = w.r * 0.95 - u * gap;
        let an = u * std::f64::consts::TAU;
        let q = [w.hub[0] + rad * an.cos(), w.hub[1] + rad * an.sin()];
        if let Some(l) = last {
            p.thread(l, q, 0.7, 0.75 * fade);
        }
        last = Some(q);
    }
    p.colour = c;
}

/// Leaves in a crown: many small ticks of the pen, crowded on the shadow side and under it.
pub fn leaves(p: &mut Pen, c: [f64; 2], rx: f64, ry: f64, n: usize) {
    for _ in 0..n {
        let a = p.rng.unit() * std::f64::consts::TAU;
        let d = p.rng.unit().sqrt();
        // more of them low and to the right, where the crown is in its own shade
        let shade = (0.5 + 0.5 * a.cos() * 0.6 - 0.4 * a.sin()).clamp(0.2, 1.0);
        if p.rng.unit() > shade {
            continue;
        }
        let q = [c[0] + rx * d * a.cos(), c[1] + ry * d * a.sin()];
        let s = 0.16 + 0.14 * p.rng.unit();
        let tilt = 0.5 * p.rng.signed();
        let l = [q[0] - s * (0.8 + tilt), q[1] + s * 0.55];
        let r = [q[0] + s * (0.8 - tilt), q[1] + s * 0.6];
        let w = 0.45 + 0.5 * p.rng.unit();
        p.line(l, q, w, 0.5 + 0.35 * shade);
        p.line(q, r, w * 0.8, 0.45 + 0.35 * shade);
    }
}

/// Rain, slanting with the wind.
pub fn rain(p: &mut Pen, wind: f64, t: f64, size: [f64; 2]) {
    let mut r = Rng::new((t * 24.0) as u64 ^ 0x4A1);
    let sl = (wind * 0.12).clamp(-0.4, 0.4);
    let c = p.colour;
    p.colour = [0.2, 0.22, 0.3];
    for _ in 0..70 {
        let a = [size[0] * r.unit(), size[1] * r.unit()];
        let len = p.page.ppp * (10.0 + 10.0 * r.unit());
        p.stroke_px(a, [a[0] + sl * len, a[1] + len], 0.5, 0.35);
    }
    p.colour = c;
    let _ = WHITE;
}

/// Whether she hangs head down (under a line) rather than climbing.
pub fn hanging(phase: Phase) -> bool {
    !matches!(phase, Phase::Perch | Phase::Reel | Phase::Turn(_))
}
