//! The salt and the water on it, and the season that moves between them.
//!
//! A few centimetres of rain lie on the flat and make it a mirror; as the water goes, the crust grows ridges
//! in polygons about a metre and a half across. Lasser and others (Physical Review X, 2023) showed why: the
//! water evaporating at the surface leaves the ground water just under the crust saltier, so denser, than the
//! water below it, and it sinks, not everywhere but in narrow sheets that join into a closed polygonal
//! network round patches of fresher water welling up; salt comes out of the ground about twice as fast above
//! the sinking sheets, and the ridges grow there (SOURCES.md).
//!
//! The convection here is not their porous-medium solve but the standard model of convection's patterns, the
//! Swift–Hohenberg equation, on a periodic 16 m square of ground: its quadratic term makes it settle into
//! hexagonal cells, the polygons, from noise. The sinking sheets are where its field is lowest; the ridges
//! grow there. Rain freshens the water under the crust and the convection starts again from what is left.

use crate::cells;
use crate::fft::{Fft, C};

/// The convection's grid: `N` by `N` cells over `SIDE` metres, repeating across the flat.
pub const N: usize = 128;
pub const SIDE: f32 = 16.0;
/// The crust's grid over the same square, finer, so a ridge is a few cells wide.
pub const M: usize = 256;
/// A sheet's half-width, and so a ridge's (metres).
const SHEET_M: f32 = 0.1;
/// The sheets are found again over this many frames.
const SHEET_SLICES: usize = 16;
/// The tallest ridge (metres) and the deepest the rain lies (metres).
pub const RIDGE_M: f32 = 0.045;
pub const FLOOD_M: f32 = 0.03;

/// The convection's wavelength (metres): Lasser's cells settle near 1.5 m.
const WAVELENGTH_M: f32 = 1.7;
/// Swift–Hohenberg's control (how far past onset) and quadratic term (which makes hexagons).
const SH_R: f32 = 0.08;
const SH_G: f32 = 1.0;
const SH_DT: f32 = 0.3;
/// How unevenly the ground under the crust drives the convection (a smooth random change to its control,
/// fixed in place): it pins the cells' defects so the polygons stay irregular, five, six and seven sided.
const UNEVEN: f32 = 0.05;

/// The season, seconds into one turn of it: rain, a still mirror, drying, dry crust, a squall.
pub const YEAR_S: f32 = 86.0;
const RAIN_END: f32 = 9.0;
const DRY_FROM: f32 = 30.0;
const DRY_AT: f32 = 58.0;
const SQUALL: f32 = 74.0;
/// From here the crust's ridges hold the convection still.
const PINNED: f32 = 36.0;
const FLOODED: f32 = 81.0;
/// Where the toy opens: the shower's last drops on the mirror, the sky clearing.
pub const OPENING_S: f32 = 5.5;

/// The rules a reader can turn off (`Toy::switches`), in this order: the mirror, the wind, the convection.
pub const RULES: [&str; 3] = [
    "Water mirrors the sky",
    "Wind ruffles it",
    "Salt water sinks in sheets",
];

