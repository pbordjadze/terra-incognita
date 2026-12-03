//! The sound, as the BBC Radiophonic Workshop made sound for television in the teletext years: test
//! oscillators (sine and square, swept by hand), a ring modulator, filtered noise, and tape: everything goes
//! through a tape loop's echo with its wow. Driven by the page: each lemming that bolts is a squeak (a
//! sine flicked up and down, as a tape is spun), the runs' chatter as many as are running, the stoats a
//! low square through a wobbulator while they hunt and a ring-modulated stab when one catches, the owl a
//! deep hoot and the snow's thump as it plunges, the skuas a swept cry. Under it all the year's lemmings
//! as two oscillators a fifth apart, higher as they boom and sinking in the crash; each new winter the
//! BBC's 1 kHz pip, a long one in a peak. Behind, the set itself: the line output's whine at 15,625 Hz
//! and the hum of the fields at 50.

use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::voice::{pan, put, settled, soft, Ear, Glide, Noise, OnePole, Strike, Svf};
use toy_kit::Synth;

/// What the page tells the sound.
#[derive(Default)]
pub struct Ears {
    pub squeak: Ear,
    pub catch: Ear,
    pub hoot: Ear,
    pub plunge: Ear,
    pub call: Ear,
    pub press: Ear,
    pub pip: Ear,
    pub long_pip: Ear,
    /// where the last event was (-1 left .. 1 right)
    pub at: Ear,
    /// the year's lemmings (0..1, log), how many run (0..1), the stoats hunting (0..1), the wind (0..1)
    pub lemmings: Ear,
    pub running: Ear,
    pub hunting: Ear,
    pub wind: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A sine oscillator's phase.
#[derive(Default, Clone, Copy)]
struct Osc(f32);

impl Osc {
    fn sine(&mut self, hz: f32, sr: f32) -> f32 {
        self.0 = (self.0 + hz / sr).fract();
        (self.0 * TAU).sin()
    }
    fn square(&mut self, hz: f32, sr: f32) -> f32 {
        self.0 = (self.0 + hz / sr).fract();
        if self.0 < 0.5 {
            1.0
        } else {
            -1.0
        }
    }
}

/// The tape loop: a delay with its wow, fed back a little.
struct Tape {
    buf: Vec<f32>,
    w: usize,
    wow: Osc,
}

impl Tape {
    fn new() -> Tape {
        Tape {
            buf: vec![0.0; 48_000],
            w: 0,
            wow: Osc::default(),
        }
    }
    fn tick(&mut self, x: f32, sr: f32) -> f32 {
        let n = self.buf.len();
        let delay = (0.31 + 0.0015 * self.wow.sine(0.55, sr)) * sr.min(n as f32 / 0.4);
        let pos = (self.w as f32 - delay).rem_euclid(n as f32);
        let i = pos as usize % n;
        let f = pos.fract();
        let echo = self.buf[i] * (1.0 - f) + self.buf[(i + 1) % n] * f;
        self.buf[self.w] = settled(x + echo * 0.32);
        self.w = (self.w + 1) % n;
        echo
    }
}

struct Voice {
    ears: Arc<Ears>,
    sr: f32,
    noise: Noise,
    tape: Tape,
    // squeaks and the chatter
    squeak: Strike,
    squeak_osc: Osc,
    squeak_hz: f32,
    chatter: Strike,
    chatter_osc: Osc,
    chatter_hz: f32,
    // the stoats
    stoat_osc: Osc,
    wobble: Osc,
    stoat_lp: OnePole,
    hunt: Glide,
    catch: Strike,
    ring: [Osc; 2],
    // the owl and the snow
    hoot: Strike,
    hoot2: f32,
    hoot_osc: Osc,
    thump: Strike,
    thump_lp: OnePole,
    crunch: Strike,
    crunch_f: Svf,
    // the skuas
    cry: Strike,
    cry_osc: Osc,
    // the year
    drone: [Osc; 2],
    level: Glide,
    pitch: Glide,
    pip: Strike,
    pip_osc: Osc,
    // the wind, the set
    wind_f: Svf,
    wind: Glide,
    whine: Osc,
    hum: Osc,
    hum_lp: OnePole,
    pan: f32,
    t: f32,
}

impl Voice {
    fn new(ears: Arc<Ears>) -> Voice {
        Voice {
            ears,
            sr: 48_000.0,
            noise: Noise::new(0x1E44_1265),
            tape: Tape::new(),
            squeak: Strike::default(),
            squeak_osc: Osc::default(),
            squeak_hz: 2600.0,
            chatter: Strike::default(),
            chatter_osc: Osc::default(),
            chatter_hz: 2200.0,
            stoat_osc: Osc::default(),
            wobble: Osc::default(),
            stoat_lp: OnePole::default(),
            hunt: Glide::default(),
            catch: Strike::default(),
            ring: [Osc::default(); 2],
            hoot: Strike::default(),
            hoot2: f32::INFINITY,
            hoot_osc: Osc::default(),
            thump: Strike::default(),
            thump_lp: OnePole::default(),
            crunch: Strike::default(),
            crunch_f: Svf::default(),
            cry: Strike::default(),
            cry_osc: Osc::default(),
            drone: [Osc::default(); 2],
            level: Glide::default(),
            pitch: Glide { v: 0.3 },
            pip: Strike::default(),
            pip_osc: Osc::default(),
            wind_f: Svf::default(),
            wind: Glide::default(),
            whine: Osc::default(),
            hum: Osc::default(),
            hum_lp: OnePole::default(),
            pan: 0.0,
            t: 0.0,
        }
    }

