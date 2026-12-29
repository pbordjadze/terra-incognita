//! The drawing on the leaves, cut with the knife: the top leaf (`top.rs`: the mountain, the moon that is
//! the year's clock, the barn that is its goal), then each subak's leaf: the canal running down the book
//! from leaf to leaf, falling over each leaf's end to the next one's weir, its water stopping where the
//! water runs out; its plain shrine at the weir, its terraces and what grows in them, its own landmark,
//! and the planthoppers. Each drawing of the film is cut anew (`Knife`), so the lines move a little from
//! one to the next.

use crate::figures::{farmer, landmark};
use crate::knife::{Knife, P};
use crate::layout::{Layout, Leaf, HOLES};
use crate::rice;
use crate::sim::{self, Year, MAX};
use crate::top;

/// Where a finger planted a leaf: the leaf, how far along it the finger crossed, and when (s, the clock).
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub leaf: usize,
    pub u: f64,
    pub at: f64,
}

/// What the drawing shows besides the year.
pub struct Extra<'a> {
    /// good years so far
    pub tally: u32,
    /// the clock things that move on their own run by (the water, the rain), s
    pub t: f64,
    /// the drag's marks on the leaves it planted
    pub marks: &'a [Mark],
}

/// The year before, under the soot until the pass reaches it: its year, its leaves, its good years, and
/// the line down the screen (px) above which the new year is cut.
pub struct Before<'a> {
    pub year: &'a Year,
    pub lay: &'a Layout,
    pub tally: u32,
    pub split: f64,
}

fn centre(l: &Leaf) -> f64 {
    (l.a[1] + l.b[1]) * 0.5
}

/// Cuts the whole drawing: the year, and during the pass between years the one before below the soot.
pub fn draw(k: &mut Knife, lay: &Layout, year: &Year, x: &Extra, before: Option<&Before>) {
    match before {
        None => part(k, lay, year, x, &|_| true),
        Some(b) => {
            let split = b.split;
            part(k, lay, year, x, &|c| c < split);
            let old = Extra {
                tally: b.tally,
                t: x.t,
                marks: &[],
            };
            part(k, b.lay, b.year, &old, &|c| c >= split);
        }
    }
}

/// Cuts the leaves of one year whose middles `keep` says.
fn part(k: &mut Knife, lay: &Layout, year: &Year, x: &Extra, keep: &dyn Fn(f64) -> bool) {
    let top = keep(centre(&lay.mountain));
    let kept: Vec<bool> = lay.subaks.iter().map(|l| keep(centre(l))).collect();
    if top {
        k.leaf(lay.mountain.a, lay.mountain.b, lay.mountain.h, &HOLES);
    }
    for (l, _) in lay.subaks.iter().zip(&kept).filter(|p| *p.1) {
        k.leaf(l.a, l.b, l.h, &HOLES);
    }
    if top {
        border(k, &lay.mountain);
        top::draw(k, &lay.mountain, year, x.t, x.tally);
    }
    let flows = flows(year);
    for (i, l) in lay.subaks.iter().enumerate() {
        if let (Some(f), true) = (year.fields.get(i), kept[i]) {
            border(k, l);
            subak(k, l, i, f, flows[i], year, x.t);
            for m in x.marks.iter().filter(|m| m.leaf == i) {
                crate::marks::planted(k, l, f, m, x.t);
            }
        }
    }
    rice::crossings(k, &lay.subaks, year, x.t, &|i| kept[i]);
    crate::marks::cause(k, &lay.subaks, year, x.t, &|i| kept[i]);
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
        k.ring(l.at(u, 0.5), l.h * 0.075, 0.6);
    }
}

/// The canal's banks across the leaf (v).
const BANKS: (f64, f64) = (0.12, 0.27);

