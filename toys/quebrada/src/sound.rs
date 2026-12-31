//! The sound, as a Mexico City cartoon of 1936 might have carried it on its optical track (mono, its highs
//! cut and its grain hissing: `voice::optical::Track`): a small band of the comedia ranchera's years,
//! vihuela and guitarrón strumming a son in six-eight, a pair of trumpets for the diana the crowd's band
//! plays a dive into white water, a tarola's roll while the diver stands waiting, a slide whistle for the
//! drop (the cartoons' own sign for it), the splash, a wood block and a jaw harp's boing for the shallows;
//! under it all the surf in the gulch and the crowd. The sim drives it: every touch is heard at once.

use crate::vox::{self, Vox};
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{rest, sine, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// a diver pushed off; the drop lasts `fall` seconds
    Push { fall: f32 },
    /// into the water: 2 white, 1 clean, 0 the shallows; `streak` white ones in a row
    Entry { grade: u8, streak: u32 },
    /// a touch that sends no one: the band answers it
    Touch,
    /// the flags blown off, a new show
    Gust,
    /// the show beat the best
    Best,
}

const MAX_HITS: usize = 32;

#[derive(Default)]
pub struct Shared {
    hits: Mutex<Vec<Hit>>,
    /// the surge pouring into the gulch (0..1)
    pub churn: Ear,
    /// a diver standing ready for the reader (0/1)
    pub ready: Ear,
    /// the crowd's waiting (0..1)
    pub hush: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Shared>);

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

/// A plucked string: a few partials, each a turning phasor with its own decay.
#[derive(Clone, Copy, Default)]
struct Pluck {
    re: [f32; 5],
    im: [f32; 5],
    c: [f32; 5],
    s: [f32; 5],
    d: [f32; 5],
}

