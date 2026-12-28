//! Each go's puzzle, made from a seed: how many gardens, how thirsty, how wet they start, the shares their
//! owners hold, by day or by night, a good year's flow or a dry one's. The shares are made so the go can be
//! won, with room to spare at first and less as the goes are won: the planning is in the order and timing.

use crate::sim::{DRINK, DRY};

#[derive(Clone, Debug)]
pub struct PlanGarden {
    pub row: usize,
    pub side: f64,
    pub thirst: f64,
    pub gain: f64,
    pub wet: f64,
    pub share: f64,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub level: u32,
    pub seed: u64,
    pub gardens: Vec<PlanGarden>,
    /// athars in the go, and seconds an athar lasts here
    pub athars: u32,
    pub athar: f64,
    pub night: bool,
    pub dry: bool,
    /// the falaj's own share at the head (athars of gold)
    pub gold: f64,
    /// the garden whose gate is open as the go begins
    pub first: usize,
}

/// A small, fast generator (splitmix64): the same seed, the same go.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0..1
    pub fn f(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    /// -1..1
    pub fn signed(&mut self) -> f64 {
        self.f() * 2.0 - 1.0
    }
}

/// What a level asks: gardens, athars, seconds an athar, night, dry year, how full the time is.
struct Ask {
    n: usize,
    athars: u32,
    athar: f64,
    night: bool,
    dry: bool,
    load: f64,
}

fn ask(level: u32, r: &mut Rng) -> Ask {
    let a = |n, athars, night, dry, load| Ask {
        n,
        athars,
        athar: 7.0,
        night,
        dry,
        load,
    };
    match level {
        0 => a(3, 7, false, false, 0.5),
        1 => a(4, 8, false, false, 0.62),
        2 => a(4, 8, true, false, 0.66),
        3 => a(5, 9, false, true, 0.72),
        4 => a(5, 9, true, false, 0.76),
        _ => {
            let mut k = a(6, 10, r.f() < 0.5, r.f() < 0.35, 0.74);
            k.athar = 6.5;
            k
        }
    }
}

/// The go for `level`, made from `seed`.
pub fn plan(level: u32, seed: u64) -> Plan {
    let mut r = Rng::new(seed.wrapping_mul(31).wrapping_add(level as u64 * 7919));
    let k = ask(level, &mut r);
    let q = if k.dry { 0.5 } else { 1.0 };
    let each = q * (1.0 - 2.0 * DRINK);
    let sun = if k.night { 0.55 } else { 0.875 };
    let n_at = k.athars as f64;
    let mut best: Option<(f64, Vec<PlanGarden>)> = None;
    for _ in 0..60 {
        let mut gs = Vec::with_capacity(k.n);
        let mut need_total = 0.0;
        for i in 0..k.n {
            let thirst = r.range(0.07, 0.17) * if k.dry { 0.75 } else { 1.0 };
            let gain = r.range(0.75, 1.15);
            let wet = r.range(0.34, 0.72);
            // the soil water it will lose by the go's end, less what it can spare now
            let need = (thirst * sun * n_at - (wet - DRY - 0.06)).max(0.15);
            let athars = need / (each * 0.62 * gain);
            need_total += athars;
            gs.push(PlanGarden {
                row: i / 2,
                side: if i % 2 == 0 { -1.0 } else { 1.0 },
                thirst,
                gain,
                wet,
                share: athars,
            });
        }
        // the time lost to the water running down to each garden in turn
        let load = (need_total + 0.12 * k.n as f64) / n_at;
        let miss = (load - k.load).abs();
        if best.as_ref().is_none_or(|(m, _)| miss < *m) {
            best = Some((miss, gs));
        }
        if miss < 0.04 {
            break;
        }
    }
    let mut gardens = best.map(|(_, g)| g).unwrap_or_default();
    // the shares: what each needs, rounded up to whole athars with a little more (owners hold whole
    // athars), never so many in all that the time runs out before they are given
    let spare = (n_at - gardens.iter().map(|g| g.share).sum::<f64>()).max(0.0);
    let more = (spare / gardens.len().max(1) as f64).min(1.0);
    for g in &mut gardens {
        g.share = (g.share + more * 0.8).ceil().max(1.0);
    }
    let gold = if k.dry {
        1.0 + (level as f64 * 0.25).min(1.0)
    } else {
        0.0
    };
    // the go opens with the water running to the garden that will dry first
    let first = (0..gardens.len())
        .min_by(|&a, &b| {
            let ta = (gardens[a].wet - DRY) / gardens[a].thirst;
            let tb = (gardens[b].wet - DRY) / gardens[b].thirst;
            ta.total_cmp(&tb)
        })
        .unwrap_or(0);
    Plan {
        level,
        seed,
        gardens,
        athars: k.athars,
        athar: k.athar,
        night: k.night,
        dry: k.dry,
        gold,
        first,
    }
}
