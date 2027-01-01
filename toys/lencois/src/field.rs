//! The dune field behind the hollow: rows of broad, low dunes running off to the horizon, each row smaller
//! and paler, and in the hollows between them the field's other pools, thousands of them in the real park,
//! rising and falling together with the year (`Weather::field`). The rows are painted once on the
//! background (`background.rs`); the pools are cels (`draw`), drawn anew each drawing.
//!
//! A pool lies in the hollow behind a nearer row, seen from a little above: its near edge is the crest in
//! front of it and its far shore climbs the row's back slope as it fills; it spreads along the hollow from
//! where its floor is lowest, and where two meet they join.

use crate::background::{FAR_WATER, SKY_LOW};
use crate::brush::Brush;
use crate::cels::{mix3, WET_SAND};
use crate::sim::Weather;
use crate::stage::{ground, Stage};

/// Where the far dune field meets the sky.
pub const HORIZON: f64 = 10.8;
/// How many rows of dunes, the farthest first.
pub const ROWS: usize = 8;
/// Where the nearest row's foot lies (behind the near dunes).
const NEAR_BASE: f64 = 3.4;

/// How near row `r` is (0 the horizon's, 1 the nearest).
pub fn nearness(r: usize) -> f64 {
    r as f64 / (ROWS - 1) as f64
}

/// The crest of row `r` at x: broad rounded dunes standing apart, low gaps between them where the hollows
/// behind show, the dunes lower and closer together toward the horizon.
pub fn ridge(r: usize, x: f64) -> f64 {
    let u = nearness(r);
    let base = HORIZON - 0.1 - (HORIZON - NEAR_BASE) * u.powf(1.35);
    let amp = 0.13 + 1.1 * u.powf(1.1);
    let wave = 0.11 + 0.85 * u;
    let ph = r as f64 * 2.31;
    let s = (x / wave + ph).sin()
        + 0.5 * (x / (wave * 0.47) + ph * 1.7).sin()
        + 0.15 * (x / (wave * 0.23) - ph).sin();
    let v = 0.5 + 0.5 * s / 1.65;
    // the gaps between the dunes dip a little, as the wind scours them
    let hump = ((v - 0.36) / 0.64).max(0.0).powf(0.75);
    let scour = ((0.36 - v) / 0.36).clamp(0.0, 1.0);
    base + amp * (hump - 0.22 * scour * (2.0 - scour))
}

/// The field as seen on this screen: for each row its crest and the crest in front of it (the nearest
/// of all the rows before it, or the near dunes), sampled across the screen, and where its hollows lie low.
pub struct Field {
    x0: f64,
    dx: f64,
    crest: Vec<Vec<f64>>,
    front: Vec<Vec<f64>>,
    /// how high the hollow's floor lies behind the crest in front (0 lowest, where the water comes first)
    floor: Vec<Vec<f64>>,
}

/// How high row `r`'s hollow floor lies at x (0..1): low in long troughs a little longer than the dunes,
/// and a little lower where the dune behind is low too.
fn floor(r: usize, x: f64, crest_low: f64) -> f64 {
    let u = nearness(r);
    let wave = 0.11 + 0.85 * u;
    let ph = r as f64 * 1.37 + 0.6;
    let s = (x / (wave * 1.9) + ph).sin() + 0.6 * (x / (wave * 0.83) - ph * 2.1).sin();
    (0.5 + 0.5 * s / 1.6) * 0.75 + 0.25 * crest_low
}

