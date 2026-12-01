//! The drummer's traps: the effects a picture palace's drummer kept on his rack or a photoplayer worked
//! from pull cords and keys (Film Index, 1910; the American Fotoplayer, about 1912): wood block, snare
//! (struck and rolled), sand blocks, crash cymbal, chimes, a bird whistle, the slapstick. And two of this
//! hall's own: a buzz for the flies, blown through a comb-and-paper (invented; no source names one), and
//! the projector chattering at sixteen frames in the booth.

/// One struck effect, rendered sample by sample until it dies.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// Wood block at `f` Hz.
    Block { f: f32 },
    /// A snare tap.
    Snare,
    /// Sand blocks rubbed: a short swish.
    Sand,
    /// The slapstick's two boards clapped.
    Slap,
    /// Crash cymbal.
    Crash,
    /// A chime (tubular bell) at `f` Hz.
    Chime { f: f32 },
    /// The bird whistle, warbling up.
    Whistle,
}

struct Voice {
    hit: Hit,
    t: f32,
    amp: f32,
    pan: f32,
    ph: [f32; 6],
    bp: [[f32; 2]; 2],
}

pub struct Rack {
    rate: f32,
    voices: Vec<Voice>,
    seed: u32,
    /// the snare roll's level (the drummer's suspense), its stroke phase
    pub roll: f32,
    roll_ph: f32,
    roll_bp: [f32; 2],
    roll_env: f32,
    /// the flies' buzz: each (pan, loudness), and the reed's phase and filter state
    pub flies: [(f32, f32); 3],
    buzz_ph: [f32; 3],
    buzz_bp: [[f32; 2]; 3],
    buzz_wob: [f32; 3],
    /// the projector's clock
    proj: f32,
    proj_env: f32,
}

/// A state-variable filter's band pass; `f` = 2 sin(π fc / rate).
fn svf(s: &mut [f32; 2], x: f32, f: f32, q: f32) -> f32 {
    let low = s[1] + f * s[0];
    let high = x - low - q * s[0];
    let band = f * high + s[0];
    s[0] = band;
    s[1] = low;
    band
}

