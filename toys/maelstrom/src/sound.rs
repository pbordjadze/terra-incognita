//! The race heard as the Polish Radio Experimental Studio would have made it, live from the vortices. The
//! Studio (Warsaw, from 1957) began with a tone generator, a rectangular pulse generator, high- and low-pass
//! filters, two tape recorders and a small mixing desk with limiters, and its engineers made the rest by
//! hand on tape: played backward and at other speeds, multiplied in reverberation, cut and joined
//! (SOURCES.md). So: the race is noise through the filters, its pitch and colour the current's; each big
//! whirlpool is a tone from the generator, as high as it spins fast, so two that merge glide into one
//! lower tone; a whirlpool's eye pulling down is a gulp of the pulse generator under the low-pass; a
//! finger in the water is the pulse generator ticking through the second machine's echo, a vortex shed a
//! blip; eiders coming down are a struck cymbal slowed on tape (the Studio's first piece was a study of one
//! cymbal stroke) and their crooning a hand on the generator's dial. Everything goes onto tape, with its
//! wow, and as the tide slackens the capstan slows, the whole studio sagging in pitch, until it turns. The
//! challenge plays on the same machines: blips for its count-in and each whirlpool passed, a gulp when one
//! takes the boat.

use std::sync::Arc;
use toy_kit::voice::{pan, put, sine, soft, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// How many whirlpools have a voice.
pub const VOICES: usize = 6;

#[derive(Default)]
pub struct Shared {
    /// the current, 0..1 of its strongest
    pub race: Ear,
    /// the tape's speed (1 at full flow)
    pub capstan: Ear,
    /// each voice: its pitch (Hz), loudness and place (-1 left .. 1 right)
    pub hz: [Ear; VOICES],
    pub amp: [Ear; VOICES],
    pub pan: [Ear; VOICES],
    /// how often its arms come round (Hz): each time, the generator's key is tapped
    pub rate: [Ear; VOICES],
    /// a finger in the water: how fast the water goes past it (0..1)
    pub finger: Ear,
    pub sheds: Ear,
    pub gulps: Ear,
    pub landings: Ear,
    pub dives: Ear,
    pub merges: Ear,
    pub turns: Ear,
    /// the challenge: a beat of its count-in, a whirlpool passed, the boat taken, a new best
    pub beat: Ear,
    pub passed: Ear,
    pub taken: Ear,
    pub best: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Shared>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        let _ = sine(0.0);
        Box::new(Studio::new(self.0.clone()))
    }
}

/// A struck event's envelope: a short rise, an exponential fall.
#[derive(Clone, Copy, Default)]
struct Hit {
    age: f32,
    len: f32,
    gain: f32,
}

impl Hit {
    fn strike(&mut self, len: f32, gain: f32) {
        *self = Hit {
            age: 0.0,
            len,
            gain,
        };
    }
    fn tick(&mut self, sr: f32) -> f32 {
        if self.len <= 0.0 || self.age > self.len * 1.5 {
            return 0.0;
        }
        self.age += 1.0 / sr;
        if self.age < 0.0 {
            return 0.0;
        }
        let rise = (self.age / 0.004).min(1.0);
        rise * (-6.9 * self.age / self.len).exp() * self.gain
    }
    fn sounding(&self) -> bool {
        self.len > 0.0 && self.age <= self.len * 1.5
    }
}

/// A tape delay line (the second machine's echo, the reverberation's combs, the wow).
struct Line {
    buf: Vec<f32>,
    at: usize,
}

impl Line {
    fn new(n: usize) -> Line {
        Line {
            buf: vec![0.0; n.max(4)],
            at: 0,
        }
    }
    fn write(&mut self, x: f32) {
        self.at = (self.at + 1) % self.buf.len();
        self.buf[self.at] = x;
    }
    /// What was written `d` samples ago (fractional).
    fn read(&self, d: f32) -> f32 {
        let n = self.buf.len();
        let d = d.clamp(1.0, (n - 2) as f32);
        let i = d as usize;
        let f = d - i as f32;
        let a = self.buf[(self.at + n - i) % n];
        let b = self.buf[(self.at + n - i - 1) % n];
        a + (b - a) * f
    }
}