/// The canal on a subak's leaf: it comes over the weir's end from the leaf above, runs along the top as
/// far as its water reaches (a dark band of cut ripples), and falls over the far end to the next leaf
/// with what is left; past where its water stops, a dry bed of stones.
fn canal(k: &mut Knife, l: &Leaf, i: usize, f: &crate::sim::Field, flow: f64, y: &Year, t: f64) {
    let along = along_of(i);
    let (c0, c1) = BANKS;
    for v in [c0, c1] {
        k.curve(30, 0.9, |u| {
            l.at(0.03 + 0.94 * u, v + 0.012 * (u * 13.0 + i as f64).sin())
        });
    }
    let cap = y.kind.cap.max(0.1);
    // how far the water gets: all the way if there is more than this subak takes, else it soaks away
    let reach = if flow < 0.02 {
        0.0
    } else if f.need <= 0.0 || flow >= f.need {
        1.0
    } else {
        (0.15 + 0.85 * flow / f.need).min(1.0)
    };
    let q = (flow / cap * 1.6).clamp(0.25, 1.0);
    // coming over the end from the leaf above, into the weir
    if flow > 0.02 {
        for s in 0..(1.0 + 3.0 * q) as usize {
            let ph = (t * 2.3 + s as f64 * 0.27) % 1.0;
            let p = l.at(along(0.022 + 0.006 * s as f64), 0.0 + c0 * ph);
            k.cut(p, [p[0], p[1] + l.h * 0.06], 0.6);
        }
    }
    let (s0, s1) = (0.04, 0.04 + 0.92 * reach);
    for row in 0..3 {
        let v = c0 + (c1 - c0) * (0.27 + 0.23 * row as f64);
        let dash = 0.05;
        let per = dash + 0.012;
        let mut u = s0 - ((t * 0.09 * (0.5 + q) + row as f64 * 0.31) / per).fract() * per;
        while u < s1 {
            let a = u.max(s0);
            let b = (u + dash).min(s1);
            if b - a > 0.004 {
                k.cut(l.at(along(a), v), l.at(along(b), v), 0.95);
            }
            u += per;
        }
    }
    if reach < 1.0 {
        // the dry bed: stones, and a crack along the mud
        let n = ((1.0 - reach) * 12.0) as usize;
        for j in 0..n {
            let u = s1 + 0.03 + (0.92 - 0.92 * reach - 0.03) * (j as f64 + 0.5) / n.max(1) as f64;
            let p = l.at(
                along(u),
                (c0 + c1) * 0.5 + 0.03 * (((j * 5) % 3) as f64 - 1.0),
            );
            k.ring(p, l.h * 0.022, 0.6);
        }
    }
    // the fall over the far end to the next leaf
    let left = (flow - f.got * f.need).max(0.0) / cap;
    if left > 0.02 {
        let strands = (1.0 + 4.0 * left.min(1.0)) as usize;
        for s in 0..strands {
            let ph = (t * 2.3 + s as f64 * 0.27) % 1.0;
            let p = l.at(
                along(0.975) + (s as f64 - 1.0) * 0.004,
                c1 + 0.03 + (1.0 - c1) * ph,
            );
            k.cut(p, [p[0], p[1] + l.h * 0.1], 0.6);
        }
    }
}

/// u along leaf `i` measured from its weir's end: the weirs alternate ends, so the canal zigzags down.
fn along_of(i: usize) -> impl Fn(f64) -> f64 {
    let weir_left = !i.is_multiple_of(2);
    move |u| if weir_left { u } else { 1.0 - u }
}

/// A subak's leaf: the canal along its top, the shrine at its weir, its terraces, its landmark.
fn subak(k: &mut Knife, l: &Leaf, i: usize, f: &crate::sim::Field, flow: f64, y: &Year, t: f64) {
    let along = along_of(i);
    canal(k, l, i, f, flow, y, t);
    shrine(k, l, along(0.055));
    let lean = if along(0.0) < 0.5 { -1.0 } else { 1.0 };
    landmark(k, l, i, along(0.935), lean, (t * 0.7 + i as f64).sin());
    // the farmers: setting out the seedlings as the flood ends, carrying the sheaves home after the harvest
    if let Some(p) = f.planted {
        let a = y.t - p;
        if a > sim::FLOOD * 0.4 && a < sim::FLOOD + 3.0 {
            let u = 0.2 + 0.25 * ((a - 2.0) / 6.0).clamp(0.0, 1.0);
            farmer(k, l.at(along(u), 0.66), l.h, true, t);
        } else if a > sim::CROP && a < sim::CROP + 4.0 && f.harvest() >= sim::GOOD {
            let u = 0.62 + 0.15 * ((a - sim::CROP) / 4.0);
            farmer(k, l.at(along(u), 0.66), l.h, false, t);
        }
    }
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
    rice::hoppers(k, l, f, y, t, i);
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

/// A point on the leaf from a world fraction (for the plans' anchors and the demo).
pub fn mid(l: &Leaf) -> P {
    l.at(0.5, 0.62)
}
