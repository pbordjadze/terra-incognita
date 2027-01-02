//! The day's dozen (Dec 30 2026: about 160 toys on one Earth): about a dozen lights shine on the Place Earth,
//! a different dozen each day: a few of the reader's own (loved or returned to: `kept.rs`), a few new, the
//! rest the day's pick, spread round the Earth. Every other toy is a clean pinprick until the Earth comes
//! near (`OPEN_AT`), when it is a light as before; a touch on a pinprick brings the Earth down to it
//! (`atlas.rs`). Toys for company are pinpricks on the Place Earth at any distance but the nearest: they are
//! lit on their own globe (the Games wing). The other wings show every light.
//! `TERRA_DOZEN=<day>` (headless check only) shows another day's dozen (`tools/toys/terra/crowd.py`).

use toy_kit::paint::Painter;
use toy_kit::{Globe, LonLat};

use super::Life;

/// How many shine.
const DOZEN: usize = 12;
/// Of them, the reader's own at most, and the new marked (`fresh.rs`: every one marked shines).
const OWN: usize = 4;
const NEW: usize = super::fresh::AT_ONCE;
/// The least arc (degrees) between two bright lights while another farther off is left.
const APART: f64 = 18.0;
/// The zoom from which every pinprick (but a toy for company) is a light.
pub const OPEN_AT: f64 = 2.2;

/// The zoom from which a toy for company is a light on the Place Earth too.
pub const GAMES_OPEN_AT: f64 = 3.6;

/// Today (days since 1970), or none: the headless check and the tests show every light as before (their
/// plans touch toys by name, and their pictures must be the same every day) unless `TERRA_DOZEN` names a day.
fn day() -> Option<u64> {
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
    {
        if let Some(d) = std::env::var("TERRA_DOZEN")
            .ok()
            .and_then(|d| d.parse().ok())
        {
            return Some(d);
        }
        if cfg!(test) || toy_kit::is_check() {
            return None;
        }
    }
    Some(crate::tally::today() as u64)
}

fn hash(day: u64, i: usize) -> u64 {
    let mut x =
        day.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (i as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 31;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 29)
}

impl Life {
    /// Picks the day's dozen: the reader's own first and the new (wherever they are), then the rest,
    /// each in the day's order, a light taken only while it is `APART` from every one taken (then any).
    /// (Again: today's, or the day a test chose.)
    pub(super) fn pick_dozen(&mut self) {
        self.pick_dozen_on(day().or(self.day));
    }

    /// The dozen for `day` (none: every light).
    pub(crate) fn pick_dozen_on(&mut self, day: Option<u64>) {
        self.day = day;
        let Some(day) = day else {
            self.dozen = None;
            return;
        };
        let n = self.doors.len();
        let alone = |l: &Life, i: usize| l.company[i] == super::play::Company::Alone;
        let order = |mut v: Vec<usize>| {
            v.sort_by_key(|&i| hash(day, i));
            v
        };
        let own = order(
            self.kept
                .iter()
                .copied()
                .filter(|&i| alone(self, i))
                .collect(),
        );
        let new = order(
            (0..n)
                .filter(|&i| self.marked_new(i) && alone(self, i))
                .collect(),
        );
        let rest = order((0..n).filter(|&i| alone(self, i)).collect());
        let xyz = |i: usize| LonLat::new(self.doors[i].at[0], self.doors[i].at[1]).to_xyz();
        let mut bright: Vec<usize> = Vec::new();
        for (pool, most, strict) in [
            (&own, OWN, false),
            (&new, OWN + NEW, false),
            (&rest, DOZEN, true),
            (&rest, DOZEN, false),
        ] {
            for &i in pool {
                if bright.len() >= most {
                    break;
                }
                let p = xyz(i);
                let far = bright.iter().all(|&j| {
                    let q = xyz(j);
                    (p[0] * q[0] + p[1] * q[1] + p[2] * q[2]) < APART.to_radians().cos()
                });
                if !bright.contains(&i) && (far || !strict) {
                    bright.push(i);
                }
            }
        }
        let mut b = vec![false; n];
        for i in bright {
            b[i] = true;
        }
        self.dozen = Some(b);
    }

