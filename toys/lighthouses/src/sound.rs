//! The sound: a solo cello over the sea, as Laguionie's first film was played to Lalo's cello concerto,
//! with the fog horns among it. Made live, from noise, a bowed and plucked string and a reed:
//!
//! - each light's flash is a pizzicato on the cello (Ar-Men's three on A, La Vieille's return after each
//!   eclipse on D), so the lights' characters are heard as they are seen;
//! - a horn's blast is its own reed, in its pattern (Ar-Men three on a low A, a dark buzz; La Vieille two
//!   and one on the D an eleventh above, a bright one), each from its own side, duller the thicker the fog
//!   and always well over the sea, which draws back under it;
//! - a ship through is a phrase rising up D minor's triad; a wreck a low falling semitone; a ship turned
//!   by the red a plucked grace note; the dawn an open fifth, held;
//! - a ship unsure of itself in the dark sounds its whistle, a call to the keeper whose waters it is in,
//!   heard from that tower's side; a wreck is heard there too;
//! - the clockwork's ratchet as it is wound, and the sea under all.
//!
//! Drawn, not recorded; the cello is a sawtooth through a body's three resonances, not a model of one.

use crate::sea::{Event, AR_MEN, BLAST, MAX_EVENTS};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, sine, soft, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// D minor on the cello (Hz).
const D2: f32 = 73.42;
const CS2: f32 = 69.3;
const A2: f32 = 110.0;
const D3: f32 = 146.83;
const F3: f32 = 174.61;
const A3: f32 = 220.0;
const D4: f32 = 293.66;
/// The horns' notes, far apart so each is known at once (Ar-Men's a low A, La Vieille's the D an eleventh
/// above), each its own reed: how much of a cycle the reed is open, and how bright it sounds.
const HORN: [f32; 2] = [110.0, 293.66];
const REED: [f32; 2] = [0.45, 0.16];
const BRIGHT: [f32; 2] = [1300.0, 3400.0];
/// The horns over the sea: how loud, the bark as the air first strikes the reed, and how far the sea
/// draws back under them.
/// (La Vieille's narrow reed has less in it, so it is given more.)
const HORN_GAIN: [f32; 2] = [0.82, 1.45];
const BARK: f32 = 0.6;
/// Your own horn, sounded by your tap, stands well clear of the surf (about 5 dB over a horn heard).
const NEAR: f32 = 1.8;
const DUCK: f32 = 0.88;
const PANS: [f32; 2] = [-0.55, 0.5];

/// What the sea tells the ear (`lib.rs`, each frame).
pub struct Ears {
    pub events: Vec<Event>,
    pub fog: f32,
    pub day: f32,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Mutex::new(Ears {
            events: Vec::with_capacity(MAX_EVENTS),
            fog: 0.0,
            day: 0.0,
        })))
    }
}

impl Sound {
    pub fn tell(&self, events: &[Event], fog: f32, day: f32) {
        if let Ok(mut e) = self.0.lock() {
            for ev in events {
                if e.events.len() < MAX_EVENTS {
                    e.events.push(*ev);
                }
            }
            e.fog = fog;
            e.day = day;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        // the sine's table, made here, off the audio thread
        let _ = sine(0.25);
        Box::new(Track::new(self.0.clone()))
    }
}

#[derive(Clone, Copy, Default)]
struct Note {
    /// Seconds until it starts (below 0: started), how long it is bowed (0: plucked).
    wait: f32,
    f: f32,
    len: f32,
    amp: f32,
    pan: f32,
    t: f32,
    phase: f32,
    live: bool,
}

/// A ship's whistle: two pipes a little apart, breathy.
#[derive(Clone, Copy, Default)]
struct Whistle {
    t: f32,
    on: bool,
    pan: f32,
    amp: f32,
    phase: [f32; 2],
    breath: OnePole,
}

#[derive(Clone, Copy, Default)]
struct Horn {
    t: f32,
    on: bool,
    power: f32,
    /// How much louder than a horn heard from afar: the keeper's own, under the hand.
    near: f32,
    phase: f32,
    tone: OnePole,
}

const NOTES: usize = 12;

struct Track {
    ears: Arc<Mutex<Ears>>,
    events: Vec<Event>,
    notes: [Note; NOTES],
    horns: [Horn; 2],
    whistles: [Whistle; 3],
    body: [Svf; 3],
    noise: Noise,
    pink: Pink,
    sea: OnePole,
    surf: Svf,
    click: f32,
    click_f: Svf,
    fog: f32,
    day: f32,
    t: f32,
    vib: f32,
    /// How far the sea has drawn back under a horn.
    duck: f32,
}

impl Track {
    fn new(ears: Arc<Mutex<Ears>>) -> Track {
        Track {
            ears,
            events: Vec::with_capacity(MAX_EVENTS),
            notes: [Note::default(); NOTES],
            horns: [Horn::default(); 2],
            whistles: [Whistle::default(); 3],
            body: [Svf::default(); 3],
            noise: Noise::new(0x1a9e),
            pink: Pink::default(),
            sea: OnePole::default(),
            surf: Svf::default(),
            click: 0.0,
            click_f: Svf::default(),
            fog: 0.0,
            day: 0.0,
            t: 0.0,
            vib: 0.0,
            duck: 0.0,
        }
    }

