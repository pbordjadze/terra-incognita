//! The drawing on the leaves, cut with the knife: the mountain and its rains, each subak's leaf (its canal,
//! its plain shrine at the weir, its terraces and what grows in them), and the calendar of the year. Each
//! drawing of the film is cut anew (`Knife`), so the lines move a little from one to the next.

use crate::knife::{Knife, P};
use crate::layout::{Layout, Leaf, HOLES};
use crate::rice;
use crate::sim::{self, Year, MAX, MONTH, YEAR};

/// What the drawing shows besides the year.
pub struct Extra {
    /// good years so far
    pub tally: u32,
    /// the clock things that move on their own run by (the water, the rain), s
    pub t: f64,
}

/// Cuts the whole drawing.
pub fn draw(k: &mut Knife, lay: &Layout, year: &Year, x: &Extra) {
    k.leaf(lay.mountain.a, lay.mountain.b, lay.mountain.h, &HOLES);
    for l in &lay.subaks {
        k.leaf(l.a, l.b, l.h, &HOLES);
    }
    k.leaf(lay.calendar.a, lay.calendar.b, lay.calendar.h, &HOLES);
    for l in std::iter::once(&lay.mountain)
        .chain(&lay.subaks)
        .chain(std::iter::once(&lay.calendar))
    {
        border(k, l);
    }
    mountain(k, &lay.mountain, year, x.t);
    let flows = flows(year);
    for (i, l) in lay.subaks.iter().enumerate() {
        if let Some(f) = year.fields.get(i) {
            subak(k, l, i, f, flows[i], year, x.t);
        }
    }
    calendar(k, &lay.calendar, year, x.tally);
}

/// The water arriving at each subak's weir (floods), upstream first.
fn flows(y: &Year) -> [f64; MAX + 1] {
    let mut out = [0.0; MAX + 1];
    let mut left = y.river;
    for (i, f) in y.fields.iter().enumerate().take(MAX) {
        out[i] = left;
        left = (left - f.got * f.need).max(0.0);
    }
    out[y.fields.len().min(MAX)] = left;
    out
}

/// The double rule a prasi maker cuts round the picture, and a ring round each cord hole.
fn border(k: &mut Knife, l: &Leaf) {
    for v in [0.07, 0.93] {
        k.cut(l.at(0.015, v), l.at(0.985, v), 0.7);
    }
    for u in [0.015, 0.985] {
        k.cut(l.at(u, 0.07), l.at(u, 0.93), 0.7);
    }
    for &u in &HOLES {
        k.ring(l.at(u, 0.5), l.h * 0.13, 0.6);
    }
}

