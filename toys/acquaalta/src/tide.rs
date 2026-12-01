//! The water: the sea at the lagoon's mouth through the week of November 12, 2019 (`data/tide.bin`, from
//! ISPRA's gauge at the Lido inlet; tools/toys/acquaalta/tide.py), the city's level following it through the
//! lagoon, the sirocco's setup on top, the forecast and its sirens, and the MOSE gates.
//!
//! Levels are cm on the zero of Punta della Salute (1897), as Venice reads its tide. Story time is minutes
//! after midnight on November 12, 2019 (CET).

/// The lagoon: the city's level follows `GAIN * sea + OFFSET` with a time constant of `LAG` minutes. Fitted
/// so the city's peaks of November 13, 15 and 17 come out at the 145, 156 and 152 cm Punta della Salute
/// recorded (ISPRA, CPSM and CNR-ISMAR's report on the month; SOURCES.md).
const GAIN: f64 = 1.19;
const OFFSET: f64 = -8.0;
const LAG: f64 = 60.0;
/// Were the lagoon open water (its inlets no narrower than the sea), the city would follow the sea this
/// closely (minutes).
const FREE_LAG: f64 = 4.0;
/// The setup a full sirocco piles on the city (cm), and how fast it comes (minutes).
const SETUP: f64 = 55.0;
const SETUP_LAG: f64 = 8.0;
/// That night's own storm over the city (100 km/h, gusts 110, the report): the setup it made at full.
const STORM_SETUP: f64 = 26.0;
/// The forecast looks this far ahead (the sirens sound some three hours before the peak).
const AHEAD: f64 = 180.0;
/// Where the toy opens: 19:10 on November 12, the water over the Piazza and climbing.
pub const OPENING: f64 = 19.0 * 60.0 + 10.0;

pub struct Record {
    start: f64,
    step: f64,
    /// the sea at the inlet (the file also holds the astronomical tide fitted out of it, for the record;
    /// the toy doesn't need it)
    sea: Vec<f32>,
    /// the city's level from the record alone, through the lagoon as it is and as if it were open sea (for
    /// the forecast)
    city: [Vec<f32>; 2],
}

impl Record {
    pub fn read(bytes: &[u8]) -> anyhow::Result<Record> {
        anyhow::ensure!(bytes.len() >= 16, "tide.bin is too short");
        let word =
            |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        anyhow::ensure!(word(0) == 0x4143_5141, "tide.bin has the wrong magic");
        let n = word(4) as usize;
        let step = f32::from_bits(word(8)) as f64;
        let start = f32::from_bits(word(12)) as f64;
        anyhow::ensure!(
            bytes.len() == 16 + 8 * n && n > 2,
            "tide.bin is the wrong size"
        );
        let arr = |k: usize| -> Vec<f32> {
            (0..n)
                .map(|i| f32::from_bits(word(16 + 4 * (k * n + i))))
                .collect()
        };
        let mut r = Record {
            start,
            step,
            sea: arr(0),
            city: [Vec::new(), Vec::new()],
        };
        for (k, lag) in [LAG, FREE_LAG].into_iter().enumerate() {
            let mut l = r.inlet(start);
            let mut city = Vec::with_capacity(n);
            for i in 0..n {
                let m = start + i as f64 * step;
                l += (r.inlet(m) - l) * (step / lag).min(1.0);
                city.push(l as f32);
            }
            r.city[k] = city;
        }
        Ok(r)
    }

    /// The record's length in minutes.
    pub fn span(&self) -> f64 {
        (self.sea.len() - 1) as f64 * self.step
    }

    /// Story minutes folded into the record (it plays round).
    pub fn fold(&self, m: f64) -> f64 {
        self.start + (m - self.start).rem_euclid(self.span())
    }

    fn lerp(&self, v: &[f32], m: f64) -> f64 {
        let x = ((self.fold(m) - self.start) / self.step).max(0.0);
        let i = (x.floor() as usize).min(v.len() - 2);
        let f = (x - i as f64).min(1.0);
        v[i] as f64 + (v[i + 1] - v[i]) as f64 * f
    }

    /// The sea at the inlet, as the lagoon passes it on.
    pub fn inlet(&self, m: f64) -> f64 {
        GAIN * self.lerp(&self.sea, m) + OFFSET
    }

    /// The forecast: the highest the city's level will be over the next three hours, from the record.
    pub fn forecast(&self, m: f64, slowed: bool) -> f64 {
        let v = &self.city[if slowed { 0 } else { 1 }];
        let mut hi = f64::MIN;
        let mut k = 0.0;
        while k <= AHEAD {
            hi = hi.max(self.lerp(v, m + k));
            k += self.step;
        }
        hi
    }

