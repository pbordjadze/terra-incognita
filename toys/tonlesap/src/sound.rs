//! The sound: the river played by Khmer musicians, heard off a 1931 disc (`disc.rs`).
//!
//! - The roneat ek, the leading xylophone of the mohori orchestra recorded in Paris in 1931 (and of the
//!   pinpeat), plays a slow line on the Khmer scale (seven equal steps, five of them used) in octaves. The line follows the river: while it runs backward, up into the lake, the
//!   line climbs; when it drains, the line falls; the faster the current, the closer the notes; at slack
//!   water, hardly a note.
//! - The pinpeat's kong vong gongs when the river turns. The chhing's little cymbals (on the 1931 disc too)
//!   keep the time under it all, open and closed in turn.
//! - In November, when a racing boat passes, the skor thom drums its paddlers' stroke and the chhing
//!   quickens.
//! - The river's own: the water lapping at the stilts (louder with the current), the monsoon's showers on it,
//!   the sampans' oars knocking on their tholes.
//! - A finger: a touch opens the shutter (the bulb's sigh, the blade's knock), and a tap on the water drops
//!   a raft of plants with a plop and a roneat note at once; lifting closes the shutter.

use std::sync::{Arc, Mutex};

use toy_kit::voice::{rest, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

use crate::band::{self, Struck};
use crate::disc::Disc;

/// The roneat's lowest note (Hz): its range lies high.
const ROOT: f32 = 392.0;
/// Pentatonic positions the line wanders between (two octaves and a bit).
const TOP: i32 = 11;
const BARS: usize = 8;

#[derive(Clone, Copy)]
enum Ev {
    Shutter(bool),
    Tap(f32),
    Splash,
    Oar(f32),
    Turn,
}

#[derive(Default)]
struct Shared {
    current: Ear,
    wet: Ear,
    racing: Ear,
}

/// The toy's end of the sound: what the river does, and the finger.
#[derive(Clone)]
pub struct Sound(Arc<Shared>, Arc<Mutex<Vec<Ev>>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(
            Arc::new(Shared::default()),
            Arc::new(Mutex::new(Vec::with_capacity(16))),
        )
    }
}

impl Sound {
    fn push(&self, e: Ev) {
        if let Ok(mut q) = self.1.lock() {
            if q.len() < 16 {
                q.push(e);
            }
        }
    }
    /// The river: its current (m/s, positive backward), the monsoon (0..1), a racing boat passing.
    pub fn river(&self, current: f32, wet: f32, racing: bool) {
        self.0
            .current
            .set(if current.is_finite() { current } else { 0.0 });
        self.0.wet.set(wet.clamp(0.0, 1.0));
        self.0.racing.set(if racing { 1.0 } else { 0.0 });
    }
    pub fn shutter(&self, open: bool) {
        self.push(Ev::Shutter(open));
    }
    /// A tap at height `h` (0 the plate's foot .. 1 its top) plays a bar at once.
    pub fn tap(&self, h: f32) {
        self.push(Ev::Tap(h.clamp(0.0, 1.0)));
    }
    pub fn splash(&self) {
        self.push(Ev::Splash);
    }
    pub fn oar(&self, near: f32) {
        self.push(Ev::Oar(near.clamp(0.0, 1.0)));
    }
    pub fn turn(&self) {
        self.push(Ev::Turn);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Pinpeat {
            shared: self.0.clone(),
            queue: self.1.clone(),
            got: [None; 16],
            bars: [Struck::default(); BARS],
            next_bar: 0,
            gongs: [Struck::default(); 2],
            drum: Struck::default(),
            chhing: Struck::default(),
            knock: Struck::default(),
            pos: 4,
            note_in: 0.3,
            beat_in: 0.5,
            beats: 0,
            drum_in: 0.0,
            noise: Noise::new(0x7015),
            lap: Svf::default(),
            lap_env: OnePole::default(),
            rain: Svf::default(),
            drops: Svf::default(),
            breath: 0.0,
            breath_f: Svf::default(),
            plop: 0.0,
            plop_phase: 0.0,
            disc: Disc::new(),
            rng: 0x2545_F491,
        })
    }
}

struct Pinpeat {
    shared: Arc<Shared>,
    queue: Arc<Mutex<Vec<Ev>>>,
    got: [Option<Ev>; 16],
    bars: [Struck<4>; BARS],
    next_bar: usize,
    gongs: [Struck<4>; 2],
    drum: Struck<3>,
    chhing: Struck<4>,
    knock: Struck<2>,
    /// the line's pentatonic position
    pos: i32,
    note_in: f32,
    beat_in: f32,
    beats: u32,
    drum_in: f32,
    noise: Noise,
    lap: Svf,
    lap_env: OnePole,
    rain: Svf,
    drops: Svf,
    /// the bulb's sigh (its level), the plop's (level, phase)
    breath: f32,
    breath_f: Svf,
    plop: f32,
    plop_phase: f32,
    disc: Disc,
    rng: u32,
}

impl Pinpeat {
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// A roneat note at position `p`, in octaves (the upper softer).
    fn bar(&mut self, p: i32, amp: f32, sr: f32) {
        let hz = band::pitch(ROOT, p);
        for (k, (hz, a)) in [(hz, amp), (hz * 2.0, amp * 0.45)].into_iter().enumerate() {
            let i = (self.next_bar + k) % BARS;
            self.bars[i].strike(hz, a, &band::BAR, sr);
        }
        self.next_bar = (self.next_bar + 2) % BARS;
    }

