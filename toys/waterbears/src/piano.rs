//! The piano in the hall. Jack Ellitt wrote *Tusalava* a score for two pianos, to be played live at the
//! London Film Society's showing at the New Gallery Cinema on 1 December 1929; the Society gave him only one
//! piano, so he would not play, and the other pianist played alone; the score was later destroyed (SOURCES.md).
//! So this is one piano, a cinema's, playing a two-piano part: struck strings, each note its few partials
//! (a stiff string's partials stretched a little sharp), two strings a note a few cents apart (a hall piano,
//! not lately tuned), the hammer's knock, the key thudding on its bed; the dampers fall on a note when its
//! key is let go, unless the sustain pedal is down, and here the pedal is the water: wet moss, pedal down.
//! The hall answers with its reverberation.

use toy_kit::voice::rest;

/// How a key is played: struck by its hammer, its string plucked by a fingernail inside the case, or the key
/// pressed down so softly the hammer never reaches the string (only the key's thud on its bed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    Hammer,
    Pluck,
    Thump,
}

/// One note to play: which key (MIDI, 21 the lowest A), how hard (0..1), how long the key is held (s),
/// where (-1 left .. 1 right), after how long (s).
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub key: f32,
    pub vel: f32,
    pub hold: f32,
    pub pan: f32,
    pub delay: f32,
    pub how: How,
}

const PARTIALS: usize = 8;
/// The first partials get a second string, a few cents off.
const UNISON: usize = 3;
const N: usize = PARTIALS + UNISON;
pub const VOICES: usize = 40;
/// The dampers stop a string in about this long (s).
const DAMP_S: f32 = 0.07;

#[derive(Clone, Copy)]
struct Voice {
    re: [f32; N],
    im: [f32; N],
    c: [f32; N],
    s: [f32; N],
    r: [f32; N],
    tau: [f32; N],
    n: usize,
    hold: f32,
    t: f32,
    pan: f32,
    vel: f32,
    how: How,
    lp: f32,
    lp2: f32,
    thump_ph: f32,
    on: bool,
}

impl Voice {
    const OFF: Voice = Voice {
        re: [0.0; N],
        im: [0.0; N],
        c: [0.0; N],
        s: [0.0; N],
        r: [0.0; N],
        tau: [0.0; N],
        n: 0,
        hold: 0.0,
        t: 0.0,
        pan: 0.0,
        vel: 0.0,
        how: How::Hammer,
        lp: 0.0,
        lp2: 0.0,
        thump_ph: 0.0,
        on: false,
    };

    fn start(&mut self, k: &Strike, rate: f32, detune: f32) {
        *self = Voice::OFF;
        self.on = true;
        self.hold = k.hold;
        self.pan = k.pan.clamp(-1.0, 1.0);
        self.vel = k.vel.clamp(0.0, 1.0);
        self.how = k.how;
        if k.how == How::Thump {
            return;
        }
        let key = k.key.clamp(21.0, 108.0);
        let f0 = 440.0 * 2f32.powf((key - 69.0) / 12.0);
        let b = 0.00018 * 2f32.powf((key - 60.0) / 20.0);
        let tau1 = (6.0 * 2f32.powf(-(key - 45.0) / 17.0)).clamp(0.35, 14.0);
        let (x0, roll) = match k.how {
            How::Pluck => (0.035, 0.6),
            _ => (0.122, 1.0 + 0.9 * (1.0 - self.vel)),
        };
        let mut n = 0;
        for i in 0..N {
            let (m, cents) = if i < PARTIALS {
                ((i + 1) as f32, 0.0)
            } else {
                ((i - PARTIALS + 1) as f32, detune)
            };
            let f = m * f0 * (1.0 + b * m * m).sqrt() * 2f32.powf(cents / 1200.0);
            if f > rate * 0.45 {
                continue;
            }
            let w = std::f32::consts::TAU * f / rate;
            let a = self.vel * (std::f32::consts::PI * m * x0).sin().abs() / m.powf(roll);
            // a unison's two strings share the first partials' energy
            let a = if !(UNISON..PARTIALS).contains(&i) {
                a * 0.6
            } else {
                a
            };
            self.re[n] = a;
            self.im[n] = 0.0;
            self.c[n] = w.cos();
            self.s[n] = w.sin();
            self.tau[n] = tau1 / (1.0 + 0.32 * (m - 1.0));
            n += 1;
        }
        self.n = n;
    }

