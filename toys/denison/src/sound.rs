//! The sound, as a Sydney picture house of 1915 gave a silent newsreel its sound: live, in the hall. Behind
//! the screen the effects man turns a wind machine, a slatted wooden drum rubbing a stretched canvas (the
//! V&A's of about 1900: "turned by an iron handle which cause the slats to create sound against the canvas
//! covering"); he turns it as hard as the wind on the screen blows, so its rasp rises in pitch and thins to a
//! roar as he cranks faster, and slows to a slat-by-slat scrape as the wind drops. In the pit a pianist plays
//! to the picture: a low tremolo while a finger holds the cold back, a run down the keys when it pours, a
//! hush of a chord in a calm, a hard chord when the wind comes back. When a man goes over, a wood block;
//! when one is blown back, a slide whistle, as an effects man's box had them. All of it in one room.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// What the picture tells the hall.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a surge let go (m/s added)
    Surge(f32),
    Calm,
    Return,
    /// a man hit the snow (where, −1 left .. 1 right)
    Fell(f32),
    Blown,
}

const MAX_HITS: usize = 32;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

/// The sim's side: the wind on the mast (m/s) and a finger's dam (how much it holds, or −1 for none) as
/// numbers the audio thread reads, and the hits.
#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    wind: Arc<AtomicU32>,
    dam: Arc<AtomicU32>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::default(),
            wind: Arc::new(AtomicU32::new(20f32.to_bits())),
            dam: Arc::new(AtomicU32::new((-1f32).to_bits())),
        }
    }
}

