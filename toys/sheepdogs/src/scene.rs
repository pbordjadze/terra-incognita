//! What one sheet shows, drawn in pen and ink from above: the field at Garth Coch with its stone walls and
//! tufts of grass, the two pens of hurdles each with its handler at the gate, the flock and the two dogs.
//! The figures are drawn as the 1920s drew a cartoon animal: solid black brushed in, or the paper left white
//! inside a pen outline, a few lines for legs that change with every drawing.

use crate::flock::{left, Field, Rng, GATE, PEN_W};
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

/// Seat k's way up the field (toward the middle).
fn up(k: usize) -> [f64; 2] {
    if k == 0 {
        [0.0, 1.0]
    } else {
        [0.0, -1.0]
    }
}

/// The grass: tufts of three short strokes scattered over the field (where each is fixed, its drawing
/// new on every sheet), and the stone walls round it.
pub fn ground(pen: &mut Pen, f: Field) {
    let mut place = Rng::new(1873);
    let gap = 3.1;
    let nx = (f.hw * 2.0 / gap).ceil() as i64;
    let ny = (f.hl * 2.0 / gap).ceil() as i64;
    for j in 0..=ny {
        for i in 0..=nx {
            let p = [
                -f.hw + (i as f64 + place.unit()) * gap,
                -f.hl + (j as f64 + place.unit()) * gap,
            ];
            let size = 0.25 + 0.2 * place.unit();
            if p[0].abs() > f.hw - 1.0 || p[1].abs() > f.hl - 1.0 || place.unit() < 0.25 {
                continue;
            }
            for a in [-0.5f64, 0.0, 0.5] {
                let d = [a.sin() * size, a.cos() * size];
                let b = [p[0] + d[0] * 0.6, p[1] + d[1]];
                pen.faint(p, b, 0.7, 0.55);
            }
        }
    }
    walls(pen, f);
}

/// Dry stone walls round the field: a row of stones, each a little freehand ring, along every side.
fn walls(pen: &mut Pen, f: Field) {
    let mut place = Rng::new(1925);
    let (hw, hl) = (f.hw - 0.25, f.hl - 0.25);
    let sides = [
        ([-hw, -hl], [-hw, hl]),
        ([hw, -hl], [hw, hl]),
        ([-hw, -hl], [hw, -hl]),
        ([-hw, hl], [hw, hl]),
    ];
    for (a, b) in sides {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let mut u = 0.0;
        while u < l {
            let r = 0.22 + 0.14 * place.unit();
            let w = (u + r) / l;
            let c = [
                a[0] + (b[0] - a[0]) * w,
                a[1] + (b[1] - a[1]) * w + (place.unit() - 0.5) * 0.1,
            ];
            let c = [c[0] + (place.unit() - 0.5) * 0.12, c[1]];
            if place.unit() < 0.18 {
                pen.fill(c, [1.0, 0.0], r * 0.9, r * 0.7, 0.0);
            } else {
                pen.outline(c, [1.0, 0.0], r, r * 0.8, 0.8, 0, 0.0);
            }
            u += r * 2.0 + 0.04;
        }
    }
}

/// A hurdle: two rails and the bars across them, from `a` to `b` (a gate is one hurdle hung on a post).
fn hurdle(pen: &mut Pen, a: [f64; 2], b: [f64; 2]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    let n = [-d[1] / l * 0.09, d[0] / l * 0.09];
    pen.line([a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]], 1.3);
    pen.line([a[0] - n[0], a[1] - n[1]], [b[0] - n[0], b[1] - n[1]], 1.3);
    let bars = (l / 0.6).ceil() as usize;
    for i in 0..=bars {
        let u = i as f64 / bars as f64;
        let c = [a[0] + d[0] * u, a[1] + d[1] * u];
        pen.line(
            [c[0] + n[0] * 1.8, c[1] + n[1] * 1.8],
            [c[0] - n[0] * 1.8, c[1] - n[1] * 1.8],
            1.0,
        );
    }
    pen.dot(a, 0.09, 0.0);
    pen.dot(b, 0.09, 0.0);
}