    /// Whether light `i` is a faint speck now (not a light to touch).
    pub(crate) fn faint(&self, globe: &Globe, i: usize) -> bool {
        let Some(b) = &self.dozen else { return false };
        // (a fanned light is drawn on its spoke, a light, whatever the distance)
        if self.fan.as_ref().is_some_and(|f| f.doors.contains(&i)) {
            return false;
        }
        // (back to Place, each light dims to its speck as it lands, not all at once as the change begins)
        if self.halls.kind != toy_kit::info::Kind::Place || !self.halls.arrived(i, self.doors.len())
        {
            return false;
        }
        if self.company[i] != super::play::Company::Alone {
            return globe.camera.zoom < GAMES_OPEN_AT;
        }
        !b[i] && globe.camera.zoom < OPEN_AT
    }

    /// The pinpricks, into the painter (pixels: `k` a point), brighter as the Earth comes near.
    pub(super) fn paint_faint(&self, p: &mut Painter, globe: &Globe, k: f64, fade: f64) {
        let near = ((globe.camera.zoom - 1.0) / (OPEN_AT - 1.0)).clamp(0.0, 1.0);
        let r = Self::size(globe) * (0.16 + 0.06 * near);
        // (none drawn over a light: there it would blot the light, the toy under it reached by coming near)
        let lights: Vec<[f64; 2]> = self.shown(globe).into_iter().map(|s| s.at).collect();
        let clear = Self::size(globe) * 1.1;
        let kf = k as f32;
        for i in 0..self.doors.len() {
            if !self.faint(globe, i) {
                continue;
            }
            let (s, f) = self.spot(globe, i);
            if f < 0.3
                || lights
                    .iter()
                    .any(|l| (l[0] - s[0]).hypot(l[1] - s[1]) < clear)
            {
                continue;
            }
            let a = (((f - 0.3) / 0.2).clamp(0.0, 1.0) * fade) as f32;
            let c = [(s[0] * k) as f32, (s[1] * k) as f32];
            // a clean pinprick of one warm white, as a far town, with a hairline of the night round it so it
            // holds on ice as on the sea
            p.ring(
                c,
                (r * k) as f32 + 0.5 * kf,
                0.8 * kf,
                0.6,
                [0.05, 0.06, 0.12, 0.4 * a],
            );
            p.disc(c, (r * k) as f32, 0.5 * kf, [1.0, 0.95, 0.84, a]);
            if self.kept.contains(&i) {
                // one of the reader's own, not today's: its gold, on the path that joins them
                p.ring(
                    c,
                    (r * 2.6 * k) as f32,
                    0.9 * kf,
                    0.8,
                    [0.98, 0.84, 0.52, 0.8 * a],
                );
            }
        }
    }

    /// The pinprick nearest a point (points), within a fingertip's reach: where the Earth comes down to.
    pub fn pinprick_at(&self, globe: &Globe, at: [f64; 2]) -> Option<usize> {
        let reach = 30.0 * globe.reading();
        (0..self.doors.len())
            .filter(|&i| self.faint(globe, i))
            .map(|i| (i, self.spot(globe, i)))
            .filter(|(_, (_, f))| *f > 0.35)
            .map(|(i, (s, _))| (i, (s[0] - at[0]).hypot(s[1] - at[1])))
            .filter(|(_, d)| *d < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// The zoom at which pinprick `i` is a light.
    pub fn opens_at(&self, i: usize) -> f64 {
        if self.company[i] == super::play::Company::Alone {
            OPEN_AT * 1.15
        } else {
            GAMES_OPEN_AT * 1.1
        }
    }

    /// Whether light `i` is one of the day's dozen (every light is, without one).
    pub fn bright(&self, i: usize) -> bool {
        self.dozen.as_ref().is_none_or(|b| b[i])
    }

    /// The reader's own, as `keep` leaves them (a test).
    #[cfg(test)]
    pub fn kept_for_test(&mut self, kept: Vec<usize>) {
        self.kept = kept;
        self.pick_dozen();
    }

    /// A new day while Terra stays open (past midnight): the new day's dozen.
    pub(super) fn dozen_step(&mut self) {
        if let (Some(was), Some(now)) = (self.day, day()) {
            if was != now {
                self.pick_dozen_on(Some(now));
            }
        }
    }
}
