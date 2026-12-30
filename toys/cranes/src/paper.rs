//! The background sheet: the scene that holds still, painted once a scene "in strong blacks and whites upon a
//! medium dark gray paper", as Hurd's patent of 1915 asks. Brush strokes on the grey: the sky laid in black
//! with its stars and moon (or the dawn's sun and its rays), the bare cottonwoods of the far bank, the
//! sandbars and channels of the braided river, the moon's path on the water, and the dead grass of the
//! near bank. Each scene is its own sheet; a new scene is a new sheet, as a new background was.

use crate::figure::{INK, WHITE};
use crate::roost::{Rng, Scene, BAR};
use crate::view::View;
use std::f32::consts::PI;
use toy_kit::paint::Painter;

pub const PAPER: [f32; 4] = [0.43, 0.425, 0.41, 1.0];
const SAND: [f32; 4] = [0.66, 0.65, 0.62, 1.0];
const SHADE: [f32; 4] = [0.27, 0.27, 0.27, 1.0];

/// Where the moon (or the sun) is in a scene, as fractions of the screen, and its radius (of the width).
pub fn light(scene: Scene) -> ([f32; 2], f32) {
    match scene {
        Scene::Dusk => ([0.24, 0.2], 0.045),
        Scene::Night => ([0.73, 0.12], 0.068),
        Scene::Predawn => ([0.2, 0.25], 0.05),
        Scene::Dawn => ([0.64, 0.34], 0.095),
    }
}

/// Paints the whole sheet for `scene`.
pub fn paint(p: &mut Painter, v: &View, scene: Scene, seed: u64) {
    let mut r = Rng::new(seed ^ 0x5CE7E);
    sky(p, v, scene, &mut r);
    water(p, v, scene, &mut r);
    bars(p, v, &mut r);
    bank(p, v, &mut r);
    trees(p, v, &mut r);
    near_bank(p, v, &mut r);
}

fn sky(p: &mut Painter, v: &View, scene: Scene, r: &mut Rng) {
    let px = v.ppp;
    let (m, mr) = light(scene);
    let (mx, my, mrad) = (m[0] * v.w, m[1] * v.h, mr * v.w);
    // the black laid in from the top, its lower edge ragged; how far down depends on the hour
    let reach = match scene {
        Scene::Night => 0.8,
        Scene::Dusk | Scene::Predawn => 0.55,
        Scene::Dawn => 0.22,
    } * v.horizon;
    let step = 9.0 * px;
    let mut x = -step;
    while x < v.w + step {
        let edge = reach * (0.9 + 0.1 * (x * 0.013 / px).sin()) + r.s() * 6.0 * px;
        p.line([x, -20.0], [x, edge], step * 0.75, 1.5 * px, INK);
        x += step;
    }
    // dry brush below the edge: broken black strokes, thinner and fewer toward the horizon
    for _ in 0..(110.0 * v.w / (390.0 * px)) as usize {
        let k = r.f();
        let y = reach + (v.horizon * 0.95 - reach) * k * k;
        let x0 = r.range(-0.1, 1.0) * v.w;
        let len = r.range(0.05, 0.3) * v.w * (1.0 - k);
        let w = (1.0 - k) * r.range(1.5, 6.0) * px;
        p.line([x0, y], [x0 + len, y + r.s() * 2.0 * px], w, 0.8 * px, INK);
    }
    if scene != Scene::Dawn {
        for _ in 0..70 {
            let s = [r.f() * v.w, r.f() * reach * 0.95];
            if (s[0] - mx).hypot(s[1] - my) < mrad * 2.2 {
                continue;
            }
            let k = r.f();
            let a = (0.7 + 1.6 * k * k) * px;
            p.disc(s, a, 0.6 * px, WHITE);
            if k > 0.88 {
                // a twinkle, as the cartoonists drew one
                p.line(
                    [s[0] - 3.5 * a, s[1]],
                    [s[0] + 3.5 * a, s[1]],
                    0.45 * px,
                    0.6,
                    WHITE,
                );
                p.line(
                    [s[0], s[1] - 3.5 * a],
                    [s[0], s[1] + 3.5 * a],
                    0.45 * px,
                    0.6,
                    WHITE,
                );
            }
        }
    }
    // a white glow along the horizon where the sun has gone or is coming
    let glow = match scene {
        Scene::Dusk => Some((0.0, 0.55)),
        Scene::Predawn => Some((0.45, 1.0)),
        Scene::Dawn => Some((0.0, 1.0)),
        Scene::Night => None,
    };
    if let Some((a, b)) = glow {
        let rows = if scene == Scene::Dawn { 34 } else { 16 };
        for i in 0..rows {
            let k = i as f32 / rows as f32;
            let y = v.horizon
                - 2.0 * px
                - k * k * v.horizon * if scene == Scene::Dawn { 0.75 } else { 0.35 };
            let x0 = (a + r.range(0.0, 0.15)) * v.w;
            let x1 = (b - r.range(0.0, 0.15)) * v.w;
            p.line(
                [x0, y],
                [x1, y + r.s() * 2.0 * px],
                (1.0 - k) * 5.5 * px,
                1.5 * px,
                WHITE,
            );
        }
    }
    if scene == Scene::Dawn {
        // the sun on the horizon and its rays
        for i in 0..15 {
            let a = PI + (i as f32 + 0.5) / 15.0 * PI;
            let from = [mx + a.cos() * mrad * 1.4, my + a.sin() * mrad * 1.4];
            let to = [mx + a.cos() * mrad * 4.2, my + a.sin() * mrad * 4.2];
            p.line(from, to, 2.4 * px, 0.8 * px, WHITE);
        }
    }
    p.disc([mx, my], mrad + 1.8 * px, 0.8 * px, INK);
    p.disc([mx, my], mrad, 0.8 * px, WHITE);
}

