//! The near bank: boulders at the creek's edge and the flat-topped one where the gold scale stands, with the
//! pokes of the rounds played, each with the brass weights it balanced beside it. A round's gold flies from
//! the pan to the scale, the weights go on one by one until the beam lies level, and it is poured into a
//! new poke, branded with its round's tally.

use crate::cam::Cam;
use crate::pan::Rng;
use crate::round::{Mark, Stage};
use crate::scene::{grey, ink, Look, Place};

/// The bank: wet stones at the water's edge, and the broad flat rock in front, its top catching the sky,
/// cracked and lichened, the tin scoop lying on it by the scale.
pub fn slab(pt: &mut Cam, at: Place) {
    let [w, h] = at.size;
    let top = at.rock_top();
    let mut r = Rng::new(51);
    // the water's edge: a dark wet line, then stones half out of the water
    pt.line(
        [-0.1 * w, top + h * 0.01],
        [1.1 * w, top],
        h * 0.02,
        h * 0.012,
        ink(0.1, 0.3, 0.3, 0.9),
    );
    // the flat rock: its face in shadow down to the card's foot, its broad top lit
    let y = top + h * 0.06;
    pt.line(
        [-0.3 * w, (y + h) * 0.5 + h * 0.05],
        [1.3 * w, (y + h) * 0.5 + h * 0.06],
        (h - y) * 0.5 + h * 0.04,
        h * 0.03,
        ink(0.24, 0.6, 0.0, 1.0),
    );
    pt.line(
        [-0.3 * w, y + h * 0.17],
        [1.3 * w, y + h * 0.16],
        h * 0.16,
        h * 0.06,
        ink(0.42, 0.55, 0.0, 1.0),
    );
    pt.line(
        [-0.1 * w, y + h * 0.015],
        [1.1 * w, y + h * 0.01],
        h * 0.004,
        h * 0.012,
        ink(0.7, 0.3, 0.1, 0.25),
    );
    // its front edge, where the top breaks to the face, and the face's ledges
    pt.line(
        [-0.1 * w, y + h * 0.335],
        [1.1 * w, y + h * 0.325],
        h * 0.006,
        h * 0.01,
        ink(0.2, 0.4, 0.0, 0.8),
    );
    // cracks, wandering across the top
    for _ in 0..7 {
        let mut p = [r.unit() * w, y + h * (0.04 + 0.28 * r.unit())];
        let mut a = r.signed() * 0.6;
        for _ in 0..6 {
            a += r.signed() * 0.5;
            let q = [p[0] + a.cos() * w * 0.04, p[1] + a.sin() * w * 0.015];
            pt.line(p, q, 0.6 * at.ppp, 0.8 * at.ppp, ink(0.3, 0.3, 0.0, 0.35));
            p = q;
        }
    }
    // lichen and weathering
    for _ in 0..70 {
        let p = [r.unit() * w, y + h * (0.02 + 0.38 * r.unit())];
        let s = (0.006 + 0.03 * r.unit() * r.unit()) * w;
        pt.disc(p, s, s * 0.7, ink(0.4 + 0.35 * r.unit(), 0.9, 0.0, 0.3));
    }
    // stones at the water's edge, wet and dark, half sunk: flattened, of every size
    for i in 0..15 {
        let x = (i as f32 + 0.45 * r.signed()) / 14.0 * w;
        let s = (0.018 + 0.04 * r.unit() * r.unit()) * w;
        let c = [x, top + h * 0.012 + r.unit() * h * 0.02];
        let v = 0.28 + 0.14 * r.unit();
        let a = r.signed() * 0.3;
        let e = [a.cos() * s * 0.5, a.sin() * s * 0.5];
        pt.line(
            [c[0] - e[0] + s * 0.15, c[1] - e[1] + s * 0.2],
            [c[0] + e[0] + s * 0.15, c[1] + e[1] + s * 0.2],
            s * 0.62,
            s * 0.15,
            grey(0.06, 0.6),
        );
        pt.line(
            [c[0] - e[0], c[1] - e[1]],
            [c[0] + e[0], c[1] + e[1]],
            s * 0.6,
            s * 0.08,
            ink(v * 0.7, 0.6, 0.1, 1.0),
        );
        pt.line(
            [c[0] - e[0] * 0.8, c[1] - e[1] * 0.8 - s * 0.2],
            [c[0] + e[0] * 0.6, c[1] + e[1] * 0.6 - s * 0.22],
            s * 0.32,
            s * 0.2,
            ink(v, 0.5, 0.2, 0.8),
        );
        pt.disc(
            [c[0] - s * 0.3, c[1] - s * 0.38],
            s * 0.08 + at.ppp * 0.5,
            at.ppp * 0.5,
            ink(0.9, 0.0, 0.5, 0.6),
        );
    }
    scoop(pt, at);
}

