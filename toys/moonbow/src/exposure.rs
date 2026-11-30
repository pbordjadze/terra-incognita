//! The long exposure: a held finger opens the shutter, and the bow's white fills in with its colours, band by
//! band, each band a colourist laying her one paint (the pots' order: the red's band first, then on inward,
//! then the second bow's when it is there). Each band floods outward along the arc from the point nearest
//! the finger; lift it and the eye's white comes back.
//!
//! Twelve bands: 0..6 the first bow outside in, 6..12 the second bow (its red inside).

use std::f32::consts::PI;

pub const BANDS: usize = 12;
/// Seconds held before the first band starts, and between one band starting and the next.
const FIRST: f32 = 0.12;
const NEXT: f32 = 0.36;
/// Seconds a band takes to flood the whole arc, and to drain once the finger lifts.
const FLOOD: f32 = 0.6;
const DRAIN: f32 = 1.1;
/// Seconds a band's two gold sparkles last after it starts.
const SPARKLE: f32 = 0.9;

/// "Au clair de la lune", the moon's song in Méliès's Paris, as the pianist behind the screen plays it
/// one note a band: degrees of the pentatonic scale on C (0 C, 1 D, 2 E, 3 G, 4 A, 5 the C above, -1 the
/// A below, -2 the G below). Its one B (bar 7) is played as the C above it, to keep to the pentatonic.
pub const TUNE: [i32; 33] = [
    0, 0, 0, 1, 2, 1, 0, 2, 1, 1, 0, // Au clair de la lune, mon ami Pierrot,
    1, 1, 1, 1, -1, -1, 1, 0, 0, -1, -2, // prête-moi ta plume pour écrire un mot.
    0, 0, 0, 1, 2, 1, 0, 2, 1, 1, 0, // Ma chandelle est morte, je n'ai plus de feu.
];

#[derive(Clone, Debug)]
pub struct Exposure {
    /// How far each band has flooded round the arc, 0..1.
    pub fill: [f32; BANDS],
    /// Each band's sparkles, 1 as it starts, fading to 0.
    pub sparkle: [f32; BANDS],
    /// The angle the floods start from (radians about the bow's centre, screen axes: y down).
    pub origin: f32,
    started: [bool; BANDS],
    held: Option<f32>,
    /// The next note of the tune.
    pub tune: usize,
}

/// A band that began to flood this step: which band, and its note (a pentatonic degree).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Started {
    pub band: usize,
    pub degree: i32,
    /// where along the bow (radians), for the sound's place in the stereo
    pub at: f32,
}

impl Default for Exposure {
    fn default() -> Exposure {
        Exposure {
            fill: [0.0; BANDS],
            sparkle: [0.0; BANDS],
            origin: -PI * 0.5,
            started: [false; BANDS],
            held: None,
            tune: 0,
        }
    }
}

impl Exposure {
    /// The shutter opens: the floods will start from `origin`.
    pub fn open(&mut self, origin: f32) {
        if self.held.is_none() {
            self.held = Some(0.0);
            self.origin = if origin.is_finite() {
                origin
            } else {
                -PI * 0.5
            };
        }
    }
    /// The shutter closes: the bands drain back to the eye's white.
    pub fn close(&mut self) {
        self.held = None;
    }
    pub fn open_now(&self) -> bool {
        self.held.is_some()
    }

    /// Time moves `dt`. `seen`: the eye sees colour (the switch off), as if held for good from the top.
    /// `second`: the second bow is there to fill. Returns the bands that began this step.
    pub fn step(&mut self, dt: f32, seen: bool, second: bool) -> Vec<Started> {
        let dt = dt.clamp(0.0, 0.1);
        if seen && self.held.is_none() {
            self.held = Some(0.0);
            self.origin = -PI * 0.5;
        }
        let mut began = Vec::new();
        let count = if second { BANDS } else { 6 };
        for k in 0..BANDS {
            self.sparkle[k] = (self.sparkle[k] - dt / SPARKLE).max(0.0);
            let due = match self.held {
                Some(h) => k < count && h >= FIRST + NEXT * k as f32,
                None => false,
            };
            if due {
                if !self.started[k] {
                    self.started[k] = true;
                    self.sparkle[k] = 1.0;
                    began.push(Started {
                        band: k,
                        degree: TUNE[self.tune % TUNE.len()],
                        at: self.origin,
                    });
                    self.tune = (self.tune + 1) % TUNE.len();
                }
                self.fill[k] = (self.fill[k] + dt / FLOOD).min(1.0);
            } else {
                self.started[k] = false;
                self.fill[k] = (self.fill[k] - dt / DRAIN).max(0.0);
            }
        }
        if let Some(h) = self.held.as_mut() {
            *h += dt;
        }
        began
    }

    /// How coloured the bow is now, 0 (the eye's white) .. 1 (every band in).
    pub fn colour(&self) -> f32 {
        self.fill.iter().take(6).sum::<f32>() / 6.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_fills_the_bands_in_order_and_a_lift_drains_them() {
        let mut e = Exposure::default();
        e.open(0.3);
        let mut order = Vec::new();
        for _ in 0..400 {
            for s in e.step(1.0 / 60.0, false, true) {
                order.push(s.band);
            }
        }
        assert_eq!(order, (0..BANDS).collect::<Vec<_>>());
        assert!(e.fill.iter().all(|&f| f == 1.0));
        e.close();
        for _ in 0..90 {
            e.step(1.0 / 60.0, false, true);
        }
        assert!(e.fill.iter().all(|&f| f == 0.0));
    }

    #[test]
    fn the_tune_goes_on_from_hold_to_hold() {
        let mut e = Exposure::default();
        e.open(0.0);
        for _ in 0..12 {
            e.step(0.05, false, false);
        }
        e.close();
        let after_one = e.tune;
        assert!(after_one > 0);
        e.open(0.0);
        for _ in 0..12 {
            e.step(0.05, false, false);
        }
        assert!(e.tune > after_one);
    }

    #[test]
    fn colour_seen_fills_without_a_finger() {
        let mut e = Exposure::default();
        for _ in 0..300 {
            e.step(1.0 / 60.0, true, false);
        }
        assert_eq!(e.colour(), 1.0);
        assert_eq!(e.fill[6], 0.0, "no second bow to fill");
    }
}
