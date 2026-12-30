//! The sound film: a variable-area track, as a paper-sound picture was printed beside the frame and read
//! by a projector's photocell. The mono signal becomes the track's clear width (the loudest filling the
//! track, as Voinov's full-width teeth did, and no further), the scanning slit averages a few
//! micrometres of it, the print loses the top of the band, and the grain in the clear area hisses more
//! the wider it opens. Its sprockets, four a frame, hum faintly at 96 Hz; dust crackles now and then.
//!
//! The picture shows the same track: the audio thread writes every width it reads into `Scope`, a ring
//! the frame takes its own twenty-fourth of a second from, started at a closure of the singer's folds so
//! that a held note stands still on the film as it does on an oscilloscope.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;
use toy_kit::voice::{rest, Noise};

/// Samples the ring keeps (a little over 1/12 s at 48 kHz).
pub const RING: usize = 4096;
/// The closures of the folds it remembers.
const EPOCHS: usize = 64;

/// What the audio thread read off the track, for the picture.
pub struct Scope {
    w: Vec<AtomicU32>,
    at: AtomicUsize,
    epochs: Vec<AtomicUsize>,
    epoch_at: AtomicUsize,
    rate: AtomicU32,
}

impl Scope {
    pub fn new() -> Arc<Scope> {
        Arc::new(Scope {
            w: (0..RING).map(|_| AtomicU32::new(0)).collect(),
            at: AtomicUsize::new(0),
            epochs: (0..EPOCHS).map(|_| AtomicUsize::new(0)).collect(),
            epoch_at: AtomicUsize::new(0),
            rate: AtomicU32::new(48_000f32.to_bits()),
        })
    }
    fn push(&self, width: f32) {
        let i = self.at.load(Ordering::Relaxed);
        self.w[i % RING].store(width.to_bits(), Ordering::Relaxed);
        self.at.store(i.wrapping_add(1), Ordering::Release);
    }
    /// A closure of the folds at the sample being written now.
    pub fn epoch(&self) {
        let i = self.at.load(Ordering::Relaxed);
        let e = self.epoch_at.load(Ordering::Relaxed);
        self.epochs[e % EPOCHS].store(i, Ordering::Relaxed);
        self.epoch_at.store(e.wrapping_add(1), Ordering::Release);
    }
    /// The track's last `seconds` (at most the ring), as `out.len()` widths 0..1 starting at the last
    /// closure that leaves room for them (or simply the latest stretch while no one sings).
    pub fn read(&self, seconds: f32, out: &mut [f32]) {
        let rate = f32::from_bits(self.rate.load(Ordering::Relaxed));
        let span = ((seconds * rate) as usize).clamp(1, RING / 2);
        let end = self.at.load(Ordering::Acquire);
        let mut start = end.saturating_sub(span);
        let e = self.epoch_at.load(Ordering::Acquire);
        for k in 1..EPOCHS.min(e + 1) {
            let s = self.epochs[(e - k) % EPOCHS].load(Ordering::Relaxed);
            // the newest closure with a whole span after it, and not so old the ring has moved past it
            if s + span <= end && end - s < RING - 8 {
                // too far back (no one singing lately): take the latest stretch instead
                if end - s < span * 2 {
                    start = s;
                }
                break;
            }
        }
        let n = out.len().max(1);
        for (j, o) in out.iter_mut().enumerate() {
            // each cell the widest the track opens or closes within it, as the eye sees a print's peaks
            let (a, b) = (
                start + j * span / n,
                start + ((j + 1) * span / n).max(j * span / n + 1),
            );
            let mut best = 0.5f32;
            for i in a..b {
                let w = f32::from_bits(self.w[i % RING].load(Ordering::Relaxed));
                if (w - 0.5).abs() > (best - 0.5).abs() {
                    best = w;
                }
            }
            *o = best;
        }
    }
}

/// The track itself, on the audio thread.
pub struct Track {
    scope: Arc<Scope>,
    slit: [f32; 4],
    slit_n: usize,
    lp: [f32; 2],
    hp: (f32, f32),
    noise: Noise,
    sprocket: f32,
    dust: f32,
    rate: f32,
}

impl Track {
    pub fn new(scope: Arc<Scope>) -> Track {
        Track {
            scope,
            slit: [0.0; 4],
            slit_n: 3,
            lp: [0.0; 2],
            hp: (0.0, 0.0),
            noise: Noise::new(0x7AC4_1931),
            sprocket: 0.0,
            dust: 0.0,
            rate: 48_000.0,
        }
    }

    pub fn prepare(&mut self, rate: f32) {
        self.rate = rate;
        // a 25 µm slit over film running at 456 mm/s: about 2.6 samples at 48 kHz
        self.slit_n = ((0.025 / 456.0 * rate).round() as usize).clamp(1, 4);
        self.scope.rate.store(rate.to_bits(), Ordering::Relaxed);
    }

    /// One sample through the film: printed, scanned and read back.
    pub fn tick(&mut self, x: f32) -> f32 {
        // the clear area: half the track at silence, all of it at the loudest, never less than a hair
        let width = (0.5 + 0.5 * x).clamp(0.01, 1.0);
        self.scope.push(width);
        // the slit averages what passes under it
        self.slit.rotate_right(1);
        self.slit[0] = width;
        let read = self.slit[..self.slit_n].iter().sum::<f32>() / self.slit_n as f32;
        // the print's top end: two poles near 6.5 kHz
        let k = 1.0 - (-std::f32::consts::TAU * 6500.0 / self.rate).exp();
        self.lp[0] = rest(self.lp[0] + (read - self.lp[0]) * k);
        self.lp[1] = rest(self.lp[1] + (self.lp[0] - self.lp[1]) * k);
        // grain in the clear area, the sprockets' hum and now and then a speck of dust
        let grain = self.noise.white() * 0.0045 * self.lp[1].sqrt();
        self.sprocket = (self.sprocket + 96.0 / self.rate).fract();
        let hum = 0.0012 * (std::f32::consts::TAU * self.sprocket).sin();
        if self.noise.uniform() < 0.6 / self.rate {
            self.dust = 0.05 * (0.4 + self.noise.uniform());
        }
        self.dust = rest(self.dust * 0.86);
        let y = (self.lp[1] - 0.5) * 2.0 + grain + hum + self.dust;
        // the amplifier blocks the track's standing light (a 40 Hz high-pass)
        let a = (-std::f32::consts::TAU * 40.0 / self.rate).exp();
        let out = a * (self.hp.1 + y - self.hp.0);
        self.hp = (y, rest(out));
        out
    }
}