impl Sound {
    /// Forgets the hits not yet heard (what the opening's warm-up sent).
    pub fn hush(&self) {
        if let Ok(mut s) = self.shared.lock() {
            s.hits.clear();
        }
    }
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn set(&self, wind: f64, dam: Option<f64>) {
        let w = if wind.is_finite() { wind as f32 } else { 0.0 };
        self.wind
            .store(w.clamp(0.0, 80.0).to_bits(), Ordering::Relaxed);
        let d = dam.filter(|d| d.is_finite()).map_or(-1.0, |d| d as f32);
        self.dam.store(d.to_bits(), Ordering::Relaxed);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall::new(self.clone()))
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn bandpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.clamp(20.0, rate * 0.45) / rate;
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * w.cos() / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    /// Retunes in place, keeping the filter's state (the drum's canvas changes note as it speeds up).
    fn retune(&mut self, f: f32, q: f32, rate: f32) {
        let z = self.z;
        *self = Biquad::bandpass(f, q, rate);
        self.z = z;
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// One partial of a piano string: a phasor turned each sample, and its decay.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32) -> Partial {
        let w = TAU * freq / rate;
        Partial {
            // from a sine's zero, so a key's start is no step
            re: amp,
            im: 0.0,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = (self.re * self.cos - self.im * self.sin) * self.decay;
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = rest(re);
        self.im
    }
}

const PARTS: usize = 8;
const NOTES: usize = 24;

#[derive(Clone, Copy, Default)]
struct Note {
    parts: [Partial; PARTS],
    hammer: f32,
    age: f32,
    /// seconds until it sounds (a run's later notes wait their turn)
    wait: f32,
}

/// The piano's keys: semitones above A0 (27.5 Hz).
fn key(n: f32) -> f32 {
    27.5 * 2f32.powf(n / 12.0)
}

/// D minor: D, F, A and the A below.
const D2: f32 = 17.0;

/// The wind machine behind the screen.
#[derive(Default)]
struct Drum {
    /// turns a second, and the slats' phase
    turn: f32,
    slat: f32,
    scrape: f32,
    canvas: [Biquad; 2],
    retune_in: u32,
    /// the effects man's arm: never quite even, a gust in it now and then (a slow wander, −1..1)
    gust: f32,
    gust_to: f32,
    gust_in: f32,
    /// the moan: the wind round the hut's eaves and stays, a narrow band that climbs with it
    moan: [Biquad; 2],
    /// the howl: a whistle across a bottle's mouth behind the screen, its note following the crank
    whistle: f32,
    whistle_ph: [f32; 2],
}

/// The hall: a few echoes off its walls, made once.
struct Room {
    lines: Vec<Vec<f32>>,
    at: Vec<usize>,
    damp: Vec<f32>,
}

impl Room {
    fn new(rate: f32) -> Room {
        let ms = [29.7f32, 37.1, 41.1, 43.7, 31.3, 39.9];
        Room {
            lines: ms
                .iter()
                .map(|m| vec![0.0; ((m * rate / 1000.0) as usize).max(1)])
                .collect(),
            at: vec![0; ms.len()],
            damp: vec![0.0; ms.len()],
        }
    }
    fn run(&mut self, x: f32, side: usize) -> f32 {
        let mut y = 0.0;
        for k in (side * 3)..(side * 3 + 3) {
            let line = &mut self.lines[k];
            let i = self.at[k];
            let out = line[i];
            self.damp[k] = rest(self.damp[k] * 0.4 + out * 0.6);
            line[i] = rest(x + self.damp[k] * 0.72);
            self.at[k] = (i + 1) % line.len();
            y += out;
        }
        y / 3.0
    }
}

struct Hall {
    sound: Sound,
    pending: Vec<Hit>,
    notes: Vec<Note>,
    drum: Drum,
    room: Option<Room>,
    rate: f32,
    seed: u32,
    /// the tremolo while a dam holds: its clock and which key is next
    trem: f32,
    trem_hi: bool,
    /// the wood block and the slide whistle
    block: f32,
    block_bp: [Biquad; 2],
    block_pan: f32,
    whistle: f32,
    whistle_ph: f32,
}

impl Hall {
    fn new(sound: Sound) -> Hall {
        Hall {
            sound,
            pending: Vec::with_capacity(MAX_HITS),
            notes: Vec::with_capacity(NOTES),
            drum: Drum::default(),
            room: None,
            rate: 0.0,
            seed: 0x1915_0A0A,
            trem: 0.0,
            trem_hi: false,
            block: 0.0,
            block_bp: [Biquad::default(); 2],
            block_pan: 0.0,
            whistle: 0.0,
            whistle_ph: 0.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// A piano key struck (semitones above A0), how hard, after how long.
    fn piano(&mut self, n: f32, vel: f32, wait: f32) {
        let rate = self.rate;
        let f = key(n);
        let vel = vel.clamp(0.0, 1.2);
        let mut note = Note {
            hammer: 0.03 * vel,
            wait,
            ..Note::default()
        };
        for (k, p) in note.parts.iter_mut().enumerate() {
            let kf = (k + 1) as f32;
            // a piano string's stiffness sends its upper partials sharp
            let fk = f * kf * (1.0 + 0.0004 * kf * kf).sqrt();
            if fk > rate * 0.45 {
                break;
            }
            let bright = (-(kf - 1.0) * (0.7 - 0.35 * vel.min(1.0))).exp();
            let tau = (2.6 * (110.0 / f).powf(0.35)).clamp(0.4, 4.0) / kf.powf(0.6);
            *p = Partial::new(fk, 0.09 * vel * bright / kf.powf(0.8), tau, rate);
        }
        if self.notes.len() >= NOTES {
            let old = (0..self.notes.len())
                .max_by(|&a, &b| self.notes[a].age.total_cmp(&self.notes[b].age))
                .unwrap_or(0);
            self.notes.swap_remove(old);
        }
        self.notes.push(note);
    }

    fn take_hits(&mut self) {
        match self.sound.shared.lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Surge(k) => {
                    // a run down the keys, as long and hard as the surge, ending on the low D's octave
                    let v = (k / 25.0).clamp(0.35, 1.1);
                    let run = [
                        D2 + 36.0,
                        D2 + 32.0,
                        D2 + 29.0,
                        D2 + 24.0,
                        D2 + 20.0,
                        D2 + 17.0,
                        D2 + 12.0,
                    ];
                    let start = run.len() - ((k / 5.0) as usize).clamp(3, run.len());
                    for (j, &n) in run[start..].iter().enumerate() {
                        self.piano(n, v * 0.8, j as f32 * 0.055);
                    }
                    let end = (run.len() - start) as f32 * 0.055;
                    self.piano(D2, v * 1.1, end);
                    self.piano(D2 - 12.0, v, end);
                }
                Hit::Calm => {
                    for (j, n) in [D2 + 24.0, D2 + 27.0, D2 + 31.0, D2 + 36.0]
                        .iter()
                        .enumerate()
                    {
                        self.piano(*n, 0.22, j as f32 * 0.03);
                    }
                }
                Hit::Return => {
                    for n in [D2 - 12.0, D2, D2 + 3.0, D2 + 7.0] {
                        self.piano(n, 0.95, 0.0);
                    }
                }
                Hit::Fell(pan) => {
                    let rate = self.rate;
                    self.block = 1.0;
                    self.block_pan = pan;
                    self.block_bp = [
                        Biquad::bandpass(880.0, 14.0, rate),
                        Biquad::bandpass(1530.0, 10.0, rate),
                    ];
                }
                Hit::Blown => self.whistle = 1.0,
            }
        }
        self.pending.clear();
    }

