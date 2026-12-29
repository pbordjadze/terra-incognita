//! The days going by: each a few seconds (night, the glow, the sun coming up over the ridge and climbing
//! out of the top of the picture), the calendar jumping some days at each night so the sunrise point can
//! be seen walking. A finger holds the day still, or drags the calendar with the sun sitting on the ridge.

#[cfg(test)]
use crate::sky::Ridge;
use crate::sky::{self, azimuth, declination, Year};

/// Seconds a day lasts on the screen, and the days the calendar moves on each night.
pub const DAY_S: f64 = 8.0;
pub const DAYS_PER: f64 = 11.0;
/// Days a point of finger moves the calendar.
pub const DAYS_PER_PT: f64 = 0.85;
/// September 7: the sunrise comes up in the notch south of east.
pub const START_DAY: f64 = 249.0;
pub const START_CLOCK: f64 = 2.28;
/// The most past sunrises kept along the ridge.
pub const MAX_TRAIL: usize = 48;

/// What happened as the days went by, for the ear and the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tick {
    /// The sun cleared the ridge, in span `gate`, at `az`.
    Dawn { gate: usize, az: f64 },
    /// The sunrise passed stone `mark`.
    Stone { mark: usize, az: f64 },
}

pub struct Days {
    /// Days since January 1 of the first year (never wrapped: the trail measures its age from it).
    pub day: f64,
    /// Seconds into the day on the screen.
    pub clock: f64,
    /// How fast the day goes (0 held still .. 1).
    pub rate: f64,
    pub tilt: bool,
    pub stones: bool,
    /// Past sunrises: (azimuth, the day it was).
    pub trail: Vec<(f64, f64)>,
    /// The last sunrise point heard, for the stones it passes.
    last_az: f64,
    /// A finger dragging the calendar.
    pub dragging: bool,
    drag_trail: f64,
    /// How fast the sunrise point moves under the finger (degrees a second, smoothed).
    pub sliding: f64,
    pub ticks: Vec<Tick>,
}

impl Days {
    pub fn new(year: &Year) -> Days {
        let mut d = Days {
            day: START_DAY,
            clock: START_CLOCK,
            rate: 1.0,
            tilt: true,
            stones: true,
            trail: Vec::with_capacity(MAX_TRAIL),
            last_az: 0.0,
            dragging: false,
            drag_trail: 0.0,
            sliding: 0.0,
            ticks: Vec::with_capacity(16),
        };
        // the sunrises of the weeks before, already marked
        for k in (1..=8).rev() {
            let day = START_DAY - DAYS_PER * k as f64;
            let az = d.rise_on(year, day).0;
            d.trail.push((az, day));
        }
        d.last_az = d.rise(year).0;
        d
    }

    pub fn dec(&self) -> f64 {
        if self.tilt {
            declination(self.day)
        } else {
            0.0
        }
    }

    fn rise_on(&self, year: &Year, day: f64) -> (f64, f64) {
        if self.tilt {
            year.sunrise(day)
        } else {
            year.upright
        }
    }

    /// Today's sunrise (azimuth, altitude).
    pub fn rise(&self, year: &Year) -> (f64, f64) {
        self.rise_on(year, self.day)
    }

    /// The sun's altitude at `clock` on a day whose sun clears the ridge at `rise` degrees.
    pub fn sun_alt(clock: f64, rise: f64) -> f64 {
        let low = rise - 7.0;
        if clock < 0.8 {
            low
        } else if clock < 1.8 {
            low + (clock - 0.8) * 5.5
        } else if clock < 6.8 {
            let u = (clock - 1.8) / 5.0;
            rise - 1.5 + (64.0 - rise) * u.powf(1.6)
        } else {
            62.5 + (clock - 6.8) * 25.0
        }
    }

    /// When on the clock the sun clears the ridge.
    pub fn rise_clock(rise: f64) -> f64 {
        1.8 + 5.0 * (1.5 / (64.0 - rise).max(2.0)).powf(1.0 / 1.6)
    }

    /// The sun now (azimuth, altitude).
    pub fn sun(&self, year: &Year) -> (f64, f64) {
        let alt = Self::sun_alt(self.clock, self.rise(year).1);
        (azimuth(self.dec(), alt), alt)
    }

    /// How much night is on the stand (0 day .. 1).
    pub fn night(&self) -> f64 {
        // dusk and dawn eased, so the night comes and goes rather than flashing past
        let c = self.clock;
        let ease = |t: f64| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        if c < 0.6 {
            1.0
        } else if c < 2.0 {
            1.0 - ease((c - 0.6) / 1.4)
        } else {
            ease((c - 6.3) / 1.5)
        }
    }

    pub fn gate(&self, year: &Year, az: f64) -> usize {
        if self.stones {
            year.gate(az)
        } else {
            2
        }
    }