/// The little tin scoop the gold is shaken from into the scale, lying by its box.
fn scoop(pt: &mut Cam, at: Place) {
    let u = at.u();
    let f = at.scale();
    let c = [f[0] + u * 9.0, f[1] - u * 14.0];
    pt.line(
        [c[0] + u * 1.0, c[1] + u * 1.5],
        [c[0] + u * 8.0, c[1] + u * 2.5],
        u * 2.0,
        u * 1.2,
        grey(0.08, 0.5),
    );
    pt.line(
        c,
        [c[0] + u * 6.0, c[1] + u * 0.6],
        u * 1.9,
        u * 0.2,
        ink(0.42, 0.1, 0.5, 1.0),
    );
    pt.line(
        [c[0] + u * 0.3, c[1] - u * 0.9],
        [c[0] + u * 5.8, c[1] - u * 0.4],
        u * 0.35,
        u * 0.2,
        ink(0.9, 0.0, 0.7, 0.8),
    );
    pt.line(
        [c[0] + u * 6.0, c[1] + u * 0.6],
        [c[0] + u * 10.0, c[1] + u * 1.4],
        u * 0.5,
        u * 0.2,
        ink(0.28, 0.1, 0.3, 1.0),
    );
}

/// The pokes of the rounds played, in a row along the rock's front; the newest grows as the gold goes in.
/// While a player pans, their own poke lies waiting in the next place, empty, with their tally on it.
pub fn pokes(pt: &mut Cam, at: Place, look: &Look) {
    let n = look.marks.len();
    for (i, m) in look.marks.iter().enumerate() {
        let fresh = i + 1 == n && matches!(look.stage, Stage::Fill { .. });
        let grow = if fresh {
            (look.t / 0.5).clamp(0.0, 1.0) as f32
        } else {
            1.0
        };
        poke(pt, at.poke(i), m, grow, at.u());
    }
    let waiting = match look.stage {
        Stage::Panning { who: Some(b), .. }
        | Stage::Tail { who: Some(b), .. }
        | Stage::Weigh { who: Some(b), .. } => Some(b),
        _ => None,
    };
    if let Some(brand) = waiting.filter(|_| n < crate::round::MARKS) {
        let empty = Mark {
            brand,
            gold: 0.0,
            weights: 0,
        };
        poke(pt, at.poke(n), &empty, 1.0, at.u());
    }
}

