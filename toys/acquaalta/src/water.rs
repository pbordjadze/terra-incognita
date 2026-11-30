//! The Piazza's ground and the water on it. San Marco is the lowest ground in Venice: +63 cm before the
//! Basilica's door, about +70 in places, rising westward to the mid eighties where the eye stands (the Comune's
//! altimetry, SOURCES.md). Its drains (the gatoli) open into the lagoon through the old channels under the
//! paving, so a tide above the ground at a grate comes up through it, bubbling, before any comes over the
//! quay. Here the ground is a grid of one-metre cells; the water in each spreads to its neighbours, comes
//! up and goes down the drains toward the lagoon's level, and (with the drains shut) comes over the quay at
//! the Piazzetta's side once the lagoon tops it.

use crate::band::hash;

pub const NX: usize = 48;
pub const NZ: usize = 60;
pub const X0: f32 = -24.0;
pub const Z0: f32 = 2.0;
/// The quay along the Molo, which the sea comes over when the drains can't let it in (cm).
const QUAY: f64 = 100.0;

pub struct Drain {
    pub x: f32,
    pub z: f32,
    /// how fast water is coming up through it now (cm a story minute; negative going down)
    pub flow: f32,
}

pub struct Ground {
    /// the paving's height, cm on ZMPS, and the water standing on it (cm)
    pub z: Vec<f32>,
    pub d: Vec<f32>,
    pub drains: Vec<Drain>,
    drain_cell: Vec<usize>,
    flux: Vec<f32>,
}

impl Default for Ground {
    fn default() -> Self {
        Ground::new()
    }
}

impl Ground {
    pub fn new() -> Ground {
        let mut z = vec![0.0; NX * NZ];
        for j in 0..NZ {
            for i in 0..NX {
                let (x, zz) = (X0 + i as f32 + 0.5, Z0 + j as f32 + 0.5);
                // rising from the Basilica's front toward the west, a camber across, worn stones
                let mut h = 69.0 + (62.0 - zz).max(0.0) * 0.26;
                h +=
                    1.6 * (x * 0.21).sin() * (zz * 0.13).cos() + 0.9 * (x * 0.07 + zz * 0.31).sin();
                h += (hash(i as u32, j as u32) - 0.5) * 1.4;
                // before the Basilica's door, the lowest paving in the city
                let door = ((x + 1.0) / 7.0).powi(2) + ((zz - 61.0) / 5.0).powi(2);
                h -= 5.0 * (-door).exp();
                z[j * NX + i] = h;
            }
        }
        let mut drains = Vec::new();
        let mut drain_cell = Vec::new();
        for (k, zz) in [7.0f32, 15.0, 24.0, 34.0, 45.0, 56.0]
            .into_iter()
            .enumerate()
        {
            let mut x = -21.0 + (k % 2) as f32 * 4.0;
            while x < 22.0 {
                let i = ((x - X0) as usize).min(NX - 1);
                let j = ((zz - Z0) as usize).min(NZ - 1);
                z[j * NX + i] -= 2.5;
                drains.push(Drain {
                    x: x + 0.5,
                    z: zz + 0.5,
                    flow: 0.0,
                });
                drain_cell.push(j * NX + i);
                x += 8.0;
            }
        }
        Ground {
            z,
            d: vec![0.0; NX * NZ],
            drains,
            drain_cell,
            flux: vec![0.0; NX * NZ],
        }
    }

    /// Fills the Piazza as it would stand at `level` after a long while (the opening's water).
    pub fn settle(&mut self, level: f64) {
        for (k, d) in self.d.iter_mut().enumerate() {
            *d = (level as f32 - self.z[k]).max(0.0);
        }
    }