/// The ground's unevenness bends the network: each upwelling patch's centre is moved by a smooth field of
/// long waves (whole numbers of them across the periodic square), so neighbouring cells are squeezed and
/// stretched by different amounts and the polygons come out of uneven size, five, six and seven sided.
/// Peaks are in convection grid cells (`N` across).
fn warp(peaks: &mut [[f32; 2]]) {
    const WAVES: [(f32, f32, f32, f32); 6] = [
        (1.0, 2.0, 0.3, 1.0),
        (2.0, -1.0, 2.1, 0.8),
        (3.0, 1.0, 4.0, 0.6),
        (-1.0, 3.0, 5.2, 0.6),
        (2.0, 3.0, 1.3, 0.4),
        (3.0, -2.0, 3.3, 0.4),
    ];
    let amp = 0.3 * (N as f32 / SIDE) * 1.7;
    let tau = std::f32::consts::TAU;
    for p in peaks.iter_mut() {
        let (x, y) = (p[0] / N as f32, p[1] / N as f32);
        let mut d = [0.0f32; 2];
        for (i, &(a, b, ph, w)) in WAVES.iter().enumerate() {
            let v = (tau * (a * x + b * y) + ph).sin() * w;
            d[i % 2] += v;
        }
        p[0] = (p[0] + d[0] * amp).rem_euclid(N as f32);
        p[1] = (p[1] + d[1] * amp).rem_euclid(N as f32);
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A footprint pressed into dry crust (world metres, its turn, and how long ago).
#[derive(Clone, Copy)]
pub struct Print {
    pub at: [f32; 2],
    pub turn: f32,
    pub age: f32,
}

pub struct Salt {
    fft: Fft,
    /// the convection's field and its transform
    u: Vec<f32>,
    uh: Vec<C>,
    work: Vec<C>,
    lin: Vec<f32>,
    /// the ground's unevenness, a cell
    eta: Vec<f32>,
    /// the sinking sheets on the crust's grid, 0..1, and how many frames until they are found again
    sheet: Vec<f32>,
    sheet_next: Vec<f32>,
    sheet_row: usize,
    sheet_k: f32,
    peaks: Vec<[f32; 2]>,
    /// ridge height a cell of the crust's grid, 0..1 of `RIDGE_M`
    pub ridge: Vec<f32>,
    /// the season's clock (seconds into `YEAR_S`)
    pub season: f32,
    pub prints: Vec<Print>,
    pub on: [bool; 3],
    seed: u32,
    /// how fast the ridges are growing now (for the crystals' ticking in the sound)
    pub growing: f32,
    restarted: bool,
}

impl Salt {
    pub fn new(seed: u32) -> Salt {
        let k0 = 2.0 * std::f32::consts::PI / (WAVELENGTH_M / (SIDE / N as f32));
        let lin = (0..N * N)
            .map(|i| {
                let (x, y) = (i % N, i / N);
                let fx = if x <= N / 2 {
                    x as f32
                } else {
                    x as f32 - N as f32
                };
                let fy = if y <= N / 2 {
                    y as f32
                } else {
                    y as f32 - N as f32
                };
                let k2 = (fx * fx + fy * fy) * (2.0 * std::f32::consts::PI / N as f32).powi(2);
                let d = 1.0 - k2 / (k0 * k0);
                SH_R - d * d
            })
            .collect();
        let mut s = Salt {
            fft: Fft::new(N),
            u: vec![0.0; N * N],
            uh: vec![[0.0; 2]; N * N],
            work: vec![[0.0; 2]; N * N],
            lin,
            eta: Vec::new(),
            sheet: vec![0.0; M * M],
            sheet_next: vec![0.0; M * M],
            sheet_row: 0,
            sheet_k: 0.0,
            peaks: Vec::new(),
            ridge: vec![0.0; M * M],
            season: OPENING_S,
            prints: Vec::new(),
            on: [true; 3],
            seed: seed | 1,
            growing: 0.0,
            restarted: false,
        };
        s.eta = s.uneven();
        s.restart(0.0);
        s
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    /// A smooth random field on the grid: a few dozen long waves summed, scaled to ±`UNEVEN`.
    fn uneven(&mut self) -> Vec<f32> {
        let waves: Vec<[f32; 3]> = (0..24)
            .map(|_| {
                let a = self.rand() * std::f32::consts::TAU;
                let k = (1.0 + self.rand() * 4.0).floor();
                [
                    a.cos() * k,
                    a.sin() * k,
                    self.rand() * std::f32::consts::TAU,
                ]
            })
            .collect();
        (0..N * N)
            .map(|i| {
                let (x, y) = ((i % N) as f32 / N as f32, (i / N) as f32 / N as f32);
                let v: f32 = waves
                    .iter()
                    .map(|w| {
                        ((w[0].round() * x + w[1].round() * y) * std::f32::consts::TAU + w[2]).sin()
                    })
                    .sum();
                v / (waves.len() as f32).sqrt() * UNEVEN
            })
            .collect()
    }

    /// Fresh rain under the crust: the convection starts again from noise and a trace of the last pattern.
    fn restart(&mut self, keep: f32) {
        for i in 0..N * N {
            let r = self.rand() - 0.5;
            self.u[i] = self.u[i] * keep + r * 0.02;
        }
        for i in 0..N * N {
            self.uh[i] = [self.u[i], 0.0];
        }
        self.fft.grid(&mut self.uh, false);
    }

    /// One semi-implicit step of Swift–Hohenberg: the linear part exactly in Fourier space, the nonlinear
    /// part (g u² − u³) explicitly. The field and its nonlinear term go through one complex transform
    /// together (the field real, the term imaginary), so the transform is always of the real field and
    /// rounding can't grow an imaginary part the equation doesn't damp.
    fn convect(&mut self) {
        for i in 0..N * N {
            let u = self.u[i];
            self.work[i] = [u, SH_G * u * u - u * u * u + self.eta[i] * u];
        }
        self.fft.grid(&mut self.work, false);
        for i in 0..N * N {
            let (x, y) = (i % N, i / N);
            let j = ((N - y) % N) * N + (N - x) % N;
            let (z, w) = (self.work[i], self.work[j]);
            // U = (Z + conj Z(-k)) / 2, Nl = (Z - conj Z(-k)) / 2i
            let u = [(z[0] + w[0]) * 0.5, (z[1] - w[1]) * 0.5];
            let nl = [(z[1] + w[1]) * 0.5, -(z[0] - w[0]) * 0.5];
            let d = 1.0 - SH_DT * self.lin[i];
            self.uh[i] = [(u[0] + SH_DT * nl[0]) / d, (u[1] + SH_DT * nl[1]) / d];
        }
        self.work.copy_from_slice(&self.uh);
        self.fft.grid(&mut self.work, true);
        for i in 0..N * N {
            let v = self.work[i][0];
            self.u[i] = if v.is_finite() {
                v.clamp(-3.0, 3.0)
            } else {
                0.0
            };
        }
    }

    /// Finds the sheets again from the field's peaks (cells.rs), faint while the convection is still weak: the
    /// peaks at the start of a pass, then `M / SHEET_SLICES` rows a call into the next picture of the sheets,
    /// which replaces the last once whole.
    fn find_sheets(&mut self) {
        if self.sheet_row == 0 {
            let span = self.span();
            self.sheet_k = smooth(0.15, 0.9, span[1]);
            self.peaks = if span[1] < 0.15 {
                Vec::new()
            } else {
                let mut p = cells::peaks(&self.u, N, span[1] * 0.4);
                // while the field is still noise it has too many small peaks to be cells: keep the strongest
                if p.len() > 300 {
                    let at = |q: &[f32; 2]| {
                        self.u[(q[1].round() as usize % N) * N + q[0].round() as usize % N]
                    };
                    p.sort_by(|a, b| at(b).total_cmp(&at(a)));
                    p.truncate(300);
                }
                warp(&mut p);
                p
            };
        }
        let rows = self.sheet_row..self.sheet_row + M / SHEET_SLICES;
        cells::sheets(
            &self.peaks,
            N,
            M,
            SHEET_M / (SIDE / M as f32),
            self.sheet_k,
            rows.clone(),
            &mut self.sheet_next,
        );
        self.sheet_row = rows.end;
        if self.sheet_row >= M {
            self.sheet_row = 0;
            std::mem::swap(&mut self.sheet, &mut self.sheet_next);
        }
    }

    /// The field's lowest and highest now.
    fn span(&self) -> [f32; 2] {
        self.u
            .iter()
            .fold([0.0f32, 0.0f32], |a, v| [a[0].min(*v), a[1].max(*v)])
    }

    /// The water's level over the crust (metres; below zero the crust is dry), as the season stands.
    pub fn level(&self) -> f32 {
        let s = self.season;
        if s < DRY_FROM {
            FLOOD_M
        } else if s < DRY_AT {
            let t = (s - DRY_FROM) / (DRY_AT - DRY_FROM);
            FLOOD_M - (FLOOD_M + 0.006) * smooth(0.0, 1.0, t)
        } else if s < SQUALL {
            -0.006
        } else {
            let t = (s - SQUALL) / (FLOODED - SQUALL);
            -0.006 + (FLOOD_M + 0.006) * smooth(0.0, 1.0, t)
        }
    }

    /// How hard it is raining, 0..1.
    pub fn rain(&self) -> f32 {
        let s = self.season;
        if s < RAIN_END {
            1.0 - smooth(0.0, RAIN_END, s)
        } else if s >= SQUALL {
            smooth(SQUALL, SQUALL + 3.0, s)
        } else {
            0.0
        }
    }

    /// A shake: the squall comes now, unless it is already raining.
    pub fn squall(&mut self) {
        if self.season < SQUALL && self.rain() < 0.2 {
            self.season = SQUALL;
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.season += dt;
        if self.season >= YEAR_S {
            self.season -= YEAR_S;
        }
        let s = self.season;
        // the rain freshens the water under the crust: as it stops, convection begins again
        if (RAIN_END..DRY_FROM).contains(&s) && !self.restarted {
            self.restart(0.15);
            self.restarted = true;
        }
        if s < RAIN_END {
            self.restarted = false;
        }
        // the convection runs while the water stands and evaporates, a step or two a frame
        // once the ridges are growing they hold the sinking sheets where they are (Lasser et al. suggest the
        // crust pins the convection under it), so the field is left as it stands
        let steps = if (RAIN_END..PINNED).contains(&s) {
            1
        } else {
            0
        };
        for _ in 0..steps {
            self.convect();
        }
        if steps > 0 || self.sheet_row != 0 {
            self.find_sheets();
        }
        let rain = self.rain();
        let level = self.level();
        // salt comes out of the ground as the water goes: twice as fast over the sinking sheets
        let depositing = (s > DRY_FROM - 4.0 && s < SQUALL + 2.0) as i32 as f32;
        let grow = 0.075 * depositing;
        let dissolve = if rain > 0.15 || (s >= SQUALL && level > 0.0) {
            (-dt / 2.5).exp()
        } else {
            1.0
        };
        let even = if self.on[2] { 1.0 } else { (-dt / 2.0).exp() };
        let mut growing = 0.0;
        for i in 0..M * M {
            let mut r = self.ridge[i];
            if self.on[2] {
                let g = grow * self.sheet[i] * (1.0 - r) * dt;
                r += g;
                growing += g;
            }
            r *= dissolve * even;
            self.ridge[i] = if r.is_finite() {
                r.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        self.growing = growing / (M * M) as f32 / dt.max(1e-3);
        for p in &mut self.prints {
            p.age += dt;
        }
        // the rain dissolves the prints, and the oldest go
        if level > 0.002 {
            self.prints.clear();
        }
        self.prints.retain(|p| p.age < 60.0);
    }

    /// The crust under a point (world metres): its ridge height in metres.
    pub fn height(&self, at: [f32; 2]) -> f32 {
        let f = |v: f32| ((v / SIDE).rem_euclid(1.0) * M as f32) as usize % M;
        self.ridge[f(at[1]) * M + f(at[0])] * RIDGE_M
    }

    /// Whether a point stands in water now.
    pub fn wet(&self, at: [f32; 2]) -> bool {
        self.level() > self.height(at)
    }

    pub fn press(&mut self, at: [f32; 2], turn: f32) {
        if self.prints.len() >= 12 {
            self.prints.remove(0);
        }
        self.prints.push(Print { at, turn, age: 0.0 });
    }

    /// The crust as texels for the frame buffer's pass, with its smaller levels after it (each averaging four
    /// of the last, as Blinn and Newell's filter averages the pattern under a picture element): red the
    /// ridge's height, green the sinking sheets (the damp lines under the water), 0..255.
    pub fn texels(&self, out: &mut Vec<Vec<u8>>) {
        // blue: the ridge's tent, one at the sheet's middle falling straight to none at its edge, so a ridge's
        // flanks are planes and each is lit as one flat fill
        let k = self.sheet_k.max(0.01);
        let mut level: Vec<[f32; 3]> = (0..M * M)
            .map(|i| {
                let s = self.sheet[i];
                [self.ridge[i], s, (s / k).sqrt().min(1.0)]
            })
            .collect();
        out.clear();
        let mut n = M;
        loop {
            out.push(
                level
                    .iter()
                    .flat_map(|v| {
                        [
                            (v[0] * 255.0) as u8,
                            (v[1] * 255.0) as u8,
                            (v[2] * 255.0) as u8,
                            255,
                        ]
                    })
                    .collect(),
            );
            if n == 1 {
                break;
            }
            let m = n / 2;
            let mut next = vec![[0.0; 3]; m * m];
            for y in 0..m {
                for x in 0..m {
                    let mut s = [0.0; 3];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let v = level[(y * 2 + dy) * n + x * 2 + dx];
                        for c in 0..3 {
                            s[c] += v[c] * 0.25;
                        }
                    }
                    next[y * m + x] = s;
                }
            }
            level = next;
            n = m;
        }
    }

    /// Runs the convection on so the polygons are already drawn (for a plan or a study).
    pub fn ripen(&mut self, steps: usize) {
        for _ in 0..steps {
            self.convect();
        }
        for _ in 0..SHEET_SLICES {
            self.find_sheets();
        }
    }

    /// The convection's field, for studies (examples/convection.rs).
    pub fn field(&self) -> &[f32] {
        &self.u
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hexagons_grow_and_stay_bounded() {
        let mut s = Salt::new(3);
        for _ in 0..3000 {
            s.convect();
        }
        let span = s.span();
        assert!(span[1] > 0.5 && span[1] < 3.0, "{span:?}");
    }

    #[test]
    fn a_season_leaves_ridges_and_no_nan() {
        let mut s = Salt::new(5);
        let mut most = 0.0f32;
        for _ in 0..(70 * 30) {
            s.step(1.0 / 30.0);
            most = most.max(s.ridge.iter().fold(0.0f32, |m, v| m.max(*v)));
            assert!(s.ridge.iter().all(|v| v.is_finite()));
        }
        assert!(most > 0.5, "{most}");
    }
}
