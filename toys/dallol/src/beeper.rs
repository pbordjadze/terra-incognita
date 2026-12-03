//! The beeper: the Spectrum's one loudspeaker, one bit (bit 4 of port 254), toggled by the processor
//! itself, so it plays one note at a time and nothing else happens while it does. BEEP takes a
//! duration in seconds and a pitch in semitones from middle C (the manual, chapter 19). A sweep is a
//! FOR loop of short BEEPs; noise is the bit flipped at random, as programs did by sending bytes of the
//! ROM to the port.
//!
//! The same OUT that flips the speaker sets the border's colour (bits 0–2), so this program, like the
//! ROM's tape loader, changes the border's colour on every edge: each note stripes the border as the
//! beam passes, a thin stripe for a high note, a wide one for a low. The loader striped red and cyan,
//! blue and yellow; this program stripes blue on black, two colours of nearly the same brightness, so
//! the border shimmers and never flashes.
//!
//! The simulation schedules the notes (`Beeper`); the audio thread plays the same notes in order
//! (`Speaker`); the border reads the schedule at each raster line's moment.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// Middle C (Hz), BEEP's pitch 0.
pub const MIDDLE_C: f32 = 261.63;
/// The most notes waiting before quiet ones are dropped (s).
const BACKLOG: f64 = 0.22;
/// A raster line (s): 224 T-states at 3.5 MHz.
pub const LINE_S: f64 = 224.0 / 3_500_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// When it starts (s of the simulation's clock).
    pub start: f64,
    pub secs: f32,
    /// Its frequency (Hz), or for noise the rate of flips.
    pub hz: f32,
    pub noise: bool,
}

impl Note {
    pub fn end(&self) -> f64 {
        self.start + self.secs as f64
    }

    /// The speaker's bit `dt` seconds into the note.
    pub fn level(&self, dt: f64) -> bool {
        if self.noise {
            let k = (dt * self.hz as f64) as u32;
            let h = k.wrapping_mul(0x9E37_79B9) ^ (self.start.to_bits() as u32);
            (h.wrapping_mul(0x85EB_CA6B) >> 15) & 1 == 1
        } else {
            (dt * self.hz as f64).fract() < 0.5
        }
    }
}

/// BEEP's pitch (semitones from middle C) in Hz.
pub fn pitch(semis: f32) -> f32 {
    MIDDLE_C * 2f32.powf(semis / 12.0)
}

#[derive(Default)]
struct Queue {
    notes: VecDeque<Note>,
}

/// The program's side: the notes it has played and will play.
pub struct Beeper {
    out: Arc<Mutex<Queue>>,
    /// Notes recent and to come, for the border.
    pub notes: VecDeque<Note>,
    /// When the last note scheduled ends.
    end: f64,
    pub now: f64,
}

impl Default for Beeper {
    fn default() -> Self {
        Beeper::new()
    }
}

impl Beeper {
    pub fn new() -> Beeper {
        Beeper {
            out: Arc::new(Mutex::new(Queue::default())),
            notes: VecDeque::with_capacity(64),
            end: 0.0,
            now: 0.0,
        }
    }

    /// The clock runs on; notes long over are forgotten.
    pub fn tick(&mut self, now: f64) {
        self.now = now;
        while self.notes.front().is_some_and(|n| n.end() < now - 0.1) {
            self.notes.pop_front();
        }
        if self.end < now {
            self.end = now;
        }
    }

    /// Whether the beeper has nothing more to play than `within` seconds from now.
    pub fn free(&self, within: f64) -> bool {
        self.end <= self.now + within
    }

    /// BEEP secs, semis: queued after what is playing; a quiet note (`urgent` false) is dropped
    /// when the beeper is too far behind; an urgent one cuts what is waiting.
    pub fn beep(&mut self, secs: f32, semis: f32, urgent: bool) {
        self.note(secs, pitch(semis.clamp(-60.0, 69.0)), false, urgent);
    }

    /// Noise for `secs`, the bit flipped about `hz` times a second.
    pub fn noise(&mut self, secs: f32, hz: f32, urgent: bool) {
        self.note(secs, hz, true, urgent);
    }

    /// A tone that goes in whatever is queued (the tape's).
    pub fn tone(&mut self, secs: f32, hz: f32) {
        self.force(secs, hz, false);
    }

    /// Noise that goes in whatever is queued (the tape's data).
    pub fn flips(&mut self, secs: f32, hz: f32) {
        self.force(secs, hz, true);
    }

