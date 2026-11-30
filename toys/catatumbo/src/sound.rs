//! Thunder, from the bolt itself: every piece of the channel cracks at once when the stroke returns,
//! and each piece's crack reaches you when sound (343 m/s) has crossed the distance from it. Near pieces
//! arrive first, sharp; the far ones later and duller (the air takes the highs), and together they are
//! the rumble, as long as the channel is deep. Under it, rain on the lake.
//!
//! Over it, the beam (`Beam`): Abstronic's figures were drawn on an oscilloscope by audio signals, so a
//! stroke's channel is also heard as the two signals that would draw it on the tube, its across to the
//! left ear and its height to the right (an oscilloscope's X and Y), traced over and back as the beam
//! retraced it, while the flash lasts. Under all of it the cloud deck's figures (`Deck`): each is two
//! oscillators near a whole-number ratio on the tube's two plates (`scope.rs`), and here the same pairs
//! sound, X left and Y right, their ratios a quiet cluster that swells when the deck flickers.

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The speed of sound in warm, wet air, metres a second.
pub const SOUND_MS: f64 = 343.0;

/// One crack: after `delay` seconds, a burst of noise of `amp`, dying in `tau` seconds, its highs
/// kept by `bright` (1 a crack, 0 a rumble), at `pan` (-1 left, 1 right).
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub delay: f64,
    pub amp: f32,
    pub tau: f32,
    pub bright: f32,
    pub pan: f32,
}

/// A stroke's cracks gathered to at most `most`, those that arrive together merged (their noise adds in
/// power), the inaudible dropped: the ear can't tell a thousand cracks from a hundred and forty, and
/// the audio thread can't afford them.
pub fn gather(mut pulses: Vec<Pulse>, most: usize) -> Vec<Pulse> {
    pulses.retain(|p| p.amp > 0.003);
    if pulses.len() <= most {
        return pulses;
    }
    pulses.sort_by(|a, b| a.delay.total_cmp(&b.delay));
    let per = pulses.len().div_ceil(most);
    pulses
        .chunks(per)
        .map(|g| {
            let n = g.len() as f32;
            Pulse {
                delay: g.iter().map(|p| p.delay).sum::<f64>() / n as f64,
                amp: g.iter().map(|p| p.amp * p.amp).sum::<f32>().sqrt(),
                tau: g.iter().map(|p| p.tau).sum::<f32>() / n,
                bright: g.iter().map(|p| p.bright).sum::<f32>() / n,
                pan: g.iter().map(|p| p.pan).sum::<f32>() / n,
            }
        })
        .collect()
}

/// The most points of a channel the beam traces.
pub const BEAM_POINTS: usize = 96;

#[derive(Default)]
struct Shared {
    queue: Vec<Pulse>,
    /// The last stroke's channel, -1..1 across and up, and a count that moves on with each stroke.
    trace: Vec<[f32; 2]>,
    traced: u32,
}

/// The levels the storm sets every frame, read without a lock.
#[derive(Default)]
struct Levels {
    rain: toy_kit::voice::Ear,
    deck: toy_kit::voice::Ear,
}

/// The storm's side of the sound: the strokes' pulses and channels go through a lock the audio thread
/// only ever tries (a busy one leaves them for its next buffer); the levels through atomics.
#[derive(Clone)]
pub struct Thunder(Arc<Mutex<Shared>>, Arc<Levels>);

impl Default for Thunder {
    fn default() -> Thunder {
        Thunder(
            Arc::new(Mutex::new(Shared {
                queue: Vec::with_capacity(1200),
                trace: Vec::with_capacity(BEAM_POINTS),
                traced: 0,
            })),
            Arc::default(),
        )
    }
}

impl Thunder {
    pub fn new() -> Thunder {
        Thunder::default()
    }
    pub fn send(&self, pulses: &[Pulse]) {
        if let Ok(mut s) = self.0.lock() {
            let room = 1200usize.saturating_sub(s.queue.len());
            s.queue.extend(pulses.iter().take(room));
        }
    }
    /// A stroke's channel for the beam to trace (`points` -1..1, across and up; at most `BEAM_POINTS`).
    pub fn beam(&self, points: &[[f32; 2]]) {
        if let Ok(mut s) = self.0.lock() {
            s.trace.clear();
            s.trace.extend(points.iter().take(BEAM_POINTS));
            s.traced = s.traced.wrapping_add(1);
        }
    }
    /// How lit the cloud deck is from inside (0 dark .. 1.6 a near flash).
    pub fn deck(&self, level: f32) {
        self.1.deck.set(level);
    }
    pub fn rain(&self, level: f32) {
        self.1.rain.set(level);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        toy_kit::voice::sine(0.0); // the sine table, built here rather than on the audio thread
        Box::new(Voice {
            shared: self.0.clone(),
            levels: self.1.clone(),
            clock: 0.0,
            waiting: Vec::with_capacity(1200),
            live: Vec::with_capacity(400),
            seed: 0x1234_5678,
            rain: 0.0,
            rain_lp: 0.0,
            rain_hp: 0.0,
            rumble: [0.0; 2],
            out_lp: [0.0; 2],
            beam: Beam::default(),
            deck: Deck::default(),
        })
    }
}

