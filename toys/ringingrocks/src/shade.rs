//! What moves drawn in the same light as the stone: the one hard sun of `photo.rs` from the upper left,
//! so a limb, a hammer or a figure is a lit cylinder (its sun side bright, its far side in its core
//! shadow, a little sky light round the edge), its tone broken along its length by the cloth's or the
//! wood's own weave, and each throws its shadow down onto the rock it stands on.

use crate::field::hash;
use crate::photo::SUN;
use toy_kit::paint::Painter;

/// The sun's way on the sheet (pixels, y down): the light comes from up and to the left.
const TO_SUN: [f32; 2] = [-0.79, -0.62];

/// Where a point `h` metres above the ground at `foot` (world) throws its shadow, on the level of `foot`.
pub fn cast(foot: [f32; 3], h: f32) -> [f32; 3] {
    let k = h / SUN[1];
    [foot[0] - SUN[0] * k, foot[1], foot[2] - SUN[2] * k]
}

fn grey(v: f32, a: f32) -> [f32; 4] {
    let v = v.clamp(0.0, 1.0);
    [v, v, v, a]
}

/// A solid round thing from `a` to `b` (sheet px), `w` its half-width (px), of tone `tone` in full sun: drawn as its
/// core shadow, its lit half toward the sun, and the narrow bright line where the sun meets it square,
/// the tone broken every short way along by the weave (`seed` picks its pattern).
pub fn limb(p: &mut Painter, a: [f32; 2], b: [f32; 2], w: f32, tone: f32, alpha: f32, seed: u32) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let mut n = [-d[1] / l, d[0] / l];
    let mut facing = n[0] * TO_SUN[0] + n[1] * TO_SUN[1];
    if facing < 0.0 {
        n = [-n[0], -n[1]];
        facing = -facing;
    }
    // how square the sun meets its side: a limb pointing at the sun shows little of a lit side
    let side = 0.35 + 0.65 * facing;
    let r = w;
    let soft = (w * 0.12).clamp(0.6, 2.5);
    // the far side, in its own shadow, a little sky on it
    p.line(a, b, r, soft, grey(tone * 0.42, alpha));
    // the lit half toward the sun, and the narrow bright line where the sun meets it square
    let at = |o: f32| {
        [
            [a[0] + n[0] * o, a[1] + n[1] * o],
            [b[0] + n[0] * o, b[1] + n[1] * o],
        ]
    };
    let lit = tone * (0.75 + 0.5 * side);
    let [h0, h1] = at(r * 0.3);
    p.line(h0, h1, r * 0.62, soft * 1.6, grey(lit, alpha));
    let [g0, g1] = at(r * 0.6);
    p.line(
        g0,
        g1,
        r * 0.18,
        soft,
        grey(lit * 1.22 + 0.03 * side, alpha * side),
    );
    // the weave or the wood's grain: a few soft flecks along it, a shade darker or lighter, so no fill
    // is ever flat
    let flecks = ((l / w.max(1.0)) * 1.2).ceil().clamp(1.0, 16.0) as usize;
    for i in 0..flecks {
        let hh = hash(seed.wrapping_mul(0x9E37_79B9) ^ i as u32);
        let u = (hh & 0xFFF) as f32 / 4095.0;
        let o = (((hh >> 12) & 0xFF) as f32 / 255.0 - 0.5) * 1.4 * r;
        let dark = (hh >> 20) & 1 == 0;
        let c = [a[0] + d[0] * u + n[0] * o, a[1] + d[1] * u + n[1] * o];
        let lift = if dark { 0.8 } else { 1.12 };
        p.disc(
            c,
            r * 0.35,
            r * 0.3,
            grey(tone * lift * (0.6 + 0.4 * side), alpha * 0.5),
        );
    }
}

/// A solid round lump (a head, a crown, a fist) at `c`, radius `r` px: dark beyond, lit toward the sun.
pub fn ball(p: &mut Painter, c: [f32; 2], r: f32, tone: f32, alpha: f32) {
    let soft = (r * 0.15).clamp(0.6, 2.0);
    p.disc(c, r, soft, grey(tone * 0.42, alpha));
    let o = |k: f32| [c[0] + TO_SUN[0] * r * k, c[1] + TO_SUN[1] * r * k];
    p.disc(o(0.2), r * 0.72, soft, grey(tone, alpha));
    p.disc(o(0.45), r * 0.32, soft, grey(tone * 1.3 + 0.03, alpha));
}

/// A shadow on the stone from `a` to `b` (sheet px), `w` wide: the rock's own shadow tone (the sky's light
/// in it), its edge the sun's penumbra.
pub fn shadow(p: &mut Painter, a: [f32; 2], b: [f32; 2], w: f32, alpha: f32) {
    p.line(
        a,
        b,
        w * 0.5,
        (w * 0.25).max(1.0),
        [0.02, 0.02, 0.02, alpha],
    );
}
