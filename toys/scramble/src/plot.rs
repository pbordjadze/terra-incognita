//! What the plotter draws, in the order a 1968 program would: the buildings round the crossing as boxes
//! of their real footprints and heights with their hidden lines taken out (`hidden`), a line at every
//! other floor on the walls that face the camera, the kerbs, the crosswalks' stripes in a light pen; then
//! each frame the crossers' trails in the two pens, the walkers as contour figures and the lights.

use crate::crowd::{Crowd, Stage};
use crate::figure;
use crate::hidden::Depth;
use crate::pen::{Pens, BLACK};
use crate::signal::Signal;
use crate::site::{add, len, mul, sub, unit, Site, V2};
use crate::trail;
use crate::view::View;
use toy_kit::paint::Painter;

/// A floor's height (m), for the lines across the walls (drawn: a usual Tokyo storey), and a window bay's
/// width (m; drawn).
const FLOOR_M: f32 = 3.6;
const BAY_M: f32 = 3.0;
/// A zebra stripe's width and the gap after it, and how long a stripe is (the crosswalk's width) (m).
const STRIPE: (f32, f32) = (0.45, 0.45);
const STRIPE_LONG: f32 = 6.0;
/// A walker's height (m).
const TALL: f32 = 1.65;
/// A crosser's trail, and the reader's, in pen widths.
const TRAIL_WIDE: f32 = 1.6;
const YOURS_WIDE: f32 = 4.5;
/// How much bigger the lamps are drawn than they are, and the least they measure (points).
const LAMP_BIG: f32 = 1.8;
const LAMP_LEAST: f32 = 7.0;

/// The fixed picture (buildings, kerbs, crosswalks), and the depths of its faces for what is drawn later.
pub fn scene(p: &mut Painter, pens: &Pens, v: &View, site: &Site, size: [f32; 2]) -> Depth {
    let mut depth = Depth::new(size);
    for b in &site.buildings {
        let n = b.pts.len();
        for i in 0..n {
            let (a, c) = (b.pts[i], b.pts[(i + 1) % n]);
            depth.face(
                v,
                &[
                    [a[0], a[1], 0.0],
                    [c[0], c[1], 0.0],
                    [c[0], c[1], b.h],
                    [a[0], a[1], b.h],
                ],
            );
        }
        let roof: Vec<[f32; 3]> = b.pts.iter().map(|q| [q[0], q[1], b.h]).collect();
        depth.face(v, &roof);
    }
    depth.seal();
    for k in &site.kerbs {
        for w in k.windows(2) {
            depth.line(
                v,
                [w[0][0], w[0][1], 0.0],
                [w[1][0], w[1][1], 0.0],
                |a, b| {
                    pens.line(p, a, b, BLACK, 0.9, 1.0);
                },
            );
        }
    }
    for c in site.crosswalks.iter().filter(|c| c.marked) {
        stripes(p, pens, v, &depth, c.a, c.b);
    }
    for b in &site.buildings {
        prism(p, pens, v, Some(&depth), &b.pts, [0.0, b.h], true);
    }
    depth
}

/// One crosswalk's stripes, each a single thin stroke down its middle: the paint is there, under the
/// crossers' broader pens.
fn stripes(p: &mut Painter, pens: &Pens, v: &View, depth: &Depth, a: V2, b: V2) {
    let along = unit(sub(b, a));
    let across = [-along[1], along[0]];
    let n = (len(sub(b, a)) / (STRIPE.0 + STRIPE.1)).floor() as usize;
    let h = STRIPE_LONG * 0.5;
    for i in 0..n {
        let s = add(a, mul(along, (i as f32 + 0.5) * (STRIPE.0 + STRIPE.1)));
        let (q0, q1) = (add(s, mul(across, -h)), add(s, mul(across, h)));
        depth.line(v, [q0[0], q0[1], 0.0], [q1[0], q1[1], 0.0], |a, b| {
            pens.line(p, a, b, BLACK, 0.8, 1.0);
        });
    }
}

