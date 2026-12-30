//! The sound as it would have reached a film of 1959 made the way Moonbird's was: live, in one take, on a
//! portable tape recorder at the water's edge (the women's strokes and voices, the reef far off), mono, then
//! onto the print. The tape is our reading of such a machine, not a measured one: its hiss, a slight wow, its
//! highs rolled off, and a head that rounds the loudest strokes instead of clipping them.
//!
//! The sim plans each of the women's strokes a little ahead with its time on the toy's clock; the sound
//! starts it at its own sample, so picture and sound agree however the frames fall. A finger's stroke starts
//! in the next block the audio thread renders.

use crate::chant::Chant;
use crate::song::{Kind, Vowel};
use crate::water::{Stroke, Water};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Noise, OnePole, Pink};
use toy_kit::Synth;

/// What the sim asks of the sound.
#[derive(Clone, Copy, Debug)]
pub enum Msg {
    Stroke(Stroke),
    Note {
        semis: i32,
        vowel: Vowel,
        secs: f32,
        group: bool,
    },
    Call(u32),
    /// a hand ploughing the water this hard (0 to 1)
    Plough(f32),
}

/// A message and the sample it is due at (None: at once).
#[derive(Clone, Copy, Debug)]
struct Due {
    at: Option<u64>,
    msg: Msg,
}

const QUEUE: usize = 128;

struct Shared {
    queue: Mutex<Vec<Due>>,
    /// samples rendered so far, and the rate they were rendered at (Hz, as bits)
    samples: AtomicU64,
    rate: AtomicU64,
}

/// The sim's end of the sound.
#[derive(Clone)]
pub struct Sound {
    shared: Arc<Shared>,
    /// the toy's clock minus the audio's, smoothed (s), once known
    offset: Option<f64>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::new(Shared {
                queue: Mutex::new(Vec::with_capacity(QUEUE)),
                samples: AtomicU64::new(0),
                rate: AtomicU64::new(48_000f64.to_bits()),
            }),
            offset: None,
        }
    }
}

impl Sound {
    /// The toy's clock reads `t` now: how it stands against the audio's.
    pub fn clock(&mut self, t: f64) {
        let rate = f64::from_bits(self.shared.rate.load(Ordering::Relaxed)).max(1000.0);
        let audio = self.shared.samples.load(Ordering::Relaxed) as f64 / rate;
        let raw = t - audio;
        self.offset = Some(match self.offset {
            // a jump (a pause, a relaunch, a new device rate): take it as it is. Under a quarter second is jitter,
            // smoothed: the web renders 2048-sample blocks (~43 ms) at uneven times, and taking each reading
            // as a jump would put every planned stroke up to a block early or late
            Some(o) if (raw - o).abs() < 0.25 => o + (raw - o) * 0.02,
            _ => raw,
        });
    }

    fn send(&self, at: Option<u64>, msg: Msg) {
        if let Ok(mut q) = self.shared.queue.lock() {
            if q.len() < QUEUE {
                q.push(Due { at, msg });
            }
        }
    }

    /// At once (a finger's).
    pub fn now(&self, msg: Msg) {
        self.send(None, msg);
    }

    /// At `t` on the toy's clock.
    pub fn at(&self, t: f64, msg: Msg) {
        let rate = f64::from_bits(self.shared.rate.load(Ordering::Relaxed)).max(1000.0);
        let at = self
            .offset
            .map(|o| ((t - o) * rate).max(0.0) as u64)
            .filter(|_| t.is_finite());
        self.send(at, msg);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone(), 48_000.0))
    }
}

const PENDING: usize = 96;

/// The audio thread's end.
struct Voice {
    shared: Arc<Shared>,
    pending: [Option<Due>; PENDING],
    water: Water,
    chant: Chant,
    sr: f32,
    n: u64,
    // the reef and the tape
    surf: Pink,
    surf_lp: OnePole,
    swell: f32,
    noise: Noise,
    wow: f32,
    tape: [f32; 256],
    head: usize,
    lp: [OnePole; 2],
    hiss_hp: OnePole,
}

impl Voice {
    fn new(shared: Arc<Shared>, sr: f32) -> Voice {
        Voice {
            shared,
            pending: [None; PENDING],
            water: Water::new(sr),
            chant: Chant::new(sr),
            sr,
            n: 0,
            surf: Pink::default(),
            surf_lp: OnePole::default(),
            swell: 0.0,
            noise: Noise::new(0x7A9E),
            wow: 0.0,
            tape: [0.0; 256],
            head: 0,
            lp: [OnePole::default(); 2],
            hiss_hp: OnePole::default(),
        }
    }

    fn start(&mut self, msg: Msg, wait: f32) {
        match msg {
            Msg::Stroke(s) => self.water.strike(s, wait),
            Msg::Note {
                semis,
                vowel,
                secs,
                group,
            } => self.chant.sing(semis, vowel, secs, group, wait),
            Msg::Call(k) => self.chant.call(k, wait),
            Msg::Plough(v) => self.water.plough(v),
        }
    }