    fn note(&mut self, wait: f32, f: f32, len: f32, amp: f32, pan: f32) {
        let slot = self.notes.iter().position(|n| !n.live).unwrap_or_else(|| {
            // the oldest gives way
            let mut best = 0;
            for (i, n) in self.notes.iter().enumerate() {
                if n.t > self.notes[best].t {
                    best = i;
                }
            }
            best
        });
        self.notes[slot] = Note {
            wait,
            f,
            len,
            amp,
            pan,
            t: 0.0,
            phase: 0.0,
            live: true,
        };
    }

    fn hear(&mut self, e: Event) {
        match e {
            Event::Flash { light } => {
                let (f, p) = if light == AR_MEN {
                    (A2, -0.5)
                } else {
                    (D3, 0.45)
                };
                self.note(0.0, f, 0.0, 0.22, p);
            }
            Event::Blast { light, power, mine } => {
                if let Some(h) = self.horns.get_mut(light) {
                    *h = Horn {
                        t: 0.0,
                        on: true,
                        power: power.clamp(0.55, 1.0),
                        near: if mine { NEAR } else { 1.0 },
                        phase: h.phase,
                        tone: h.tone,
                    };
                }
            }
            Event::Click { .. } => self.click = 1.0,
            Event::Whistle { x, d, light } => {
                let k = self.whistles.iter().position(|w| !w.on).unwrap_or(0);
                self.whistles[k] = Whistle {
                    t: 0.0,
                    on: true,
                    pan: x.clamp(-1.0, 1.0) * 0.2 + PANS[light.min(1)] * 0.75,
                    amp: 0.2 / (1.0 + 2.0 * d.max(0.0)),
                    ..self.whistles[k]
                };
            }
            Event::Through { x } => {
                let p = x.clamp(-1.0, 1.0) * 0.5;
                self.note(0.0, D3, 0.3, 0.3, p);
                self.note(0.28, F3, 0.3, 0.3, p);
                self.note(0.56, A3, 1.1, 0.32, p);
            }
            Event::Wreck { x, light } => {
                let p = x.clamp(-1.0, 1.0) * 0.2 + PANS[light.min(1)] * 0.7;
                self.note(0.0, D2, 0.9, 0.42, p);
                self.note(0.85, CS2, 1.4, 0.38, p);
            }
            Event::Turned { x } => self.note(0.0, D4, 0.0, 0.18, x.clamp(-1.0, 1.0) * 0.5),
            Event::Dawn => {
                self.note(0.0, D3, 4.0, 0.3, -0.2);
                self.note(0.4, A3, 3.6, 0.26, 0.2);
            }
            Event::Dusk => self.note(0.0, A2, 2.0, 0.28, 0.0),
            Event::Came { light } => {
                let p = PANS[light.min(1)];
                self.note(0.0, D3, 0.5, 0.26, p);
                self.note(0.45, A3, 1.2, 0.26, p);
            }
            Event::Went { light } => {
                let p = PANS[light.min(1)];
                self.note(0.0, A3, 0.5, 0.22, p);
                self.note(0.45, D3, 1.2, 0.22, p);
            }
        }
    }

    /// One cello note's sample (and whether it is still sounding).
    fn string(n: &mut Note, vib: f32, noise: f32, dt: f32) -> f32 {
        if n.wait > 0.0 {
            n.wait -= dt;
            return 0.0;
        }
        n.t += dt;
        let t = n.t;
        if n.len > 0.0 {
            // bowed: a sawtooth, a little vibrato once the note settles, the bow's hiss
            let f = n.f * (1.0 + 0.004 * vib * (t * 2.0).min(1.0));
            n.phase = (n.phase + f * dt).fract();
            let saw = 2.0 * n.phase - 1.0;
            let env = (t / 0.12).min(1.0) * ((n.len + 0.4 - t) / 0.4).clamp(0.0, 1.0);
            if t > n.len + 0.4 {
                n.live = false;
            }
            (saw * 0.8 + noise * 0.06) * env * n.amp
        } else {
            // plucked: the string's harmonics dying faster than its fundamental
            n.phase = (n.phase + n.f * dt).fract();
            let e = (-t / 0.55).exp();
            if t > 3.0 {
                n.live = false;
            }
            let s = sine(n.phase)
                + 0.5 * sine(n.phase * 2.0) * (-t / 0.15).exp()
                + 0.3 * sine(n.phase * 3.0) * (-t / 0.07).exp();
            s * e * (t / 0.003).min(1.0) * n.amp * 1.4
        }
    }

