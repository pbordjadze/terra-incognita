//! The sound, as Jörg Mager's Elektrophon played it in Berlin in the years Eggeling cut his film (1921,
//! the Sphärophon by 1924): two radio-frequency valve oscillators beating together, the difference heard
//! as one gliding tone, its pitch set by turning a handle over a semicircular plate, its colour by filters
//! (SOURCES.md, "The sound").
//!
//! Here the two oscillators are the stone's two images. While they differ the difference tone sings, as
//! high as they are far apart, from the side of the brighter one; as they come equal the tone falls, growls
//! as two oscillators do near the zero beat, and locks into silence, as two do when they pull each other
//! into step. Held there, a second voice swells on the reckoning's note, and at the sighting the handle is
//! swept up a fifth. Under it the sea, a valve's hiss through the tone filter, swelling with each crest;
//! a far low tone when land comes over the horizon; at the landfall a long glide down the plate, then the
//! mark struck on a note as high as the landing was near; a finger's touch, a short note at once.

use std::sync::Arc;
use toy_kit::voice::{pan, put, rest, settled, soft, Ear, Glide, Noise, Pink, Svf};
use toy_kit::Synth;

#[derive(Default)]
pub struct Ears {
    /// The two images' difference (signed, -1..1), the hold (0..1), how fast the stone turns (deg/s).
    pub diff: Ear,
    pub hold: Ear,
    pub turning: Ear,
    /// Sailing (1) or ashore (0); the swell's phase (crests passed).
    pub sailing: Ear,
    pub sea: Ear,
    pub sighted: Ear,
    pub land: Ear,
    pub ashore: Ear,
    /// The mark kept: its nearness (0 far .. 1 on the landing), added once.
    pub marked: Ear,
    pub near: Ear,
    pub began: Ear,
    /// A finger came down on the glass.
    pub touched: Ear,
}

/// The reckoning's note (A3) and the plate's lowest.
const NOTE: f32 = 220.0;
const LOW: f32 = 55.0;

/// One of Mager's voices: a phase, the tone filter, a glide on pitch and on loudness.
#[derive(Default)]
struct Voice {
    phase: f32,
    hz: Glide,
    loud: Glide,
    filter: Svf,
}

