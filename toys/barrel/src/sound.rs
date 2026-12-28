//! The sound: nothing but what a logbook's world of the 1830s to the 60s could make, made live. A block
//! struck on the page rings the desk and the book under it (low, short) and its own stuff above (wood dull,
//! bone and ivory brighter); as it lifts, the oil ink lets go with a tack, louder the more ink it left; the
//! pad squelches when a block is dipped; a card dropped in the barrel slides and the cask booms hollow; a
//! ship lying in the bay rings her bell across the water at each half hour of the real day, in the watch's
//! pairs; and the surf breaks on the shingle of the bay. Partials are phasors turned a sample at a time,
//! struck into fixed arrays, so nothing is asked of the heap on the audio thread.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a block struck on the page: how hard, its stuff (0 wood, 1 bone, 2 ivory), left or right
    Thud { weight: f32, stuff: u8, pan: f32 },
    /// a block lifted off, the ink it left
    Lift { ink: f32, pan: f32 },
    /// a block taken from the box or put back
    Knock { stuff: u8, pan: f32 },
    /// dipped on the pad
    Dab { pan: f32 },
    /// a card into the barrel
    Post,
    /// the ship's bell: strokes
    Bell { strokes: u8 },
    /// a finger on the card with nothing in hand
    Paper { pan: f32 },
}

const QUEUE: usize = 32;
/// The whole sound's level, before the soft limit (near -16 LUFS in a plan's play).
const GAIN: f32 = 2.8;

