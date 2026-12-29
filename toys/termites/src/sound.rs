//! The sound, as an FL tabletop game made its: one pin of a four-bit NEC microcontroller switched high and
//! low by the game's program, into a small speaker in the cabinet (MAME's notes on these games: "1-bit
//! sound"). There is no mixer and no volume: a tone is the pin toggled at a period the program counts out
//! (so every pitch is a whole number of the processor's steps), a click is the pin left high for a moment,
//! a hiss is the pin flipped at random, and two sounds at once take turns at the pin. What sounds here:
//!
//! - the mound's breath: the pin flipped at random as often as the air moves, in slow puffs that come
//!   quicker and fuller with the loop's flow, nearly quiet between, turning over at dusk and dawn;
//! - the soldiers' alarm: a click for every strike of a head on the floor, eleven a second (Hager and
//!   Kirchner measured Macrotermes natalensis soldiers drumming so);
//! - the workers' digging and plugging: a scratch of quick random clicks, and a blip at the touch; a knock
//!   away from the tunnels a low dull tock;
//! - the veld outside: birds at dawn as quick falling chirps, cicadas at noon as a buzz gated in pulses,
//!   crickets at night, and the gusts as bursts of hiss;
//! - a day survived: a small rising tune as the mushrooms come; a garden lost: a long falling slide while
//!   the panel holds still, a silence, then the same notes falling, slowly, as gently.

use std::sync::Arc;
use toy_kit::voice::{rest, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the game tells the sound.
#[derive(Default)]
pub struct Ears {
    /// the loop's flow (signed), the wind, the alarm (0..2), the hour (0..24)
    pub flow: Ear,
    pub wind: Ear,
    pub alarm: Ear,
    pub hour: Ear,
    /// how many tunnels are being worked on now
    pub work: Ear,
    /// events not yet heard: a touch, a day survived, a garden lost, a gust
    pub taps: Ear,
    /// a knock away from the tunnels
    pub knocks: Ear,
    pub won: Ear,
    pub lost: Ear,
    pub gust: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Pin::new(self.0.clone()))
    }
}

/// The processor's step: every period is a whole number of these (µs).
const STEP_US: f32 = 10.0;

/// A tune the program plays: (period in steps, length in ms) a note, 0 a rest.
const WON: [(u16, u16); 7] = [
    (190, 150),
    (0, 50),
    (150, 150),
    (0, 50),
    (126, 150),
    (0, 50),
    (95, 480),
];
/// A garden lost: a long falling slide as the panel holds still, a silence, then the dawn's notes falling
/// slowly as the workers carry the comb away.
const LOST: [(u16, u16); 24] = [
    (110, 60),
    (122, 60),
    (136, 60),
    (151, 60),
    (168, 60),
    (187, 60),
    (208, 60),
    (231, 60),
    (257, 60),
    (286, 60),
    (318, 60),
    (354, 70),
    (394, 80),
    (438, 90),
    (487, 120),
    (0, 920),
    (126, 260),
    (0, 90),
    (150, 260),
    (0, 90),
    (190, 260),
    (0, 90),
    (253, 520),
    (0, 10),
];
const TAP: [(u16, u16); 2] = [(80, 22), (60, 26)];
/// A knock on the glass away from any tunnel: a low dull tock, "not there".
const KNOCK: [(u16, u16); 3] = [(260, 26), (0, 14), (330, 30)];

#[derive(Clone, Copy, PartialEq)]
enum Tune {
    None,
    Won,
    Lost,
    Tap,
    Knock,
}

