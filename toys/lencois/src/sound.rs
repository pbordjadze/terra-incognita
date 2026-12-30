//! The sound: a choro band (flute, cavaquinho, a guitar's bass, pandeiro, a wood block, and a bassoon for
//! the traíra) as it came to a film soundtrack in Rio around 1950: played off a worn shellac 78 and copied
//! onto the film's optical track. Latini made his music so: he used records, and planned his drawings
//! against them on an acoustic gramophone (`SOURCES.md`). What the record and the track did to it is kept:
//! the narrow band, the disc's hiss and crackle and its tick once a turn, the turntable's wow at 78 turns a
//! minute, the track's soft top. In the dry season the wind across the microphone. `score.rs` plays it.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{optical::Track, pan as panner, put, rest, soft, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

/// A note handed to the audio thread.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Flute {
        freq: f32,
        vel: f32,
        len: f32,
        trill: bool,
        pan: f32,
    },
    Strum {
        freqs: [f32; 4],
        vel: f32,
        down: bool,
    },
    Bass {
        freq: f32,
        vel: f32,
    },
    Pandeiro {
        vel: f32,
        thump: bool,
    },
    Jingle {
        vel: f32,
        pan: f32,
    },
    Block {
        vel: f32,
        pan: f32,
    },
    Bassoon {
        freq: f32,
        to: f32,
        vel: f32,
        len: f32,
    },
}

const MAX_HITS: usize = 64;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    wind: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn set_wind(&self, w: f32) {
        if let Ok(s) = self.0.lock() {
            s.wind.set(w);
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.0.clone()))
    }
}

/// A plucked string (Karplus and Strong): a delay line of noise, averaged as it goes round.
struct Pluck {
    line: Vec<f32>,
    len: usize,
    at: usize,
    damp: f32,
    gain: f32,
    pan: f32,
    /// samples to wait before it sounds (a strum's strings one after another)
    wait: usize,
    live: bool,
}

impl Pluck {
    fn new(most: usize) -> Pluck {
        Pluck {
            line: vec![0.0; most],
            len: 2,
            at: 0,
            damp: 0.5,
            gain: 0.0,
            pan: 0.0,
            wait: 0,
            live: false,
        }
    }
    fn start(&mut self, freq: f32, rate: f32, vel: f32, bright: f32, wait: usize, n: &mut Noise) {
        let len = ((rate / freq.max(20.0)) as usize).clamp(2, self.line.len());
        self.len = len;
        self.at = 0;
        // the pick's noise, softened for a darker pluck
        let mut lp = 0.0;
        for v in self.line.iter_mut().take(len) {
            let x = n.white();
            lp += (x - lp) * bright;
            *v = lp * vel;
        }
        self.damp = 0.498;
        self.gain = 1.0;
        self.wait = wait;
        self.live = true;
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        if !self.live {
            return 0.0;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return 0.0;
        }
        let i = self.at;
        let j = (i + 1) % self.len;
        let y = self.line[i];
        self.line[i] = rest((y + self.line[j]) * self.damp * self.gain);
        self.at = j;
        if y.abs() < 1e-5 && self.line[j].abs() < 1e-5 {
            self.live = false;
        }
        y
    }
}

/// The flute: a near-sine with a little of its octave and twelfth, breath, and vibrato once it settles.
#[derive(Clone, Copy, Default)]
struct Flute {
    freq: f32,
    ph: f32,
    age: f32,
    len: f32,
    vel: f32,
    trill: bool,
    pan: f32,
    breath: Svf,
}

