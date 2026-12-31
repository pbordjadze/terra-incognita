//! A band of bighorn ewes far below, grazing the meadow in the mountain's shadow: the rut's audience, as
//! on Ram Mountain, where the ewes keep to the slopes below the rams. From this high each is a small brown
//! back with a head on its neck and four thin legs, its white rump patch the brightest thing about it, its
//! shadow beside it with the legs' lines in it. They wander slowly, heads down; at a clash they all throw their heads up and look toward the ledge for a moment.

use crate::brush::{hex, mix, Hand};
use crate::view::View;

/// Each ewe: where she grazes (s, x; m), her own pace and phase; the last two are lambs.
const BAND: [(f64, f64, f64, f64); 7] = [
    (-0.6, 1.86, 0.9, 0.0),
    (-0.2, 2.02, 1.1, 1.7),
    (0.15, 1.82, 0.8, 3.1),
    (0.5, 1.97, 1.2, 4.4),
    (-0.4, 2.14, 1.0, 5.2),
    (0.0, 1.92, 1.4, 2.3),
    (0.35, 2.08, 1.3, 0.9),
];

/// How much smaller they look for being far below the ledge.
const FAR: f64 = 1.2;

/// Paints the band at time `t`, `since` the last clash (s).
pub fn paint(h: &mut Hand, v: &View, t: f64, since: f64) {
    // heads up at the crack, for a couple of seconds, then back to grazing
    let alert = if since < 2.6 {
        (since / 0.25).min(1.0) * (1.0 - ((since - 2.0) / 0.6).clamp(0.0, 1.0))
    } else {
        0.0
    };
    let coat = hex(0x6f5e4c);
    let back = hex(0x857260);
    let rump = hex(0xe4ded2);
    let shade = hex(0x3f483d);
    let legs = hex(0x7a6450);
    let face = hex(0x8a7866);
    h.wash = 1.0;
    h.rag = 0.3;
    h.dry = 0.1;
    for (k, &(s0, x0, pace, ph)) in BAND.iter().enumerate() {
        let lamb = k >= 5;
        let size = if lamb { 0.65 } else { 1.0 } * FAR;
        // she drifts a step at a time along the slope, turning as she grazes
        let u = t * 0.05 * pace + ph;
        let s = s0 + 0.35 * (u * 0.7).sin() + 0.08 * (u * 2.3).sin();
        let x = x0 + 0.08 * (u * 0.9 + 1.0).cos();
        let graze = (u * 1.3).sin() * 1.2 + ph;
        // looking up, every one turns toward the ledge (west, -x)
        let toward = std::f64::consts::PI * 1.5;
        let head = graze + (toward - graze) * alert;
        let d = [head.cos(), head.sin()];
        let pt = |f: f64| v.px(s + d[0] * f * size, x + d[1] * f * size);
        // across her (her right), for the legs and ears
        let side = |f: f64, y: f64| {
            v.px(
                s + (d[0] * f - d[1] * y) * size,
                x + (d[1] * f + d[0] * y) * size,
            )
        };
        let o = 0.07 * size;
        let sh = |q: [f64; 2], k: f64| {
            [
                q[0] + v.across[0] * v.len(o * k),
                q[1] + v.across[1] * v.len(o * k),
            ]
        };
        let w = v.len(0.06 * size);
        let leg = v.len(0.016 * size).max(0.5 * v.ppp);
        let neck = 0.13 + 0.05 * alert;
        // her shadow, laid east: the body, the head, and the four legs as thin lines from each hoof
        h.stroke(sh(pt(-0.1), 1.0), sh(pt(0.1), 1.0), w * 0.9, shade, 0.8);
        h.dab(sh(pt(neck + 0.04), 1.1), w * 0.6, v.along, shade, 0.8);
        let feet = [(-0.1, 0.05), (-0.1, -0.05), (0.08, 0.05), (0.08, -0.05)];
        for &(f, y) in &feet {
            let foot = side(f, y * 1.9);
            h.stroke(foot, sh(side(f, y), 1.0), leg, shade, 0.8);
        }
        // the legs, striding a little as she grazes, showing past her flanks
        let step = (u * 9.0).sin() * 0.015;
        for (j, &(f, y)) in feet.iter().enumerate() {
            let swing = if j % 2 == 0 { step } else { -step };
            h.stroke(side(f, y * 0.7), side(f + swing, y * 1.9), leg, legs, 1.0);
        }
        // the back, lit along its top
        h.stroke(pt(-0.1), pt(0.09), w * 0.8, coat, 1.0);
        // her haunches and her deeper chest, so she has a shape and not a log's
        h.dab(pt(-0.065), w * 1.25, d_px(v, d), coat, 1.0);
        h.dab(pt(0.045), w * 1.35, d_px(v, d), coat, 1.0);
        h.stroke(pt(-0.08), pt(0.07), w * 0.55, mix(coat, back, 0.8), 1.0);
        // the neck, and the head on it: down to the grass, or up and turned, her ears either side
        h.stroke(pt(0.08), pt(neck), w * 0.42, coat, 1.0);
        h.dab(pt(neck + 0.03), w * 0.75, d_px(v, d), face, 1.0);
        for y in [0.028, -0.028] {
            h.dab(side(neck + 0.01, y), w * 0.25, d_px(v, d), coat, 1.0);
        }
        // the white rump, the brightest thing in the shade
        h.dab(pt(-0.11), w * 0.7, v.along, rump, 0.95);
    }
    h.dry = 0.0;
}

/// Her heading on the screen, for a dab laid along her.
fn d_px(v: &View, d: [f64; 2]) -> [f64; 2] {
    let a = v.px(0.0, 0.0);
    let b = v.px(d[0], d[1]);
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let l = (x * x + y * y).sqrt().max(1e-6);
    [x / l, y / l]
}