    /// Takes the page's events, once a block.
    fn listen(&mut self) {
        let e = &self.ears;
        let at = e.at.get();
        if e.squeak.take() > 0.0 {
            self.squeak.start(0.003, 0.09);
            self.squeak_hz = 2300.0 + 900.0 * self.noise.uniform();
            self.pan = at;
        }
        if e.catch.take() > 0.0 {
            self.catch.start(0.002, 0.55);
            self.pan = at;
        }
        if e.hoot.take() > 0.0 {
            self.hoot.start(0.06, 0.45);
            self.hoot2 = 0.0;
        }
        if e.plunge.take() > 0.0 {
            self.thump.start(0.004, 0.35);
            self.pan = at;
        }
        if e.call.take() > 0.0 {
            self.cry.start(0.02, 0.4);
        }
        if e.press.take() > 0.0 {
            self.crunch.start(0.002, 0.22);
            self.pan = at;
        }
        if e.long_pip.take() > 0.0 {
            self.pip.start(0.003, 0.75);
        } else if e.pip.take() > 0.0 {
            self.pip.start(0.003, 0.12);
        }
    }

    fn creatures(&mut self) -> f32 {
        let sr = self.sr;
        let e = &self.ears;
        let running = e.running.get();
        // a squeak: a sine spun up and back down like a tape flicked under the thumb
        let age = self.squeak.age();
        let flick = if age.is_finite() {
            (age * 34.0).sin()
        } else {
            0.0
        };
        let s = self
            .squeak_osc
            .sine(self.squeak_hz * (1.0 + 0.25 * flick), sr)
            * self.squeak.tick(sr);
        // the chatter of running lemmings: pips, as many as run
        if !self.chatter.sounding() && self.noise.uniform() < running * 18.0 / sr {
            self.chatter.start(0.002, 0.035);
            self.chatter_hz = 1800.0 + 1400.0 * self.noise.uniform();
        }
        let ch = self.chatter_osc.sine(self.chatter_hz, sr) * self.chatter.tick(sr);
        // the stoats: a low square through the wobbulator, and the ring-modulated stab of a catch
        let hunt = self.hunt.to(e.hunting.get(), Glide::rate(0.4, sr));
        let wob = 1.0 + 0.09 * self.wobble.sine(6.5, sr);
        let sq = self.stoat_osc.square(68.0 * wob, sr);
        let st = self.stoat_lp.low(sq, 420.0, sr) * hunt * 0.11;
        let c = self.catch.tick(sr);
        let ring = self.ring[0].sine(440.0, sr) * self.ring[1].sine(1233.0, sr) * c * 0.35;
        s * 0.32 + ch * 0.16 + st + ring
    }

