//! A golden eagle circling over the valley, below the ledge: seen from above, its back and its long
//! fingered wings, smaller for being further down, and hidden where it passes under the bench. Golden
//! eagles hunt bighorn lambs on ledges (the Idaho page in SOURCES.md); here it only circles.

use crate::brush::{hex, mix, Hand};
use crate::view::View;

/// Where it is at time `t` (s): (s, x) on the ground plane and its heading (radians, + toward +x from +s).
fn at(t: f64) -> (f64, f64, f64) {
    let w = std::f64::consts::TAU / 26.0;
    let a = t * w;
    let c = [0.9 * (t * 0.031).sin(), 0.0];
    let r = 2.45;
    let s = c[0] + r * a.cos();
    let x = c[1] + r * 0.82 * a.sin();
    // its heading: the path's tangent
    let ds = -r * a.sin();
    let dx = r * 0.82 * a.cos();
    (s, x, dx.atan2(ds))
}

/// How much smaller it looks for being below the ledge.
const FAR: f64 = 0.55;

pub fn paint(h: &mut Hand, v: &View, t: f64, hidden: impl Fn(f64, f64) -> bool) {
    let (s, x, head) = at(t);
    let (cs, sn) = (head.cos(), head.sin());
    // the bird's frame: forward (along its heading) and right, on the ground plane, metres
    let pt = |f: f64, r: f64| {
        let ss = s + (f * cs - r * sn) * FAR;
        let xx = x + (f * sn + r * cs) * FAR;
        (ss, xx)
    };
    let brown = hex(0x3b2a1e);
    let wing = hex(0x4a3726);
    let gold = hex(0xb98b45);
    let before = h.strokes.len();
    h.rag = 0.6;
    h.dry = 0.4;
    // the wings: each a few strokes from the shoulder out, ending in the spread primaries
    let flex = 0.04 * (t * 1.3).sin();
    for side in [-1.0, 1.0] {
        for k in 0..4 {
            let back = k as f64 * 0.07;
            let (a0, a1) = (
                pt(0.05 - back, side * 0.08),
                pt(-0.02 - back - flex, side * 0.95),
            );
            let w = v.len(0.07 * FAR * (1.0 - k as f64 * 0.15));
            h.stroke(
                v.px(a0.0, a0.1),
                v.px(a1.0, a1.1),
                w,
                mix(wing, brown, k as f64 / 3.0),
                1.0,
            );
        }
        // the fingers at the tip
        for f in 0..5 {
            let o = f as f64 * 0.045;
            let a = pt(0.02 - o, side * 0.9);
            let b = pt(0.04 - o * 1.2, side * 1.08);
            h.stroke(v.px(a.0, a.1), v.px(b.0, b.1), v.len(0.012), brown, 1.0);
        }
    }
    // the body, the golden nape, the tail
    let (b0, b1) = (pt(0.32, 0.0), pt(-0.32, 0.0));
    h.stroke(
        v.px(b0.0, b0.1),
        v.px(b1.0, b1.1),
        v.len(0.07 * FAR),
        brown,
        1.0,
    );
    let (n0, n1) = (pt(0.3, 0.0), pt(0.18, 0.0));
    h.stroke(
        v.px(n0.0, n0.1),
        v.px(n1.0, n1.1),
        v.len(0.05 * FAR),
        gold,
        1.0,
    );
    let (t0, t1) = (pt(-0.3, 0.0), pt(-0.5, 0.0));
    h.stroke(
        v.px(t0.0, t0.1),
        v.px(t1.0, t1.1),
        v.len(0.06 * FAR),
        wing,
        1.0,
    );
    // under the bench it can't be seen: a stroke whose middle is under the rock is left out
    let mut kept = before;
    for i in before..h.strokes.len() {
        let st = h.strokes[i];
        let m = [
            (st.a[0] + st.b[0]) as f64 * 0.5,
            (st.a[1] + st.b[1]) as f64 * 0.5,
        ];
        let g = v.ground(m);
        if !hidden(g[0], g[1]) {
            h.strokes[kept] = st;
            kept += 1;
        }
    }
    h.strokes.truncate(kept);
}