    fn passed(&mut self, year: &Year, az: f64) {
        if self.stones {
            let (a, b) = (self.last_az.min(az), self.last_az.max(az));
            for (k, &m) in year.marks.iter().enumerate() {
                if m > a && m <= b && self.ticks.len() < 16 {
                    self.ticks.push(Tick::Stone { mark: k, az: m });
                }
            }
        }
        self.last_az = az;
    }

    fn mark(&mut self, az: f64) {
        if self.trail.len() >= MAX_TRAIL {
            self.trail.remove(0);
        }
        self.trail.push((az, self.day));
    }

    /// A finger dragged `dx` points across: the calendar moves on (or back), the sun sitting on the ridge.
    pub fn drag(&mut self, year: &Year, dx: f64) {
        if !dx.is_finite() {
            return;
        }
        let dx = dx.clamp(-200.0, 200.0);
        self.day += dx * DAYS_PER_PT;
        self.drag_trail += dx.abs() * DAYS_PER_PT;
        let az = self.rise(year).0;
        if self.drag_trail >= 3.0 {
            self.drag_trail = 0.0;
            self.mark(az);
        }
        self.passed(year, az);
    }

    pub fn step(&mut self, year: &Year, dt: f64, held: bool) {
        let dt = dt.clamp(0.0, 0.1);
        let before = self.rise(year).0;
        let target = if held || self.dragging { 0.0 } else { 1.0 };
        self.rate += (target - self.rate) * (1.0 - (-dt * 6.0).exp());
        let rise = self.rise(year);
        let at = Self::rise_clock(rise.1);
        if self.dragging {
            // the day eases to the moment the sun sits on the ridge
            let want = at + 0.15;
            self.clock += (want - self.clock) * (1.0 - (-dt * 5.0).exp());
        } else {
            let c0 = self.clock;
            self.clock += dt * self.rate;
            if c0 < at && self.clock >= at {
                let gate = self.gate(year, rise.0);
                self.ticks.push(Tick::Dawn { gate, az: rise.0 });
                self.mark(rise.0);
                self.passed(year, rise.0);
            }
            if self.clock >= DAY_S {
                self.clock -= DAY_S;
                self.day += DAYS_PER;
            }
        }
        let after = self.rise(year).0;
        let speed = if dt > 0.0 {
            (after - before).abs() / dt
        } else {
            0.0
        };
        let speed = if self.dragging { speed } else { 0.0 };
        self.sliding += (speed - self.sliding) * (1.0 - (-dt * 8.0).exp());
        let now = self.day;
        self.trail.retain(|&(_, d)| (now - d).abs() < sky::YEAR);
        self.day = self.day.clamp(-1e6, 1e6);
    }

    /// How old a trail mark is (0 today .. 1 a year).
    pub fn age(&self, d: f64) -> f64 {
        ((self.day - d).abs() / sky::YEAR).clamp(0.0, 1.0)
    }

    pub fn set_tilt(&mut self, year: &Year, on: bool) {
        self.tilt = on;
        self.last_az = self.rise(year).0;
    }

    /// The days restored from a save: anything not a number is today's start instead.
    pub fn restore(&mut self, year: &Year, day: f64, clock: f64) {
        self.day = if day.is_finite() {
            day.clamp(-1e6, 1e6)
        } else {
            START_DAY
        };
        self.clock = if clock.is_finite() {
            clock.rem_euclid(DAY_S)
        } else {
            START_CLOCK
        };
        self.trail.clear();
        self.last_az = self.rise(year).0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_frame_is_a_sunrise() {
        let ridge = Ridge::load();
        let year = Year::new(&ridge);
        let d = Days::new(&year);
        let (az, alt) = d.sun(&year);
        let rise = d.rise(&year);
        assert!((alt - rise.1).abs() < 1.5, "sun {alt} rises at {}", rise.1);
        assert!((80.0..92.0).contains(&az), "{az}");
        assert!(ridge.at(az) > 7.5);
    }

    #[test]
    fn a_year_passes_every_stone_twice() {
        let ridge = Ridge::load();
        let year = Year::new(&ridge);
        let mut d = Days::new(&year);
        let mut stones = 0;
        let mut dawns = 0;
        for _ in 0..(sky::YEAR / DAYS_PER * DAY_S * 30.0) as usize {
            d.step(&year, 1.0 / 30.0, false);
            for t in d.ticks.drain(..) {
                match t {
                    Tick::Stone { .. } => stones += 1,
                    Tick::Dawn { .. } => dawns += 1,
                }
            }
        }
        assert!(dawns >= 32, "{dawns}");
        // the inner five are passed both ways, the two at the turns about once each
        assert!((10..=14).contains(&stones), "{stones}");
    }
}
