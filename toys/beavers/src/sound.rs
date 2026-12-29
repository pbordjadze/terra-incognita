//! The sound, as a Warsaw sound film of the mid-1930s carried it: one optical track, its narrow band, its
//! hiss and its crackle, mono. The Themersons' *Short Circuit* (1935) had music written for it by the young
//! Witold Lutosławski, who sent them each part as a piano reduction (Muras 2016); so the score here is a
//! piano, and the stream plays it.
//!
//! What the beavers hear is what you hear. Every leak trickles in bubbles, each ringing at its own pitch as
//! it forms (Minnaert's resonance: a bubble of radius r mm rings near 3.26/r kHz) and rising a little as it
//! goes: a big flow makes big bubbles and a low trickle, a thin one a high quick one, and the further the
//! water falls the louder. A gap under the stream below makes none. Water over the crest is a rush; the
//! stream coming in, a soft babble far off. A stick laid knocks, mud squelches, a diving beaver splashes,
//! a tail slaps flat on the water. As the pond rises past each mark the piano plays the next note up a
//! Lydian scale (our choice, unattested); when the door goes under, a chord.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The most leaks heard at once (the loudest), and bubbles sounding.
pub const VOICES: usize = 12;
const BUBBLES: usize = 40;
const NOTES: usize = 12;
const MAX_HITS: usize = 48;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a stick knocked into place (how hard)
    Knock(f32),
    /// mud pressed in
    Squelch(f32),
    /// a beaver diving
    Splash(f32),
    /// a beaver's tail slapped on the water
    Slap(f32),
    /// a piano note (Hz, how hard)
    Note(f32, f32),
    /// the ice: a glassy tick as it grows, a ring as it closes
    Ice(f32),
    /// a stick torn away and tumbling
    Tumble(f32),
    /// the ice shutting over the pond: a boom under it and the sheet's falling whine
    Crack(f32),
    /// a finger on a leak: for a moment that leak alone is heard, the rest held down (the silent one
    /// heard as a hush)
    Listen(Trickle),
}

