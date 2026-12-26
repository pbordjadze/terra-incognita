//! The years at Finse: lemmings and stoats from winter to winter, the cycle the toy's drag runs through.
//! A lemming year comes when a winter's snow stays dry and loose at the ground and the lemmings breed under
//! it; the stoats, which hunt them in their own tunnels, multiply a year behind and bring the crash; a winter
//! of rain that freezes on the ground ices the space shut and the peak never comes. Before 1994 such winters
//! were rare and the peaks came every three or four years; since, they have come often (SOURCES.md). The
//! numbers are this model's, not counts: lemmings in its units, the stoats an index.

/// The first winter on the page, and the last (the present).
pub const FIRST: i32 = 1970;
pub const LAST: i32 = 2026;
pub const YEARS: usize = (LAST - FIRST + 1) as usize;

/// The model's constants: winter growth under dry snow, the stoats' bite, the moss's limit, and the stoats'
/// numerical response (their gain at plenty, the half-saturation, their losses).
const GROWTH: f32 = 8.0;
const BITE: f32 = 2.5;
const LIMIT: f32 = 80.0;
const GAIN: f32 = 4.0;
const HALF: f32 = 10.0;
const LOSS: f32 = 1.2;
/// What a winter iced at the ground leaves of the autumn's lemmings.
const ICED: f32 = 0.12;
/// What a winter without breeding leaves (they only die).
const NO_BREEDING: f32 = 0.7;

/// The rules a switch turns off (`Toy::switches`), in order.
pub const RULES: [&str; 3] = ["Snow stays dry", "Breed under the snow", "Stoats follow"];
pub const DRY: usize = 0;
pub const BREED: usize = 1;
pub const STOATS: usize = 2;

/// One winter: the lemmings in autumn and in spring, the stoats, whether the ground iced.
#[derive(Clone, Copy, Default, Debug)]
pub struct Winter {
    pub autumn: f32,
    pub spring: f32,
    pub stoats: f32,
    pub iced: bool,
}

pub struct Years {
    pub winters: [Winter; YEARS + 1],
    /// the switches
    pub on: [bool; 3],
    seed: u32,
}

fn rand(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / (1u32 << 24) as f32
}

/// A well-stirred number from a number (a hash), so each winter's weather is its own.
fn mix(x: u32) -> u32 {
    let mut z = x.wrapping_add(0x9E37_79B9);
    z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}

/// How likely a winter is to ice at the ground, by its year.
fn ice_chance(year: i32) -> f32 {
    if year < 1994 {
        0.03
    } else if year < 2010 {
        0.4
    } else {
        0.3
    }
}

impl Years {
    pub fn new(seed: u32) -> Years {
        let mut y = Years {
            winters: [Winter::default(); YEARS + 1],
            on: [true; 3],
            seed: seed.max(1),
        };
        y.winters[0] = Winter {
            autumn: 2.0,
            stoats: 0.3,
            ..Default::default()
        };
        y.run_from(0);
        y
    }

    /// Runs the winters on from winter `i` (its autumn and stoats as they are), drawing their weather anew
    /// from the seed for each year, so that the same switches give the same years.
    pub fn run_from(&mut self, i: usize) {
        for k in i..=YEARS {
            let mut seed = mix(self.seed ^ (k as u32).wrapping_mul(0x9E37_79B9)) | 1;
            let year = FIRST + k as i32;
            let iced = rand(&mut seed) < ice_chance(year) || !self.on[DRY];
            let w = self.winters[k];
            let s = if self.on[STOATS] { w.stoats } else { 0.0 };
            let factor = if iced {
                ICED
            } else if self.on[BREED] {
                GROWTH * (-BITE * s - w.autumn / LIMIT).exp()
            } else {
                NO_BREEDING * (-BITE * s).exp()
            };
            let spring = w.autumn * factor;
            let autumn = (spring * 2.0 * (-BITE * 0.6 * s - spring / (2.0 * LIMIT)).exp()).max(0.3);
            let stoats = if self.on[STOATS] {
                (w.stoats.max(0.03) * (GAIN * autumn / (autumn + HALF) - LOSS).exp())
                    .clamp(0.03, 3.0)
            } else {
                0.0
            };
            self.winters[k] = Winter { spring, iced, ..w };
            if k < YEARS {
                self.winters[k + 1].autumn = autumn;
                // stoats come back from the valleys within a winter when the rule is on again
                self.winters[k + 1].stoats = if self.on[STOATS] { stoats } else { 0.0 };
            }
        }
    }