    /// The tremolo the pianist keeps up while a finger holds the cold back: the low A and its octave,
    /// louder the more is held.
    fn tremolo(&mut self, dam: f32, dt: f32) {
        if dam < 0.0 {
            self.trem = 0.0;
            return;
        }
        self.trem -= dt;
        if self.trem <= 0.0 {
            self.trem = 1.0 / 9.0;
            self.trem_hi = !self.trem_hi;
            let n = if self.trem_hi { D2 + 7.0 } else { D2 - 5.0 };
            let v = 0.25 + 0.6 * (dam / 30.0).min(1.0);
            self.piano(n, v, 0.0);
        }
    }

    /// The wind machine: turned toward the wind on the screen by a man's arm (it takes him a moment, and
    /// he puts gusts into it), and the moan of the wind round the hut that rises and falls with it.
    fn drum(&mut self, wind: f32, dt: f32) -> f32 {
        let rate = self.rate;
        let pick = self.noise();
        let d = &mut self.drum;
        d.gust_in -= dt;
        if d.gust_in <= 0.0 {
            d.gust_in = 0.6 + 0.9 * (0.5 + 0.5 * pick);
            d.gust_to = pick;
        }
        d.gust = rest(d.gust + (d.gust_to - d.gust) * (dt / 0.4).min(1.0));
        let blowing = (wind / 12.0).clamp(0.0, 1.0);
        let target = (wind / 45.0).clamp(0.0, 1.3) * 3.2 * (1.0 + 0.55 * d.gust * blowing);
        d.turn = rest(d.turn + (target - d.turn) * (dt / 0.3).min(1.0));
        if d.retune_in == 0 {
            d.retune_in = 64;
            let f = 260.0 + 1250.0 * d.turn / 3.2;
            d.canvas[0].retune(f, 1.3, rate);
            d.canvas[1].retune(f * 2.4, 2.8, rate);
            let m = 120.0 + 7.5 * wind * (1.0 + 0.18 * d.gust);
            d.moan[0].retune(m, 16.0, rate);
            d.moan[1].retune(d.whistle, 30.0, rate);
        }
        d.retune_in -= 1;
        // twelve slats: each one drags across the canvas in turn
        d.slat += d.turn * 12.0 * dt;
        if d.slat >= 1.0 {
            d.slat -= d.slat.floor();
            d.scrape = 1.0;
        }
        d.scrape = rest(d.scrape * (-dt / 0.014).exp());
        let level = (d.turn / 3.2).powf(1.2);
        let rub = 0.2 + 0.8 * d.scrape;
        let n = self.noise();
        let n2 = self.noise();
        let d = &mut self.drum;
        let x = n * rub * level;
        let howl = ((wind - 8.0) / 30.0).clamp(0.0, 1.0) * (0.55 + 0.45 * d.gust);
        // the whistle climbs with the crank's speed and swoops with the gusts
        let to = 170.0 + 21.0 * wind * (1.0 + 0.1 * d.gust);
        d.whistle = rest(d.whistle + (to - d.whistle) * (dt / 0.12).min(1.0));
        for (ph, k) in d.whistle_ph.iter_mut().zip([1.0, 1.335]) {
            *ph = (*ph + TAU * d.whistle * k * dt) % TAU;
        }
        let tone = d.whistle_ph[0].sin() + 0.35 * d.whistle_ph[1].sin();
        let breath = d.moan[1].run(n2) * 6.0;
        let whistle =
            (tone * (0.75 + 0.25 * breath.clamp(-1.0, 1.0)) * 0.13 + breath * 0.05) * howl;
        let moan = d.moan[0].run(n2) * howl * 3.0;
        d.canvas[0].run(x) * 1.1 + d.canvas[1].run(x) * 0.45 + moan + whistle
    }

