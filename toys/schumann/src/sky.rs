//! The world's lightning and what its radio does (the simulation; `scene.rs` draws it, `sound.rs` plays it).
//!
//! - **Where it falls.** About 44 flashes a second over the whole Earth, ten times likelier over land than sea
//!   (Christian et al. 2003, OTD), most in the tropics, the Congo basin most of all, and over land most in the
//!   local afternoon, peaking between 15:00 and 17:00 (Bürgesser et al. 2014, after Blakeslee et al.). So as the
//!   Earth turns, the storms follow the sun, and the world's rate swings through the day with how much land is
//!   in the afternoon (the three "chimneys": Africa, the Americas, the Maritime Continent).
//! - **The cavity.** Each flash's pulse runs round between the ground and the ionosphere; the whole Earth
//!   rings at about 7.8, 14.3, 20.8, 27.3 and 33.8 Hz with a Q of about 5 (Simões, Pfaff & Freudenreich, NASA).
//!   A big flash's ring is drawn running out from it at the speed the toy can show (`CIRCUIT_S`, slowed: the
//!   real one goes round in about 0.13 s).
//! - **Night.** The ionosphere's lower edge is near 70 km by day and near 90 km by night; at night a far
//!   flash's pulse hops along the waveguide and arrives as a tweek, ringing at the guide's cutoff (about
//!   1.6–1.9 kHz). Some big flashes' energy leaks up and runs along the Earth's field to the other hemisphere
//!   as a whistler, a falling tone of a second or so.

use crate::earth::{self, add, cross, dot, norm, Earth};
use crate::sound::{Ev, Radio};

/// The Earth's flashes a second (Christian et al. 2003: 44 ± 5).
pub const FLASHES_S: f64 = 44.0;
/// The cavity's modes (Hz) and how strong each is in a quiet day's spectrum (a reading of the published ones).
pub const MODES: [f32; 5] = [7.8, 14.3, 20.8, 27.3, 33.8];
/// How long a flash stays listed: its strokes, then the phosphor's slow afterglow where it fell.
pub const AFTER_S: f64 = 1.4;
/// A touch's flash glows on as long as its ring runs.
pub const TOUCH_AFTER_S: f64 = 3.2;
const MODE_AMP: [f32; 5] = [1.0, 0.74, 0.56, 0.42, 0.33];
pub const Q: f32 = 5.0;
/// One trip round the Earth for a ring, slowed so it can be seen (seconds; the real one about 0.13 s).
pub const CIRCUIT_S: f64 = 3.6;
/// A ring dies away in this long (seconds), its Q carried over in the slowed time: e-folding in Q/π turns.
const RING_TAU: f64 = CIRCUIT_S * Q as f64 / std::f64::consts::PI;
/// The sun's declination (early December).
pub const DECLINATION: f64 = -22.2;
/// The spectrum's bins, from `F0` to `F1` Hz.
pub const BINS: usize = 120;
pub const F0: f32 = 3.0;
pub const F1: f32 = 40.0;

const MAX_FLASHES: usize = 320;
/// Thunderstorms going at once (the toy's; the real Earth has a couple of thousand), and how long one lives
/// (seconds of the toy: about one to three hours of the day).
const STORMS: usize = 90;
const STORM_LIFE: (f64, f64) = (3.5, 10.0);
const MAX_RINGS: usize = 6;
const MAX_TWEEKS: usize = 24;
const MAX_WHISTLERS: usize = 3;
const MAX_CELLS: usize = 6;

pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn f(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}

#[derive(Clone, Copy)]
pub struct Flash {
    pub p: [f32; 3],
    pub born: f64,
    pub power: f32,
    pub big: bool,
    pub seed: u64,
}

/// A thunderstorm: where the world's flashes come from. It lives an hour or so of the Earth's day (a few
/// seconds here), building and spending itself.
#[derive(Clone, Copy)]
pub struct Storm {
    pub p: [f32; 3],
    pub born: f64,
    pub life: f64,
}

impl Storm {
    /// How active it is at `t` (0..1).
    pub fn level(&self, t: f64) -> f64 {
        let x = ((t - self.born) / self.life).clamp(0.0, 1.0);
        (x * std::f64::consts::PI).sin()
    }
}

#[derive(Clone, Copy)]
pub struct Ring {
    pub p: [f32; 3],
    pub born: f64,
    pub amp: f32,
}