/// A crack sounding: its filter's coefficient, its gains left and right, its envelope and how it falls
/// a sample, all worked out once when it arrives.
struct Live {
    a: f32,
    gain: [f32; 2],
    env: f32,
    fall: f32,
    rise: f32,
    lp: [f32; 2],
}

impl Live {
    fn new(p: &Pulse, rate: f64) -> Live {
        // a one-pole low-pass, twice, whose corner falls from ~4 kHz (bright) to ~120 Hz (dull)
        let fc = 120.0 * (35.0f32).powf(p.bright);
        let a = 1.0 - (-std::f32::consts::TAU * fc / rate as f32).exp();
        // the dull ones lose loudness to the filter; give it back so a far roll is heard
        let s = p.amp * (1.0 + 2.5 * (1.0 - p.bright));
        let pan = p.pan.clamp(-1.0, 1.0);
        Live {
            a,
            gain: [s * (1.0 - pan) * 0.5, s * (1.0 + pan) * 0.5],
            env: 0.0,
            fall: (-1.0 / (p.tau as f64 * rate)).exp() as f32,
            rise: (1.0 / (0.003 * rate)) as f32,
            lp: [0.0; 2],
        }
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    levels: Arc<Levels>,
    clock: f64,
    waiting: Vec<(f64, Pulse)>,
    live: Vec<Live>,
    seed: u32,
    rain: f32,
    rain_lp: f32,
    rain_hp: f32,
    rumble: [f32; 2],
    out_lp: [f32; 2],
    beam: Beam,
    deck: Deck,
}

/// The cloud deck's oscillator pairs (the ratios `scope::deck` draws), heard: X left, Y right.
#[derive(Default)]
struct Deck {
    phase: [[f32; 2]; 8],
    level: f32,
    target: f32,
}

impl Deck {
    /// The figures' ratios, as `scope::deck` has them, over this fundamental (Hz).
    const RATIOS: [(f32, f32); 8] = [
        (9.0, 8.0),
        (7.0, 6.0),
        (11.0, 10.0),
        (5.0, 4.0),
        (6.0, 5.0),
        (8.0, 7.0),
        (13.0, 12.0),
        (10.0, 9.0),
    ];
    const BASE: f32 = 55.0;

    fn tick(&mut self, rate: f32) -> [f32; 2] {
        self.level += (self.target - self.level) * (1.0 - (-1.0 / (0.08 * rate)).exp());
        let (mut x, mut y) = (0.0, 0.0);
        for (k, (a, b)) in Self::RATIOS.iter().enumerate() {
            // one plate a hair off its ratio, as the figure walks
            let walk = 1.0 + 0.0006 * (k as f32 + 1.0);
            let p = &mut self.phase[k];
            p[0] = (p[0] + Self::BASE * a * walk / rate).fract();
            p[1] = (p[1] + Self::BASE * b / rate).fract();
            x += toy_kit::voice::sine(p[0]);
            y += toy_kit::voice::sine(p[1]);
        }
        let g = (0.012 + 0.03 * self.level.min(1.6)) / Self::RATIOS.len() as f32;
        [x * g, y * g]
    }
}

/// The beam tracing a channel: over and back at `HZ` times a second, fading as the flash does.
struct Beam {
    points: [[f32; 2]; BEAM_POINTS],
    len: usize,
    traced: u32,
    phase: f32,
    env: f32,
}

impl Default for Beam {
    fn default() -> Self {
        Beam {
            points: [[0.0; 2]; BEAM_POINTS],
            len: 0,
            traced: 0,
            phase: 0.0,
            env: 0.0,
        }
    }
}

impl Beam {
    /// The traces a second (its pitch): low, as a scope's slow sweep.
    const HZ: f32 = 73.4;

