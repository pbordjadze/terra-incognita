//! The top leaf: Batukaru's slope and forest on the right, its clouds and rain, the springs and the
//! river running off the leaf's right end into the first weir; the moon crossing the sky as the year goes
//! (the clock: when it sets at the left end the year is over), and on the left the village's rice barn
//! (a lumbung on its posts, its tall thatch hood). The barn is the goal: a peg in its store for each subak,
//! filled with a sheaf when that subak's harvest is good, and marked with what took it when it isn't (a
//! planthopper, or a crack of dry mud). Each good year is a notch cut in the barn's beam, and when every
//! peg is filled a kite goes up from the yard.

use crate::figures::{farmer, heron_flying, hopper, kite, sheaf};
use crate::knife::{Knife, P};
use crate::layout::{Leaf, HOLES};
use crate::sim::{End, Stage, Year, MONTH, YEAR};

/// The barn's middle along the leaf.
const BARN: f64 = 0.31;

/// Cuts the top leaf.
pub fn draw(k: &mut Knife, l: &Leaf, y: &Year, t: f64, tally: u32) {
    mountain(k, l, y, t);
    moon(k, l, y);
    // a good year's notch is cut as soon as it is settled
    barn(k, l, y, tally + u32::from(y.done.is_some() && y.gold()));
    if let (Some(d), true) = (y.done, y.gold()) {
        let a = ((y.t - d) / 2.5).clamp(0.0, 1.0);
        let rise = 1.0 - (1.0 - a) * (1.0 - a);
        let hand = l.at(BARN + 0.2, 0.9);
        farmer(k, hand, l.h * 0.55, false, 0.0);
        let s = l.h * 0.15;
        let c = l.at(
            BARN + 0.2 - 0.06 * rise + 0.01 * (t * 1.3).sin(),
            0.78 - 0.55 * rise,
        );
        k.curve(8, 0.35, |u| {
            let p = [
                hand[0] + (c[0] - hand[0]) * u,
                hand[1] - l.h * 0.12 + (c[1] + s * 0.6 - hand[1] + l.h * 0.12) * u,
            ];
            [p[0] + l.h * 0.03 * (std::f64::consts::PI * u).sin(), p[1]]
        });
        kite(k, c, s, (t * 2.1).sin());
    }
    // a lost year: herons, a bird for each field that brought in nothing, flying over toward its bare mud
    if let (Some(d), false) = (y.done, y.gold()) {
        let lost = y
            .fields
            .iter()
            .filter(|f| f.end() != End::Gold)
            .count()
            .min(5);
        let a = ((y.t - d) / (crate::sim::SHOW - 1.0)).clamp(0.0, 1.0);
        for j in 0..lost {
            // in the open sky between the barn and the mountain, coming down toward the terraces
            let u = 0.66 - 0.12 * a - 0.09 * j as f64;
            let v = 0.3 + 0.1 * ((j * 3) % 3) as f64 + 0.25 * a * a;
            let flap = (t * 3.0 + j as f64 * 1.3).sin();
            heron_flying(k, l.at(u, v), l.h * 0.34, flap, -1.0);
        }
    }
}

