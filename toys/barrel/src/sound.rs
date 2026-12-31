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
    /// a block struck on the page: how hard, its stuff (0 wood, 1 bone, 2 ivory), how wide (in hundreds
    /// of points), left or right
    Thud {
        weight: f32,
        stuff: u8,
        size: f32,
        pan: f32,
    },
    /// a hand bearing down on a block held on the page (the book under it gives)
    Bear { weight: f32, pan: f32 },
    /// a card found: out of the barrel, off a ship, or handed over
    Find { ship: bool, handed: bool },
    /// the hand pressed in the log, the day a card was handed over
    Handed { pan: f32 },
    /// a card laid down on the page
    Land { pan: f32 },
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
const RINGS: usize = 24;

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
    /// samples before it sounds
    delay: u32,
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
    /// a card's slide on paper: time left, its length, rising (into the barrel) or falling (out), and the
    /// time before it starts
    slide: f32,
    slide_len: f32,
    slide_up: bool,
    slide_wait: f32,
    slide_band: Svf,
    /// when the last block struck, and how many have
    last_thud: f32,
    thuds: u32,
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
            slide_len: 0.45,
            slide_up: true,
            slide_wait: 0.0,
            slide_band: Svf::default(),
            last_thud: -10.0,
            thuds: 0,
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
                    let loud = |r: &Ring| {
                        if r.delay > 0 {
                            f32::MAX
                        } else {
                            r.parts[0].im.abs()
                        }
                    };
                    loud(&self.rings[a]).total_cmp(&loud(&self.rings[b]))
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
            Hit::Thud {
                weight,
                stuff,
                size,
                pan,
            } => self.thud(weight, stuff, size, pan, wobble),
            Hit::Bear { weight, pan } => {
                let w = weight.clamp(0.0, 1.0);
                if let Some(i) = self.ring(
                    &[
                        (64.0 * wobble, 0.16 * w, 0.11),
                        (121.0 * wobble, 0.06 * w, 0.06),
                    ],
                    0.07 * w,
                    330.0 + 120.0 * w,
                    0.05 + 0.08 * w,
                    pan,
                ) {
                    self.rings[i].clicks = (self.rate * 0.12 * w) as u32;
                    self.rings[i].click_p = 0.004;
                    self.rings[i].click_amp = 0.05;
                }
            }
            Hit::Find { ship, handed } => self.find(ship, handed),
            Hit::Handed { pan } => self.handed(pan),
            Hit::Land { pan } => {
                self.ring(
                    &[(150.0, 0.07, 0.04), (310.0, 0.03, 0.03)],
                    0.16,
                    1700.0,
                    0.03,
                    pan,
                );
                if let Some(i) = self.ring(&[], 0.06, 2300.0, 0.02, pan) {
                    self.rings[i].delay = (self.rate * 0.07) as u32;
                }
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
                self.slide_len = 0.45;
                self.slide_up = true;
                self.slide_wait = 0.0;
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

    /// A block struck: the desk and book under it (lower and fuller the bigger the block and the harder
    /// the hand), the block's own stuff above (a big block rings lower; bone and ivory ring brighter and
    /// longer than wood), and the paper's slap, brighter for a harder hand. A heavy press often rocks once
    /// on its face as the hand settles.
    fn thud(&mut self, weight: f32, stuff: u8, size: f32, pan: f32, wobble: f32) {
        // presses coming fast never strike alike: the hand lands a little off each time, harder or
        // softer, on a different part of the book (its boards ring at the edge, thud at the spine), and
        // the two hands alternate
        let since = self.clock - self.last_thud;
        self.last_thud = self.clock;
        self.thuds = self.thuds.wrapping_add(1);
        let quick = (1.0 - (since - 0.12) / 0.5).clamp(0.0, 1.0);
        let n = &mut self.noise;
        let mut spread = |k: f32| 1.0 + k * (0.3 + 0.7 * quick) * n.white();
        let weight = weight * spread(0.22);
        let wobble = wobble
            * spread(0.06)
            * if self.thuds.is_multiple_of(2) {
                1.0
            } else {
                0.95
            };
        let place = spread(0.10);
        let bright = spread(0.35);
        let tail = spread(0.25);
        let wt = weight.clamp(0.0, 1.0);
        let w = 0.3 + 0.7 * wt;
        let sz = size.clamp(0.15, 3.5);
        let big = sz.min(1.6);
        let (a, b, c, tau) = match stuff {
            0 => (610.0, 1180.0, 1830.0, 0.026),
            1 => (930.0, 1720.0, 2870.0, 0.034),
            _ => (1120.0, 2260.0, 3650.0, 0.045),
        };
        let down = (0.5 / sz).sqrt().clamp(0.45, 1.5) * wobble;
        let desk = 92.0 * (1.12 - 0.12 * big) * wobble * (1.0 + 0.12 * pan.abs()) * place;
        let modes = [
            (desk, (0.35 + 0.3 * big) * w, (0.055 + 0.045 * wt) * tail),
            (desk * 1.91 * place, 0.30 * w * bright.min(1.3), 0.045),
            (a * down, 0.20 * w * bright, tau * tail),
            (b * down * place, 0.12 * w * bright, tau * 0.75),
            (c * down, 0.07 * w * bright * bright, tau * 0.5),
        ];
        self.ring(
            &modes,
            (0.16 * w + 0.08 * wt) * bright,
            (1700.0 + 2600.0 * wt) * bright,
            0.004 + 0.006 * wt,
            pan,
        );
        if wt > 0.55 && self.noise.uniform() < 0.55 {
            let rock = [
                (desk * 1.05, 0.12 * w, 0.04),
                (a * down * 1.03, 0.07 * w, tau * 0.8),
            ];
            if let Some(i) = self.ring(&rock, 0.05 * w, 2200.0, 0.003, pan) {
                self.rings[i].delay = (self.rate * (0.03 + 0.03 * self.noise.uniform())) as u32;
            }
        }
    }

    /// A card found. Out of the barrel: the cask knocked hollow as the hand goes in, the dry creak of a
    /// stave, and the card drawn out over the others. Off a ship: her timbers' slower creak and the water
    /// at her side, then the card. Either way it ends in the paper's flutter as it is held up.
    fn find(&mut self, ship: bool, handed: bool) {
        let rate = self.rate;
        if handed {
            // no cask and no timbers: a card drawn from a pocket and held out
            self.slide = 0.55;
            self.slide_len = 0.55;
            self.slide_up = true;
            self.slide_wait = 0.05;
            for k in 0..3 {
                if let Some(i) = self.ring(&[], 0.05, 1400.0 + 350.0 * k as f32, 0.025, 0.1) {
                    self.rings[i].delay = (rate * (0.9 + 0.08 * k as f32)) as u32;
                }
            }
            return;
        }
        if ship {
            if let Some(i) = self.ring(&[(84.0, 0.10, 0.4)], 0.10, 420.0, 0.9, 0.0) {
                self.rings[i].delay = 0;
            }
        } else {
            self.ring(
                &[
                    (118.0, 0.34, 0.36),
                    (262.0, 0.18, 0.22),
                    (431.0, 0.09, 0.14),
                ],
                0.06,
                800.0,
                0.01,
                0.15,
            );
        }
        // the creak: a stick-slip of wood, clicks coming faster then slower
        let (f0, n, gap) = if ship {
            (240.0, 9, 0.055)
        } else {
            (560.0, 12, 0.028)
        };
        let mut at = 0.06;
        for k in 0..n {
            let f = f0 * (1.0 + 0.08 * self.noise.white());
            let amp = 0.05 * (1.0 - (k as f32 / n as f32 - 0.5).abs());
            if let Some(i) = self.ring(
                &[(f, amp, 0.012), (f * 2.7, amp * 0.4, 0.006)],
                0.0,
                0.0,
                0.0,
                0.1,
            ) {
                self.rings[i].delay = (rate * at) as u32;
            }
            at += gap * (0.7 + 0.6 * self.noise.uniform()) * (1.0 + 0.5 * (k as f32 / n as f32));
        }
        // drawn out: a slide falling in pitch
        self.slide = 0.7;
        self.slide_len = 0.7;
        self.slide_up = false;
        self.slide_wait = 0.32;
        // the flutter as it comes up to the eye
        for k in 0..3 {
            if let Some(i) = self.ring(&[], 0.05, 1500.0 + 300.0 * k as f32, 0.025, -0.1) {
                self.rings[i].delay = (rate * (1.15 + 0.09 * k as f32)) as u32;
            }
        }
    }

    /// The hand pressed the day a card was handed over: the block borne down hard, a low warm knock of the
    /// desk, and the paper's long breath as the card is laid flat under it.
    fn handed(&mut self, pan: f32) {
        let modes = [(74.0, 0.42, 0.16), (141.0, 0.20, 0.10), (236.0, 0.08, 0.06)];
        if let Some(i) = self.ring(&modes, 0.10, 600.0, 0.03, pan) {
            self.rings[i].delay = (self.rate * 0.05) as u32;
        }
        self.slide = 0.6;
        self.slide_len = 0.6;
        self.slide_up = false;
        self.slide_wait = 0.25;
    }

    /// A card's slide on paper, a sample.
    fn slide_tick(&mut self, dt: f32) -> f32 {
        if self.slide_wait > 0.0 {
            self.slide_wait = rest(self.slide_wait - dt);
            return 0.0;
        }
        if self.slide <= 0.0 {
            return 0.0;
        }
        self.slide = rest(self.slide - dt);
        let k = 1.0 - self.slide / self.slide_len.max(0.05);
        let n = self.noise.white();
        let f = if self.slide_up {
            1400.0 + 2400.0 * k
        } else {
            3600.0 - 2200.0 * k
        };
        let b = self.slide_band.tick(n, f, 1.2, self.rate).band;
        b * 0.25 * (k * (1.0 - k) * 4.0)
    }

    /// A struck thing's sample (it goes quiet once it has died away).
    fn ring_tick(&mut self, i: usize) -> f32 {
        let ring = &mut self.rings[i];
        if ring.delay > 0 {
            ring.delay -= 1;
            return 0.0;
        }
        let mut v = 0.0;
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
        v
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
            let sl = self.slide_tick(dt);
            l += sl;
            r += sl;
            for i in 0..RINGS {
                if !self.rings[i].live {
                    continue;
                }
                let v = self.ring_tick(i);
                let (gl, gr) = toy_kit::voice::pan(self.rings[i].pan);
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
