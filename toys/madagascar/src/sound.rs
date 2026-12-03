//! The sound, all made live from the troop (`troop::Heard`), in the voice of the Schnellseher's own years
//! and halls (Berlin, 1887; coin-in-the-slot from 1891):
//!
//! - the machine: the induction coil's hammer buzzing behind the wall, the dry crack of each spark as a
//!   picture comes round, and the big disc's hum as it turns;
//! - the comb of a disc musical box (the Symphonion, Leipzig, from 1885), tuned to a pentatonic scale: every
//!   foot landing on the sand plucks a tooth, each sifaka its own little figure up the comb, so a crossing
//!   plays a tune; a tooth plucked again while it still rings buzzes on its damper, as worn boxes do;
//! - the sifakas' own: the soft thud of a landing on sand, the scrape of hands on bark, and their alarm,
//!   the sneezing "tchi-fak" that gave them their name, at danger on the ground.

use std::sync::Arc;
use toy_kit::voice::{pan, put, rest, sine, soft, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// The comb's teeth: G major pentatonic from G4, three octaves.
pub const TEETH: usize = 16;
const STEPS: [f32; TEETH] = [
    0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 19.0, 21.0, 24.0, 26.0, 28.0, 31.0, 33.0, 36.0,
];

struct Ears {
    plucks: [Ear; TEETH],
    pans: [Ear; TEETH],
    thump: Ear,
    calls: Ear,
    call_pan: Ear,
    scrapes: Ear,
    /// pictures a second (the spark's rate)
    hz: Ear,
}

impl Default for Ears {
    fn default() -> Self {
        Ears {
            plucks: Default::default(),
            pans: Default::default(),
            thump: Ear::default(),
            calls: Ear::default(),
            call_pan: Ear::default(),
            scrapes: Ear::default(),
            hz: Ear::default(),
        }
    }
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Ears>);

impl Sound {
    pub fn hear(&self, h: &crate::troop::Heard, hz: f32) {
        let e = &self.0;
        for &(tooth, v, p) in h.plucks.iter().take(h.n_plucks) {
            let t = tooth.min(TEETH - 1);
            e.plucks[t].add(v.clamp(0.0, 1.0));
            e.pans[t].set(p.clamp(-1.0, 1.0));
        }
        if h.thump > 0.0 {
            e.thump.add(h.thump.min(2.0));
        }
        if h.calls > 0 {
            e.calls.add(h.calls as f32);
            e.call_pan.set(h.call_pan);
        }
        if h.scrapes > 0 {
            e.scrapes.add(h.scrapes as f32);
        }
        e.hz.set(hz);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            noise: Noise::new(0x51FA_CA00),
            teeth: [Tooth::default(); TEETH],
            thump: 0.0,
            thump_ph: 0.0,
            thump_lp: OnePole::default(),
            call: Call::default(),
            calls_queued: 0.0,
            scrape: 0.0,
            scrape_f: Svf::default(),
            spark_ph: 0.0,
            spark: 0.0,
            spark_hp: OnePole::default(),
            coil_ph: 0.0,
            disc_ph: 0.0,
            whir: OnePole::default(),
            hz: Glide::default(),
            air: [OnePole::default(), OnePole::default()],
        })
    }
}

/// One steel tooth: its fundamental and its second bending mode (about 6.3 times higher, short-lived),
/// a click as the star wheel lets it go, and the damper's buzz when it is caught still ringing.
#[derive(Clone, Copy, Default)]
struct Tooth {
    ph: [f32; 2],
    amp: [f32; 2],
    buzz: f32,
    pan: f32,
}

