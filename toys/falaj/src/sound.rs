//! The sound, made as al-Jazari's automata made theirs: by water. His elephant clock marks each half hour
//! with a cymbal struck by a figure and a bird's whistle blown by the water's air; his musical boat's
//! figures play pipes and drums. Here the falaj itself is heard as water is, a stream of little bubbles
//! ringing as they rise (each a Minnaert resonance, its pitch set by its size, rising as it nears the
//! surface): a deep channel full of water rings low, a thin share in a branch rings high, so opening a
//! second gate is heard as the water's note splitting and lifting. A gate's stone slab knocks in its slot;
//! a spent stone clicks; each athar the clock's cymbal and whistle; a go won the pipe and drums play a
//! phrase in maqam rast; a go lost, the wind and a low drum.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The most gardens a go has.
pub const MAX_GARDENS: usize = 6;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a gate's slab knocked in its slot: lifted (open) or dropped, where (pan)
    Gate {
        open: bool,
        pan: f32,
    },
    /// a gate that will not open: the slab rattles
    Rattle {
        pan: f32,
    },
    /// a stone of a share spent
    Click {
        pan: f32,
        gold: bool,
    },
    /// the athar's line crossed: the clock's cymbal and its bird
    Clock,
    /// water arriving in a garden: a gulp of bubbles
    Gulp {
        pan: f32,
    },
    /// a garden's palms turning brown: their dry rustle
    Rustle {
        pan: f32,
    },
    /// a touch where nothing answers it: a drop of water falling on the page, "not there"
    Drip {
        pan: f32,
    },
    Won,
    Lost {
        pan: f32,
    },
    Begin,
}

const MAX_HITS: usize = 64;
/// The loudest the voice goes: -1.5 dBFS, so that even between samples (the true peak) it stays under
/// -1 dBFS and a phone's own converter never clips it.
const CEILING: f32 = 0.84;

/// What the sim tells the sound each frame, read on the audio thread without a lock.
#[derive(Default)]
pub struct Ears {
    head: AtomicU32,
    wadi: AtomicU32,
    flows: [AtomicU32; MAX_GARDENS],
    pans: [AtomicU32; MAX_GARDENS],
}

fn put(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}
fn get(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    /// The water now: the head channel's flow, what runs to the wadi, each garden's inflow and side.
    pub fn water(&self, head: f32, wadi: f32, flows: &[(f32, f32)]) {
        put(&self.ears.head, head);
        put(&self.ears.wadi, wadi);
        for i in 0..MAX_GARDENS {
            let (f, p) = flows.get(i).copied().unwrap_or((0.0, 0.0));
            put(&self.ears.flows[i], f);
            put(&self.ears.pans[i], p);
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone(), self.ears.clone()))
    }
}

/// A rising bubble: a sine whose pitch climbs as it nears the surface, dying in a few hundredths.
#[derive(Clone, Copy, Default)]
struct Bubble {
    ph: f32,
    f: f32,
    rise: f32,
    amp: f32,
    decay: f32,
    pan: f32,
}

/// A ringing partial (cymbal, drum, pipe harmonic): a phasor and its decay.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
    pan: f32,
    /// seconds before it starts (a phrase is queued at once)
    wait: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32, pan: f32, wait: f32) -> Partial {
        let w = TAU * freq.min(0.45 * rate) / rate;
        Partial {
            re: 0.0,
            im: amp,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
            pan,
            wait,
        }
    }
}

/// A burst of noise through a resonance: a knock, a click, the wind, a rustle.
#[derive(Clone, Copy, Default)]
struct Burst {
    left: f32,
    amp: f32,
    decay: f32,
    /// resonator state (a two-pole band)
    y1: f32,
    y2: f32,
    c1: f32,
    c2: f32,
    pan: f32,
    wait: f32,
    /// a crackle: only a pulse now and then
    sparse: f32,
}