    /// Each partial's decay for the next buffer: free while held or under the pedal, damped otherwise.
    fn decays(&mut self, pedal: f32, rate: f32) {
        let released = self.t >= self.hold;
        for i in 0..self.n {
            let tau = if released {
                DAMP_S + (self.tau[i] - DAMP_S) * pedal * pedal
            } else {
                self.tau[i]
            };
            self.r[i] = (-1.0 / (tau.max(0.005) * rate)).exp();
        }
    }

    fn sample(&mut self, noise: f32, rate: f32, dt: f32) -> f32 {
        let mut out = 0.0;
        for i in 0..self.n {
            let (re, im) = (self.re[i], self.im[i]);
            let r = self.r[i];
            self.re[i] = r * (re * self.c[i] - im * self.s[i]);
            self.im[i] = r * (re * self.s[i] + im * self.c[i]);
            out += self.im[i];
        }
        // the knock: the hammer on the string, a nail on it, or the key on its bed
        let (tk, fc, gain) = match self.how {
            How::Hammer => (0.004, 900.0 + 4000.0 * self.vel, 0.25),
            How::Pluck => (0.0015, 5000.0, 0.35),
            How::Thump => (0.012, 380.0, 0.9),
        };
        let env = (-self.t / tk).exp() * self.vel;
        if env > 1e-4 {
            let a = 1.0 - (-std::f32::consts::TAU * fc / rate).exp();
            self.lp += a * (noise - self.lp);
            self.lp2 += a * (self.lp - self.lp2);
            out += self.lp2 * env * gain;
        }
        if self.how == How::Thump {
            self.thump_ph += 72.0 * dt;
            out += (self.thump_ph * std::f32::consts::TAU).sin()
                * (-self.t / 0.045).exp()
                * self.vel
                * 0.5;
        }
        self.t += dt;
        out
    }

    fn quiet(&self) -> bool {
        if self.t < 0.05 {
            return false;
        }
        if self.how == How::Thump {
            return self.t > 0.3;
        }
        (0..self.n).all(|i| self.re[i].abs() + self.im[i].abs() < 2e-5)
    }
}

/// The hall: four comb filters (with the air's damping of the highs) and two all-passes, a little different
/// left and right (Schroeder's reverberator).
pub struct Hall {
    combs: [Vec<f32>; 8],
    comb_len: [usize; 8],
    comb_at: [usize; 8],
    comb_lp: [f32; 8],
    all: [Vec<f32>; 4],
    all_len: [usize; 4],
    all_at: [usize; 4],
    rate: f32,
}

const COMBS_MS: [f32; 8] = [32.4, 33.7, 31.1, 29.6, 33.1, 34.4, 30.4, 28.9];
const ALLS_MS: [f32; 4] = [4.7, 11.6, 5.1, 12.1];

impl Hall {
    pub fn new() -> Hall {
        // room for rates up to 96 kHz, so nothing is allocated on the audio thread
        let max = |ms: f32| (ms * 96.0) as usize + 2;
        Hall {
            combs: std::array::from_fn(|i| vec![0.0; max(COMBS_MS[i])]),
            comb_len: [1; 8],
            comb_at: [0; 8],
            comb_lp: [0.0; 8],
            all: std::array::from_fn(|i| vec![0.0; max(ALLS_MS[i])]),
            all_len: [1; 4],
            all_at: [0; 4],
            rate: 0.0,
        }
    }

    fn tune(&mut self, rate: f32) {
        if (rate - self.rate).abs() < 1.0 {
            return;
        }
        self.rate = rate;
        for i in 0..8 {
            self.comb_len[i] =
                ((COMBS_MS[i] * rate / 1000.0) as usize).clamp(1, self.combs[i].len());
            self.comb_at[i] = 0;
        }
        for i in 0..4 {
            self.all_len[i] = ((ALLS_MS[i] * rate / 1000.0) as usize).clamp(1, self.all[i].len());
            self.all_at[i] = 0;
        }
    }

    /// One sample in; left and right out.
    fn run(&mut self, x: f32) -> (f32, f32) {
        let mut out = [0.0f32; 2];
        for ch in 0..2 {
            let mut sum = 0.0;
            for k in 0..4 {
                let i = ch * 4 + k;
                let at = self.comb_at[i];
                let y = self.combs[i][at];
                // (each write comes to rest at zero: a hall fed silence would otherwise ring on in
                // subnormal numbers, every sample slow with them)
                self.comb_lp[i] = rest(self.comb_lp[i] + 0.45 * (y - self.comb_lp[i]));
                self.combs[i][at] = rest(x + self.comb_lp[i] * 0.83);
                self.comb_at[i] = (at + 1) % self.comb_len[i];
                sum += y;
            }
            let mut y = sum * 0.25;
            for k in 0..2 {
                let i = ch * 2 + k;
                let at = self.all_at[i];
                let b = self.all[i][at];
                let v = rest(y + b * 0.5);
                self.all[i][at] = v;
                y = b - v * 0.5;
                self.all_at[i] = (at + 1) % self.all_len[i];
            }
            out[ch] = y;
        }
        (out[0], out[1])
    }
}

