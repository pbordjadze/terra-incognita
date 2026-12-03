//! The river that runs backward, as two levels and the slope between them.
//!
//! The Mekong at Phnom Penh rises about eight metres in the monsoon (`mekong`). The Tonlé Sap river joins it
//! there from the Great Lake, a hundred-odd kilometres up. Water runs from the higher level to the lower:
//! from May or June the Mekong stands above the lake, so the Tonlé Sap runs backward, up into the lake,
//! which fills and spreads over its forest; after the Mekong's crest passes (September) the lake stands
//! higher, and in October the river turns and drains it, all through the dry season. Nothing here is told
//! when to turn: the turn comes where the two levels cross. The lake is one store filled by the slope
//! between the levels (`STORE`) and its own small rivers and rain (`OWN`): our reading of the flood pulse,
//! tuned to the dates in SOURCES.md, not a hydraulic model.

/// The days in the year the table holds.
pub const DAYS: usize = 365;
/// The Mekong's dry-season stage and its rise in the monsoon (metres above the dry season's low water).
const DRY: f32 = 1.0;
const RISE: f32 = 8.5;
/// The flood's start, crest and end (days of the year: May 20, Sept 12, Jan 5 the next year).
const START: f32 = 140.0;
const CREST: f32 = 255.0;
const END: f32 = 370.0;
/// The share of the level difference the river carries into (or out of) the lake a day.
const STORE: f32 = 0.03;
/// The lake's own rivers and rain, metres a day: it stands a little above the Mekong in the dry season.
const OWN: f32 = 0.012;
/// Metres a second of current at the village for a metre a day the lake's level changes by the slope.
const CURRENT: f32 = 13.0;

/// The rules a reader can switch off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rules {
    /// the monsoon raises the Mekong
    pub monsoon: bool,
    /// the lake stores what the river brings (off: no lake, the river only drains)
    pub lake: bool,
}

/// One day: the water at the village (metres) and the current there (m/s, positive up into the lake,
/// backward).
#[derive(Clone, Copy, Default, Debug)]
pub struct Day {
    pub level: f32,
    pub current: f32,
    /// the Mekong's stage and the lake's (metres)
    pub mekong: f32,
    pub lake: f32,
}

/// The year, worked out for each of the four ways the rules can be.
pub struct River {
    years: [Vec<Day>; 4],
}

fn index(r: Rules) -> usize {
    (r.monsoon as usize) | ((r.lake as usize) << 1)
}

/// The Mekong's rise that day (0 dry .. 1 at the crest): a slow rise and a slower fall.
pub fn flood(day: f32) -> f32 {
    let mut d = day.rem_euclid(DAYS as f32);
    if d < START - 5.0 {
        d += DAYS as f32;
    }
    if !(START..=END).contains(&d) {
        return 0.0;
    }
    let x = if d <= CREST {
        (d - START) / (CREST - START)
    } else {
        1.0 + (d - CREST) / (END - CREST)
    };
    0.5 - 0.5 * (std::f32::consts::PI * x).cos()
}

/// The Mekong's stage that day.
pub fn mekong(day: f32, r: Rules) -> f32 {
    DRY + if r.monsoon { RISE * flood(day) } else { 0.0 }
}

fn year(r: Rules) -> Vec<Day> {
    let mut lake = DRY + OWN / STORE;
    let mut out = vec![Day::default(); DAYS];
    // three years run in quarter days settle the lake onto its yearly round
    for pass in 0..3 {
        for (d, slot) in out.iter_mut().enumerate() {
            let mut flow = 0.0;
            for q in 0..4 {
                let m = mekong(d as f32 + q as f32 * 0.25, r);
                if r.lake {
                    flow = STORE * (m - lake);
                    lake += (flow + OWN) * 0.25;
                } else {
                    // no store: the lake is the Mekong's level, and the river only carries the lake's own water out
                    lake = m;
                    flow = -OWN;
                }
            }
            if pass == 2 {
                let m = mekong(d as f32 + 1.0, r);
                *slot = Day {
                    level: 0.65 * m + 0.35 * lake,
                    current: flow * CURRENT,
                    mekong: m,
                    lake,
                };
            }
        }
    }
    out
}

impl River {
    pub fn new() -> River {
        let all = |i: usize| {
            year(Rules {
                monsoon: i & 1 != 0,
                lake: i & 2 != 0,
            })
        };
        River {
            years: [all(0), all(1), all(2), all(3)],
        }
    }

    /// The day `day` (fractional, any number: it wraps) under rules `r`, between the table's days.
    pub fn at(&self, day: f64, r: Rules) -> Day {
        let y = &self.years[index(r)];
        let d = day.rem_euclid(DAYS as f64);
        let i = (d.floor() as usize).min(DAYS - 1);
        let f = (d - d.floor()) as f32;
        let (a, b) = (y[i], y[(i + 1) % DAYS]);
        let mix = |p: f32, q: f32| p + (q - p) * f;
        Day {
            level: mix(a.level, b.level),
            current: mix(a.current, b.current),
            mekong: mix(a.mekong, b.mekong),
            lake: mix(a.lake, b.lake),
        }
    }
}

impl Default for River {
    fn default() -> Self {
        River::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: Rules = Rules {
        monsoon: true,
        lake: true,
    };

    /// The days the current turns, backward (up into the lake) then forward again.
    fn turns(r: &River) -> (usize, usize) {
        let mut up = 0;
        let mut down = 0;
        for d in 1..DAYS {
            let (a, b) = (r.at(d as f64 - 1.0, ON).current, r.at(d as f64, ON).current);
            if a <= 0.0 && b > 0.0 {
                up = d;
            }
            if a > 0.0 && b <= 0.0 {
                down = d;
            }
        }
        (up, down)
    }

    #[test]
    fn it_runs_backward_from_june_and_turns_in_october() {
        let r = River::new();
        let (up, down) = turns(&r);
        // May or June in; October or November out (SOURCES.md)
        assert!((121..182).contains(&up), "turned backward on day {up}");
        assert!((274..335).contains(&down), "turned forward on day {down}");
    }

    #[test]
    fn without_the_monsoon_or_the_lake_it_never_runs_backward() {
        let r = River::new();
        for rules in [
            Rules {
                monsoon: false,
                lake: true,
            },
            Rules {
                monsoon: true,
                lake: false,
            },
        ] {
            for d in 0..DAYS {
                assert!(r.at(d as f64, rules).current <= 0.0, "{rules:?} day {d}");
            }
        }
    }

    #[test]
    fn the_water_rises_metres() {
        let r = River::new();
        let low = (0..DAYS)
            .map(|d| r.at(d as f64, ON).level)
            .fold(f32::MAX, f32::min);
        let high = (0..DAYS)
            .map(|d| r.at(d as f64, ON).level)
            .fold(0.0, f32::max);
        assert!(high - low > 6.5 && high < 10.0, "{low}..{high}");
    }
}