    fn effects(&mut self, dt: f32) -> f32 {
        let mut y = 0.0;
        if self.block > 1e-4 {
            let n = self.noise();
            let ex = if self.block > 0.97 { n } else { 0.0 };
            y += (self.block_bp[0].run(ex) * 6.0 + self.block_bp[1].run(ex) * 3.0) * self.block;
            self.block = rest(self.block * (-dt / 0.09).exp());
        }
        if self.whistle > 1e-3 {
            // the slide whistle: a pipe's note sliding down as its plunger is drawn out
            let f = 700.0 + 900.0 * self.whistle;
            self.whistle_ph = (self.whistle_ph + f * dt).fract();
            let breath = self.noise() * 0.06;
            y += ((TAU * self.whistle_ph).sin() + breath) * 0.07 * self.whistle.sqrt();
            self.whistle -= dt / 0.45;
        }
        y
    }
}

impl Hall {
    /// What the sample rate decides: the hall's delays (and the notes, tuned to the old rate, go).
    fn at_rate(&mut self, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
            self.room = Some(Room::new(self.rate));
            self.notes.clear();
        }
    }
}

impl Synth for Hall {
    fn prepare(&mut self, rate: f64) {
        self.at_rate(rate);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        // (told first by `prepare`, off the audio thread; here only if the rate moves mid-stream)
        self.at_rate(rate);
        self.take_hits();
        let wind = f32::from_bits(self.sound.wind.load(Ordering::Relaxed));
        let dam = f32::from_bits(self.sound.dam.load(Ordering::Relaxed));
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            if f % 32 == 0 {
                self.tremolo(dam, dt * 32.0);
            }
            let mut piano = 0.0;
            for note in self.notes.iter_mut() {
                if note.wait > 0.0 {
                    note.wait -= dt;
                    continue;
                }
                let s: f32 = note.parts.iter_mut().map(|p| p.tick()).sum();
                // the felt meets the string over a few milliseconds, not in a click
                let felt = (note.age / 0.004).min(1.0);
                piano +=
                    s * felt + note.hammer * (note.age * 9000.0).sin() * (-note.age * 400.0).exp();
                note.age += dt;
            }
            let wind_s = self.drum(wind, dt);
            let fx = self.effects(dt);
            let dry_l = piano * 0.8 + wind_s * 0.55 + fx * (0.5 - 0.4 * self.block_pan);
            let dry_r = piano * 0.45 + wind_s * 0.75 + fx * (0.5 + 0.4 * self.block_pan);
            let (l, r) = match self.room.as_mut() {
                Some(room) => (room.run(dry_l, 0), room.run(dry_r, 1)),
                None => (0.0, 0.0),
            };
            // the hall's level: about where the other toys sit
            let o = [dry_l + 0.35 * l, dry_r + 0.35 * r].map(|s| {
                let s = s * 2.2;
                s / (1.0 + s.abs())
            });
            if channels >= 2 {
                out[f * channels] = o[0];
                out[f * channels + 1] = o[1];
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (o[0] + o[1]);
            }
        }
        self.notes.retain(|n| n.age < 4.5);
    }
}
