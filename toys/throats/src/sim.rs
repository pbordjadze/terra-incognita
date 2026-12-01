//! The hillside: a torus of rocks, each held by one lizard with an orange, blue or yellow throat, or
//! a boulder no lizard holds. The rule (a stochastic cyclic cellular automaton, Griffeath's kind):
//! every lizard keeps an eye on the rocks within `RANGE`; when at least `THRESHOLD` of them are held
//! by the colour that beats its own (orange beats blue, blue beats yellow, yellow beats orange), it
//! loses its rock to one of them with probability `TAKE` a step. That's all: the spirals come out of
//! it, their spacing set by the range and the threshold.
//!
//! The drawing's side: each flip of a step is shown at its own moment inside the step (`due`), the
//! winner running in from a neighbour that wears its colour (`from`), the loser running off.

pub const BOULDER: u8 = 0;
/// What a rock no lizard holds is (`Hill::ground`).
pub const OUTCROP: u8 = 1;
pub const SHRUB: u8 = 2;
/// open dry grass between the rocky patches: no rocks to hold
pub const GRASS: u8 = 3;
/// The share of the hill left to grass (where it is set by a smooth noise, thinner near outcrops).
pub const BARE: f32 = 0.24;
pub const ORANGE: u8 = 1;
pub const BLUE: u8 = 2;
pub const YELLOW: u8 = 3;

pub const RANGE: i32 = 2;
pub const THRESHOLD: u32 = 5;
pub const TAKE: f32 = 0.5;
/// Steps the hill has turned before it is first seen.
pub const WARM: usize = 220;

/// `a` beats `b`: orange (1) beats blue (2), blue beats yellow (3), yellow beats orange.
#[inline]
pub fn beats(a: u8, b: u8) -> bool {
    a != BOULDER && b != BOULDER && b == a % 3 + 1
}

/// The colour that beats `k`.
#[inline]
pub fn beater(k: u8) -> u8 {
    (k + 1) % 3 + 1
}

#[derive(Clone)]
pub struct Rng(pub u64);
#[allow(clippy::should_implement_trait)] // next() is a number generator's step, not an Iterator's
impl Rng {
    #[inline]
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    #[inline]
    pub fn below(&mut self, n: u32) -> u32 {
        (((self.next() >> 32) * n as u64) >> 32) as u32
    }
}

/// A flip waiting for its moment in the step.
#[derive(Clone, Copy)]
pub struct Flip {
    pub i: u32,
    pub to: u8,
    /// the neighbour the winner comes from, as a cell offset
    pub from: [i8; 2],
    /// its moment, as a fraction of the step
    pub at: f32,
}

#[derive(Clone)]
pub struct Hill {
    pub w: usize,
    pub h: usize,
    /// the colours as the model has them (the state the next step reads)
    pub kind: Vec<u8>,
    /// the colours as they are shown (catching up with `kind` through the step)
    pub shown: Vec<u8>,
    /// the colour a rock's last lizard wore, while it runs off
    pub was: Vec<u8>,
    /// a lizard's own look, 0–63, new with each lizard
    pub look: Vec<u8>,
    /// facing, radians
    pub heading: Vec<f32>,
    /// where the lizard on the rock came from, cells (drawn sliding home)
    pub from: Vec<[f32; 2]>,
    /// seconds since the rock changed hands
    pub since: Vec<f32>,
    /// what the ground is where no lizard can be (OUTCROP, SHRUB; 0 where lizards live)
    pub ground: Vec<u8>,
    pending: Vec<Flip>,
    pub rng: Rng,
    counts: [Vec<u16>; 3],
    /// The two rules, each on or off (the sheet's switches; `RULES`): a lizard loses its rock to the colour
    /// that beats its own; only when `THRESHOLD` of its neighbours wear it (off: one is enough).
    pub on: [bool; 2],
}

/// The rules as the sheet's switches names them, in `Hill::on`'s order.
mod seed;
pub use seed::Seeding;
#[cfg(test)]
mod pour_tests;

pub const RULES: [&str; 2] = ["Lose to what beats you", "Only when outnumbered"];