impl Voice {
    /// The difference tone through the detector: a sine bent by the valve's rectifying into its even
    /// harmonics, then the tone filter.
    fn tick(&mut self, hz: f32, loud: f32, glide: f32, sr: f32) -> f32 {
        let f = self.hz.to(hz, glide);
        let a = self.loud.to(loud, 0.002);
        self.phase = (self.phase + f / sr).fract();
        let s = (self.phase * std::f32::consts::TAU).sin();
        let bent = s + 0.35 * (s.abs() - 0.63) + 0.12 * s * s * s;
        let o = self.filter.tick(bent, 2600.0, 0.9, sr);
        settled(o.low * a)
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    rate: f32,
    stone: Voice,
    reckon: Voice,
    sweep: Voice,
    land: Voice,
    tap: Voice,
    since_tap: f32,
    noise: Noise,
    pink: Pink,
    sea: Svf,
    growl: f32,
    /// Seconds since a sighting, the land seen, the landfall, the mark; the mark's note.
    since_sight: f32,
    since_land: f32,
    since_ashore: f32,
    since_mark: f32,
    mark_hz: f32,
    since_began: f32,
    room: Svf,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            rate: 48_000.0,
            stone: Voice::default(),
            reckon: Voice::default(),
            sweep: Voice::default(),
            land: Voice::default(),
            tap: Voice::default(),
            since_tap: 99.0,
            noise: Noise::new(0x5A11),
            pink: Pink::default(),
            sea: Svf::default(),
            growl: 0.0,
            since_sight: 99.0,
            since_land: 99.0,
            since_ashore: 99.0,
            since_mark: 99.0,
            mark_hz: NOTE,
            since_began: 99.0,
            room: Svf::default(),
        }
    }

    fn events(&mut self) {
        let e = &self.ears;
        if e.sighted.take() > 0.0 {
            self.since_sight = 0.0;
        }
        if e.land.take() > 0.0 {
            self.since_land = 0.0;
        }
        if e.ashore.take() > 0.0 {
            self.since_ashore = 0.0;
        }
        if e.marked.take() > 0.0 {
            self.since_mark = 0.0;
            // two octaves of the plate: on the landing, two octaves up; far off, the bottom
            let near = e.near.get().clamp(0.0, 1.0);
            self.mark_hz = NOTE * 0.5 * 2f32.powf(2.0 * near);
        }
        if e.touched.take() > 0.0 {
            self.since_tap = 0.0;
        }
        if e.began.take() > 0.0 {
            self.since_began = 0.0;
        }
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.rate = rate as f32;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = if rate.is_finite() && rate > 1000.0 {
            rate as f32
        } else {
            self.rate
        };
        let ch = channels.max(1);
        self.events();
        let e = &self.ears;
        let diff = e.diff.get().clamp(-1.0, 1.0);
        let hold = e.hold.get().clamp(0.0, 1.0);
        let turning = e.turning.get().abs().min(200.0);
        let sailing = e.sailing.get().clamp(0.0, 1.0);
        let sea = e.sea.get();
        let dt = 1.0 / sr;
        let glide = Glide::rate(0.03, sr);
        // the stone's tone: as high as the images are apart; near the zero beat the two pull into step
        let apart = diff.abs();
        let locked = apart < 0.025;
        let hz = LOW + 1000.0 * apart.powf(1.3);
        let stir = (0.35 + turning / 60.0).min(1.0);
        let stone_loud = if locked { 0.0 } else { 0.16 * stir * sailing };
        let (pl, pr) = pan(diff.signum() * (apart * 2.5).min(0.8));
        let swell = 0.5 + 0.5 * (sea * std::f32::consts::TAU).sin();
        for frame in out.chunks_mut(ch) {
            // the growl near the zero beat: the oscillators' pulling, a slow rough wobble on the tone
            self.growl = rest(self.growl * 0.9995 + 0.0005 * self.noise.white());
            let rough = if apart < 0.12 {
                1.0 + 40.0 * self.growl
            } else {
                1.0
            };
            let s = self.stone.tick(hz * rough.max(0.2), stone_loud, glide, sr);
            // the reckoning's voice, swelling as the hold builds
            let r = self.reckon.tick(NOTE, 0.12 * hold * sailing, glide, sr);
            // the sighting: the handle swept up a fifth, held, then let go
            let a = self.since_sight;
            let up = (a / 0.25).min(1.0);
            let sw_loud = if a < 2.0 { 0.2 * (1.0 - a / 2.0) } else { 0.0 };
            let sw = self.sweep.tick(NOTE * (1.0 + 0.5 * up), sw_loud, 0.02, sr);
            // land over the horizon, a far low tone; the landfall's glide down, then the mark's note
            let l_age = self.since_land;
            let mut low_hz = 98.0;
            let mut low_loud = if l_age < 3.0 {
                0.08 * (1.0 - l_age / 3.0)
            } else {
                0.0
            };
            let g = self.since_ashore;
            if g < 1.6 {
                low_hz = 660.0 * (0.25f32).powf(g / 1.6);
                low_loud = 0.16 * (1.0 - g / 1.6);
            }
            let m = self.since_mark;
            if m < 3.0 && g > 1.6 {
                low_hz = self.mark_hz;
                low_loud = 0.2 * (-m / 1.1).exp();
            }
            let b = self.since_began;
            if b < 0.6 {
                low_hz = NOTE * 0.5 * (1.0 + b);
                low_loud = 0.1 * (1.0 - b / 0.6);
            }
            let lo = self.land.tick(low_hz, low_loud, 0.004, sr);
            // the sea: the valves' hiss through the filter, a crest at a time
            let n = self.pink.tick(self.noise.white());
            let wash = self.sea.tick(n, 500.0 + 700.0 * swell, 1.2, sr).low;
            let sea_v = wash * (0.05 + 0.06 * swell) * (0.4 + 0.6 * sailing);
            // a finger on the glass: the handle touched, a short note at once
            let tp = self.since_tap;
            let tap_loud = if tp < 0.18 {
                0.1 * (1.0 - tp / 0.18)
            } else {
                0.0
            };
            let tap = self.tap.tick(NOTE * 1.5, tap_loud, 0.001, sr);
            let mono = r + sw + lo + tap;
            let body = self.room.tick(mono, 3000.0, 1.4, sr).low;
            let lch = soft(s * pl * 2.4 + body * 1.7 + sea_v);
            let rch = soft(s * pr * 2.4 + body * 1.7 + sea_v);
            put(frame, lch, rch);
            self.since_sight += dt;
            self.since_land += dt;
            self.since_ashore += dt;
            self.since_mark += dt;
            self.since_began += dt;
            self.since_tap += dt;
        }
        for t in [
            &mut self.since_sight,
            &mut self.since_land,
            &mut self.since_ashore,
            &mut self.since_mark,
            &mut self.since_began,
            &mut self.since_tap,
        ] {
            *t = t.min(99.0);
        }
    }
}
