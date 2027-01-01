//! The sound: a percussionist's score in the manner of the film's (its music was a Lima percussionist's),
//! played live from the relay, with the road's own instruments in it. Each footfall of your runner is a
//! stroke on a small hand drum (tinya), a friend's on a deeper drum, the road's runners' a knock of wood;
//! his breath is heard as he tires; the conch (pututu) sounds its one deep note with its first overtone
//! (Chavín's shell horns sound between about 272 and 340 Hz, and near-unison horns beat against each
//! other), each runner's conch its own pitch in that range; the words passed on are a short phrase on a
//! notched flute (quena), a note for each cord, a changed word a note gone sour; the rope bridge creaks
//! as it swings; the wind on the passes. Everything the simulation says comes through `Ears`.

use std::sync::Arc;
use toy_kit::voice::{fall, pan, put, rest, sine, soft, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// Each conch's pitch (Hz), by tunic (seat mod 4), and the road's own runners' last.
pub const CONCH_HZ: [f32; 5] = [291.0, 297.0, 304.0, 312.0, 283.0];
/// The quena's scale (a pentatonic on A).
const SCALE: [f32; 5] = [440.0, 523.25, 587.33, 659.25, 783.99];
const NOTE_S: f32 = 0.2;
/// Most conchs at once.
const HORNS: usize = 5;

/// What the relay tells the sound.
#[derive(Default)]
pub struct Ears {
    /// Footfalls: yours, a friend's, the road's runners'.
    pub step_me: Ear,
    pub step_friend: Ear,
    pub step_road: Ear,
    /// Conchs blown, each by its pitch (`CONCH_HZ`'s index): a count to take; a long one (the arrival) adds 2.
    pub conch: [Ear; HORNS],
    /// A greeting (a friend came: rising) or a farewell (falling), by pitch index; +1 came, -1 went.
    pub hail: [Ear; HORNS],
    /// Your runner's tiredness (0..1) while running.
    pub tired: Ear,
    /// The words given: start the phrase; which cords were changed (bits); its notes (knots, packed).
    pub phrase: Ear,
    pub wrong: Ear,
    pub notes: Ear,
    /// The bridge's swing under the giver (0..1), and a stumble.
    pub sway: Ear,
    pub stumble: Ear,
    /// The wind (0..1): the high pages blow harder.
    pub wind: Ear,
    /// A cord tangled (a word changed): the cord pulled into its knot, and a sour fall on the flute.
    pub knot: Ear,
    /// The arrival: whole and by day (2), one of them (1), neither (0.5).
    pub arrive: Ear,
}

#[derive(Default, Clone, Copy)]
struct Drum {
    t: f32,
    hz: f32,
    amp: f32,
    phase: f32,
}

impl Drum {
    fn hit(&mut self, hz: f32, amp: f32) {
        *self = Drum {
            t: 0.0,
            hz,
            amp,
            phase: 0.0,
        };
    }
    fn tick(&mut self, sr: f32, noise: f32) -> f32 {
        if self.amp <= 0.0 {
            return 0.0;
        }
        // the skin's pitch drops as it settles; a slap of noise at the stroke
        let hz = self.hz * (1.0 + 0.6 * fall(self.t, 0.012));
        self.phase = (self.phase + hz / sr).fract();
        let body = sine(self.phase) * fall(self.t, 0.09);
        let slap = noise * fall(self.t, 0.006) * 0.5;
        self.t += 1.0 / sr;
        if self.t > 0.8 {
            self.amp = 0.0;
        }
        (body + slap) * self.amp
    }
}

#[derive(Default, Clone, Copy)]
struct Horn {
    t: f32,
    long: f32,
    /// Rising (a greeting) or falling (going) by this many semitones over the note.
    bend: f32,
    phase: f32,
    air: Svf,
}

impl Horn {
    fn blow(&mut self, long: f32, bend: f32) {
        self.t = 0.0;
        self.long = long;
        self.bend = bend;
    }
    fn tick(&mut self, hz: f32, sr: f32, noise: f32) -> f32 {
        if self.long <= 0.0 {
            return 0.0;
        }
        let a = (self.t / 0.08).min(1.0) * (1.0 - ((self.t - self.long) / 0.18).clamp(0.0, 1.0));
        // the lips bring the note up into tune, then it holds
        let scoop = -0.6 * fall(self.t, 0.05);
        let bend = self.bend * (self.t / self.long).min(1.0);
        let f = hz * 2f32.powf((scoop + bend) / 12.0);
        self.phase = (self.phase + f / sr).fract();
        let tone = sine(self.phase) + 0.38 * sine(self.phase * 2.0) + 0.12 * sine(self.phase * 3.0);
        let air = self.air.tick(noise, f * 2.0, 0.3, sr).band * 0.6;
        self.t += 1.0 / sr;
        if self.t > self.long + 0.25 {
            self.long = 0.0;
        }
        (tone * 0.8 + air) * a
    }
}

#[derive(Default, Clone, Copy)]
struct Quena {
    t: f32,
    on: bool,
    notes: [u8; 5],
    wrong: u8,
    reps: u8,
    phase: f32,
    air: Svf,
}

impl Quena {
    fn tick(&mut self, sr: f32, noise: f32) -> f32 {
        if !self.on {
            return 0.0;
        }
        let n = (self.t / NOTE_S) as usize;
        let total = 5 * self.reps as usize;
        if n >= total {
            self.on = false;
            return 0.0;
        }
        let i = n % 5;
        let local = self.t - n as f32 * NOTE_S;
        let mut hz = SCALE[(self.notes[i] as usize) % 5];
        if self.wrong & (1 << i) != 0 {
            // a changed word: the note slips sour, a little under its neighbour
            hz *= 0.94 + 0.02 * ((self.t * 7.0).sin());
        }
        let vib = 1.0 + 0.004 * (self.t * 31.0).sin();
        self.phase = (self.phase + hz * vib / sr).fract();
        let env = (local / 0.02).min(1.0)
            * (1.0 - ((local - NOTE_S * 0.8) / (NOTE_S * 0.2)).clamp(0.0, 1.0));
        let tone = sine(self.phase) + 0.12 * sine(self.phase * 2.0);
        let air = self.air.tick(noise, hz * 1.5, 0.6, sr).band;
        self.t += 1.0 / sr;
        (tone * 0.7 + air * 0.25) * env
    }
}

/// The synth, on the audio thread: every voice fixed in size, nothing allocated.
pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    steps: [Drum; 3],
    horns: [Horn; HORNS],
    quena: Quena,
    breath: Glide,
    breath_t: f32,
    breath_f: Svf,
    wind: Glide,
    wind_f: OnePole,
    creak: Svf,
    sway: Glide,
    creak_t: f32,
    stumble: f32,
    roll: f32,
    roll_t: f32,
    hum: OnePole,
    knot_t: f32,
    knot_f: Svf,
    knot_phase: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        // (the sine's table built here, off the audio thread)
        let _ = sine(0.25);
        Sound {
            ears,
            noise: Noise::new(0x5eed),
            pink: Pink::default(),
            steps: [Drum::default(); 3],
            horns: [Horn::default(); HORNS],
            quena: Quena::default(),
            breath: Glide::default(),
            breath_t: 0.0,
            breath_f: Svf::default(),
            wind: Glide::default(),
            wind_f: OnePole::default(),
            creak: Svf::default(),
            sway: Glide::default(),
            creak_t: 0.0,
            stumble: 9.0,
            roll: 0.0,
            roll_t: 9.0,
            hum: OnePole::default(),
            knot_t: 9.0,
            knot_f: Svf::default(),
            knot_phase: 0.0,
        }
    }

    /// What the relay said since the last block.
    fn listen(&mut self) {
        let e = &self.ears;
        if e.step_me.take() > 0.0 {
            self.steps[0].hit(196.0, 0.55);
        }
        if e.step_friend.take() > 0.0 {
            self.steps[1].hit(98.0, 0.6);
        }
        if e.step_road.take() > 0.0 {
            self.steps[2].hit(620.0, 0.16);
        }
        for i in 0..HORNS {
            let c = e.conch[i].take();
            if c > 0.0 {
                self.horns[i].blow(if c >= 2.0 { 2.2 } else { 0.75 }, 0.0);
            }
            let h = e.hail[i].take();
            if h != 0.0 {
                self.horns[i].blow(0.55, if h > 0.0 { 3.0 } else { -4.0 });
            }
        }
        if e.phrase.take() > 0.0 {
            let packed = e.notes.get().max(0.0) as u32;
            let mut notes = [0u8; 5];
            for (i, n) in notes.iter_mut().enumerate() {
                *n = ((packed >> (3 * i)) & 7) as u8;
            }
            self.quena = Quena {
                notes,
                wrong: e.wrong.get().max(0.0) as u8,
                reps: 2,
                on: true,
                ..Quena::default()
            };
        }
        if e.stumble.take() > 0.0 {
            self.stumble = 0.0;
        }
        if e.knot.take() > 0.0 {
            self.knot_t = 0.0;
        }
        let a = e.arrive.take();
        if a > 0.0 {
            self.roll = a.min(2.0);
            self.roll_t = 0.0;
        }
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        let w = self.noise.white();
        let p = self.pink.tick(w);
        let mut l = 0.0;
        let mut r = 0.0;
        let mut add = |x: f32, at: f32| {
            let (gl, gr) = pan(at);
            l += x * gl;
            r += x * gr;
        };
        add(self.steps[0].tick(sr, w), -0.1);
        add(self.steps[1].tick(sr, w) * 0.9, 0.35);
        add(self.steps[2].tick(sr, w), 0.2);
        for i in 0..HORNS {
            let x = self.horns[i].tick(CONCH_HZ[i], sr, w) * 0.42;
            add(x, -0.5 + i as f32 * 0.25);
        }
        add(self.quena.tick(sr, w) * 0.3, 0.1);
        // breath: in and out, faster and rougher as he tires
        let tired = self
            .breath
            .to(self.ears.tired.get().clamp(0.0, 1.0), 0.0005);
        self.breath_t = (self.breath_t + (1.4 + 2.2 * tired) / sr).fract();
        let cycle = (self.breath_t * std::f32::consts::TAU).sin().abs();
        let br = self.breath_f.tick(p, 900.0 + 700.0 * cycle, 1.2, sr).band;
        add(br * tired * tired * cycle * 1.6, -0.05);
        // the wind
        let wind = self.wind.to(self.ears.wind.get().clamp(0.0, 1.0), 0.00005);
        let gust = 0.6 + 0.4 * (self.breath_t * 0.7).sin();
        add(self.wind_f.low(p, 400.0, sr) * wind * gust * 0.5, 0.0);
        // the bridge's ropes creak as it swings
        let sway = self.sway.to(self.ears.sway.get().clamp(0.0, 1.5), 0.001);
        self.creak_t = (self.creak_t + 1.8 / sr).fract();
        let pulse = fall(self.creak_t, 0.04);
        let cr = self.creak.tick(w, 1300.0 + 400.0 * sway, 0.08, sr).band;
        add(cr * pulse * sway * 0.18, 0.3);
        if self.stumble < 0.5 {
            let s = fall(self.stumble, 0.12);
            add(self.creak.tick(w, 700.0, 0.05, sr).band * s * 0.3, 0.3);
            self.stumble += 1.0 / sr;
        }
        if self.knot_t < 1.4 {
            let k = self.knot(w, sr);
            add(k, 0.15);
        }
        // the arrival: a roll on the big drum under the conchs
        if self.roll_t < 6.5 {
            let env = (self.roll_t / 0.3).min(1.0) * (1.0 - (self.roll_t / 6.5)).max(0.0).sqrt();
            let beat = fall((self.roll_t * 11.0).fract() / 11.0, 0.02);
            let hum = self.hum.low(w, 160.0, sr) * 4.0;
            add(hum * beat * env * 0.4 * self.roll, 0.0);
            self.roll_t += 1.0 / sr;
        }
        (rest(l), rest(r))
    }
}

