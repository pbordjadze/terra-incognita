//! The nest: a haystack of dry grass in the crown of a camelthorn, laid out on a grid of cells, each
//! holding some straws (the colony's own, `base`, and what people have added, `World`'s grid), with the
//! chambers' entrances in its underside.
//!
//! The world is in metres: x right from the trunk's line, y up from the sand. Every straw is a stroke the
//! pen draws, made from its cell, its number in the cell and whose it is alone (`straw`), so every phone
//! that holds the same counts draws the same nest, and a sheet drawn again is the same drawing.
//!
//! A chamber is warm at night and cool at noon as deep as the thatch round it is (`depth`): the deeper,
//! the more of the outside's swing it keeps out (SOURCES.md: the Tswalu loggers, about 10 °C off a
//! 45 °C afternoon and 7 °C off a −3 °C night in the deepest chambers, less in shallow ones).

use crate::ink::Rng;

pub const COLS: usize = 34;
pub const ROWS: usize = 14;
pub const CELLS: usize = COLS * ROWS;
/// The grid's corner and its cells' size (m).
pub const X0: f64 = -3.4;
pub const Y0: f64 = 2.7;
pub const CW: f64 = 0.2;
pub const CH: f64 = 0.19;
/// The most straws in a cell: the colony's, and people's.
pub const BASE_MAX: u8 = 9;
pub const ADDED_MAX: u8 = 15;

/// The colony's nest: its half-width, the height of its crown and of its underside (m).
const HALF: f64 = 2.45;
const CROWN: f64 = 5.15;
const UNDER: f64 = 3.42;

pub fn centre(c: usize) -> [f64; 2] {
    let (col, row) = (c % COLS, c / COLS);
    [X0 + (col as f64 + 0.5) * CW, Y0 + (row as f64 + 0.5) * CH]
}

/// The cell holding a world point, if the grid does.
pub fn cell_at(p: [f64; 2]) -> Option<usize> {
    let col = ((p[0] - X0) / CW).floor();
    let row = ((p[1] - Y0) / CH).floor();
    if !(0.0..COLS as f64).contains(&col) || !(0.0..ROWS as f64).contains(&row) {
        return None;
    }
    Some(row as usize * COLS + col as usize)
}

/// The colony's nest's outline at `x`: its underside and its top (m), or None beyond its sides. A haystack:
/// a low dome over a nearly flat floor that sags a little at the middle, lumpy where it was built in turns.
pub fn outline(x: f64) -> Option<(f64, f64)> {
    let u = x / HALF;
    if u.abs() >= 1.0 {
        return None;
    }
    let lump = 0.09 * (x * 3.1 + 0.7).sin() + 0.05 * (x * 7.3).sin();
    let top = UNDER + 0.2 + (CROWN - UNDER - 0.2) * (1.0 - u * u).powf(0.42) + lump;
    let floor = UNDER - 0.1 * (1.0 - u * u) + 0.32 * u.powi(6) + 0.03 * (x * 5.0).sin();
    Some((floor, top))
}

/// The chamber line at `x` (m): the colony's floor, carried on out past its sides rising, so what people
/// bring makes lobes that swell out and up with the same clean underside. No one's straw goes below it.
pub fn floor_line(x: f64) -> f64 {
    let a = x.abs();
    if a < HALF - 0.05 {
        outline(x).map_or(UNDER, |o| o.0)
    } else {
        let edge = outline((HALF - 0.05) * x.signum()).map_or(UNDER, |o| o.0);
        edge + 0.55 * (a - HALF + 0.05)
    }
}

/// The tree's limbs that climb out of the nest into the crown (from `scene::tree`): new thatch keeps off
/// them, so they stay readable and nothing piles onto them.
pub const POLES: [[[f64; 2]; 3]; 6] = [
    [[-1.9, 3.55], [-2.8, 3.75], [-3.3, 4.55]],
    [[2.2, 3.6], [3.0, 3.85], [3.4, 4.6]],
    [[-2.1, 4.4], [-2.4, 5.1], [-2.6, 5.8]],
    [[2.2, 4.5], [2.5, 5.2], [2.8, 5.8]],
    [[-0.6, 5.0], [-0.8, 5.6], [-1.15, 6.15]],
    [[0.9, 5.0], [1.2, 5.6], [1.45, 6.2]],
];