impl Flute {
    fn tick(&mut self, rate: f32, n: &mut Noise) -> f32 {
        if self.age > self.len + 0.25 {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / rate;
        let env = (t / 0.04).min(1.0)
            * if t > self.len {
                (-(t - self.len) / 0.06).exp()
            } else {
                1.0
            };
        let vib = if t > 0.15 {
            1.0 + 0.006 * (TAU * 5.2 * t).sin()
        } else {
            1.0
        };
        // a trill: two notes a whole tone apart, flicked six times a second
        let tr = if self.trill && (t * 14.0) as i32 % 2 == 1 {
            1.1225
        } else {
            1.0
        };
        self.ph = (self.ph + self.freq * vib * tr / rate).fract();
        let p = self.ph * TAU;
        let tone = p.sin() + 0.22 * (2.0 * p).sin() + 0.08 * (3.0 * p).sin();
        let br = self.breath.tick(n.white(), self.freq * 2.0, 0.6, rate).band;
        (tone * 0.8 + br * (0.35 + 0.6 * (1.0 - (t / 0.08).min(1.0)))) * env * self.vel
    }
}

/// A bassoon: a buzzy reed note, gliding from one pitch to another.
#[derive(Clone, Copy, Default)]
struct Bassoon {
    freq: f32,
    to: f32,
    ph: f32,
    age: f32,
    len: f32,
    vel: f32,
    lp: OnePole,
    lp2: OnePole,
}

impl Bassoon {
    fn tick(&mut self, rate: f32) -> f32 {
        if self.age > self.len + 0.2 {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / rate;
        let u = (t / self.len.max(0.05)).min(1.0);
        let f = self.freq + (self.to - self.freq) * (u * u * (3.0 - 2.0 * u));
        self.ph = (self.ph + f / rate).fract();
        // a narrow pulse, the reed's buzz
        let x = if self.ph < 0.3 { 1.0 } else { -0.43 };
        let env = (t / 0.07).min(1.0)
            * if t > self.len {
                (-(t - self.len) / 0.08).exp()
            } else {
                1.0
            };
        let y = self.lp.low(x, 700.0, rate);
        self.lp2.low(y, 1100.0, rate) * env * self.vel
    }
}

/// A struck thing made of noise through a resonance: the pandeiro's jingles and skin, the wood block.
#[derive(Clone, Copy, Default)]
struct Knock {
    age: f32,
    decay: f32,
    freq: f32,
    q: f32,
    vel: f32,
    pan: f32,
    tone: f32,
    f: Svf,
}

impl Knock {
    fn tick(&mut self, rate: f32, n: &mut Noise) -> f32 {
        if self.age > self.decay * 1.5 {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / rate;
        let env = (-6.9 * t / self.decay).exp();
        let x = n.white() * (1.0 - self.tone) + (TAU * self.freq * t).sin() * self.tone * 3.0;
        self.f.tick(x, self.freq, self.q, rate).band * env * self.vel
    }
}

/// The 78 and the track: the acoustic disc's narrow band and its horn's ring, the turntable's wow, the
/// shellac's hiss and crackle and the tick of a scratch once a turn, then the optical track's top.
struct Record {
    hp: [OnePole; 2],
    lp: [OnePole; 2],
    horn: [Svf; 2],
    wow: Vec<[f32; 2]>,
    w: usize,
    turn: f32,
    hiss: OnePole,
    track: [Track; 2],
}

impl Record {
    fn new(rate: f32) -> Record {
        Record {
            hp: [OnePole::default(); 2],
            lp: [OnePole::default(); 2],
            horn: [Svf::default(); 2],
            wow: vec![[0.0; 2]; (rate * 0.01) as usize + 4],
            w: 0,
            turn: 0.0,
            hiss: OnePole::default(),
            track: [Track::new(5200.0, 0.002), Track::new(5200.0, 0.002)],
        }
    }

    fn tick(&mut self, l: f32, r: f32, rate: f32, n: &mut Noise) -> (f32, f32) {
        // 78 turns a minute: the wow, a delay that breathes once a turn
        self.turn = (self.turn + 1.3 / rate).fract();
        let len = self.wow.len();
        self.wow[self.w] = [l, r];
        let d = (rate * (0.004 + 0.0004 * (self.turn * TAU).sin())).clamp(1.0, len as f32 - 2.0);
        let rd = (self.w as f32 + len as f32 - d) % len as f32;
        let (i, fr) = (rd as usize, rd.fract());
        let a = self.wow[i % len];
        let b = self.wow[(i + 1) % len];
        self.w = (self.w + 1) % len;
        // the shellac: hiss, crackle, and the scratch's tick each turn
        let hiss = self.hiss.low(n.white(), 3000.0, rate) * 0.035;
        let crackle = if n.uniform() < 0.0009 {
            n.white() * 0.5
        } else {
            0.0
        };
        let tick = if self.turn < 1.3 / rate { 0.35 } else { 0.0 };
        let noise = hiss + crackle + tick;
        let mut out = [0.0f32; 2];
        for (c, x) in [a[0] + (b[0] - a[0]) * fr, a[1] + (b[1] - a[1]) * fr]
            .into_iter()
            .enumerate()
        {
            // the acoustic band: nothing much below 200 Hz or above 4 kHz, the horn ringing in it
            let lo = x - self.hp[c].low(x, 220.0, rate);
            let hi = self.lp[c].low(lo, 3800.0, rate);
            let ring = self.horn[c].tick(hi, 1250.0, 0.9, rate).band;
            let y = soft((hi + 0.5 * ring) * 1.4) + noise;
            out[c] = self.track[c].tick(y, rate);
        }
        (out[0], out[1])
    }
}

const FLUTES: usize = 8;
const STRINGS: usize = 12;
const KNOCKS: usize = 10;

struct Band {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    flutes: [Flute; FLUTES],
    strings: Vec<Pluck>,
    next_string: usize,
    knocks: [Knock; KNOCKS],
    next_knock: usize,
    bassoons: [Bassoon; 2],
    next_bassoon: usize,
    wind: f32,
    wind_f: Svf,
    record: Option<Record>,
    noise: Noise,
    rate: f32,
}

impl Band {
    fn new(shared: Arc<Mutex<Shared>>) -> Band {
        Band {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            flutes: [Flute::default(); FLUTES],
            strings: Vec::new(),
            next_string: 0,
            knocks: [Knock::default(); KNOCKS],
            next_knock: 0,
            bassoons: [Bassoon::default(); 2],
            next_bassoon: 0,
            wind: 0.0,
            wind_f: Svf::default(),
            record: None,
            noise: Noise::new(0x1E4C_0151),
            rate: 0.0,
        }
    }