impl Pluck {
    fn start(&mut self, hz: f32, amp: f32, ring: f32, bright: f32, sr: f32) {
        for k in 0..5 {
            let n = (k + 1) as f32;
            let w = TAU * hz * n / sr;
            let a = amp * bright.powi(k as i32) / n.sqrt();
            self.re[k] = 0.0;
            self.im[k] = a;
            self.c[k] = w.cos();
            self.s[k] = w.sin();
            self.d[k] = (-6.9 / (ring / n.sqrt() * sr)).exp();
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let mut out = 0.0;
        for k in 0..5 {
            let re = rest((self.re[k] * self.c[k] - self.im[k] * self.s[k]) * self.d[k]);
            self.im[k] = rest((self.re[k] * self.s[k] + self.im[k] * self.c[k]) * self.d[k]);
            self.re[k] = re;
            out += re;
        }
        out
    }
}

const PLUCKS: usize = 20;

/// A trumpet: a few harmonics, a breathy attack, a little vibrato; its notes queued as (start, semis,
/// length) from the phrase's start.
#[derive(Clone, Copy, Default)]
struct Horn {
    phase: f32,
    env: Glide,
    t: f32,
    notes: [(f32, f32, f32); 16],
    len: usize,
    base: f32,
}

impl Horn {
    fn play(&mut self, notes: &[(f32, f32, f32)], base: f32) {
        self.len = notes.len().min(16);
        self.notes[..self.len].copy_from_slice(&notes[..self.len]);
        self.t = 0.0;
        self.base = base;
    }
    fn tick(&mut self, sr: f32) -> f32 {
        if self.len == 0 {
            return 0.0;
        }
        self.t += 1.0 / sr;
        let mut target = 0.0;
        let mut semis = 0.0;
        for &(at, s, l) in &self.notes[..self.len] {
            if self.t >= at && self.t < at + l {
                target = 1.0;
                semis = s;
            }
        }
        let last = self.notes[self.len - 1];
        if self.t > last.0 + last.2 + 0.5 {
            self.len = 0;
        }
        let e = self
            .env
            .to(target, if target > 0.0 { 0.006 } else { 0.002 });
        if e < 1e-5 {
            return 0.0;
        }
        let hz = self.base * 2f32.powf(semis / 12.0) * (1.0 + 0.004 * sine(self.t * 5.5));
        self.phase = (self.phase + hz / sr).fract();
        let mut x = 0.0;
        for n in 1..7 {
            // brassier as it gets louder: the upper harmonics come in with the breath
            x += sine(self.phase * n as f32) * (e.powi(n.min(3)) / n as f32);
        }
        x * e
    }
}

struct Voice {
    shared: Arc<Shared>,
    noise: Noise,
    pink: Pink,
    surf: Svf,
    crowd: [Svf; 2],
    crowd_env: Glide,
    roar: Strike,
    roll: Glide,
    roll_t: f32,
    whistle: (f32, f32, f32),
    wphase: f32,
    splash: Strike,
    splash_size: f32,
    splash_lp: OnePole,
    thump: (Strike, f32),
    thump_amp: f32,
    vox: Vox,
    block: Strike,
    boing: (Strike, f32),
    gust: Strike,
    plucks: [Pluck; PLUCKS],
    next_pluck: usize,
    horns: [Horn; 2],
    beat: f32,
    track: Track,
    taken: Vec<Hit>,
}

/// The son's chords: C, F, G7, C (in Hz, low to high), a bar each, and the guitarrón's roots.
const CHORDS: [[f32; 4]; 4] = [
    [261.6, 329.6, 392.0, 523.3],
    [261.6, 349.2, 440.0, 523.3],
    [246.9, 293.7, 392.0, 349.2 * 2.0],
    [261.6, 329.6, 392.0, 523.3],
];
const ROOTS: [f32; 4] = [65.4, 87.3, 98.0, 65.4];
/// A bar of six-eight: where the strums fall (eighths), the bass's two.
const STRUMS: [f32; 4] = [0.0, 2.0, 3.0, 5.0];
const EIGHTH: f32 = 0.17;

/// The diana's fanfare (start s, semitones over the horn's base, length s), in our own notes.
const DIANA: [(f32, f32, f32); 10] = [
    (0.0, 0.0, 0.12),
    (0.14, 5.0, 0.12),
    (0.28, 9.0, 0.12),
    (0.42, 12.0, 0.3),
    (0.76, 9.0, 0.12),
    (0.9, 12.0, 0.12),
    (1.04, 9.0, 0.12),
    (1.18, 5.0, 0.12),
    (1.32, 9.0, 0.12),
    (1.46, 12.0, 0.7),
];

/// The shallows' answer from the band: four falling steps, the last held.
const WAH: [(f32, f32, f32); 4] = [
    (0.35, 0.0, 0.26),
    (0.66, -1.0, 0.26),
    (0.97, -2.0, 0.26),
    (1.28, -3.0, 0.95),
];

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        Voice {
            shared,
            noise: Noise::new(0x5eed_a5a5),
            pink: Pink::default(),
            surf: Svf::default(),
            crowd: [Svf::default(); 2],
            crowd_env: Glide::default(),
            roar: Strike::default(),
            roll: Glide::default(),
            roll_t: 0.0,
            whistle: (0.0, 0.0, 0.0),
            wphase: 0.0,
            splash: Strike::default(),
            splash_size: 0.0,
            splash_lp: OnePole::default(),
            thump: (Strike::default(), 0.0),
            thump_amp: 0.0,
            vox: Vox::default(),
            block: Strike::default(),
            boing: (Strike::default(), 0.0),
            gust: Strike::default(),
            plucks: [Pluck::default(); PLUCKS],
            next_pluck: 0,
            horns: [Horn::default(); 2],
            beat: 0.0,
            track: Track::new(6500.0, 0.004),
            taken: Vec::with_capacity(MAX_HITS),
        }
    }

    fn pluck(&mut self, hz: f32, amp: f32, ring: f32, bright: f32, sr: f32) {
        let i = self.next_pluck;
        self.next_pluck = (i + 1) % PLUCKS;
        self.plucks[i].start(hz, amp, ring, bright, sr);
    }

    fn strum(&mut self, chord: usize, amp: f32, sr: f32) {
        for &hz in &CHORDS[chord % 4] {
            self.pluck(hz, amp, 0.5, 0.55, sr);
        }
    }

    fn take(&mut self, sr: f32) {
        self.taken.clear();
        if let Ok(mut v) = self.shared.hits.try_lock() {
            self.taken.extend(v.drain(..));
        }
        for i in 0..self.taken.len() {
            let h = self.taken[i];
            self.start(h, sr);
        }
    }

    fn start(&mut self, h: Hit, sr: f32) {
        match h {
            Hit::Push { fall } => {
                self.whistle = (0.0, fall.max(0.2), 1.0);
                self.pluck(ROOTS[0] * 2.0, 0.5, 0.4, 0.4, sr);
            }
            Hit::Entry { grade, streak } => self.entry(grade, streak, sr),
            Hit::Touch => self.strum(0, 0.12, sr),
            Hit::Gust => self.gust.start(0.25, 1.4),
            Hit::Best => {
                self.horns[0].play(&DIANA, 523.3);
                self.horns[1].play(&DIANA, 659.3);
                self.roar.start(0.2, 3.5);
            }
        }
    }

    fn entry(&mut self, grade: u8, streak: u32, sr: f32) {
        self.whistle.2 = 0.0;
        self.splash_size = [0.35, 0.6, 1.0][grade.min(2) as usize];
        self.splash.start(0.004, 0.5 + 0.8 * self.splash_size);
        // the bombo's blow (white, clean) or the floor's thud (the shallows), at the moment he goes in
        let (hz, amp, ring) =
            [(58.0, 1.1, 0.4), (70.0, 0.45, 0.35), (46.0, 1.0, 0.6)][grade.min(2) as usize];
        self.thump = (Strike::default(), hz);
        self.thump_amp = amp;
        self.thump.0.start(0.002, ring);
        self.vox.say(match grade {
            2 => &vox::OLE,
            1 => &vox::AH,
            _ => &vox::OOF,
        });
        match grade {
            2 => {
                // the diana, a step higher for each in a row
                let up = 2f32.powf((streak.saturating_sub(1).min(5)) as f32 / 12.0);
                self.horns[0].play(&DIANA, 392.0 * up);
                self.horns[1].play(&DIANA, 493.9 * up);
                self.roar.start(0.15, 2.8);
                for (i, &r) in ROOTS.iter().enumerate().take(2) {
                    self.pluck(r, 0.7 - 0.2 * i as f32, 1.0, 0.5, sr);
                }
            }
            1 => {
                self.strum(0, 0.3, sr);
                self.pluck(ROOTS[0], 0.6, 0.8, 0.5, sr);
                self.roar.start(0.2, 1.2);
            }
            _ => {
                // the band's sad trombone, played on the trumpets: wah, wah, wah, waah
                self.horns[0].play(&WAH, 233.1);
                self.horns[1].len = 0;
                self.block.start(0.001, 0.12);
                self.boing = (Strike::default(), 0.0);
                self.boing.0.start(0.005, 1.1);
            }
        }
    }

    /// The band's son, going on under it all, quieter while the crowd waits for a dive.
    fn band(&mut self, sr: f32) {
        let prev = self.beat;
        self.beat += 1.0 / (sr * EIGHTH);
        let bar_len = 6.0;
        let (b0, b1) = (prev % (bar_len * 4.0), self.beat % (bar_len * 4.0));
        let bar = (b1 / bar_len) as usize;
        let within = b1 % bar_len;
        let hush = self.shared.hush.get().clamp(0.0, 1.0);
        let amp = 0.10 * (1.0 - 0.75 * hush);
        for &s in &STRUMS {
            let at = bar as f32 * bar_len + s;
            if (b0 < at && b1 >= at) || (b1 < b0 && at < b1) {
                self.strum(bar, amp, sr);
                if s == 0.0 || s == 3.0 {
                    self.pluck(ROOTS[bar], amp * 3.0, 0.6, 0.45, sr);
                }
            }
        }
        let _ = within;
        if self.beat > 1.0e6 {
            self.beat = 0.0;
        }
    }

    fn sample(&mut self, sr: f32) -> f32 {
        let w = self.noise.white();
        let p = self.pink.tick(w);
        // the surf: a hush always, a roar as a surge pours in
        let churn = self.shared.churn.get().clamp(0.0, 1.0);
        let surf = self.surf.tick(p, 250.0 + 1800.0 * churn, 0.7, sr).low * (0.10 + 0.55 * churn);
        // the crowd: murmur, and their roar
        let roar = self.roar.tick(sr);
        let want = 0.04 + 0.5 * roar;
        let lvl = self.crowd_env.to(want, 0.0005);
        let c = self.crowd[0].tick(w, 520.0, 1.6, sr).band
            + 0.7 * self.crowd[1].tick(w, 1250.0, 2.2, sr).band;
        let crowd = c * lvl * (0.8 + 0.2 * sine(self.roll_t * 1.3));
        // the tarola's roll while the reader's diver stands waiting
        self.roll_t += 1.0 / sr;
        let r = self
            .roll
            .to(self.shared.ready.get().clamp(0.0, 1.0), 0.0003);
        let stroke = (self.roll_t * 26.0).fract();
        let roll = w * r * 0.12 * (-stroke * 9.0).exp() * (0.7 + 0.3 * sine(self.roll_t * 0.4));
        let mut x = surf + crowd + roll;
        x += self.drop(sr);
        x += self.vox.tick(sr);
        x += self.wet(w, sr);
        for pl in &mut self.plucks {
            x += pl.tick() * 0.5;
        }
        for h in &mut self.horns {
            x += h.tick(sr) * 0.16;
        }
        x
    }

    /// The slide whistle for the drop, and the gust's whoosh.
    fn drop(&mut self, sr: f32) -> f32 {
        let (t, dur, on) = self.whistle;
        let mut x = 0.0;
        if on > 0.0 {
            let u = (t / dur).min(1.0);
            let hz = 1500.0 * (1.0 - u) + 330.0 * u;
            self.whistle.0 = t + 1.0 / sr;
            let vib = 1.0 + 0.012 * sine(self.roll_t * 6.0);
            self.wphase = (self.wphase + hz * vib / sr).fract();
            x += sine(self.wphase) * 0.07 * (u * 12.0).min(1.0);
            if t > dur + 0.2 {
                self.whistle.2 = 0.0;
            }
        }
        let g = self.gust.tick(sr);
        x + self.noise.white() * g * 0.08
    }

    /// The splash, its thump, and the shallows' wood block and boing.
    fn wet(&mut self, w: f32, sr: f32) -> f32 {
        let s = self.splash.tick(sr);
        let mut x = self
            .splash_lp
            .low(w, 900.0 + 3000.0 * self.splash_size * s, sr)
            * s
            * 0.5
            * self.splash_size;
        if self.thump.0.sounding() {
            let th = self.thump.0.tick(sr);
            self.thump.1 *= 0.99995;
            x += sine(self.thump.0.age() * self.thump.1) * th * 0.45 * self.thump_amp;
        }
        if self.block.sounding() {
            let b = self.block.tick(sr);
            let a = self.block.age().min(1.0);
            x += (sine(a * 880.0) + 0.5 * sine(a * 1870.0)) * b * 0.35;
        }
        if self.boing.0.sounding() {
            let bo = self.boing.0.tick(sr);
            let a = self.boing.0.age().min(2.0);
            self.boing.1 = (self.boing.1 + (110.0 + 40.0 * sine(a * 7.0)) / sr).fract();
            let v = sine(self.boing.1);
            x += (v + 0.6 * sine(self.boing.1 * 3.0) * (1.0 - a)) * bo * 0.18;
        }
        x
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.take(sr);
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            self.band(sr);
            let x = self.sample(sr);
            let y = self.track.tick(x, sr);
            let y = toy_kit::voice::soft(y * 1.3);
            for c in frame.iter_mut() {
                *c = y;
            }
        }
    }
}
