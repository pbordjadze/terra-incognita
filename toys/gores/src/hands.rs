//! The four brass hands that hold the sheet's corners: jointed arms reaching in from beyond the table's
//! edges, as a workshop's brass instruments are made (rods, pinned joints, a two-jawed clip), each bent at
//! its elbow to reach its corner wherever the sheet is drawn.

use crate::sheet::{Sheet, View};
use toy_kit::paint::{pm, Painter};

const BRASS: [f32; 4] = [0.72, 0.55, 0.25, 1.0];
const BRASS_DARK: [f32; 4] = [0.36, 0.25, 0.10, 1.0];
const BRASS_LIGHT: [f32; 4] = [0.97, 0.86, 0.55, 0.9];
pub const CORNERS: [(f32, f32); 4] = [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];

/// Where the arm of corner (sx, sy) stands, beyond the screen's edge (pixels).
fn base(v: &View, sx: f32, sy: f32) -> [f32; 2] {
    [
        if sx > 0.0 {
            v.w - 0.035 * v.w
        } else {
            0.035 * v.w
        },
        v.centre[1] - sy * 0.24 * v.h,
    ]
}

/// The hand's place on the screen now (pixels): at its corner once the skin is flat, drawn in from its base
/// as it reaches.
pub fn hand_px(sheet: &Sheet, v: &View, sx: f32, sy: f32) -> [f32; 2] {
    let zoom = sheet.zoom(v);
    let h = v.screen(sheet.hand(sx, sy), zoom);
    let b = base(v, sx, sy);
    let k = sheet.hands_in();
    [b[0] + (h[0] - b[0]) * k, b[1] + (h[1] - b[1]) * k]
}

/// The elbow of a two-rod arm from `b` to `h`, each rod `len` long, bent toward `away`.
fn elbow(b: [f32; 2], h: [f32; 2], len: f32, away: [f32; 2]) -> [f32; 2] {
    let m = [(b[0] + h[0]) * 0.5, (b[1] + h[1]) * 0.5];
    let d = [h[0] - b[0], h[1] - b[1]];
    let dist = d[0].hypot(d[1]).max(1e-3);
    let rise = (len * len - 0.25 * dist * dist).max(0.0).sqrt();
    let mut n = [-d[1] / dist, d[0] / dist];
    if n[0] * away[0] + n[1] * away[1] < 0.0 {
        n = [-n[0], -n[1]];
    }
    [m[0] + n[0] * rise, m[1] + n[1] * rise]
}

fn rod(p: &mut Painter, a: [f32; 2], b: [f32; 2], s: f32) {
    p.line(a, b, 5.5 * s, 0.8, pm(BRASS_DARK));
    p.line(a, b, 3.8 * s, 0.6, pm(BRASS));
    let o = [-1.4 * s, -1.4 * s];
    p.line(
        [a[0] + o[0], a[1] + o[1]],
        [b[0] + o[0], b[1] + o[1]],
        0.9 * s,
        0.6,
        pm(BRASS_LIGHT),
    );
}

fn joint(p: &mut Painter, c: [f32; 2], r: f32, s: f32) {
    p.disc(c, r * s, 0.8, pm(BRASS_DARK));
    p.disc(c, (r - 1.6) * s, 0.6, pm(BRASS));
    p.disc(
        [c[0] - 0.3 * r * s, c[1] - 0.3 * r * s],
        0.35 * r * s,
        1.0,
        pm(BRASS_LIGHT),
    );
    p.disc(c, 1.3 * s, 0.5, pm(BRASS_DARK));
}

/// Paints the four arms (their shadows first) into `p`.
pub fn paint(p: &mut Painter, sheet: &Sheet, v: &View) {
    let k = sheet.hands_in();
    if k <= 0.0 {
        return;
    }
    let s = v.ppp;
    let len = 0.25 * v.w.min(0.7 * v.h);
    let shadow = [0.0, 0.0, 0.0, 0.16 * k];
    let off = [9.0 * s, 13.0 * s];
    let arms: Vec<([f32; 2], [f32; 2], [f32; 2])> = CORNERS
        .iter()
        .map(|&(sx, sy)| {
            let b = base(v, sx, sy);
            let h = hand_px(sheet, v, sx, sy);
            // bent up or down, never off the screen's side
            let away = [0.0, -sy];
            (b, elbow(b, h, len, away), h)
        })
        .collect();
    for (b, e, h) in &arms {
        let o = |q: [f32; 2]| [q[0] + off[0], q[1] + off[1]];
        p.line(o(*b), o(*e), 5.0 * s, 4.0 * s, shadow);
        p.line(o(*e), o(*h), 5.0 * s, 4.0 * s, shadow);
        p.disc(o(*h), 9.0 * s, 4.0 * s, shadow);
    }
    for (b, e, h) in &arms {
        // the arm's foot, screwed to the table's edge
        p.disc(*b, 11.0 * s, 0.8, pm(BRASS_DARK));
        joint(p, *b, 9.0, s);
        rod(p, *b, *e, s);
        rod(p, *e, *h, s);
        joint(p, *e, 7.0, s);
        // the clip: two jaws round the paper's corner
        let d = [h[0] - e[0], h[1] - e[1]];
        let n = d[0].hypot(d[1]).max(1e-3);
        let (ux, uy) = (d[0] / n, d[1] / n);
        for side in [-1.0f32, 1.0] {
            let tip = [
                h[0] + ux * 7.0 * s - uy * side * 4.0 * s,
                h[1] + uy * 7.0 * s + ux * side * 4.0 * s,
            ];
            p.line(*h, tip, 1.8 * s, 0.6, pm(BRASS_DARK));
        }
        joint(p, *h, 6.0, s);
    }
}