/// Seat k's pen: three hurdles and the front with its gate, open (or shut, when `shut`).
pub fn pen(pen: &mut Pen, f: Field, k: usize, shut: bool) {
    for h in f.hurdles(k) {
        hurdle(pen, [h[0], h[1]], [h[2], h[3]]);
    }
    let ([_, y0, _, y1], face) = f.pen(k);
    let front = if face > 0.0 { y1 } else { y0 };
    let side = left(k);
    let hinge = [side * GATE * 0.5, front];
    let tip = if shut {
        [-side * GATE * 0.5, front]
    } else {
        [hinge[0] + side * 0.35, front + face * GATE * 0.95]
    };
    hurdle(pen, hinge, tip);
}

/// Seat k's handler at the gate of his pen, from above: a flat cap over his shoulders, the crook in his
/// hand (raised when his dog has won).
pub fn handler(pen: &mut Pen, f: Field, k: usize, cheer: f64) {
    let u = up(k);
    let g = f.gate(k);
    // standing outside the gate's far post, facing up the field
    let side = left(k);
    let c = [side * (PEN_W * 0.5 + 0.9), g[1] - u[1] * 1.1];
    // his shoulders in a coat behind, and over them his hat: a black crown in its brim
    let back = at(c, u, -0.22, 0.0);
    pen.fill(back, [1.0, 0.0], 0.62, 0.3, 1.0);
    pen.outline(back, [1.0, 0.0], 0.62, 0.3, 1.3, 0, 0.0);
    pen.fill(c, [1.0, 0.0], 0.46, 0.46, 1.0);
    pen.ring(c, 0.46, 1.3);
    pen.dot(c, 0.3, 0.0);
    // the crook: held out toward his dog, or raised high
    let hand = [c[0] - side * 0.45, c[1]];
    let reach = 1.2 + 0.4 * cheer;
    let tip = at(hand, u, reach, 0.25 - 0.4 * cheer);
    pen.line(hand, tip, 1.4);
    let hook = [
        at(tip, u, 0.12, 0.05),
        at(tip, u, 0.2, -0.08),
        at(tip, u, 0.1, -0.18),
    ];
    pen.path(&[tip, hook[0], hook[1], hook[2]], 1.4);
    // his arm
    pen.line([c[0] - side * 0.3, c[1]], hand, 1.1);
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

/// One mark of a score: a prize rosette pinned by the handler's edge (filled once won), drawn at the
/// screen point `c` (px) a little over `size` px across.
pub fn rosette(pen: &mut Pen, c: [f64; 2], size: f64, won: bool) {
    let n = 9;
    let r = size * 0.5;
    let ppp = pen.sheet.ppp;
    let mut prev = None;
    for i in 0..=n * 2 {
        let a = i as f64 / (n * 2) as f64 * std::f64::consts::TAU;
        let rr = r * if i % 2 == 0 { 1.0 } else { 0.78 };
        let p = [c[0] + rr * a.cos(), c[1] + rr * a.sin()];
        if let Some(q) = prev {
            pen.stroke_px(q, p, 1.2, 0.0, 1.0);
        }
        prev = Some(p);
    }
    if won {
        pen.painter.disc(
            [c[0] as f32, c[1] as f32],
            (r * 0.72) as f32,
            (0.6 * ppp) as f32,
            toy_kit::paint::pm([
                crate::ink::INK[0],
                crate::ink::INK[1],
                crate::ink::INK[2],
                1.0,
            ]),
        );
        pen.painter.disc(
            [c[0] as f32, c[1] as f32],
            (r * 0.22) as f32,
            (0.5 * ppp) as f32,
            toy_kit::paint::pm([1.0, 1.0, 1.0, 1.0]),
        );
    } else {
        let s = r * 0.35;
        pen.stroke_px([c[0] - s, c[1]], [c[0] + s, c[1]], 0.8, 0.0, 0.6);
    }
}
