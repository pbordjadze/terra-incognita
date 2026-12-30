//! The sound: what the table does, heard as it happens, on a 16 mm print's optical track. The heart of it
//! is ivory on a wooden board: a carved piece set down knocks the board (its few wooden modes rung by the
//! ivory's click; a king heavier than a pawn), a piece taken clatters as it is laid aside, a card pushed
//! back across the board scrapes. The toy's thinking is a wooden clock's tick and tock. Under it all the
//! wind off the sea at Uig. The tunes are the small ensemble's (`bassoon.rs`).

use crate::bassoon::{Ensemble, Tune};
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{fall, pan, rest, Noise, Pink, Svf};
use toy_kit::Synth;

/// Something to hear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// A piece set on the board: its weight (0 a pawn to 1 a king), where across (0 to 1).
    Knock {
        weight: f32,
        x: f32,
    },
    /// A piece taken and laid aside.
    Take {
        weight: f32,
        x: f32,
    },
    /// A card lifted off the board.
    Lift {
        x: f32,
    },
    /// A card slid back across the board.
    Scrape {
        x: f32,
    },
    /// The toy's clock (`tock`: the second of the pair).
    Tick {
        tock: bool,
    },
    Tune(Tune),
}

const MOST: usize = 32;

struct Queue {
    hits: [Option<Hit>; MOST],
    len: usize,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Queue>>);

impl Default for Sound {
    fn default() -> Sound {
        Sound(Arc::new(Mutex::new(Queue {
            hits: [None; MOST],
            len: 0,
        })))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.0.lock() {
            if q.len < MOST {
                let n = q.len;
                q.hits[n] = Some(h);
                q.len += 1;
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A ringing mode of the board (a phasor turned each sample) and how fast it dies.
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    k: f32,
}

impl Mode {
    fn new(f: f32, amp: f32, tau: f32, sr: f32, phase: f32) -> Mode {
        let w = TAU * f / sr;
        Mode {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            c: w.cos(),
            s: w.sin(),
            k: (-1.0 / (tau * sr)).exp(),
        }
    }

    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.c - self.im * self.s) * self.k);
        self.im = rest((self.re * self.s + self.im * self.c) * self.k);
        self.re = re;
        self.im
    }
}

/// The board's wooden modes (Hz, level, decay s), struck: a thick board on a table, low and dry.
const BOARD: [(f32, f32, f32); 6] = [
    (162.0, 1.0, 0.07),
    (297.0, 0.8, 0.06),
    (515.0, 0.6, 0.045),
    (780.0, 0.45, 0.035),
    (1240.0, 0.3, 0.025),
    (2380.0, 0.2, 0.012),
];

/// A knock: the board's modes and the ivory's own click (a hard, high, very short ring).
#[derive(Clone, Copy, Default)]
struct Knock {
    modes: [Mode; 7],
    age: f32,
    click: f32,
    pan: f32,
    on: bool,
}

/// A scrape: card dragged on card, a rough noise through a moving band.
#[derive(Clone, Copy, Default)]
struct Scrape {
    left: f32,
    len: f32,
    pan: f32,
    band: Svf,
    on: bool,
}

pub struct Voice {
    q: Arc<Mutex<Queue>>,
    knocks: [Knock; 10],
    next: usize,
    scrapes: [Scrape; 3],
    noise: Noise,
    ensemble: Ensemble,
    wind: (Pink, Svf),
    track: Track,
    t: f32,
    seed: u32,
}

impl Voice {
    fn new(q: Arc<Mutex<Queue>>) -> Voice {
        Voice {
            q,
            knocks: [Knock::default(); 10],
            next: 0,
            scrapes: [Scrape::default(); 3],
            noise: Noise::new(0xC1E55),
            ensemble: Ensemble::default(),
            wind: (Pink::default(), Svf::default()),
            // 16 mm optical sound: the highs gone by about 6 kHz, a faint hiss of grain
            track: Track::new(6000.0, 0.004),
            t: 0.0,
            seed: 7,
        }
    }

