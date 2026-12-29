//! The bay of Mont-Saint-Michel between Genêts and the Mount, as the ground the tide comes over: the sand flats,
//! the salt meadows on the shores, the Mount's rock, and the river channels (the Sée and the Sélune crossing
//! the walk, the Couesnon west of the Mount, joined and running out to the open bay). The channels move from
//! one tide to the next; where one has just left its bed, the sand it filled stays soaked underneath:
//! quicksand (`quick`).
//!
//! The flood: the sea's level rises over the tide (`sea`, metres), and the water's edge advances from wet cells
//! into dry ones lower than the sea, faster where it would be deeper (about the speed of a shallow-water wave
//! in that depth, so the channels fill first and the sand after). Coordinates are kilometres: `u` across the
//! view (positive west, to the right, toward the open bay), `v` forward from Genêts toward the Mount.

/// The grid: cells across and forward, and the span they cover (km).
pub const NU: usize = 128;
pub const NV: usize = 96;
pub const U0: f32 = -9.0;
pub const U1: f32 = 9.0;
pub const V0: f32 = -0.6;
pub const V1: f32 = 8.0;
/// Where the Mount stands (km), its foot's radius, and where the walk starts (Genêts' shore).
pub const MOUNT: [f32; 2] = [0.35, 5.8];
pub const MOUNT_R: f32 = 0.2;
pub const GENETS: [f32; 2] = [-0.15, 0.62];
/// How much faster the bay runs than the real one: a tide's flood of six hours in about a minute and a half.
pub const SCALE: f32 = 240.0;
/// The water's edge on the sand and in a channel (m/s, the real bay's): 1.1 √depth, so 0.6 m/s at 0.3 m of
/// water and about 2 m/s at 3 m; without the rule, 0.6 everywhere.
const EDGE_K: f32 = 1.1;
const EDGE_FLAT: f32 = 0.6;
/// The flood's step (seconds of the tide): the fastest edge crosses well under a cell in it.
const FLOOD_STEP: f32 = 0.06;
/// River water in a channel at low tide (m), at its deepest.
const RIVER: f32 = 0.45;

/// The rules, as the sheet's switches name them.
pub const RULES: [&str; 3] = [
    "Deeper water runs faster",
    "The moon pulls the tide",
    "A moved channel leaves quicksand",
];

pub fn du() -> f32 {
    (U1 - U0) / NU as f32
}
pub fn dv() -> f32 {
    (V1 - V0) / NV as f32
}

/// The cell holding a point, if it is on the grid.
pub fn cell(p: [f32; 2]) -> Option<usize> {
    let i = ((p[0] - U0) / du()).floor();
    let j = ((p[1] - V0) / dv()).floor();
    if !(i.is_finite() && j.is_finite()) || i < 0.0 || j < 0.0 {
        return None;
    }
    let (i, j) = (i as usize, j as usize);
    (i < NU && j < NV).then_some(j * NU + i)
}

pub fn centre(c: usize) -> [f32; 2] {
    let (i, j) = (c % NU, c / NU);
    [U0 + (i as f32 + 0.5) * du(), V0 + (j as f32 + 0.5) * dv()]
}

/// A small, smooth value noise (deterministic), for the sand's bars and the channels' banks.
fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h as f32 / u32::MAX as f32) * 2.0 - 1.0
}