/// A building (or a car) as a box on its footprint from `z[0]` up to `z[1]`: its edges, less what `depth`
/// hides (without one, only the walls that face the camera are drawn), with a line at every floor and
/// every window bay on the walls that face the camera if `floors`.
pub fn prism(
    p: &mut Painter,
    pens: &Pens,
    v: &View,
    depth: Option<&Depth>,
    pts: &[V2],
    z: [f32; 2],
    floors: bool,
) {
    let (z0, h) = (z[0], z[1]);
    let n = pts.len();
    let shows = |i: usize| {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let d = sub(b, a);
        // anticlockwise: outward is to the right of each side
        v.faces([a[0], a[1], 0.0], [d[1], -d[0]])
    };
    let roof = v.eye[2] > h;
    let floors = if floors {
        ((h - z0) / FLOOR_M).floor() as usize
    } else {
        0
    };
    let mut seg = |a: [f32; 3], b: [f32; 3], ink: f32| match depth {
        Some(d) => d.line(v, a, b, |s, e| pens.line(p, s, e, BLACK, ink, 1.0)),
        None => {
            if let Some((s, e)) = v.line(a, b) {
                pens.line(p, s, e, BLACK, ink, 1.0);
            }
        }
    };
    let all = depth.is_some();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let (here, before) = (shows(i), shows((i + n - 1) % n));
        if here {
            seg([a[0], a[1], z0], [b[0], b[1], z0], 0.9);
            for f in 1..floors {
                let z = z0 + f as f32 * FLOOR_M;
                seg([a[0], a[1], z], [b[0], b[1], z], 0.4);
            }
            // the window bays: a line up the wall every BAY_M, between the ground floor and the roof
            if floors > 1 {
                let d = sub(b, a);
                let bays = (len(d) / BAY_M).floor() as usize;
                for k in 1..bays {
                    let q = add(a, mul(d, k as f32 / bays as f32));
                    seg([q[0], q[1], z0 + FLOOR_M], [q[0], q[1], h], 0.3);
                }
            }
        }
        if here || roof || all {
            seg([a[0], a[1], h], [b[0], b[1], h], 0.95);
        }
        if here || before || all {
            seg([a[0], a[1], z0], [a[0], a[1], h], 0.95);
        }
    }
}

/// The crossers' trails: the last few seconds of each, in solid ink of one width, each stroke there whole
/// until it is old enough to go.
pub fn trails(p: &mut Painter, pens: &Pens, v: &View, depth: &Depth, crowd: &Crowd) {
    let now = crowd.now;
    for w in &crowd.walkers {
        if w.trail.is_empty() {
            continue;
        }
        let yours = w.pen as usize == BLACK;
        let (lasts, wide) = if yours {
            (trail::LASTS_YOURS, YOURS_WIDE)
        } else {
            (trail::LASTS, TRAIL_WIDE)
        };
        // the pen is still down while it crosses (or is led): the trail runs on to its feet
        let down = matches!(w.stage, Stage::Cross | Stage::Yours);
        let mut prev = down.then_some(w.p);
        for q in w.trail.recent(now, lasts) {
            if let Some(a) = prev {
                let a3 = [a[0], a[1], 0.0];
                if depth.sees(v, a3) {
                    if let Some((s, e)) = v.line(a3, [q.at[0], q.at[1], 0.0]) {
                        pens.solid(p, s, e, w.pen as usize, wide);
                    }
                }
            }
            prev = Some(q.at);
        }
    }
}

