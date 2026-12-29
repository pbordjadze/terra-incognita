//! The figures cut on the leaves, each in a few strokes of the knife: the planthoppers, the farmers and
//! their sheaves, and each terrace leaf's own landmark at the canal's fall (a palm, a banana, a field hut, a
//! bamboo clump, a heron, a duck herder's flag and his ducks), so no two leaves are cut alike.

use crate::knife::{Knife, P};
use crate::layout::Leaf;

/// A brown planthopper in profile, `s` its half length, facing `dir` (1 right, −1 left), `lift` 0..1 how
/// far into a hop (its legs trail, its wings part).
pub fn hopper(k: &mut Knife, c: P, s: f64, dir: f64, lift: f64) {
    let d = dir.signum();
    let at = |x: f64, y: f64| [c[0] + d * x * s, c[1] + y * s];
    // the wings folded as a tent over the body, longer than it, their tips together
    let wing = [
        at(0.55, -0.12),
        at(0.15, -0.5),
        at(-1.0, -0.3),
        at(-1.15, -0.05),
        at(-0.9, 0.12),
        at(0.5, 0.14),
        at(0.55, -0.12),
    ];
    k.path(&wing, 1.0);
    // a vein along the wing
    k.cut(at(0.15, -0.34), at(-0.95, -0.12), 0.6);
    k.cut(at(0.3, -0.05), at(-0.85, 0.02), 0.6);
    // the head, its eye and antenna
    k.ring(at(0.72, 0.0), s * 0.2, 0.9);
    k.nick(at(0.78, -0.03), s * 0.12, 0.0);
    k.cut(at(0.9, -0.12), at(1.25, -0.45 - 0.2 * lift), 0.4);
    // the legs: two short, and the long hind leg it jumps with, trailing in a hop
    let tuck = 0.3 * lift;
    k.cut(at(0.45, 0.14), at(0.6 + tuck, 0.55 - tuck), 0.45);
    k.cut(at(0.05, 0.14), at(0.1 + tuck, 0.55 - tuck), 0.45);
    let knee = at(-0.35 - 0.3 * lift, 0.5 - 0.2 * lift);
    k.cut(at(-0.25, 0.12), knee, 0.5);
    k.cut(knee, at(-0.1 - 0.9 * lift, 0.62 - 0.3 * lift), 0.45);
}

/// A sheaf of rice: stalks bound at the waist, the heads fanned out.
pub fn sheaf(k: &mut Knife, base: P, h: f64) {
    let tie = [base[0], base[1] - h * 0.45];
    for s in [-1.0, -0.4, 0.4, 1.0] {
        k.cut([base[0] + s * h * 0.15, base[1]], tie, 0.6);
        k.cut(tie, [tie[0] + s * h * 0.22, tie[1] - h * 0.4], 0.6);
    }
    k.cut(
        [tie[0] - h * 0.08, tie[1]],
        [tie[0] + h * 0.08, tie[1]],
        0.8,
    );
}

/// A farmer in a conical hat, bent to the field (planting) or upright with a sheaf (after the harvest).
pub fn farmer(k: &mut Knife, at: P, h: f64, bent: bool, step: f64) {
    let s = h * 0.1;
    let hip = [at[0], at[1] - s];
    let shoulder = if bent {
        [at[0] + s * 0.7, at[1] - s * 1.45]
    } else {
        [at[0] + s * 0.1, at[1] - s * 2.0]
    };
    let head = [shoulder[0] + s * 0.25, shoulder[1] - s * 0.3];
    k.ring(head, s * 0.18, 0.6);
    k.path(
        &[
            [head[0] - s * 0.55, head[1] - s * 0.05],
            [head[0], head[1] - s * 0.45],
            [head[0] + s * 0.55, head[1] - s * 0.05],
            [head[0] - s * 0.55, head[1] - s * 0.05],
        ],
        0.7,
    );
    k.cut(hip, shoulder, 0.8);
    let sw = (step * 6.0).sin() * 0.15;
    k.cut(hip, [at[0] - s * (0.25 + sw), at[1]], 0.7);
    k.cut(hip, [at[0] + s * (0.25 + sw), at[1]], 0.7);
    if bent {
        let hand = [
            shoulder[0] + s * 0.25,
            at[1] - s * (0.15 + 0.1 * (step * 4.0).sin().abs()),
        ];
        k.cut(shoulder, hand, 0.6);
    } else {
        let hand = [shoulder[0] + s * 0.4, shoulder[1] + s * 0.4];
        k.cut(shoulder, hand, 0.6);
        sheaf(k, [hand[0] + s * 0.1, hand[1] + s * 0.5], s * 1.1);
    }
}