fn mountain(k: &mut Knife, l: &Leaf, y: &Year, t: f64) {
    let h = l.h;
    let peak = 0.74;
    let slope = |x: f64| {
        let s = ((x - peak) / 0.3).abs().min(1.0);
        0.26 + 0.6 * s.powf(0.8)
    };
    k.curve(36, 1.1, |u| {
        let x = 0.47 + 0.5 * u;
        l.at(x, slope(x))
    });
    // the shadowed flank hatched, the lines following the slope down
    for j in 0..22 {
        let x = 0.76 + 0.2 * j as f64 / 22.0;
        let v = slope(x);
        k.cut(l.at(x, v + 0.03), l.at(x + 0.01, v + 0.13), 0.4);
    }
    // the forest on its flanks: crowns as little scallops
    let mut r = crate::knife::Rng::new(91);
    for j in 0..30 {
        let x = 0.5 + 0.45 * (j as f64 + 0.5 * r.unit()) / 30.0;
        if HOLES.iter().any(|&hu| (x - hu).abs() < 0.035) {
            continue;
        }
        let v = slope(x) + 0.1 + 0.08 * r.unit();
        if v > 0.76 {
            continue;
        }
        let c = l.at(x, v);
        let rr = h * (0.045 + 0.02 * r.unit());
        k.curve(5, 0.7, |u| {
            let a = std::f64::consts::PI * (1.0 + u);
            [c[0] + rr * a.cos(), c[1] + rr * 0.8 * a.sin()]
        });
        k.cut(c, [c[0], c[1] + rr * 1.2], 0.6);
    }
    // clouds over the mountain, more and lower as it rains, and the rain from them
    let rain = y.rain_at(y.t);
    let n = (1.0 + 3.0 * rain).round() as usize;
    for j in 0..n {
        let x = 0.58 + 0.34 * ((j as f64 * 0.37 + 0.11 + t * 0.004) % 1.0);
        let v = 0.17 + 0.05 * ((j * 7) % 3) as f64;
        cloud(k, l, x, v, 0.04 + 0.015 * ((j * 5) % 3) as f64);
        let drops = (rain * 6.0) as usize;
        for d in 0..drops {
            let ph = ((t * 1.7 + d as f64 * 0.31 + j as f64 * 0.17) % 1.0) * 0.45;
            let dx = (d as f64 - drops as f64 * 0.5) * 0.008;
            let p = l.at(x + dx - ph * 0.04, v + 0.08 + ph);
            if p[1] < l.at(0.0, 0.86)[1] {
                k.cut(p, [p[0] - h * 0.03, p[1] + h * 0.08], 0.5);
            }
        }
    }
    // the springs at the forest's foot and the river running to the right end and over it
    let q = (y.river / y.kind.cap.max(0.1)).clamp(0.0, 1.2);
    for v in [0.8, 0.9] {
        k.curve(20, 0.8, |u| {
            let x = 0.6 + 0.37 * u;
            l.at(x, v + 0.02 * (u * 9.0).sin())
        });
    }
    let dashes = (4.0 + 14.0 * q) as usize;
    for j in 0..dashes {
        let u = ((j as f64 + t * 0.9) / dashes as f64) % 1.0;
        let x = 0.61 + 0.35 * u;
        let p = l.at(x, 0.85 + 0.02 * (u * 9.0).sin());
        k.cut(p, [p[0] + h * 0.1, p[1]], 0.9);
    }
    for s in 0..(1.0 + 3.0 * q.min(1.0)) as usize {
        let ph = (t * 2.3 + s as f64 * 0.27) % 1.0;
        let p = l.at(0.975 + 0.004 * s as f64, 0.88 + 0.12 * ph);
        k.cut(p, [p[0], p[1] + h * 0.05], 0.6);
    }
}

fn cloud(k: &mut Knife, l: &Leaf, x: f64, v: f64, s: f64) {
    let c = l.at(x, v);
    let r = l.len() * s * 0.35;
    for j in 0..4 {
        let cx = c[0] + (j as f64 - 1.5) * r * 0.9;
        let rr = r * (0.55 + 0.2 * ((j * 3) % 2) as f64);
        k.curve(6, 0.75, |u| {
            let a = std::f64::consts::PI * (1.0 + u);
            [cx + rr * a.cos(), c[1] + rr * 0.6 * a.sin()]
        });
    }
    k.cut([c[0] - r * 1.8, c[1]], [c[0] + r * 1.8, c[1]], 0.7);
}

/// Where the moon is in the year (0 rising at the right end, 1 setting at the left).
pub fn moon_at(l: &Leaf, x: f64) -> P {
    let x = x.clamp(0.0, 1.0);
    let u = 0.96 - 0.92 * x;
    l.at(u, 0.2 - 0.07 * (std::f64::consts::PI * x).sin())
}

/// The moon, crossing the sky once a year, waxing and waning every month (sasih), its dark part hatched;
/// its path ahead pricked with stars so the year left can be seen.
fn moon(k: &mut Knife, l: &Leaf, y: &Year) {
    let x = y.t / YEAR;
    let c = moon_at(l, x);
    let r = l.h * 0.06;
    k.ring(c, r, 0.8);
    let ph = (y.t / MONTH).fract();
    let lit = (2.0 * std::f64::consts::PI * ph).cos();
    for j in -4..=4 {
        let dy = j as f64 * r * 0.22;
        let w = (r * r - dy * dy).max(0.0).sqrt();
        let term = w * lit;
        let (a, b) = if ph < 0.5 { (-w, term) } else { (-term, w) };
        if b - a > r * 0.08 {
            k.cut(
                [c[0] + a * 0.9, c[1] + dy],
                [c[0] + b * 0.9, c[1] + dy],
                0.4,
            );
        }
    }
    // the path still to cross
    for j in 1..12 {
        let s = x + j as f64 / 12.0;
        if s < 1.0 {
            let p = moon_at(l, s);
            if HOLES.iter().all(|&hu| (l.local(p).0 - hu).abs() > 0.04) {
                k.nick(p, l.h * 0.03, 0.0);
                k.nick(p, l.h * 0.03, std::f64::consts::FRAC_PI_2);
            }
        }
    }
}

