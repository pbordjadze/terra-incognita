//! Red Crabs' sound: what the migration sounds like on the ground. Red Crabs has no historic style
//! (`docs/voices.md`), so its sound is the place's own, made live from the walk: millions of legs
//! ticking on dry leaf litter, brighter where they cross the road's tarmac, placed where the crowd is;
//! the showers you call down as a hiss of rain on leaves; the surf at the shore, rising as crabs reach
//! the sea.

use std::sync::Arc;
use toy_kit::voice::{pan, put, soft, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

use crate::crabs::{Island, State};

/// What the sound hears.
#[derive(Default)]
pub struct Ears {
    /// The share of crabs walking, and of them on the road.
    pub walking: Ear,
    pub on_road: Ear,
    /// Where the walkers are across the screen (-1..1).
    pub x: Ear,
    /// How hard it is raining (0..1).
    pub rain: Ear,
    /// The share of crabs at the sea.
    pub at_sea: Ear,
}

impl Ears {
    pub fn hear(&self, island: &Island) {
        let (mut walk, mut road, mut sea, mut x) = (0usize, 0usize, 0usize, 0.0f32);
        for c in &island.crabs {
            match c.state {
                State::Walk => {
                    walk += 1;
                    x += c.p[0];
                    if c.p[1] >= island.road[0] && c.p[1] <= island.road[1] {
                        road += 1;
                    }
                }
                State::Sea => sea += 1,
                _ => {}
            }
        }
        let n = island.crabs.len().max(1) as f32;
        self.walking.set(walk as f32 / n);
        self.on_road.set(road as f32 / walk.max(1) as f32);
        if walk > 0 {
            self.x
                .set((x / walk as f32 / island.w.max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0));
        }
        let showers = island.showers.len() as f32;
        self.rain.set((showers * 0.35).min(1.0));
        self.at_sea.set(sea as f32 / n);
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    pink: [Pink; 2],
    ticks: [(Svf, f32, f32, f32); 12],
    next: usize,
    rain: [Svf; 2],
    surf: [OnePole; 2],
    swell: f32,
    wave: f32,
    lv: [Glide; 5],
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        toy_kit::voice::sine(0.0); // the sine table, built here rather than on the audio thread
        Sound {
            ears,
            noise: Noise::new(0xc4ab),
            pink: [Pink::default(); 2],
            ticks: [(Svf::default(), 0.0, 3000.0, 0.0); 12],
            next: 0,
            rain: [Svf::default(); 2],
            surf: [OnePole::default(); 2],
            swell: 0.0,
            wave: 0.0,
            lv: [Glide::default(); 5],
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let e = &self.ears;
        let target = [
            e.walking.get(),
            e.on_road.get(),
            e.x.get(),
            e.rain.get(),
            (e.at_sea.get() * 8.0).min(1.0),
        ];
        let g = Glide::rate(0.2, sr);
        for frame in out.chunks_mut(channels) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [walking, road, x, rain, sea] = self.lv.map(|l| l.v);
            // legs on the ground: ticks, as many as are walking
            if self.noise.uniform() < walking * 900.0 / sr {
                let hard = self.noise.uniform() < road;
                let t = &mut self.ticks[self.next];
                t.1 = 0.2 + 0.5 * self.noise.uniform();
                t.2 = if hard { 4500.0 } else { 2200.0 } * (0.8 + 0.4 * self.noise.uniform());
                t.3 = (x + (self.noise.uniform() - 0.5) * 0.9).clamp(-1.0, 1.0);
                self.next = (self.next + 1) % self.ticks.len();
            }
            let (mut l, mut r) = (0.0, 0.0);
            for (f, amp, hz, p) in self.ticks.iter_mut() {
                if *amp > 1e-4 {
                    let y = f.tick(self.noise.white() * *amp, *hz, 0.5, sr).band;
                    *amp *= 1.0 - 900.0 / sr;
                    let (gl, gr) = pan(*p);
                    l += y * gl * 0.5;
                    r += y * gr * 0.5;
                } else {
                    *amp = 0.0;
                }
            }
            // rain on the leaves, each ear its own
            for (ch, out) in [&mut l, &mut r].into_iter().enumerate() {
                let p = self.pink[ch].tick(self.noise.white());
                *out += self.rain[ch].tick(p, 5000.0f32.min(sr * 0.1), 1.2, sr).band * rain * 0.35;
                // the surf: low noise that swells and draws back
                let s = self.surf[ch].low(p, 400.0, sr);
                *out += s * sea * (0.4 + 0.6 * self.swell) * 0.9;
            }
            // a wave breaking every eight seconds or so
            self.wave = (self.wave + 1.0 / (8.0 * sr)).fract();
            self.swell = (0.5 + 0.5 * toy_kit::voice::sine(self.wave)).powi(3);
            put(frame, soft(l * 2.0), soft(r * 2.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_in_the_rain_to_the_sea_sounds_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.walking.set(0.6);
        ears.on_road.set(0.3);
        ears.rain.set(0.7);
        ears.at_sea.set(0.1);
        let mut s = Sound::new(ears);
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.02));
    }
}