    fn take_events(&mut self, sr: f32) {
        if let Ok(mut q) = self.queue.try_lock() {
            for (slot, e) in self.got.iter_mut().zip(q.drain(..)) {
                *slot = Some(e);
            }
        }
        for i in 0..self.got.len() {
            let Some(e) = self.got[i].take() else {
                continue;
            };
            match e {
                Ev::Shutter(open) => {
                    if open {
                        self.breath = 0.5;
                    }
                    self.knock
                        .strike(if open { 620.0 } else { 820.0 }, 0.9, &band::KNOCK, sr);
                }
                Ev::Tap(h) => {
                    let p = (h * TOP as f32).round() as i32;
                    self.bar(p, 0.9, sr);
                }
                Ev::Splash => {
                    self.plop = 0.7;
                    self.plop_phase = 0.0;
                }
                Ev::Oar(near) => self
                    .knock
                    .strike(340.0, 0.12 + 0.3 * near, &band::KNOCK, sr),
                Ev::Turn => {
                    self.gongs[0].strike(ROOT * 0.5, 0.8, &band::GONG, sr);
                    self.gongs[1].strike(band::pitch(ROOT * 0.5, 2), 0.5, &band::GONG, sr);
                }
            }
        }
    }

    /// The roneat's line and the chhing's time, moved on by `dt`.
    fn play(&mut self, dt: f32, sr: f32) {
        let c = self.shared.current.get();
        let racing = self.shared.racing.get() > 0.5;
        let speed = c.abs().min(1.5);
        self.note_in -= dt;
        if self.note_in <= 0.0 {
            let way = if c >= 0.0 { 1 } else { -1 };
            let leap = if self.rand() < 0.3 { 2 } else { 1 };
            let mut p = self.pos + way * leap;
            if !(0..=TOP).contains(&p) {
                // at the top or foot of its range the line folds back an octave
                p -= way * 5;
            }
            self.pos = p;
            if speed > 0.06 || self.rand() < 0.35 {
                self.bar(p, 0.35 + 0.45 * speed.min(1.0), sr);
            }
            let gap = if racing { 0.17 } else { 0.55 / (0.25 + speed) };
            self.note_in = gap.clamp(0.17, 2.2) * (0.9 + 0.2 * self.rand());
        }
        self.beat_in -= dt;
        if self.beat_in <= 0.0 {
            self.beats = self.beats.wrapping_add(1);
            let open = self.beats.is_multiple_of(2);
            let shape = if open { &band::CHHING } else { &band::CHHAP };
            let amp = if racing { 0.16 } else { 0.06 };
            self.chhing.strike(2_900.0, amp, shape, sr);
            self.beat_in = if racing { 0.34 } else { 0.9 };
        }
        if racing {
            self.drum_in -= dt;
            if self.drum_in <= 0.0 {
                self.drum.strike(78.0, 1.0, &band::DRUM, sr);
                self.drum_in = 0.68;
            }
        }
    }

    /// The river's own sounds, one sample.
    fn river(&mut self, sr: f32) -> f32 {
        let c = self.shared.current.get().abs().min(1.5);
        let wet = self.shared.wet.get();
        let w = self.noise.white();
        // lapping: noise in the water's band, swelling in slow irregular slaps
        let slap = self
            .lap_env
            .low(self.noise.uniform().powi(6) * 6.0, 2.5, sr);
        let lap = self.lap.tick(w, 520.0, 1.2, sr).band * slap * (0.08 + 0.22 * c);
        // a shower on the river in the monsoon: a hiss and single drops
        let shower = (wet - 0.35).max(0.0) * 1.5;
        let hiss = self.rain.tick(w, 6_000.0, 1.4, sr).high * 0.05 * shower;
        let drop = if self.noise.uniform() < 40.0 * shower / sr {
            0.6
        } else {
            0.0
        };
        let drops = self.drops.tick(drop, 1_400.0, 0.3, sr).band * 0.25;
        lap + hiss + drops
    }

    fn sample(&mut self, sr: f32) -> f32 {
        let mut x = 0.0;
        for b in self.bars.iter_mut() {
            x += b.tick() * 0.32;
        }
        for g in self.gongs.iter_mut() {
            x += g.tick() * 0.22;
        }
        x += self.drum.tick() * 0.5 + self.chhing.tick() * 0.25 + self.knock.tick() * 0.4;
        x += self.river(sr);
        // the bulb's sigh as the shutter opens
        if self.breath > 0.0 {
            let w = self.noise.white();
            x += self.breath_f.tick(w, 2_200.0, 1.0, sr).band * self.breath * 0.3;
            self.breath = rest(self.breath * (1.0 - 18.0 / sr));
        }
        // a plop: a falling bubble
        if self.plop > 0.0 {
            self.plop_phase =
                (self.plop_phase + (180.0 + 900.0 * self.plop * self.plop) / sr).fract();
            x += toy_kit::voice::sine(self.plop_phase) * self.plop * 0.35;
            self.plop = rest(self.plop * (1.0 - 30.0 / sr));
        }
        self.disc.tick(x, sr)
    }
}

impl Synth for Pinpeat {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let channels = channels.max(1);
        self.take_events(sr);
        let frames = out.len() / channels;
        let dt = 1.0 / sr;
        for f in 0..frames {
            if f % 64 == 0 {
                self.play(dt * 64.0, sr);
            }
            let y = self.sample(sr);
            // a disc of 1931 is one channel: the same in both ears
            toy_kit::voice::put(&mut out[f * channels..(f + 1) * channels], y, y);
        }
    }
}