/// The channels: the grey of the paper with white ripple marks, black ones in the shadows, and the light's
/// path on the water.
fn water(p: &mut Painter, v: &View, scene: Scene, r: &mut Rng) {
    let px = v.ppp;
    let (m, _) = light(scene);
    let mx = m[0] * v.w;
    let bright = if scene == Scene::Dawn { 1.6 } else { 1.0 };
    for i in 0..((700.0 * bright) as usize) {
        let k = r.f();
        let y = v.horizon + (v.h - v.horizon) * k * k * 0.97 + 1.0;
        let z = v.depth_at(y);
        if (BAR[0]..BAR[1]).contains(&z) {
            continue;
        }
        let s = v.scale(z);
        // the light's path: a column under it, widening toward the blind
        let path = i % 2 == 0;
        let x = if path {
            mx + r.s() * (0.04 * v.w + 0.35 * (y - v.horizon))
        } else {
            r.f() * v.w
        };
        let near = ((x - mx).abs() / (0.05 * v.w + 0.4 * (y - v.horizon))).min(1.0);
        if path && r.f() < near {
            continue;
        }
        let len = (0.2 * s).clamp(2.0 * px, 0.05 * v.w) * r.range(0.4, 1.0);
        let w = (0.005 * s).clamp(0.45 * px, 1.3 * px);
        let c = if path || r.f() < 0.4 { WHITE } else { INK };
        p.line([x - len, y], [x + len, y], w, 0.6 * px, c);
    }
}

/// The sandbars: the near one across the whole view between the two shallows, and pieces of others out to
/// the far bank, light sand with a black edge and a shadow on the water side. Each end is laid in as one
/// clean shape, rounded off where the water cuts it, and inked round like the rest of the painting.
fn bars(p: &mut Painter, v: &View, r: &mut Rng) {
    let px = v.ppp;
    let mut bar = |z0: f32, z1: f32, x0: f32, x1: f32, r: &mut Rng| {
        let ya = v.at(0.0, 0.0, z1)[1];
        let yb = v.at(0.0, 0.0, z0)[1];
        let rows = ((yb - ya) / (1.5 * px)).ceil().max(1.0) as usize;
        // how far in from each end a row stops: a rounded end, leaning a little with the current
        let round = (0.5 * (yb - ya)).min(0.04 * v.w);
        let ends = |k: f32| {
            let c = 2.0 * k - 1.0;
            let inset = round * (1.0 - (1.0 - c * c).max(0.0).sqrt());
            let lean = 0.35 * round * c;
            (x0 * v.w + inset - lean, x1 * v.w - inset - lean)
        };
        let mut left = Vec::with_capacity(rows + 1);
        let mut right = Vec::with_capacity(rows + 1);
        for i in 0..=rows {
            let k = i as f32 / rows as f32;
            let y = ya + (yb - ya) * k;
            let (a, b) = ends(k);
            p.line([a, y], [b, y], 1.8 * px, 0.3 * px, SAND);
            left.push([a, y]);
            right.push([b, y]);
        }
        // the water's edge: a shadow, then the ink line, and the ink round each end
        let y = yb + 2.0 * px;
        let (a, b) = ends(1.0);
        p.line(
            [a, y + 2.0 * px],
            [b, y + 2.0 * px],
            2.5 * px,
            1.0 * px,
            SHADE,
        );
        p.line([a, yb], [b, yb], 1.1 * px, 0.5 * px, INK);
        let (a, b) = ends(0.0);
        p.line([a, ya], [b, ya], 0.8 * px, 0.5 * px, INK);
        for side in [&left, &right] {
            for w in side.windows(2) {
                p.line(w[0], w[1], 1.0 * px, 0.5 * px, INK);
            }
        }
        // pale streaks of drift sand along it, kept inside its ends
        for _ in 0..(rows * 2).min(60) {
            let k = r.f();
            let y = ya + (yb - ya) * k;
            let (a, b) = ends(k);
            let l = r.range(4.0, 22.0) * px;
            if b - a <= l + 4.0 * px {
                continue;
            }
            let x = r.range(a + 2.0 * px, b - l - 2.0 * px);
            p.line([x, y], [x + l, y], 0.7 * px, 0.6, [0.82, 0.81, 0.78, 1.0]);
        }
    };
    bar(BAR[0], BAR[1], -0.05, 0.62, r);
    bar(BAR[0] + 0.5, BAR[1] - 0.4, 0.74, 1.05, r);
    for (z0, z1) in [(62.0, 69.0), (96.0, 104.0), (141.0, 149.0), (191.0, 199.0)] {
        let mut x = -0.05;
        while x < 1.0 {
            let w = r.range(0.15, 0.4);
            bar(z0, z1, x, (x + w).min(1.05), r);
            x += w + r.range(0.1, 0.3);
        }
    }
}

