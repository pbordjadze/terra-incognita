//! The hall's sound, from Robertson's own list of the Fantasmagorie's accessories (Mémoires I pp. 356-360):
//! "the melodious sounds of Franklin's harmonica", whose melody "so soft that it sometimes irritates the
//! nervous system" prepared the senses; the Chinese tam-tam, "struck violently at the moment the head has
//! reached its greatest magnification", and only at the important moments; the rain, a long paper-covered
//! spiral of card with half a pound of dried peas inside, whose monotony "puts thought to sleep" and hides
//! "the movement, the very presence, of men and things"; and the wind, a wooden drum with slats every
//! four inches turning against taffeta, whistling louder as the crank turns faster.
//!
//! Driven by the stage: the armonica's bowls are rubbed as the giant shows (its size picks the lower
//! bowl, raised arms a higher one, a finger's touch on the glass ticks at once); the wind drum is cranked
//! as a bank climbs or drains; the rain cylinder turns while the fantascope's carriage rolls (to hide it,
//! as Robertson did), its copper rollers rumbling under it; footfalls on the granite; the tam-tam once a
//! bank, at the giant's greatest.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// What the stage tells the hall, each frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cue {
    /// the giant's showing 0..1 and its size (scale)
    pub seen: f32,
    pub size: f32,
    /// arms raised 0..1 (most of the two) and whether a finger is on the glass
    pub arms: f32,
    pub touching: bool,
    /// the wind drum's crank 0..1, the carriage's speed 0..1
    pub wind: f32,
    pub roll: f32,
    /// the evening: 1 at its start, 0 when the sun is down
    pub light: f32,
}

#[derive(Default)]
struct Shared {
    cue: Cue,
    steps: Vec<f32>,
    gong: bool,
    tick: bool,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn cue(&self, c: Cue, steps: &[f32], gong: bool, tick: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.cue = c;
            if s.steps.len() < 16 {
                s.steps.extend_from_slice(steps);
            }
            s.gong |= gong;
            s.tick |= tick;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall::new(self.0.clone()))
    }
}

/// D minor's bowls, from Franklin's three-octave glass (Hz): the giant picks from the low ones, the arms
/// from the high.
const LOW: [f32; 6] = [146.83, 174.61, 196.0, 220.0, 261.63, 293.66];
const HIGH: [f32; 7] = [440.0, 523.25, 587.33, 698.46, 783.99, 880.0, 1046.5];

/// One glass bowl being rubbed: its note, how hard it is being rubbed now and how much it rings.
#[derive(Clone, Copy, Default)]
struct Bowl {
    f: f32,
    want: f32,
    amp: f32,
    ph: [f32; 4],
    rub: [f32; 2],
}

impl Bowl {
    fn tune(&mut self, f: f32) {
        if (self.f - f).abs() > 0.5 && self.amp < 0.02 {
            self.f = f;
        } else if (self.f - f).abs() > 0.5 && self.want > 0.0 {
            // a new bowl: the finger lifts and is set down on the next one
            self.want = 0.0;
        }
        if self.f == 0.0 {
            self.f = f;
        }
    }
    /// One sample, `dt` seconds; `n` white noise.
    fn next(&mut self, dt: f32, n: f32, t: f64) -> f32 {
        // the speech of a rubbed glass is slow to come, slower to go
        let k = if self.want > self.amp {
            dt / 0.22
        } else {
            dt / 1.1
        };
        self.amp = rest(self.amp + (self.want - self.amp) * k.min(1.0));
        if self.amp < 1e-5 {
            return 0.0;
        }
        let tau = std::f32::consts::TAU;
        // the bowl's modes: the fundamental, a faint (3,0) at 2.76 and (4,0) at 5.4, and a twin of the
        // fundamental a hair off (the glass not quite round), beating
        let ratios = [1.0, 1.0007, 2.76, 5.4];
        let gains = [1.0, 0.55, 0.09, 0.025];
        let mut s = 0.0;
        for i in 0..4 {
            self.ph[i] = (self.ph[i] + self.f * ratios[i] * dt).fract();
            s += (self.ph[i] * tau).sin() * gains[i];
        }
        // the wet finger's stick and slip: a breath of noise near the note, fluttering
        self.rub[0] = rest(self.rub[0] + (n - self.rub[0]) * (self.f * dt * 6.0).min(1.0));
        self.rub[1] =
            rest(self.rub[1] + (self.rub[0] - self.rub[1]) * (self.f * dt * 6.0).min(1.0));
        let flutter = 1.0 + 0.08 * (lfo(t, 5.3) + self.f).sin();
        (s * 0.6 + self.rub[1] * 0.5) * self.amp * flutter
    }
}