const BUBBLES: usize = 64;
const PARTIALS: usize = 96;
const BURSTS: usize = 24;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    bubbles: [Bubble; BUBBLES],
    partials: [Partial; PARTIALS],
    bursts: [Burst; BURSTS],
    rate: f32,
    seed: u32,
    /// the channel's rush: low-passed noise
    rush: f32,
    rush_l: f32,
    /// the output's last samples, smoothed (a one-pole low-pass after the knee: the noise's edges rounded
    /// so that an encoder's rebuilt wave doesn't overshoot)
    out_lp: [f32; 2],
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        Voice {
            shared,
            ears,
            pending: Vec::with_capacity(MAX_HITS),
            bubbles: [Bubble::default(); BUBBLES],
            partials: [Partial::default(); PARTIALS],
            bursts: [Burst::default(); BURSTS],
            rate: 48_000.0,
            seed: 0x0F41_A15D,
            rush: 0.0,
            rush_l: 0.0,
            out_lp: [0.0; 2],
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn bubble(&mut self, f: f32, amp: f32, pan: f32) {
        let rate = self.rate;
        let n = self.noise();
        let tau = 0.006 + 0.012 * (0.5 + 0.5 * n);
        if let Some(b) = self.bubbles.iter_mut().find(|b| b.amp < 1e-4) {
            *b = Bubble {
                ph: 0.0,
                f: f * (1.0 + 0.25 * n),
                rise: 1.0 + 6.0 / rate,
                amp,
                decay: (-1.0 / (tau * rate)).exp(),
                pan,
            };
        }
    }

    fn partial(&mut self, freq: f32, amp: f32, tau: f32, pan: f32, wait: f32) {
        let p = Partial::new(freq, amp, tau, self.rate, pan, wait);
        if let Some(slot) = self
            .partials
            .iter_mut()
            .find(|q| q.re.abs() + q.im.abs() < 1e-5)
        {
            *slot = p;
        }
    }

    #[allow(clippy::too_many_arguments)] // a burst's every setting, at its one maker
    fn burst(&mut self, f: f32, q: f32, amp: f32, len: f32, pan: f32, wait: f32, sparse: f32) {
        let rate = self.rate;
        let w = TAU * f.min(0.45 * rate) / rate;
        let r = (-std::f32::consts::PI * f / (q * rate)).exp();
        if let Some(b) = self
            .bursts
            .iter_mut()
            .find(|b| b.left <= 0.0 && b.wait <= 0.0)
        {
            *b = Burst {
                left: len,
                amp,
                decay: (-1.0 / (len.max(0.01) * 0.3 * rate)).exp(),
                y1: 0.0,
                y2: 0.0,
                c1: 2.0 * r * w.cos(),
                c2: -r * r,
                pan,
                wait,
                sparse,
            };
        }
    }

    /// The clock's cymbal: a bronze plate's crowded inharmonic partials; then the bird's whistle.
    fn clock(&mut self) {
        for (k, &(r, a)) in [
            (1.0f32, 1.0f32),
            (1.47, 0.8),
            (2.09, 0.7),
            (2.56, 0.6),
            (3.01, 0.5),
            (3.62, 0.4),
            (4.4, 0.3),
            (5.2, 0.25),
        ]
        .iter()
        .enumerate()
        {
            let pan = 0.15 * if k % 2 == 0 { -1.0 } else { 1.0 } - 0.45;
            self.partial(
                410.0 * r,
                0.028 * a,
                1.6 / (1.0 + 0.35 * k as f32),
                pan,
                0.0,
            );
        }
        self.burst(5200.0, 2.0, 0.08, 0.35, -0.45, 0.0, 0.0);
        // the bird: water pushes air through a little pipe, a chirp that falls and lifts
        for (k, f) in [2480.0f32, 2260.0, 2600.0].iter().enumerate() {
            self.partial(*f, 0.024, 0.11, -0.4, 0.45 + 0.13 * k as f32);
            self.partial(*f * 2.0, 0.005, 0.08, -0.4, 0.45 + 0.13 * k as f32);
            self.burst(*f, 6.0, 0.03, 0.12, -0.4, 0.45 + 0.13 * k as f32, 0.0);
        }
    }

    /// A pipe's note (a reed pipe of the musical boat): a few harmonics and breath.
    fn pipe(&mut self, f: f32, at: f32, len: f32, amp: f32) {
        for (h, a) in [(1.0f32, 1.0f32), (2.0, 0.45), (3.0, 0.3), (4.0, 0.12)] {
            self.partial(f * h, amp * a, len, 0.1, at);
        }
        self.burst(f * 2.0, 3.0, amp * 0.8, len * 0.7, 0.1, at, 0.0);
    }

    /// A frame drum: dum (low, in the middle) or tek (at the rim).
    fn drum(&mut self, at: f32, dum: bool, amp: f32) {
        if dum {
            self.partial(92.0, amp, 0.32, -0.1, at);
            self.partial(148.0, amp * 0.4, 0.18, -0.1, at);
            self.burst(220.0, 1.5, amp * 0.9, 0.08, -0.1, at, 0.0);
        } else {
            self.partial(330.0, amp * 0.35, 0.07, 0.2, at);
            self.burst(1900.0, 2.0, amp * 0.8, 0.05, 0.2, at, 0.0);
        }
    }

    fn take_hits(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Gate { open, pan } => {
                    // stone on stone in the slot, and the slab's body
                    let a = if open { 0.42 } else { 0.55 };
                    self.burst(380.0, 3.0, a, 0.09, pan, 0.0, 0.0);
                    self.burst(1250.0, 4.0, a * 0.6, 0.05, pan, 0.0, 0.0);
                    self.partial(105.0, a * 0.12, 0.09, pan, 0.0);
                    if open {
                        for k in 0..5 {
                            let f = 700.0 + 150.0 * k as f32;
                            self.bubble(f, 0.07, pan);
                        }
                    }
                }
                Hit::Rattle { pan } => {
                    for k in 0..3 {
                        self.burst(900.0, 4.0, 0.25, 0.04, pan, 0.06 * k as f32, 0.0);
                    }
                }
                Hit::Click { pan, gold } => {
                    let f = if gold { 3600.0 } else { 2700.0 };
                    self.burst(f, 8.0, 0.3, 0.035, pan, 0.0, 0.0);
                    if gold {
                        self.partial(1830.0, 0.02, 0.5, pan, 0.0);
                    }
                }
                Hit::Clock => self.clock(),
                Hit::Drip { pan } => {
                    self.bubble(1250.0, 0.11, pan);
                    self.burst(2400.0, 6.0, 0.08, 0.03, pan, 0.0, 0.0);
                }
                Hit::Gulp { pan } => {
                    for k in 0..8 {
                        let f = 520.0 + 90.0 * k as f32;
                        self.bubble(f, 0.08, pan);
                    }
                }
                Hit::Rustle { pan } => self.burst(4200.0, 1.2, 0.14, 0.7, pan, 0.0, 0.92),
                Hit::Begin => {
                    self.clock();
                    self.pipe(392.0, 0.2, 0.9, 0.025);
                }
                Hit::Won => self.won(),
                Hit::Lost { pan } => {
                    self.burst(700.0, 0.7, 0.36, 3.0, pan, 0.0, 0.0);
                    self.burst(1600.0, 0.8, 0.25, 2.4, -pan, 0.6, 0.0);
                    self.drum(0.3, true, 0.12);
                    self.drum(1.5, true, 0.09);
                    // the pipe's note falls away
                    for (k, f) in [392.0f32, 349.2, 311.0].iter().enumerate() {
                        self.pipe(*f, 0.8 + 0.45 * k as f32, 0.7, 0.022);
                    }
                }
            }
        }
        self.pending.clear();
    }

    /// A phrase in rast on the pipe, the drums under it: G A B-half-flat C D C B-half-flat C.
    fn won(&mut self) {
        let rast = [392.0f32, 440.0, 483.0, 523.3, 587.3, 523.3, 483.0, 523.3];
        let lens = [0.25f32, 0.25, 0.25, 0.5, 0.5, 0.25, 0.25, 1.1];
        let mut at = 0.0;
        for (f, l) in rast.iter().zip(lens) {
            self.pipe(*f, at, l * 1.3, 0.026);
            at += l * 0.62;
        }
        for (k, dum) in [true, false, false, true, false, true, false, false]
            .iter()
            .enumerate()
        {
            self.drum(k as f32 * 0.31, *dum, 0.13);
        }
    }

    /// The water: bubbles ringing in the head channel, in each open branch and in the wadi.
    fn stream(&mut self) -> [f32; 2] {
        let dt = 1.0 / self.rate;
        let head = get(&self.ears.head).clamp(0.0, 1.0);
        let wadi = get(&self.ears.wadi).clamp(0.0, 1.0);
        // the head channel: deep and full, ringing low; its rate with its flow
        if self.noise().abs() < 70.0 * head * dt {
            let f = 360.0 + 260.0 * (1.0 - head);
            self.bubble(f, 0.05, 0.0);
        }
        if self.noise().abs() < 40.0 * wadi * dt {
            self.bubble(900.0, 0.03, 0.05);
        }
        for i in 0..MAX_GARDENS {
            let f = get(&self.ears.flows[i]).clamp(0.0, 1.0);
            if f > 0.0 && self.noise().abs() < (25.0 + 60.0 * f) * dt {
                // a thinner share runs shallower and rings higher
                let pitch = 600.0 + 900.0 * (1.0 - f).powf(1.5);
                let pan = get(&self.ears.pans[i]).clamp(-1.0, 1.0);
                self.bubble(pitch, 0.06, pan * 0.7);
            }
        }
        let mut out = [0.0f32; 2];
        for b in &mut self.bubbles {
            if b.amp < 1e-4 {
                continue;
            }
            b.ph += b.f * dt;
            b.ph -= b.ph.floor();
            b.f *= b.rise;
            let s = (b.ph * TAU).sin() * b.amp;
            b.amp = rest(b.amp * b.decay);
            out[0] += s * (0.5 - 0.4 * b.pan);
            out[1] += s * (0.5 + 0.4 * b.pan);
        }
        // the rush under it
        let n = self.noise();
        self.rush = rest(self.rush + (n - self.rush) * 0.08);
        self.rush_l = rest(self.rush_l + (self.rush - self.rush_l) * 0.08);
        let r = self.rush_l * (0.05 * head + 0.03 * wadi);
        out[0] += r;
        out[1] += r;
        out
    }

    fn ring(&mut self) -> [f32; 2] {
        let dt = 1.0 / self.rate;
        let mut out = [0.0f32; 2];
        for p in &mut self.partials {
            if p.wait > 0.0 {
                p.wait -= dt;
                continue;
            }
            if p.re.abs() + p.im.abs() < 1e-5 {
                continue;
            }
            let re = rest((p.re * p.cos - p.im * p.sin) * p.decay);
            p.im = rest((p.re * p.sin + p.im * p.cos) * p.decay);
            p.re = re;
            out[0] += p.im * (0.5 - 0.4 * p.pan);
            out[1] += p.im * (0.5 + 0.4 * p.pan);
        }
        for k in 0..BURSTS {
            if self.bursts[k].wait > 0.0 {
                self.bursts[k].wait -= dt;
                continue;
            }
            if self.bursts[k].left <= 0.0 && self.bursts[k].y1.abs() < 1e-6 {
                continue;
            }
            let n = self.noise();
            let b = &mut self.bursts[k];
            let mut x = 0.0;
            if b.left > 0.0 {
                b.left -= dt;
                x = if b.sparse > 0.0 {
                    if n.abs() > b.sparse {
                        n.signum() * b.amp
                    } else {
                        0.0
                    }
                } else {
                    n * b.amp
                };
                b.amp = rest(b.amp * b.decay);
            }
            let y = rest(x * 0.15 + b.c1 * b.y1 + b.c2 * b.y2);
            b.y2 = b.y1;
            b.y1 = y;
            out[0] += y * (0.5 - 0.4 * b.pan);
            out[1] += y * (0.5 + 0.4 * b.pan);
        }
        out
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            // a rate it wasn't told: everything sounding is let go (nothing allocated)
            self.rate = rate as f32;
            self.bubbles = [Bubble::default(); BUBBLES];
            self.partials = [Partial::default(); PARTIALS];
            self.bursts = [Burst::default(); BURSTS];
        }
        self.take_hits();
        let frames = out.len() / channels.max(1);
        let smooth = 1.0 - (-std::f32::consts::TAU * 7500.0 / self.rate.max(8000.0)).exp();
        for f in 0..frames {
            let a = self.stream();
            let b = self.ring();
            // a soft knee that never passes the ceiling, a decibel and a half under full scale
            let l = (a[0] + b[0]) * 6.3;
            let r = (a[1] + b[1]) * 6.3;
            let l = CEILING * l / (1.0 + l.abs());
            let r = CEILING * r / (1.0 + r.abs());
            self.out_lp[0] += smooth * (l - self.out_lp[0]);
            self.out_lp[1] += smooth * (r - self.out_lp[1]);
            for v in &mut self.out_lp {
                // (never left to sink into subnormal numbers)
                if v.abs() < 1e-20 {
                    *v = 0.0;
                }
            }
            let [l, r] = self.out_lp;
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = r;
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (l + r);
            }
        }
    }
}
