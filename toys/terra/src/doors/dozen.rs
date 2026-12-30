//! A study of the Earth with a dozen lights bright and the rest faint (`TERRA_DOZEN=<day>`, read only by the
//! headless check: Linux, never a phone or the web), for seeing it before it is built (`tools/toys/terra/
//! crowd.py`). About a dozen lights shine, a different dozen each day: a few of the reader's own (loved or
//! returned to: `kept.rs`), a few new, the rest the day's pick, spread round the Earth. Every other toy is a
//! faint speck until the Earth comes near (`OPEN_AT`), when it is a light as today. Games keep to their own
//! globe: on the Place Earth a toy for company shows only as a speck, whatever the zoom.

use toy_kit::paint::Painter;
use toy_kit::{Globe, LonLat};

use super::Life;

/// How many shine.
const DOZEN: usize = 12;
/// Of them, the reader's own and the new, at most.
const OWN: usize = 4;
const NEW: usize = 3;
/// The least arc (degrees) between two bright lights while another farther off is left.
const APART: f64 = 18.0;
/// The zoom from which every faint light is a light.
pub const OPEN_AT: f64 = 2.2;

/// The day of the study, if `TERRA_DOZEN` names one.
pub fn day() -> Option<u64> {
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
    if let Some(d) = std::env::var("TERRA_DOZEN")
        .ok()
        .and_then(|d| d.parse().ok())
    {
        return Some(d);
    }
    None
}

fn hash(day: u64, i: usize) -> u64 {
    let mut x =
        day.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (i as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 31;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 29)
}

impl Life {
    /// Picks the day's dozen (when the study is on): the reader's own first, then the new, then the rest,
    /// each in the day's order, a light taken only while it is `APART` from every one taken (then any).
    pub(super) fn pick_dozen(&mut self) {
        let Some(day) = day() else { return };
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
        let new = order((0..n).filter(|&i| self.new[i] && alone(self, i)).collect());
        let rest = order((0..n).filter(|&i| alone(self, i)).collect());
        let xyz = |i: usize| LonLat::new(self.doors[i].at[0], self.doors[i].at[1]).to_xyz();
        let mut bright: Vec<usize> = Vec::new();
        for (pool, most, strict) in [
            (&own, OWN, true),
            (&new, OWN + NEW, true),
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
    pub(super) fn faint(&self, globe: &Globe, i: usize) -> bool {
        let Some(b) = &self.dozen else { return false };
        let place = self.halls.kind == toy_kit::info::Kind::Place;
        if place && self.company[i] != super::play::Company::Alone {
            return true;
        }
        !b[i] && globe.camera.zoom < OPEN_AT
    }

    /// The faint specks, into the painter (pixels: `k` a point): a pinpoint of the toy's colour, brighter as
    /// the Earth comes near.
    pub(super) fn paint_faint(&self, p: &mut Painter, globe: &Globe, k: f64, fade: f64) {
        if self.dozen.is_none() {
            return;
        }
        let near = ((globe.camera.zoom - 1.0) / (OPEN_AT - 1.0)).clamp(0.0, 1.0);
        let r = Self::size(globe) * (0.3 + 0.12 * near);
        let kf = k as f32;
        for i in 0..self.doors.len() {
            if !self.faint(globe, i) {
                continue;
            }
            let (s, f) = self.spot(globe, i);
            if f < 0.3 {
                continue;
            }
            let a = (((f - 0.3) / 0.2).clamp(0.0, 1.0) * fade * (0.75 + 0.25 * near)) as f32;
            let c = [(s[0] * k) as f32, (s[1] * k) as f32];
            let t = self.doors[i].tint;
            // a pinprick of light with a breath of its colour round it, as a far town at night
            p.disc(
                c,
                (r * 2.6 * k) as f32,
                (r * 2.4 * k) as f32,
                [t[0], t[1], t[2], 0.35 * a],
            );
            p.disc(c, (r * k) as f32, 0.8 * kf, [1.0, 0.98, 0.92, 0.9 * a]);
            if self.kept.contains(&i) {
                // one of the reader's own, not today's: its gold, on the path that joins them
                p.ring(
                    c,
                    (r * 1.9 * k) as f32,
                    1.0 * kf,
                    1.0,
                    [0.98, 0.84, 0.52, 0.8 * a],
                );
            }
        }
    }
}