fn smooth(x: f32, y: f32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (wx, wy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (a, b) = (xi as i32, yi as i32);
    let top = hash(a, b, s) * (1.0 - wx) + hash(a + 1, b, s) * wx;
    let bot = hash(a, b + 1, s) * (1.0 - wx) + hash(a + 1, b + 1, s) * wx;
    top * (1.0 - wy) + bot * wy
}

/// The river channels of one tide: each a line of points (km), how wide (km) and how deep it is cut (m).
#[derive(Clone)]
pub struct Channels {
    pub lines: Vec<(Vec<[f32; 2]>, f32, f32)>,
}

impl Channels {
    /// The channels for a tide whose meanders stand at phase `phi` (each tide moves them on).
    pub fn at(phi: f32) -> Channels {
        let n = 48;
        // the Sée and the Sélune come in from the east (left), wander west across the walk and join
        let river = |v0: f32, v1: f32, amp: f32, k: f32, ph: f32| -> Vec<[f32; 2]> {
            (0..=n)
                .map(|i| {
                    let f = i as f32 / n as f32;
                    let u = U0 - 0.5 + f * (3.2 - U0 + 0.5);
                    let v = v0 + (v1 - v0) * f + amp * (k * u + ph).sin() * (0.4 + 0.6 * f);
                    [u, v]
                })
                .collect()
        };
        let see = river(1.7, 2.75, 0.33, 0.62, phi);
        let selune = river(4.3, 3.15, 0.38, 0.55, phi * 0.8 + 2.1);
        // joined, they run out north-west to the open bay
        let out: Vec<[f32; 2]> = (0..=n / 2)
            .map(|i| {
                let f = i as f32 / (n / 2) as f32;
                let u = 3.2 + f * (U1 + 0.6 - 3.2);
                let v = 2.95 - 1.1 * f + 0.25 * (1.3 * u + phi * 0.6).sin() * f;
                [u, v]
            })
            .collect();
        // the Couesnon, from the south past the Mount's west side to the junction
        let couesnon: Vec<[f32; 2]> = (0..=n / 2)
            .map(|i| {
                let f = i as f32 / (n / 2) as f32;
                let v = V1 + 0.3 - f * (V1 + 0.3 - 3.0);
                let u = 0.85 + 2.3 * f * f + 0.18 * (1.7 * v + phi * 0.4).sin() * (1.0 - f);
                [u, v]
            })
            .collect();
        Channels {
            lines: vec![
                (see, 0.11, 2.1),
                (selune, 0.13, 2.4),
                (out, 0.24, 3.6),
                (couesnon, 0.09, 2.0),
            ],
        }
    }

    /// How much channel a point lies in (0 to 1), and how deep its bed is cut there (m).
    pub fn cut(&self, p: [f32; 2]) -> (f32, f32) {
        self.cut_by(p, 1.0)
    }

    /// As `cut`, the channels taken `wide` times as wide (the sand a channel worked over).
    pub fn cut_by(&self, p: [f32; 2], wide: f32) -> (f32, f32) {
        let mut best: (f32, f32) = (0.0, 0.0);
        for (line, w, depth) in &self.lines {
            let d = dist(line, p);
            let c = (-(d / (w * wide)).powi(2)).exp();
            if c > best.0 {
                best = (c, c * depth);
            }
        }
        best
    }
}

/// The distance (km) from a point to a line of points.
fn dist(line: &[[f32; 2]], p: [f32; 2]) -> f32 {
    let mut best = f32::MAX;
    for s in line.windows(2) {
        let (a, b) = (s[0], s[1]);
        let ab = [b[0] - a[0], b[1] - a[1]];
        let ap = [p[0] - a[0], p[1] - a[1]];
        let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-6);
        let t = ((ap[0] * ab[0] + ap[1] * ab[1]) / l2).clamp(0.0, 1.0);
        let q = [a[0] + ab[0] * t - p[0], a[1] + ab[1] * t - p[1]];
        best = best.min(q[0] * q[0] + q[1] * q[1]);
    }
    best.sqrt()
}

/// The ground with no channels (m above mean sea level): salt meadows on Genêts' shore and the south shore,
/// the flats sloping down toward the open bay in the west, a low bank round the Mount, its rock.
pub fn flats(p: [f32; 2]) -> f32 {
    let [u, v] = p;
    let mut z = 4.9 - 0.12 * u;
    if u > 1.0 {
        z -= 0.9 * (u - 1.0).min(2.0);
    }
    // the open bay falls away west of the walk, so the sea is in sight from low water and runs in from there
    if u > 2.2 {
        z -= 3.0 * (u - 2.2);
    }
    z = z.max(-9.0);
    if u < -3.0 {
        z += 0.15 * (-3.0 - u);
    }
    if v < 0.7 {
        z = z.max(8.4 - (v.max(V0) / 0.6) * 3.4);
    }
    if v > 6.9 {
        z = z.max(5.2 + (v - 6.9) * 3.0);
    }
    let m = ((u - MOUNT[0]).powi(2) + ((v - MOUNT[1]) * 1.3).powi(2)).sqrt();
    z += 0.5 * (-(m / 0.9).powi(2)).exp();
    if m < MOUNT_R * 0.7 {
        z = 80.0;
    }
    // the sand's long bars and ripples
    z + 0.22 * smooth(u * 1.4, v * 2.6, 7) + 0.08 * smooth(u * 6.0, v * 9.0, 11)
}