#[derive(Clone, Copy)]
pub struct Tweek {
    pub p: [f32; 3],
    /// the great circle it hops along: its start and a tangent
    pub dir: [f32; 3],
    pub reach: f32,
    pub born: f64,
}

#[derive(Clone, Copy)]
pub struct Whistler {
    /// the field line's longitude (radians) and its foot's latitude (radians)
    pub lon: f32,
    pub lat: f32,
    pub born: f64,
    /// how long its trip takes (seconds)
    pub trip: f32,
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub p: [f32; 3],
    pub energy: f32,
    pub finger: Option<u64>,
    pub born: f64,
}

/// Which rules hold (the sheet's switches).
#[derive(Clone, Copy)]
pub struct Rules {
    pub cavity: bool,
    pub sun: bool,
    pub night: bool,
}

pub struct Sky {
    pub storms: Vec<Storm>,
    pub flashes: Vec<Flash>,
    pub rings: Vec<Ring>,
    pub tweeks: Vec<Tweek>,
    pub whistlers: Vec<Whistler>,
    pub cells: Vec<Cell>,
    /// the spectrum the trace shows (power, arbitrary units), and each mode's ringing from big flashes
    pub spectrum: [f32; BINS],
    kick: [f32; 5],
    /// the world's flash rate now (per second) and its smoothed level, which the cavity's steady hum follows
    pub rate: f64,
    pub level: f64,
    rng: Rng,
    /// each 2° cell's weight without the sun (lightning climatology: land, latitude, the basins), and its
    /// cumulative sum for drawing a cell; the same spread evenly over the land, for the sun switched off
    cum: Vec<f32>,
    cum_even: Vec<f32>,
    /// the world's rate through the day relative to its mean, at 96 steps of UT
    day: [f32; 96],
    debt: f64,
}

/// How storms over land follow the local hour (0..24): a peak at 15–17 h, least before noon, never gone
/// (the night still has storms that grew in the evening). Over the La Plata basin the peak is after
/// midnight, when its big night storms (mesoscale convective systems) are at their height.
fn diurnal_land(h: f64, plata: bool) -> f64 {
    let peak = if plata { 2.0 } else { 16.0 };
    let d = ((h - peak + 12.0).rem_euclid(24.0)) - 12.0;
    DIURNAL_FLOOR + 1.3 * (-(d / 3.4).powi(2)).exp()
}

const DIURNAL_FLOOR: f64 = 0.35;

/// The box where the night's storms lead (Bürgesser et al.: 25–40° S, 70–50° W).
fn in_plata(lon: f64, lat: f64) -> bool {
    (-40.0..=-25.0).contains(&lat) && (-70.0..=-50.0).contains(&lon)
}

fn diurnal_sea(_h: f64) -> f64 {
    0.62
}

/// The local hour at a longitude for a UT hour.
pub fn local_hour(ut: f64, lon: f64) -> f64 {
    (ut + lon / 15.0).rem_euclid(24.0)
}

/// Where the sun is overhead at a UT hour (a unit vector).
pub fn sun(ut: f64) -> [f32; 3] {
    earth::unit(-15.0 * (ut - 12.0), DECLINATION)
}