/// Leaf `i`'s own landmark at `u` along it, leaning `lean` (away from the leaf's middle), swaying `sway`.
pub fn landmark(k: &mut Knife, l: &Leaf, i: usize, u: f64, lean: f64, sway: f64) {
    match i % 6 {
        0 => palm(k, l, u, lean, sway),
        1 => banana(k, l, u, lean, sway),
        2 => hut(k, l, u, lean),
        3 => bamboo(k, l, u, lean, sway),
        4 => heron(k, l, u, lean),
        _ => ducks(k, l, u, lean, sway),
    }
}

/// A coconut palm: a leaning trunk and its crown of fronds.
pub fn palm(k: &mut Knife, l: &Leaf, u: f64, lean: f64, sway: f64) {
    let foot = l.at(u, 0.9);
    let h = l.h * 0.6;
    let top = [foot[0] + lean * h * 0.25, foot[1] - h];
    k.curve(6, 0.8, |s| {
        [foot[0] + lean * h * 0.25 * s * s, foot[1] - h * s]
    });
    for j in 0..4 {
        let y = foot[1] - h * (0.2 + 0.18 * j as f64);
        let x = foot[0] + lean * h * 0.25 * ((0.2 + 0.18 * j as f64).powi(2));
        k.cut([x - h * 0.03, y], [x + h * 0.03, y], 0.4);
    }
    for f in 0..7 {
        let a = -2.9 + 0.48 * f as f64 + sway * 0.08;
        let len = h * (0.32 + 0.06 * (f % 2) as f64);
        k.curve(5, 0.6, |s| {
            [
                top[0] + len * s * a.cos(),
                top[1] + len * (s * a.sin() + s * s * 0.5),
            ]
        });
        for q in 1..4 {
            let s = q as f64 / 4.0;
            let p = [
                top[0] + len * s * a.cos(),
                top[1] + len * (s * a.sin() + s * s * 0.5),
            ];
            k.cut(p, [p[0] + h * 0.03, p[1] + h * 0.06], 0.35);
        }
    }
}

/// A banana plant: a short stem and a few broad leaves, their midribs and the tears the wind makes.
fn banana(k: &mut Knife, l: &Leaf, u: f64, lean: f64, sway: f64) {
    let foot = l.at(u, 0.9);
    let h = l.h * 0.5;
    let top = [foot[0] + lean * h * 0.05, foot[1] - h * 0.55];
    k.cut(
        [foot[0] - h * 0.04, foot[1]],
        [top[0] - h * 0.03, top[1]],
        0.7,
    );
    k.cut(
        [foot[0] + h * 0.04, foot[1]],
        [top[0] + h * 0.03, top[1]],
        0.7,
    );
    for (j, a) in [-2.6f64, -1.9, -1.2, -0.5].iter().enumerate() {
        let a = a + sway * 0.05;
        let len = h * (0.5 + 0.08 * (j % 2) as f64);
        let rib = |s: f64| {
            [
                top[0] + len * s * a.cos(),
                top[1] + len * (s * a.sin() + 0.35 * s * s),
            ]
        };
        k.curve(6, 0.6, rib);
        // the blade either side of the rib, torn into strips toward its tip
        for side in [-1.0, 1.0] {
            k.curve(6, 0.5, |s| {
                let p = rib(s);
                let w = h * 0.1 * (std::f64::consts::PI * s).sin() * side;
                [p[0] - a.sin() * w, p[1] + a.cos() * w]
            });
        }
        for q in 2..5 {
            let s = q as f64 / 5.0;
            let p = rib(s);
            let w = h * 0.1 * (std::f64::consts::PI * s).sin();
            k.cut(p, [p[0] - a.sin() * w, p[1] + a.cos() * w], 0.35);
        }
    }
}