    fn whistle(w: &mut Whistle, noise: f32, sr: f32, dt: f32) -> f32 {
        if !w.on {
            return 0.0;
        }
        w.t += dt;
        if w.t > 0.95 {
            w.on = false;
            return 0.0;
        }
        let env = (w.t / 0.05).min(1.0) * ((0.95 - w.t) / 0.25).clamp(0.0, 1.0);
        w.phase[0] = (w.phase[0] + 523.0 * dt).fract();
        w.phase[1] = (w.phase[1] + 587.0 * dt).fract();
        let air = w.breath.low(noise, 1800.0, sr) * 0.6;
        (sine(w.phase[0]) + 0.7 * sine(w.phase[1]) + air) * env * w.amp
    }

    fn horn(h: &mut Horn, fog: f32, k: usize, sr: f32, dt: f32) -> f32 {
        if !h.on {
            return 0.0;
        }
        h.t += dt;
        let t = h.t;
        let end = BLAST + 0.3;
        if t > end {
            h.on = false;
            return 0.0;
        }
        // the reed's note, sagging as the air goes at the end of the blast
        let sag = 1.0 - 0.06 * ((t - BLAST + 0.25) / 0.5).clamp(0.0, 1.0);
        h.phase = (h.phase + HORN[k] * sag * dt).fract();
        let open = REED[k];
        let pulse = if h.phase < open { 1.0 - open } else { -open };
        let bark = 1.0 + BARK * (-t / 0.18).exp();
        let env = (t / 0.03).min(1.0) * ((end - t) / 0.3).clamp(0.0, 1.0) * bark;
        let dull = BRIGHT[k] * (1.0 - 0.4 * fog.clamp(0.0, 1.0)) * (0.8 + 0.4 * (bark - 1.0));
        h.tone.low(pulse, dull, sr) * env * h.power
    }
}

impl Synth for Track {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr <= 0.0 {
            return;
        }
        if let Ok(mut e) = self.ears.try_lock() {
            self.events.clear();
            let n = e.events.len().min(self.events.capacity());
            self.events.extend(e.events.drain(..n));
            e.events.clear();
            self.fog = e.fog;
            self.day = e.day;
        }
        for i in 0..self.events.len() {
            let ev = self.events[i];
            self.hear(ev);
        }
        self.events.clear();
        let dt = 1.0 / sr;
        for frame in out.chunks_mut(channels) {
            self.t += dt;
            if self.t > 3600.0 {
                self.t -= 3600.0;
            }
            self.vib = (self.vib + 5.4 * dt).fract();
            let vib = sine(self.vib);
            let white = self.noise.white();
            let (mut l, mut r) = (0.0, 0.0);
            let mut strings = 0.0;
            let mut sl = 0.0;
            for n in self.notes.iter_mut().filter(|n| n.live) {
                let s = Track::string(n, vib, white, dt);
                strings += s;
                sl += s * n.pan;
            }
            // the cello's body: three resonances
            let b0 = self.body[0].tick(strings, 210.0, 0.5, sr).band;
            let b1 = self.body[1].tick(strings, 520.0, 0.6, sr).band;
            let b2 = self.body[2].tick(strings, 1350.0, 0.9, sr).band;
            let cello = b0 * 0.9 + b1 * 0.7 + b2 * 0.35 + strings * 0.1;
            let side = if strings.abs() > 1e-6 {
                (sl / strings).clamp(-1.0, 1.0)
            } else {
                0.0
            };
            let (cl, cr) = pan(side * 0.6);
            l += cello * cl;
            r += cello * cr;
            let mut loud = 0.0f32;
            for k in 0..2 {
                let h = Track::horn(&mut self.horns[k], self.fog, k, sr, dt);
                if self.horns[k].on {
                    loud += self.horns[k].power;
                }
                let (hl, hr) = pan(PANS[k]);
                let g = HORN_GAIN[k] * self.horns[k].near;
                l += h * hl * g;
                r += h * hr * g;
            }
            self.duck +=
                ((loud.min(1.0) * DUCK) - self.duck) * (if loud > 0.0 { 40.0 } else { 3.0 }) * dt;
            for k in 0..3 {
                let s = Track::whistle(&mut self.whistles[k], white, sr, dt);
                let (wl, wr) = pan(self.whistles[k].pan);
                l += s * wl;
                r += s * wr;
            }
            // the ratchet
            if self.click > 0.001 {
                let c = self.click_f.tick(white * self.click, 2600.0, 0.4, sr).band;
                self.click *= 1.0 - 900.0 * dt;
                l += c * 0.5;
                r += c * 0.5;
            } else {
                self.click = 0.0;
            }
            // the sea: a swell of low noise, and the wash of its breaking
            let swell = 0.6 + 0.4 * sine(self.t * 0.085);
            let sea = self
                .sea
                .low(self.pink.tick(white), 380.0 + 200.0 * swell, sr)
                * swell;
            let surf = self.surf.tick(white, 3000.0, 1.2, sr).band
                * (0.5 + 0.5 * sine(self.t * 0.13 + 0.3));
            let under = 1.0 - self.duck;
            let bed = (sea * 0.5 + surf * 0.026) * under;
            l += bed;
            r += bed * 0.95 + surf * 0.008 * under;
            put(frame, soft(l * 0.9), soft(r * 0.9));
        }
    }
}