struct Studio {
    s: Arc<Shared>,
    noise: Noise,
    noise2: Noise,
    rft: [Svf; 2],
    rumble: OnePole,
    race: Glide,
    capstan: Glide,
    phase: [f32; VOICES],
    hz: [Glide; VOICES],
    amp: [Glide; VOICES],
    pan: [Glide; VOICES],
    gate: [f32; VOICES],
    key: [Hit; VOICES],
    finger: Glide,
    rush: Svf,
    pulse: f32,
    hp: Svf,
    gulp: Hit,
    gulp_ph: f32,
    gulp_lp: OnePole,
    blip: Hit,
    blip_ph: f32,
    cymbal: Hit,
    cym_ph: [f32; 6],
    cym_hp: Svf,
    croon: Hit,
    croon_ph: f32,
    dive: Hit,
    dive_ph: f32,
    turn: Hit,
    wow: Line,
    /// seconds played (f64: an f32 stops advancing by one sample after about 8 minutes)
    t: f64,
    echo: Line,
    echo_lp: OnePole,
    combs: [Line; 3],
    comb_lp: [OnePole; 3],
    sr: f32,
}

impl Studio {
    fn new(s: Arc<Shared>) -> Studio {
        Studio {
            s,
            noise: Noise::new(0x5A17),
            noise2: Noise::new(0x7E57),
            rft: [Svf::default(); 2],
            rumble: OnePole::default(),
            race: Glide::default(),
            capstan: Glide { v: 1.0 },
            phase: [0.0; VOICES],
            hz: [Glide { v: 200.0 }; VOICES],
            amp: [Glide::default(); VOICES],
            pan: [Glide::default(); VOICES],
            gate: [0.0; VOICES],
            key: [Hit::default(); VOICES],
            finger: Glide::default(),
            rush: Svf::default(),
            pulse: 0.0,
            hp: Svf::default(),
            gulp: Hit::default(),
            gulp_ph: 0.0,
            gulp_lp: OnePole::default(),
            blip: Hit::default(),
            blip_ph: 0.0,
            cymbal: Hit::default(),
            cym_ph: [0.0; 6],
            cym_hp: Svf::default(),
            croon: Hit::default(),
            croon_ph: 0.0,
            dive: Hit::default(),
            dive_ph: 0.0,
            turn: Hit::default(),
            wow: Line::new(4096),
            t: 0.0,
            echo: Line::new(48_000),
            echo_lp: OnePole::default(),
            combs: [Line::new(4096), Line::new(4096), Line::new(4096)],
            comb_lp: [OnePole::default(); 3],
            sr: 48_000.0,
        }
    }

    /// Takes the simulation's events since the last block.
    fn events(&mut self) {
        let s = self.s.clone();
        if s.gulps.take() > 0.0 {
            self.gulp.strike(0.45, 1.0);
        }
        if s.sheds.take() > 0.0 {
            self.blip.strike(0.12, 1.0);
            self.blip_ph = 0.0;
        }
        if s.landings.take() > 0.0 {
            self.cymbal.strike(3.2, 1.0);
            self.croon.strike(1.6, 1.0);
            self.croon.age = -0.55;
        }
        if s.dives.take() > 0.0 {
            self.dive.strike(0.5, 1.0);
        }
        if s.merges.take() > 0.0 && !self.gulp.sounding() {
            self.gulp.strike(0.3, 0.6);
        }
        if s.turns.take() > 0.0 {
            self.turn.strike(2.5, 1.0);
        }
        // the challenge on the same machines: the count-in and each whirlpool passed a blip, the boat
        // taken the deepest gulp and the tape sagging, a best the slowed cymbal
        if s.beat.take() > 0.0 || s.passed.take() > 0.0 {
            self.blip.strike(0.18, 1.0);
            self.blip_ph = 0.0;
        }
        if s.taken.take() > 0.0 {
            self.gulp.strike(0.9, 1.0);
            self.turn.strike(2.5, 1.0);
        }
        if s.best.take() > 0.0 {
            self.cymbal.strike(3.2, 1.0);
        }
    }