    fn knock(&mut self, k: Knock) {
        self.knocks[self.next_knock] = k;
        self.next_knock = (self.next_knock + 1) % KNOCKS;
    }

    fn pluck(&mut self, freq: f32, vel: f32, bright: f32, wait: usize, pan: f32) {
        let i = self.next_string;
        self.next_string = (self.next_string + 1) % STRINGS;
        let rate = self.rate;
        let (strings, noise) = (&mut self.strings, &mut self.noise);
        if let Some(s) = strings.get_mut(i) {
            s.start(freq, rate, vel, bright, wait, noise);
            s.pan = pan;
        }
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Flute {
                freq,
                vel,
                len,
                trill,
                pan,
            } => {
                let i = self
                    .flutes
                    .iter()
                    .position(|f| f.age > f.len + 0.25)
                    .unwrap_or(0);
                self.flutes[i] = Flute {
                    freq,
                    ph: 0.0,
                    age: 0.0,
                    len,
                    vel,
                    trill,
                    pan,
                    breath: Svf::default(),
                };
            }
            Hit::Strum { freqs, vel, down } => {
                let gap = (self.rate * 0.012) as usize;
                for k in 0..4 {
                    let j = if down { k } else { 3 - k };
                    self.pluck(freqs[j], vel * 0.6, 0.6, gap * k, 0.25);
                }
            }
            Hit::Bass { freq, vel } => self.pluck(freq, vel, 0.25, 0, -0.2),
            Hit::Pandeiro { vel, thump } => {
                self.knock(Knock {
                    decay: 0.09,
                    freq: 6500.0,
                    q: 0.5,
                    vel: vel * 0.5,
                    pan: 0.1,
                    ..Knock::default()
                });
                if thump {
                    self.knock(Knock {
                        decay: 0.16,
                        freq: 140.0,
                        q: 0.3,
                        vel: vel * 0.9,
                        pan: 0.1,
                        tone: 0.7,
                        ..Knock::default()
                    });
                }
            }
            Hit::Jingle { vel, pan } => {
                self.knock(Knock {
                    decay: 0.05,
                    freq: 7200.0,
                    q: 0.4,
                    vel: vel * 0.4,
                    pan,
                    ..Knock::default()
                });
            }
            Hit::Block { vel, pan } => {
                self.knock(Knock {
                    decay: 0.07,
                    freq: 950.0,
                    q: 0.05,
                    vel: vel * 0.25,
                    pan,
                    tone: 0.3,
                    ..Knock::default()
                });
            }
            Hit::Bassoon { freq, to, vel, len } => {
                self.bassoons[self.next_bassoon] = Bassoon {
                    freq,
                    to,
                    vel,
                    len,
                    ..Bassoon::default()
                };
                self.next_bassoon = (self.next_bassoon + 1) % 2;
            }
        }
    }
}

impl Band {
    /// What the sample rate decides: the record's wear and the strings' delay lines.
    fn at_rate(&mut self, rate: f32) {
        if self.record.is_none() || (self.rate - rate).abs() > 1.0 {
            self.rate = rate;
            self.record = Some(Record::new(rate));
            let most = (rate / 60.0) as usize + 2;
            self.strings = (0..STRINGS).map(|_| Pluck::new(most)).collect();
        }
    }
}

impl Synth for Band {
    fn prepare(&mut self, rate: f64) {
        self.at_rate(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        // (told first by `prepare`, off the audio thread; here only if the rate moves mid-stream)
        self.at_rate(rate);
        if let Ok(mut s) = self.shared.try_lock() {
            self.pending.append(&mut s.hits);
            self.wind = s.wind.get();
        }
        let mut hits = std::mem::take(&mut self.pending);
        for h in hits.drain(..) {
            self.start(h);
        }
        self.pending = hits;
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for f in &mut self.flutes {
                let x = f.tick(rate, &mut self.noise) * 0.28;
                let (a, b) = panner(f.pan);
                l += x * a;
                r += x * b;
            }
            for s in &mut self.strings {
                let x = s.tick() * 0.5;
                let (a, b) = panner(s.pan);
                l += x * a;
                r += x * b;
            }
            for k in &mut self.knocks {
                let x = k.tick(rate, &mut self.noise);
                let (a, b) = panner(k.pan);
                l += x * a;
                r += x * b;
            }
            for b in &mut self.bassoons {
                let x = b.tick(rate) * 0.35;
                l += x;
                r += x;
            }
            // the dry season's wind across the microphone: a low roar that swells
            if self.wind > 0.01 {
                let x = self.noise.white();
                let w = self
                    .wind_f
                    .tick(x, 380.0 + 200.0 * self.wind, 1.2, rate)
                    .band
                    * self.wind
                    * 0.25;
                l += w;
                r += w * 0.8;
            }
            let (ol, or) = match self.record.as_mut() {
                Some(rec) => rec.tick(l, r, rate, &mut self.noise),
                None => (0.0, 0.0),
            };
            put(frame, ol, or);
        }
    }
}
