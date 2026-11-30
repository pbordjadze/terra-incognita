//! The drawings' figures, as Cohl drew his: a few lines of one pen. Each is in its own coordinates (a
//! mayfly's body is one unit long, head at +x, up at +y) and put on the page by a `Pen`. The forms that
//! change into others (the nymph's skin giving up the fly, the moult, the spent fly opening into a
//! blossom) are drawn with the same number of points either side and morphed point by point.

use crate::trace::Pen;
use std::f64::consts::{PI, TAU};

/// How a mayfly is drawn: its wingbeat (0 up .. 1 down), its tails' length (body lengths), whether the
/// wings are the subimago's dull ones (a second line in them), and how far the wings are open (0 folded
/// in the nymph's skin, 1 out).
#[derive(Clone, Copy, Debug)]
pub struct FlyLook {
    pub beat: f64,
    pub tails: f64,
    pub dull: bool,
    pub open: f64,
    /// Sway of the tails (radians), with the flight.
    pub sway: f64,
}

fn rot(p: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn mix(a: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// A mayfly in flight, from the side, as a cartoonist draws one: the body a long tapering loop curving up
/// at the tail, the big forewing a sail standing up from the thorax (swung through its beat), the small
/// hind wing behind it, the forelegs reaching forward, and the two long tails.
pub fn fly(pen: &mut Pen, look: FlyLook) {
    // a small round head
    pen.ring(&[
        [0.6, 0.06],
        [0.56, 0.11],
        [0.5, 0.11],
        [0.46, 0.06],
        [0.5, 0.01],
        [0.56, 0.01],
    ]);
    // the deep thorax, and the slim abdomen running back from it, curving up at its tip
    pen.ring(&[
        [0.46, 0.05],
        [0.4, 0.14],
        [0.26, 0.17],
        [0.12, 0.13],
        [-0.1, 0.07],
        [-0.34, 0.07],
        [-0.52, 0.13],
        [-0.62, 0.24],
        [-0.6, 0.15],
        [-0.46, 0.03],
        [-0.22, -0.01],
        [0.08, -0.05],
        [0.24, -0.1],
        [0.38, -0.07],
    ]);
    // its segments
    for x in [-0.04f64, -0.18, -0.32, -0.44] {
        let lift = if x < -0.3 { (-0.3 - x) * 0.5 } else { 0.0 };
        pen.line(&[[x, 0.06 + lift], [x + 0.02, -0.01 + lift]]);
    }
    // the forewings, standing straight up from the thorax, as tall as the abdomen is long: a big
    // triangle, its leading edge near upright, veins drawn in it; swung only a little with the beat;
    // folded flat while the fly is still coming out of its skin
    let swing = 0.12 * look.beat - 0.04;
    let fold = (1.0 - look.open) * 1.3;
    let base = [0.3, 0.15];
    let w = |p: [f64; 2]| add(base, rot(add(p, [-base[0], -base[1]]), swing + fold));
    let front = w([0.36, 0.15]);
    let tip = w([0.22, 1.0]);
    let back = w([-0.16, 0.3]);
    let root = w([0.1, 0.14]);
    pen.line(&[front, w([0.32, 0.6]), tip, w([0.02, 0.62]), back, root]);
    pen.line(&[w([0.3, 0.16]), w([0.21, 0.88])]);
    pen.line(&[w([0.22, 0.15]), w([0.08, 0.68])]);
    if look.dull {
        // the subimago's dull, smoky wing: a cross vein more
        pen.line(&[w([0.26, 0.45]), w([0.0, 0.45])]);
    }
    // the small hind wing, behind
    pen.line(&[
        w([0.08, 0.14]),
        w([-0.12, 0.42]),
        w([-0.2, 0.2]),
        w([-0.02, 0.12]),
    ]);
    // the forelegs reaching forward, a leg under
    pen.line(&[[0.38, -0.07], [0.6, -0.2], [0.86, -0.15]]);
    pen.line(&[[0.2, -0.08], [0.16, -0.24], [0.06, -0.3]]);
    // the two long, fine tails trailing from the tip
    let tip = [-0.61, 0.21];
    for (k, spread) in [(0usize, 0.1), (1, -0.08)] {
        let l = look.tails;
        let sw = look.sway * if k == 0 { 1.0 } else { -0.7 };
        let p1 = add(tip, rot([-0.34 * l, 0.0], spread + sw * 0.4));
        let p2 = add(p1, rot([-0.34 * l, 0.0], spread * 0.6 + sw));
        let p3 = add(p2, rot([-0.32 * l, 0.0], spread * 0.3 + sw * 1.3 - 0.08));
        pen.line(&[tip, p1, p2, p3]);
    }
}

/// The same mayfly drawn small: the body curving up at its tip, the tall wing straight up, the tails.
pub fn fly_small(pen: &mut Pen, beat: f64, tails: f64) {
    let s = 0.1 * beat;
    pen.line(&[[0.6, 0.05], [0.3, 0.0], [-0.3, 0.04], [-0.6, 0.22]]);
    pen.line(&[[0.36, 0.08], [0.24 - s, 1.0], [-0.12, 0.3], [0.1, 0.08]]);
    pen.line(&[
        [-0.6, 0.22],
        [-0.6 - tails * 0.6, 0.2],
        [-0.6 - tails, 0.08],
    ]);
}

/// A mayfly far off: a tick, its wing up.
pub fn fly_tick(pen: &mut Pen, beat: f64) {
    let s = 0.15 * beat;
    pen.line(&[
        [0.5, 0.0],
        [0.15, 0.0],
        [0.05 - s, 0.9],
        [-0.15, 0.05],
        [-0.5, 0.1],
        [-1.2, 0.05],
    ]);
}

/// The nymph at the surface: her long body with the digging tusks and the gills along the back, half
/// in the water. `split` opens its back as the fly comes out; after, it is the empty skin.
pub fn nymph(pen: &mut Pen, split: f64) {
    let gape = 0.12 * split;
    pen.line(&[
        [0.62, 0.02],
        [0.4, 0.1 + gape],
        [0.0, 0.1 + gape],
        [-0.45, 0.06],
        [-0.8, 0.0],
    ]);
    pen.line(&[[0.62, 0.02], [0.4, -0.08], [-0.1, -0.09], [-0.8, 0.0]]);
    // the tusks
    pen.line(&[[0.6, 0.04], [0.82, 0.1], [0.92, 0.04]]);
    // gills: a row of small feathers
    let mut g = [[0.0; 2]; 9];
    for (k, p) in g.iter_mut().enumerate() {
        let x = 0.2 - k as f64 * 0.1;
        *p = [x, 0.13 + gape + if k % 2 == 0 { 0.0 } else { 0.08 }];
    }
    pen.line(&g);
}

/// Dead on the water, wings out flat (seen from the bank, so squashed), and turned into a blossom as
/// `bloom` goes to 1: the four wings and two tails become six petals round a heart.
pub fn spent(pen: &mut Pen, bloom: f64, tails: f64) {
    let b = bloom.clamp(0.0, 1.0);
    // the body becomes the blossom's heart
    let mut heart = [[0.0; 2]; 6];
    for (k, h) in heart.iter_mut().enumerate() {
        let a = TAU * k as f64 / 5.0;
        let line = [0.5 - k as f64 * 0.2, 0.0];
        *h = mix(line, [0.12 * a.cos(), 0.12 * a.sin()], b);
    }
    pen.line(&heart);
    // wings: four flat triangles, out to either side, front and back
    for (k, (ang, len)) in [(1.2, 0.9), (1.9, 0.6), (-1.2, 0.9), (-1.9, 0.6)]
        .iter()
        .enumerate()
    {
        let base = if k % 2 == 0 { [0.2, 0.0] } else { [-0.05, 0.0] };
        let tip = add(base, rot([*len, 0.0], *ang));
        let wing = [
            base,
            tip,
            add(tip, rot([-0.3, 0.0], ang - 0.6)),
            [base[0] - 0.25, 0.0],
            base,
        ];
        let pa = PI / 3.0 * k as f64 + 0.5;
        petal_morph(pen, &wing, pa, b);
    }
    // the tails curl into the last two petals
    for (k, s) in [(4, 0.15), (5, -0.15)] {
        let l = tails;
        let tail = [
            [-0.5, 0.0],
            [-0.5 - 0.3 * l, s],
            [-0.5 - 0.6 * l, s * 1.8],
            [-0.5 - 0.85 * l, s * 2.4],
            [-0.5 - l, s * 3.0],
        ];
        petal_morph(pen, &tail, PI / 3.0 * k as f64 + 0.5, b);
    }
}

/// A five-point form (a wing, a tail) morphed into a petal pointing at angle `a`.
fn petal_morph(pen: &mut Pen, from: &[[f64; 2]; 5], a: f64, b: f64) {
    let petal = [
        [0.0, 0.0],
        [0.45, 0.22],
        [0.8, 0.0],
        [0.45, -0.22],
        [0.0, 0.0],
    ];
    let mut out = [[0.0; 2]; 5];
    for k in 0..5 {
        let p = rot(petal[k], a);
        let p = [p[0] * 1.1 + 0.12 * a.cos(), p[1] * 1.1 + 0.12 * a.sin()];
        out[k] = mix(from[k], p, b);
    }
    pen.line(&out);
}

/// A fish leaping (asp or chub, side view, head at +x), mouth open until it has its fly.
pub fn fish(pen: &mut Pen, open: f64, flex: f64) {
    let f = flex * 0.12;
    let back = [
        [0.5, 0.0],
        [0.35, 0.1],
        [0.05, 0.14],
        [-0.25, 0.09 + f * 0.5],
        [-0.42, 0.03 + f],
    ];
    let belly = [
        [0.5, -0.02 - open * 0.08],
        [0.35, -0.09],
        [0.0, -0.12],
        [-0.25, -0.07 + f * 0.5],
        [-0.42, -0.02 + f],
    ];
    pen.line(&back);
    pen.line(&belly);
    // the forked tail
    let r = [-0.42, f * 0.9];
    pen.line(&[
        add(r, [0.0, 0.03]),
        add(r, [-0.16, 0.16 + f]),
        add(r, [-0.12, 0.0]),
        add(r, [-0.17, -0.14 + f]),
        add(r, [0.0, -0.03]),
    ]);
    // the eye, the gill cover, a fin
    pen.ring(&[
        [0.37, 0.04],
        [0.39, 0.035],
        [0.39, 0.015],
        [0.37, 0.01],
        [0.355, 0.025],
    ]);
    pen.line(&[[0.27, 0.08], [0.24, 0.0], [0.27, -0.08]]);
    pen.line(&[[0.0, 0.14], [-0.08, 0.24], [-0.15, 0.11]]);
}

/// A gull, wings in their stroke (0 up .. 1 down), from the side and below.
pub fn gull(pen: &mut Pen, stroke: f64) {
    let w = 0.55 - 1.0 * stroke;
    pen.line(&[
        [-0.95, w],
        [-0.45, w * 0.3 + 0.12],
        [0.0, 0.0],
        [0.45, w * 0.3 + 0.12],
        [0.95, w],
    ]);
    pen.line(&[[0.1, -0.02], [0.0, -0.06], [-0.2, -0.05], [-0.32, 0.0]]);
    pen.line(&[[0.1, -0.02], [0.2, 0.0], [0.27, -0.02]]);
}

/// A ring on the water, `rx` by `ry` points, about the centre (a closed loop of 20).
pub fn ellipse(pen: &mut Pen, rx: f64, ry: f64) {
    let mut p = [[0.0; 2]; 20];
    for (k, q) in p.iter_mut().enumerate() {
        let a = TAU * k as f64 / 20.0;
        *q = [rx * a.cos(), ry * a.sin()];
    }
    pen.ring(&p);
}
