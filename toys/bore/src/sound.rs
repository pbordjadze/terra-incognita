//! The bore's sound, in its style's studio and year: *Little Tadpoles Looking for Mama* (Shanghai
//! Animation Film Studio, 1960) is scored by Wu Yingju (SOURCES.md); its instruments are not written down,
//! so the bore is played by a small Chinese folk ensemble of the kind, and the way the opera's percussion
//! plays a storm: the drum's roll that runs faster and faster as danger comes, the great gong when it
//! strikes. Here the roar of the bore as it comes up the river is the big drum's roll, its strokes closer
//! together and louder the nearer and higher the wall; where it breaks, the zither's strings are swept
//! down in a tremolo of white water; when it reaches the seawall beside us, the great gong (its pitch
//! sinking as it rings) and the cymbals; and the crowd's waiting is the bamboo flute's buzzing line, soft
//! while they wait and climbing as it nears. A finger dragging the moon plucks a zither string for each
//! day it passes, low and full at the springs, high and thin at the neaps.

use std::sync::Arc;
use toy_kit::voice::{sine, soft, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

/// The pentatonic gong mode on G (G A B D E), as semitones above G2.
const MODE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
const G2: f32 = 98.0;

/// A step of the mode (0 = G2, 5 = G3, …).
fn step_hz(step: i32) -> f32 {
    let o = step.div_euclid(5);
    G2 * 2f32.powf(o as f32 + MODE[step.rem_euclid(5) as usize] / 12.0)
}

/// What the sound hears.
#[derive(Default)]
struct Ears {
    /// the roar (0..1), the breaking (0..1), the crowd's waiting (0..1), where the bore is (-1..1)
    roar: Ear,
    hiss: Ear,
    crowd: Ear,
    pan: Ear,
    /// the wall beside us struck since the sound last looked, and how hard (0..1)
    strikes: Ear,
    strike: Ear,
    /// days the moon was dragged past since the sound last looked, and the last one's spring (0 neap ..
    /// 1 spring)
    days: Ear,
    spring: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Ears>);

impl Sound {
    /// The roar (0..1), the breaking hiss (0..1), the crowd (0..1), and where along left and right the
    /// bore is (-1..1).
    pub fn set(&self, roar: f32, hiss: f32, crowd: f32, pan: f32) {
        let e = &self.0;
        e.roar.set(roar);
        e.hiss.set(hiss);
        e.crowd.set(crowd);
        e.pan.set(pan);
    }
    /// The bore reaching the wall beside us, this hard (0..1).
    pub fn strike(&self, hard: f32) {
        self.0.strike.set(hard);
        self.0.strikes.add(1.0);
    }
    /// The moon dragged past `n` days: how near a spring tide the last is (0 neap .. 1 spring).
    pub fn days(&self, n: u32, spring: f32) {
        self.0.spring.set(spring);
        self.0.days.add(n as f32);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Box::new(Ensemble::new(self.0.clone()))
    }
}

/// A plucked zither string: a few partials, the left hand pressing its pitch up a little after the pluck.
#[derive(Default, Clone, Copy)]
struct Pluck {
    ph: [f32; 3],
    hz: f32,
    amp: f32,
    t: f32,
    pan: f32,
    bend: f32,
    /// seconds to fall to a third
    ring: f32,
}

impl Pluck {
    fn tick(&mut self, dt: f32) -> f32 {
        if self.amp == 0.0 {
            return 0.0;
        }
        let press = 1.0 + self.bend * (1.0 - (-self.t / 0.12).exp());
        let mut s = 0.0;
        for (k, (ph, w)) in self.ph.iter_mut().zip([1.0, 0.45, 0.2]).enumerate() {
            *ph = (*ph + self.hz * press * (k + 1) as f32 * dt).fract();
            s += sine(*ph) * w * (-self.t * (1.5 + 2.5 * k as f32)).exp();
        }
        let attack = (self.t / 0.002).min(1.0);
        self.t += dt;
        let env = (-self.t / self.ring).exp() * self.amp;
        if env < 1e-5 {
            self.amp = 0.0;
        }
        s * env * attack
    }
}

/// The great gong: a few inharmonic modes, the whole sinking in pitch as it rings, and the cymbals' wash.
#[derive(Default)]
struct Gong {
    ph: [f32; 4],
    amp: f32,
    t: f32,
    wash: Svf,
}

const GONG_HZ: f32 = 140.0;
const GONG_MODES: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 2.2),
    (1.47, 0.6, 1.4),
    (2.09, 0.45, 0.9),
    (2.76, 0.3, 0.6),
];