    pub fn city_at(&self, m: f64, slowed: bool) -> f64 {
        self.lerp(&self.city[if slowed { 0 } else { 1 }], m)
    }
}

/// That night's storm over the city, 0..1: it came in at about ten in the evening and was gone by eleven
/// (the report's account), at its height near 22:40.
pub fn storm(m: f64) -> f64 {
    let k = (m - 22.0 * 60.0 - 40.0) / 32.0;
    if k.abs() > 2.5 {
        0.0
    } else {
        (-k * k).exp()
    }
}

/// The city's water now, and what the sirens and gates do.
pub struct Water {
    /// story minutes
    pub m: f64,
    /// the lagoon's level from the sea alone, the sirocco's setup, and the level at San Marco (cm ZMPS)
    lagoon: f64,
    setup: f64,
    pub level: f64,
    /// the forecast for the next three hours
    pub forecast: f64,
    /// the gates are up
    pub gates: bool,
    /// tones the sirens last gave this tide, and when
    pub told: u32,
    pub told_at: f64,
    /// the sirens to sound now (taken by the toy)
    pub sound: Option<u32>,
    /// the gates went up or down just now
    pub gates_moved: Option<bool>,
}

/// The rules (switches): the lagoon's narrow inlets hold the sea back (off: the city follows the sea at
/// once); the drains are open to the lagoon; the lagoon is open to the sea (off: the MOSE gates rise at a
/// forecast of 110 cm).
pub const RULES: [&str; 3] = [
    "The inlets hold the sea back",
    "Drains open to the lagoon",
    "Lagoon open to the sea",
];

impl Water {
    pub fn new(r: &Record) -> Water {
        let lagoon = r.city_at(OPENING, true);
        Water {
            m: OPENING,
            lagoon,
            setup: 0.0,
            level: lagoon,
            forecast: r.forecast(OPENING, true),
            gates: false,
            told: 0,
            told_at: -1e9,
            sound: None,
            gates_moved: None,
        }
    }

    /// Runs `dm` story minutes on, with the finger's wind `wind` (0..1) and the rules `on`.
    pub fn run(&mut self, r: &Record, dm: f64, wind: f64, on: [bool; 3], t: f64) {
        let slowed = on[0];
        self.m += dm;
        let sea = r.inlet(self.m);
        self.forecast = r.forecast(self.m, slowed) + self.setup.max(0.0);
        // the gates: raised at a forecast of 110 cm, lowered once the sea outside is below the lagoon
        let mose = !on[2];
        if mose && !self.gates && self.forecast >= 110.0 {
            self.gates = true;
            self.gates_moved = Some(true);
        } else if self.gates && (!mose || sea < self.lagoon - 2.0) {
            self.gates = false;
            self.gates_moved = Some(false);
        }
        if self.gates {
            // shut off from the sea, the lagoon rises only by its rivers and the rain
            self.lagoon += dm * 2.0 / 60.0;
        } else {
            let lag = if slowed { LAG } else { FREE_LAG };
            self.lagoon += (sea - self.lagoon) * (dm / lag).min(1.0);
        }
        let s = storm(r.fold(self.m));
        let blow = (STORM_SETUP * s * s).max(SETUP * wind.powf(1.3));
        let inside = if self.gates { 0.3 } else { 1.0 };
        self.setup += (blow * inside - self.setup) * (dm / SETUP_LAG).min(1.0);
        self.level = self.lagoon + self.setup;
        self.sirens(t);
    }

    /// One tone for 110 cm, and one more, rising, for each 10 cm over it, up to four; again whenever the
    /// forecast goes a step higher, and afresh each tide.
    fn sirens(&mut self, t: f64) {
        let tones = (((self.forecast - 100.0) / 10.0).floor().clamp(0.0, 4.0)) as u32;
        if tones > self.told && t - self.told_at > 9.0 {
            self.told = tones;
            self.told_at = t;
            self.sound = Some(tones);
        }
        if self.forecast < 105.0 && self.level < 95.0 {
            self.told = 0;
        }
    }

    /// The clock in story minutes a second: four, and quicker while the Piazza is dry and nothing's coming.
    pub fn pace(&self, touched: bool) -> f64 {
        if !touched && self.level < 72.0 && self.forecast < 100.0 {
            16.0
        } else {
            4.0
        }
    }

    /// The day of November, the hour and the minute.
    pub fn story_clock(&self, r: &Record) -> (u32, u32, u32) {
        let m = r.fold(self.m);
        let day = 12 + (m / 1440.0) as u32;
        let mm = m.rem_euclid(1440.0);
        (day, (mm / 60.0) as u32, (mm % 60.0) as u32)
    }
}