/// One leak as heard: bubbles a second, their radius (mm), how loud.
#[derive(Clone, Copy, Default, Debug)]
pub struct Trickle {
    pub rate: f32,
    pub radius: f32,
    pub level: f32,
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    leaks: [Trickle; VOICES],
    rush: f32,
    inflow: f32,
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
    /// What the stream sounds like now: the loudest leaks, the rush over the crest, the inflow.
    pub fn set(&self, leaks: &[Trickle; VOICES], rush: f32, inflow: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.leaks = *leaks;
            s.rush = rush;
            s.inflow = inflow;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A ringing thing: a phasor turned each sample, its pitch gliding by `glide` a second (a factor), and
/// its decay.
#[derive(Clone, Copy, Default)]
struct Ring {
    re: f32,
    im: f32,
    w: f32,
    c: f32,
    s: f32,
    /// the pitch's factor every 32 samples, and the count to the next
    glide: f32,
    n: u32,
    decay: f32,
}

impl Ring {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32, glide: f32) -> Ring {
        let w = TAU * freq / rate;
        // (it starts at its zero crossing, so a bubble opens without a click)
        Ring {
            re: amp,
            im: 0.0,
            w,
            c: w.cos(),
            s: w.sin(),
            glide: (1.0 + glide / rate).powi(32),
            n: 0,
            decay: (-1.0 / (tau.max(1e-3) * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.c - self.im * self.s) * self.decay);
        self.im = rest((self.re * self.s + self.im * self.c) * self.decay);
        self.re = re;
        if self.glide != 1.0 {
            self.n += 1;
            if self.n >= 32 {
                self.n = 0;
                self.w = (self.w * self.glide).min(2.8);
                self.c = self.w.cos();
                self.s = self.w.sin();
            }
        }
        self.im
    }
    fn live(&self) -> bool {
        self.re.abs() + self.im.abs() > 1e-5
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
        let w = TAU * f.min(rate * 0.45) / rate;
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * w.cos() / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn lowpass(f: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(rate * 0.45) / rate;
        let al = w.sin() / (2.0 * 0.707);
        let c = w.cos();
        let a0 = 1.0 + al;
        Biquad {
            b: [(1.0 - c) / 2.0 / a0, (1.0 - c) / a0, (1.0 - c) / 2.0 / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn highpass(f: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(rate * 0.45) / rate;
        let al = w.sin() / (2.0 * 0.707);
        let c = w.cos();
        let a0 = 1.0 + al;
        Biquad {
            b: [(1.0 + c) / 2.0 / a0, -(1.0 + c) / a0, (1.0 + c) / 2.0 / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// A burst of filtered noise: a splash, a slap's crack, a squelch, the wood's knock.
#[derive(Clone, Copy, Default)]
struct Burst {
    bp: Biquad,
    bp2: Biquad,
    left: f32,
    amp: f32,
    decay: f32,
    /// a click rather than noise: one impulse into the resonators
    click: bool,
}

/// A piano note: six partials, a touch stiff, and its hammer.
#[derive(Clone, Copy, Default)]
struct Note {
    parts: [Ring; 6],
    age: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    leaks: [Trickle; VOICES],
    rush: f32,
    inflow: f32,
    /// when each leak's next bubble is due (s)
    due: [f32; VOICES],
    babble_due: f32,
    /// how much the leaks' bubbles are held down when many run at once (the track's level)
    crowd: f32,
    /// the leak a finger is on, how long more it is heard alone, and its next bubble
    listen: Trickle,
    listen_left: f32,
    listen_due: f32,
    bubbles: [Ring; BUBBLES],
    next_bubble: usize,
    notes: [Note; NOTES],
    next_note: usize,
    bursts: [Burst; 12],
    next_burst: usize,
    rush_f: [Biquad; 2],
    pink: [f32; 3],
    track: [Biquad; 3],
    crackle: f32,
    rate: f32,
    seed: u32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            leaks: [Trickle::default(); VOICES],
            rush: 0.0,
            inflow: 0.0,
            due: [0.0; VOICES],
            babble_due: 0.0,
            crowd: 1.0,
            listen: Trickle::default(),
            listen_left: 0.0,
            listen_due: 0.0,
            bubbles: [Ring::default(); BUBBLES],
            next_bubble: 0,
            notes: [Note::default(); NOTES],
            next_note: 0,
            bursts: [Burst::default(); 12],
            next_burst: 0,
            rush_f: [Biquad::default(); 2],
            pink: [0.0; 3],
            track: [Biquad::default(); 3],
            crackle: 0.0,
            rate: 0.0,
            seed: 0x0BEA_7E25,
        }
    }

    fn build(&mut self, rate: f32) {
        self.rate = rate;
        self.rush_f = [Biquad::lowpass(1400.0, rate), Biquad::highpass(160.0, rate)];
        // the optical track of the time: little under 100 Hz, little over 6 kHz
        self.track = [
            Biquad::highpass(90.0, rate),
            Biquad::lowpass(6000.0, rate),
            Biquad::lowpass(7500.0, rate),
        ];
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn bubble(&mut self, radius_mm: f32, amp: f32) {
        let r = radius_mm.clamp(0.6, 9.0);
        let f = 3260.0 / r;
        // small bubbles ring briefly, big ones a little longer; each rises in pitch as it goes
        let tau = 0.006 + 0.0035 * r;
        self.bubbles[self.next_bubble] =
            Ring::new(f, amp, tau, self.rate, 2.5 + 0.6 * self.noise());
        self.next_bubble = (self.next_bubble + 1) % BUBBLES;
    }

    fn burst(&mut self, b: Burst) {
        self.bursts[self.next_burst] = b;
        self.next_burst = (self.next_burst + 1) % self.bursts.len();
    }

    fn note(&mut self, freq: f32, vel: f32) {
        let rate = self.rate;
        let mut n = Note::default();
        for (k, p) in n.parts.iter_mut().enumerate() {
            let kf = (k + 1) as f32;
            let f = freq * kf * (1.0 + 0.0004 * kf * kf).sqrt();
            let amp = if f < rate * 0.45 {
                vel * 0.05 / kf.powf(1.1)
            } else {
                0.0
            };
            *p = Ring::new(
                f,
                amp,
                (2.6 / (1.0 + 0.6 * (kf - 1.0))) * (220.0 / freq).sqrt().clamp(0.5, 1.6),
                rate,
                0.0,
            );
        }
        self.notes[self.next_note] = n;
        self.next_note = (self.next_note + 1) % NOTES;
    }

    fn take(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => {
                self.pending.append(&mut s.hits);
                self.leaks = s.leaks;
                self.rush = s.rush;
                self.inflow = s.inflow;
            }
            Err(_) => return,
        }
        let busy: f32 = self.leaks.iter().map(|l| l.rate * l.level).sum();
        self.crowd = 1.0 / (1.0 + busy / 5.0).sqrt();
        let rate = self.rate;
        for i in 0..self.pending.len() {
            let h = self.pending[i];
            let b = match h {
                Hit::Knock(v) => Burst {
                    bp: Biquad::bandpass(520.0 + 120.0 * self.noise(), 9.0, rate),
                    bp2: Biquad::bandpass(1350.0, 7.0, rate),
                    left: 0.25,
                    amp: 1.6 * v,
                    decay: 0.0,
                    click: true,
                },
                Hit::Tumble(v) => Burst {
                    bp: Biquad::bandpass(330.0 + 80.0 * self.noise(), 6.0, rate),
                    bp2: Biquad::bandpass(900.0, 5.0, rate),
                    left: 0.25,
                    amp: 1.2 * v,
                    decay: 0.0,
                    click: true,
                },
                Hit::Squelch(v) => Burst {
                    bp: Biquad::bandpass(260.0, 1.4, rate),
                    bp2: Biquad::bandpass(700.0, 2.0, rate),
                    left: 0.16,
                    amp: 0.32 * v,
                    decay: 0.16,
                    click: false,
                },
                Hit::Splash(v) => Burst {
                    bp: Biquad::bandpass(900.0, 0.9, rate),
                    bp2: Biquad::bandpass(2600.0, 1.2, rate),
                    left: 0.3,
                    amp: 0.3 * v,
                    decay: 0.12,
                    click: false,
                },
                Hit::Slap(v) => {
                    // the flat tail on the water: a crack and the thump under it
                    self.note(70.0, 2.5 * v);
                    Burst {
                        bp: Biquad::bandpass(1800.0, 0.8, rate),
                        bp2: Biquad::bandpass(420.0, 1.5, rate),
                        left: 0.12,
                        amp: 1.1 * v,
                        decay: 0.035,
                        click: false,
                    }
                }
                Hit::Note(f, v) => {
                    self.note(f, v);
                    continue;
                }
                Hit::Listen(l) => {
                    self.listen = l;
                    self.listen_left = 1.1;
                    self.listen_due = 0.0;
                    continue;
                }
                Hit::Crack(v) => {
                    // the whine runs down the sheet, falling in pitch as it goes
                    for (f, a) in [(2400.0f32, 0.06f32), (1650.0, 0.04)] {
                        self.bubbles[self.next_bubble] = Ring::new(f, a * v, 0.7, rate, -2.2);
                        self.next_bubble = (self.next_bubble + 1) % BUBBLES;
                    }
                    self.note(55.0, 3.0 * v);
                    Burst {
                        bp: Biquad::bandpass(140.0, 1.2, rate),
                        bp2: Biquad::bandpass(600.0, 1.0, rate),
                        left: 0.5,
                        amp: 1.4 * v,
                        decay: 0.12,
                        click: false,
                    }
                }
                Hit::Ice(v) => {
                    for r in [(1.0f32, 1.0f32), (2.76, 0.5), (5.4, 0.3)] {
                        let f = 2900.0 * r.0;
                        self.bubbles[self.next_bubble] =
                            Ring::new(f, 0.05 * v * r.1, 0.3, rate, 0.0);
                        self.next_bubble = (self.next_bubble + 1) % BUBBLES;
                    }
                    continue;
                }
            };
            self.burst(b);
        }
        self.pending.clear();
    }

    /// A finger on a leak: it alone, the others held down; how much they are held (1: not at all).
    fn listening(&mut self, dt: f32) -> f32 {
        if self.listen_left > 0.0 {
            self.listen_left -= dt;
            let l = self.listen;
            if l.rate > 0.01 && l.level > 0.0 {
                self.listen_due -= dt;
                if self.listen_due <= 0.0 {
                    let u = 0.5 + 0.5 * self.noise();
                    self.listen_due = -(u.max(1e-3)).ln() / l.rate;
                    let r = l.radius * (1.0 + 0.35 * self.noise());
                    let amp = 2.6 * l.level * (0.6 + 0.4 * self.noise().abs());
                    self.bubble(r, amp);
                }
            }
            0.15 + 0.85 * (1.0 - self.listen_left / 1.1).powi(3)
        } else {
            1.0
        }
    }

    /// One sample of everything.
    fn sample(&mut self, dt: f32) -> f32 {
        let duck = self.listening(dt);
        // the leaks' bubbles, each leak at its own rate
        for i in 0..VOICES {
            let l = self.leaks[i];
            if l.rate <= 0.01 || l.level <= 0.0 {
                continue;
            }
            self.due[i] -= dt;
            if self.due[i] <= 0.0 {
                let u = 0.5 + 0.5 * self.noise();
                self.due[i] = -(u.max(1e-3)).ln() / l.rate;
                let r = l.radius * (1.0 + 0.35 * self.noise());
                let amp = 2.2 * duck * self.crowd * l.level * (0.6 + 0.4 * self.noise().abs());
                self.bubble(r, amp);
            }
        }
        // the inflow far off: a few big low bubbles
        if self.inflow > 0.0 {
            self.babble_due -= dt;
            if self.babble_due <= 0.0 {
                let u = 0.5 + 0.5 * self.noise();
                self.babble_due = -(u.max(1e-3)).ln() / (6.0 + 30.0 * self.inflow);
                let r = 3.5 + 2.0 * self.noise().abs();
                self.bubble(r, 0.03 * self.inflow.min(3.0));
            }
        }
        let mut x = 0.0;
        for b in &mut self.bubbles {
            if b.live() {
                x += b.tick();
            }
        }
        // the rush over the crest: pink noise through the water's band
        let w = self.noise();
        self.pink[0] = 0.997 * self.pink[0] + 0.03 * w;
        self.pink[1] = 0.985 * self.pink[1] + 0.06 * w;
        self.pink[2] = 0.95 * self.pink[2] + 0.12 * w;
        let pink = self.pink[0] + self.pink[1] + self.pink[2] + 0.1 * w;
        if self.rush > 0.0 {
            let lo = self.rush_f[0].run(pink);
            x += self.rush_f[1].run(lo) * self.rush.min(1.0) * 0.2;
        }
        for k in 0..self.bursts.len() {
            let n = self.noise();
            let b = &mut self.bursts[k];
            if b.left <= 0.0 {
                continue;
            }
            let e = if b.click {
                let first = b.amp;
                b.amp = 0.0;
                first
            } else {
                let e = n * b.amp;
                if b.decay > 0.0 {
                    b.amp *= (-dt / b.decay).exp();
                }
                e
            };
            x += b.bp.run(e) * 0.8 + b.bp2.run(e) * 0.4;
            b.left -= dt;
        }
        for n in &mut self.notes {
            if n.age < 6.0 {
                n.age += dt;
                for p in &mut n.parts {
                    if p.live() {
                        x += p.tick();
                    }
                }
            }
        }
        x
    }

    /// The optical track: its band, its hiss, a crackle of dirt in the slit now and then, and the
    /// variable-density track's soft limit.
    fn track(&mut self, x: f32) -> f32 {
        let n = self.noise();
        self.crackle = rest(self.crackle * 0.9);
        if n > 0.99997 {
            self.crackle = 0.03;
        }
        let s = x + n * 0.0035 + self.crackle * n.signum();
        let s = self.track[0].run(s);
        let s = self.track[1].run(s);
        // the print's level, then its soft shoulder
        let s = 2.4 * self.track[2].run(s);
        // (the shoulder tops out at 0.88, so even a spate's peaks stay under -1 dBFS)
        0.88 * s / (1.0 + s.abs())
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.build(rate as f32);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.build(rate as f32);
        }
        self.take();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            let s = self.sample(dt);
            let o = self.track(s);
            for c in 0..ch {
                out[f * ch + c] = o;
            }
        }
    }
}