impl Sky {
    pub fn new(earth: &Earth) -> Sky {
        let mut cum = Vec::with_capacity(180 * 90);
        let mut cum_even = Vec::with_capacity(180 * 90);
        let (mut acc, mut acc_even) = (0.0f32, 0.0f32);
        let mut land_col = [0.0f64; 180];
        let mut plata_col = [0.0f64; 180];
        let mut sea_col = [0.0f64; 180];
        for j in 0..90 {
            let lat = 89.0 - 2.0 * j as f64;
            for i in 0..180 {
                let lon = -179.0 + 2.0 * i as f64;
                let land = earth.land[j * 180 + i] as f64;
                let w = climatology(lon, lat) * lat.to_radians().cos();
                let wl = w * land;
                let ws = w * (1.0 - land) * 0.1;
                if in_plata(lon, lat) {
                    plata_col[i] += wl;
                } else {
                    land_col[i] += wl;
                }
                sea_col[i] += ws;
                acc += (wl + ws) as f32;
                cum.push(acc);
                let even = if lat.abs() < 60.0 {
                    (land + (1.0 - land) * 0.1) * lat.to_radians().cos()
                } else {
                    0.0
                };
                acc_even += even as f32;
                cum_even.push(acc_even);
            }
        }
        let mut day = [0.0f32; 96];
        for (k, d) in day.iter_mut().enumerate() {
            let ut = k as f64 / 4.0;
            let mut s = 0.0;
            for i in 0..180 {
                let h = local_hour(ut, -179.0 + 2.0 * i as f64);
                s += land_col[i] * diurnal_land(h, false)
                    + plata_col[i] * diurnal_land(h, true)
                    + sea_col[i] * diurnal_sea(h);
            }
            *d = s as f32;
        }
        let mean = day.iter().sum::<f32>() / 96.0;
        for d in &mut day {
            *d /= mean.max(1e-9);
        }
        Sky {
            storms: Vec::with_capacity(STORMS),
            flashes: Vec::with_capacity(MAX_FLASHES),
            rings: Vec::with_capacity(MAX_RINGS),
            tweeks: Vec::with_capacity(MAX_TWEEKS),
            whistlers: Vec::with_capacity(MAX_WHISTLERS),
            cells: Vec::with_capacity(MAX_CELLS),
            spectrum: [0.0; BINS],
            kick: [0.0; 5],
            rate: FLASHES_S,
            level: FLASHES_S,
            rng: Rng(0x5C4E_3A11_7E00_0001),
            cum,
            cum_even,
            day,
            debt: 0.0,
        }
    }

    /// The world's rate relative to its daily mean at a UT hour.
    pub fn day_factor(&self, ut: f64) -> f64 {
        let x = ut.rem_euclid(24.0) * 4.0;
        let i = x.floor() as usize % 96;
        let f = x - x.floor();
        (self.day[i] as f64 * (1.0 - f) + self.day[(i + 1) % 96] as f64 * f).max(0.0)
    }

    /// A place for the next flash: a cell drawn from the climatology (or evenly over the land), kept with
    /// the chance its local hour gives (with the sun's rule on), a point within it.
    fn place(&mut self, ut: f64, rules: Rules) -> [f32; 3] {
        for _ in 0..24 {
            let cum = if rules.sun { &self.cum } else { &self.cum_even };
            let total = *cum.last().unwrap_or(&1.0);
            let x = self.rng.f() as f32 * total;
            let k = cum.partition_point(|&c| c < x).min(180 * 90 - 1);
            let (i, j) = (k % 180, k / 180);
            let lon = -180.0 + 2.0 * i as f64 + self.rng.range(0.0, 2.0);
            let lat = 90.0 - 2.0 * j as f64 - self.rng.range(0.0, 2.0);
            if rules.sun {
                let keep =
                    diurnal_land(local_hour(ut, lon), in_plata(lon, lat)) / (DIURNAL_FLOOR + 1.3);
                if self.rng.f() > keep {
                    continue;
                }
            }
            return earth::unit(lon, lat);
        }
        earth::unit(self.rng.range(-180.0, 180.0), self.rng.range(-20.0, 20.0))
    }

    /// A flash at `p`: a touch's (`touch`), a cell's, or the world's own. Its radio goes to the sound with its
    /// distance from `ear` (the point facing the eye).
    #[allow(clippy::too_many_arguments)] // a flash is all of these at once
    pub fn flash(
        &mut self,
        p: [f32; 3],
        t: f64,
        big: bool,
        touch: bool,
        ut: f64,
        rules: Rules,
        ear: [f32; 3],
        radio: &Radio,
    ) {
        if self.flashes.len() >= MAX_FLASHES {
            self.flashes.remove(0);
        }
        let seed = self.rng.next_u64();
        let power = if touch {
            1.6
        } else if big {
            1.2
        } else {
            self.rng.range(0.45, 1.0) as f32
        };
        self.flashes.push(Flash {
            p,
            born: t,
            power,
            big,
            seed,
        });
        let near = dot(p, ear).clamp(-1.0, 1.0).acos();
        let pan = pan_of(p, ear);
        let amp = power * (0.25 / (0.25 + near)) * if touch { 1.6 } else { 1.0 };
        let s = dot(p, sun(ut));
        let night = s < -0.05;
        radio.send(Ev::Sferic {
            amp,
            pan,
            dull: (near / std::f32::consts::PI).min(1.0),
        });
        if big && rules.cavity {
            if self.rings.len() >= MAX_RINGS {
                self.rings.remove(0);
            }
            self.rings.push(Ring {
                p,
                born: t,
                amp: if touch { 1.0 } else { 0.75 },
            });
            for (k, a) in self.kick.iter_mut().enumerate() {
                *a += MODE_AMP[k] * if touch { 1.3 } else { 0.8 };
            }
        }
        if night && rules.night && !touch && near > 0.25 && self.rng.f() < 0.3 {
            self.tweek(p, t, amp, pan, radio);
        }
        let whistle = if touch {
            0.5
        } else if night {
            0.45
        } else {
            0.15
        };
        if big && self.rng.f() < whistle {
            self.whistler(p, t, amp, pan, radio);
        }
    }

