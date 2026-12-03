//! The sound, as a 16 mm print of the 1980s carried it: an optical track, its highs gone soft, its hiss
//! and dust, and never silence (Jordan wanted none in his collage films' tracks: strange sounds, some
//! recognisable, some music). On it the highlands' own: a lyre's heavy gut strings buzzing against leather
//! at the bridge, as the begena's do, tuned to a five-note scale and never quite tempered; the wind; rain;
//! hail on a tin roof; thunder far off; crickets at night.
//!
//! - each dawn the lyre is plucked once, on the note of the span of ridge the sun comes up in, so the year
//!   is a slow tune that goes down six notes and back, and repeats itself for weeks at each turn;
//! - when the sunrise passes a stone on the ridge, a string is struck hard, its octave with it;
//! - while a finger drags the year, the wind sings in the strings as loud as the sunrise point is moving:
//!   loud at the equinoxes, falling to nothing at the turns.
//!
//! Drawn from strings, noise and filters here, not recorded.

use crate::weather::Event as Wx;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{optical, pan, put, rest, settled, soft, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

const MAX_EVENTS: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A sunrise in span `gate` (0..5), the sun at `pan`.
    Dawn {
        gate: usize,
        pan: f32,
    },
    /// The sunrise passed the stone between spans (0..6).
    Stone {
        mark: usize,
        pan: f32,
    },
    Weather(Wx),
}

/// What the sim tells the ear (`lib.rs` sets it each frame).
#[derive(Default)]
pub struct Ears {
    pub events: Vec<Event>,
    /// How fast the sunrise point is moving under a finger (0..1).
    pub sliding: f32,
    /// The note the sliding sings on (its span).
    pub slide_gate: usize,
    pub wind: f32,
    pub rain: f32,
    pub night: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Sound {
    pub fn tell(
        &self,
        events: &mut Vec<Event>,
        sliding: f32,
        slide_gate: usize,
        wind: f32,
        rain: f32,
        night: f32,
    ) {
        let Ok(mut e) = self.0.lock() else {
            events.clear();
            return;
        };
        for ev in events.drain(..) {
            if e.events.len() < MAX_EVENTS {
                e.events.push(ev);
            }
        }
        e.sliding = sliding;
        e.slide_gate = slide_gate;
        e.wind = wind;
        e.rain = rain;
        e.night = night;
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Track::new(self.0.clone()))
    }
}

/// The lyre's five notes and the octave, semitones over its lowest string (G2), each a few cents off
/// equal temperament as the qenet are when played on their own instruments.
const SCALE: [f32; 6] = [0.0, 2.08, 3.86, 7.04, 8.9, 12.0];
const LOW: f32 = 98.0;

pub fn note(gate: usize) -> f32 {
    LOW * 2f32.powf(SCALE[gate.min(SCALE.len() - 1)] / 12.0)
}

/// A gut string plucked (Karplus and Strong's loop), buzzing where it touches the leather at the bridge.
struct String_ {
    line: Vec<f32>,
    n: usize,
    at: usize,
    last: f32,
    amp: f32,
    buzz: f32,
    pan: f32,
    lp: OnePole,
    hp: f32,
}

const MAX_LINE: usize = 2048;

impl String_ {
    fn new() -> String_ {
        String_ {
            line: vec![0.0; MAX_LINE],
            n: 2,
            at: 0,
            last: 0.0,
            amp: 0.0,
            buzz: 0.0,
            pan: 0.0,
            lp: OnePole::default(),
            hp: 0.0,
        }
    }
    fn pluck(&mut self, hz: f32, amp: f32, buzz: f32, pan: f32, sr: f32, rng: &mut Noise) {
        self.n = ((sr / hz.max(30.0)) as usize).clamp(2, MAX_LINE);
        // a plucking finger: a bright burst of noise, softened a little
        let mut s = 0.0;
        for i in 0..self.n {
            s = 0.6 * s + 0.4 * rng.white();
            self.line[i] = s;
        }
        self.at = 0;
        self.amp = amp;
        self.buzz = buzz;
        self.pan = pan;
    }
    fn tick(&mut self, sr: f32) -> f32 {
        if self.amp <= 0.0 {
            return 0.0;
        }
        let x = self.line[self.at];
        // the loop's loss: heavy gut rings long but dull
        let y = settled(rest(0.4985 * (x + self.last)));
        self.last = x;
        self.line[self.at] = y;
        self.at = (self.at + 1) % self.n;
        // the leather: the string slapping it, a hard clip of its swing, its highs kept
        let slap = (y * 14.0).clamp(-1.0, 1.0);
        let hi = slap - self.hp;
        self.hp = settled(self.hp + 0.05 * hi);
        let buzz = self.lp.low(hi, 3200.0, sr) * self.buzz;
        self.amp *= 0.99996;
        if self.amp < 1e-4 {
            self.amp = 0.0;
        }
        (y * 1.6 + buzz * 0.35 * y.abs().sqrt()) * self.amp
    }
}