    /// The winter starting in autumn of `year`.
    pub fn winter(&self, year: i32) -> Winter {
        self.winters[((year - FIRST).max(0) as usize).min(YEARS)]
    }

    /// The lemmings at time `t` (years: the integer part the winter's autumn year, the fraction the season
    /// from October 1): from the autumn's to the spring's through the winter, to the next autumn's in summer.
    pub fn lemmings(&self, t: f64) -> f32 {
        let year = t.floor() as i32;
        let f = (t - t.floor()) as f32;
        let w = self.winter(year);
        let next = self.winter(year + 1).autumn;
        let (a, b, u) = if f < 0.62 {
            (w.autumn, w.spring, f / 0.62)
        } else {
            (w.spring, next, (f - 0.62) / 0.38)
        };
        let u = u * u * (3.0 - 2.0 * u);
        (a.max(0.01).ln() * (1.0 - u) + b.max(0.01).ln() * u).exp()
    }

    /// Whether winter `k` (from FIRST) is a lemming year: not iced, plenty by spring, more than either
    /// neighbour.
    pub fn is_peak(&self, k: usize) -> bool {
        let w = self.winters[k.min(YEARS)];
        let before = self.winters[k.saturating_sub(1)].spring;
        let after = self.winters[(k + 1).min(YEARS)].spring;
        !w.iced && w.spring > 15.0 && w.spring >= before && w.spring >= after
    }
}

/// How deep the snow is (0..1 of the winter's full depth) at season `f` (0 = October 1).
pub fn snow_depth(f: f32) -> f32 {
    let f = f.rem_euclid(1.0);
    let s = |x: f32| x.clamp(0.0, 1.0);
    if f < 0.05 {
        0.0
    } else if f < 0.30 {
        let u = s((f - 0.05) / 0.25);
        u.sqrt()
    } else if f < 0.67 {
        // deep until the end of May (Finse's monthly mean is still about freezing in May)
        1.0
    } else if f < 0.77 {
        // melting through June, gone in early July
        1.0 - s((f - 0.67) / 0.10)
    } else if f < 0.97 {
        0.0
    } else {
        0.15 * s((f - 0.97) / 0.03)
    }
}

/// The date at season `f` of the winter starting in `year`: (year, month 1..12, day 1..31).
pub fn date(year: i32, f: f64) -> (i32, u32, u32) {
    const DAYS: [u32; 12] = [31, 30, 31, 31, 28, 31, 30, 31, 30, 31, 31, 30]; // from October
    let mut d = (f.clamp(0.0, 0.9999) * 365.0) as u32;
    let mut m = 0;
    while m < 11 && d >= DAYS[m] {
        d -= DAYS[m];
        m += 1;
    }
    let month = (m as u32 + 9) % 12 + 1;
    let y = if month >= 10 { year } else { year + 1 };
    (y, month, d + 1)
}

/// The day of the week (0 Sunday) of a date (Sakamoto's method).
pub fn weekday(y: i32, m: u32, d: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    ((y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d as i32).rem_euclid(7)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_come_every_three_or_four_years_before_1994() {
        let y = Years::new(crate::SEED);
        let peaks: Vec<i32> = (FIRST + 1..1994)
            .filter(|&k| y.is_peak((k - FIRST) as usize))
            .collect();
        assert!(peaks.len() >= 4, "{peaks:?}");
    }

    #[test]
    fn iced_snow_cancels_the_peaks() {
        let mut y = Years::new(crate::SEED);
        y.on[DRY] = false;
        y.run_from(0);
        assert!((0..YEARS).all(|k| y.winters[k].spring < 5.0));
    }

    #[test]
    fn dates() {
        assert_eq!(date(1981, 0.0,), (1981, 10, 1));
        assert_eq!(weekday(2026, 12, 3), 4);
    }
}

#[cfg(test)]
mod print {
    #[test]
    #[ignore]
    fn print_years() {
        let y = super::Years::new(crate::SEED);
        for k in 0..super::YEARS {
            let w = y.winters[k];
            println!(
                "{} a{:.1} s{:.1} st{:.2} {}",
                super::FIRST + k as i32,
                w.autumn,
                w.spring,
                w.stoats,
                if w.iced { "ICED" } else { "" }
            );
        }
    }
}