impl Gong {
    fn tick(&mut self, noise: f32, sr: f32) -> f32 {
        if self.amp == 0.0 {
            return 0.0;
        }
        let dt = 1.0 / sr;
        // the opera's great gong falls in pitch as it rings
        let sink = 1.0 - 0.12 * (1.0 - (-self.t / 0.5).exp());
        let mut s = 0.0;
        for (ph, (r, w, d)) in self.ph.iter_mut().zip(GONG_MODES) {
            *ph = (*ph + GONG_HZ * r * sink * dt).fract();
            s += sine(*ph) * w * (-self.t / d).exp();
        }
        let cym = self.wash.tick(noise, 6500.0, 0.6, sr).high * (-self.t / 0.45).exp() * 0.5;
        let attack = (self.t / 0.003).min(1.0);
        self.t += dt;
        // rung out: the first mode under a hundred-thousandth
        if (-self.t / GONG_MODES[0].2).exp() * self.amp < 1e-5 {
            self.amp = 0.0;
            self.wash = Svf::default();
        }
        (s * 0.5 + cym) * self.amp * attack
    }
}

/// The big drum: one membrane, ringing, each stroke a kick to it (so strokes ring on under each other
/// as on a real drum), its pitch sprung up by the stroke and falling to its rest, and the stick's slap.
#[derive(Default, Clone, Copy)]
struct Drum {
    /// the membrane's motion (a turning phasor), seconds since the last stroke and how hard it was
    re: f32,
    im: f32,
    t: f32,
    amp: f32,
    skin: OnePole,
}

impl Drum {
    fn strike(&mut self, amp: f32) {
        self.im += amp;
        self.t = 0.0;
        self.amp = amp;
    }
    fn tick(&mut self, noise: f32, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let hz = 62.0 * (1.0 + 0.6 * (-self.t / 0.03).exp());
        let w = std::f32::consts::TAU * hz / sr;
        let r = (-1.0 / (0.22 * sr)).exp();
        let (c, s) = (w.cos() * r, w.sin() * r);
        let (re, im) = (self.re, self.im);
        self.re = re * c - im * s;
        self.im = re * s + im * c;
        if self.re.abs() + self.im.abs() < 1e-7 {
            self.re = 0.0;
            self.im = 0.0;
        }
        let mut slap = 0.0;
        if self.t < 0.08 {
            slap = self.skin.low(noise, 900.0, sr) * (-self.t / 0.012).exp() * self.amp;
        } else if self.t < 0.08 + dt {
            self.skin = OnePole::default();
        }
        self.t += dt;
        self.im + slap * 2.0
    }
}

pub struct Ensemble {
    ears: Arc<Ears>,
    noise: Noise,
    roar: f32,
    hiss: f32,
    crowd: f32,
    pan: f32,
    /// the drum: time to its next stroke, and the drum
    drum_next: f32,
    big_drum: Drum,
    /// strokes struck, for the tests
    struck: u32,
    /// the zither: its strings, the next to pluck, and the tremolo's next pluck and place in its sweep;
    /// the moon's days still to pluck and the wait to the next
    strings: [Pluck; 16],
    days_left: u32,
    day_wait: f32,
    day_step: i32,
    day_amp: f32,
    next_string: usize,
    trem_next: f32,
    trem_step: i32,
    gong: Gong,
    /// the flute: its note, phase, breath and the membrane's buzz, and the next note's time
    flute_hz: f32,
    flute_want: f32,
    flute_ph: f32,
    flute_level: f32,
    flute_next: f32,
    flute_step: i32,
    buzz: Svf,
    breath: Svf,
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

impl Ensemble {
    fn new(ears: Arc<Ears>) -> Ensemble {
        Ensemble {
            ears,
            noise: Noise::new(0x1960_7AD0),
            roar: 0.0,
            hiss: 0.0,
            crowd: 0.0,
            pan: 0.0,
            drum_next: 0.0,
            big_drum: Drum {
                t: 9.0,
                ..Drum::default()
            },
            struck: 0,
            strings: [Pluck::default(); 16],
            days_left: 0,
            day_wait: 0.0,
            day_step: 0,
            day_amp: 0.0,
            next_string: 0,
            trem_next: 0.0,
            trem_step: 14,
            gong: Gong::default(),
            flute_hz: 0.0,
            flute_want: 0.0,
            flute_ph: 0.0,
            flute_level: 0.0,
            flute_next: 0.0,
            flute_step: 10,
            buzz: Svf::default(),
            breath: Svf::default(),
        }
    }

