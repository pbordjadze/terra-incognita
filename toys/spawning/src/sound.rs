//! The sound, as Light Sound Dimension played beside Bill Ham's projectors (San Francisco, 1967): improvised
//! experimental jazz, a bass and a drummer, following the light. Made live from the reef: each colony that
//! lets go plucks the bass's string at its own note (left to right, low to high, panned where it stands),
//! so the reef spawning together is a run of notes; a held finger is a mallet roll on a cymbal swelling as
//! the polyps set; every egg fertilised at the surface is a small ping of the ride's bell, so a good slick
//! glitters; a fish's bite is a stick's click on the rim; brushes circle the snare, more in the dark; a finger
//! on the dish is a mallet's stroke on the cymbal at once; the twilight is the bass bowed low on its open E;
//! the moon coming up is a bowed harmonic. All of it a small room's sound, a little dry.
//!
//! The strings are plucked strings in Karplus and Strong's manner (a delay line of noise, averaged as it
//! goes round); the cymbals sums of inharmonic partials; nothing recorded.

use std::sync::Arc;
use toy_kit::voice::{fall, pan, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Each colony's note (E minor pentatonic, from E2), left to right.
pub const NOTES: [f32; 7] = [82.41, 98.0, 110.0, 123.47, 146.83, 164.81, 196.0];
const STRINGS: usize = 6;
const PINGS: usize = 6;
/// The longest string's delay line (the lowest note at the highest rate a device gives).
const LINE: usize = 192_000 / 70;

#[derive(Default)]
pub struct Ears {
    /// the reader's own setting (0..1) and the reef's (the most set colony's)
    pub mine: Ear,
    pub reef: Ear,
    /// the dark (0..1), the moon up (0..1), bundles rising (0..1)
    pub dark: Ear,
    pub moon: Ear,
    pub rising: Ear,
    /// colonies letting go (a count each), eggs fertilised (a count, and where across), bites
    pub plucks: [Ear; 7],
    pub pings: Ear,
    pub ping_at: Ear,
    pub bites: Ear,
    /// a finger on the dish (anyone's): the mallet's first stroke on the cymbal
    pub touch: Ear,
    /// the twilight left (0..1)
    pub dusk: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    /// A colony let go (or a reader came: their colony's note).
    pub fn pluck(&self, colony: usize) {
        self.0.plucks[colony % 7].add(1.0);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            rate: 48_000.0,
            noise: Noise::new(0x5EA_C0A1),
            strings: (0..STRINGS)
                .map(|_| Pluck {
                    line: vec![0.0; LINE],
                    len: 2,
                    at: 0,
                    pan: 0.0,
                    amp: 0.0,
                    last: 0.0,
                })
                .collect(),
            next: 0,
            pings: [Ping::default(); PINGS],
            next_ping: 0,
            since_ping: 1.0,
            click: 9.0,
            roll: Svf::default(),
            strike: 9.0,
            strike_amp: 0.0,
            arco: [0.0; 4],
            air: [Svf::default(), Svf::default()],
            out: [Svf::default(), Svf::default()],
            brush: Svf::default(),
            body: Svf::default(),
            dc: [OnePole::default(); 2],
            levels: [Glide::default(); 6],
            bow: 0.0,
            t: 0.0,
            gap: 0.0,
            queue: [0.0; 7],
        })
    }
}

struct Pluck {
    line: Vec<f32>,
    len: usize,
    at: usize,
    pan: f32,
    amp: f32,
    last: f32,
}

#[derive(Default, Clone, Copy)]
struct Ping {
    hz: f32,
    age: f32,
    pan: f32,
    phase: [f32; 4],
    loud: f32,
}

struct Voice {
    ears: Arc<Ears>,
    rate: f32,
    noise: Noise,
    strings: Vec<Pluck>,
    next: usize,
    pings: [Ping; PINGS],
    next_ping: usize,
    since_ping: f32,
    click: f32,
    roll: Svf,
    /// seconds since a finger's stroke on the cymbal, and how hard
    strike: f32,
    strike_amp: f32,
    /// the twilight's bowed bass: its partials' phases
    arco: [f32; 4],
    /// the drummer's noises, low-passed twice so no hiss reaches the top of the hearing
    air: [Svf; 2],
    /// the whole, left and right, low-passed once more
    out: [Svf; 2],
    brush: Svf,
    body: Svf,
    dc: [OnePole; 2],
    /// mine, reef, dark, moon, rising, dusk
    levels: [Glide; 6],
    bow: f32,
    t: f32,
    gap: f32,
    /// plucks waiting (a colony's several, spread a little in time as a bassist's hand would)
    queue: [f32; 7],
}