/// One tide's bay: the ground of each cell, its river water, its quicksand, and the flood's state.
pub struct Bay {
    pub z: Vec<f32>,
    pub river: Vec<f32>,
    /// the river's water, signed: below zero past its banks
    bank: Vec<f32>,
    pub quick: Vec<f32>,
    /// reached by the sea, and how far the water's edge has crept into a dry cell (0 to 1)
    pub wet: Vec<bool>,
    pub edge: Vec<f32>,
    /// the sea's level (m above mean sea level)
    pub sea: f32,
    /// the rules (`RULES`)
    pub on: [bool; 3],
    /// the cells the sea reached this step, for the sound
    pub filled: u32,
    /// the cells reached in a step, kept between steps
    newly: Vec<usize>,
    /// the tide's time not yet flooded (less than a step)
    carry: f32,
    /// the dry cells beside the water, and whether each cell is among them
    front: Vec<usize>,
    queued: Vec<bool>,
}

impl Bay {
    pub fn new() -> Bay {
        let n = NU * NV;
        Bay {
            z: vec![0.0; n],
            river: vec![0.0; n],
            bank: vec![0.0; n],
            quick: vec![0.0; n],
            wet: vec![false; n],
            edge: vec![0.0; n],
            sea: -6.0,
            on: [true; 3],
            filled: 0,
            newly: Vec::with_capacity(n),
            carry: 0.0,
            front: Vec::with_capacity(n),
            queued: vec![false; n],
        }
    }

    /// Lays a tide's ground: its channels, the quicksand where last tide's ran and these no longer do
    /// (more of it at the bigger tides), and the sea back out at the bay's open edge.
    pub fn lay(&mut self, now: &Channels, before: &Channels, spring: f32, seed: u32) {
        for c in 0..NU * NV {
            let p = centre(c);
            let (inside, cut) = now.cut(p);
            let flat = flats(p);
            self.z[c] = flat - cut;
            // the river's water, shallowing to nothing toward the banks (below zero beyond, for the painting)
            let bank = if flat < 40.0 {
                RIVER * (inside - 0.3) / 0.7
            } else {
                -0.3
            };
            self.bank[c] = bank;
            self.river[c] = bank.max(0.0);
            let (old, _) = before.cut_by(p, 2.2);
            let soaked = (old * 1.3 - inside * 2.0).clamp(0.0, 1.0);
            // in patches, with firm sand between
            let patch = smooth(p[0] * 3.0, p[1] * 5.0, seed);
            let patch = ((patch + 0.05) / 0.45).clamp(0.0, 1.0);
            let q = soaked * patch * (0.55 + 0.45 * spring);
            self.quick[c] = if q > 0.18 && flat < 7.0 {
                q.min(1.0)
            } else {
                0.0
            };
            self.wet[c] = c % NU == NU - 1;
            self.edge[c] = 0.0;
        }
        self.carry = 0.0;
        self.front.clear();
        self.queued.fill(false);
        for j in 0..NV {
            self.beside(j * NU + NU - 1);
        }
    }

    /// The water over a cell (m): the sea's, once it has come, or the river's.
    pub fn depth(&self, c: usize) -> f32 {
        let river = self.river[c];
        if self.wet[c] {
            // as the ebb draws off, the sand it leaves is soaked, just under the water's skin, not foam
            let over = self.sea - self.z[c];
            if river > 0.0 {
                over.max(river)
            } else {
                over.max(-0.4)
            }
        } else {
            river
        }
    }

    /// The water at a point (m), and its quicksand (0 to 1, none with that rule off).
    pub fn at(&self, p: [f32; 2]) -> (f32, f32) {
        match cell(p) {
            Some(c) => (self.depth(c), if self.on[2] { self.quick[c] } else { 0.0 }),
            None => (0.0, 0.0),
        }
    }

