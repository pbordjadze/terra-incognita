//! The pianist, playing to the picture as cinema pianists did, but from Buganda: on an upright tuned to the
//! amadinda's five equal steps, the two hands interlock as the amadinda's two players do, one striking
//! between the other's strokes (okunaga and okwawula), so together they make one fast, even stream of notes,
//! in parallel octaves where the swarm is thick. Over it the pianist catches what happens: a finger stirring
//! a column, a tremolo (the silent-film "hurry") on that column's note, lower the nearer it is; the basket
//! swept, a run that follows it across the keys; flies caught, soft notes in the bass; a cake pressed, a
//! rolled chord in octaves; a gust, a rumble low down; a new column, a high grace note.
//! The tunes are ours, written in the scale's manner, not transcribed from any amadinda piece.

use crate::piano::Piano;
use crate::sound::Ears;
use std::sync::Arc;
use toy_kit::voice::Noise;

/// The two players' parts, steps of the scale (0 the A below middle C), twelve strokes each: the first
/// plays on the even pulses, the second on the odd, each tune falling the way Kiganda tunes fall.
const FIRST: [i32; 12] = [7, 6, 5, 7, 6, 4, 5, 4, 3, 5, 4, 2];
const SECOND: [i32; 12] = [3, 2, 4, 3, 1, 2, 2, 0, 1, 1, -1, 0];

pub struct Pianist {
    ears: Arc<Ears>,
    noise: Noise,
    /// where in the interlocking stream, and the time to the next stroke
    pulse: u32,
    wait: f32,
    /// the tune moved up or down the scale (a new column, a new place on the keys)
    shift: i32,
    /// the hurry's tremolo: time to its next stroke and which of its two notes
    trem: f32,
    trem_hi: bool,
    /// the sweep's run: the last key it struck
    run: Option<i32>,
    /// the gust's rumble left (s), and its next stroke
    rumble: f32,
    rumble_wait: f32,
    /// the rolled chord's notes still to come, and the time to the next
    roll: [i32; 4],
    roll_n: usize,
    roll_wait: f32,
    /// a catch's notes may come this often at most
    catch_wait: f32,
}

impl Pianist {
    pub fn new(ears: Arc<Ears>) -> Pianist {
        Pianist {
            ears,
            noise: Noise::new(0x6B75),
            pulse: 0,
            wait: 0.2,
            shift: 0,
            trem: 0.0,
            trem_hi: false,
            run: None,
            rumble: 0.0,
            rumble_wait: 0.0,
            roll: [0; 4],
            roll_n: 0,
            roll_wait: 0.0,
            catch_wait: 0.0,
        }
    }

    pub fn think(&mut self, p: &mut Piano, dt: f32) {
        let thick = self.ears.thick.get().clamp(0.0, 1.0);
        p.pedal = thick > 0.6;
        self.stream(p, dt, thick);
        self.hurry(p, dt);
        self.sweep(p);
        self.events(p, dt);
    }

    /// The interlocking stream: faster and louder as the swarm thickens.
    fn stream(&mut self, p: &mut Piano, dt: f32, thick: f32) {
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        let rate = 5.0 + 3.5 * thick;
        self.wait += 1.0 / rate;
        let i = (self.pulse / 2) as usize % 12;
        let first = self.pulse.is_multiple_of(2);
        let key = if first { FIRST[i] } else { SECOND[i] } + self.shift;
        // a player's stroke is never quite even
        let vel = (0.16 + 0.24 * thick) * (0.85 + 0.3 * self.noise.uniform());
        let pan = if first { 0.35 } else { -0.35 };
        p.strike(key, vel, pan);
        if thick > 0.45 && (first || thick > 0.75) {
            // parallel octaves, as the amadinda's players double each other
            p.strike(key + 5, vel * 0.6, pan);
        }
        p.release(key - 1);
        self.pulse = self.pulse.wrapping_add(1);
    }

    /// A finger stirring: a tremolo between the column's note and the next step up.
    fn hurry(&mut self, p: &mut Piano, dt: f32) {
        let stir = self.ears.stir.get();
        if stir < 0.02 {
            return;
        }
        self.trem -= dt;
        if self.trem > 0.0 {
            return;
        }
        self.trem += 1.0 / 13.0;
        let z = self.ears.stir_z.get().max(10.0);
        let base = (12.0 - 2.5 * (z / 30.0).log2()).round() as i32;
        let key = if self.trem_hi { base + 1 } else { base };
        self.trem_hi = !self.trem_hi;
        p.strike(key, 0.3 + 0.6 * stir, self.ears.stir_pan.get());
    }

    /// The basket's run: each step of the keys it crosses struck as it passes.
    fn sweep(&mut self, p: &mut Piano) {
        let s = self.ears.sweep.get();
        if s < 0.02 {
            self.run = None;
            return;
        }
        let pan = self.ears.sweep_pan.get();
        let key = (5.0 + pan * 9.0).round() as i32;
        if self.run != Some(key) {
            p.strike(key, 0.25 + 0.5 * s, pan);
            self.run = Some(key);
        }
    }

    fn events(&mut self, p: &mut Piano, dt: f32) {
        self.catch_wait -= dt;
        let caught = self.ears.caught.take();
        if caught > 0.0 && self.catch_wait <= 0.0 {
            self.catch_wait = 0.09;
            let k = -5 - (self.noise.uniform() * 3.0) as i32;
            p.strike(k, (0.25 + caught * 0.02).min(0.6), -0.2);
        }
        if self.ears.cakes.take() > 0.0 {
            self.roll = [-5, 0, 5, 10];
            self.roll_n = 0;
            self.roll_wait = 0.0;
        }
        if self.roll_n < 4 {
            self.roll_wait -= dt;
            if self.roll_wait <= 0.0 {
                p.strike(self.roll[self.roll_n] + self.shift, 0.7, 0.4);
                self.roll_n += 1;
                self.roll_wait = 0.045;
            }
        }
        if self.ears.touches.take() > 0.0 {
            // a finger comes down: the pianist answers where it is, low on the left, high on the right
            let pan = self.ears.touch_pan.get();
            p.strike((7.0 + pan * 5.0).round() as i32, 0.45, pan);
        }
        if self.ears.gusts.take() > 0.0 {
            self.rumble = 1.6;
        }
        if self.rumble > 0.0 {
            self.rumble -= dt;
            self.rumble_wait -= dt;
            if self.rumble_wait <= 0.0 {
                self.rumble_wait = 1.0 / 16.0;
                let k = if self.noise.uniform() > 0.5 { -10 } else { -9 };
                p.strike(k, 0.35 + 0.5 * (self.rumble / 1.6), 0.0);
            }
        }
        if self.ears.rises.take() > 0.0 {
            let z = self.ears.rise_z.get().max(10.0);
            // the tune moves to the new column's place: farther out, a step up
            self.shift = ((z / 200.0).log2().round() as i32).clamp(-2, 3);
            p.strike(14 + self.shift, 0.22, self.ears.rise_pan.get());
        }
    }
}