/// The partials of a small ride's bell (ratios to its lowest), loosely after a struck cymbal's.
const BELL: [f32; 4] = [1.0, 1.59, 2.14, 2.83];

impl Voice {
    fn pluck(&mut self, colony: usize) {
        let hz = NOTES[colony.min(6)];
        let len = ((self.rate / hz) as usize).clamp(2, LINE - 1);
        let s = &mut self.strings[self.next];
        self.next = (self.next + 1) % STRINGS;
        s.len = len;
        s.at = 0;
        s.pan = (colony as f32 / 3.0 - 1.0) * 0.7;
        s.amp = 1.0;
        // the finger's pull: noise, softened (a fingertip, not a pick)
        let mut lp = 0.0;
        for i in 0..len {
            let w = self.noise.white();
            lp += (w - lp) * 0.35;
            s.line[i] = lp;
        }
    }

    fn take(&mut self) {
        for c in 0..7 {
            self.queue[c] = (self.queue[c] + self.ears.plucks[c].take()).min(3.0);
        }
        let n = self.ears.pings.take();
        let at = self.ears.ping_at.get();
        if n > 0.0 && self.since_ping > 0.06 {
            self.since_ping = 0.0;
            let p = &mut self.pings[self.next_ping];
            self.next_ping = (self.next_ping + 1) % PINGS;
            let r = self.noise.uniform();
            *p = Ping {
                hz: 1250.0 + 700.0 * r,
                age: 0.0,
                pan: (at * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.8,
                phase: [0.0; 4],
                loud: (0.5 + n * 0.1).min(1.0),
            };
        }
        if self.ears.bites.take() > 0.0 && self.click > 0.15 {
            self.click = 0.0;
        }
        let touch = self.ears.touch.take();
        if touch > 0.0 && self.strike > 0.05 {
            self.strike = 0.0;
            self.strike_amp = touch.min(1.0);
        }
    }

    fn sample(&mut self, block: f32) -> (f32, f32) {
        let sr = self.rate;
        let dt = 1.0 / sr;
        // (wrapped, so its phases keep their precision however long the toy plays)
        self.t = (self.t + dt) % 1000.0;
        self.since_ping = (self.since_ping + dt).min(10.0);
        self.click = (self.click + dt).min(10.0);
        self.strike = (self.strike + dt).min(10.0);
        // plucks queued: one at a time, a little apart
        self.gap -= dt;
        if self.gap <= 0.0 {
            self.gap = 0.09;
            for c in 0..7 {
                if self.queue[c] >= 1.0 {
                    self.queue[c] -= 1.0;
                    self.pluck(c);
                    break;
                }
            }
        }
        let g = Glide::rate(0.08, sr);
        let mine = self.levels[0].to(self.ears.mine.get().clamp(0.0, 1.0), g);
        let reef = self.levels[1].to(self.ears.reef.get().clamp(0.0, 1.0), g);
        let dark = self.levels[2].to(self.ears.dark.get().clamp(0.0, 1.0), g * 0.2);
        let moon = self.levels[3].to(self.ears.moon.get().clamp(0.0, 1.0), g * 0.2);
        let rising = self.levels[4].to(self.ears.rising.get().clamp(0.0, 1.0), g);
        let dusk = self.levels[5].to(self.ears.dusk.get().clamp(0.0, 1.0), g * 0.2);
        let (mut l, mut r) = (0.0, 0.0);
        // the bass
        for s in self.strings.iter_mut() {
            if s.amp < 1e-4 {
                continue;
            }
            let i = s.at;
            let j = (i + 1) % s.len;
            let y = s.line[i];
            let avg = settled(rest((y + s.line[j]) * 0.5 * 0.9965));
            s.line[i] = avg;
            s.at = j;
            s.amp *= 0.99998;
            if s.at == 0 && s.line.iter().take(s.len).all(|v| v.abs() < 1e-5) {
                s.amp = 0.0;
            }
            s.last = y;
            let (pl, pr) = pan(s.pan);
            l += y * pl;
            r += y * pr;
        }
        let bass = self.body.tick((l + r) * 0.5, 95.0, 1.2, sr);
        let thump = bass.low * 0.6;
        l = l * 0.9 + thump;
        r = r * 0.9 + thump;
        // the ride's bell
        for p in self.pings.iter_mut() {
            if p.age > 2.0 {
                continue;
            }
            let mut v = 0.0;
            for (k, ratio) in BELL.iter().enumerate() {
                p.phase[k] = (p.phase[k] + p.hz * ratio * dt).fract();
                v += (p.phase[k] * std::f32::consts::TAU).sin()
                    * fall(p.age, 0.35 / (1.0 + k as f32 * 0.7));
            }
            p.age = (p.age + dt).min(10.0);
            let (pl, pr) = pan(p.pan);
            l += v * 0.05 * p.loud * pl;
            r += v * 0.05 * p.loud * pr;
        }
        // the noise the drummer makes: brushes circling the snare from the first light (more in the dark),
        // a mallet's stroke on the cymbal the moment a finger touches and its roll while polyps set, a rim
        // click
        let n = self.noise.white();
        let swirl = 0.55 + 0.45 * (self.t * 2.8).sin().abs();
        let brush = self.brush.tick(n, 3200.0, 1.3, sr).band * (0.65 + 0.35 * dark) * swirl * 0.07;
        let stroke = fall(self.strike, 0.5) * self.strike_amp;
        let roll_amp = (mine.sqrt() * 0.8 + reef * 0.3 + rising * 0.25 + stroke).min(1.3);
        let roll =
            self.roll.tick(n, 2400.0 + 1200.0 * mine, 0.35, sr).band * roll_amp * roll_amp * 0.08;
        let tick = n * fall(self.click, 0.004) * 0.25;
        let a = self.air[0].tick(brush + roll + tick, 5200.0, 0.7, sr).low;
        let air = self.air[1].tick(a, 6500.0, 0.7, sr).low;
        l += air * 0.9;
        r += air * 0.9;
        // the twilight: the bass bowed long and low on its open E, fading as the dark comes
        let arco = dusk * dusk * 0.12 * (0.8 + 0.2 * (self.t * 0.31).sin());
        let mut bow = 0.0;
        for (k, ph) in self.arco.iter_mut().enumerate() {
            let hz = 82.41 * (k + 1) as f32 * (1.0 + 0.003 * (self.t * 4.6).sin());
            *ph = (*ph + hz * dt).fract();
            bow += (*ph * std::f32::consts::TAU).sin() / (k + 1) as f32;
        }
        l += bow * arco;
        r += bow * arco * 0.9;
        // the moon: a bowed harmonic while it comes up
        let swell = moon * (1.0 - moon) * 4.0;
        self.bow = (self.bow + 392.0 * (1.0 + 0.004 * (self.t * 5.5).sin()) * dt).fract();
        let h = (self.bow * std::f32::consts::TAU).sin() * swell * 0.035;
        l += h * 0.8;
        r += h;
        let _ = block;
        // (a blocker for what the strings' pull leaves off centre)
        let (dl, dr) = (self.dc[0].low(l, 18.0, sr), self.dc[1].low(r, 18.0, sr));
        let (l, r) = (soft((l - dl) * 2.1) * 0.85, soft((r - dr) * 2.1) * 0.85);
        // (the small room's air: nothing much above eleven kilohertz)
        (
            self.out[0].tick(l, 11_000.0, 0.7, sr).low,
            self.out[1].tick(r, 11_000.0, 0.7, sr).low,
        )
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = (rate as f32).clamp(8000.0, 192_000.0);
        for s in self.strings.iter_mut() {
            s.amp = 0.0;
            s.len = s.len.clamp(2, LINE - 1);
            s.at = 0;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = (rate as f32).clamp(8000.0, 192_000.0);
        if (rate - self.rate).abs() > 1.0 {
            self.rate = rate;
        }
        self.take();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let block = frames as f32 / self.rate;
        for f in out.chunks_mut(ch) {
            let (l, r) = self.sample(block);
            put(f, l, r);
        }
    }
}