    fn take(&mut self, trace: &[[f32; 2]], traced: u32) {
        if traced == self.traced || trace.len() < 2 {
            return;
        }
        self.traced = traced;
        self.len = trace.len().min(BEAM_POINTS);
        self.points[..self.len].copy_from_slice(&trace[..self.len]);
        // centred, so the tube's middle is the ear's
        let n = self.len as f32;
        let (mx, my) = self.points[..self.len]
            .iter()
            .fold((0.0, 0.0), |(x, y), p| (x + p[0] / n, y + p[1] / n));
        for p in &mut self.points[..self.len] {
            *p = [p[0] - mx, p[1] - my];
        }
        self.env = 1.0;
    }

    fn tick(&mut self, rate: f32) -> [f32; 2] {
        if self.env < 1e-4 || self.len < 2 {
            return [0.0; 2];
        }
        self.phase = (self.phase + Self::HZ / rate).fract();
        // over and back: a triangle through the points
        let u = 1.0 - (2.0 * self.phase - 1.0).abs();
        let x = u * (self.len - 1) as f32;
        let i = (x as usize).min(self.len - 2);
        let f = x - i as f32;
        let (a, b) = (self.points[i], self.points[i + 1]);
        self.env *= 1.0 - 4.0 / rate;
        let e = self.env * 0.22;
        [
            (a[0] + (b[0] - a[0]) * f) * e,
            (a[1] + (b[1] - a[1]) * f) * e,
        ]
    }
}

impl Voice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let mut fresh = false;
        if let Ok(mut s) = self.shared.try_lock() {
            let room = self.waiting.capacity() - self.waiting.len();
            let n = s.queue.len().min(room);
            fresh = n > 0;
            for p in s.queue.drain(..).take(n) {
                self.waiting.push((self.clock + p.delay, p));
            }
            self.beam.take(&s.trace, s.traced);
        }
        if fresh {
            // latest first, so the next to arrive is always at the end (in place: no allocation)
            self.waiting.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        }
        let rain_target = self.levels.rain.get();
        self.deck.target = self.levels.deck.get();
        let dt = 1.0 / rate;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            // pulses whose sound has arrived
            let now = self.clock;
            while self.waiting.last().is_some_and(|w| w.0 <= now) {
                if let Some((_, p)) = self.waiting.pop() {
                    if self.live.len() < 400 {
                        self.live.push(Live::new(&p, rate));
                    }
                }
            }
            let mut l = 0.0f32;
            let mut r = 0.0f32;
            let mut i = 0;
            while i < self.live.len() {
                let n = self.noise();
                let v = &mut self.live[i];
                // a 3 ms rise, then the fall (`rise` steps it up to 1, `fall` down from there)
                v.env = if v.rise > 0.0 {
                    let e = v.env + 1.0 / v.rise;
                    if e >= 1.0 {
                        v.rise = 0.0;
                    }
                    e.min(1.0)
                } else {
                    v.env * v.fall
                };
                v.lp[0] += v.a * (n - v.lp[0]);
                v.lp[1] += v.a * (v.lp[0] - v.lp[1]);
                let s = v.lp[1] * v.env;
                l += s * v.gain[0];
                r += s * v.gain[1];
                if v.rise == 0.0 && v.env < 0.001 {
                    self.live.swap_remove(i);
                } else {
                    i += 1;
                }
            }
            // rain on the lake: high, soft noise
            self.rain += (rain_target - self.rain) * 0.0005;
            let n = self.noise();
            self.rain_lp += 0.08 * (n - self.rain_lp);
            self.rain_hp += 0.5 * ((n - self.rain_lp) - self.rain_hp);
            let hiss = self.rain_hp * self.rain * 0.06;
            // and the storm's own far roll, never quite gone
            let n2 = self.noise();
            self.rumble[0] += 0.0008 * (n2 - self.rumble[0]);
            self.rumble[1] += 0.0008 * (self.rumble[0] - self.rumble[1]);
            let roll = self.rumble[1] * 1.6 * self.rain;
            let [bx, by] = self.beam.tick(rate as f32);
            let [dx, dy] = self.deck.tick(rate as f32);
            l += hiss + roll + bx + dx;
            r += hiss * 0.9 + roll + by + dy;
            // a last gentle low-pass and a soft limit
            self.out_lp[0] += 0.6 * (l - self.out_lp[0]);
            self.out_lp[1] += 0.6 * (r - self.out_lp[1]);
            // the desk's fader, toward the toys' common loudness
            let (ol, or) = (soft(2.0 * self.out_lp[0]), soft(2.0 * self.out_lp[1]));
            if channels >= 2 {
                out[f * channels] = ol;
                out[f * channels + 1] = or;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (ol + or) * 0.5;
            }
            self.clock += dt;
        }
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}
