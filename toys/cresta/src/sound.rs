//! The Cresta Run's sound, as a Swiss radio man's "sound illustration" for a sand film (Bernard Pichon's,
//! for the Ansorges' first films): the run's own noises, made and put on tape. Here they are made live
//! from the ride and go through a tape stage as a Nagra of the period's would put them down (Kudelski's
//! portable recorder, made at Cheseaux-sur-Lausanne): its wow and flutter, its soft saturation, its hiss.
//!
//! The runners' knives on the ice, a hiss whose pitch rises with the speed and a steel ring in it; the
//! ice rumbling under the rider's face; the air, louder as the square of the speed; the rakes' scratch and
//! crackle; a thud where the toboggan strikes a bank's lip, a clack when it lands after a leap; footsteps
//! in the snow and the dive onto the toboggan at Top; the whoosh out over Shuttlecock and the crump into
//! the hay. At the board, the brush's swish on the glass as the time is written, a struck glass for each
//! figure, a wood knock for a shuttlecock.

use std::sync::Arc;
use toy_kit::voice::{fall, pan, put, rest, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

/// What the sound hears from the ride and the board.
#[derive(Default)]
pub struct Ears {
    /// speed (m/s), the rakes (0..1), the bank's slope under the toboggan (radians), in the air (0/1),
    /// the lean (-1..1), the brush writing on the board (0/1)
    pub speed: Ear,
    pub rake: Ear,
    pub wall: Ear,
    pub air: Ear,
    pub lean: Ear,
    pub brush: Ear,
    /// what struck since the sound last listened: a lip (how hard), a landing, the flight out, the hay,
    /// a footstep, the dive, a figure written (its value + 1), a shuttlecock
    pub bang: Ear,
    pub landed: Ear,
    pub out: Ear,
    pub hay: Ear,
    pub step: Ear,
    pub dive: Ear,
    pub figure: Ear,
    pub knock: Ear,
}

/// The glass's notes for the figures 0 to 9: a pentatonic scale on A (Hz).
const GLASS: [f32; 10] = [
    440.0, 495.0, 556.9, 660.0, 742.5, 880.0, 990.0, 1113.8, 1320.0, 1485.0,
];
/// The tape's delay line for wow and flutter (samples, at most).
const TAPE: usize = 4096;

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    pink2: Pink,
    hiss: Svf,
    sing: Svf,
    rumble: OnePole,
    rumble2: OnePole,
    wind: Svf,
    rake: Svf,
    crackle: Svf,
    thud: Strike,
    thud_amp: f32,
    thud_ph: f32,
    clack: Strike,
    clack_f: Svf,
    whoosh: Strike,
    whoosh_f: Svf,
    crump: Strike,
    crump_f: OnePole,
    rustle: Strike,
    rustle_f: Svf,
    foot: Strike,
    foot_f: Svf,
    glass: [Strike; 2],
    glass_hz: [f32; 2],
    glass_ph: [[f32; 2]; 2],
    next_glass: usize,
    knock: Strike,
    knock_f: Svf,
    swish: Svf,
    lv: [Glide; 6],
    /// the tape: a delay line read a little late, wavering
    tape: Vec<f32>,
    w: usize,
    wow: f32,
    flutter: f32,
    hf: [OnePole; 2],
    /// the output's last sample in and out, to keep its centre at zero
    dc: [[f32; 2]; 2],
    gust: f32,
    rate: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            noise: Noise::new(0xC2E5),
            pink: Pink::default(),
            pink2: Pink::default(),
            hiss: Svf::default(),
            sing: Svf::default(),
            rumble: OnePole::default(),
            rumble2: OnePole::default(),
            wind: Svf::default(),
            rake: Svf::default(),
            crackle: Svf::default(),
            thud: Strike::default(),
            thud_amp: 0.0,
            thud_ph: 0.0,
            clack: Strike::default(),
            clack_f: Svf::default(),
            whoosh: Strike::default(),
            whoosh_f: Svf::default(),
            crump: Strike::default(),
            crump_f: OnePole::default(),
            rustle: Strike::default(),
            rustle_f: Svf::default(),
            foot: Strike::default(),
            foot_f: Svf::default(),
            glass: [Strike::default(); 2],
            glass_hz: [440.0; 2],
            glass_ph: [[0.0; 2]; 2],
            next_glass: 0,
            knock: Strike::default(),
            knock_f: Svf::default(),
            swish: Svf::default(),
            lv: [Glide::default(); 6],
            tape: vec![0.0; TAPE],
            w: 0,
            wow: 0.0,
            flutter: 0.0,
            hf: [OnePole::default(); 2],
            dc: [[0.0; 2]; 2],
            gust: 0.0,
            rate: 48_000.0,
        }
    }

    /// The strikes the ride and the board asked for since the last block.
    fn listen(&mut self) {
        let e = &self.ears;
        let bang = e.bang.take();
        if bang > 0.0 {
            self.thud.start(0.002, 0.35);
            self.thud_amp = (bang * 0.35).min(1.0);
        }
        if e.landed.take() > 0.0 {
            self.clack.start(0.001, 0.12);
        }
        if e.out.take() > 0.0 {
            self.whoosh.start(0.15, 1.1);
        }
        if e.hay.take() > 0.0 {
            self.crump.start(0.004, 0.6);
            self.rustle.start(0.02, 1.4);
        }
        if e.step.take() > 0.0 {
            self.foot.start(0.003, 0.14);
        }
        if e.dive.take() > 0.0 {
            self.clack.start(0.001, 0.2);
            self.thud.start(0.002, 0.2);
            self.thud_amp = 0.5;
        }
        let fig = e.figure.take();
        if fig > 0.0 {
            let i = self.next_glass;
            self.next_glass = (i + 1) % 2;
            self.glass_hz[i] = GLASS[((fig - 1.0) as usize).min(9)];
            self.glass[i].start(0.002, 1.6);
        }
        if e.knock.take() > 0.0 {
            self.knock.start(0.001, 0.18);
        }
    }

    /// One sample of the ride: the knives, the ice, the air, the rakes (mono, and the lean's pan).
    fn ride(&mut self, sr: f32) -> (f32, f32) {
        let [speed, rake, wall, air, lean, _] = self.lv.map(|l| l.v);
        let v = (speed / 32.0).clamp(0.0, 1.4);
        let on = 1.0 - air;
        let white = self.noise.white();
        let hz = (700.0 + 95.0 * speed) * (1.0 + 0.45 * wall);
        let hiss = self.hiss.tick(white, hz, 0.9, sr).band * v.powf(1.2) * 0.5 * on;
        let sing = self.sing.tick(white, 2650.0 + 30.0 * speed, 0.03, sr).band * v * 0.05 * on;
        let p = self.pink.tick(white);
        let rum = self.rumble.low(p, 70.0 + 4.0 * speed, sr);
        let rum = self.rumble2.low(rum, 160.0, sr) * v * (1.3 + wall) * on * 2.2;
        self.gust = rest(self.gust + (self.noise.uniform() - 0.5) * 0.002 - self.gust * 0.0002);
        let p2 = self.pink2.tick(self.noise.white());
        let wind = self.wind.tick(p2, 240.0 + 22.0 * speed, 1.1, sr).band
            * v
            * v
            * (0.55 + self.gust.clamp(-0.3, 0.3))
            * 0.9;
        // the rakes: a harsh scratch, and the crackle of ice chips
        let scratch = self.rake.tick(white, 3400.0, 0.7, sr).high * rake * v.min(1.0) * 0.5;
        let chip = if self.noise.uniform() < 0.004 * rake * v {
            1.0
        } else {
            0.0
        };
        let crack = self.crackle.tick(chip, 2200.0, 0.2, sr).band * 1.6;
        let mono = hiss + sing + rum + scratch + crack;
        let (l, r) = pan(lean * 0.5);
        (mono * l + wind, mono * r + wind)
    }

    /// One sample of what strikes: the lip, the landing, the flight and the hay, the steps, the board.
    fn struck(&mut self, sr: f32) -> f32 {
        let white = self.noise.white();
        let t = self.thud.tick(sr);
        self.thud_ph = (self.thud_ph + (62.0 + 40.0 * fall(self.thud.age(), 0.04)) / sr).fract();
        let thud =
            t * self.thud_amp * ((self.thud_ph * std::f32::consts::TAU).sin() * 0.9 + white * 0.2);
        let c = self.clack.tick(sr);
        let clack = self.clack_f.tick(white, 1300.0, 0.35, sr).band * c * 1.4;
        let w = self.whoosh.tick(sr);
        let whoosh = self.whoosh_f.tick(white, 300.0 + 900.0 * w, 0.8, sr).band * w * 0.6;
        let cr = self.crump.tick(sr);
        let crump = self.crump_f.low(white, 500.0, sr) * cr * 1.4;
        let ru = self.rustle.tick(sr);
        let dry = if self.noise.uniform() < 0.02 * ru {
            white * 4.0
        } else {
            0.0
        };
        let rustle = self
            .rustle_f
            .tick(dry + white * 0.15 * ru, 2400.0, 0.6, sr)
            .band
            * ru
            * 0.7;
        let f = self.foot.tick(sr);
        let grit = if self.noise.uniform() < 0.15 {
            white * 3.0
        } else {
            white * 0.3
        };
        let foot = self.foot_f.tick(grit, 1700.0, 0.7, sr).band * f * 0.7;
        let mut glass = 0.0;
        for i in 0..2 {
            let g = self.glass[i].tick(sr);
            if g > 0.0 {
                let h = self.glass_hz[i];
                self.glass_ph[i][0] = (self.glass_ph[i][0] + h / sr).fract();
                self.glass_ph[i][1] = (self.glass_ph[i][1] + h * 2.76 / sr).fract();
                glass += g
                    * ((self.glass_ph[i][0] * std::f32::consts::TAU).sin() * 0.16
                        + (self.glass_ph[i][1] * std::f32::consts::TAU).sin() * 0.05 * g);
            }
        }
        let k = self.knock.tick(sr);
        let knock = self.knock_f.tick(white, 1450.0, 0.08, sr).band * k * 0.8;
        let brush = self.lv[5].v;
        let swish = self.swish.tick(white, 2800.0, 1.2, sr).band * brush * 0.08;
        thud + clack + whoosh + crump + rustle + foot + glass + knock + swish
    }

    /// The tape: wow (a slow waver) and flutter (a fast one) by reading the line a little late, the
    /// head's soft saturation, the top rolled off, its hiss.
    fn tape(&mut self, x: [f32; 2], sr: f32) -> [f32; 2] {
        let n = self.tape.len() / 2;
        self.wow = (self.wow + 0.55 / sr).fract();
        self.flutter = (self.flutter + 7.5 / sr).fract();
        let lag = sr
            * (0.004
                + 0.0009 * (self.wow * std::f32::consts::TAU).sin()
                + 0.00012 * (self.flutter * std::f32::consts::TAU).sin());
        let w = self.w;
        self.tape[2 * w] = x[0];
        self.tape[2 * w + 1] = x[1];
        self.w = (w + 1) % n;
        let pos = (w as f32 - lag).rem_euclid(n as f32);
        let i0 = (pos as usize).min(n - 1);
        let i1 = (i0 + 1) % n;
        let f = pos - pos.floor();
        let hiss = self.noise.white() * 0.0015;
        let mut out = [0.0; 2];
        for (c, o) in out.iter_mut().enumerate() {
            let y = self.tape[2 * i0 + c] * (1.0 - f) + self.tape[2 * i1 + c] * f;
            let y = self.hf[c].low(soft(y * 1.6) / 1.6, 12_000.0, sr);
            *o = y + hiss;
        }
        out
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        let n = ((self.rate * 0.012) as usize).clamp(64, TAPE);
        self.tape = vec![0.0; n * 2];
        self.w = 0;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if self.tape.len() < 4 || (sr - self.rate).abs() > 1.0 {
            // (prepare comes first on every platform; this keeps a stray block in bounds)
            self.rate = sr;
        }
        self.listen();
        let e = &self.ears;
        let target = [
            e.speed.get(),
            e.rake.get(),
            e.wall.get(),
            e.air.get(),
            e.lean.get(),
            e.brush.get(),
        ];
        let g = Glide::rate(0.03, sr);
        for frame in out.chunks_mut(channels.max(1)) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let (l, r) = self.ride(sr);
            let s = self.struck(sr);
            let y = self.tape([l + s, r + s], sr);
            let mut o = [0.0; 2];
            for c in 0..2 {
                // a gentle high-pass at about 5 Hz: the rumble's drift kept off the centre
                let v = rest(y[c] - self.dc[c][0] + 0.9993 * self.dc[c][1]);
                self.dc[c] = [y[c], v];
                o[c] = soft(v * 1.3);
            }
            put(frame, o[0], o[1]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fast_ride_with_its_strikes_sounds_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.speed.set(30.0);
        ears.rake.set(0.6);
        ears.bang.add(2.0);
        ears.figure.add(5.0);
        ears.hay.add(1.0);
        let mut s = Sound::new(ears);
        s.prepare(48_000.0);
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.05));
    }
}