    /// A night-side flash far enough off hops along the guide: a tweek.
    fn tweek(&mut self, p: [f32; 3], t: f64, amp: f32, pan: f32, radio: &Radio) {
        if self.tweeks.len() >= MAX_TWEEKS {
            self.tweeks.remove(0);
        }
        let a = self.rng.range(0.0, std::f64::consts::TAU) as f32;
        let east = norm(cross([0.0, 0.0, 1.0], p));
        let north = cross(p, east);
        let dir = norm(add(
            [east[0] * a.cos(), east[1] * a.cos(), east[2] * a.cos()],
            north,
            a.sin(),
        ));
        self.tweeks.push(Tweek {
            p,
            dir,
            reach: self.rng.range(0.25, 0.6) as f32,
            born: t,
        });
        radio.send(Ev::Tweek {
            amp: (amp * 2.2).min(0.9),
            pan,
            fc: self.rng.range(1600.0, 1900.0) as f32,
        });
    }

    /// A big one at middle latitudes may send a whistler up the field to the other hemisphere.
    fn whistler(&mut self, p: [f32; 3], t: f64, amp: f32, pan: f32, radio: &Radio) {
        let (lon, lat) = earth::lonlat(p);
        if !(18.0..62.0).contains(&lat.abs()) || self.whistlers.len() >= MAX_WHISTLERS {
            return;
        }
        let trip = self.rng.range(1.1, 1.8) as f32;
        self.whistlers.push(Whistler {
            lon: lon.to_radians() as f32,
            lat: lat.to_radians() as f32,
            born: t,
            trip,
        });
        radio.send(Ev::Whistler {
            amp: (0.35 + 0.5 * amp).min(0.8),
            pan: -pan,
            d: self.rng.range(42.0, 70.0) as f32,
        });
    }

    /// A place in one of the storms, chosen by how active each is (most flashes come from storms already
    /// going; now and then one falls alone).
    fn in_a_storm(&mut self, t: f64) -> Option<[f32; 3]> {
        if self.storms.is_empty() || self.rng.f() < 0.12 {
            return None;
        }
        for _ in 0..16 {
            let i = (self.rng.f() * self.storms.len() as f64) as usize % self.storms.len();
            let s = self.storms[i];
            if self.rng.f() < s.level(t) {
                let k = 0.018;
                return Some(norm([
                    s.p[0] + self.rng.range(-1.0, 1.0) as f32 * k,
                    s.p[1] + self.rng.range(-1.0, 1.0) as f32 * k,
                    s.p[2] + self.rng.range(-1.0, 1.0) as f32 * k,
                ]));
            }
        }
        None
    }

    /// A held finger brewing a storm cell at `p`, or feeding the one it holds. With the sky full, the oldest
    /// loose cell gives way; one another finger holds never does (more fingers than cells took each other's
    /// every frame, and none grew), so a finger past the cells brews nothing until one is free.
    pub fn brew(&mut self, p: [f32; 3], finger: u64, t: f64) {
        if let Some(c) = self.cells.iter_mut().find(|c| c.finger == Some(finger)) {
            c.p = p;
            return;
        }
        if self.cells.len() >= MAX_CELLS {
            let Some(i) = self.cells.iter().position(|c| c.finger.is_none()) else {
                return;
            };
            self.cells.remove(i);
        }
        self.cells.push(Cell {
            p,
            energy: 0.15,
            finger: Some(finger),
            born: t,
        });
    }