fn to_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((p[0] - a[0] - t * dx).powi(2) + (p[1] - a[1] - t * dy).powi(2)).sqrt()
}

/// How near a point is to a limb climbing out of the nest (m).
pub fn to_pole(p: [f64; 2]) -> f64 {
    POLES
        .iter()
        .flat_map(|l| [(l[0], l[1]), (l[1], l[2])])
        .map(|(a, b)| to_segment(p, a, b))
        .fold(f64::INFINITY, f64::min)
}

/// Whether people's thatch may go in a cell: above the chamber line and off the limbs.
pub fn open(c: usize) -> bool {
    let p = centre(c);
    p[1] - CH * 0.5 >= floor_line(p[0]) - 0.01 && to_pole(p) > 0.17
}

/// The colony's straws in each cell: full inside the outline, a little ragged at its edge, and some cells
/// still being thatched as it opens (`gaps`), which the colony fills.
pub fn base() -> [u8; CELLS] {
    let mut b = [0u8; CELLS];
    for (c, v) in b.iter_mut().enumerate() {
        let p = centre(c);
        if let Some((lo, hi)) = outline(p[0]) {
            if p[1] > lo && p[1] < hi {
                let edge = (p[1] - lo).min(hi - p[1]).min((HALF - p[0].abs()) * 0.8);
                *v = if edge < 0.1 { 6 } else { BASE_MAX };
            }
        }
    }
    b
}

/// The cells of the colony's nest still being thatched when it opens, and how many straws each lacks.
pub fn gaps(base: &[u8; CELLS]) -> Vec<(usize, u8)> {
    let mut r = Rng::new(41);
    let mut out = Vec::new();
    for (c, &v) in base.iter().enumerate() {
        if v > 0 && r.unit() < 0.16 {
            out.push((c, (2 + (r.unit() * 4.0) as u8).min(v)));
        }
    }
    out
}

/// Whether a cell is the nest's or touches it, so a straw can go there.
pub fn reachable(counts: &impl Fn(usize) -> u8, c: usize) -> bool {
    if counts(c) > 0 {
        return true;
    }
    let (col, row) = ((c % COLS) as i64, (c / COLS) as i64);
    [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| {
        let (x, y) = (col + dx, row + dy);
        (0..COLS as i64).contains(&x)
            && (0..ROWS as i64).contains(&y)
            && counts((y * COLS as i64 + x) as usize) > 0
    })
}

/// Whose a straw is: the colony's or someone's (laid a little differently).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Whose {
    Colony,
    People,
}

/// One straw of cell `c`: the `k`th, whosever it is. A short stalk of dry grass, its root end tucked into
/// the thatch and its tip lying out and down, as a haystack's do; on the nest's top they lie flatter, on
/// its underside they hang.
pub fn straw(c: usize, k: u8, whose: Whose) -> [[f64; 2]; 3] {
    let salt = if whose == Whose::People { 0x5EED } else { 0 };
    let mut r = Rng::new((c as u64) * 131 + k as u64 * 7 + salt);
    let p = centre(c);
    let at = [p[0] + r.signed() * CW * 0.62, p[1] + r.signed() * CH * 0.62];
    // lying out from the nest's middle, and down
    let mid = [0.0, (UNDER + CROWN) * 0.5 - 0.15];
    let out = (at[1] - mid[1]).atan2((at[0] - mid[0]) * 0.6);
    let down = -std::f64::consts::FRAC_PI_2;
    let w = 0.55 + 0.25 * r.unit();
    let a = if whose == Whose::People {
        // new grass on the outside: laid out from the nest and hanging, a little looser than the old
        out * (1.0 - w * 0.8) + down * w * 0.8 + r.signed() * if at[1] > 4.0 { 0.3 } else { 0.6 }
    } else {
        out * (1.0 - w) + down * w + r.signed() * 0.45
    };
    let a = if at[0] < 0.0 && a < -std::f64::consts::PI * 0.5 - 0.9 {
        a + 0.3
    } else {
        a
    };
    let len = if whose == Whose::People {
        0.12 + 0.12 * r.unit()
    } else {
        0.1 + 0.13 * r.unit()
    };
    let bend = r.signed() * 0.04;
    let (s, co) = a.sin_cos();
    let b = [at[0] + co * len, at[1] + s * len];
    let m = [
        (at[0] + b[0]) * 0.5 - s * bend,
        (at[1] + b[1]) * 0.5 + co * bend,
    ];
    [at, m, b]
}