    fn pluck(&mut self, step: i32, amp: f32, pan: f32, bend: f32, ring: f32) {
        self.strings[self.next_string] = Pluck {
            ph: [0.0; 3],
            hz: step_hz(step),
            amp,
            t: 0.0,
            pan,
            bend,
            ring,
        };
        self.next_string = (self.next_string + 1) % self.strings.len();
    }

    fn drum(&mut self, dt: f32) -> f32 {
        // the roll: from a stroke a second as it is first heard to a dozen and more as it arrives
        if self.roar > 0.02 {
            self.drum_next -= dt;
            if self.drum_next <= 0.0 {
                let r = self.roar.min(1.0);
                self.drum_next += 1.0 / (1.0 + 15.0 * r * r);
                // (each kick a little less as the roll packs, so it swells rather than piles up)
                self.big_drum
                    .strike((0.25 + 0.75 * r) * (0.35 + 0.65 / (1.0 + 2.0 * r)));
                self.struck += 1;
            }
        } else {
            self.drum_next = 0.0;
        }
        let n = self.noise.white();
        self.big_drum.tick(n, 1.0 / dt) * self.roar.min(1.0).sqrt()
    }

    fn flute(&mut self, dt: f32, sr: f32) -> f32 {
        // the flute is the crowd's waiting, soft while they wait and fuller as the bore comes, its phrase
        // climbing as it nears
        let want_level = ((self.crowd - 0.1) / 0.65).clamp(0.0, 1.0);
        self.flute_level += (want_level - self.flute_level) * (dt / 0.4).min(1.0);
        if self.flute_level < 1e-4 && want_level == 0.0 {
            self.flute_level = 0.0;
            self.flute_hz = 0.0;
            self.buzz = Svf::default();
            self.breath = Svf::default();
            return 0.0;
        }
        self.flute_next -= dt;
        if self.flute_next <= 0.0 || self.flute_want == 0.0 {
            // a note each half second or so, rising a step more often than not, from the roar's height
            let r = self.noise.white();
            let base = 10 + (self.roar.min(1.0) * 6.0) as i32;
            self.flute_step = if r > -0.3 {
                (self.flute_step + 1).min(base + 3)
            } else {
                (self.flute_step - 1).max(base - 2)
            };
            self.flute_want = step_hz(self.flute_step);
            if self.flute_hz == 0.0 {
                self.flute_hz = self.flute_want;
            }
            self.flute_next = 0.45 + 0.25 * (r * 0.5 + 0.5);
        }
        // a slide into each note, as the fingers lift
        self.flute_hz += (self.flute_want - self.flute_hz) * (dt / 0.04).min(1.0);
        self.flute_ph = (self.flute_ph + self.flute_hz * dt).fract();
        let tone = sine(self.flute_ph)
            + 0.3 * sine(self.flute_ph * 2.0)
            + 0.12 * sine(self.flute_ph * 3.0);
        // the dizi's membrane buzzing over the tone, and the breath
        let buzz = self.buzz.tick(tone * tone * tone, 3000.0, 0.4, sr).band * 0.6;
        let breath = self.breath.tick(self.noise.white(), 2200.0, 1.0, sr).band * 0.08;
        (tone * 0.5 + buzz + breath) * self.flute_level * 0.12
    }
}

impl Synth for Ensemble {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let dt = 1.0 / sr;
        let e = self.ears.clone();
        let roar = clean(e.roar.get()).clamp(0.0, 1.0);
        let hiss = clean(e.hiss.get()).clamp(0.0, 1.0);
        let crowd = clean(e.crowd.get()).clamp(0.0, 1.0);
        let pan = clean(e.pan.get()).clamp(-1.0, 1.0);
        // the wall beside us struck: the gong, as hard as it was struck
        if e.strikes.take() >= 1.0 {
            let hard = clean(e.strike.get()).clamp(0.0, 1.0);
            self.gong = Gong {
                amp: 0.3 + 0.7 * hard,
                ..Gong::default()
            };
        }
        // the moon dragged: a string for each day passed, one after another
        let days = e.days.take().clamp(0.0, 30.0) as u32;
        if days > 0 {
            let spring = clean(e.spring.get()).clamp(0.0, 1.0);
            self.days_left = (self.days_left + days).min(30);
            self.day_step = 4 + ((1.0 - spring) * 8.0).round() as i32;
            self.day_amp = 0.2 + 0.25 * spring;
        }
        let k = Glide(dt / 0.25);
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            self.roar = k.to(self.roar, roar);
            self.hiss = k.to(self.hiss, hiss);
            self.crowd = k.to(self.crowd, crowd);
            self.pan = k.to(self.pan, pan);
            // the days the moon passed, plucked one after another, each a step from the last
            if self.days_left > 0 {
                self.day_wait -= dt;
                if self.day_wait <= 0.0 {
                    self.day_wait = 0.045;
                    self.days_left -= 1;
                    let step = self.day_step + (self.days_left % 2) as i32;
                    self.pluck(step, self.day_amp, 0.0, 0.03, 0.9);
                }
            } else {
                self.day_wait = 0.0;
            }
            // the breaking: the zither's strings swept down in tremolo, as fast as it breaks
            if self.hiss > 0.05 {
                self.trem_next -= dt;
                if self.trem_next <= 0.0 {
                    self.trem_next += 1.0 / (4.0 + 22.0 * self.hiss);
                    self.trem_step -= 1;
                    if self.trem_step < 5 {
                        self.trem_step = 14;
                    }
                    let p = self.pan + 0.3 * self.noise.white();
                    self.pluck(self.trem_step, 0.06 + 0.12 * self.hiss, p, 0.0, 0.25);
                }
            }
            let mut zither = [0.0f32; 2];
            for s in self.strings.iter_mut() {
                let y = s.tick(dt);
                zither[0] += y * (0.5 - 0.4 * s.pan);
                zither[1] += y * (0.5 + 0.4 * s.pan);
            }
            let drum = self.drum(dt) * 0.35;
            let n = self.noise.white();
            let gong = self.gong.tick(n, sr) * 0.35;
            let flute = self.flute(dt, sr);
            let (gl, gr) = (0.5 - 0.35 * self.pan, 0.5 + 0.35 * self.pan);
            let left = soft((drum + gong) * gl * 2.0 + zither[0] + flute * 1.1);
            let right = soft((drum + gong) * gr * 2.0 + zither[1] + flute * 0.9);
            if channels >= 2 {
                out[f * channels] = left;
                out[f * channels + 1] = right;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (left + right);
            }
        }
    }
}