    /// The flood for `dt` seconds at the sea's level `sea`: the water's edge creeps from each wet cell into
    /// its dry neighbours below the sea.
    pub fn flood(&mut self, sea: f32, dt: f32) {
        self.sea = sea;
        self.filled = 0;
        let cell_m = 0.5 * (du() + dv()) * 1000.0;
        let mut newly = std::mem::take(&mut self.newly);
        newly.clear();
        // only the dry cells beside the water can be reached: the front, kept as it moves
        for &c in &self.front {
            let h = sea - self.z[c];
            if self.wet[c] || h <= 0.02 {
                continue;
            }
            let speed = if self.on[0] {
                (EDGE_K * h.max(0.0).sqrt()).clamp(0.2, 3.2)
            } else {
                EDGE_FLAT
            };
            self.edge[c] += speed * SCALE / cell_m * dt;
            if self.edge[c] >= 1.0 {
                newly.push(c);
            }
        }
        for &c in &newly {
            self.wet[c] = true;
            self.edge[c] = 1.0;
            self.filled += 1;
        }
        for &c in &newly {
            self.beside(c);
        }
        if !newly.is_empty() {
            let wet = &self.wet;
            self.front.retain(|&c| !wet[c]);
        }
        self.newly = newly;
    }

    /// The dry cells beside a wet one join the front.
    fn beside(&mut self, c: usize) {
        let (i, j) = (c % NU, c / NU);
        let mut add = |n: usize| {
            if !self.wet[n] && !self.queued[n] {
                self.queued[n] = true;
                self.front.push(n);
            }
        };
        if i > 0 {
            add(c - 1);
        }
        if i + 1 < NU {
            add(c + 1);
        }
        if j > 0 {
            add(c - NU);
        }
        if j + 1 < NV {
            add(c + NU);
        }
    }

    /// The flood over `secs` seconds of the tide's own time while the sea rises as `sea` says (m, a share of
    /// the way through the span), in
    /// steps of the tide's time all of one length (`FLOOD_STEP`, the rest carried to the next call): a tide
    /// run fast, caught up after a jump, or played at another frame rate fills the bay as it would have at its
    /// own pace, so two phones on one tide paint the same water.
    pub fn flood_span(&mut self, sea: impl Fn(f32) -> f32, secs: f32) {
        let secs = if secs.is_finite() {
            secs.clamp(0.0, 400.0)
        } else {
            0.0
        };
        let total = self.carry + secs;
        let mut filled = 0;
        let mut done = 0.0;
        while total - done >= FLOOD_STEP {
            done += FLOOD_STEP;
            let f = if secs > 0.0 {
                ((done - self.carry) / secs).clamp(0.0, 1.0)
            } else {
                1.0
            };
            self.flood(sea(f), FLOOD_STEP);
            filled += self.filled;
        }
        self.carry = total - done;
        self.sea = sea(1.0);
        self.filled = filled;
    }

    /// The water over a cell for the painting, signed: the depth where the sea or a river is, and below zero
    /// on dry sand, rising toward zero as the sea's edge creeps in, so the painted shore runs smoothly between
    /// the cells and the edge moves on as it creeps instead of a cell at a time.
    pub fn surface(&self, c: usize) -> f32 {
        let river = self.river[c];
        if self.wet[c] {
            // as the ebb draws off, the sand it leaves is soaked, just under the water's skin, not foam
            let over = self.sea - self.z[c];
            if river > 0.0 {
                over.max(river)
            } else {
                over.max(-0.4)
            }
        } else {
            self.bank[c].max((self.edge[c].min(0.99) - 1.0) * 0.3)
        }
    }

    /// The cells the sea has reached, as a share of those it could reach at the highest tide.
    pub fn covered(&self) -> f32 {
        let all = self.z.iter().filter(|z| **z < 7.0).count().max(1);
        let wet = (0..NU * NV)
            .filter(|&c| self.wet[c] && self.z[c] < 7.0)
            .count();
        wet as f32 / all as f32
    }
}

impl Default for Bay {
    fn default() -> Self {
        Bay::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_fill_before_the_sand() {
        let ch = Channels::at(0.0);
        let mut bay = Bay::new();
        bay.lay(&ch, &Channels::at(-0.9), 1.0, 3);
        for _ in 0..600 {
            bay.flood(3.5, 0.05);
        }
        // a channel cell on the walk is reached, the flat beside it not yet
        let mut channel = None;
        let mut flat = None;
        for j in 0..NV {
            let c = j * NU + ((MOUNT[0] - U0) / du()) as usize;
            if bay.river[c] > 0.3 && channel.is_none() {
                channel = Some(c);
            }
            if bay.river[c] == 0.0 && bay.z[c] > 4.0 && bay.z[c] < 6.0 && flat.is_none() {
                flat = Some(c);
            }
        }
        assert!(bay.wet[channel.unwrap()]);
        assert!(!bay.wet[flat.unwrap()]);
    }
}