    /// The race: noise through the band of the filters, and its rumble, wide.
    fn race(&mut self, race: f32, cap: f32) -> (f32, f32) {
        let sr = self.sr;
        let centre = (180.0 + 900.0 * race) * cap;
        let a = self.rft[0].tick(self.noise.white(), centre, 0.9, sr).band;
        let b = self.rft[1]
            .tick(self.noise2.white(), centre * 1.13, 0.9, sr)
            .band;
        let r = self.rumble.low(self.noise.white(), 60.0 * cap, sr) * 6.0;
        let g = race.powf(1.5);
        ((a * 0.5 + r) * g * 0.28, (b * 0.5 + r) * g * 0.28)
    }

    /// The generator's tones, one a whirlpool (a sine with a little of its octave, as a valve oscillator
    /// gives): its key tapped each time the whirlpool's arms come round, so the race is heard turning,
    /// and under the taps a faint hum of the tone held.
    fn tones(&mut self, cap: f32) -> (f32, f32) {
        let sr = self.sr;
        let (mut l, mut r) = (0.0, 0.0);
        let rate = Glide::rate(0.25, sr);
        for i in 0..VOICES {
            let hz = self.hz[i].to(self.s.hz[i].get().clamp(40.0, 2000.0), rate);
            let amp = self.amp[i].to(self.s.amp[i].get().clamp(0.0, 1.0), rate);
            let p = self.pan[i].to(self.s.pan[i].get().clamp(-1.0, 1.0), rate);
            self.phase[i] = (self.phase[i] + hz * cap / sr).fract();
            self.gate[i] += self.s.rate[i].get().clamp(0.0, 8.0) * cap / sr;
            if self.gate[i] >= 1.0 {
                self.gate[i] -= self.gate[i].floor();
                if amp > 0.02 {
                    self.key[i].strike(0.22, amp);
                }
            }
            let ph = self.phase[i];
            let env = self.key[i].tick(sr) + 0.12 * amp;
            let x = (sine(ph) + 0.12 * sine(ph * 2.0)) * env * 0.2;
            let (gl, gr) = pan(p * 0.8);
            l += x * gl;
            r += x * gr;
        }
        (l, r)
    }

    /// The struck and swept events, mono.
    fn hits(&mut self, finger: f32, cap: f32) -> f32 {
        let sr = self.sr;
        // the pulse generator, ticking as fast as the water past the finger, through the high-pass
        self.pulse += (5.0 + 34.0 * finger) * cap / sr;
        let tick = if self.pulse >= 1.0 {
            self.pulse -= 1.0;
            1.0
        } else {
            0.0
        };
        let ticks = self.hp.tick(tick * finger.sqrt(), 1600.0, 0.3, sr).high * 2.2;
        // and the water tearing past it: noise through a band that rises with its speed
        let rush = self
            .rush
            .tick(self.noise2.white(), 700.0 + 2600.0 * finger, 0.5, sr)
            .band
            * finger
            * 0.45;
        // a vortex shed: a blip swept down by hand
        let b = self.blip.tick(sr);
        let bhz = 900.0 - 600.0 * (self.blip.age / 0.12).min(1.0);
        self.blip_ph = (self.blip_ph + bhz * cap / sr).fract();
        let blip = sine(self.blip_ph) * b * 0.5;
        // a gulp: rectangular pulses falling in pitch under the low-pass
        let g = self.gulp.tick(sr);
        let ghz = (95.0 - 60.0 * (self.gulp.age / 0.45).min(1.0)) * cap;
        self.gulp_ph = (self.gulp_ph + ghz / sr).fract();
        let sq = if self.gulp_ph < 0.3 { 1.0 } else { -0.43 };
        let gulp = self.gulp_lp.low(sq, 220.0, sr) * g * 0.6;
        // the cymbal, slowed on tape: inharmonic partials and a hiss, an octave down and long
        let c = self.cymbal.tick(sr);
        let mut cym = 0.0;
        if c > 1e-4 {
            for (k, ratio) in [1.0f32, 1.47, 2.09, 2.56, 3.17, 4.24]
                .into_iter()
                .enumerate()
            {
                self.cym_ph[k] = (self.cym_ph[k] + 170.0 * ratio * cap / sr).fract();
                cym += if self.cym_ph[k] < 0.5 { 1.0 } else { -1.0 };
            }
            let hiss = self.cym_hp.tick(self.noise2.white(), 2400.0, 0.7, sr).high;
            cym = (cym * 0.05 + hiss * 0.35) * c * 0.5;
        }
        // the eider's crooning: the generator's dial turned up and back ("ah-OO")
        let cr = self.croon.tick(sr);
        let u = (self.croon.age / 0.9).clamp(0.0, 1.0);
        let chz = 260.0 + 190.0 * (u * 3.0).min(1.0) - 110.0 * ((u - 0.4) / 0.6).max(0.0);
        self.croon_ph = (self.croon_ph + chz * (1.0 + 0.01 * lfo(self.t, 6.0)) / sr).fract();
        let croon = if self.croon.age > 0.0 && self.croon.age < 0.9 {
            sine(self.croon_ph) * cr * 0.22 * (1.0 - u)
        } else {
            0.0
        };
        // a dive: a tone played backward on the tape, swelling and cut off
        let d = self.dive.tick(sr);
        self.dive_ph = (self.dive_ph + 520.0 * cap / sr).fract();
        let dive = if self.dive.sounding() {
            let rev = (self.dive.age / 0.5).min(1.0);
            sine(self.dive_ph) * rev * rev * 0.2 * (d > 0.0) as u8 as f32
        } else {
            0.0
        };
        ticks + rush + blip + gulp + cym + croon + dive
    }
}