impl Rack {
    pub fn new(rate: f32) -> Rack {
        Rack {
            rate,
            voices: Vec::with_capacity(26),
            seed: 0xbead_f00d,
            roll: 0.0,
            roll_ph: 0.0,
            roll_bp: [0.0; 2],
            roll_env: 0.0,
            flies: [(0.0, 0.0); 3],
            buzz_ph: [0.0, 0.33, 0.66],
            buzz_bp: [[0.0; 2]; 3],
            buzz_wob: [0.0, 1.7, 3.1],
            proj: 0.0,
            proj_env: 0.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn f(&self, hz: f32) -> f32 {
        2.0 * (std::f32::consts::PI * hz.min(0.45 * self.rate) / self.rate).sin()
    }

    pub fn hit(&mut self, hit: Hit, amp: f32, pan: f32) {
        if self.voices.len() > 24 {
            self.voices.remove(0);
        }
        self.voices.push(Voice {
            hit,
            t: 0.0,
            amp,
            pan,
            ph: [0.0; 6],
            bp: [[0.0; 2]; 2],
        });
    }

    /// One sample, added to (l, r).
    pub fn render(&mut self, l: &mut f32, r: &mut f32) {
        let dt = 1.0 / self.rate;
        let mut i = 0;
        while i < self.voices.len() {
            let n = self.noise();
            let n2 = self.noise();
            let (s, done) = self.voice(i, n, n2);
            let v = &mut self.voices[i];
            v.t += dt;
            let p = (v.pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI;
            *l += s * v.amp * p.cos();
            *r += s * v.amp * p.sin();
            if done {
                self.voices.swap_remove(i);
            } else {
                i += 1;
            }
        }
        let (a, b) = self.roll_and_buzz();
        *l += a;
        *r += b;
    }

    fn voice(&mut self, i: usize, n: f32, n2: f32) -> (f32, bool) {
        let rate = self.rate;
        let fq = |hz: f32| 2.0 * (std::f32::consts::PI * hz.min(0.45 * rate) / rate).sin();
        let tau = std::f32::consts::TAU;
        let v = &mut self.voices[i];
        let t = v.t;
        match v.hit {
            Hit::Block { f } => {
                // a hollow block: two body modes, a click
                let mut s = 0.0;
                for (k, (m, d)) in [(1.0, 0.045), (2.37, 0.02)].iter().enumerate() {
                    v.ph[k] = (v.ph[k] + f * m / rate).fract();
                    s += (v.ph[k] * tau).sin() * (-t / d).exp() / (k as f32 + 1.0);
                }
                s += n * (-t / 0.002).exp() * 0.4;
                (s, t > 0.3)
            }
            Hit::Snare => {
                let body = (t * 185.0 * tau).sin() * (-t / 0.05).exp();
                let wires = svf(&mut v.bp[0], n, fq(3200.0), 0.9) * (-t / 0.09).exp();
                (0.6 * body + 1.3 * wires, t > 0.4)
            }
            Hit::Sand => {
                let env = (t / 0.03).min(1.0) * (-((t - 0.03).max(0.0)) / 0.07).exp();
                let s = svf(&mut v.bp[0], n, fq(3600.0), 1.4) * env;
                (s * 1.4, t > 0.4)
            }
            Hit::Slap => {
                // two boards: the crack, and its echo off the first board 12 ms on
                let crack = |u: f32| if u >= 0.0 { (-u / 0.006).exp() } else { 0.0 };
                let env = crack(t) + 0.6 * crack(t - 0.012);
                let s = svf(&mut v.bp[0], n, fq(2400.0), 0.6) * env * 3.0 + n2 * env * 0.6;
                (s, t > 0.25)
            }
            Hit::Crash => {
                // inharmonic metal: six square-ish partials ringing through noise
                let mut m = 0.0;
                for (k, f) in [347.0, 517.0, 789.0, 1043.0, 1377.0, 1789.0]
                    .iter()
                    .enumerate()
                {
                    v.ph[k] = (v.ph[k] + f / rate).fract();
                    m += if v.ph[k] < 0.5 { 1.0 } else { -1.0 };
                }
                let hiss = svf(&mut v.bp[0], n * 0.6 + m * 0.05, fq(6500.0), 0.7);
                let env = (-t / 1.3).exp() * (t / 0.004).min(1.0);
                (hiss * env * 1.5, t > 4.0)
            }
            Hit::Chime { f } => {
                let mut s = 0.0;
                for (k, (m, a)) in [(1.0, 1.0), (2.76, 0.5), (5.4, 0.25), (8.9, 0.12)]
                    .iter()
                    .enumerate()
                {
                    v.ph[k] = (v.ph[k] + f * m / rate).fract();
                    s += (v.ph[k] * tau).sin() * a * (-t / (2.5 / m)).exp();
                }
                (s * 0.5, t > 5.0)
            }
            Hit::Whistle => {
                // a warbling rise and a falling tail, the toy bird's water whistle
                let glide = if t < 0.35 {
                    1400.0 + 1800.0 * (t / 0.35)
                } else {
                    3200.0 - 900.0 * ((t - 0.35) / 0.3).min(1.0)
                };
                let warble = 1.0 + 0.06 * (t * 28.0 * tau).sin();
                v.ph[0] = (v.ph[0] + glide * warble / rate).fract();
                let env = (t / 0.02).min(1.0)
                    * if t > 0.55 {
                        (-(t - 0.55) / 0.08).exp()
                    } else {
                        1.0
                    };
                ((v.ph[0] * tau).sin() * env * 0.5, t > 1.0)
            }
        }
    }

    /// The snare's roll and the flies' buzz and the projector, continuous.
    fn roll_and_buzz(&mut self) -> (f32, f32) {
        let rate = self.rate;
        let (mut l, mut r) = (0.0, 0.0);
        // the roll: strokes eighteen a second, each a little different
        if self.roll > 0.002 {
            self.roll_ph += 18.0 / rate;
            if self.roll_ph >= 1.0 {
                self.roll_ph -= 1.0;
                self.roll_env = 0.7 + 0.3 * self.noise().abs();
            }
            self.roll_env *= (-1.0 / (0.03 * rate)).exp();
            let n = self.noise();
            let f = self.f(3000.0);
            let s = svf(&mut self.roll_bp, n, f, 1.0) * self.roll_env * self.roll;
            l += s * 0.9;
            r += s * 0.7;
        }
        // the flies: a reed's buzz, pitch wandering, through a comb-and-paper's nasal formant
        for k in 0..3 {
            let (pan, near) = self.flies[k];
            if near < 0.01 {
                continue;
            }
            self.buzz_wob[k] += (self.noise() * 0.02) / rate * 400.0;
            self.buzz_wob[k] *= 0.9999;
            let f0 = 190.0 + 25.0 * k as f32 + 40.0 * self.buzz_wob[k].clamp(-1.0, 1.0);
            let vib = 1.0 + 0.04 * (self.proj * 9.0 * std::f32::consts::TAU + k as f32).sin();
            self.buzz_ph[k] = (self.buzz_ph[k] + f0 * vib / rate).fract();
            let saw = self.buzz_ph[k] * 2.0 - 1.0;
            let fq = self.f(1100.0);
            let s = svf(&mut self.buzz_bp[k], saw, fq, 0.5) * near * 0.09;
            let p = (pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI;
            l += s * p.cos();
            r += s * p.sin();
        }
        // the projector in the booth: its intermittent's tick, sixteen a second, very faint
        self.proj += 1.0 / rate;
        let frame = (self.proj * 16.0).fract();
        if frame < 16.0 / rate {
            self.proj_env = 1.0;
        }
        self.proj_env *= (-1.0 / (0.004 * rate)).exp();
        let tick = self.noise() * self.proj_env * 0.012;
        (l + tick, r + tick * 0.8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_effect_sounds_and_ends() {
        for h in [
            Hit::Block { f: 900.0 },
            Hit::Snare,
            Hit::Sand,
            Hit::Slap,
            Hit::Crash,
            Hit::Chime { f: 523.0 },
            Hit::Whistle,
        ] {
            let mut rack = Rack::new(48_000.0);
            rack.hit(h, 0.5, 0.0);
            let mut peak = 0.0f32;
            for _ in 0..48_000 * 6 {
                let (mut l, mut r) = (0.0, 0.0);
                rack.render(&mut l, &mut r);
                peak = peak.max(l.abs());
            }
            assert!(peak > 0.01, "{h:?} silent: {peak}");
            assert!(rack.voices.is_empty(), "{h:?} never ended");
        }
    }
}
