//! The animals on a sheet, drawn in pen and ink from above: the flock and the two dogs (the field is
//! `stone.rs`, the handlers and the score `marks.rs`).
//! The figures are drawn as the 1920s drew a cartoon animal: solid black brushed in, or the paper left white
//! inside a pen outline, a few lines for legs that change with every drawing.

use crate::ink::{at, Pen};

/// A sheep as the sheet shows it.
#[derive(Clone, Copy, Debug, Default)]
pub struct SheepPose {
    pub p: [f64; 2],
    pub dir: [f64; 2],
    pub speed: f64,
    pub stride: f64,
    pub black: bool,
}

/// A dog as the sheet shows it.
#[derive(Clone, Copy, Debug, Default)]
pub struct DogPose {
    pub p: [f64; 2],
    pub face: [f64; 2],
    pub speed: f64,
    pub stride: f64,
    pub down: bool,
    /// how high it jumps for joy (0..1), or how low it hangs its head (-1..0)
    pub joy: f64,
}

/// The figures drawn a little larger than life, as a cartoon draws its animals.
const Z: f64 = 1.2;

fn atz(c: [f64; 2], f: [f64; 2], along: f64, across: f64) -> [f64; 2] {
    at(c, f, along * Z, across * Z)
}

/// A sheep from above: a white fleece in a scalloped outline, its white face with black ears and nose (or
/// a black one, the flock's one Black Welsh Mountain ewe), legs that show only when it runs.
pub fn sheep(pen: &mut Pen, s: &SheepPose) {
    let f = s.dir;
    let c = s.p;
    let running = s.speed > 1.2;
    if running {
        // legs: a pair forward and a pair back, swapping every stride
        let ph = (s.stride * 1.3).fract() < 0.5;
        let k = if ph { 1.0 } else { -1.0 };
        for (along, side) in [(0.42f64, 1.0), (0.42, -1.0), (-0.42, 1.0), (-0.42, -1.0)] {
            let swing = k * side * along.signum() * 0.18;
            let a = atz(c, f, along, side * 0.28);
            let b = atz(c, f, along + swing, side * 0.5);
            pen.line(a, b, 1.2);
        }
    }
    let tone = if s.black { 0.0 } else { 1.0 };
    pen.fill(c, f, (0.62) * Z, (0.42) * Z, tone);
    pen.outline(c, f, (0.6) * Z, (0.4) * Z, 1.2, 8, 0.17);
    // the head, out in front; its ears either side
    let h = atz(c, f, 0.68, 0.0);
    pen.fill(h, f, (0.2) * Z, (0.15) * Z, if s.black { 0.0 } else { 1.0 });
    pen.outline(h, f, (0.2) * Z, (0.15) * Z, 1.1, 0, 0.0);
    for side in [1.0, -1.0] {
        let e = atz(h, f, -0.06, side * 0.2);
        pen.fill(e, [-f[1] * side, f[0] * side], 0.1 * Z, 0.05 * Z, 0.0);
    }
    pen.dot(atz(h, f, 0.17, 0.0), 0.05, if s.black { 1.0 } else { 0.0 });
    if s.black {
        // the black ewe's light: the shine along her fleece and her two eyes left white, so at a phone's
        // size she reads as a sheep and not a hole in the field
        for (along, across) in [(0.25, 0.16), (-0.05, 0.2), (-0.3, 0.1)] {
            // a curl of the fleece caught in the light: a little hook of white
            let mut q = [[0.0; 2]; 6];
            for (j, p) in q.iter_mut().enumerate() {
                let a = 0.6 + j as f64 * 0.55;
                let o = atz(c, f, along + 0.09 * a.cos(), across + 0.09 * a.sin());
                *p = pen.sheet.px(o);
            }
            pen.stroke_poly_px(&q, 1.6, 1.0, 1.0);
        }
        for e in [1.0, -1.0] {
            pen.dot(atz(h, f, 0.03, e * 0.085), 0.06, 1.0);
        }
    }
}

