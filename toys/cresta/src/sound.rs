//! The Cresta Run's sound, as a Swiss radio man's "sound illustration" for a sand film (Bernard Pichon's,
//! for the Ansorges' first films): the run's own noises, made and put on tape. Here they are made live
//! from the ride and go through a tape stage as a Nagra of the period's would put them down (Kudelski's
//! portable recorder, made at Cheseaux-sur-Lausanne): its wow and flutter, its soft saturation, its hiss.
//!
//! The runners' knives on the ice, a hiss whose pitch and loudness rise with the speed; the ice rumbling
//! under the rider's face, harder up a bank; the air, louder as the square of the speed, and cut by each
//! pole at the lips as it flicks past; the rakes' scratch and crackle; a finger coming down, the steel
//! carving across the ice toward its side; a thud where the toboggan strikes a bank's lip, a clack when
//! it lands after a leap; footsteps in the snow and the dive onto the toboggan at the start; the whoosh
//! out over Shuttlecock and the crump into the hay. The watchers (`crowd.rs`): their murmur where they stand, their call when a rider comes into
//! Shuttlecock too fast, their clapping for a faller who waves and at the finish. At the board, the brush's
//! swish on the glass as the time is written, a struck glass for each figure, a chord of them for the
//! board's best, a wood knock for a shuttlecock.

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
    /// a crowd near (0..1), the watchers calling out (0..1), clapping (0..1)
    pub crowd: Ear,
    pub warn: Ear,
    pub cheer: Ear,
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
    /// a pole passed (how fast, 0..1), the board's best (a chord)
    pub pass: Ear,
    pub chord: Ear,
    /// a finger came down: the knives carve (how hard) toward its side (-1..1)
    pub carve: Ear,
    pub carve_side: Ear,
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
    hiss2: Svf,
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
    lv: [Glide; 9],
    crowd: crate::crowd::Crowd,
    pass: Strike,
    pass_amp: f32,
    pass_f: [Svf; 2],
    chord: [Strike; 3],
    chord_ph: [f32; 3],
    carve: Strike,
    carve_amp: f32,
    carve_side: f32,
    carve_f: Svf,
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
            hiss2: Svf::default(),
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
            lv: [Glide::default(); 9],
            crowd: crate::crowd::Crowd::new(),
            pass: Strike::default(),
            pass_amp: 0.0,
            pass_f: [Svf::default(), Svf::default()],
            chord: [Strike::default(); 3],
            chord_ph: [0.0; 3],
            carve: Strike::default(),
            carve_amp: 0.0,
            carve_side: 0.0,
            carve_f: Svf::default(),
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
        let pass = e.pass.take();
        if pass > 0.0 {
            self.pass.start(0.004, 0.07);
            self.pass_amp = pass.min(1.3);
        }
        let carve = e.carve.take();
        if carve > 0.0 {
            self.carve.start(0.006, 0.28);
            self.carve_amp = carve.min(1.0);
            self.carve_side = e.carve_side.get().clamp(-1.0, 1.0);
        }
        if e.chord.take() > 0.0 {
            for (i, c) in self.chord.iter_mut().enumerate() {
                c.start(0.003 + 0.04 * i as f32, 2.4);
            }
        }
    }

    /// One sample of the ride: the knives, the ice, the air, the rakes (mono, and the lean's pan).
    fn ride(&mut self, sr: f32) -> (f32, f32) {
        let [speed, rake, wall, air, lean, ..] = self.lv.map(|l| l.v);
        let v = (speed / 32.0).clamp(0.0, 1.4);
        let on = 1.0 - air;
        let white = self.noise.white();
        // the knives: a hiss that climbs with the speed, and a higher edge to it at the fastest
        let hz = (480.0 + 120.0 * speed) * (1.0 + 0.45 * wall);
        let hiss = self.hiss.tick(white, hz, 0.8, sr).band * v * v * 0.75 * on;
        let edge = self.hiss2.tick(white, hz * 2.1, 1.4, sr).band * (v * v * v) * 0.22 * on;
        let p = self.pink.tick(white);
        let rum = self.rumble.low(p, 70.0 + 4.0 * speed, sr);
        let rum = self.rumble2.low(rum, 160.0, sr) * v * (1.0 + 3.0 * wall) * on * 2.2;
        self.gust = rest(self.gust + (self.noise.uniform() - 0.5) * 0.002 - self.gust * 0.0002);
        let p2 = self.pink2.tick(self.noise.white());
        let wind = self.wind.tick(p2, 240.0 + 22.0 * speed, 1.1, sr).band
            * v
            * v
            * (0.55 + self.gust.clamp(-0.3, 0.3))
            * 1.1;
        // the rakes: a harsh scratch, and the crackle of ice chips
        let scratch = self.rake.tick(white, 3400.0, 0.7, sr).high * rake * v.min(1.0) * 0.5;
        let chip = if self.noise.uniform() < 0.004 * rake * v {
            1.0
        } else {
            0.0
        };
        let crack = self.crackle.tick(chip, 2200.0, 0.2, sr).band * 1.6;
        let mono = hiss + edge + rum + scratch + crack;
        // a finger down: the steel carving across the ice, a scrape that falls in pitch, from its side
        let cv = self.carve.tick(sr);
        let carve = if cv > 0.0 {
            let hz = 1800.0 + 2600.0 * cv;
            self.carve_f.tick(white, hz, 1.1, sr).band * cv * self.carve_amp * 0.55
        } else {
            0.0
        };
        let (cl, cr) = pan(self.carve_side * 0.7);
        let (l, r) = pan(lean * 0.5);
        // a pole flicking past: the air it cuts, a little apart on each side
        let ps = self.pass.tick(sr) * self.pass_amp;
        let w2 = self.noise.white();
        let pl = self.pass_f[0].tick(white, 1500.0, 0.9, sr).band * ps * 0.5;
        let pr = self.pass_f[1].tick(w2, 1700.0, 0.9, sr).band * ps * 0.5;
        (
            mono * l + wind + pl + carve * cl,
            mono * r + wind + pr + carve * cr,
        )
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
        let whoosh = self.whoosh_f.tick(white, 300.0 + 1100.0 * w, 0.8, sr).band * w * 1.1;
        let cr = self.crump.tick(sr);
        let crump = self.crump_f.low(white, 380.0, sr) * cr * 2.6;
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
        // the best's chord: three glasses, A, E and the A above
        let mut chord = 0.0;
        for (i, hz) in [440.0f32, 660.0, 880.0].iter().enumerate() {
            let g = self.chord[i].tick(sr);
            if g > 0.0 {
                self.chord_ph[i] = (self.chord_ph[i] + hz / sr).fract();
                chord += g * (self.chord_ph[i] * std::f32::consts::TAU).sin() * 0.1;
            }
        }
        thud + clack + whoosh + crump + rustle + foot + glass + knock + swish + chord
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
            e.crowd.get(),
            e.warn.get(),
            e.cheer.get(),
        ];
        let g = Glide::rate(0.03, sr);
        for frame in out.chunks_mut(channels.max(1)) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let (l, r) = self.ride(sr);
            let s = self.struck(sr);
            let [near, warn, cheer] = [self.lv[6].v, self.lv[7].v, self.lv[8].v];
            let (cl, cr) = self.crowd.tick(&mut self.noise, near, warn, cheer, sr);
            let y = self.tape([l + s + cl, r + s + cr], sr);
            let mut o = [0.0; 2];
            for c in 0..2 {
                // a gentle high-pass at about 5 Hz: the rumble's drift kept off the centre
                let v = rest(y[c] - self.dc[c][0] + 0.9993 * self.dc[c][1]);
                self.dc[c] = [y[c], v];
                o[c] = soft(v * 1.08);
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
        ears.crowd.set(1.0);
        ears.warn.set(1.0);
        ears.cheer.set(1.0);
        ears.pass.add(1.0);
        ears.chord.add(1.0);
        ears.carve.add(1.0);
        ears.carve_side.set(-1.0);
        let mut s = Sound::new(ears);
        s.prepare(48_000.0);
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.05));
    }
}