/// A hit on corrugated iron (three plate modes rung by a click) or a thud on the ground.
#[derive(Default, Clone, Copy)]
struct Hit {
    f: [f32; 3],
    filt: [Svf; 3],
    t: f32,
    amp: f32,
    pan: f32,
    roof: bool,
}

struct Track {
    ears: Arc<Mutex<Ears>>,
    events: Vec<Event>,
    rng: Noise,
    strings: Vec<String_>,
    next_string: usize,
    hits: [Hit; 12],
    next_hit: usize,
    thunder: (f32, f32, f32, OnePole, OnePole),
    wind_f: [Svf; 2],
    rain_f: OnePole,
    rain_g: OnePole,
    slide_f: Svf,
    pink: Pink,
    cricket: f32,
    sliding: f32,
    slide_gate: usize,
    wind: f32,
    rain: f32,
    night: f32,
    /// What the sim asked for: wind, rain, night (the beds glide to them, never jump).
    to: [f32; 3],
    gust: f32,
    gust_target: f32,
    gust_t: f32,
    track: optical::Track,
    dc: [f32; 2],
    crackle: f32,
}

impl Track {
    fn new(ears: Arc<Mutex<Ears>>) -> Track {
        Track {
            ears,
            events: Vec::with_capacity(MAX_EVENTS),
            rng: Noise::new(0x6a7e_5eed),
            strings: (0..8).map(|_| String_::new()).collect(),
            next_string: 0,
            hits: [Hit::default(); 12],
            next_hit: 0,
            thunder: (0.0, 0.0, 0.0, OnePole::default(), OnePole::default()),
            wind_f: [Svf::default(); 2],
            rain_f: OnePole::default(),
            rain_g: OnePole::default(),
            slide_f: Svf::default(),
            pink: Pink::default(),
            cricket: 0.0,
            sliding: 0.0,
            slide_gate: 0,
            wind: 0.2,
            rain: 0.0,
            night: 0.0,
            to: [0.2, 0.0, 0.0],
            gust: 0.5,
            gust_target: 0.5,
            gust_t: 0.0,
            track: optical::Track::new(6500.0, 0.004),
            dc: [0.0; 2],
            crackle: 0.0,
        }
    }

    /// The beds a sample nearer what the sim asked for.
    fn glide(&mut self, k: f32) {
        self.wind += (self.to[0] - self.wind) * k;
        self.rain += (self.to[1] - self.rain) * k;
        self.night += (self.to[2] - self.night) * k;
    }

    fn take(&mut self) {
        // (never wait for the sim on the audio thread: a busy lock is the next block's)
        let Ok(mut e) = self.ears.try_lock() else {
            return;
        };
        self.events.append(&mut e.events);
        self.sliding = e.sliding;
        self.slide_gate = e.slide_gate;
        self.to = [e.wind, e.rain, e.night];
    }

    fn pluck(&mut self, hz: f32, amp: f32, buzz: f32, pan: f32, sr: f32) {
        let i = self.next_string;
        self.next_string = (i + 1) % self.strings.len();
        let rng = &mut self.rng;
        self.strings[i].pluck(hz, amp, buzz, pan, sr, rng);
    }

    fn hit(&mut self, pan: f32, hard: f32, roof: bool) {
        let i = self.next_hit;
        self.next_hit = (i + 1) % self.hits.len();
        let r = |n: &mut Noise| n.uniform();
        let base = if roof {
            1900.0 + 1600.0 * r(&mut self.rng)
        } else {
            180.0 + 120.0 * r(&mut self.rng)
        };
        self.hits[i] = Hit {
            f: [base, base * 1.53, base * 2.31],
            filt: [Svf::default(); 3],
            t: 0.0,
            amp: hard * if roof { 0.5 } else { 0.35 },
            pan,
            roof,
        };
    }

    fn hear(&mut self, sr: f32) {
        let events = std::mem::take(&mut self.events);
        for e in &events {
            match *e {
                Event::Dawn { gate, pan } => self.pluck(note(gate), 0.5, 0.8, pan * 0.6, sr),
                Event::Stone { mark, pan } => {
                    let g = mark.min(5);
                    self.pluck(note(g) * 2.0, 0.65, 1.0, pan * 0.6, sr);
                    self.pluck(note(g), 0.45, 1.0, pan * 0.4, sr);
                }
                Event::Weather(Wx::Hit { pan, hard, roof }) => self.hit(pan, hard, roof),
                Event::Weather(Wx::Thunder { near, .. }) => {
                    self.thunder.0 = 0.0;
                    self.thunder.1 = 0.6 + 0.4 * near;
                    self.thunder.2 = 2.5 + 2.0 * (1.0 - near);
                }
                Event::Weather(Wx::Opened { pan, .. }) => {
                    // a cloud's doors: a low string brushed
                    self.pluck(LOW * 0.75, 0.3, 1.0, pan * 0.5, sr);
                }
            }
        }
        self.events = events;
        self.events.clear();
    }
}