/// Seat k's collie from above, Jerry's own kind of dog: brushed solid black (the top player's hatched to a
/// tan grey), a white collar and blaze, a plume of a tail; at a gallop its legs reach out and gather in,
/// lying down its forepaws stretch ahead.
pub fn dog(pen: &mut Pen, k: usize, d: &DogPose) {
    let f = d.face;
    let lift = 1.0 + 0.14 * d.joy.max(0.0);
    let c = d.p;
    let run = d.speed > 2.0 && !d.down;
    let ph = (d.stride * 0.55).fract();
    if run {
        // the gallop: legs flung out (front forward, hind back) then gathered under
        let out = if ph < 0.5 { 1.0 } else { 0.35 };
        for side in [1.0, -1.0] {
            pen.line(
                atz(c, f, 0.32, side * 0.12),
                atz(c, f, 0.32 + 0.38 * out, side * 0.22),
                1.6,
            );
            pen.line(
                atz(c, f, -0.32, side * 0.12),
                atz(c, f, -0.32 - 0.38 * out, side * 0.2),
                1.6,
            );
        }
    } else if d.down {
        for side in [1.0, -1.0] {
            pen.line(
                atz(c, f, 0.35, side * 0.12),
                atz(c, f, 0.72, side * 0.1),
                1.7,
            );
        }
    }
    // the tail, a curling plume behind
    let wag = if d.joy > 0.0 {
        (ph * 12.0).sin() * 0.25
    } else {
        0.08 * (ph * 6.0).sin()
    };
    let t0 = atz(c, f, -0.5, 0.0);
    let t1 = atz(c, f, -0.85, wag);
    let t2 = atz(c, f, -1.1, wag * 1.8 + 0.08);
    pen.path(&[t0, t1, t2], 3.0);
    pen.dot(t2, 0.07 * Z, 1.0);
    let (a, b) = (0.55 * lift, 0.22 * lift);
    let len = if d.down { a * 0.9 } else { a };
    pen.fill(c, f, (len) * Z, (b) * Z, if k == 0 { 0.0 } else { 1.0 });
    if k == 1 {
        // black and tan, as the 1873 winner was: hatched in close pen lines, a grey on the print
        for i in -3..=3 {
            let u = i as f64 * 0.13;
            pen.line(atz(c, f, u - 0.1, -0.16), atz(c, f, u + 0.1, 0.16), 1.5);
        }
    }
    pen.outline(c, f, (len) * Z, (b) * Z, 1.3, 0, 0.0);
    // the white collar across the neck
    let neck = atz(c, f, len * 0.75, 0.0);
    pen.fill(neck, [-f[1], f[0]], 0.2 * lift * Z, 0.07 * Z, 1.0);
    // the head and its ears, the white blaze down its nose
    let h = atz(c, f, len + 0.15, 0.0);
    pen.fill(h, f, (0.19) * Z, (0.15) * Z, 0.0);
    pen.fill(atz(h, f, 0.2, 0.0), f, 0.09 * Z, 0.07 * Z, 0.0);
    pen.line(atz(h, f, -0.05, 0.0), atz(h, f, 0.22, 0.0), 1.2 * lift);
    // (the blaze is the paper's white: a line of it)
    let a0 = pen.sheet.px(atz(h, f, -0.04, 0.0));
    let a1 = pen.sheet.px(atz(h, f, 0.24, 0.0));
    pen.stroke_px(a0, a1, 1.6, 1.0, 1.0);
    for side in [1.0, -1.0] {
        let droop = if d.joy < 0.0 { 0.05 } else { 0.0 };
        pen.line(
            atz(h, f, -0.05, side * 0.12),
            atz(h, f, -0.17 - droop, side * (0.22 + droop)),
            2.2,
        );
    }
}

/// The count-in: rings drawn round the gathered flock, one for each beat still to come.
pub fn rings(pen: &mut Pen, m: [f64; 2], r: f64, n: u32) {
    for j in 0..n.min(5) {
        pen.ring(m, r + 1.6 + j as f64 * 0.9, 1.6);
    }
}
