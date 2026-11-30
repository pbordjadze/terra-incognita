//! What the plotter draws, in the order a 1968 program would: the buildings round the crossing as boxes
//! of their real footprints and heights (only the walls that face the camera, and a line at every floor),
//! the kerbs, the crosswalks' stripes filled by hatching; then each frame the walkers as contour figures,
//! the lights at the corners, and the strokes the crossers leave.

use crate::crowd::{Crowd, Ink, Stage};
use crate::figure;
use crate::pen::{Pens, BLACK};
use crate::signal::Signal;
use crate::site::{add, len, mul, sub, unit, Site, V2};
use crate::view::View;
use toy_kit::paint::Painter;

/// A floor's height (m), for the lines across the walls (drawn: a usual Tokyo storey).
const FLOOR_M: f32 = 3.6;
/// A zebra stripe's width and the gap after it, and how long a stripe is (the crosswalk's width) (m).
const STRIPE: (f32, f32) = (0.45, 0.45);
const STRIPE_LONG: f32 = 6.0;
/// A walker's height (m).
const TALL: f32 = 1.65;

/// The fixed picture: buildings, kerbs, crosswalks.
pub fn scene(p: &mut Painter, pens: &Pens, v: &View, site: &Site) {
    for k in &site.kerbs {
        for w in k.windows(2) {
            if let Some((a, b)) = v.line([w[0][0], w[0][1], 0.0], [w[1][0], w[1][1], 0.0]) {
                pens.line(p, a, b, BLACK, 0.9, 1.0);
            }
        }
    }
    for c in site.crosswalks.iter().filter(|c| c.marked) {
        stripes(p, pens, v, c.a, c.b);
    }
    // the buildings, farthest first
    let mut order: Vec<usize> = (0..site.buildings.len()).collect();
    let dist = |i: usize| {
        let b = &site.buildings[i];
        let c = b.pts.iter().fold([0.0, 0.0], |s, q| add(s, *q));
        let c = mul(c, 1.0 / b.pts.len() as f32);
        len(sub(c, [v.eye[0], v.eye[1]]))
    };
    order.sort_by(|&a, &b| dist(b).total_cmp(&dist(a)));
    for i in order {
        prism(
            p,
            pens,
            v,
            &site.buildings[i].pts,
            [0.0, site.buildings[i].h],
            true,
        );
    }
}

/// One crosswalk's stripes, each hatched along its length.
fn stripes(p: &mut Painter, pens: &Pens, v: &View, a: V2, b: V2) {
    let along = unit(sub(b, a));
    let across = [-along[1], along[0]];
    let n = (len(sub(b, a)) / (STRIPE.0 + STRIPE.1)).floor() as usize;
    for i in 0..n {
        let s = add(
            a,
            mul(along, i as f32 * (STRIPE.0 + STRIPE.1) + STRIPE.1 * 0.5),
        );
        let e = add(s, mul(along, STRIPE.0));
        let h = STRIPE_LONG * 0.5;
        let q = [
            add(s, mul(across, -h)),
            add(s, mul(across, h)),
            add(e, mul(across, h)),
            add(e, mul(across, -h)),
        ];
        let mut pts = [[0.0; 2]; 4];
        for (k, c) in q.iter().enumerate() {
            match v.project([c[0], c[1], 0.0]) {
                Some((s, _)) => pts[k] = s,
                None => return,
            }
        }
        pens.hatch(p, pts, 0.9, BLACK, 0.85);
    }
}

/// A building (or a car) as a box on its footprint from `z[0]` up to `z[1]`: the walls that face the camera,
/// outlined, with a line at every floor if `floors`; the roof's edge.
pub fn prism(p: &mut Painter, pens: &Pens, v: &View, pts: &[V2], z: [f32; 2], floors: bool) {
    let (z0, h) = (z[0], z[1]);
    let n = pts.len();
    let shows: Vec<bool> = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let d = sub(b, a);
            // anticlockwise: outward is to the right of each side
            v.faces([a[0], a[1], 0.0], [d[1], -d[0]])
        })
        .collect();
    let roof = v.eye[2] > h;
    let floors = if floors {
        ((h - z0) / FLOOR_M).floor() as usize
    } else {
        0
    };
    let mut seg = |a: [f32; 3], b: [f32; 3], ink: f32| {
        if let Some((s, e)) = v.line(a, b) {
            pens.line(p, s, e, BLACK, ink, 1.0);
        }
    };
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        if shows[i] {
            seg([a[0], a[1], z0], [b[0], b[1], z0], 0.9);
            for f in 1..floors {
                let z = z0 + f as f32 * FLOOR_M;
                seg([a[0], a[1], z], [b[0], b[1], z], 0.45);
            }
        }
        if shows[i] || roof {
            seg([a[0], a[1], h], [b[0], b[1], h], 0.95);
        }
        if shows[i] || shows[(i + n - 1) % n] {
            seg([a[0], a[1], z0], [a[0], a[1], h], 0.95);
        }
    }
}