    pub fn let_go(&mut self, finger: u64) {
        for c in &mut self.cells {
            if c.finger == Some(finger) {
                c.finger = None;
            }
        }
    }

    pub fn step(&mut self, t: f64, dt: f64, ut: f64, rules: Rules, ear: [f32; 3], radio: &Radio) {
        let dt = dt.clamp(0.0, 0.1);
        // the world's rate, following the land in the afternoon
        let swing = if rules.sun { self.day_factor(ut) } else { 1.0 };
        self.rate = FLASHES_S * swing;
        self.debt += self.rate * dt;
        self.storms
            .retain(|s| t - s.born < s.life && t >= s.born - s.life);
        while self.storms.len() < STORMS {
            let p = self.place(ut, rules);
            let life = self.rng.range(STORM_LIFE.0, STORM_LIFE.1);
            // (the first ones already part way through their lives)
            let born = if self.storms.is_empty() || self.storms.len() < STORMS / 2 && t < 0.0 {
                t - self.rng.f() * life
            } else {
                t
            };
            self.storms.push(Storm { p, born, life });
        }
        let mut n = 0;
        while self.debt >= 1.0 && n < 12 {
            self.debt -= 1.0;
            n += 1;
            let p = self.in_a_storm(t).unwrap_or_else(|| self.place(ut, rules));
            let big = self.rng.f() < 0.014;
            self.flash(p, t, big, false, ut, rules, ear, radio);
        }
        self.debt = self.debt.min(4.0);
        // the cells: a held one grows, a loose one spends itself; each throws flashes round its middle
        let mut cell_rate = 0.0;
        for i in 0..self.cells.len() {
            let c = self.cells[i];
            let e = if c.finger.is_some() {
                (c.energy + dt as f32 * 0.55).min(1.0)
            } else {
                c.energy - dt as f32 * 0.16
            };
            self.cells[i].energy = e;
            let rate = 30.0 * e.max(0.0) as f64;
            cell_rate += rate;
            if self.rng.f() < rate * dt {
                let spread = 0.015 + 0.025 * e;
                let q = norm([
                    c.p[0] + self.rng.range(-1.0, 1.0) as f32 * spread,
                    c.p[1] + self.rng.range(-1.0, 1.0) as f32 * spread,
                    c.p[2] + self.rng.range(-1.0, 1.0) as f32 * spread,
                ]);
                let big = self.rng.f() < 0.05 + 0.08 * e as f64;
                self.flash(q, t, big, false, ut, rules, ear, radio);
            }
        }
        self.cells.retain(|c| c.energy > 0.0);
        self.rate += cell_rate;
        // the cavity's steady level follows the world's rate over a few seconds
        let k = 1.0 - (-dt / 2.5).exp();
        self.level += (self.rate - self.level) * k;
        let ring = (-dt as f32 / 0.45).exp();
        for a in &mut self.kick {
            *a *= ring;
        }
        self.retire(t);
        self.measure(rules);
        radio.cavity(self.modes(rules), (self.rate / FLASHES_S) as f32);
    }

    fn retire(&mut self, t: f64) {
        self.flashes.retain(|f| {
            t >= f.born
                && t - f.born
                    < if f.power > 1.5 {
                        TOUCH_AFTER_S
                    } else {
                        AFTER_S
                    }
        });
        self.rings
            .retain(|r| t - r.born < RING_TAU * 2.6 && t >= r.born);
        self.tweeks.retain(|w| t - w.born < 0.9 && t >= w.born);
        self.whistlers
            .retain(|w| t - w.born < w.trip as f64 + 1.2 && t >= w.born);
    }

    /// Each mode's strength now (0 with the cavity's rule off).
    pub fn modes(&self, rules: Rules) -> [f32; 5] {
        let mut m = [0.0; 5];
        if rules.cavity {
            let base = (self.level / FLASHES_S) as f32;
            for k in 0..5 {
                m[k] = MODE_AMP[k] * base + self.kick[k];
            }
        }
        m
    }