    fn rand(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Strikes the board: `weight` lowers and lengthens it, `hard` is how loud, `x` where.
    fn knock(&mut self, weight: f32, hard: f32, x: f32, sr: f32) {
        let mut k = Knock {
            age: 0.0,
            click: hard,
            pan: (x * 2.0 - 1.0) * 0.6,
            on: true,
            ..Knock::default()
        };
        let low = 1.0 - 0.18 * weight;
        for (i, &(f, a, tau)) in BOARD.iter().enumerate() {
            let jitter = 1.0 + (self.rand() - 0.5) * 0.06;
            let ph = self.rand() * TAU;
            k.modes[i] = Mode::new(
                f * low * jitter,
                a * hard,
                tau * (0.8 + 0.5 * weight),
                sr,
                ph,
            );
        }
        // the ivory: one hard, high ring, a few ms
        let ph = self.rand() * TAU;
        k.modes[6] = Mode::new(3100.0 + 900.0 * self.rand(), 0.5 * hard, 0.004, sr, ph);
        self.knocks[self.next] = k;
        self.next = (self.next + 1) % self.knocks.len();
    }

    fn scrape(&mut self, x: f32, len: f32, loud: f32) {
        if let Some(s) = self.scrapes.iter_mut().find(|s| !s.on) {
            *s = Scrape {
                left: len,
                len,
                pan: (x * 2.0 - 1.0) * 0.6 * loud.signum(),
                band: Svf::default(),
                on: true,
            };
        }
    }

    fn take(&mut self, sr: f32) {
        let hits = match self.q.try_lock() {
            Ok(mut q) => {
                let n = q.len;
                q.len = 0;
                let mut h = [None; MOST];
                h[..n].copy_from_slice(&q.hits[..n]);
                h
            }
            Err(_) => return,
        };
        for h in hits.into_iter().flatten() {
            match h {
                Hit::Knock { weight, x } => self.knock(weight, 0.9, x, sr),
                Hit::Take { weight, x } => {
                    // the taken piece knocked over and laid aside: a lighter double knock and a scrape
                    self.knock(weight * 0.5, 0.45, x, sr);
                    self.knock(weight * 0.3, 0.3, 1.0 - x, sr);
                    self.scrape(1.0 - x, 0.18, 0.6);
                }
                Hit::Lift { x } => self.knock(0.0, 0.12, x, sr),
                Hit::Scrape { x } => self.scrape(x, 0.3, 1.0),
                Hit::Tick { tock } => {
                    // a clock in the next room: a small dry knock, tick high, tock low
                    let k = &mut self.knocks[self.next];
                    *k = Knock {
                        age: 0.0,
                        click: 0.2,
                        pan: 0.35,
                        on: true,
                        ..Knock::default()
                    };
                    let f = if tock { 1500.0 } else { 1900.0 };
                    k.modes[0] = Mode::new(f, 0.12, 0.012, sr, 0.0);
                    k.modes[1] = Mode::new(f * 2.7, 0.05, 0.006, sr, 0.3);
                    self.next = (self.next + 1) % self.knocks.len();
                }
                Hit::Tune(t) => self.ensemble.play(t, 1.0),
            }
        }
    }

    fn frame(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for k in &mut self.knocks {
            if !k.on {
                continue;
            }
            let mut y = 0.0;
            for m in &mut k.modes {
                y += m.tick();
            }
            // the ivory's touch: a few samples of noise
            y += self.noise.white() * k.click * fall(k.age, 0.0015) * 0.4;
            k.age += 1.0 / sr;
            if k.age > 0.6 {
                k.on = false;
            }
            let (pl, pr) = pan(k.pan);
            l += y * pl;
            r += y * pr;
        }
        for s in &mut self.scrapes {
            if !s.on {
                continue;
            }
            s.left -= 1.0 / sr;
            if s.left <= 0.0 {
                s.on = false;
                continue;
            }
            let t = 1.0 - s.left / s.len;
            let env = (t * 8.0).min(1.0) * (1.0 - t) * (1.0 + 0.5 * (t * 90.0).sin());
            let y = s
                .band
                .tick(self.noise.white(), 1800.0 + 1400.0 * t, 0.7, sr)
                .band
                * env
                * 0.22;
            let (pl, pr) = pan(s.pan);
            l += y * pl;
            r += y * pr;
        }
        let e = self.ensemble.tick(sr);
        l += e * 0.9;
        r += e * 0.8;
        // the wind off the sea: pink noise in a slowly wandering band, rising and falling in gusts
        self.t += 1.0 / sr;
        let gust =
            0.55 + 0.3 * (self.t * 0.13 * TAU).sin() + 0.15 * (self.t * 0.041 * TAU + 1.0).sin();
        let w = self.wind.0.tick(self.noise.white());
        let band = 380.0 + 260.0 * gust;
        let y = self.wind.1.tick(w, band, 1.1, sr).band * gust * 0.06;
        l += y;
        r += y * 0.85;
        (l, r)
    }
}

/// The whole mix's level (about -19 LUFS over a game; the knocks' peaks are rounded by `soft`).
const GAIN: f32 = 0.6;

/// A soft knee over the top: unchanged below 0.5, rounded toward 0.8 above (-1.9 dBFS), never past it.
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.5 {
        x
    } else {
        let over = a - 0.5;
        x.signum() * (0.5 + 0.3 * over / (0.3 + over))
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.take(sr);
        let ch = channels.max(1);
        for f in out.chunks_mut(ch) {
            let (l, r) = self.frame(sr);
            // one track for both ears, as the print had: mono, then a breath of width put back
            let m = self.track.tick((l + r) * 0.5, sr);
            let side = (l - r) * 0.3;
            let (a, b) = (soft((m + side) * GAIN), soft((m - side) * GAIN));
            if ch == 1 {
                f[0] = a.clamp(-1.0, 1.0);
            } else {
                f[0] = a.clamp(-1.0, 1.0);
                f[1] = b.clamp(-1.0, 1.0);
                for x in f.iter_mut().skip(2) {
                    *x = 0.0;
                }
            }
        }
    }
}