    /// Takes what the sim sent (never waiting for it): the due at once, the rest kept till their sample.
    fn take(&mut self, frames: usize) {
        let end = self.n + frames as u64;
        let mut got = [None; QUEUE];
        let mut k = 0;
        if let Ok(mut q) = self.shared.queue.try_lock() {
            for d in q.drain(..) {
                if k < QUEUE {
                    got[k] = Some(d);
                    k += 1;
                }
            }
        }
        for d in got.into_iter().take(k).flatten() {
            match d.at {
                None => self.start(d.msg, 0.0),
                Some(a) => {
                    if let Some(slot) = self.pending.iter_mut().find(|p| p.is_none()) {
                        *slot = Some(d);
                    } else {
                        // full: it plays now rather than never
                        let w = a.saturating_sub(self.n) as f32 / self.sr;
                        self.start(d.msg, w.min(0.2));
                    }
                }
            }
        }
        // what falls in this block starts at its own sample (a voice's wait)
        for i in 0..PENDING {
            if let Some(d) = self.pending[i] {
                let a = d.at.unwrap_or(0);
                if a < end {
                    self.pending[i] = None;
                    let w = a.saturating_sub(self.n) as f32 / self.sr;
                    self.start(d.msg, w);
                }
            }
        }
    }

    #[inline]
    fn sample(&mut self) -> f32 {
        let sr = self.sr;
        let water = self.water.tick();
        let voices = self.chant.tick();
        // the reef: surf far off, swelling and falling every nine seconds or so
        self.swell = (self.swell + 1.0 / (9.3 * sr)).fract();
        let s = 0.55 + 0.45 * toy_kit::voice::sine(self.swell);
        let surf = self
            .surf_lp
            .low(self.surf.tick(self.noise.white()), 380.0, sr)
            * 0.05
            * s;
        let dry = water * 0.46 + voices * 0.42 + surf;
        // the tape: a slight wow (0.6 Hz, a few hundredths of a millisecond)
        self.tape[self.head] = dry;
        self.wow = (self.wow + 0.6 / sr).fract();
        let delay = 40.0 + 2.5 * toy_kit::voice::sine(self.wow);
        let pos = self.head as f32 - delay;
        let i0 = pos.floor();
        let f = pos - i0;
        let at = |k: f32| self.tape[((k as i32).rem_euclid(256)) as usize];
        let read = at(i0) * (1.0 - f) + at(i0 + 1.0) * f;
        self.head = (self.head + 1) % 256;
        // the head rounds the loudest; the highs roll off; the hiss under it all
        // (bounded below full scale: a rounded peak, never a clip)
        let sat = toy_kit::voice::soft(read * 1.7) * 0.97;
        let mut y = self.lp[0].low(sat, 9000.0, sr);
        y = self.lp[1].low(y, 11000.0, sr);
        let n = self.noise.white();
        let hiss = n - self.hiss_hp.low(n, 3000.0, sr);
        rest(y + hiss * 0.004)
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let sr = rate.clamp(8000.0, 384_000.0) as f32;
        if (sr - self.sr).abs() > 0.5 {
            self.sr = sr;
            self.water.set_rate(sr);
            self.chant.set_rate(sr);
        }
        self.shared
            .rate
            .store((sr as f64).to_bits(), Ordering::Relaxed);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.sr).abs() > 0.5 {
            self.prepare(rate);
        }
        let ch = channels.max(1);
        let frames = out.len() / ch;
        self.take(frames);
        for frame in out.chunks_mut(ch) {
            let y = self.sample().clamp(-1.0, 1.0);
            // mono, as the recorder was
            frame.fill(0.0);
            frame[0] = y;
            if ch > 1 {
                frame[1] = y;
            }
        }
        self.n += frames as u64;
        self.shared.samples.store(self.n, Ordering::Relaxed);
    }
}

/// A stroke's sound: its kind, how hard, and how much air the hand held (0 to 1).
pub fn stroke(kind: Kind, vel: f32, air: f32, big: bool, seat: usize) -> Msg {
    Msg::Stroke(Stroke {
        kind,
        vel,
        air,
        big,
        hand: [0.3, 0.7, 0.45, 0.6][seat % 4],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_webs_big_uneven_blocks_are_smoothed_not_taken_as_jumps() {
        let mut s = Sound::default();
        let rate = 48_000.0;
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for i in 0..900u64 {
            let t = 1.0 + i as f64 / 60.0;
            // 2048-sample blocks, now and then one rendered late
            let blocks = ((t - 1.0) * rate / 2048.0) as u64;
            let blocks = blocks.saturating_sub(u64::from(i % 7 == 0));
            s.shared.samples.store(blocks * 2048, Ordering::Relaxed);
            s.clock(t);
            if i > 300 {
                let o = s.offset.unwrap();
                lo = lo.min(o);
                hi = hi.max(o);
            }
        }
        assert!(hi - lo < 0.01, "the offset wandered {:.3} s", hi - lo);
        // a real jump (ten seconds away) is still taken at once
        s.clock(1.0 + 900.0 / 60.0 + 10.0);
        assert!(s.offset.unwrap() - hi > 9.0);
    }
}
