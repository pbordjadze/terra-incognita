//! The sound, as a film of 1965 carried it: one mono optical track beside the picture (its highs cut off
//! by the slit and the grain's hiss, `voice::optical::Track`), and on it what Alassane learned at the
//! National Film Board in the house where McLaren drew sound straight onto the track: the music here is
//! drawn there. Niger's own instruments play the river:
//!
//! - the boatmen's strokes beat a calabash turned over in a basin of water, as the women of the Zarma
//!   strike one inverted calabash in two rhythms at a wedding: each pole or paddle that bites is a stroke,
//!   the two boats two rhythms;
//! - a goje, the gourd fiddle with its one horsehair string, sings over it, its line climbing as the river
//!   rises and turning dark and low when the black flood comes, a drawn cycle read off the track (`Drawn`);
//! - the rain is scratches across the track, each a crack as it passes the slit, and the near storm's
//!   thunder rolls under it;
//! - the frogs call in pulses after the rain;
//! - the river itself is the track's own noise, rough and bright in the red flood, smooth in the black.

use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::{Drawn, Track};
use toy_kit::voice::{rest, settled, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a boat's stroke: which rhythm (0, 1, 2), how near (0..1)
    Stroke { boat: usize, near: f32 },
    /// a frog's call, its pitch (0..1)
    Croak { pitch: f32 },
    /// a frog lands
    Hop,
    /// a startled frog lands in the water
    Splash,
    /// thunder (0..1)
    Thunder(f32),
    /// rain begins (near or far)
    Rain { near: bool },
    /// the dark water arrives at the upstream edge
    Dark,
}

const MAX_HITS: usize = 48;