/// Every walker on screen as a figure, the farthest first so that the nearer hide them. `seen` is the
/// caller's to keep, so that a frame makes nothing new.
pub fn figures(
    p: &mut Painter,
    pens: &Pens,
    v: &View,
    depth: &Depth,
    crowd: &Crowd,
    size: [f32; 2],
    seen: &mut Vec<(f32, usize, V2)>,
) {
    seen.clear();
    for (i, w) in crowd.walkers.iter().enumerate() {
        if let Some((s, z)) = v.project([w.p[0], w.p[1], 0.0]) {
            if s[0] > -20.0
                && s[0] < size[0] + 20.0
                && s[1] > -10.0
                && s[1] < size[1] + 60.0
                && depth.sees(v, [w.p[0], w.p[1], 0.8])
            {
                seen.push((z, i, s));
            }
        }
    }
    seen.sort_by(|a, b| b.0.total_cmp(&a.0));
    for &(z, i, foot) in seen.iter() {
        let w = &crowd.walkers[i];
        let yours = w.stage == Stage::Yours;
        let h = TALL * v.scale(z) * if yours { 1.25 } else { 1.0 };
        // which way it faces on the screen: where it will be in a moment
        let ahead = add(w.p, mul(if len(w.v) > 0.1 { w.v } else { w.kerb_n }, -0.5));
        let facing = match v.project([ahead[0], ahead[1], 0.0]) {
            Some((s, _)) if (s[0] - foot[0]).abs() > 0.01 => (s[0] - foot[0]).signum(),
            _ => 1.0,
        };
        let facing = if len(w.v) > 0.1 { -facing } else { facing };
        let moving = (len(w.v) / 0.6).min(1.0);
        let body = figure::place(&figure::contour(w.gait, moving), foot, h, facing);
        let head = [
            foot[0] + figure::HEAD.0[0] * h * facing,
            foot[1] - figure::HEAD.0[1] * h,
        ];
        if yours {
            // the reader's own: filled solid in its pen, and gone over with a broad one
            for k in 0..figure::N {
                pens.line(p, body[k], body[(k + 1) % figure::N], BLACK, 1.0, 3.0);
            }
            for (a, b, r) in figure::BODY {
                let a = [foot[0] + a[0] * h * facing, foot[1] - a[1] * h];
                let b = [foot[0] + b[0] * h * facing, foot[1] - b[1] * h];
                pens.line(p, a, b, BLACK, 1.0, 2.0 * r * h / pens.w * pens.ppp);
            }
            let r = figure::HEAD.1 * h * 1.15;
            pens.line(p, head, head, BLACK, 1.0, 2.0 * r / pens.w * pens.ppp);
            continue;
        }
        for (a, b, r) in figure::BODY {
            let a = [foot[0] + a[0] * h * facing, foot[1] - a[1] * h];
            let b = [foot[0] + b[0] * h * facing, foot[1] - b[1] * h];
            pens.blank(p, a, b, r * h);
        }
        pens.blank(p, head, head, figure::HEAD.1 * h);
        let ink = if h < 6.0 { 0.75 } else { 0.95 };
        pens.path(p, &body, true, BLACK, ink);
        pens.circle(p, head, figure::HEAD.1 * h, BLACK, ink);
    }
}

/// The walk lights: one on a post beside each end of each painted crosswalk, the red lamp over the blue
/// (Japan's walk light is called blue), the lit one filled solid in its own ink, the dark one an empty
/// outline; the blue blinks as the walk ends. They are drawn larger than they are, and swell for a moment
/// when they change.
pub fn signals(p: &mut Painter, pens: &Pens, v: &View, site: &Site, signal: &Signal, t: f32) {
    let walk = signal.walk_lamp(t);
    let stop = signal.stop_lamp();
    let swell = 1.0 + 0.9 * (-signal.age(t) * 3.0).exp();
    for c in site.crosswalks.iter().filter(|c| c.marked) {
        for (s, e) in [(c.a, c.b), (c.b, c.a)] {
            let along = unit(sub(e, s));
            let across = [-along[1], along[0]];
            let at = add(
                add(s, mul(along, -1.2)),
                mul(across, STRIPE_LONG * 0.5 + 0.8),
            );
            let Some((foot, z)) = v.project([at[0], at[1], 0.0]) else {
                continue;
            };
            let k = v.scale(z);
            let bw = (0.45 * k * LAMP_BIG).max(LAMP_LEAST) * swell;
            let bh = bw * 1.1;
            let top = [foot[0], foot[1] - (2.9 * k).max(bh * 2.4)];
            pens.line(p, foot, top, BLACK, 0.9, 1.4);
            for (lamp, lit, pen) in [(-2.0, stop, 0usize), (-1.0, walk, 1usize)] {
                let y = top[1] + lamp * bh;
                let q = [
                    [top[0] - bw * 0.5, y],
                    [top[0] + bw * 0.5, y],
                    [top[0] + bw * 0.5, y + bh],
                    [top[0] - bw * 0.5, y + bh],
                ];
                let (ca, cb) = ([top[0], y + bw * 0.5], [top[0], y + bh - bw * 0.5]);
                if lit {
                    pens.fill(p, ca, cb, bw * 0.5, pen);
                } else {
                    pens.blank(p, ca, cb, bw * 0.5);
                }
                pens.path(p, &q, true, BLACK, 0.9);
            }
        }
    }
}
