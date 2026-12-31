//! The sound, as a sound-on-disc of 1931 would carry it (Peludópolis was recorded on discs played beside
//! the film, the Vitaphone way: sixteen-inch discs at 33⅓ turns a minute, a band that ends near 4300 Hz):
//! one channel, the needle's hiss and crackle, the turntable's slow wow once a turn and the tick of a
//! scratch each time round. On it, the music of the Norte Chico's bailes chinos, the drums and the
//! flutes of pre-Columbian descent whose sound the chinos call "rajado", torn: two near tones beating,
//! loud and rich in harmonics. Here the bloom plays them:
//!
//! - each flower that opens blows a flute, the two rows of players answering each other a note apart,
//!   so a wave of opening flowers is a procession going by;
//! - the bass drum keeps the step, as loud as the bloom is wide; the rain is a roll on the snare drum,
//!   as hard as it rains, from the first drop under the finger;
//! - the bees hum, beating as the flutes do; the wind is the disc's hiss rising and a low moan.
//!
//! Drawn from noise, pulses and sines here, not recorded.

use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::voice::{rest, settled, sine, Ear, Noise, OnePole, Strike, Svf};
use toy_kit::Synth;

/// What the desert tells the ear (`lib.rs` sets it each frame).
#[derive(Default)]
pub struct Ears {
    /// Flowers opened since the ear last listened (taken), a bee's visits.
    pub opened: Ear,
    pub visits: Ear,
    /// Rain now (0..1, the heaviest cloud's), a rain begun (taken), the wind, bees about, the bloom's
    /// size (open flowers, 0..1).
    pub rain: Ear,
    pub began: Ear,
    pub wind: Ear,
    pub bees: Ear,
    pub bloom: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Disc::new(self.0.clone()))
    }
}

/// The turntable's turns a second (33⅓ a minute).
const TURN_HZ: f32 = 33.333 / 60.0;
/// The two rows' flutes (each chino flute sounds one note; the rows answer each other).
const ROWS: [f32; 2] = [587.3, 659.3];
const FLUTES: usize = 6;

#[derive(Clone, Copy, Default)]
struct Flute {
    env: Strike,
    hz: f32,
    phase: [f32; 2],
    amp: f32,
}

struct Disc {
    ears: Arc<Ears>,
    noise: Noise,
    flutes: [Flute; FLUTES],
    /// Openings heard but not yet blown (they come in on the half-beat), which row is next.
    owed: f32,
    row: usize,
    /// The step: the beat's phase, the bass drum's and the snare's strikes and their drums.
    beat: f32,
    bass: Strike,
    bass_phase: f32,
    snare: Strike,
    snare_f: Svf,
    roll: f32,
    /// Smoothed levels.
    rain: f32,
    wind: f32,
    bees: f32,
    bloom: f32,
    hum: [f32; 3],
    hum_f: Svf,
    breath: Svf,
    moan: Svf,
    /// The disc: the wow's phase, the band's filters, the crackle.
    wow: f32,
    band: [OnePole; 4],
    hp: OnePole,
    tick: f32,
}

impl Disc {
    fn new(ears: Arc<Ears>) -> Disc {
        Disc {
            ears,
            noise: Noise::new(0x1931_0ced),
            flutes: [Flute::default(); FLUTES],
            owed: 0.0,
            row: 0,
            beat: 0.0,
            bass: Strike::default(),
            bass_phase: 0.0,
            snare: Strike::default(),
            snare_f: Svf::default(),
            roll: 0.0,
            rain: 0.0,
            wind: 0.0,
            bees: 0.0,
            bloom: 0.0,
            hum: [0.0; 3],
            hum_f: Svf::default(),
            breath: Svf::default(),
            moan: Svf::default(),
            wow: 0.0,
            band: [OnePole::default(); 4],
            hp: OnePole::default(),
            tick: 0.0,
        }
    }

    /// Takes what the desert said since the last block.
    fn listen(&mut self) {
        let opened = self.ears.opened.take();
        self.owed = (self.owed + opened).min(4.0);
        let visits = self.ears.visits.take();
        if visits > 0.0 && self.owed < 1.0 {
            self.owed += 0.25;
        }
        if self.ears.began.take() > 0.0 {
            // the first drop: a stroke on the snare at once, and the bass drum
            self.snare.start(0.001, 0.25);
            self.bass.start(0.002, 0.6);
        }
    }

    fn blow(&mut self, loud: f32) {
        let k = (0..FLUTES)
            .max_by(|&a, &b| {
                self.flutes[a]
                    .env
                    .age()
                    .total_cmp(&self.flutes[b].env.age())
            })
            .unwrap_or(0);
        let j = self.noise.uniform();
        let f = &mut self.flutes[k];
        f.env.start(0.03, 0.55 + 0.25 * j);
        f.hz = ROWS[self.row] * (1.0 + 0.004 * (j - 0.5));
        f.amp = loud;
        self.row = 1 - self.row;
    }

    /// The step: 96 beats a minute, a bass stroke on each, a flute owed on each half.
    fn step(&mut self, sr: f32) {
        let before = self.beat;
        self.beat = (self.beat + 1.6 * 2.0 / sr).fract();
        if self.beat < before {
            if self.owed >= 1.0 {
                self.owed -= 1.0;
                self.blow(0.55 + 0.4 * self.bloom);
            }
            if self.bloom > 0.02 && self.row == 0 {
                self.bass.start(0.002, 0.5);
            }
        }
        // the rain's roll: strokes as close as it rains hard
        self.roll -= 1.0 / sr;
        if self.rain > 0.05 && self.roll < 0.0 {
            self.snare.start(0.001, 0.08 + 0.1 * self.noise.uniform());
            self.roll = 0.03 + 0.25 * (1.0 - self.rain) * self.noise.uniform();
        }
    }