/// A field hut (a little open shelter on posts, its roof thatched) where the farmers rest at noon.
fn hut(k: &mut Knife, l: &Leaf, u: f64, lean: f64) {
    let foot = l.at(u, 0.88);
    let h = l.h;
    let w = h * 0.17;
    let floor = foot[1] - h * 0.14;
    let eave = foot[1] - h * 0.34;
    for x in [-w, w] {
        k.cut([foot[0] + x, foot[1]], [foot[0] + x, eave], 0.7);
    }
    k.cut([foot[0] - w * 1.1, floor], [foot[0] + w * 1.1, floor], 0.8);
    let ridge = [foot[0] + lean * w * 0.1, foot[1] - h * 0.55];
    let roof = [
        [foot[0] - w * 1.45, eave + h * 0.02],
        ridge,
        [foot[0] + w * 1.45, eave + h * 0.02],
    ];
    k.path(&roof, 0.85);
    k.cut(roof[0], roof[2], 0.7);
    for j in 1..7 {
        let s = j as f64 / 7.0;
        let a = [roof[0][0] + (roof[2][0] - roof[0][0]) * s, roof[0][1]];
        let b = [
            ridge[0] + (a[0] - ridge[0]) * 0.35,
            ridge[1] + (a[1] - ridge[1]) * 0.35,
        ];
        k.cut(a, b, 0.4);
    }
}

/// A clump of bamboo: tall culms bowing out, jointed, with a few leaves.
fn bamboo(k: &mut Knife, l: &Leaf, u: f64, lean: f64, sway: f64) {
    let foot = l.at(u, 0.9);
    let h = l.h * 0.72;
    for (j, bow) in [-0.5f64, -0.15, 0.2, 0.55].iter().enumerate() {
        let bow = (bow + lean * 0.35) * h * 0.4 + sway * h * 0.02;
        let tall = h * (0.85 + 0.12 * (j % 2) as f64);
        let x0 = foot[0] + (j as f64 - 1.5) * h * 0.03;
        let pt = |s: f64| [x0 + bow * s * s, foot[1] - tall * s];
        k.curve(8, 0.6, pt);
        for q in 1..6 {
            let p = pt(q as f64 / 6.0);
            k.cut([p[0] - h * 0.018, p[1]], [p[0] + h * 0.018, p[1]], 0.5);
            if q > 2 {
                let dir = if (q + j) % 2 == 0 { 1.0 } else { -1.0 };
                k.cut(p, [p[0] + dir * h * 0.09, p[1] + h * 0.04], 0.4);
            }
        }
    }
}

/// A heron standing on one leg in the wet field's edge, its neck folded.
fn heron(k: &mut Knife, l: &Leaf, u: f64, lean: f64) {
    let foot = l.at(u, 0.9);
    let h = l.h;
    let d = -lean.signum();
    let at = |x: f64, y: f64| [foot[0] + d * x * h, foot[1] - y * h];
    k.cut(at(0.0, 0.0), at(0.0, 0.22), 0.6);
    k.cut(at(0.0, 0.16), at(-0.03, 0.12), 0.45);
    // the body: a long teardrop tipped up toward the breast
    k.path(
        &[
            at(0.0, 0.22),
            at(0.09, 0.3),
            at(0.06, 0.37),
            at(-0.06, 0.33),
            at(-0.13, 0.26),
            at(0.0, 0.22),
        ],
        0.65,
    );
    // the folded neck, the head and its long bill
    k.curve(5, 0.6, |s| {
        let a = std::f64::consts::PI * s;
        let p = at(0.08 + 0.03 * a.sin(), 0.36 + 0.12 * s);
        [p[0], p[1]]
    });
    k.ring(at(0.09, 0.49), h * 0.02, 0.5);
    k.cut(at(0.1, 0.49), at(0.2, 0.47), 0.55);
}