impl Field {
    pub fn new(st: &Stage) -> Field {
        let (a, c) = st.x_range();
        let (x0, x1) = (a - 0.4, c + 0.4);
        let dx = 0.035;
        let n = ((x1 - x0) / dx).ceil() as usize + 1;
        let xs: Vec<f64> = (0..n).map(|i| x0 + i as f64 * dx).collect();
        let crest: Vec<Vec<f64>> = (0..ROWS)
            .map(|r| xs.iter().map(|&x| ridge(r, x)).collect())
            .collect();
        let mut front = Vec::with_capacity(ROWS);
        let mut floors = Vec::with_capacity(ROWS);
        for r in 0..ROWS {
            let f: Vec<f64> = xs
                .iter()
                .enumerate()
                .map(|(i, &x)| {
                    // the near dunes, and over the near hollow the sand behind it, where no far pool lies
                    let mut m = ground(x).max(NEAR_BASE - 0.4);
                    for c in crest.iter().skip(r + 1) {
                        m = m.max(c[i]);
                    }
                    m
                })
                .collect();
            front.push(f);
            let (lo, hi) = crest[r]
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &c| (a.min(c), b.max(c)));
            floors.push(
                xs.iter()
                    .zip(&crest[r])
                    .map(|(&x, &c)| floor(r, x, (c - lo) / (hi - lo).max(1e-6)))
                    .collect(),
            );
        }
        Field {
            x0,
            dx,
            crest,
            front,
            floor: floors,
        }
    }

    fn x(&self, i: usize) -> f64 {
        self.x0 + i as f64 * self.dx
    }

    /// The troughs of row `r`'s front crest: its local lows, each with its own share of the field's water.
    fn troughs(&self, r: usize) -> Vec<(usize, f64)> {
        let f = &self.front[r];
        (1..f.len() - 1)
            .filter(|&i| f[i] <= f[i - 1] && f[i] < f[i + 1])
            .map(|i| (i, self.floor[r][i]))
            .collect()
    }

    /// Each row's crest in a fine brown line, as a background painter edges a form, inked anew each drawing
    /// so it boils as the near line does: only where no nearer dune stands in front of it.
    fn crests(&self, b: &mut Brush) {
        b.wobble = 0.5;
        for r in 0..ROWS {
            let u = nearness(r);
            let (front, crest) = (&self.front[r], &self.crest[r]);
            let mut run: Vec<[f64; 2]> = Vec::new();
            for i in 0..=crest.len() {
                if i < crest.len() && crest[i] > front[i] + 0.004 {
                    run.push([self.x(i), crest[i]]);
                    continue;
                }
                if run.len() > 1 {
                    b.ink_col(
                        &run,
                        0.35 + 0.6 * u,
                        [0.55, 0.5, 0.45],
                        0.5 + 0.2 * u as f32,
                    );
                }
                run.clear();
            }
        }
        b.wobble = 1.0;
    }

    /// The field's pools at the weather's fill, the farthest first: each lies in a dip of the crest in front
    /// of it, its far shore the water's level, flat across, rising as it fills, spreading along the dip and
    /// over its rims into the next; above it, as it falls, the wet sand it leaves.
    pub fn draw(&self, b: &mut Brush, w: &Weather) {
        let dry_season = (w.year * 12.0 - 6.5).clamp(0.0, 5.0) / 5.0;
        self.crests(b);
        for r in 0..ROWS {
            let u = nearness(r);
            let far = 1.0 - u;
            let water = mix3(FAR_WATER, SKY_LOW, (far * 0.35) as f32);
            // the sand it wetted: darker than the dry, drying back to it as the dry season goes on
            let lit = mix3(crate::background::SAND, SKY_LOW, (0.2 + far * 0.4) as f32);
            let wet = mix3(lit, mix3(WET_SAND, [0.6, 0.6, 0.62], 0.5), 0.45);
            let wet = mix3(wet, lit, (0.15 + 0.85 * dry_season) as f32);
            let damp = mix3(lit, mix3(WET_SAND, [0.6, 0.6, 0.62], 0.5), 0.55);
            let (front, crest) = (&self.front[r], &self.crest[r]);
            // in two passes, the wet sand of all the row's pools and then their water, so no pool's wet
            // sand lies over its neighbour's water
            let troughs = self.troughs(r);
            for (pass, (k, &(low_i, floor))) in
                (0..2).flat_map(|p| troughs.iter().enumerate().map(move |t| (p, t)))
            {
                let low = front[low_i];
                // how much of its depth it holds at a fill: the lower its floor, the sooner and fuller
                // at the most it climbs a little over half way up the back slope behind it
                // the dip's rims either side: the highest of the crest in front within a dune's reach; a
                // pool brims over the lower into the next
                let reach = ((0.11 + 0.85 * (u + 0.12).min(1.0)) * 2.2 / self.dx) as usize;
                let side =
                    |from: usize, to: usize| front[from..to].iter().fold(low, |m, &v| m.max(v));
                let rim = side(low_i.saturating_sub(reach), low_i + 1)
                    .min(side(low_i, (low_i + reach + 1).min(front.len())));
                let room = (rim - low) * 0.8;
                let level = |fill: f64| -> f64 {
                    let f = ((fill - floor * 0.3) / 0.55).clamp(0.0, 1.0);
                    low + room * (1.0 - 0.55 * floor) * f
                };
                let now = level(w.field);
                let high = level(w.field_high);
                let run = |lvl: f64| -> (usize, usize) {
                    let (mut a, mut c) = (low_i, low_i);
                    let wet = |i: usize| front[i] < lvl && crest[i] > front[i] + 0.003;
                    while a > 0 && wet(a - 1) {
                        a -= 1;
                    }
                    while c + 1 < front.len() && wet(c + 1) {
                        c += 1;
                    }
                    (a, c)
                };
                // the sand it wetted as it stood higher, drying pale as the dry season goes on
                if pass == 0 && high > now + 0.003 && dry_season < 0.97 {
                    let (a, c) = run(high);
                    if c > a + 1 {
                        let mut poly: Vec<[f64; 2]> = (a..=c)
                            .map(|i| [self.x(i), high.min(crest[i] - 0.005)])
                            .collect();
                        poly.extend((a..=c).rev().map(|i| [self.x(i), front[i].max(now)]));
                        b.fill(&poly, wet);
                    }
                }
                if now <= low + 0.003 {
                    continue;
                }
                let (a, c) = run(now);
                if c < a + 2 {
                    continue;
                }
                // the wet sand at its shore, each pool's its own breadth, wider here and narrower there:
                // above the water, or where the water reaches the far crest, a strip of it under the crest
                let seed = (r * 131 + k * 17) as f64;
                let m = (0.03 + 0.06 * (0.5 + 0.5 * (seed * 1.7).sin()))
                    * (0.4 + u)
                    * ((now - low) / 0.05).min(1.0);
                let margin = |i: usize| -> f64 {
                    let x = self.x(i);
                    m * (0.6 + 0.4 * (x * (9.0 + 3.0 * u) + seed).sin())
                };
                let (fa, fc) = run(now + m);
                if pass == 0 && m > 0.002 && fc > fa + 1 {
                    let mut poly: Vec<[f64; 2]> = (fa..=fc)
                        .map(|i| {
                            let top = (now + margin(i)).min(crest[i] - 0.005).max(front[i]);
                            [self.x(i), top]
                        })
                        .collect();
                    poly.extend((fa..=fc).rev().map(|i| [self.x(i), front[i]]));
                    b.fill(&poly, damp);
                }
                if pass == 0 {
                    continue;
                }
                self.water(b, (r, k), (a, c), (low, now), &margin, water);
            }
        }
    }

    /// One pool's water at `now`, across the run `a..=c` of row `r`'s dip, below its strip of wet sand
    /// (`margin`), the sky's light lying on it under its far shore.
    fn water(
        &self,
        b: &mut Brush,
        (r, k): (usize, usize),
        (a, c): (usize, usize),
        (low, now): (f64, f64),
        margin: &dyn Fn(usize) -> f64,
        water: [f32; 3],
    ) {
        let u = nearness(r);
        let (front, crest) = (&self.front[r], &self.crest[r]);
        let shore: Vec<[f64; 2]> = (a..=c)
            .map(|i| {
                // the strip never takes more than a third of the water's depth there
                let full = now.min(crest[i] - 0.005);
                let top = (full - 0.8 * margin(i)).max(front[i] + 0.67 * (full - front[i]));
                [self.x(i), top.max(front[i])]
            })
            .collect();
        let mut poly = shore.clone();
        poly.extend((a..=c).rev().map(|i| [self.x(i), front[i] - 0.004]));
        b.fill(&poly, water);
        // the sky's light lying on it under its far shore
        let sheen = (now - low) * 0.14;
        let mut band = shore.clone();
        band.extend(
            shore
                .iter()
                .rev()
                .map(|q| [q[0], q[1] - sheen])
                .collect::<Vec<_>>(),
        );
        let band: Vec<[f64; 2]> = band
            .iter()
            .enumerate()
            .map(|(j, q)| {
                let i = if j < shore.len() {
                    a + j
                } else {
                    c - (j - shore.len())
                };
                [q[0], q[1].max(front[i])]
            })
            .collect();
        b.fill(&band, mix3(water, SKY_LOW, 0.1 + 0.03 * (k % 3) as f32));
        b.ink_col(&shore, 0.3 + 0.5 * u, [0.2, 0.24, 0.28], 0.75);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn pools_trace() {
        let f = Field::new(&Stage::fit([1179, 2556], 3.0));
        for r in 0..ROWS {
            let (front, crest) = (&f.front[r], &f.crest[r]);
            let t = f.troughs(r);
            let lows: Vec<String> = t
                .iter()
                .map(|&(i, _)| {
                    let (mut a, mut c) = (i, i);
                    while a > 0 && front[a - 1] >= front[a] {
                        a -= 1;
                    }
                    while c + 1 < front.len() && front[c + 1] >= front[c] {
                        c += 1;
                    }
                    let vis = crest[i] - front[i];
                    format!(
                        "{:.2}:rim{:.2}vis{:.2}w{}",
                        f.x(i),
                        front[a].min(front[c]) - front[i],
                        vis,
                        c - a
                    )
                })
                .collect();
            println!("row {r}: {}", lows.join(" "));
        }
    }
}