/// The far bank: a low black line of brush under the trees.
fn bank(p: &mut Painter, v: &View, r: &mut Rng) {
    let px = v.ppp;
    let mut x = -10.0 * px;
    while x < v.w + 10.0 * px {
        let h = r.range(3.0, 11.0) * px;
        p.line(
            [x, v.horizon + 2.0 * px],
            [x, v.horizon - h],
            5.0 * px,
            0.8 * px,
            INK,
        );
        x += 4.0 * px;
    }
}

/// Bare cottonwoods (it is March): a trunk forking and forking, in black against the sky.
fn trees(p: &mut Painter, v: &View, r: &mut Rng) {
    let px = v.ppp;
    let n = (13.0 * v.w / (390.0 * px)).max(8.0) as usize;
    for i in 0..n {
        let x = (i as f32 + r.range(0.1, 0.9)) / n as f32 * v.w;
        let tall = v.h * r.range(0.035, 0.085);
        branch(
            p,
            [x, v.horizon - 2.0 * px],
            -PI / 2.0 + r.s() * 0.1,
            tall * 0.4,
            tall * 0.045,
            5,
            r,
            px,
        );
    }
}

#[allow(clippy::too_many_arguments)] // a branch's state is its place, angle, length, width and depth
fn branch(
    p: &mut Painter,
    at: [f32; 2],
    a: f32,
    len: f32,
    w: f32,
    depth: u32,
    r: &mut Rng,
    px: f32,
) {
    let to = [at[0] + a.cos() * len, at[1] + a.sin() * len];
    p.line(at, to, w.max(0.35 * px), 0.6, INK);
    if depth == 0 {
        return;
    }
    let forks = 2 + (r.bits() % 2) as u32;
    for k in 0..forks {
        let spread = r.range(0.25, 0.65) * if k % 2 == 0 { 1.0 } else { -1.0 };
        let na = a + spread + r.s() * 0.12;
        // the crown spreads wide and rounded: branches lean outward and up
        let na = na + (-PI / 2.0 - na) * 0.15;
        branch(
            p,
            to,
            na,
            len * r.range(0.62, 0.8),
            w * 0.62,
            depth - 1,
            r,
            px,
        );
    }
}

/// The near bank under the blind: black mud and the dead grass standing up out of it.
fn near_bank(p: &mut Painter, v: &View, r: &mut Rng) {
    let px = v.ppp;
    let top = v.at(0.0, 0.0, 2.3)[1].min(v.h - 12.0 * px);
    let mut x = -8.0 * px;
    while x < v.w + 8.0 * px {
        let y = top + r.s() * 3.0 * px + (x * 0.01 / px).sin() * 4.0 * px;
        p.line([x, y], [x, v.h + 20.0], 7.0 * px, 1.0 * px, INK);
        x += 5.0 * px;
    }
    for _ in 0..(160.0 * v.w / (390.0 * px)) as usize {
        let x = r.f() * v.w;
        let edge = (x / v.w - 0.5).abs() * 2.0;
        let tall = (v.h - top) * r.range(0.4, 1.3) + edge.powi(3) * v.h * 0.07 * r.f();
        let lean = r.s() * 0.35;
        let base = [x, v.h + 4.0 * px];
        let mid = [x + lean * tall * 0.4, base[1] - tall * 0.55];
        let tip = [x + lean * tall, base[1] - tall];
        let w = r.range(0.6, 1.6) * px;
        p.line(base, mid, w, 0.6, INK);
        p.line(mid, tip, w * 0.6, 0.6, INK);
    }
    for _ in 0..40 {
        let x = r.f() * v.w;
        let y = r.range(top + 6.0 * px, v.h);
        p.line(
            [x, y],
            [x + r.s() * 8.0 * px, y - 6.0 * px],
            0.6 * px,
            0.6,
            [0.6, 0.58, 0.55, 1.0],
        );
    }
}