impl Sound {
    /// The cord pulled into its tangle: three rasping tugs of fibre, a knock of the knot drawing tight,
    /// and the flute's note sliding sour beneath it.
    fn knot(&mut self, w: f32, sr: f32) -> f32 {
        let t = self.knot_t;
        self.knot_t += 1.0 / sr;
        let tug = (t / 0.17).floor();
        let local = t - tug * 0.17;
        let rasp = if tug < 3.0 {
            let env = (local / 0.01).min(1.0) * fall(local, 0.05);
            self.knot_f.tick(w, 1900.0 - tug * 250.0, 0.25, sr).band * env * 1.4
        } else {
            0.0
        };
        let knock = if (0.5..0.62).contains(&t) {
            sine((t - 0.5) * 140.0) * fall(t - 0.5, 0.03) * 0.6
        } else {
            0.0
        };
        // the note falls a semitone and a half, wavering, and dies away
        let hz =
            587.33 * 2f32.powf(-1.5 * (t / 1.0).min(1.0) / 12.0) * (1.0 + 0.01 * (t * 23.0).sin());
        self.knot_phase = (self.knot_phase + hz / sr).fract();
        let env = (t / 0.05).min(1.0) * (1.0 - (t / 1.4)).max(0.0);
        rasp + knock + sine(self.knot_phase) * env * 0.22
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.listen();
        let sr = rate.max(8000.0) as f32;
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let (l, r) = self.sample(sr);
            put(frame, soft(l * 1.15), soft(r * 1.15));
        }
    }
}
