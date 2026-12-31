//! One spring's river: the Lena's channel past the village, seen from above, its banks, its islands and
//! narrows (where the ice lodges), the village's terrace behind the left bank's crest, the gauge stakes on
//! the bank's slope, the larches and the houses. Seeded: every go cuts a new reach, harder as the springs
//! go by (thicker ice, more islands, two bends, less time before the water tops the bank).
//!
//! World units: the screen's width is about 1 on a phone (`unit`), y grows downstream. The Lena flows
//! north past Yakutsk, so downstream is north, toward the colder country where the ice still holds.

/// Rows the banks are sampled at, top to bottom.
pub const ROWS: usize = 160;

/// A piece of an island the ice can press on.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub c: [f32; 2],
    pub r: f32,
}

#[derive(Clone, Debug)]
pub struct Island {
    /// Its outline as cut (world), and the circles it pushes back with.
    pub outline: Vec<[f32; 2]>,
    pub parts: Vec<Circle>,
    pub c: [f32; 2],
    pub seed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct House {
    /// Where its foot stands (world), its width and height (world), its roof's kind and its seed.
    pub at: [f32; 2],
    pub w: f32,
    pub h: f32,
    pub roof: u8,
    pub seed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub at: [f32; 2],
    pub h: f32,
    pub seed: f32,
}

/// A small deterministic random stream.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995 | 1)
    }
    pub fn unit(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// What makes a spring harder, from the go's number.
#[derive(Clone, Copy, Debug)]
pub struct Hardness {
    /// The ice's thickness, 0 (a thin spring's ice) to 1: thick floes are heavier and break into bigger
    /// pieces, which can lodge again.
    pub thick: f32,
    pub islands: usize,
    pub bends: usize,
    /// Seconds a held jam takes to bring the water from its usual level to the bank's crest.
    pub flood_s: f32,
    /// Waves of ice the spring brings down (each lodges once), and the pans in each.
    pub waves: u32,
    pub pans: u32,
    /// Pans aground on the shallows above the narrows (as big as the ones that lodge, holding nothing).
    pub aground: u32,
}

impl Hardness {
    pub fn of(go: u32) -> Hardness {
        let g = go.min(8) as f32;
        Hardness {
            thick: (g / 6.0).min(1.0),
            islands: if go >= 2 { 2 } else { 1 },
            bends: if go >= 3 { 2 } else { 1 },
            flood_s: (36.0 - 2.0 * g).max(24.0),
            waves: if go >= 6 { 3 } else { 2 },
            aground: if go >= 2 { 2 } else { 1 },
            pans: 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct River {
    pub size: [f32; 2],
    pub go: u32,
    pub seed: u32,
    pub hard: Hardness,
    /// The water's edge at its usual level, each row (x, world).
    pub left: [f32; ROWS],
    pub right: [f32; ROWS],
    pub islands: Vec<Island>,
    /// Where the ice lodges: below each narrows the river runs free.
    pub narrows: f32,
    /// How far the water's edge climbs the left bank at the crest (world), and the right's.
    pub slope: f32,
    pub slope_right: f32,
    /// The village's terrace behind the crest, rows `village[0]..village[1]` (y, world).
    pub village: [f32; 2],
    pub houses: Vec<House>,
    /// The kitchen gardens (corners, world).
    pub plots: Vec<[[f32; 2]; 2]>,
    pub trees: Vec<Tree>,
    /// The gauge stakes on the left bank's slope: (y, how far up the slope, 0..1).
    pub stakes: Vec<[f32; 2]>,
    /// Where the water first tops the crest.
    pub breach: [f32; 2],
    /// Where the sappers keep their charges, on the left bank below the village.
    pub depot: [f32; 2],
    /// The floes' sizes this spring (radius, world), and its fields' (the big sheets that lodge).
    pub floe_r: [f32; 2],
    pub field_r: [f32; 2],
    /// The narrows' gap between the village's bank and the island (world).
    pub gap: f32,
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl River {
    /// The reach for go `go` (its hardness), cut from `seed`, on a screen `size` world units, with `homes`
    /// houses in the village (it grows with every spring it comes through).
    pub fn new(size: [f32; 2], go: u32, seed: u32, homes: usize) -> River {
        let hard = Hardness::of(go);
        let mut rng = Rng::new(seed ^ go.wrapping_mul(7919));
        let [w, h] = size;
        // the channel sits right of centre, leaving the left bank's terrace room for the village
        let cx0 = w * 0.5 + 0.19;
        let half = 0.215;
        let narrows = h * rng.range(0.6, 0.66);
        let amp = if hard.bends > 1 { 0.07 } else { 0.05 };
        let phase = rng.range(-0.4, 0.4);
        let floe_r = [0.018 + 0.005 * hard.thick, 0.028 + 0.008 * hard.thick];
        let mut river = River {
            size,
            go,
            seed,
            hard,
            left: [0.0; ROWS],
            right: [0.0; ROWS],
            islands: Vec::new(),
            narrows,
            slope: 0.16,
            slope_right: 0.025,
            village: [h * 0.07, narrows - h * 0.1],
            houses: Vec::new(),
            plots: Vec::new(),
            trees: Vec::new(),
            stakes: Vec::new(),
            breach: [0.0, 0.0],
            depot: [0.0, 0.0],
            floe_r,
            field_r: [0.0, 0.0],
            gap: 0.0,
        };
        // the island stands at the narrows, tied to the right bank by a shoal the ice grounds on, so the
        // river's whole flow goes through one gap between it and the village's bank, a few floes across
        let gap = 2.0 * floe_r[1] * rng.range(3.4, 3.7);
        let isle_r = rng.range(0.05, 0.06);
        let bend_at =
            |y: f32| amp * (std::f32::consts::PI * hard.bends as f32 * (y / h) + phase).sin();
        let xi = cx0 + bend_at(narrows) * 0.4 + 0.1;
        let isle_len = 0.26;
        for i in 0..ROWS {
            let y = h * i as f32 / (ROWS - 1) as f32;
            let pinch = smooth(0.22 * h, 0.0, (y - narrows).abs());
            let cx = cx0 + bend_at(y) * (1.0 - 0.6 * pinch);
            let left = cx - half;
            let narrow_left = xi - isle_r - gap;
            river.left[i] = left * (1.0 - pinch) + narrow_left * pinch;
            // the shoal: from a little above the island's head to its tail the right bank reaches it
            let along = (y - (narrows - 0.02)) / (isle_len + 0.06);
            let tie = smooth(-0.55, 0.05, along) * smooth(1.25, 0.9, along);
            let right = (cx + half).min(w + 0.3);
            river.right[i] = right + (xi - right) * tie;
        }
        // a wave's pans are a little wider than the gap: one lodges in it alone, wedged between the bank
        // and the island, and holds the whole wave behind it
        let span = [0.5, 0.58];
        river.field_r = [gap * span[0], gap * span[1]];
        river.gap = gap;
        river
            .islands
            .push(island([xi, narrows], isle_r, isle_len, rng.unit()));
        if hard.islands > 1 {
            // a second, lower island in the open river, where the ice can hang again below the first
            let y2 = narrows + h * rng.range(0.17, 0.21);
            let c2 = river.center(y2) + rng.range(-0.05, 0.05);
            river
                .islands
                .push(island([c2, y2], isle_r * 0.6, 0.16, rng.unit()));
        }
        river.lay_village(&mut rng, homes);
        river
    }

    fn row(&self, y: f32) -> (usize, f32) {
        let f = (y / self.size[1]).clamp(0.0, 1.0) * (ROWS - 1) as f32;
        let i = (f.floor() as usize).min(ROWS - 2);
        (i, f - i as f32)
    }

    /// The left water's edge at `y` (its usual level).
    pub fn left_at(&self, y: f32) -> f32 {
        let (i, t) = self.row(y);
        self.left[i] + (self.left[i + 1] - self.left[i]) * t
    }

    pub fn right_at(&self, y: f32) -> f32 {
        let (i, t) = self.row(y);
        self.right[i] + (self.right[i + 1] - self.right[i]) * t
    }

    pub fn center(&self, y: f32) -> f32 {
        0.5 * (self.left_at(y) + self.right_at(y))
    }

    /// How far up the left bank's slope the water's edge stands (world) when the water is `level` of the
    /// way to the crest: the bank's foot is a wide gentle shelf and its top steep, so the first of a rise
    /// spreads far across the shelf and the last climbs only a little way.
    pub fn up_bank(&self, level: f32) -> f32 {
        let l = level.clamp(0.0, 1.0);
        self.slope * (1.0 - (1.0 - l) * (1.0 - l)) + self.slope * 0.3 * (level - 1.0).max(0.0)
    }

    /// The crest of the left bank (x): above it the village.
    pub fn crest_at(&self, y: f32) -> f32 {
        self.left_at(y) - self.slope
    }

    /// The banks' slopes dx/dy at `y` (left, right).
    pub fn lean(&self, y: f32) -> (f32, f32) {
        let d = self.size[1] / (ROWS - 1) as f32;
        let l = (self.left_at(y + d) - self.left_at(y - d)) / (2.0 * d);
        let r = (self.right_at(y + d) - self.right_at(y - d)) / (2.0 * d);
        (l, r)
    }

    fn lay_village(&mut self, rng: &mut Rng, homes: usize) {
        let [y0, y1] = self.village;
        let mut tries = 0;
        // streets run along the river, the houses' fronts to the street
        while self.houses.len() < homes && tries < 400 {
            tries += 1;
            let y = rng.range(y0 + 0.08, y1);
            let edge = self.crest_at(y) - 0.04;
            let street = (rng.unit() * 2.0).floor();
            let x = edge - 0.06 - street * 0.15 - rng.range(0.0, 0.02);
            if x < 0.05 {
                continue;
            }
            let hw = rng.range(0.085, 0.11);
            let clash = self
                .houses
                .iter()
                .any(|o| (o.at[0] - x).abs() < (o.w + hw) * 0.55 && (o.at[1] - y).abs() < 0.1);
            if clash {
                continue;
            }
            self.houses.push(House {
                at: [x, y],
                w: hw,
                h: rng.range(0.05, 0.065),
                roof: (rng.unit() * 3.0) as u8,
                seed: rng.unit() * 100.0,
            });
        }
        // in rows from the top of the screen down, so the nearer stand over the farther
        self.houses.sort_by(|a, b| a.at[1].total_cmp(&b.at[1]));
        // each house's kitchen garden behind it, dug in rows
        self.plots = self
            .houses
            .iter()
            .map(|o| {
                let x1 = o.at[0] - o.w * 0.55;
                [
                    [x1 - rng.range(0.05, 0.08), o.at[1] - rng.range(0.05, 0.07)],
                    [x1 - 0.01, o.at[1] + 0.005],
                ]
            })
            .collect();
        let [w, h] = self.size;
        for _ in 0..60 {
            let y = rng.range(0.0, h);
            let right = rng.unit() < 0.55;
            let x = if right {
                let r = self.right_at(y) + self.slope_right + 0.03;
                if r > w - 0.01 {
                    continue;
                }
                rng.range(r, w + 0.02)
            } else {
                let c = self.crest_at(y) - 0.02;
                rng.range(-0.02, c)
            };
            let clash = self.houses.iter().any(|o| {
                (o.at[0] - x).abs() < o.w * 0.7 && (o.at[1] - y) < 0.02 && (o.at[1] - y) > -0.09
            });
            if clash {
                continue;
            }
            self.trees.push(Tree {
                at: [x, y],
                h: rng.range(0.05, 0.085),
                seed: rng.unit() * 100.0,
            });
        }
        self.trees.sort_by(|a, b| a.at[1].total_cmp(&b.at[1]));
        let ys = y0 + (y1 - y0) * 0.62;
        // a row of gauge posts down the slope, from near the usual water to near the crest: the water
        // reaches one after another as it rises, a clock anyone can read
        // (at levels the shelf's width spreads evenly up the slope)
        self.stakes = vec![
            [ys, 0.06],
            [ys + 0.012, 0.18],
            [ys + 0.024, 0.36],
            [ys + 0.036, 0.62],
        ];
        let yb = y1 - 0.04;
        self.breach = [self.crest_at(yb), yb];
        let yd = self.narrows + 0.04;
        self.depot = [self.crest_at(yd) - 0.1, yd];
    }

    /// Whether a point is on the village's terrace (behind the crest, along the village's rows).
    pub fn on_terrace(&self, p: [f32; 2]) -> bool {
        p[1] > self.village[0] - 0.06
            && p[1] < self.village[1] + 0.12
            && p[0] < self.crest_at(p[1])
            && p[0] > -0.05
    }

    /// Whether `p` is open water at the usual level (between the banks, off the islands).
    pub fn in_channel(&self, p: [f32; 2]) -> bool {
        p[0] > self.left_at(p[1])
            && p[0] < self.right_at(p[1])
            && !self.islands.iter().any(|i| {
                i.parts
                    .iter()
                    .any(|c| (p[0] - c.c[0]).hypot(p[1] - c.c[1]) < c.r)
            })
    }
}

/// An island: a long shape lying along the flow, its upstream head blunt (the ice's lodging point).
fn island(c: [f32; 2], r: f32, len: f32, seed: f32) -> Island {
    let n = 22;
    let mut outline = Vec::with_capacity(n);
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let (s, co) = a.sin_cos();
        let tail = if s > 0.0 { 1.0 + 0.6 * s } else { 1.0 };
        let wob = 1.0 + 0.08 * (a * 3.0 + seed * 9.0).sin() + 0.05 * (a * 5.0 + seed * 4.0).cos();
        outline.push([c[0] + co * r * wob, c[1] + s * len * 0.5 * tail * wob]);
    }
    let parts = vec![
        Circle { c, r },
        Circle {
            c: [c[0], c[1] + len * 0.3],
            r: r * 0.82,
        },
        Circle {
            c: [c[0], c[1] + len * 0.55],
            r: r * 0.55,
        },
    ];
    Island {
        outline,
        parts,
        c,
        seed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reach_has_room_for_the_ice_and_the_village() {
        for go in 0..10 {
            for seed in 0..20 {
                let r = River::new([1.0, 2.17], go, seed, 8);
                for i in 0..ROWS {
                    assert!(r.right[i] > r.left[i] + 0.15, "go {go} seed {seed} row {i}");
                }
                assert!(
                    r.houses.len() >= 6,
                    "go {go} seed {seed}: {}",
                    r.houses.len()
                );
                let isle = &r.islands[0];
                let gap = isle.parts[0].c[0] - isle.parts[0].r - r.left_at(isle.c[1]);
                assert!(gap > 4.0 * r.floe_r[1], "go {go} seed {seed}: gap {gap}");
                assert!(
                    gap < 2.0 * r.field_r[1],
                    "go {go} seed {seed}: a field can't plug {gap}"
                );
            }
        }
    }
}