    /// The spectrum the trace shows: the modes as Lorentzian peaks of Q ≈ 5 over a floor that is the flashes'
    /// own broadband noise, with the analyser's scatter.
    fn measure(&mut self, rules: Rules) {
        let modes = self.modes(rules);
        let floor = 0.16 * (self.rate / FLASHES_S) as f32;
        for b in 0..BINS {
            let f = F0 + (F1 - F0) * b as f32 / (BINS - 1) as f32;
            let mut s = floor * (1.0 - 0.012 * f);
            for k in 0..5 {
                let w = MODES[k] / (2.0 * Q);
                let d = (f - MODES[k]) / w;
                s += modes[k] / (1.0 + d * d);
            }
            let jitter = 1.0 + (self.rng.f() as f32 - 0.5) * 0.35;
            let target = s * jitter;
            self.spectrum[b] += (target - self.spectrum[b]) * 0.35;
            if !self.spectrum[b].is_finite() {
                self.spectrum[b] = 0.0;
            }
        }
    }

    /// The angle (radians) a ring has run from its flash at `t`, and its strength.
    pub fn ring_at(r: &Ring, t: f64) -> (f32, f32) {
        let age = (t - r.born).max(0.0);
        let turn = (age / CIRCUIT_S).fract() * std::f64::consts::TAU;
        let ang = if turn > std::f64::consts::PI {
            std::f64::consts::TAU - turn
        } else {
            turn
        };
        let fade = (-age / RING_TAU).exp() * (age / 0.08).min(1.0);
        (ang as f32, r.amp * fade as f32)
    }

    pub fn forget(&mut self) {
        self.flashes.clear();
        self.storms.clear();
        self.rings.clear();
        self.tweeks.clear();
        self.whistlers.clear();
        self.cells.clear();
        self.kick = [0.0; 5];
    }
}

/// Where lightning falls in December, a 2° cell's weight before the land and the hour: most in the tropics
/// (the rain belt south of the equator), some in the middle latitudes' summer, and the places a map of the
/// satellites' flashes (LIS/OTD) shows densest: the Congo basin (round Kifuka most of all) and Lake
/// Maracaibo, then the southern summer's Amazon, La Plata basin and northern Australia, and the Maritime
/// Continent, so whichever face of the Earth is turned to the eye has its storms. A reading of the maps'
/// shape, not their numbers.
fn climatology(lon: f64, lat: f64) -> f64 {
    let tropics = (-((lat + 7.0) / 17.0).powi(2)).exp();
    let south = 0.22 * (-((lat + 30.0) / 9.0).powi(2)).exp();
    let north = 0.06 * (-((lat - 30.0) / 9.0).powi(2)).exp();
    let hot = [
        // (lon, lat, reach in degrees, how much denser)
        (25.5, -2.5, 9.0, 1.5),     // the Congo basin
        (27.7, -2.8, 2.5, 1.6),     // Kivu, round Kifuka
        (-71.6, 9.5, 2.0, 1.4),     // Lake Maracaibo
        (-58.0, -9.0, 13.0, 0.8),   // the Amazon in its wet season
        (-58.0, -30.0, 8.0, 1.6),   // the La Plata basin
        (-75.0, 4.0, 6.0, 0.6),     // Colombia and the isthmus
        (113.0, -2.0, 15.0, 1.0),   // the Maritime Continent
        (-175.0, -12.0, 15.0, 1.2), // the South Pacific's convergence zone, at sea
        (132.0, -15.0, 9.0, 0.9),   // northern Australia's monsoon
    ];
    let bump: f64 = hot
        .iter()
        .map(|&(lo, la, r, k)| k * gauss(lon, lat, lo, la, r))
        .sum();
    (tropics + south + north) * (1.0 + bump)
}

fn gauss(lon: f64, lat: f64, lon0: f64, lat0: f64, r: f64) -> f64 {
    let dl = ((lon - lon0 + 180.0).rem_euclid(360.0)) - 180.0;
    (-(dl * dl + (lat - lat0).powi(2)) / (r * r)).exp()
}