/// The strokes the crossers left since last time, for the sheet.
pub fn strokes(p: &mut Painter, pens: &Pens, v: &View, ink: &[Ink]) {
    for s in ink {
        let wide = if s.pen as usize == BLACK { 3.0 } else { 1.0 };
        if let Some((a, b)) = v.line([s.a[0], s.a[1], 0.0], [s.b[0], s.b[1], 0.0]) {
            if s.a == s.b {
                // the pen set down: a dot a little wider than its line
                pens.line(p, a, a, s.pen as usize, 0.9, wide * 2.2);
            } else {
                pens.line(p, a, b, s.pen as usize, 0.82, wide);
            }
        }
    }
}

/// Every walker on screen as a figure, the farthest first so that the nearer hide them.
pub fn figures(p: &mut Painter, pens: &Pens, v: &View, crowd: &Crowd, size: [f32; 2]) {
    let mut seen: Vec<(f32, usize, V2)> = Vec::with_capacity(crowd.walkers.len());
    for (i, w) in crowd.walkers.iter().enumerate() {
        if let Some((s, z)) = v.project([w.p[0], w.p[1], 0.0]) {
            if s[0] > -20.0 && s[0] < size[0] + 20.0 && s[1] > -10.0 && s[1] < size[1] + 60.0 {
                seen.push((z, i, s));
            }
        }
    }
    seen.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (z, i, foot) in seen {
        let w = &crowd.walkers[i];
        let h = TALL * v.scale(z);
        // which way it faces on the screen: where it will be in a moment
        let ahead = add(w.p, mul(if len(w.v) > 0.1 { w.v } else { w.kerb_n }, -0.5));
        let facing = match v.project([ahead[0], ahead[1], 0.0]) {
            Some((s, _)) if (s[0] - foot[0]).abs() > 0.01 => (s[0] - foot[0]).signum(),
            _ => 1.0,
        };
        let facing = if len(w.v) > 0.1 { -facing } else { facing };
        let moving = (len(w.v) / 0.6).min(1.0);
        let body = figure::place(&figure::contour(w.gait, moving), foot, h, facing);
        for (a, b, r) in figure::BODY {
            let a = [foot[0] + a[0] * h * facing, foot[1] - a[1] * h];
            let b = [foot[0] + b[0] * h * facing, foot[1] - b[1] * h];
            pens.blank(p, a, b, r * h);
        }
        let head = [
            foot[0] + figure::HEAD.0[0] * h * facing,
            foot[1] - figure::HEAD.0[1] * h,
        ];
        pens.blank(p, head, head, figure::HEAD.1 * h);
        let pen = if w.stage == Stage::Yours {
            w.pen as usize
        } else {
            BLACK
        };
        let ink = if h < 6.0 { 0.75 } else { 0.95 };
        if w.stage == Stage::Yours {
            // the reader's own, gone over twice with a broader pen
            for k in 0..figure::N {
                pens.line(p, body[k], body[(k + 1) % figure::N], pen, 1.0, 2.6);
            }
            pens.line(
                p,
                head,
                head,
                pen,
                1.0,
                figure::HEAD.1 * h * 2.0 / pens.w * pens.ppp,
            );
            continue;
        }
        pens.path(p, &body, true, pen, ink);
        pens.circle(p, head, figure::HEAD.1 * h, pen, ink);
    }
}

/// The walk lights: one on a post beside each end of each painted crosswalk, the red lamp over the blue
/// (Japan's walk light is called blue), the lit one filled by hatching in its own ink.
pub fn signals(p: &mut Painter, pens: &Pens, v: &View, site: &Site, signal: &Signal, t: f32) {
    let walk = signal.walk_lamp(t);
    for c in site.crosswalks.iter().filter(|c| c.marked) {
        for (s, e) in [(c.a, c.b), (c.b, c.a)] {
            let along = unit(sub(e, s));
            let across = [-along[1], along[0]];
            let at = add(
                add(s, mul(along, -1.2)),
                mul(across, STRIPE_LONG * 0.5 + 0.8),
            );
            let (Some((foot, z)), Some((top, _))) = (
                v.project([at[0], at[1], 0.0]),
                v.project([at[0], at[1], 2.9]),
            ) else {
                continue;
            };
            let k = v.scale(z);
            pens.line(p, foot, top, BLACK, 0.9, 1.0);
            let (bw, bh) = (0.45 * k, 0.5 * k);
            for (lamp, lit, pen) in [(0.0, !walk, 0usize), (1.0, walk, 1usize)] {
                let y = top[1] + lamp * bh;
                let q = [
                    [top[0] - bw * 0.5, y],
                    [top[0] + bw * 0.5, y],
                    [top[0] + bw * 0.5, y + bh],
                    [top[0] - bw * 0.5, y + bh],
                ];
                if lit {
                    pens.hatch(p, q, 0.35, pen, 0.95);
                } else {
                    pens.path(p, &q, true, BLACK, 0.8);
                }
            }
        }
    }
}