impl Hill {
    pub fn new(w: usize, h: usize, seed: u64) -> Hill {
        let mut hill = Hill::seeded(w, h, seed);
        hill.warm(WARM);
        hill
    }

    /// The hill as it is seeded, not yet run ahead (`warm`, or `step` `WARM` times then `settle`).
    pub fn seeded(w: usize, h: usize, seed: u64) -> Hill {
        let mut hill = Hill::unseeded(w, h, seed);
        hill.seed_pinwheels(seed);
        hill
    }

    /// The hill before it is seeded (`seed_pinwheels`, or `seed_some` a piece at a time): all one colour.
    pub fn unseeded(w: usize, h: usize, seed: u64) -> Hill {
        let n = w * h;
        Hill {
            w,
            h,
            kind: vec![ORANGE; n],
            shown: vec![ORANGE; n],
            was: vec![ORANGE; n],
            look: vec![0; n],
            heading: vec![0.0; n],
            from: vec![[0.0; 2]; n],
            since: vec![9.0; n],
            ground: vec![0; n],
            pending: Vec::new(),
            rng: Rng(seed | 1),
            counts: [vec![0; n], vec![0; n], vec![0; n]],
            on: [true; 2],
        }
    }

    /// Steps taken before the first frame, so the hill opens on spirals already turning.
    pub fn warm(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step();
        }
        self.settle();
    }

    /// After the steps run ahead: every flip still waiting shown, and every rock as if long held.
    pub fn settle(&mut self) {
        let rest: Vec<Flip> = std::mem::take(&mut self.pending);
        for f in rest {
            self.show(f);
        }
        for i in 0..self.w * self.h {
            self.since[i] = 9.0;
            self.was[i] = self.shown[i];
        }
    }

    /// The opening: a few pinwheels (three colours round a centre), each of which winds into a spiral
    /// at once, with a little noise; and the outcrops and shrubs no lizard holds (`seed.rs`, which also
    /// does it a piece at a time).
    pub fn seed_pinwheels(&mut self, seed: u64) {
        let mut s = Seeding::new(seed);
        while !self.seed_some(&mut s) {}
    }

    /// The rocks each colour (orange, blue, yellow) took in the last step, still to be shown.
    pub fn taken(&self) -> [u32; 3] {
        let mut n = [0u32; 3];
        for f in &self.pending {
            if (1..=3).contains(&f.to) {
                n[(f.to - 1) as usize] += 1;
            }
        }
        n
    }

    /// One step of the rule, read from `kind` as it is; the flips wait in `pending` to be shown.
    pub fn step(&mut self) {
        // apply what is still waiting from the last step at once
        let rest: Vec<Flip> = std::mem::take(&mut self.pending);
        for f in rest {
            self.show(f);
        }
        let (w, h) = (self.w, self.h);
        // box counts of each colour within RANGE (separable sums on the torus: along each row, then
        // down the columns, all of a row's columns at once; whole numbers, so the same in any order)
        let r = RANGE as usize;
        let mut row = vec![0u16; w * h];
        for c in 0..3u8 {
            let col = c + 1;
            // a row of this colour's marks, wrapped `r` past each end, summed `2r + 1` at a time
            let mut marks = vec![0u16; w + 2 * r];
            for y in 0..h {
                let kind = &self.kind[y * w..][..w];
                for (m, &k) in marks[r..r + w].iter_mut().zip(kind) {
                    *m = (k == col) as u16;
                }
                for d in 0..r {
                    marks[d] = marks[w + d];
                    marks[r + w + d] = marks[r + d];
                }
                let out = &mut row[y * w..][..w];
                for (x, o) in out.iter_mut().enumerate() {
                    *o = marks[x..x + 2 * r + 1].iter().sum();
                }
            }
            let cnt = &mut self.counts[c as usize];
            let mut s = vec![0u16; w];
            for dy in 0..=2 * r {
                let y = (dy + h - r) % h;
                for (s, v) in s.iter_mut().zip(&row[y * w..][..w]) {
                    *s += v;
                }
            }
            for y in 0..h {
                cnt[y * w..][..w].copy_from_slice(&s);
                let gone = &row[((y + h - r) % h) * w..][..w];
                let come = &row[((y + r + 1) % h) * w..][..w];
                for ((s, g), c) in s.iter_mut().zip(gone).zip(come) {
                    *s = *s - g + c;
                }
            }
        }
        let mut next = self.kind.clone();
        let threshold = if self.on[1] { THRESHOLD } else { 1 };
        for i in 0..w * h {
            let k = self.kind[i];
            if k == BOULDER || !self.on[0] {
                continue;
            }
            let p = beater(k);
            if self.counts[(p - 1) as usize][i] as u32 >= threshold && self.rng.unit() < TAKE {
                next[i] = p;
                let from = self.nearest(i, p);
                let at = self.rng.unit();
                self.pending.push(Flip {
                    i: i as u32,
                    to: p,
                    from,
                    at,
                });
            }
        }
        self.kind = next;
    }

    /// A neighbour (nearest first, a little random) that wears `k`.
    fn nearest(&mut self, i: usize, k: u8) -> [i8; 2] {
        let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
        let start = self.rng.below(8) as usize;
        const RING1: [(i32, i32); 8] = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];
        for n in 0..8 {
            let (dx, dy) = RING1[(start + n) % 8];
            if self.at(x + dx, y + dy) == k {
                return [dx as i8, dy as i8];
            }
        }
        for n in 0..8 {
            let (dx, dy) = RING1[(start + n) % 8];
            if self.at(x + 2 * dx, y + 2 * dy) == k {
                return [2 * dx as i8, 2 * dy as i8];
            }
        }
        let a = self.rng.unit() * std::f32::consts::TAU;
        [(a.cos() * 1.5).round() as i8, (a.sin() * 1.5).round() as i8]
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> u8 {
        let x = x.rem_euclid(self.w as i32) as usize;
        let y = y.rem_euclid(self.h as i32) as usize;
        self.kind[y * self.w + x]
    }

    fn show(&mut self, f: Flip) {
        let i = f.i as usize;
        self.was[i] = self.shown[i];
        self.shown[i] = f.to;
        self.look[i] = self.rng.below(64) as u8;
        self.from[i] = [f.from[0] as f32, f.from[1] as f32];
        self.heading[i] =
            (-(f.from[1] as f32)).atan2(-(f.from[0] as f32)) + (self.rng.unit() - 0.5) * 0.8;
        self.since[i] = 0.0;
    }

    /// The drawing's time: the step's flips come due as `phase` (0–1 through the step) passes them;
    /// the clocks of the recently changed run on.
    pub fn reveal(&mut self, phase: f32, dt: f32) {
        for s in self.since.iter_mut() {
            if *s < 9.0 {
                *s += dt;
            }
        }
        let mut k = 0;
        while k < self.pending.len() {
            if self.pending[k].at <= phase {
                let f = self.pending.swap_remove(k);
                self.show(f);
            } else {
                k += 1;
            }
        }
    }

    /// Lay lizards of `k` on the rocks within `r` cells of (`cx`, `cy`), running in from `dir`.
    /// Returns how many rocks changed hands.
    pub fn pour(&mut self, cx: f32, cy: f32, r: f32, k: u8, dir: [f32; 2]) -> usize {
        let mut laid = 0;
        // the rocks laid, to drop their waiting flips in one pass after (a pass per rock cost ~8 ms a touch
        // zoomed out, with a step's ~24,000 flips waiting)
        let mut poured: Vec<u32> = Vec::new();
        let ri = r.ceil() as i32 + 1;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let x = (cx.floor() as i32 + dx).rem_euclid(self.w as i32) as usize;
                let y = (cy.floor() as i32 + dy).rem_euclid(self.h as i32) as usize;
                let fx = cx.floor() + dx as f32 + 0.5 - cx;
                let fy = cy.floor() + dy as f32 + 0.5 - cy;
                if fx * fx + fy * fy > r * r {
                    continue;
                }
                let i = y * self.w + x;
                if self.kind[i] == BOULDER || self.kind[i] == k {
                    continue;
                }
                poured.push(i as u32);
                self.kind[i] = k;
                let jx = (self.rng.unit() - 0.5) * 1.2;
                let jy = (self.rng.unit() - 0.5) * 1.2;
                let from = [
                    (-fx * 0.6 - dir[0] * 1.2 + jx).round() as i8,
                    (-fy * 0.6 - dir[1] * 1.2 + jy).round() as i8,
                ];
                self.show(Flip {
                    i: i as u32,
                    to: k,
                    from,
                    at: 0.0,
                });
                laid += 1;
            }
        }
        if !poured.is_empty() {
            poured.sort_unstable();
            self.pending.retain(|f| poured.binary_search(&f.i).is_err());
        }
        laid
    }

    fn blur(&self, m: &[f32], passes: usize) -> Vec<f32> {
        let (w, h) = (self.w, self.h);
        let mut a = m.to_vec();
        let mut b = vec![0.0; w * h];
        for _ in 0..passes {
            for y in 0..h {
                // the rows above and below, wrapping (the hill is a torus)
                let r = &a[y * w..][..w];
                let up = &a[((y + h - 1) % h) * w..][..w];
                let dn = &a[((y + 1) % h) * w..][..w];
                let out = &mut b[y * w..][..w];
                // each sum in the order of the taps (middle, right, left, below, above, then the
                // corners), whichever way the neighbours are found: the same to the bit
                let tap = |x: usize, xl: usize, xr: usize| {
                    let mut s = 0.0f32;
                    s += r[x] * 4.0;
                    s += r[xr] * 2.0;
                    s += r[xl] * 2.0;
                    s += dn[x] * 2.0;
                    s += up[x] * 2.0;
                    s += dn[xr] * 1.0;
                    s += dn[xl] * 1.0;
                    s += up[xr] * 1.0;
                    s += up[xl] * 1.0;
                    s / 16.0
                };
                out[0] = tap(0, w - 1, 1 % w);
                for x in 1..w.saturating_sub(1) {
                    out[x] = tap(x, x - 1, x + 1);
                }
                if w > 1 {
                    out[w - 1] = tap(w - 1, w - 2, 0);
                }
            }
            std::mem::swap(&mut a, &mut b);
        }
        a
    }

    pub fn relief(&self) -> Vec<[u8; 4]> {
        let out: Vec<f32> = self
            .ground
            .iter()
            .map(|&g| (g == OUTCROP) as u8 as f32)
            .collect();
        let shrub: Vec<f32> = self
            .ground
            .iter()
            .map(|&g| (g == SHRUB) as u8 as f32)
            .collect();
        let grass: Vec<f32> = self
            .ground
            .iter()
            .map(|&g| (g == GRASS) as u8 as f32)
            .collect();
        let out = self.blur(&out, 3);
        let shrub = self.blur(&shrub, 3);
        let grass = self.blur(&grass, 2);
        (0..self.w * self.h)
            .map(|i| {
                [
                    (out[i] * 255.0) as u8,
                    (shrub[i] * 255.0) as u8,
                    (grass[i] * 255.0) as u8,
                    255,
                ]
            })
            .collect()
    }

    pub fn counts(&self) -> [usize; 4] {
        let mut c = [0; 4];
        for &k in &self.kind {
            c[k as usize] += 1;
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cycle() {
        assert!(beats(ORANGE, BLUE) && beats(BLUE, YELLOW) && beats(YELLOW, ORANGE));
        assert!(!beats(BLUE, ORANGE) && !beats(ORANGE, ORANGE) && !beats(ORANGE, BOULDER));
        for k in [ORANGE, BLUE, YELLOW] {
            assert!(beats(beater(k), k));
        }
    }

    #[test]
    fn nothing_wins() {
        // a long run keeps all three colours, none of them taking the hill
        let mut hill = Hill::new(256, 256, 3);
        for _ in 0..600 {
            hill.step();
        }
        let c = hill.counts();
        let held = (c[1] + c[2] + c[3]) as f64;
        for k in 1..4 {
            let share = c[k] as f64 / held;
            assert!(
                share > 0.15 && share < 0.55,
                "colour {k} holds {share:.2} of the hill"
            );
        }
    }
}