/// A buckskin poke: a drawstring bag, plumper the more gold in it, slumped on the rock, gathered at the
/// neck by a thong with the hide's frill above it, its round's tally burnt into it (one stroke to four),
/// and the weights it balanced stacked beside it.
fn poke(pt: &mut Cam, p: [f32; 2], m: &Mark, grow: f32, u: f32) {
    let full = (m.gold / 60.0).sqrt().clamp(0.0, 1.6);
    let r = u * (4.2 + 3.4 * full) * (0.4 + 0.6 * grow);
    let hide = |v: f32, a: f32| ink(v, 0.55, 0.0, a);
    // slumped: wider at the foot, narrowing to the neck; an empty one lies slack, flat on the rock, its
    // neck flopped over to the side, and catches no sky
    let slack = (1.0 - full / 0.45).clamp(0.0, 1.0);
    let h = 1.0 - 0.5 * slack;
    let foot = [p[0], p[1] - r * (0.75 - 0.3 * slack)];
    let waist = [p[0] + r * (0.6 * slack - 0.05), p[1] - r * 1.5 * h];
    let neck = [
        p[0] + r * (1.3 * slack - 0.1),
        p[1] - r * (2.15 - 1.4 * slack),
    ];
    let spread = r * 0.55 * slack;
    let (fl, fr) = ([foot[0] - spread, foot[1]], [foot[0] + spread, foot[1]]);
    let fat = r * (1.0 - 0.38 * slack);
    pt.line(
        [p[0] - r, p[1] + u * 0.2],
        [p[0] + r * 1.6, p[1] + u * 0.4],
        r * 0.35 * h,
        u * 1.5,
        grey(0.08, 0.5),
    );
    pt.line(fl, fr, fat * 1.02, u * 0.3, hide(0.22, 1.0));
    pt.line(foot, waist, r * 0.76 * h, u * 0.3, hide(0.22, 1.0));
    pt.line(fl, fr, fat * 0.95, u * 0.4, hide(0.62 - 0.1 * slack, 1.0));
    pt.line(
        foot,
        waist,
        r * 0.7 * h,
        u * 0.4,
        hide(0.62 - 0.1 * slack, 1.0),
    );
    pt.line(waist, neck, r * 0.32, u * 0.3, hide(0.6 - 0.1 * slack, 1.0));
    // the sky on its shoulder
    let sky = 1.0 - 0.8 * slack;
    pt.disc(
        [foot[0] - r * 0.35, foot[1] - r * 0.4 * h],
        r * 0.45 * h,
        r * 0.4,
        hide(0.82, 0.7 * sky),
    );
    pt.line(
        [waist[0] - r * 0.3, waist[1]],
        [foot[0] - r * 0.5, foot[1] - r * 0.2],
        r * 0.15,
        r * 0.2,
        hide(0.78, 0.5 * sky),
    );
    // creases gathered up to the neck
    for k in [-0.5f32, 0.0, 0.5] {
        let a = [neck[0] + k * r * 0.15, neck[1] + r * 0.2];
        let b = [foot[0] + k * r * 0.7, foot[1] - r * 0.1];
        pt.line(a, b, u * 0.12, u * 0.3, hide(0.36, 0.6));
    }
    // the frill above the tie, and the thong hanging from it
    for k in [-1.0f32, 0.0, 1.0] {
        let tip = [
            neck[0] + k * r * 0.3,
            neck[1] - r * 0.45 - (1.0 - k.abs()) * r * 0.1,
        ];
        pt.line(neck, tip, r * 0.12, u * 0.25, hide(0.66 - 0.06 * k, 1.0));
    }
    pt.line(
        [neck[0] - r * 0.36, neck[1]],
        [neck[0] + r * 0.36, neck[1]],
        u * 0.3,
        u * 0.15,
        grey(0.15, 1.0),
    );
    pt.line(
        [neck[0] + r * 0.33, neck[1]],
        [neck[0] + r * 0.55, neck[1] + r * 0.9],
        u * 0.18,
        u * 0.12,
        grey(0.15, 1.0),
    );
    pt.line(
        [neck[0] + r * 0.3, neck[1]],
        [neck[0] + r * 0.8, neck[1] + r * 0.6],
        u * 0.16,
        u * 0.12,
        grey(0.17, 1.0),
    );
    tally(pt, p, [foot[0], foot[1] - r * 0.1], m, grow, u, r);
}

/// The poke's round's tally burnt into it, and the weights it balanced stacked beside it.
fn tally(pt: &mut Cam, p: [f32; 2], body: [f32; 2], m: &Mark, grow: f32, u: f32, r: f32) {
    // the tally, burnt deep into a pale scraped patch of the hide: one stroke to four, the player's own
    let n = m.brand as usize + 1;
    pt.disc(
        body,
        u * (2.2 + 0.7 * n as f32),
        u * 0.8,
        ink(0.8, 0.55, 0.0, 0.8 * grow),
    );
    for k in 0..n {
        let x = body[0] + (k as f32 - (n as f32 - 1.0) * 0.5) * u * 1.5;
        pt.line(
            [x, body[1] - u * 2.0],
            [x + u * 0.2, body[1] + u * 2.0],
            u * 0.45,
            u * 0.15,
            grey(0.06, grow),
        );
    }
    for i in 0..m.weights.min(crate::round::MOST_WEIGHTS) {
        // stacked in front of the poke, a little to its right, in columns of six
        let col = (i / 6) as f32;
        let q = [
            p[0] + r * 0.55 + u * col * 2.0,
            p[1] + u * 1.4 - (i % 6) as f32 * u * 1.05,
        ];
        crate::scale::weight(pt, q, u * 1.05);
    }
}