/// The barn: stone feet, posts with their rat guards, the floor beam (a notch for each good year), the
/// store under the thatch hood with a peg for each subak, and what came of each harvest.
fn barn(k: &mut Knife, l: &Leaf, y: &Year, tally: u32) {
    let h = l.h;
    let p = |u: f64, v: f64| l.at(BARN + u, v);
    for x in [-0.075, 0.075] {
        k.path(
            &[
                p(x - 0.012, 0.9),
                p(x + 0.012, 0.9),
                p(x + 0.008, 0.86),
                p(x - 0.008, 0.86),
                p(x - 0.012, 0.9),
            ],
            0.6,
        );
        k.cut(p(x - 0.004, 0.86), p(x - 0.004, 0.62), 0.8);
        k.cut(p(x + 0.004, 0.86), p(x + 0.004, 0.62), 0.8);
        // the round guard that keeps rats from the store
        let g = p(x, 0.7);
        k.curve(12, 0.6, |u| {
            let a = std::f64::consts::TAU * u;
            [g[0] + h * 0.06 * a.cos(), g[1] + h * 0.018 * a.sin()]
        });
    }
    beam(k, l, y, tally);
    // the thatch hood: a tall rounded crown swelling out over the store, its eaves flared out wide
    let hood = |s: f64, side: f64| {
        let w = 0.085 * (1.0 - s.powf(2.4)).max(0.0).sqrt() + 0.04 * (1.0 - s).powi(6);
        p(side * w, 0.55 - 0.33 * s)
    };
    k.curve(24, 1.0, |u| {
        let side = if u < 0.5 { -1.0 } else { 1.0 };
        let s = if u < 0.5 { u * 2.0 } else { (1.0 - u) * 2.0 };
        hood(s, side)
    });
    k.cut(hood(0.0, -1.0), hood(0.0, 1.0), 0.9);
    // the thatch's lines running down the hood
    // the thatch's lines along the hood's rim, running down toward the eaves
    for j in 1..14 {
        let sv = j as f64 / 14.0;
        for side in [-1.0, 1.0] {
            let a = hood(sv, side);
            let b = hood((sv - 0.1).max(0.0), side);
            k.cut(
                a,
                [
                    a[0] + (b[0] - a[0]) * 0.6 - side * h * 0.035,
                    a[1] + (b[1] - a[1]) * 0.9,
                ],
                0.4,
            );
        }
    }
    // the store's open front under the hood, and its rack of pegs
    let n = y.fields.len().max(1);
    let (u0, u1) = (-0.055, 0.055);
    k.path(&[p(u0, 0.5), p(u0, 0.32), p(u1, 0.32), p(u1, 0.5)], 0.6);
    for (i, f) in y.fields.iter().enumerate() {
        let x = u0 + (u1 - u0) * (i as f64 + 0.5) / n as f64;
        let base = p(x, 0.49);
        // a year decided lost marks what took each lost field at once
        let lost_year = y.done.is_some() && !y.gold() && f.end() != End::Gold;
        let cut = matches!(f.stage(y.t), Stage::Cut) || lost_year;
        match (cut, f.end()) {
            (true, End::Gold) => sheaf(k, base, h * 0.17),
            (true, End::Pests) => hopper(k, [base[0], base[1] - h * 0.05], h * 0.045, 1.0, 0.0),
            (true, End::Dry) => {
                k.cut(
                    [base[0] - h * 0.04, base[1] - h * 0.02],
                    [base[0], base[1] - h * 0.07],
                    0.7,
                );
                k.cut(
                    [base[0], base[1] - h * 0.07],
                    [base[0] + h * 0.035, base[1] - h * 0.03],
                    0.7,
                );
                k.cut(
                    [base[0], base[1] - h * 0.07],
                    [base[0] + h * 0.005, base[1] - h * 0.12],
                    0.6,
                );
            }
            _ => {
                k.cut(base, [base[0], base[1] - h * 0.1], 1.1);
                k.ring([base[0], base[1] - h * 0.11], h * 0.012, 0.7);
            }
        }
    }
}

/// The barn's floor beam, deep enough to take the good years' notches.
fn beam(k: &mut Knife, l: &Leaf, y: &Year, tally: u32) {
    let h = l.h;
    let p = |u: f64, v: f64| l.at(BARN + u, v);
    // the floor beam, deep enough to take the year's notches
    k.cut(p(-0.12, 0.55), p(0.12, 0.55), 0.9);
    k.cut(p(-0.12, 0.67), p(0.12, 0.67), 0.9);
    for x in [-0.12, 0.12] {
        k.cut(p(x, 0.55), p(x, 0.67), 0.8);
    }
    // the good years, a deep V notch each cut into the beam's top (the newest freshest, chips flying)
    let fresh = y.done.map_or(9.0, |d| y.t - d);
    for j in 0..tally.min(8) {
        let x = -0.085 + 0.024 * (j % 8) as f64;
        let newest = j + 1 == tally && y.gold() && fresh < 3.0;
        let w = if newest { 1.9 } else { 1.5 };
        k.path(&[p(x - 0.011, 0.555), p(x, 0.665), p(x + 0.011, 0.555)], w);
        if newest {
            for c in 0..3 {
                let a = (fresh * 1.5).min(1.0);
                let q = p(
                    x + 0.01 * (c as f64 - 1.0) * (1.0 + 3.0 * a),
                    0.52 - 0.25 * a + 0.3 * a * a,
                );
                k.nick(q, h * 0.03, c as f64);
            }
        }
    }
}