/// The mountain leaf: Batukaru's slope and forest, clouds, the rain, the springs and the river leaving it.
fn mountain(k: &mut Knife, l: &Leaf, y: &Year, t: f64) {
    let h = l.h;
    // the mountain: a long slope rising to the left, its summit off the leaf's left half
    k.curve(40, 1.1, |u| {
        let x = 0.03 + 0.94 * u;
        let peak = 0.32;
        let s = ((x - peak) / 0.45).abs().min(1.0);
        [l.at(x, 0.0)[0], l.at(x, 0.24 + 0.62 * s.powf(0.8))[1]]
    });
    // the shadowed flank hatched, the lines following the slope down
    for j in 0..34 {
        let x = 0.34 + 0.4 * j as f64 / 34.0;
        let s = ((x - 0.32) / 0.45).abs().min(1.0);
        let v = 0.24 + 0.62 * s.powf(0.8);
        let a = l.at(x, v + 0.03);
        let b = l.at(x - 0.012, v + 0.13);
        k.cut(a, b, 0.4);
    }
    // the forest on its flanks: crowns as little scallops
    let mut r = crate::knife::Rng::new(91);
    for j in 0..44 {
        let x = 0.04 + 0.6 * (j as f64 + 0.5 * r.unit()) / 44.0;
        if HOLES.iter().any(|&hu| (x - hu).abs() < 0.035) {
            continue;
        }
        let s = ((x - 0.32) / 0.45).abs().min(1.0);
        let v = 0.3 + 0.62 * s.powf(0.8) + 0.05 + 0.08 * r.unit();
        if v > 0.88 {
            continue;
        }
        let c = l.at(x, v);
        let rr = h * (0.05 + 0.02 * r.unit());
        k.curve(5, 0.7, |u| {
            let a = std::f64::consts::PI * (1.0 + u);
            [c[0] + rr * a.cos(), c[1] + rr * 0.8 * a.sin()]
        });
        k.cut([c[0], c[1]], [c[0], c[1] + rr * 1.2], 0.6);
    }
    // clouds, more and lower as it rains
    let rain = y.rain_at(y.t);
    let n = (2.0 + 4.0 * rain).round() as usize;
    for j in 0..n {
        let x = 0.12 + 0.76 * ((j as f64 * 0.37 + 0.11 + t * 0.004) % 1.0);
        let v = 0.2 + 0.06 * ((j * 7) % 3) as f64;
        cloud(k, l, x, v, 0.05 + 0.02 * ((j * 5) % 3) as f64);
        // the rain from it: slanting cuts
        let drops = (rain * 7.0) as usize;
        for d in 0..drops {
            let ph = ((t * 1.7 + d as f64 * 0.31 + j as f64 * 0.17) % 1.0) * 0.45;
            let dx = (d as f64 - drops as f64 * 0.5) * 0.008;
            let p = l.at(x + dx - ph * 0.04, v + 0.1 + ph);
            if p[1] < l.at(0.0, 0.9)[1] {
                k.cut(p, [p[0] - h * 0.03, p[1] + h * 0.09], 0.5);
            }
        }
    }
    // the springs at the forest's foot and the river running to the right end, into the first weir
    let q = (y.river / y.kind.cap.max(0.1)).clamp(0.0, 1.2);
    k.curve(24, 0.9, |u| {
        let x = 0.56 + 0.41 * u;
        l.at(x, 0.78 + 0.05 * (u * 9.0).sin())
    });
    let ripples = (3.0 + 12.0 * q) as usize;
    for j in 0..ripples {
        let u = ((j as f64 + t * 0.9) / ripples as f64) % 1.0;
        let x = 0.58 + 0.38 * u;
        let p = l.at(x, 0.84 + 0.05 * (u * 9.0).sin());
        k.cut(p, [p[0] + h * 0.07, p[1]], 0.55);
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

/// A subak's leaf: the canal along its top, the shrine at its weir, its terraces.
fn subak(k: &mut Knife, l: &Leaf, i: usize, f: &crate::sim::Field, flow: f64, y: &Year, t: f64) {
    let rightward = i.is_multiple_of(2);
    // u measured from the weir's end of the leaf
    let along = |u: f64| if rightward { u } else { 1.0 - u };
    // the canal: two banks, and water in it as far as water reaches
    let (c0, c1) = (0.14, 0.27);
    for v in [c0, c1] {
        k.curve(30, 0.8, |u| {
            l.at(0.03 + 0.94 * u, v + 0.012 * (u * 13.0 + i as f64).sin())
        });
    }
    let q = (flow / y.kind.cap.max(0.1) * 1.4).clamp(0.0, 1.2);
    if flow > 0.02 {
        let n = (4.0 + 26.0 * q) as usize;
        for j in 0..n {
            let u = ((j as f64 + t * 1.3) / n as f64) % 1.0;
            let x = along(0.06 + 0.9 * u);
            let p = l.at(x, (c0 + c1) * 0.5 + 0.02 * ((j % 3) as f64 - 1.0));
            let dl = l.len() * 0.012 * (0.6 + 0.6 * q);
            k.cut([p[0] - dl, p[1]], [p[0] + dl, p[1]], 0.5);
        }
        // the fall at the far end, down to the next leaf
        let left = (flow - f.got * f.need).max(0.0) / y.kind.cap.max(0.1);
        if left > 0.02 {
            let x = along(0.975);
            let strands = (1.0 + 4.0 * left.min(1.0)) as usize;
            for s in 0..strands {
                let ph = (t * 2.3 + s as f64 * 0.27) % 1.0;
                let p = l.at(x + (s as f64 - 1.0) * 0.004, c1 + 0.05 + 0.6 * ph);
                k.cut(p, [p[0], p[1] + l.h * 0.12], 0.55);
            }
        }
    } else {
        // a dry bed: a few stones
        for j in 0..6 {
            let p = l.at(along(0.1 + 0.15 * j as f64), (c0 + c1) * 0.5);
            k.ring(p, l.h * 0.02, 0.5);
        }
    }
    shrine(k, l, along(0.055));
    rice::palm(
        k,
        l,
        along(0.93),
        if rightward { -1.0 } else { 1.0 },
        (t * 0.7 + i as f64).sin(),
    );
    // the farmers: setting out the seedlings as the flood ends, carrying the sheaves home after the harvest
    if let Some(p) = f.planted {
        let a = y.t - p;
        if a > sim::FLOOD * 0.4 && a < sim::FLOOD + 3.0 {
            let u = 0.2 + 0.25 * ((a - 2.0) / 6.0).clamp(0.0, 1.0);
            rice::farmer(k, l.at(along(u), 0.66), l.h, true, t);
        } else if a > sim::CROP && a < sim::CROP + 4.0 && f.harvest() >= sim::GOOD {
            let u = 0.62 + 0.15 * ((a - sim::CROP) / 4.0);
            rice::farmer(k, l.at(along(u), 0.66), l.h, false, t);
        }
    }
    // the terraces: two contours of fields each side of the middle hole
    rice::edges(k, l, i);
    let plots = rice::plots(i);
    let burns = rice::patches(i, f.harm);
    for (n, p) in plots.iter().enumerate() {
        let c = (p.u[0] + p.u[1]) * 0.5;
        let v = (rice::lip(p.band, c, p.phase) + rice::lip(p.band + 1, c, p.phase)) * 0.5;
        let burned = rice::burnt_at(&burns, c, v);
        rice::plot(k, l, p, f, n, [y.t, t], burned);
    }
    rice::burn(k, l, f.harm, i);
    rice::rats(k, l, f, y, t, i);
}

/// A plain shrine at the weir: a stone foot, a post, a little roof of thatch.
fn shrine(k: &mut Knife, l: &Leaf, u: f64) {
    let h = l.h;
    let base = l.at(u, 0.82);
    let w = h * 0.16;
    let top = base[1] - h * 0.42;
    k.path(
        &[
            [base[0] - w * 0.5, base[1]],
            [base[0] + w * 0.5, base[1]],
            [base[0] + w * 0.4, base[1] - h * 0.1],
            [base[0] - w * 0.4, base[1] - h * 0.1],
            [base[0] - w * 0.5, base[1]],
        ],
        0.8,
    );
    k.cut([base[0], base[1] - h * 0.1], [base[0], top], 0.9);
    let roof = [
        [base[0] - w * 0.75, top + h * 0.02],
        [base[0], top - h * 0.16],
        [base[0] + w * 0.75, top + h * 0.02],
        [base[0] - w * 0.75, top + h * 0.02],
    ];
    k.path(&roof, 0.85);
    for j in 1..4 {
        let s = j as f64 / 4.0;
        k.cut(
            [
                base[0] - w * 0.75 * (1.0 - s),
                top + h * 0.02 - h * 0.18 * s,
            ],
            [base[0] - w * 0.75 * (1.0 - s) + h * 0.02, top + h * 0.02],
            0.5,
        );
    }
}

/// The calendar leaf: the year's twelve moons, the rain each brings, where the year is now, the plantings
/// marked as they were made, and a notch for every good year.
fn calendar(k: &mut Knife, l: &Leaf, y: &Year, tally: u32) {
    // the year runs along the leaf, around its cord holes
    let u_of = |t: f64| {
        let x = (t / YEAR).clamp(0.0, 1.0);
        if x < 0.5 {
            0.17 + 0.33 * x * 2.0
        } else {
            0.585 + 0.255 * (x - 0.5) * 2.0
        }
    };
    for m in 0..12 {
        let t = (m as f64 + 0.5) * MONTH;
        let u = u_of(t);
        let c = l.at(u, 0.55);
        let r = l.h * 0.12;
        k.ring(c, r, 0.6);
        // a dark moon every other: the months' new and full
        if m % 2 == 1 {
            for j in 0..3 {
                let dy = (j as f64 - 1.0) * r * 0.5;
                k.cut(
                    [c[0] - r * 0.6, c[1] + dy],
                    [c[0] + r * 0.6, c[1] + dy],
                    0.45,
                );
            }
        }
        // the month's rain over it
        let rain = y.rain_at(t);
        let drops = (rain * 4.0).round() as usize;
        for d in 0..drops {
            let p = l.at(u - 0.012 + d as f64 * 0.008, 0.22);
            k.cut(p, [p[0] - l.h * 0.03, p[1] + l.h * 0.1], 0.45);
        }
    }
    // now: a mark under the moons, moving along
    let now = l.at(u_of(y.t), 0.83);
    k.path(
        &[
            [now[0] - l.h * 0.07, now[1] + l.h * 0.05],
            [now[0], now[1] - l.h * 0.06],
            [now[0] + l.h * 0.07, now[1] + l.h * 0.05],
        ],
        0.9,
    );
    // the plantings, a tick each when it was made
    for (j, f) in y.fields.iter().enumerate() {
        if let Some(p) = f.planted {
            let a = l.at(u_of(p), 0.31 + 0.025 * (j % 3) as f64);
            k.nick(a, l.h * 0.08, 1.2);
        }
    }
    // the good years: notches on the right end, fives tied with a stroke across
    let shown = tally.min(10);
    for j in 0..shown {
        let grp = j / 5;
        let inn = j % 5;
        let u = 0.03 + 0.0065 * (grp * 6 + inn) as f64;
        if inn == 4 {
            let a = l.at(u - 0.03, 0.75);
            let b = l.at(u, 0.3);
            k.cut(a, b, 0.8);
        } else {
            k.cut(l.at(u, 0.28), l.at(u, 0.78), 0.9);
        }
    }
}

/// A point on the leaf from a world fraction (for the plans' anchors and the demo).
pub fn mid(l: &Leaf) -> P {
    l.at(0.5, 0.62)
}