struct Pin {
    ears: Arc<Ears>,
    rate: f32,
    /// the pin and the speaker after it
    level: f32,
    hp: OnePole,
    cone: Svf,
    lp: OnePole,
    lp2: OnePole,
    noise: Noise,
    /// the tune being played: which, its note, time in the note (s), the square's phase (steps)
    tune: Tune,
    note: usize,
    in_note: f32,
    phase: f32,
    /// the soldiers' strikes: time to the next (s), time since the last
    strike_in: f32,
    since_strike: f32,
    /// the veld: a chirp, a cicada burst or a cricket's trill under way
    chirp_in: f32,
    chirp_t: f32,
    buzz_t: f32,
    buzz_in: f32,
    gust_t: f32,
    /// the breath's own swell (0..1 of a puff): the mound breathes in puffs, not a steady rush
    puff: f32,
    /// smoothed readings
    flow: f32,
    wind: f32,
}

impl Pin {
    fn new(ears: Arc<Ears>) -> Pin {
        Pin {
            ears,
            rate: 48_000.0,
            level: 0.0,
            hp: OnePole::default(),
            cone: Svf::default(),
            lp: OnePole::default(),
            lp2: OnePole::default(),
            noise: Noise::new(0x7E2),
            tune: Tune::None,
            note: 0,
            in_note: 0.0,
            phase: 0.0,
            strike_in: 0.0,
            since_strike: 1.0,
            chirp_in: 1.5,
            chirp_t: 9.0,
            buzz_t: 9.0,
            buzz_in: 2.0,
            gust_t: 9.0,
            puff: 0.0,
            flow: 0.0,
            wind: 0.0,
        }
    }

    fn notes(&self) -> &'static [(u16, u16)] {
        match self.tune {
            Tune::Won => &WON,
            Tune::Lost => &LOST,
            Tune::Tap => &TAP,
            Tune::Knock => &KNOCK,
            Tune::None => &[],
        }
    }

    /// The tune's pin this sample, if one is playing.
    fn tune_pin(&mut self, dt: f32) -> Option<f32> {
        let notes = self.notes();
        let &(period, ms) = notes.get(self.note)?;
        self.in_note += dt;
        if self.in_note * 1000.0 >= ms as f32 {
            self.in_note = 0.0;
            self.note += 1;
            if self.note >= notes.len() {
                self.tune = Tune::None;
            }
        }
        if period == 0 {
            return None;
        }
        self.phase += dt * 1e6 / STEP_US;
        let p = period as f32;
        if self.phase >= p {
            self.phase -= p * (self.phase / p).floor();
        }
        Some(if self.phase < p * 0.5 { 1.0 } else { -1.0 })
    }

    fn start(&mut self, t: Tune) {
        self.tune = t;
        self.note = 0;
        self.in_note = 0.0;
        self.phase = 0.0;
    }

    /// The veld outside, by the hour: a chirp's, buzz's or trill's pin, if one sounds now.
    fn veld(&mut self, hour: f32, dt: f32) -> Option<f32> {
        let dawn = (5.2..8.5).contains(&hour);
        let noon = (11.0..16.0).contains(&hour);
        let night = !(4.8..19.5).contains(&hour);
        self.chirp_in -= dt;
        self.buzz_in -= dt;
        if dawn && self.chirp_in <= 0.0 {
            self.chirp_t = 0.0;
            self.chirp_in = 0.35 + 1.4 * self.noise.uniform();
        }
        if (noon || night) && self.buzz_in <= 0.0 {
            self.buzz_t = 0.0;
            self.buzz_in = if noon {
                2.2 + 2.0 * self.noise.uniform()
            } else {
                0.7 + 0.5 * self.noise.uniform()
            };
        }
        self.chirp_t += dt;
        self.buzz_t += dt;
        if self.chirp_t < 0.09 {
            // a falling chirp: the period lengthens a step at a time
            let period = (28.0 + 330.0 * self.chirp_t).floor() * STEP_US * 1e-6;
            let up = (self.chirp_t / period).fract() < 0.5;
            return Some(if up { 1.0 } else { -1.0 });
        }
        let (len, gate) = if noon { (1.3, 38.0) } else { (0.16, 22.0) };
        if self.buzz_t < len && (self.buzz_t * gate).fract() < 0.45 {
            // (low enough not to whistle on a phone's speaker)
            let period = if noon { 58.0 } else { 46.0 } * STEP_US * 1e-6;
            let up = (self.buzz_t / period).fract() < 0.5;
            return Some(if up { 0.45 } else { -0.45 });
        }
        None
    }

    fn sample(&mut self, dt: f32) -> f32 {
        let alarm = self.ears.alarm.get().clamp(0.0, 2.0);
        let work = self.ears.work.get().clamp(0.0, 6.0);
        self.flow += (self.ears.flow.get().clamp(-3.0, 3.0) - self.flow) * (dt * 2.0).min(1.0);
        self.wind += (self.ears.wind.get().clamp(0.0, 3.0) - self.wind) * (dt * 4.0).min(1.0);
        // the pin, by the program's priority: a tune, a strike's click, the digging, the veld, the breath
        if let Some(p) = self.tune_pin(dt) {
            return p;
        }
        self.since_strike += dt;
        if alarm > 0.15 {
            self.strike_in -= dt;
            if self.strike_in <= 0.0 {
                self.since_strike = 0.0;
                // eleven strikes a second, the program's timer a little uneven
                self.strike_in = 1.0 / 11.0 * (0.92 + 0.16 * self.noise.uniform());
            }
            if self.since_strike < 0.0016 {
                return if self.since_strike < 0.0006 {
                    1.0
                } else {
                    -1.0
                };
            }
        }
        if work > 0.0 && self.noise.uniform() < 0.0016 * work {
            return 1.0;
        }
        let hour = self.ears.hour.get();
        if let Some(p) = self.veld(hour, dt) {
            return p;
        }
        self.gust_t += dt;
        // the breath: the pin flipped at random, as often as the air moves (and the gusts, harder), in puffs
        // that come quicker as the flow runs stronger, a near-silence between them
        let f = self.flow.abs().min(1.5);
        self.puff = (self.puff + dt * (0.35 + 0.5 * f)).fract();
        let swell = (self.puff * std::f32::consts::PI).sin().powi(2);
        let gusting = (1.0 - self.gust_t / 0.9).max(0.0);
        let density = (0.0015 + 0.02 * f * swell + 0.05 * gusting * self.wind).min(0.15);
        if self.noise.uniform() < density {
            self.level = -self.level.signum();
            if self.level == 0.0 {
                self.level = 1.0;
            }
        }
        self.level * (0.12 + 0.3 * swell * f.min(1.0) + 0.3 * gusting * self.wind.min(1.0))
    }
}