    /// Runs `dm` story minutes: the drains (if open) toward the lagoon's `level`, the quay (if they're
    /// shut), and the water spreading from cell to cell.
    pub fn run(&mut self, dm: f64, level: f64, drains_open: bool) {
        if dm <= 0.0 {
            // no story time passed (the first update): nothing flows, and no flow is divided by zero
            return;
        }
        let subs = (dm * 30.0 / 0.5).ceil().clamp(1.0, 40.0) as usize;
        let h = (dm / subs as f64) as f32;
        let lv = level as f32;
        for d in &mut self.drains {
            d.flow = 0.0;
        }
        for _ in 0..subs {
            if drains_open {
                for (k, &c) in self.drain_cell.iter().enumerate() {
                    let eta = self.z[c] + self.d[c];
                    // up through the grate while the lagoon is above the water there, down it after
                    let q = if lv > self.z[c] || self.d[c] > 0.0 {
                        ((lv - eta) * (30.0 * h).min(0.5)).max(-self.d[c])
                    } else {
                        0.0
                    };
                    self.d[c] += q;
                    self.drains[k].flow += q / dm as f32;
                }
                // and through every joint of the paving and the old gatoli under it, more slowly
                let seep = (0.04 * h).min(0.2);
                for c in 0..self.d.len() {
                    let eta = self.z[c] + self.d[c];
                    if lv > self.z[c] && lv > eta {
                        self.d[c] += (lv - eta) * seep;
                    }
                }
            } else if level > QUAY || self.d.iter().any(|&d| d > 0.0) {
                // the drains shut (valves on the gatoli): what stood in the Piazza is pumped out
                if level <= QUAY {
                    let out = (0.08 * h).min(0.3);
                    for d in self.d.iter_mut() {
                        *d = (*d - out * (*d + 2.0)).max(0.0);
                    }
                }
                // the Piazzetta's side, toward the Molo
                for j in 18..44 {
                    for i in NX - 3..NX {
                        let c = j * NX + i;
                        let eta = self.z[c] + self.d[c];
                        let sea = if level > QUAY { lv } else { lv.min(eta) };
                        self.d[c] = (self.d[c] + (sea - eta) * (30.0 * h).min(0.5)).max(0.0);
                    }
                }
            }
            self.spread(h);
        }
    }

    /// One step of the water finding its level: each cell passes water to a lower neighbour's surface, no
    /// more than it has.
    fn spread(&mut self, h: f32) {
        let c = (8.0 * h).min(1.0);
        self.flux.fill(0.0);
        for j in 0..NZ {
            for i in 0..NX {
                let a = j * NX + i;
                for b in [
                    (i + 1 < NX).then_some(a + 1),
                    (j + 1 < NZ).then_some(a + NX),
                ]
                .into_iter()
                .flatten()
                {
                    let (ea, eb) = (self.z[a] + self.d[a], self.z[b] + self.d[b]);
                    let q = (ea - eb) * c * 0.25;
                    let q = if q > 0.0 {
                        q.min(self.d[a] * 0.24)
                    } else {
                        q.max(-self.d[b] * 0.24)
                    };
                    self.flux[a] -= q;
                    self.flux[b] += q;
                }
            }
        }
        for (d, f) in self.d.iter_mut().zip(&self.flux) {
            *d = (*d + f).max(0.0);
        }
    }

    /// The water's depth (cm) at a ground point, bilinear; 0 off the grid.
    pub fn depth(&self, x: f32, z: f32) -> f32 {
        self.sample(&self.d, x, z)
    }

    /// The paving's height (cm ZMPS) at a ground point, bilinear.
    pub fn paving(&self, x: f32, z: f32) -> f32 {
        self.sample(&self.z, x, z)
    }

    /// The water's surface (cm ZMPS) at a ground point, or None where it's dry.
    pub fn surface(&self, x: f32, z: f32) -> Option<f32> {
        let d = self.depth(x, z);
        (d > 0.05).then(|| self.sample(&self.z, x, z) + d)
    }

    fn sample(&self, v: &[f32], x: f32, z: f32) -> f32 {
        let fx = (x - X0 - 0.5).clamp(0.0, NX as f32 - 1.001);
        let fz = (z - Z0 - 0.5).clamp(0.0, NZ as f32 - 1.001);
        let (i, j) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - i as f32, fz - j as f32);
        let at = |i: usize, j: usize| v[j * NX + i];
        let a = at(i, j) + (at(i + 1, j) - at(i, j)) * tx;
        let b = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * tx;
        a + (b - a) * tz
    }

    /// How much water is coming up through all the drains together (for the gurgle).
    pub fn bubbling(&self) -> f32 {
        self.drains.iter().map(|d| d.flow.max(0.0)).sum()
    }
}