/// A one-pole follower with a fixed rate a sample (its value snapped once it arrives).
#[derive(Clone, Copy)]
struct Glide(f32);

impl Glide {
    fn to(self, now: f32, target: f32) -> f32 {
        let v = now + (target - now) * self.0.min(1.0);
        if (v - target).abs() < 1e-6 {
            target
        } else {
            v
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(buf: &[f32]) -> f32 {
        (buf.iter().map(|v| v * v).sum::<f32>() / buf.len() as f32).sqrt()
    }

    #[test]
    fn a_dragged_moon_is_heard_at_once() {
        let s = Sound::default();
        let mut v = s.synth();
        let mut buf = vec![0.0f32; 2 * 2048];
        v.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) < 1e-6);
        s.days(1, 1.0);
        v.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 0.01, "{}", rms(&buf));
    }

    #[test]
    fn the_roll_quickens_as_the_bore_comes() {
        let strokes = |roar: f32| {
            let s = Sound::default();
            s.set(roar, 0.0, 0.0, 0.0);
            let mut v = Ensemble::new(s.0.clone());
            v.roar = roar;
            for _ in 0..48_000 * 4 {
                v.drum(1.0 / 48_000.0);
            }
            v.struck
        };
        assert!(
            strokes(1.0) > strokes(0.2) * 4,
            "{} {}",
            strokes(1.0),
            strokes(0.2)
        );
    }

    #[test]
    fn the_wall_struck_sounds_the_gong_and_it_rings_out_to_nothing() {
        let s = Sound::default();
        let mut v = Ensemble::new(s.0.clone());
        let mut buf = vec![0.0f32; 2 * 4800];
        s.strike(0.5);
        v.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 0.02, "{}", rms(&buf));
        let mut last = 1.0;
        for _ in 0..400 {
            v.render(&mut buf, 2, 48_000.0);
            last = rms(&buf);
        }
        assert!(v.gong.amp == 0.0 && last == 0.0, "{last}");
    }

    #[test]
    fn the_whole_stays_in_bounds_when_everything_sounds() {
        let s = Sound::default();
        let mut v = s.synth();
        let mut buf = vec![0.0f32; 2 * 4800];
        s.set(1.0, 1.0, 1.0, 0.5);
        s.strike(1.0);
        for _ in 0..40 {
            s.days(3, 0.5);
            v.render(&mut buf, 2, 48_000.0);
            assert!(buf.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        }
    }
}
