//! Where a monarch settles. Clustering is a rule here: a monarch coming to rest picks, among the places it
//! sees, the one where most others already hang (and hangs below them), so the boughs grow beards; with the
//! rule off it picks a place on its own and hangs straight from the needles. A monarch the cold has caught
//! in the air can only glide down, so it takes a place below it, or the floor.

use crate::grove::{Grove, NEEDLES};
use crate::rng::Rng;

/// A place to hang: bough, column, row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub bough: u16,
    pub col: u16,
    pub row: u8,
}

/// How a monarch chooses.
#[derive(Clone, Copy)]
pub struct Want {
    pub from: [f32; 2],
    /// Cluster where others are (the rule's switch).
    pub cluster: bool,
    /// Prefer shade (after a cloud: the paper's "less exposed positions"), and how far it may look.
    pub shade: bool,
    pub reach: f32,
    /// Only below this height (a glide), or anywhere.
    pub below: Option<f32>,
}

/// Every column of every cluster, so a uniform pick weights a cluster by its size.
pub fn columns(g: &Grove) -> Vec<(u16, u16)> {
    let mut v = Vec::new();
    for (i, b) in g.boughs.iter().enumerate() {
        for c in 0..b.rows.len() {
            if b.rows[c] > 0 {
                v.push((i as u16, c as u16));
            }
        }
    }
    v
}

/// Every column of every bough, cluster or bare: where one alone may hang, along the whole bough.
pub fn all_columns(g: &Grove) -> Vec<(u16, u16)> {
    let mut v = Vec::new();
    for (i, b) in g.boughs.iter().enumerate() {
        v.extend((0..b.rows.len()).map(|c| (i as u16, c as u16)));
    }
    v
}

/// Whether a hung monarch is on its cluster's outside (nothing beside or below it), where the sun reaches
/// it; deeper in, the others shade it.
pub fn exposed(g: &Grove, s: Slot) -> bool {
    let b = &g.boughs[s.bough as usize];
    let (c, r) = (s.col as usize, s.row as u32);
    if r as usize >= NEEDLES {
        return true;
    }
    let held = |c: usize, r: u32| b.taken.get(c).is_some_and(|t| t & (1u64 << r) != 0);
    !(held(c, r + 1) && c > 0 && held(c - 1, r) && held(c + 1, r))
}

/// The first free row of a column (the highest hole), if any; or, alone, a row with no one round it.
fn free_row(g: &Grove, b: usize, c: usize, alone: bool, rng: &mut Rng) -> Option<u8> {
    let bough = &g.boughs[b];
    let rows = bough.rows[c] as u32;
    if alone {
        // a place among the needles, or under them, with no one beside it
        let r = if rng.chance(0.8) {
            (NEEDLES + rng.below(4)) as u8
        } else {
            0
        };
        let s = Slot {
            bough: b as u16,
            col: c as u16,
            row: r,
        };
        let taken = bough.taken[c] & (1 << r) != 0;
        return (!taken && huddled(g, s) == 0.0).then_some(r);
    }
    let taken = bough.taken[c];
    (0..rows).find(|r| taken & (1 << r) == 0).map(|r| r as u8)
}

fn neighbours(g: &Grove, b: usize, c: usize) -> u32 {
    let bough = &g.boughs[b];
    let n = bough.rows.len();
    let mut k = bough.count(c) * 2;
    if c > 0 {
        k += bough.count(c - 1);
    }
    if c + 1 < n {
        k += bough.count(c + 1);
    }
    k
}

/// Picks a place by `want` from `tries` columns, takes it and returns it.
pub fn choose(
    g: &mut Grove,
    cols: &[(u16, u16)],
    rng: &mut Rng,
    want: Want,
    light: &dyn Fn([f32; 2]) -> f32,
    tries: usize,
) -> Option<Slot> {
    let mut best: Option<(f32, Slot)> = None;
    for _ in 0..tries {
        let (b, c) = cols[rng.below(cols.len())];
        let (bi, ci) = (b as usize, c as usize);
        let Some(row) = free_row(g, bi, ci, !want.cluster, rng) else {
            continue;
        };
        let near = neighbours(g, bi, ci);
        let at = g.boughs[bi].slot(ci, row as usize);
        let d = ((at[0] - want.from[0]).powi(2) + (at[1] - want.from[1]).powi(2)).sqrt();
        if d > want.reach {
            continue;
        }
        if let Some(y) = want.below {
            if at[1] < y + 4.0 || (at[0] - want.from[0]).abs() > (at[1] - y) * 1.6 + 10.0 {
                continue;
            }
        }
        let mut score = -d / 140.0 + rng.f() * 0.4;
        if want.cluster {
            score += 1.6 * (1.0 + near as f32).ln();
        }
        if want.shade {
            score -= 2.5 * light(at);
        }
        if best.is_none_or(|(s, _)| score > s) {
            best = Some((
                score,
                Slot {
                    bough: b,
                    col: c,
                    row,
                },
            ));
        }
    }
    let (_, s) = best?;
    take(g, s);
    Some(s)
}

pub fn take(g: &mut Grove, s: Slot) {
    let b = &mut g.boughs[s.bough as usize];
    b.taken[s.col as usize] |= 1u64 << s.row;
    b.load += 1;
}

pub fn free(g: &mut Grove, s: Slot) {
    let b = &mut g.boughs[s.bough as usize];
    if b.taken[s.col as usize] & (1u64 << s.row) != 0 {
        b.taken[s.col as usize] &= !(1u64 << s.row);
        b.load = b.load.saturating_sub(1);
    }
}

/// Where a slot is now (the bough's sag moves it).
pub fn at(g: &Grove, s: Slot) -> [f32; 2] {
    g.boughs[s.bough as usize].slot(s.col as usize, s.row as usize)
}

/// The scale of things on a slot's bough.
pub fn scale(g: &Grove, s: Slot) -> f32 {
    g.boughs[s.bough as usize].scale
}

/// How sheltered a hanging monarch is by others round it (0 alone .. 1 deep in a cluster).
pub fn huddled(g: &Grove, s: Slot) -> f32 {
    let b = &g.boughs[s.bough as usize];
    let c = s.col as usize;
    let mut k = 0;
    for dc in [-1i32, 0, 1] {
        let cc = c as i32 + dc;
        if cc < 0 || cc as usize >= b.rows.len() {
            continue;
        }
        let t = b.taken[cc as usize];
        let band = if (s.row as usize) < NEEDLES {
            0..NEEDLES as i32
        } else {
            NEEDLES as i32..NEEDLES as i32 + 4
        };
        for dr in [-1i32, 1] {
            let r = s.row as i32 + dr;
            if band.contains(&r) && t & (1u64 << r) != 0 {
                k += 1;
            }
        }
        if dc != 0 && t & (1u64 << s.row) != 0 {
            k += 1;
        }
    }
    (k as f32 / 8.0).min(1.0)
}