/// The piano and its hall, played on the audio thread.
pub struct Piano {
    voices: Box<[Voice; VOICES]>,
    hall: Hall,
    seed: u32,
    pub pedal: f32,
}

impl Piano {
    pub fn new() -> Piano {
        Piano {
            voices: Box::new([Voice::OFF; VOICES]),
            hall: Hall::new(),
            seed: 0x9E37_79B9,
            pedal: 1.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Plays `k` now, taking a free voice or the oldest.
    pub fn play(&mut self, k: &Strike, rate: f32) {
        let i = match self.voices.iter().position(|v| !v.on) {
            Some(i) => i,
            None => (0..VOICES)
                .max_by(|&a, &b| self.voices[a].t.total_cmp(&self.voices[b].t))
                .unwrap_or(0),
        };
        let detune = 2.5 + 3.5 * (self.noise() * 0.5 + 0.5);
        self.voices[i].start(k, rate, detune);
        // its decays now: a voice started inside a buffer, after `begin`, would otherwise ring with r = 0
        self.voices[i].decays(self.pedal.clamp(0.0, 1.0), rate);
    }

    /// Readies a buffer: the hall's lengths for the rate, each voice's decay for the pedal.
    pub fn begin(&mut self, rate: f32) {
        self.hall.tune(rate);
        let pedal = self.pedal.clamp(0.0, 1.0);
        for v in self.voices.iter_mut().filter(|v| v.on) {
            v.decays(pedal, rate);
            if v.quiet() {
                v.on = false;
            }
        }
    }

    /// One frame: left and right.
    pub fn frame(&mut self, rate: f32, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0f32, 0.0f32);
        for i in 0..VOICES {
            if !self.voices[i].on {
                continue;
            }
            let n = self.noise();
            let v = &mut self.voices[i];
            let s = v.sample(n, rate, dt);
            l += s * (1.0 - v.pan) * 0.5;
            r += s * (1.0 + v.pan) * 0.5;
        }
        let (hl, hr) = self.hall.run((l + r) * 0.5);
        let wet = 0.16 + 0.12 * self.pedal;
        (l + hl * wet * 2.0, r + hr * wet * 2.0)
    }
}

impl Default for Piano {
    fn default() -> Self {
        Piano::new()
    }
}

impl Default for Hall {
    fn default() -> Self {
        Hall::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_struck_key_sounds_and_its_damper_stops_it_without_the_pedal() {
        let mut p = Piano::new();
        p.pedal = 0.0;
        let rate = 48_000.0;
        p.play(
            &Strike {
                key: 60.0,
                vel: 0.8,
                hold: 0.1,
                pan: 0.0,
                delay: 0.0,
                how: How::Hammer,
            },
            rate,
        );
        let mut peak = 0.0f32;
        let mut late = 0.0f32;
        for i in 0..48_000 {
            if i % 256 == 0 {
                p.begin(rate);
            }
            let (l, _) = p.frame(rate, 1.0 / rate);
            assert!(l.is_finite());
            if i < 4800 {
                peak = peak.max(l.abs());
            } else if i > 30_000 {
                late = late.max(l.abs());
            }
        }
        assert!(peak > 0.05, "{peak}");
        assert!(late < peak * 0.05, "{late} {peak}");
    }

    /// A note left to die away leaves the hall at exactly nothing, never ringing on in subnormal numbers
    /// (the listening monkey's seeds 4 and 9 found its quiet sixteen times its cost).
    #[test]
    fn the_hall_fed_silence_comes_to_rest_at_zero() {
        let mut p = Piano::new();
        let rate = 48_000.0;
        p.play(
            &Strike {
                key: 48.0,
                vel: 1.0,
                hold: 0.2,
                pan: 0.0,
                delay: 0.0,
                how: How::Hammer,
            },
            rate,
        );
        p.pedal = 0.0;
        for i in 0..(rate as usize * 40) {
            if i % 256 == 0 {
                p.begin(rate);
            }
            p.frame(rate, 1.0 / rate);
        }
        let h = &p.hall;
        let all = h
            .combs
            .iter()
            .chain(h.all.iter())
            .flatten()
            .chain(h.comb_lp.iter());
        let stuck = all.filter(|x| x.is_subnormal()).count();
        assert_eq!(stuck, 0, "{stuck} of the hall's samples subnormal");
    }
}