/// A duck herder's pole planted in the cut field, its cloth flag, and his ducks resting by it.
fn ducks(k: &mut Knife, l: &Leaf, u: f64, lean: f64, sway: f64) {
    let foot = l.at(u, 0.9);
    let h = l.h;
    let top = [foot[0] + lean * h * 0.02, foot[1] - h * 0.62];
    k.cut(foot, top, 0.7);
    let flap = 0.03 * sway;
    k.path(
        &[
            top,
            [top[0] - lean * h * 0.16, top[1] + h * (0.03 + flap)],
            [top[0] - lean * h * 0.15, top[1] + h * (0.12 + flap)],
            [top[0], top[1] + h * 0.1],
        ],
        0.6,
    );
    for j in 0..3 {
        let c = [
            foot[0] - lean * h * (0.05 + 0.07 * j as f64),
            foot[1] - h * (0.03 + 0.05 * (j % 2) as f64),
        ];
        duck(k, c, h * 0.05, lean);
    }
}

fn duck(k: &mut Knife, c: P, s: f64, dir: f64) {
    let d = -dir.signum();
    let at = |x: f64, y: f64| [c[0] + d * x * s, c[1] - y * s];
    k.path(
        &[
            at(-1.0, 0.3),
            at(-0.6, 0.0),
            at(0.6, 0.0),
            at(0.9, 0.5),
            at(0.6, 1.4),
        ],
        0.6,
    );
    k.ring(at(0.75, 1.6), s * 0.3, 0.5);
    k.cut(at(1.0, 1.6), at(1.4, 1.5), 0.5);
}

/// A kite of the dry season, a bird-shaped one with a long tail, flown when the harvest is in; `c` its
/// middle, `s` its half span, `tug` how the wind takes it.
pub fn kite(k: &mut Knife, c: P, s: f64, tug: f64) {
    let at = |x: f64, y: f64| [c[0] + x * s, c[1] + y * s];
    k.path(
        &[
            at(0.0, -0.45),
            at(0.35, -0.15),
            at(1.0, -0.25 - 0.1 * tug),
            at(0.45, 0.2),
            at(0.12, 0.35),
            at(0.0, 0.7),
            at(-0.12, 0.35),
            at(-0.45, 0.2),
            at(-1.0, -0.25 + 0.1 * tug),
            at(-0.35, -0.15),
            at(0.0, -0.45),
        ],
        0.75,
    );
    k.cut(at(0.0, -0.45), at(0.0, 0.7), 0.5);
    k.cut(at(-0.9, -0.2), at(0.9, -0.2), 0.45);
    // the tail, streaming out
    k.curve(10, 0.5, |u| {
        at(0.15 * (u * 9.0 + tug * 3.0).sin(), 0.7 + 1.6 * u)
    });
}

/// A heron in flight, coming down to a field the harvest left bare: wings bowed, neck drawn in, legs
/// trailing; `flap` −1..1 the wings' beat, `dir` which way it flies.
pub fn heron_flying(k: &mut Knife, c: P, s: f64, flap: f64, dir: f64) {
    let d = dir.signum();
    let at = |x: f64, y: f64| [c[0] + d * x * s, c[1] + y * s];
    // the wings: each a long bowed blade from the shoulder up and back to its tip, the near one over
    // the far, beating
    for (w, sx) in [(1.0, 0.0), (0.75, 0.15)] {
        let tip = [sx - 0.55, -w * (0.35 + 0.55 * flap)];
        k.curve(8, 0.9, |u| {
            let bow = 0.18 * w * (std::f64::consts::PI * u).sin();
            at(
                sx + 0.1 + (tip[0] - sx - 0.1) * u - bow * 0.5,
                tip[1] * u - bow,
            )
        });
        k.curve(6, 0.7, |u| {
            at(
                tip[0] + (sx - 0.35 - tip[0]) * u,
                tip[1] * (1.0 - u) + 0.04 * u,
            )
        });
    }
    // the body, the neck drawn back into the shoulders, the head and bill, the legs trailing straight
    k.path(
        &[
            at(-0.45, 0.08),
            at(0.25, 0.02),
            at(0.42, -0.08),
            at(0.5, 0.0),
        ],
        0.9,
    );
    k.ring(at(0.53, -0.02), s * 0.04, 0.6);
    k.cut(at(0.56, 0.0), at(0.8, 0.04), 0.7);
    k.cut(at(-0.45, 0.08), at(-0.95, 0.12), 0.7);
    k.cut(at(-0.45, 0.1), at(-0.93, 0.16), 0.6);
}