/// A partial of the tam-tam: its frequency, its swell (the gong's energy creeping up into its high
/// modes after the stroke) and decay.
#[derive(Clone, Copy)]
struct Partial {
    f: f32,
    ph: f32,
    peak: f32,
    rise: f32,
    fall: f32,
}

/// The phase of a slow wave of `f` radians a second at `t` seconds, as an f32 that keeps its precision
/// however long the sound has run.
fn lfo(t: f64, f: f64) -> f32 {
    (t * f).rem_euclid(std::f64::consts::TAU) as f32
}

struct Hall {
    shared: Arc<Mutex<Shared>>,
    cue: Cue,
    /// seconds of sound (f64: an f32 sample clock stalls after minutes)
    t: f64,
    seed: u32,
    bowls: [Bowl; 3],
    tick: f32,
    tick_ph: f32,
    gong: Vec<Partial>,
    gong_t: f32,
    steps: Vec<(f32, f32)>,
    // the rain cylinder's peas, the wind drum, the rollers
    peas: f32,
    pea_lp: f32,
    pea_hp: f32,
    wind_bp: [f32; 2],
    drum: f32,
    roll_lp: [f32; 2],
    roller: f32,
    sm: [f32; 3],
}

impl Hall {
    fn new(shared: Arc<Mutex<Shared>>) -> Hall {
        Hall {
            shared,
            cue: Cue::default(),
            t: 0.0,
            seed: 0x5EED_B0C7,
            bowls: [Bowl::default(); 3],
            tick: 0.0,
            tick_ph: 0.0,
            // (their room made here: the audio thread never allocates)
            gong: Vec::with_capacity(14),
            gong_t: 99.0,
            steps: Vec::with_capacity(8),
            peas: 0.0,
            pea_lp: 0.0,
            pea_hp: 0.0,
            wind_bp: [0.0; 2],
            drum: 0.0,
            roll_lp: [0.0; 2],
            roller: 0.0,
            sm: [0.0; 3],
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn take(&mut self) {
        let mut strike = false;
        if let Ok(mut s) = self.shared.try_lock() {
            self.cue = s.cue;
            for a in s.steps.drain(..) {
                if self.steps.len() < 8 {
                    self.steps.push((0.0, a));
                }
            }
            strike = std::mem::take(&mut s.gong);
            if std::mem::take(&mut s.tick) {
                self.tick = 1.0;
            }
        }
        if strike {
            self.strike();
        }
        let c = self.cue;
        // the giant's bowl: the bigger, the lower; a second a third above
        let i = ((1.0 - (c.size / 1.4).clamp(0.0, 1.0)) * (LOW.len() - 1) as f32).round() as usize;
        let i = i.min(LOW.len() - 3);
        self.bowls[0].tune(LOW[i]);
        self.bowls[1].tune(LOW[i + 2]);
        let show = c.seen * (0.35 + 0.65 * c.light);
        self.bowls[0].want = 0.5 * show;
        self.bowls[1].want = 0.3 * show * (0.5 + 0.5 * lfo(self.t, 0.13).sin().abs());
        // the arms' bowl: rubbed while a finger is on the glass, higher as the arms go up
        let j = ((c.arms.clamp(0.0, 1.0)) * (HIGH.len() - 1) as f32).round() as usize;
        self.bowls[2].tune(HIGH[j]);
        self.bowls[2].want = if c.touching || c.arms > 0.15 {
            0.32
        } else {
            0.0
        };
    }

    fn strike(&mut self) {
        // a large tam-tam's partials: a low, crowded, inharmonic set
        let base = 58.0;
        let ratios = [
            1.0, 1.53, 2.11, 2.48, 2.97, 3.61, 4.23, 5.07, 5.93, 7.18, 8.41, 9.9, 11.6, 13.9,
        ];
        self.gong.clear();
        for (k, r) in ratios.iter().enumerate() {
            let h = crate::glass::hash(k as i32, 3, 77);
            self.gong.push(Partial {
                f: base * r * (1.0 + (h - 0.5) * 0.02),
                ph: h,
                peak: 0.5 / (1.0 + k as f32 * 0.35),
                rise: 0.02 + k as f32 * 0.06,
                fall: 7.0 - k as f32 * 0.35,
            });
        }
        self.gong_t = 0.0;
    }

    fn gong_sample(&mut self, dt: f32) -> f32 {
        if self.gong_t > 9.0 {
            return 0.0;
        }
        self.gong_t += dt;
        let t = self.gong_t;
        let mut s = 0.0;
        for p in &mut self.gong {
            p.ph = (p.ph + p.f * dt).fract();
            let env = (1.0 - (-t / p.rise).exp()) * (-t / p.fall.max(0.5)).exp();
            s += (p.ph * std::f32::consts::TAU).sin() * p.peak * env;
        }
        s
    }

    fn sample(&mut self, dt: f32) -> [f32; 2] {
        self.t += dt as f64;
        let n = self.noise();
        let t = self.t;
        let c = self.cue;
        // the armonica
        let mut glass = 0.0;
        for b in 0..3 {
            let nb = self.noise();
            glass += self.bowls[b].next(dt, nb, t);
        }
        // a fingertip set on the glass: a small tink at once
        if self.tick > 1e-4 {
            self.tick_ph = (self.tick_ph + 2350.0 * dt).fract();
            glass += (self.tick_ph * std::f32::consts::TAU).sin() * self.tick * 0.35;
            self.tick *= (-dt / 0.05).exp();
        }
        // the rain cylinder: peas, more of them the faster the carriage rolls
        let rate = 30.0 + 900.0 * c.roll + 120.0 * c.wind;
        let mut rain = 0.0;
        if self.noise().abs() < rate * dt {
            self.peas = 0.4 + 0.6 * self.noise().abs();
        }
        self.peas = rest(self.peas * (-dt / 0.004).exp());
        let click = self.peas * n;
        // the card's rattle: a band round 2–4 kHz
        self.pea_lp = rest(self.pea_lp + (click - self.pea_lp) * 0.45);
        self.pea_hp = rest(self.pea_hp + (self.pea_lp - self.pea_hp) * 0.06);
        rain += (self.pea_lp - self.pea_hp) * (0.006 + 0.2 * c.roll + 0.03 * c.wind);
        // the wind drum: slats against taffeta, a whistle rising with the crank, chopped by the slats
        let crank = c.wind;
        let fc = 240.0 + 520.0 * crank;
        let q = 0.035;
        let w0 = (std::f32::consts::TAU * fc * dt).min(1.2);
        let hp = n - self.wind_bp[0] * q * 2.0 - self.wind_bp[1];
        self.wind_bp[0] = rest(self.wind_bp[0] + w0 * hp);
        self.wind_bp[1] = rest(self.wind_bp[1] + w0 * self.wind_bp[0]);
        self.drum = (self.drum + dt * (2.0 + 14.0 * crank)).fract();
        let chop = 0.55 + 0.45 * (self.drum * std::f32::consts::TAU).sin();
        let wind = self.wind_bp[0] * chop * crank * crank * 0.05;
        // the carriage's copper rollers on their wooden runners
        self.roll_lp[0] = rest(self.roll_lp[0] + (n - self.roll_lp[0]) * 0.012);
        self.roll_lp[1] = rest(self.roll_lp[1] + (self.roll_lp[0] - self.roll_lp[1]) * 0.012);
        self.roller = (self.roller + dt * 9.0 * c.roll).fract();
        let thump = if self.roller < 0.08 { 1.0 } else { 0.6 };
        let rumble = self.roll_lp[1] * 6.0 * c.roll * thump;
        // footfalls on the granite
        let mut steps = 0.0;
        for (st, a) in &mut self.steps {
            *st += dt;
            let e = (-*st / 0.035).exp();
            steps += n * e * *a * 0.35
                + (*st * 90.0 * std::f32::consts::TAU).sin() * (-*st / 0.06).exp() * *a * 0.3;
        }
        self.steps.retain(|(st, _)| *st < 0.3);
        let gong = self.gong_sample(dt);
        // a touch of the hall's echo for the glass: the left a little later than the right
        self.sm[0] = rest(self.sm[0] + (glass - self.sm[0]) * 0.5);
        let dry = rain + wind + rumble + steps * 0.8 + gong * 0.6;
        let l = self.sm[0] * 0.9 + glass * 0.1 + dry;
        self.sm[1] = rest(self.sm[1] + (glass - self.sm[1]) * 0.35);
        let r = self.sm[1] * 0.9 + glass * 0.1 + dry;
        [soft(l * 0.45), soft(r * 0.45)]
    }
}

fn soft(x: f32) -> f32 {
    if x.is_finite() {
        x.tanh()
    } else {
        0.0
    }
}

impl Synth for Hall {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let dt = 1.0 / rate as f32;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let s = self.sample(dt);
            for (i, o) in frame.iter_mut().enumerate() {
                *o = s[i.min(1)];
            }
        }
    }
}