    fn force(&mut self, secs: f32, hz: f32, noise: bool) {
        let n = Note {
            start: self.end.max(self.now),
            secs: secs.min(2.0),
            hz: hz.clamp(20.0, 12_000.0),
            noise,
        };
        self.end = n.end();
        if self.notes.len() < 256 {
            self.notes.push_back(n);
        }
        if let Ok(mut q) = self.out.lock() {
            if q.notes.len() < 128 {
                q.notes.push_back(n);
            }
        }
    }

    fn note(&mut self, secs: f32, hz: f32, noise: bool, urgent: bool) {
        if !secs.is_finite() || !hz.is_finite() || secs <= 0.0 {
            return;
        }
        if urgent && self.end > self.now + 0.03 {
            self.cut();
        } else if !urgent && self.end - self.now > BACKLOG {
            return;
        }
        self.force(secs, hz, noise);
    }

    /// Everything not yet started is dropped (the program breaks out of its loop).
    pub fn cut(&mut self) {
        let now = self.now;
        while self.notes.back().is_some_and(|n| n.start > now) {
            self.notes.pop_back();
        }
        if let Some(n) = self.notes.back_mut() {
            if n.end() > now + 0.03 {
                n.secs = (now + 0.03 - n.start).max(0.0) as f32;
            }
        }
        self.end = self.notes.back().map_or(now, |n| n.end()).max(now);
        if let Ok(mut q) = self.out.lock() {
            q.notes.clear();
        }
    }

    /// The speaker's bit at moment `t`, or None when nothing plays.
    pub fn level(&self, t: f64) -> Option<bool> {
        self.notes
            .iter()
            .find(|n| t >= n.start && t < n.end())
            .map(|n| n.level(t - n.start))
    }

    pub fn speaker(&self) -> Box<dyn Synth> {
        Box::new(Speaker {
            queue: self.out.clone(),
            playing: None,
            gap: 0.0,
            last_end: None,
            bit: false,
            low: 0.0,
            dc: 0.0,
            rng: 0x1982_0423,
        })
    }
}

/// The audio thread's side: the notes in order, one bit, through a small speaker.
struct Speaker {
    queue: Arc<Mutex<Queue>>,
    playing: Option<(Note, f64)>,
    /// Silence still to play before the next note (s).
    gap: f64,
    last_end: Option<f64>,
    bit: bool,
    low: f32,
    dc: f32,
    rng: u32,
}

impl Speaker {
    fn next(&mut self) {
        let Ok(mut q) = self.queue.try_lock() else {
            return;
        };
        if let Some(n) = q.notes.pop_front() {
            self.gap = self
                .last_end
                .map_or(0.0, |e| (n.start - e).clamp(0.0, 0.25));
            self.last_end = Some(n.end());
            self.playing = Some((n, 0.0));
        }
        // a backlog left after a stall is dropped rather than played late
        while q.notes.len() > 48 {
            q.notes.pop_front();
        }
    }

    fn sample(&mut self, dt: f64) -> bool {
        if self.gap > 0.0 {
            self.gap -= dt;
            return self.bit;
        }
        let Some((n, at)) = self.playing.as_mut() else {
            return self.bit;
        };
        let level = if n.noise {
            // the bit flipped at random, about hz times a second
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            let flip = (self.rng >> 8) as f64 / 16_777_216.0 < n.hz as f64 * dt;
            if flip {
                !self.bit
            } else {
                self.bit
            }
        } else {
            n.level(*at)
        };
        *at += dt;
        if *at >= n.secs as f64 {
            self.playing = None;
        }
        level
    }
}

impl Synth for Speaker {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let dt = 1.0 / rate.max(1.0);
        let sr = rate as f32;
        // the case's little speaker: no bass, the top rolled off
        let a_low = 1.0 - (-2.0 * std::f32::consts::PI * 5200.0 / sr).exp();
        let a_dc = 1.0 - (-2.0 * std::f32::consts::PI * 90.0 / sr).exp();
        for frame in out.chunks_mut(ch) {
            if self.playing.is_none() && self.gap <= 0.0 {
                self.next();
            }
            self.bit = self.sample(dt);
            let x = if self.bit { 0.25 } else { -0.25 };
            self.low += a_low * (x - self.low);
            self.dc += a_dc * (self.low - self.dc);
            let y = toy_kit::voice::rest(self.low - self.dc);
            self.low = toy_kit::voice::rest(self.low);
            self.dc = toy_kit::voice::rest(self.dc);
            for s in frame.iter_mut() {
                *s = y;
            }
        }
    }
}