impl Synth for Pin {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate.clamp(8000.0, 192_000.0) as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.clamp(8000.0, 192_000.0) as f32;
        self.rate = sr;
        let dt = 1.0 / sr;
        let taps = self.ears.taps.take();
        let knocks = self.ears.knocks.take();
        let won = self.ears.won.take();
        let lost = self.ears.lost.take();
        if self.ears.gust.take() > 0.0 {
            self.gust_t = 0.0;
        }
        if won > 0.0 {
            self.start(Tune::Won);
        } else if lost > 0.0 {
            self.start(Tune::Lost);
        } else if taps > 0.0 && !matches!(self.tune, Tune::Won | Tune::Lost) {
            self.start(Tune::Tap);
        } else if knocks > 0.0 && !matches!(self.tune, Tune::Won | Tune::Lost) {
            self.start(Tune::Knock);
        }
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let pin = self.sample(dt);
            // the speaker: a small cone (no bass, a hump near 2 kHz) in a plastic cabinet
            let x = pin - self.hp.low(pin, 280.0, sr);
            let hump = self.cone.tick(x, 1900.0, 0.9, sr).band;
            let y = self.lp.low(x * 0.55 + hump * 0.5, 5200.0, sr);
            let y = self.lp2.low(y, 7000.0, sr);
            let v = rest(y * 0.27);
            for c in frame.iter_mut() {
                *c = v;
            }
        }
    }
}
