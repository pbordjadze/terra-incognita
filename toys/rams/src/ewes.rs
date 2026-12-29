//! A band of bighorn ewes far below, grazing the meadow in the mountain's shadow: the rut's audience, as
//! on Ram Mountain, where the ewes keep to the slopes below the rams. From this high each is a small brown
//! back, its white rump patch the brightest thing about it, its shadow beside it. They wander slowly,
//! heads down; at a clash they all throw their heads up and look toward the ledge for a moment.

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
const FAR: f64 = 0.8;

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
        let o = 0.05 * size;
        let sh = |q: [f64; 2]| [q[0] + v.across[0] * v.len(o), q[1] + v.across[1] * v.len(o)];
        let w = v.len(0.065 * size);
        // her shadow, laid east
        h.stroke(sh(pt(-0.1)), sh(pt(0.12)), w, shade, 0.8);
        // the back, lit along its top; the head down to the grass, or up and turned
        h.stroke(pt(-0.1), pt(0.08), w, coat, 1.0);
        h.stroke(pt(-0.08), pt(0.06), w * 0.55, mix(coat, back, 0.8), 1.0);
        let neck = 0.13 + 0.05 * alert;
        h.stroke(pt(0.08), pt(neck), w * 0.55, coat, 1.0);
        // the white rump, the brightest thing in the shade
        h.dab(pt(-0.11), w * 0.9, v.along, rump, 0.95);
    }
    h.dry = 0.0;
}
