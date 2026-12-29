//! What a finger leaves and what a loss is traced to, cut on the leaves like everything else: the drag's
//! mark on each leaf it planted (the bund opened where the finger crossed, the canal's water running down
//! the gap into the new field, a row of seedlings set out along it), the rings a touch cuts where it
//! comes down and the finger's path still fresh behind it; and, when a year is lost to the pests, the
//! planthoppers hopping from the field that planted out of step to the fields they burnt.

use crate::figures::hopper;
use crate::knife::{Knife, P};
use crate::layout::Leaf;
use crate::scene::Mark;
use crate::sim::{End, Field, Year, FLOOD};

/// How long a drag's mark stays on its leaf (s): the field's flood, and a little after.
pub const MARK: f64 = FLOOD + 1.5;
/// How long a touch's rings and the finger's path stay fresh (s).
pub const RING: f64 = 0.7;
pub const TRAIL: f64 = 0.9;

/// The drag's mark on leaf `l`: the bund cut open where the finger crossed, the water running down it
/// from the canal (or, short of water, the gap's dry stones), the seedlings set out along it.
pub fn planted(k: &mut Knife, l: &Leaf, f: &Field, m: &Mark, clock: f64) {
    let age = clock - m.at;
    if !(0.0..MARK).contains(&age) {
        return;
    }
    let fade = (1.0 - (age - FLOOD).max(0.0) / 1.5).clamp(0.0, 1.0);
    // (never through a cord hole)
    let mut u = m.u.clamp(0.16, 0.84);
    for h in crate::layout::HOLES {
        if (u - h).abs() < 0.05 {
            u = h + 0.05f64.copysign(u - h + 1e-9);
        }
    }
    let w = 0.011;
    // the gap opens from the canal down, quickly, as a knife would cut it
    let reach = 0.3 + 0.62 * (age / 0.35).min(1.0);
    for s in [-1.0, 1.0] {
        k.cut(l.at(u + s * w, 0.27), l.at(u + s * w, reach), 1.25 * fade);
    }
    if f.got > 0.3 {
        // the water: dashes running down the gap
        for j in 0..5 {
            let ph = (clock * 1.6 + j as f64 / 5.0) % 1.0;
            let v0 = 0.29 + 0.6 * ph;
            if v0 + 0.05 < reach {
                k.cut(l.at(u, v0), l.at(u, v0 + 0.06), 1.0 * fade);
            }
        }
        // where it spills into the field, a ripple either side, widening
        let r = (age * 1.3).fract();
        for s in [-1.0, 1.0] {
            k.curve(4, 0.7 * fade * (1.0 - r), |q| {
                l.at(u + s * (w + 0.01 + 0.04 * r * q), reach - 0.02 * (1.0 - q))
            });
        }
    } else {
        for j in 0..4 {
            k.ring(l.at(u, 0.35 + 0.14 * j as f64), l.h * 0.02, 0.7 * fade);
        }
    }
    // the seedlings set out along the gap, top to bottom, as the farmers go
    let set = ((age - 0.2) / 0.8).clamp(0.0, 1.0);
    let n = (set * 5.0).round() as usize;
    for j in 0..n {
        let v = 0.42 + 0.11 * j as f64;
        for s in [-1.0, 1.0] {
            let b = l.at(u + s * (w + 0.022), v);
            let hgt = l.h * 0.07;
            k.cut(b, [b[0] - hgt * 0.35, b[1] - hgt], 0.75 * fade);
            k.cut(b, [b[0] + hgt * 0.35, b[1] - hgt], 0.75 * fade);
        }
    }
}

/// The rings a touch cuts where it came down (px, when), and the finger's path still fresh behind it.
pub fn touches(k: &mut Knife, rings: &[(P, f64)], trail: &[(P, f64)], clock: f64) {
    let ppp = k.ppp;
    for &(c, at) in rings {
        let a = clock - at;
        if !(0.0..RING).contains(&a) {
            continue;
        }
        let fade = 1.0 - a / RING;
        k.ring(c, ppp * (6.0 + 46.0 * a), 1.3 * fade);
        if a > 0.12 {
            k.ring(c, ppp * (3.0 + 30.0 * (a - 0.12)), 1.0 * fade);
        }
    }
    for w in trail.windows(2) {
        let a = clock - w[1].1;
        if !(0.0..TRAIL).contains(&a) || w[1].1 - w[0].1 > 0.25 {
            continue;
        }
        k.cut(w[0].0, w[1].0, 1.5 * (1.0 - a / TRAIL));
    }
}

/// A year lost to the pests: the planthoppers hopping, in a line anyone can follow, from the field that
/// sent them (the one that planted out of step) to each field they burnt, while the year stands.
pub fn cause(k: &mut Knife, leaves: &[Leaf], y: &Year, clock: f64, keep: &dyn Fn(usize) -> bool) {
    let (Some(_), false) = (y.done, y.gold()) else {
        return;
    };
    let Some(src) = y.source() else {
        return;
    };
    let Some(from) = leaves.get(src) else {
        return;
    };
    let s = from.h * 0.2;
    for (i, f) in y.fields.iter().enumerate() {
        if i == src || f.end() != End::Pests || !keep(i) {
            continue;
        }
        let Some(to) = leaves.get(i) else {
            continue;
        };
        // along the leaves' ends, past the landmarks, so the line is never lost in the fields
        let side = if i % 2 == 0 { 0.1 } else { 0.9 };
        let a = from.at(side, 0.6);
        let b = to.at(side, 0.6);
        let path = |w: f64| -> P { [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w] };
        // the way they came, pricked out
        let dots = 10;
        for d in 0..=dots {
            let p = path(d as f64 / dots as f64);
            k.nick(p, s * 0.25, 0.4);
        }
        let n = 4;
        for q in 0..n {
            let w = (clock * 0.3 + q as f64 / n as f64) % 1.0;
            // a hop every tenth of the way, in an arc
            let hop = (w * 10.0).fract();
            let lift = (std::f64::consts::PI * hop).sin();
            let p = path(w);
            let dir = if b[1] >= a[1] { 1.0 } else { -1.0 };
            hopper(k, [p[0], p[1] - s * 1.2 * lift], s, dir, lift);
        }
    }
}