/// Whether a cell is on the nest's outside: some neighbour holds no straw.
pub fn edge(counts: &impl Fn(usize) -> u8, c: usize) -> bool {
    let (col, row) = ((c % COLS) as i64, (c / COLS) as i64);
    [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| {
        let (x, y) = (col + dx, row + dy);
        !(0..COLS as i64).contains(&x)
            || !(0..ROWS as i64).contains(&y)
            || counts((y * COLS as i64 + x) as usize) == 0
    })
}

/// The colony's chambers' entrances along the nest's underside (m): about one every half metre, unevenly,
/// so they read as the mouths of chambers, not a row of dots.
pub fn entrances() -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    let mut x = -HALF + 0.35;
    let mut r = Rng::new(9);
    while x < HALF - 0.3 {
        if let Some((lo, _)) = outline(x) {
            out.push([x, lo + 0.03 + 0.05 * r.unit()]);
        }
        x += 0.36 + 0.28 * r.unit();
    }
    out
}

/// The sites where a newcomer's pair takes a chamber of their own: a mouth on the nest's underside, on
/// the chamber line between the colony's own.
pub const SITES: usize = 16;

pub fn site(i: usize) -> [f64; 2] {
    let i = i % SITES;
    // from the right of the middle outward, then the left, so the first few are spread and in sight
    let order = [3, 11, 6, 14, 1, 9, 4, 12, 7, 15, 2, 10, 5, 13, 0, 8];
    let k = order[i] as f64 / (SITES - 1) as f64;
    let x = -2.05 + 4.1 * k;
    let x = if x.abs() < 0.75 {
        x + 0.5 * x.signum()
    } else {
        x
    };
    // clear of the colony's own mouths, so two never share a hole
    let ent = entrances();
    let x = match ent.iter().find(|e| (e[0] - x).abs() < 0.2) {
        Some(e) => e[0] + 0.21 * if x >= e[0] { 1.0 } else { -1.0 },
        None => x,
    };
    [x, floor_line(x) + 0.02]
}

/// A seat's chamber site.
pub fn site_of(seat: u32) -> usize {
    (seat as usize).wrapping_mul(7) % SITES
}

/// How deep the thatch round a point is, 0 (none) to 1 (the colony nest's heart).
pub fn depth(counts: &impl Fn(usize) -> u8, at: [f64; 2]) -> f64 {
    let mut sum = 0.0;
    let mut most = 0.0;
    for c in 0..CELLS {
        let p = centre(c);
        let d2 = ((p[0] - at[0]) / 0.75).powi(2) + ((p[1] - at[1] - 0.25) / 0.6).powi(2);
        if d2 < 1.0 {
            let w = 1.0 - d2;
            sum += w * (counts(c) as f64 / BASE_MAX as f64).min(1.4);
            most += w;
        }
    }
    if most > 0.0 {
        (sum / most).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A chamber's air from the outside's (°C), as deep as its thatch.
pub fn chamber(outside: f64, depth: f64, warm_bodies: bool) -> f64 {
    // the paper's models: the deepest chambers about 10 °C cooler than its hottest afternoon (45 °C), the
    // central ones about 6.2 °C warmer than its coldest night (−3.1 °C); a bare perch keeps nothing
    let keep = depth.clamp(0.0, 1.0);
    let t = if outside > 24.0 {
        outside - (outside - 24.0).min(10.0 * keep)
    } else {
        outside + (24.0 - outside).min(6.2 * keep)
    };
    t + if warm_bodies { 2.0 * keep } else { 0.0 }
}