    /// One sample of the band, before the disc.
    fn play(&mut self, sr: f32, wow: f32) -> f32 {
        let mut x = 0.0;
        for f in &mut self.flutes {
            let e = f.env.tick(sr);
            if e <= 0.0 {
                continue;
            }
            // rajado: two pulses a few cycles a second apart, rich in harmonics
            let beat = 7.0 + 5.0 * e;
            f.phase[0] = (f.phase[0] + f.hz * wow / sr).fract();
            f.phase[1] = (f.phase[1] + (f.hz + beat) * wow / sr).fract();
            let p = |ph: f32| if ph < 0.32 { 1.0 } else { -0.47 };
            x += (p(f.phase[0]) + p(f.phase[1])) * 0.5 * e * f.amp * 0.32;
        }
        let breath = self.noise.white();
        let air = self.breath.tick(breath, 1800.0, 0.6, sr).band;
        let blowing: f32 = self
            .flutes
            .iter()
            .map(|f| if f.env.sounding() { f.amp } else { 0.0 })
            .sum();
        x += air * 0.06 * blowing.min(1.5);
        // the bass drum: a low skin falling in pitch
        let be = self.bass.tick(sr);
        let age = self.bass.age().min(1.0);
        self.bass_phase = (self.bass_phase + (62.0 + 50.0 * (-age * 25.0).exp()) / sr).fract();
        x += sine(self.bass_phase) * be * 0.5;
        // the snare: its rattle of noise through the shell
        let se = self.snare.tick(sr);
        let n = self.noise.white();
        x += self.snare_f.tick(n, 2400.0, 0.9, sr).band
            * se
            * 0.55
            * (0.4 + 0.6 * self.rain.max(0.3));
        // the bees: three hums, beating
        if self.bees > 0.001 {
            let mut hum = 0.0;
            for (k, ph) in self.hum.iter_mut().enumerate() {
                *ph = (*ph + (205.0 + 9.0 * k as f32) * wow / sr).fract();
                hum += 2.0 * *ph - 1.0;
            }
            x += self.hum_f.tick(hum, 900.0, 0.7, sr).low * self.bees * 0.09;
        }
        // the wind's moan
        let m = self
            .moan
            .tick(self.noise.white(), 320.0 + 120.0 * self.wind, 0.25, sr)
            .band;
        x += m * self.wind * 0.05;
        x
    }

    /// The disc: its band, its hiss and crackle, the scratch's tick once a turn.
    fn disc(&mut self, x: f32, sr: f32) -> f32 {
        let lo = self.hp.low(x, 90.0, sr);
        let mut y = x - lo;
        for b in &mut self.band {
            y = b.low(y, 4300.0, sr);
        }
        let n = self.noise.uniform();
        let crackle = if n > 0.9994 {
            (self.noise.white()) * 0.22
        } else {
            0.0
        };
        let hiss = self.noise.white() * (0.004 + 0.01 * self.wind);
        let before = self.tick;
        self.tick = (self.tick + TURN_HZ / sr).fract();
        let scratch = if self.tick < before { 0.12 } else { 0.0 };
        settled(rest(y + crackle + hiss + scratch))
    }
}

impl Synth for Disc {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).max(8000.0);
        let channels = channels.max(1);
        self.listen();
        let rain = self.ears.rain.get().clamp(0.0, 1.0);
        let wind = (self.ears.wind.get().abs() / 3.0).clamp(0.0, 1.0);
        let bees = (self.ears.bees.get() / 8.0).clamp(0.0, 1.0);
        let bloom = self.ears.bloom.get().clamp(0.0, 1.0);
        let k = 1.0 - (-1.0 / (0.08 * sr)).exp();
        for frame in out.chunks_mut(channels) {
            // (each glide comes to rest at zero: one gliding down to nothing sits in subnormals for good)
            self.rain = rest(self.rain + (rain - self.rain) * k);
            self.wind = rest(self.wind + (wind - self.wind) * k);
            self.bees = rest(self.bees + (bees - self.bees) * k);
            self.bloom = rest(self.bloom + (bloom - self.bloom) * k);
            self.wow = (self.wow + TURN_HZ / sr).fract();
            let wow = 1.0 + 0.004 * (self.wow * TAU).sin();
            self.step(sr);
            let x = self.play(sr, wow);
            let y = toy_kit::voice::soft(self.disc(x, sr) * 1.45) * 0.95;
            toy_kit::voice::put(frame, y, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The weather gone to nothing leaves the beds at exactly nothing, never a subnormal number
    /// every sample is then slow with (the listening monkey's seeds 4 and 9 found it stuck).
    #[test]
    fn the_beds_glide_down_to_exactly_nothing() {
        let ears = Arc::new(Ears::default());
        let mut disc = Disc::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 4800];
        for (rain, wind, bees, bloom) in [(1.0, 3.0, 8.0, 1.0), (0.0, 0.0, 0.0, 0.0)] {
            ears.rain.set(rain);
            ears.wind.set(wind);
            ears.bees.set(bees);
            ears.bloom.set(bloom);
            for _ in 0..300 {
                disc.render(&mut buf, 2, 48_000.0);
            }
        }
        for v in [disc.rain, disc.wind, disc.bees, disc.bloom] {
            assert_eq!(v, 0.0, "a bed left at {v:e}");
        }
        assert!(buf.iter().all(|s| s.is_finite()));
    }
}