/// Left (-1) to right (1) of the ear, as the eye sees it.
fn pan_of(p: [f32; 3], ear: [f32; 3]) -> f32 {
    let east = norm(cross([0.0, 0.0, 1.0], ear));
    dot(p, east).clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: Rules = Rules {
        cavity: true,
        sun: true,
        night: true,
    };

    /// Ten fingers held on the Earth, more than the sky's cells: each frame the fingers past the sixth took
    /// the oldest held cell, so every cell was reborn small each frame and none grew (steam press: reading 2).
    #[test]
    fn more_held_fingers_than_cells_still_grow_their_storms() {
        let earth = Earth::load();
        let mut sky = Sky::new(&earth);
        let radio = Radio::default();
        let mut t = 0.0;
        for _ in 0..120 {
            t += 1.0 / 60.0;
            for f in 0..10u64 {
                sky.brew(earth::unit(f as f64 * 20.0 - 90.0, 0.0), f, t);
            }
            sky.step(t, 1.0 / 60.0, 14.0, ON, [1.0, 0.0, 0.0], &radio);
        }
        assert!(sky.cells.len() <= MAX_CELLS);
        assert!(
            sky.cells.iter().all(|c| c.energy > 0.9),
            "held cells: {:?}",
            sky.cells.iter().map(|c| c.energy).collect::<Vec<_>>()
        );
        // let go, a held one's cell spends itself and a finger still waiting takes its place
        sky.let_go(0);
        for _ in 0..600 {
            t += 1.0 / 60.0;
            for f in 1..10u64 {
                sky.brew(earth::unit(f as f64 * 20.0 - 90.0, 0.0), f, t);
            }
            sky.step(t, 1.0 / 60.0, 14.0, ON, [1.0, 0.0, 0.0], &radio);
        }
        assert!(sky.cells.iter().all(|c| c.finger.is_some_and(|f| f > 0)));
        assert_eq!(sky.cells.len(), MAX_CELLS);
    }

    #[test]
    fn the_storms_follow_the_afternoon() {
        let earth = Earth::load();
        let mut sky = Sky::new(&earth);
        let radio = Radio::default();
        // at 14 UT it is mid-afternoon over Africa: most flashes there, few over the Americas' morning
        let (mut africa, mut americas) = (0, 0);
        for _ in 0..4000 {
            let p = sky.place(14.0, ON);
            let (lon, _) = earth::lonlat(p);
            if (0.0..50.0).contains(&lon) {
                africa += 1;
            }
            if (-90.0..-35.0).contains(&lon) {
                americas += 1;
            }
        }
        assert!(africa > americas * 3, "{africa} {americas}");
        // the world's rate swings through the day
        let lo = (0..96).map(|k| sky.day[k]).fold(f32::MAX, f32::min);
        let hi = (0..96).map(|k| sky.day[k]).fold(0.0, f32::max);
        assert!(hi / lo > 1.3, "{lo} {hi}");
        // and runs about 44 a second
        let mut t = 0.0;
        let before = sky.flashes.len();
        for _ in 0..6 {
            t += 1.0 / 60.0;
            sky.step(t, 1.0 / 60.0, 14.0, ON, [1.0, 0.0, 0.0], &radio);
        }
        assert!(sky.flashes.len() > before);
    }

    /// Whichever face is turned to the eye (it keeps the afternoon a little to its right), a good share of
    /// the world's flashes are on it.
    #[test]
    fn every_face_has_storms() {
        let earth = Earth::load();
        let mut sky = Sky::new(&earth);
        for k in 0..8 {
            let ut = k as f64 * 3.0;
            let eye = earth::unit(-15.0 * (ut - 12.0) + 52.0, 4.0);
            let seen = (0..3000)
                .filter(|_| dot(sky.place(ut, ON), eye) > 0.3)
                .count();
            assert!(seen > 3000 * 18 / 100, "{ut} h: {seen} of 3000");
        }
    }

    #[test]
    fn the_cavity_peaks_where_its_modes_are() {
        let earth = Earth::load();
        let mut sky = Sky::new(&earth);
        let radio = Radio::default();
        for k in 0..120 {
            sky.step(
                k as f64 / 60.0,
                1.0 / 60.0,
                14.0,
                ON,
                [1.0, 0.0, 0.0],
                &radio,
            );
        }
        let bin = |f: f32| ((f - F0) / (F1 - F0) * (BINS - 1) as f32).round() as usize;
        assert!(sky.spectrum[bin(7.8)] > sky.spectrum[bin(11.0)] * 1.4);
        let off = Rules {
            cavity: false,
            ..ON
        };
        for k in 0..120 {
            sky.step(
                2.0 + k as f64 / 60.0,
                1.0 / 60.0,
                14.0,
                off,
                [1.0, 0.0, 0.0],
                &radio,
            );
        }
        assert!(sky.spectrum[bin(7.8)] < sky.spectrum[bin(11.0)] * 1.2);
    }
}