struct Shared {
    hits: [Option<Hit>; QUEUE],
    n: usize,
    /// a ship lies in the bay
    ship: bool,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Mutex::new(Shared {
            hits: [None; QUEUE],
            n: 0,
            ship: false,
        })))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.n < QUEUE {
                let n = s.n;
                s.hits[n] = Some(h);
                s.n += 1;
            }
        }
    }
    pub fn ship(&self, at_anchor: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.ship = at_anchor;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32) -> Partial {
        let w = TAU * freq.min(rate * 0.45) / rate;
        Partial {
            re: 0.0,
            im: amp,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

const PARTS: usize = 6;
const RINGS: usize = 14;

/// A struck thing: a few partials, a noise transient, where it sits.
#[derive(Clone, Copy, Default)]
struct Ring {
    parts: [Partial; PARTS],
    len: usize,
    /// a burst of noise at the start (amplitude, how long left in samples), through a band
    burst: f32,
    burst_left: u32,
    band: f32,
    /// a train of little clicks (the ink letting go): clicks left, the chance a sample
    clicks: u32,
    click_p: f32,
    click_amp: f32,
    pan: f32,
    live: bool,
}

/// A bell stroke waiting its time.
#[derive(Clone, Copy, Default)]
struct Stroke {
    at: f32,
    live: bool,
}

pub struct Voice {
    shared: Arc<Mutex<Shared>>,
    rings: [Ring; RINGS],
    svf: [Svf; RINGS],
    noise: Noise,
    pink: Pink,
    surf_lp: OnePole,
    surf_lp2: OnePole,
    /// the surf's wave: where in its swell (s), its period, how big
    swell: f32,
    period: f32,
    size: f32,
    strokes: [Stroke; 16],
    clock: f32,
    ship: bool,
    rate: f32,
    slide: f32,
    slide_band: Svf,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            rings: [Ring::default(); RINGS],
            svf: [Svf::default(); RINGS],
            noise: Noise::new(0x5EA),
            pink: Pink::default(),
            surf_lp: OnePole::default(),
            surf_lp2: OnePole::default(),
            swell: 2.0,
            period: 8.0,
            size: 0.7,
            strokes: [Stroke::default(); 16],
            clock: 0.0,
            ship: false,
            rate: 48_000.0,
            slide: 0.0,
            slide_band: Svf::default(),
        }
    }

    fn ring(
        &mut self,
        modes: &[(f32, f32, f32)],
        burst: f32,
        band: f32,
        burst_s: f32,
        pan: f32,
    ) -> Option<usize> {
        let i = self.rings.iter().position(|r| !r.live).unwrap_or_else(|| {
            // the oldest: the one with least left
            (0..RINGS)
                .min_by(|&a, &b| {
                    self.rings[a].parts[0]
                        .im
                        .abs()
                        .total_cmp(&self.rings[b].parts[0].im.abs())
                })
                .unwrap_or(0)
        });
        let rate = self.rate;
        let mut r = Ring {
            len: modes.len().min(PARTS),
            burst,
            band,
            pan,
            live: true,
            ..Ring::default()
        };
        for (k, &(f, a, tau)) in modes.iter().take(PARTS).enumerate() {
            r.parts[k] = Partial::new(f, a, tau, rate);
        }
        r.burst_left = (burst_s * rate) as u32;
        self.rings[i] = r;
        self.svf[i] = Svf::default();
        Some(i)
    }

    fn take(&mut self, h: Hit) {
        let wobble = 1.0 + 0.04 * self.noise.white();
        match h {
            Hit::Thud { weight, stuff, pan } => {
                let w = 0.35 + 0.65 * weight.clamp(0.0, 1.0);
                let (a, b, c) = match stuff {
                    0 => (610.0, 1180.0, 1830.0),
                    1 => (930.0, 1720.0, 2870.0),
                    _ => (1120.0, 2260.0, 3650.0),
                };
                let modes = [
                    (92.0 * wobble, 0.55 * w, 0.075),
                    (176.0 * wobble, 0.32 * w, 0.05),
                    (a * wobble, 0.20 * w, 0.028),
                    (b * wobble, 0.12 * w, 0.02),
                    (c * wobble, 0.07 * w, 0.014),
                ];
                self.ring(&modes, 0.20 * w, 2600.0, 0.006, pan);
            }
            Hit::Lift { ink, pan } => {
                if let Some(i) = self.ring(&[], 0.0, 4200.0, 0.0, pan) {
                    let r = &mut self.rings[i];
                    r.clicks = (self.rate * 0.07) as u32;
                    r.click_p = 0.002 + 0.01 * ink.clamp(0.0, 1.0);
                    r.click_amp = 0.10 + 0.25 * ink.clamp(0.0, 1.0);
                }
            }
            Hit::Knock { stuff, pan } => {
                let k = if stuff == 0 { 1.0 } else { 1.45 };
                let modes = [
                    (420.0 * k * wobble, 0.22, 0.03),
                    (980.0 * k * wobble, 0.12, 0.02),
                    (1640.0 * k, 0.06, 0.012),
                ];
                self.ring(&modes, 0.05, 3000.0, 0.003, pan);
            }
            Hit::Dab { pan } => {
                if let Some(i) = self.ring(&[(180.0, 0.08, 0.04)], 0.32, 700.0, 0.07, pan) {
                    let r = &mut self.rings[i];
                    r.clicks = (self.rate * 0.09) as u32;
                    r.click_p = 0.006;
                    r.click_amp = 0.12;
                }
            }
            Hit::Post => {
                self.slide = 0.45;
                // the cask's boom, a moment after the slide
                let modes = [
                    (118.0, 0.50, 0.32),
                    (262.0, 0.26, 0.2),
                    (431.0, 0.14, 0.12),
                    (690.0, 0.07, 0.07),
                ];
                self.ring(&modes, 0.12, 900.0, 0.01, 0.15);
            }
            Hit::Bell { strokes } => {
                let n = strokes.clamp(1, 8) as usize;
                let mut at = self.clock + 0.05;
                for k in 0..n {
                    if let Some(s) = self.strokes.iter_mut().find(|s| !s.live) {
                        *s = Stroke { at, live: true };
                    }
                    at += if k % 2 == 0 { 0.38 } else { 1.05 };
                }
            }
            Hit::Paper { pan } => {
                self.ring(&[(150.0, 0.05, 0.03)], 0.10, 3200.0, 0.012, pan);
            }
        }
    }

    fn bell(&mut self) {
        // a ship's bell, small and bronze, across the water: its partials (hum, prime, tierce, quint, nominal)
        let f = 760.0;
        let modes = [
            (f * 0.5, 0.05, 2.2),
            (f, 0.08, 1.8),
            (f * 1.19, 0.05, 1.3),
            (f * 1.51, 0.035, 1.0),
            (f * 2.0, 0.04, 0.8),
            (f * 2.66, 0.02, 0.5),
        ];
        self.ring(&modes, 0.015, 2400.0, 0.004, -0.35);
    }

    /// The surf on the shingle: a wave builds, breaks, and drains back.
    fn surf(&mut self, dt: f32) -> f32 {
        self.swell += dt;
        if self.swell > self.period {
            self.swell = 0.0;
            self.period = 7.0 + 5.0 * self.noise.uniform();
            self.size = 0.45 + 0.55 * self.noise.uniform();
        }
        let x = self.swell / self.period;
        let env = if x < 0.12 {
            (x / 0.12).powi(2)
        } else {
            (-(x - 0.12) * 5.0).exp()
        };
        let hiss = if x > 0.12 {
            (-(x - 0.12) * 2.2).exp() * 0.5
        } else {
            0.0
        };
        let p = self.pink.tick(self.noise.white());
        let low = self.surf_lp.low(p, 300.0 + 900.0 * env, self.rate);
        let fizz = self.surf_lp2.low(p, 3000.0, self.rate) - low;
        (low * 0.60 * env + fizz * 0.35 * hiss) * self.size * 0.2
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = rate as f32;
        let mut got = None;
        if let Ok(mut s) = self.shared.try_lock() {
            got = Some((s.hits, s.n, s.ship));
            s.n = 0;
        }
        if let Some((hits, n, ship)) = got {
            self.ship = ship;
            for h in hits.iter().take(n).flatten() {
                self.take(*h);
            }
        }
        let ch = channels.max(1);
        let dt = 1.0 / self.rate;
        for frame in out.chunks_mut(ch) {
            self.clock += dt;
            for k in 0..self.strokes.len() {
                if self.strokes[k].live && self.clock >= self.strokes[k].at {
                    self.strokes[k].live = false;
                    self.bell();
                }
            }
            let surf = self.surf(dt);
            let (mut l, mut r) = (surf * 0.9, surf);
            if self.slide > 0.0 {
                self.slide = rest(self.slide - dt);
                let k = 1.0 - self.slide / 0.45;
                let n = self.noise.white();
                let b = self
                    .slide_band
                    .tick(n, 1400.0 + 2400.0 * k, 1.2, self.rate)
                    .band;
                let s = b * 0.25 * (k * (1.0 - k) * 4.0);
                l += s;
                r += s;
            }
            for i in 0..RINGS {
                if !self.rings[i].live {
                    continue;
                }
                let mut v = 0.0;
                let ring = &mut self.rings[i];
                for p in ring.parts[..ring.len].iter_mut() {
                    v += p.tick();
                }
                if ring.burst_left > 0 {
                    ring.burst_left -= 1;
                    let n = self.noise.white() * ring.burst;
                    v += self.svf[i].tick(n, ring.band, 0.9, self.rate).band;
                }
                if ring.clicks > 0 {
                    ring.clicks -= 1;
                    if self.noise.uniform() < ring.click_p {
                        v += ring.click_amp * self.noise.white();
                    }
                }
                let quiet = ring.burst_left == 0
                    && ring.clicks == 0
                    && ring.parts[..ring.len]
                        .iter()
                        .all(|p| p.re.abs() + p.im.abs() < 1e-5);
                if quiet {
                    ring.live = false;
                }
                let (gl, gr) = toy_kit::voice::pan(ring.pan);
                l += v * gl;
                r += v * gr;
            }
            let (l, r) = (
                toy_kit::voice::soft(l * GAIN),
                toy_kit::voice::soft(r * GAIN),
            );
            toy_kit::voice::put(frame, l, r);
        }
    }
}

/// The watch's strokes for a time of the bay's day: every half hour one more, eight at the watch's end; the
/// last dog watch (18:00 to 20:00) counts one, two, three again before its eight, as the classical system
/// struck them.
pub fn bells(hour: f64) -> u8 {
    let half = (hour * 2.0).floor() as i64;
    if (37..=39).contains(&half) {
        return (half - 36) as u8;
    }
    match half.rem_euclid(8) {
        0 => 8,
        n => n as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::bells;

    #[test]
    fn the_watch_is_struck_as_the_table_has_it() {
        for (h, n) in [
            (0.5, 1),
            (4.0, 8),
            (6.0, 4),
            (12.0, 8),
            (16.5, 1),
            (18.0, 4),
            (18.5, 1),
            (19.5, 3),
            (20.0, 8),
            (23.5, 7),
        ] {
            assert_eq!(bells(h), n, "{h}");
        }
    }
}