impl Synth for Track {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let ch = channels.max(1);
        self.take();
        self.hear(sr);
        let glide = 1.0 / (0.9 * sr);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            self.glide(glide);
            for s in &mut self.strings {
                let y = s.tick(sr);
                let (gl, gr) = pan(s.pan);
                l += y * gl;
                r += y * gr;
            }
            // the wind: pink noise through two drifting bands, in gusts
            self.gust_t -= 1.0 / sr;
            if self.gust_t <= 0.0 {
                self.gust_t = 0.4 + 1.2 * self.rng.uniform();
                self.gust_target = 0.3 + 0.7 * self.rng.uniform();
            }
            self.gust += (self.gust_target - self.gust) * (1.0 / (0.6 * sr));
            let pk = self.pink.tick(self.rng.white());
            let wl = self.wind_f[0]
                .tick(pk, 260.0 + 500.0 * self.gust, 0.5, sr)
                .band;
            let wr = self.wind_f[1]
                .tick(pk, 300.0 + 450.0 * self.gust, 0.6, sr)
                .band;
            let wamp = 0.04 + 0.32 * self.wind * self.wind * self.gust;
            l += wl * wamp;
            r += wr * wamp;
            // rain: a hiss and its drops
            let wn = self.rng.white();
            let rain = self.rain_f.low(wn, 3200.0, sr) - self.rain_g.low(wn, 500.0, sr);
            let drop = if self.rng.uniform() < self.rain * 0.002 {
                self.rng.white() * 3.0
            } else {
                0.0
            };
            let ra = 0.16 * self.rain.sqrt();
            l += (rain + drop) * ra;
            r += (rain * 0.9 - drop) * ra;
            // the strings singing in the wind as the sunrise slides
            let sl = self
                .slide_f
                .tick(self.rng.white(), note(self.slide_gate) * 2.0, 0.03, sr)
                .band;
            let sla = 0.5 * self.sliding;
            l += sl * sla;
            r += sl * sla;
            // hail
            for h in &mut self.hits {
                if h.amp <= 0.0 {
                    continue;
                }
                let click = if h.t < 0.002 { 1.0 - h.t / 0.002 } else { 0.0 };
                let decay = if h.roof { 0.18 } else { 0.05 };
                let env = (-h.t / decay).exp();
                let mut y = 0.0;
                for k in 0..3 {
                    y += h.filt[k].tick(click, h.f[k], 0.02, sr).band;
                }
                let y = y * env * h.amp;
                h.t += 1.0 / sr;
                if env < 1e-3 {
                    h.amp = 0.0;
                }
                let (gl, gr) = pan(h.pan);
                l += y * gl;
                r += y * gr;
            }
            // thunder: a long low roll
            let (ref mut tt, amp, len, ref mut lp1, ref mut lp2) = self.thunder;
            if amp > 0.0 && *tt < len {
                let env = (*tt / 0.3).min(1.0) * (1.0 - *tt / len).powi(2);
                let roll = 0.6 + 0.4 * (*tt * 7.0).sin() * (*tt * 2.3).sin();
                let x = lp2.low(lp1.low(self.rng.white(), 140.0, sr), 90.0, sr);
                let y = x * env * roll * amp * 4.0;
                l += y;
                r += y;
                *tt += 1.0 / sr;
            }
            // crickets at night: a chirping high pulse
            self.cricket = (self.cricket + 4.3 / sr).fract();
            let ch_on = ((self.cricket * 5.0).fract() < 0.5) as i32 as f32
                * ((self.cricket < 0.6) as i32 as f32);
            let cr = toy_kit::voice::sine(self.cricket * 4200.0 / 4.3) * ch_on * 0.012 * self.night;
            l += cr;
            r += cr * 0.6;
            // the track: dust's crackle, the slit's soft highs, the grain's hiss
            if self.rng.uniform() < 0.0004 {
                self.crackle = 0.3 * self.rng.white();
            }
            let crack = self.crackle;
            self.crackle *= 0.6;
            let m = self.track.tick(0.5 * (l + r) + crack, sr);
            let side = 0.5 * (l - r);
            let (mut ol, mut or) = (m + side * 0.7, m - side * 0.7);
            // blocking the track's DC
            self.dc[0] += 0.0008 * (ol - self.dc[0]);
            self.dc[1] += 0.0008 * (or - self.dc[1]);
            ol = soft(0.62 * settled(ol - self.dc[0]));
            or = soft(0.62 * settled(or - self.dc[1]));
            put(frame, ol, or);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_sounds_and_stays_finite() {
        let s = Sound::default();
        let mut ev = vec![
            Event::Dawn { gate: 2, pan: 0.0 },
            Event::Stone { mark: 3, pan: 0.2 },
            Event::Weather(Wx::Hit {
                pan: 0.1,
                hard: 1.0,
                roof: true,
            }),
            Event::Weather(Wx::Thunder {
                pan: 0.0,
                near: 1.0,
            }),
        ];
        s.tell(&mut ev, 0.5, 2, 0.8, 0.5, 0.5);
        let mut syn = s.synth();
        let mut buf = vec![0.0f32; 2 * 48_000];
        syn.render(&mut buf, 2, 48_000.0);
        assert!(buf.iter().all(|x| x.is_finite()));
        let peak = buf.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        assert!(peak > 0.05 && peak <= 1.0, "{peak}");
    }
}