#[derive(Default)]
struct Call {
    age: f32,
    on: bool,
    pan: f32,
    tchi: Svf,
    fak: [Svf; 2],
    buzz_ph: f32,
    pitch: f32,
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    teeth: [Tooth; TEETH],
    thump: f32,
    thump_ph: f32,
    thump_lp: OnePole,
    call: Call,
    calls_queued: f32,
    scrape: f32,
    scrape_f: Svf,
    spark_ph: f32,
    spark: f32,
    spark_hp: OnePole,
    coil_ph: f32,
    disc_ph: f32,
    whir: OnePole,
    hz: Glide,
    air: [OnePole; 2],
}

fn tooth_hz(i: usize) -> f32 {
    392.0 * 2f32.powf(STEPS[i] / 12.0)
}

impl Voice {
    fn comb(&mut self, sr: f32) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        for (i, t) in self.teeth.iter_mut().enumerate() {
            if t.amp[0] < 1e-5 && t.amp[1] < 1e-5 && t.buzz < 1e-5 {
                t.amp = [0.0; 2];
                t.buzz = 0.0;
                continue;
            }
            let f = tooth_hz(i);
            t.ph[0] = (t.ph[0] + f / sr).fract();
            t.ph[1] = (t.ph[1] + f * 6.27 / sr).fract();
            let mut y = sine(t.ph[0]) * t.amp[0] + sine(t.ph[1]) * t.amp[1] * 0.35;
            if t.buzz > 1e-5 {
                // the damper's felt-and-wire against the moving tooth: a rattle at its own rate
                let chop = if sine(t.ph[0] * 0.5 + 0.25) > 0.6 {
                    1.0
                } else {
                    0.0
                };
                y += chop * t.buzz * 0.5 * self.noise.white().signum();
                t.buzz *= 1.0 - 30.0 / sr;
            }
            // higher teeth are shorter and die sooner
            let tau = 2.4 * (392.0 / f).sqrt();
            t.amp[0] *= 1.0 - 1.0 / (tau * sr);
            t.amp[1] *= 1.0 - 1.0 / (0.12 * sr);
            let (gl, gr) = pan(t.pan * 0.7);
            l += y * gl;
            r += y * gr;
        }
        (l * 0.30, r * 0.30)
    }

    fn pluck(&mut self, i: usize, v: f32, p: f32) {
        let t = &mut self.teeth[i];
        if t.amp[0] > 0.05 {
            t.buzz = t.amp[0].min(0.6);
        }
        t.amp[0] = (t.amp[0] * 0.3 + v).min(1.2);
        t.amp[1] = v * 0.8;
        t.pan = p;
        t.ph = [0.0, 0.0];
    }

    fn call(&mut self, sr: f32) -> f32 {
        let c = &mut self.call;
        if !c.on {
            if self.calls_queued >= 1.0 {
                self.calls_queued -= 1.0;
                c.on = true;
                c.age = 0.0;
                c.pan = self.ears.call_pan.get().clamp(-1.0, 1.0) * 0.6;
                c.pitch = 0.92 + 0.16 * self.noise.uniform();
            } else {
                return 0.0;
            }
        }
        c.age += 1.0 / sr;
        let a = c.age;
        let w = self.noise.white();
        // "tchi": a hissing sneeze, high
        let tchi = if a < 0.07 {
            let env = (a / 0.006).min(1.0) * (1.0 - a / 0.07);
            c.tchi.tick(w, 4600.0 * c.pitch, 2.5, sr).band * env * 1.4
        } else {
            0.0
        };
        // "fak": a harsh barked vowel after a breath's gap, buzzing through two formants
        let fak = if a > 0.10 && a < 0.26 {
            let b = a - 0.10;
            let env = (b / 0.008).min(1.0) * (1.0 - b / 0.16).powi(2);
            c.buzz_ph = (c.buzz_ph + 310.0 * c.pitch * (1.0 - b) / sr).fract();
            let pulse = if c.buzz_ph < 0.18 { 1.0 } else { -0.2 };
            let src = pulse * 0.6 + w * 0.5;
            let f1 = c.fak[0].tick(src, 1150.0 * c.pitch, 4.0, sr).band;
            let f2 = c.fak[1].tick(src, 2500.0 * c.pitch, 5.0, sr).band;
            (f1 + 0.7 * f2) * env * 1.6
        } else {
            0.0
        };
        if a > 0.32 {
            c.on = false;
        }
        tchi + fak
    }

    fn machine(&mut self, sr: f32) -> f32 {
        let hz = self.hz.v.max(0.5);
        // a spark each picture: a dry crack
        self.spark_ph += hz / sr;
        if self.spark_ph >= 1.0 {
            self.spark_ph -= 1.0;
            self.spark = 1.0;
        }
        let w = self.noise.white();
        let crack = w - self.spark_hp.low(w, 2500.0, sr);
        let s = crack * self.spark * 0.20;
        self.spark *= 1.0 - 900.0 / sr;
        // the coil's hammer, buzzing at its own rate behind the wall
        self.coil_ph = (self.coil_ph + 96.0 / sr).fract();
        let ham = if self.coil_ph < 0.12 { 1.0 } else { -0.13 };
        // the disc, turning once each 24 pictures
        self.disc_ph = (self.disc_ph + hz / 24.0 / sr).fract();
        let hum = self.whir.low(self.noise.white(), 180.0, sr) * (0.7 + 0.3 * sine(self.disc_ph));
        s + ham * 0.012 + hum * 0.22
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = self.comb(sr);
        // the landing on sand: a soft low thud
        if self.thump > 1e-4 {
            self.thump_ph = (self.thump_ph + 62.0 / sr).fract();
            let n = self.thump_lp.low(self.noise.white(), 260.0, sr);
            let y = (sine(self.thump_ph) * 0.6 + n * 2.0) * self.thump;
            self.thump *= 1.0 - 28.0 / sr;
            l += y * 0.5;
            r += y * 0.5;
        } else {
            self.thump = 0.0;
            self.thump_lp.0 = rest(self.thump_lp.0);
        }
        // hands on bark
        if self.scrape > 1e-4 {
            let y = self.scrape_f.tick(self.noise.white(), 1700.0, 1.2, sr).band * self.scrape;
            self.scrape *= 1.0 - 22.0 / sr;
            l += y * 0.25;
            r += y * 0.25;
        }
        let c = self.call(sr);
        let (cl, cr) = pan(self.call.pan);
        l += c * cl;
        r += c * cr;
        let m = self.machine(sr);
        l += m;
        r += m;
        // the hall's air: the top softened a little
        let l = self.air[0].low(l, 7000.0, sr);
        let r = self.air[1].low(r, 7000.0, sr);
        (l, r)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr.is_nan() || sr <= 1000.0 {
            return;
        }
        for i in 0..TEETH {
            let v = self.ears.plucks[i].take();
            if v > 0.0 && v.is_finite() {
                let p = self.ears.pans[i].get();
                self.pluck(i, v.min(1.2), if p.is_finite() { p } else { 0.0 });
            }
        }
        let th = self.ears.thump.take();
        if th.is_finite() && th > 0.0 {
            self.thump = (self.thump + th * 0.5).min(1.0);
        }
        let calls = self.ears.calls.take();
        if calls.is_finite() {
            self.calls_queued = (self.calls_queued + calls).min(4.0);
        }
        let sc = self.ears.scrapes.take();
        if sc.is_finite() && sc > 0.0 {
            self.scrape = (self.scrape + 0.6 * sc).min(1.0);
        }
        let hz = self.ears.hz.get();
        let hz = if hz.is_finite() {
            hz.clamp(0.5, 40.0)
        } else {
            15.0
        };
        let rate = Glide::rate(0.2, sr);
        for frame in out.chunks_mut(channels) {
            self.hz.to(hz, rate);
            let (l, r) = self.sample(sr);
            put(frame, soft(l * 1.1), soft(r * 1.1));
        }
    }
}