impl Synth for Studio {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.sr = rate as f32;
        let sr = self.sr;
        self.events();
        let race_to = self.s.race.get().clamp(0.0, 1.0);
        let cap_to = self.s.capstan.get().clamp(0.3, 1.2);
        let finger_to = self.s.finger.get().clamp(0.0, 1.0);
        let slow = Glide::rate(0.6, sr);
        for frame in out.chunks_mut(channels.max(1)) {
            self.t += 1.0 / sr as f64;
            let race = self.race.to(race_to, slow);
            // the tide's turn: the capstan dragged to a stop and let go again
            let turn = self.turn.tick(sr);
            let cap = self.capstan.to(cap_to * (1.0 - 0.6 * turn), slow);
            let finger = self.finger.to(finger_to, Glide::rate(0.05, sr));
            let (rl, rr) = self.race(race, cap);
            let (tl, tr) = self.tones(cap);
            let h = self.hits(finger, cap);
            // onto tape: its wow and flutter, its saturation
            let mono = tl + tr + h;
            self.wow.write(mono);
            let wobble = 120.0 + 40.0 * lfo(self.t, 0.53) + 8.0 * lfo(self.t, 7.1);
            let taped = soft(self.wow.read(wobble) * 1.4) / 1.4;
            // the second machine's echo, darker each time round
            let e = self.echo.read(0.36 * sr);
            let fed = self.echo_lp.low(taped * 0.6 + e * 0.42, 2600.0, sr);
            self.echo.write(fed);
            // multiplied reverberation: three combs
            let mut rev = 0.0;
            for (k, d) in [0.0297f32, 0.0371, 0.0411].into_iter().enumerate() {
                let y = self.combs[k].read(d * sr);
                let z = self.comb_lp[k].low(taped + y * 0.72, 3500.0, sr);
                self.combs[k].write(z);
                rev += y;
            }
            let wet = taped * 0.8 + e * 0.32 + rev * 0.12;
            let (l, r) = (
                soft((rl + tl * 0.3 + wet) * 0.9),
                soft((rr + tr * 0.3 + wet) * 0.9),
            );
            put(frame, l, r);
        }
    }
}

/// A slow sine at `hz` after `t` seconds, its phase taken in f64 so it never stalls.
fn lfo(t: f64, hz: f64) -> f32 {
    sine((t * hz).fract() as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tape_still_wobbles_after_an_hour() {
        let sr = 48_000.0f64;
        let t = 3600.0;
        let a = lfo(t, 7.1);
        let b = lfo(t + 40.0 / sr, 7.1);
        assert!((a - b).abs() > 1e-4, "{a} {b}");
    }
}