/// What the simulation tells the sound.
#[derive(Default)]
pub struct Ears {
    pub level: Ear,
    pub red: Ear,
    pub dark: Ear,
    pub rain: Ear,
    pub far: Ear,
    /// the dark water on its way (0..1)
    pub coming: Ear,
    pub hits: Mutex<Vec<Hit>>,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.0.hits.lock() {
            if v.len() < MAX_HITS {
                v.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// The scale the goje plays in: a pentatonic over its open string (our reading: the sources fetched name
/// the instrument, not its scales).
const SCALE: [f32; 10] = [0.0, 2.0, 5.0, 7.0, 9.0, 12.0, 14.0, 17.0, 19.0, 21.0];
/// The goje's open string (Hz).
const OPEN: f32 = 196.0;

/// A calabash stroke: two body modes and the slap.
#[derive(Clone, Copy, Default)]
struct Drum {
    env: Strike,
    slap: Strike,
    ph: [f32; 2],
    hz: f32,
    vel: f32,
}

/// A frog's call: a train of pulses through its throat's resonance.
#[derive(Clone, Copy, Default)]
struct Croak {
    left: f32,
    pitch: f32,
    ph: f32,
    bp: Svf,
}

struct Voice {
    ears: Arc<Ears>,
    track: Track,
    noise: Noise,
    pink: Pink,
    river_lp: OnePole,
    river_bp: Svf,
    level: Glide,
    red: Glide,
    dark: Glide,
    rain: Glide,
    far: Glide,
    coming: Glide,
    drums: [Drum; 4],
    next_drum: usize,
    croaks: [Croak; 3],
    next_croak: usize,
    thunder: Strike,
    thunder_lp: OnePole,
    thunder_lp2: OnePole,
    crack: f32,
    crack_lp: OnePole,
    // the goje
    bow: Drawn,
    note: Glide,
    target: f32,
    swell: Strike,
    vib: f32,
    gourd: Svf,
    body: Svf,
    bow_noise: OnePole,
    low_string: Drawn,
    low_body: Svf,
    step: usize,
    drone: f32,
    hiss_lp: OnePole,
    out_lp: OnePole,
    hp: OnePole,
    hp2: OnePole,
}

impl Voice {
    fn new(ears: Arc<Ears>) -> Voice {
        // the goje's wave, drawn as one cycle: a bowed string's slip-stick saw, its corner rounded by the
        // horsehair, with the gourd's buzz drawn in as a notch
        let bow = Drawn::shape(96, |x| {
            let saw = 1.0 - 2.0 * x;
            let notch = if (0.42..0.47).contains(&x) { 0.35 } else { 0.0 };
            saw * (1.0 - (-(x * 30.0)).exp()) + notch
        });
        Voice {
            ears,
            track: Track::new(6500.0, 0.012),
            noise: Noise::new(0x1965_9a11),
            pink: Pink::default(),
            river_lp: OnePole::default(),
            river_bp: Svf::default(),
            level: Glide { v: 2.0 },
            red: Glide::default(),
            dark: Glide::default(),
            rain: Glide::default(),
            far: Glide::default(),
            coming: Glide::default(),
            drums: [Drum::default(); 4],
            next_drum: 0,
            croaks: [Croak::default(); 3],
            next_croak: 0,
            thunder: Strike::default(),
            thunder_lp: OnePole::default(),
            thunder_lp2: OnePole::default(),
            crack: 0.0,
            crack_lp: OnePole::default(),
            low_string: bow.clone(),
            low_body: Svf::default(),
            bow,
            note: Glide { v: OPEN },
            target: OPEN,
            swell: Strike::default(),
            vib: 0.0,
            gourd: Svf::default(),
            body: Svf::default(),
            bow_noise: OnePole::default(),
            step: 3,
            drone: 0.0,
            hiss_lp: OnePole::default(),
            out_lp: OnePole::default(),
            hp: OnePole::default(),
            hp2: OnePole::default(),
        }
    }

    fn take_hits(&mut self) {
        let hits: [Option<Hit>; MAX_HITS] = {
            let mut out = [None; MAX_HITS];
            if let Ok(mut v) = self.ears.hits.try_lock() {
                for (o, h) in out.iter_mut().zip(v.drain(..)) {
                    *o = Some(h);
                }
            }
            out
        };
        for h in hits.into_iter().flatten() {
            self.start(h);
        }
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Stroke { boat, near } => {
                let d = &mut self.drums[self.next_drum % 4];
                self.next_drum += 1;
                // the calabash's deep stroke for the boat poling up, a higher rim stroke for the others
                d.hz = [92.0, 150.0, 118.0][boat % 3];
                d.vel = 0.35 + 0.65 * near.clamp(0.0, 1.0);
                d.env.start(0.002, 0.32);
                d.slap.start(0.0005, 0.03);
                d.ph = [0.0; 2];
                // the singer's boat moves the fiddle on a note
                if boat == 0 {
                    self.next_note();
                }
            }
            Hit::Croak { pitch } => {
                let c = &mut self.croaks[self.next_croak % 3];
                self.next_croak += 1;
                c.left = 0.55;
                c.pitch = 480.0 + 380.0 * pitch.clamp(0.0, 1.0);
            }
            Hit::Hop => {
                let d = &mut self.drums[self.next_drum % 4];
                self.next_drum += 1;
                d.hz = 210.0;
                d.vel = 0.25;
                d.env.start(0.001, 0.08);
                d.slap.start(0.0005, 0.015);
            }
            Hit::Splash => {
                // a plop into the shallows: lower and longer than a landing on the bank
                let d = &mut self.drums[self.next_drum % 4];
                self.next_drum += 1;
                d.hz = 150.0;
                d.vel = 1.0;
                d.env.start(0.002, 0.2);
                d.slap.start(0.001, 0.07);
                d.ph = [0.0; 2];
            }
            Hit::Thunder(v) => {
                self.thunder.start(0.25, 2.2 + 1.8 * v);
            }
            Hit::Rain { near } => {
                // a touch is heard at once: the first scratches crack across the track
                self.crack = if near { 1.0 } else { 0.6 };
                self.next_note();
            }
            Hit::Dark => {
                self.drone = 1.0;
            }
        }
    }

    /// The fiddle's next note: its line wanders the scale, centred higher as the river rises, low in the
    /// black flood.
    fn next_note(&mut self) {
        let level = self.level.v;
        let centre = ((level - 1.0) * 1.1 - self.dark.v * 3.0 + 3.0).clamp(0.0, 9.0);
        let r = self.noise.uniform();
        let mv = if r < 0.4 {
            -1i32
        } else if r < 0.8 {
            1
        } else {
            0
        };
        let mut s = self.step as i32 + mv;
        // drawn back toward the river's register
        if (s as f32) < centre - 2.0 {
            s += 1;
        }
        if (s as f32) > centre + 2.0 {
            s -= 1;
        }
        self.step = s.clamp(0, 9) as usize;
        self.target =
            OPEN * 2f32.powf(SCALE[self.step] / 12.0) * if self.dark.v > 0.55 { 0.5 } else { 1.0 };
        self.swell.start(0.12, 2.2);
    }

    fn drums(&mut self, sr: f32) -> f32 {
        let mut out = 0.0;
        for d in self.drums.iter_mut() {
            if !d.env.sounding() {
                continue;
            }
            let e = d.env.tick(sr);
            let s = d.slap.tick(sr);
            d.ph[0] = (d.ph[0] + d.hz / sr).fract();
            d.ph[1] = (d.ph[1] + d.hz * 2.3 / sr).fract();
            let body = toy_kit::voice::sine(d.ph[0]) + 0.35 * toy_kit::voice::sine(d.ph[1]) * e;
            out += d.vel * (body * e * 0.9 + self.noise.white() * s * 0.6);
        }
        out
    }

    fn croaks(&mut self, sr: f32) -> f32 {
        let mut out = 0.0;
        for c in self.croaks.iter_mut() {
            if c.left <= 0.0 {
                continue;
            }
            c.left -= 1.0 / sr;
            // about twenty pulses a second, each a click rung in the throat
            c.ph += 21.0 / sr;
            let pulse = if c.ph >= 1.0 {
                c.ph -= 1.0;
                1.0
            } else {
                0.0
            };
            let shape = (c.left / 0.55).min((0.55 - c.left) / 0.05).clamp(0.0, 1.0);
            out += c.bp.tick(pulse * 6.0, c.pitch, 0.08, sr).band * shape;
        }
        out
    }

    fn goje(&mut self, sr: f32) -> f32 {
        let hz = self.note.to(self.target, Glide::rate(0.06, sr));
        self.vib = (self.vib + 5.3 / sr).fract();
        let wob = 1.0 + 0.011 * toy_kit::voice::sine(self.vib);
        let swell = self.swell.tick(sr);
        // the bow keeps the string sounding softly between notes as long as the river runs
        let bowing = 0.25 + 0.75 * swell;
        let s = self.bow.tick(hz * wob, sr);
        // the horsehair's scratch on the string
        let scratch = self.bow_noise.low(self.noise.white(), 2500.0, sr) * 0.35;
        let x = (s + scratch) * bowing;
        let g = self.gourd.tick(x, 820.0, 0.7, sr).band;
        let b = self.body.tick(x, 310.0, 0.9, sr).band;
        // and in the black flood its open string, an octave down, drones under the line
        self.drone = rest(self.drone * (1.0 - 1.0 / (sr * 6.0)));
        let d = self.dark.v.max(self.drone * 0.6).max(self.coming.v * 0.8);
        let low = self.low_string.tick(OPEN * 0.5 * wob, sr);
        let low = self.low_body.tick(low, 260.0, 1.1, sr).band;
        (g * 0.9 + b * 0.6) * 0.32 + low * d * 0.22
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if sr <= 0.0 || channels == 0 {
            return;
        }
        self.take_hits();
        let e = &self.ears;
        let (lv, rd, dk, rn, fr) = (
            e.level.get(),
            e.red.get(),
            e.dark.get(),
            e.rain.get(),
            e.far.get(),
        );
        let (lv, rd, dk, rn, fr) = (
            settled(lv),
            settled(rd),
            settled(dk),
            settled(rn),
            settled(fr),
        );
        let cm = settled(e.coming.get()).clamp(0.0, 1.0);
        let slow = Glide::rate(0.4, sr);
        for frame in out.chunks_mut(channels) {
            let level = self.level.to(lv.clamp(0.0, 8.0), slow);
            let red = self.red.to(rd.clamp(0.0, 1.0), slow);
            let dark = self.dark.to(dk.clamp(0.0, 1.0), slow);
            let rain = self.rain.to(rn.clamp(0.0, 2.0), Glide::rate(0.05, sr));
            let far = self.far.to(fr.clamp(0.0, 2.0), Glide::rate(0.1, sr));
            self.coming.to(cm, Glide::rate(0.3, sr));
            // the river: the track's own noise, louder and rougher as it rises, deep in the dark water
            let w = self.noise.white();
            let p = self.pink.tick(w);
            // (it grows only a little with the level, and the dark water is smoother and quieter, not
            // a deeper roar: a rising river must not swell into a rumble)
            let corner = 420.0 + 900.0 * red - 120.0 * dark;
            let rv = self.river_lp.low(p, corner.max(250.0), sr);
            let gurgle = self.river_bp.tick(w, 420.0 + 300.0 * red, 0.5, sr).band;
            let river = (rv * (0.12 + 0.015 * level) * (1.0 - 0.4 * dark)
                + gurgle * 0.05 * (0.4 + red))
                * 0.9;
            // the rain: scratches cracking past the slit, and the hiss of many
            let rate_c = (rain * 260.0 + far * 40.0) / sr;
            if self.noise.uniform() < rate_c {
                self.crack = self.crack.max(0.3 + 0.7 * self.noise.uniform());
            }
            let crack_s = self.crack
                * if self.noise.uniform() > 0.5 {
                    1.0
                } else {
                    -1.0
                };
            self.crack = rest(self.crack * 0.86);
            let crackle = self.crack_lp.low(crack_s, 3500.0, sr) * 0.6;
            let hiss = self.hiss_lp.low(w, 2500.0, sr) * (0.10 * rain + 0.03 * far);
            // thunder
            let th = self.thunder.tick(sr);
            let rumble = self
                .thunder_lp2
                .low(self.thunder_lp.low(p, 220.0, sr), 320.0, sr)
                * th
                * 2.2;
            let drums = self.drums(sr) * 0.32;
            let frogs = self.croaks(sr) * 0.22;
            let goje = self.goje(sr);
            let _ = dark;
            let mix =
                river + crackle + hiss + rumble + drums + frogs + goje * (0.7 + 0.2 * level / 7.0);
            // the reproducer: thin below 150 Hz, the track's band and hiss
            let m = mix - self.hp.low(mix, 150.0, sr);
            let m = m - self.hp2.low(m, 150.0, sr);
            let y = self.track.tick(m, sr);
            let y = self.out_lp.low(y, 9000.0, sr);
            let y = soft(y * 1.5) * 0.95;
            toy_kit::voice::put(frame, y, y);
        }
    }
}
