//! The Delta's sound, patched as on the voltage-controlled modulars Dan Sandin's Image Processor was
//! modelled on (he "went through all the Moog modules") and Bob Snyder played beside it, live, in
//! their performances (`toy_kit::voice::analog`, `docs/voices.md`). The same numbers that move the
//! picture move the patch, as a voltage would.
//!
//! The water spreading over the land is noise through the ladder filter, opening as the flood
//! spreads and placed to the side the land leans; the year's flood is a pair of saws a fifth apart,
//! swelling with how much of the land is wet; the summer rains are the sample-and-hold stepping a
//! triangle through A minor pentatonic, faster the harder it rains, higher the greener the land.

use std::sync::Arc;
use toy_kit::voice::analog::{Ladder, SampleHold, Vco, Wave};
use toy_kit::voice::{pan, put, semis, soft, Ear, Glide, Noise, Strike};
use toy_kit::Synth;

use crate::land::Land;

/// What the sound hears.
#[derive(Default)]
pub struct Ears {
    /// The share of the land under water, and how fast that share is changing (a second's worth).
    pub wet: Ear,
    pub spread: Ear,
    pub green: Ear,
    pub rains: Ear,
    /// The land's lean, sideways, as a share of the most it leans (-1 left .. 1 right).
    pub lean: Ear,
}

impl Ears {
    pub fn hear(&self, land: &Land, rains: f32, lean: f32, dt: f32) {
        let n = land.water.len().max(1) as f32;
        let wet = land.water.iter().filter(|w| **w > crate::land::WET).count() as f32 / n;
        let green = land.green.iter().sum::<f32>() / n;
        if dt > 0.0 {
            let spread = ((wet - self.wet.get()) / dt).abs();
            // eased over a sixth of a second, whatever the frame rate
            let k = 1.0 - (-dt / 0.16).exp();
            self.spread
                .set(self.spread.get() + (spread - self.spread.get()) * k);
        }
        self.wet.set(wet);
        self.green.set(green);
        self.rains.set(rains);
        self.lean.set(lean);
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    water: Ladder,
    flood: [Vco; 2],
    flood_f: Ladder,
    drop: Vco,
    drop_f: Ladder,
    drop_env: Strike,
    drop_hz: f32,
    sh: SampleHold,
    lv: [Glide; 5],
}

const A2: f32 = 110.0;
const PENT: [f32; 5] = [0.0, 3.0, 5.0, 7.0, 10.0];

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            noise: Noise::new(0x0ca_7a90),
            water: Ladder::default(),
            flood: [Vco::default(); 2],
            flood_f: Ladder::default(),
            drop: Vco::default(),
            drop_f: Ladder::default(),
            drop_env: Strike::default(),
            drop_hz: 440.0,
            sh: SampleHold::new(0x5a_d1),
            lv: [Glide::default(); 5],
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let e = &self.ears;
        // a full flood wets about a fifth of the land, spreading by a few hundredths a second
        let target = [
            (e.wet.get() / 0.22).min(1.0),
            (e.spread.get() * 50.0).min(1.0),
            (e.green.get() / 0.2).min(1.0),
            e.rains.get(),
            e.lean.get(),
        ];
        let g = Glide::rate(0.15, sr);
        for frame in out.chunks_mut(channels) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [wet, spread, green, rains, lean] = self.lv.map(|l| l.v);
            // the water moving: noise through the ladder, opening as the flood spreads
            let cutoff = 250.0 + 2600.0 * spread + 600.0 * wet;
            let water = self.water.tick(self.noise.white(), cutoff, 0.15, sr) * (0.1 + 0.6 * wet);
            // the flood: two saws a fifth apart, the filter's mouth the wet land
            let saws = self.flood[0].tick(Wave::Saw, A2 * 0.5, sr)
                + self.flood[1].tick(Wave::Saw, semis(A2 * 0.5, 7.02), sr);
            let flood = self
                .flood_f
                .tick(saws * 0.5, 120.0 + 1500.0 * wet, 0.35, sr)
                * (0.05 + 0.3 * wet);
            // the rains: the sample-and-hold steps a triangle round the scale
            let (v, new) = self.sh.tick(1.0 + 9.0 * rains, sr);
            if new && rains > 0.05 {
                let deg = PENT[(v * 5.0) as usize % 5] + 12.0 * (green * 1.5).floor().min(2.0);
                self.drop_hz = semis(A2 * 2.0, deg);
                self.drop_env.start(0.004, 0.35);
            }
            let env = self.drop_env.tick(sr);
            let drop = self.drop_f.tick(
                self.drop.tick(Wave::Triangle, self.drop_hz, sr),
                300.0 + 3000.0 * env,
                0.5,
                sr,
            ) * env
                * rains
                * 0.5;
            let (wl, wr) = pan(lean * 0.8);
            let (l, r) = (water * wl + flood + drop, water * wr + flood + drop);
            put(frame, soft(l * 2.8), soft(r * 2.8));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flood_in_the_rains_sounds_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.wet.set(0.4);
        ears.spread.set(0.1);
        ears.rains.set(0.8);
        ears.green.set(0.5);
        let mut s = Sound::new(ears);
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.05));
    }
}