    fn above(&mut self) -> f32 {
        let sr = self.sr;
        // the owl's two hoots, deep
        if self.hoot2.is_finite() {
            self.hoot2 += 1.0 / sr;
            if self.hoot2 > 0.62 {
                self.hoot.start(0.06, 0.5);
                self.hoot2 = f32::INFINITY;
            }
        }
        let h = self.hoot_osc.sine(262.0, sr) * self.hoot.tick(sr) * 0.3;
        // the snow: a thump (noise through a closing low-pass) and a crunch (noise through a band)
        let n = self.noise.white();
        let th = self.thump.tick(sr);
        let thump = self.thump_lp.low(n, 120.0 + 900.0 * th, sr) * th * 0.9;
        let cr = self.crunch.tick(sr);
        let grit = if self.noise.uniform() < 0.08 {
            n * 3.0
        } else {
            n
        };
        let crunch = self.crunch_f.tick(grit, 2600.0, 0.6, sr).band * cr * 0.35;
        // a skua's cry: swept up with a fast vibrato
        let age = self.cry.age();
        let sweep = if age.is_finite() {
            1400.0 + 1500.0 * age.min(0.3)
        } else {
            1400.0
        };
        let cry = self
            .cry_osc
            .sine(sweep * (1.0 + 0.03 * (self.t * 38.0 * TAU).sin()), sr)
            * self.cry.tick(sr)
            * 0.16;
        h + thump + crunch + cry
    }

    fn year(&mut self) -> f32 {
        let sr = self.sr;
        let e = &self.ears;
        let lem = e.lemmings.get().clamp(0.0, 1.0);
        let level = self.level.to(0.04 + 0.5 * lem, Glide::rate(0.8, sr));
        let p = self.pitch.to(lem, Glide::rate(0.25, sr));
        let hz = 55.0 * 2f32.powf(p * 2.6);
        let trem = 1.0 + 0.12 * (self.t * 3.1 * TAU).sin();
        let d = (self.drone[0].sine(hz, sr) + 0.45 * self.drone[1].sine(hz * 1.5, sr))
            * level
            * trem
            * 0.12;
        let pip = self.pip_osc.sine(1000.0, sr) * self.pip.tick(sr) * 0.22;
        // the wind over the plateau: noise through a slowly turning band
        let w = self.wind.to(e.wind.get(), Glide::rate(1.5, sr));
        let n = self.noise.white();
        let gust = 0.6 + 0.4 * (self.t * 0.13 * TAU).sin() * (self.t * 0.071 * TAU).sin();
        let wind = self.wind_f.tick(n, 300.0 + 500.0 * gust, 1.2, sr).band * w * gust * 0.05;
        d + pip + wind
    }

    fn set(&mut self) -> f32 {
        let sr = self.sr;
        // the line output transformer's whine (a 625-line set scans 15,625 lines a second) and the fields' hum
        let whine = if sr > 32_000.0 {
            self.whine.sine(15_625.0, sr) * 0.004
        } else {
            0.0
        };
        let hum = self.hum_lp.low(self.hum.square(50.0, sr), 240.0, sr) * 0.012;
        whine + hum
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.sr = rate as f32;
        self.listen();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let near = self.creatures() + self.above();
            let year = self.year();
            let room = self.set();
            let dry = near + year;
            let echo = self.tape.tick(dry, self.sr);
            let (gl, gr) = pan(self.pan * 0.6);
            let l = soft((near * gl * 1.4 + year + echo * 0.45 + room) * 2.0);
            let r = soft((near * gr * 1.4 + year + echo * 0.45 + room) * 2.0);
            put(frame, l, r);
            self.t += 1.0 / self.sr;
            if self.t > 3600.0 {
                self.t -= 3600.0;
            }
        }
    }
}
