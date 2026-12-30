//! The sound: the table's own things, and a lyre of the royal cemetery played by the game.
//!
//! The lyre: nine gut strings plucked (a Karplus–Strong string each: a delay line a period long, its loss a
//! gentle low-pass), each touching a wide bridge that buzzes, as the reconstructed Golden Lyre of Ur's "long gut
//! strings ... buzz in a satisfying growl" (Bill Taylor, quoted in Tristan Le Govic's "The Golden Lyre of
//! Ur", Harp Spectrum); the sound box's two low resonances under them. The strings are tuned as the later
//! Babylonian tuning texts instruct (UET VI/3 899, UET VII 74: by fifths and fourths in turn; a nine-string
//! harp's strings numbered one to five and back, British Museum U. 3011); here a
//! seven-note scale on D by pure fifths and fourths, its two top strings an octave over the two lowest.
//! Which modern mode each Babylonian tuning name is remains a modern reading; this is one of them.
//!
//! The game plays it: a piece hopping along its route plucks the string of each square it passes (the route
//! is laid across the strings, low to high), landing it plucks fuller. The moments that turn a game answer
//! with a phrase, never the same twice running (`PHRASES`): on a rosette two strings together (the texts
//! tune in pairs of strings, "dichords") and a turn round them; a piece knocked off, the two lowest strings
//! struck hard and a run falling to them; one borne off, a phrase climbing higher the fuller the strip; a
//! game won, every string swept up and the winner's tune.
//!
//! The things: four stone dice knocking on dry clay and on each other (a click and a few short ringing
//! modes, brighter stone on stone), rattling in a closed hand; shell pieces clicking down onto shell. All
//! from the simulation (`Cue`s), nothing recorded.

use crate::table::Cue;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, Noise, Svf};
use toy_kit::Synth;

/// The strings' ratios to the lowest: D E F G A B C D E, by pure fifths and fourths.
pub const TUNING: [f32; 9] = [
    1.0,
    9.0 / 8.0,
    32.0 / 27.0,
    4.0 / 3.0,
    3.0 / 2.0,
    27.0 / 16.0,
    16.0 / 9.0,
    2.0,
    9.0 / 4.0,
];
/// The lowest string (Hz): D below middle C.
pub const LOW: f32 = 146.83;
/// The longest delay a string needs at the fastest rate a device plays (192 kHz).
const LINE: usize = 2048;
const QUEUE: usize = 64;

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < QUEUE {
                s.cues.push(c);
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// The string a route square plays: the route laid across the nine strings, low to high.
pub fn string_of(sq: u8) -> usize {
    ((sq.clamp(1, 14) as usize - 1) * 8 + 6) / 13
}

/// A plucked gut string touching a buzzing bridge.
struct Str {
    line: Box<[f32; LINE]>,
    len: usize,
    frac: f32,
    i: usize,
    last: f32,
    /// How long it rings: the loop's loss a period.
    keep: f32,
    /// Plucks waiting their moment (seconds to go, strength, where): a strum's notes one after another.
    queued: [(f32, f32, f32); 4],
    noise: Noise,
}

impl Str {
    fn new(seed: u32) -> Str {
        Str {
            line: Box::new([0.0; LINE]),
            len: 300,
            frac: 0.0,
            i: 0,
            last: 0.0,
            keep: 0.996,
            queued: [(0.0, 0.0, 0.2); 4],
            noise: Noise::new(seed),
        }
    }

    fn tune(&mut self, hz: f32, rate: f32) {
        let period = (rate / hz.max(20.0)).clamp(4.0, (LINE - 2) as f32);
        // the averaging filter delays half a sample
        let p = period - 0.5;
        self.len = p.floor() as usize;
        self.frac = p - self.len as f32;
        // about four seconds to fade at the low strings, less at the high
        let seconds = 3.2 - 1.4 * (hz / 400.0).min(1.0);
        self.keep = (0.001f32).powf(1.0 / (seconds * hz));
    }

    /// Plucked this hard: the string drawn aside in a fingertip's soft triangle, a little noise in it.
    fn pluck(&mut self, vel: f32) {
        self.pluck_at(vel, 0.2);
    }

    /// Plucked at `at` of its length from the bridge: nearer the middle round and full, nearer the bridge
    /// thin and bright (each player's hand has its own place on the strings).
    fn pluck_at(&mut self, vel: f32, at: f32) {
        let n = self.len.max(2);
        let at = ((n as f32 * at.clamp(0.05, 0.5)) as usize).clamp(1, n - 1);
        for k in 0..n {
            let tri = if k < at {
                k as f32 / at as f32
            } else {
                (n - k) as f32 / (n - at) as f32
            };
            let j = (self.i + k) % n;
            self.line[j] = self.line[j] * 0.3 + vel * (0.8 * tri + 0.2 * self.noise.white());
        }
    }

    fn later(&mut self, delay: f32, vel: f32) {
        self.later_at(delay, vel, 0.2);
    }

    fn later_at(&mut self, delay: f32, vel: f32, at: f32) {
        if let Some(q) = self.queued.iter_mut().find(|q| q.1 <= 0.0) {
            *q = (delay, vel, at);
        }
    }

    #[inline]
    fn tick(&mut self, dt: f32) -> f32 {
        for k in 0..self.queued.len() {
            if self.queued[k].1 > 0.0 {
                self.queued[k].0 -= dt;
                if self.queued[k].0 <= 0.0 {
                    let (v, at) = (self.queued[k].1, self.queued[k].2);
                    self.queued[k].1 = 0.0;
                    self.pluck_at(v, at);
                }
            }
        }
        let n = self.len.max(2);
        let a = self.line[self.i % n];
        let b = self.line[(self.i + 1) % n];
        let y = a + (b - a) * self.frac;
        // the loss: a soft average with the last, then the bridge: past a little way out the string
        // strikes it and is turned back, with a rattle
        let mut v = 0.5 * (y + self.last) * self.keep;
        self.last = y;
        let th = 0.18;
        if v > th {
            v = th + (v - th) * 0.55 + 0.004 * self.noise.white();
        }
        self.line[self.i % n] = rest(v);
        self.i = (self.i + 1) % n;
        y
    }
}

/// A short ringing thing: a knock's modes.
#[derive(Clone, Copy, Default)]
struct Ping {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    decay: f32,
    pan: f32,
}

impl Ping {
    fn start(&mut self, hz: f32, amp: f32, tau: f32, rate: f32, pan: f32) {
        let w = std::f32::consts::TAU * hz.min(rate * 0.45) / rate;
        *self = Ping {
            re: amp,
            im: 0.0,
            c: w.cos(),
            s: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
            pan,
        };
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.c - self.im * self.s) * self.decay);
        self.im = rest((self.re * self.s + self.im * self.c) * self.decay);
        self.re = re;
        self.im
    }
}

const PINGS: usize = 40;
/// Notes of a phrase waiting their moment.
const NOTES: usize = 32;

/// The phrases the lyre answers the play with, in steps up the strings from where each begins: a few for
/// each moment, chosen at random so a game's answers vary.
pub const PHRASES: [&[&[u8]]; 6] = [
    // a piece borne off: climbing
    &[
        &[0, 2, 4],
        &[0, 1, 2, 4],
        &[0, 4, 2, 4],
        &[0, 2, 1, 4],
        &[0, 3, 2, 4],
    ],
    // a piece knocked off: falling to the lowest (read downward from the top)
    &[&[4, 3, 1, 0], &[5, 4, 2, 0], &[4, 2, 3, 0], &[5, 3, 1, 0]],
    // a rosette: the dichord, then a turn round its upper string
    &[&[4, 5, 4], &[4, 3, 4], &[2, 4], &[4, 5, 3, 4]],
    // a game won: the winner's tune over the sweep
    &[
        &[0, 2, 4, 7, 4, 8, 7],
        &[0, 4, 7, 8, 7, 4, 7],
        &[0, 3, 4, 7, 5, 7],
    ],
    // a throw counted, a pluck for each white tip, on the high strings (steps down from the top): each
    // throw its own figure
    &[
        &[0, 1, 2, 3],
        &[2, 1, 0, 1],
        &[1, 2, 0, 3],
        &[0, 2, 1, 3],
        &[2, 0, 1, 0],
        &[1, 0, 2, 1],
        &[3, 2, 1, 0],
    ],
    // the game's close, after the winner's tune: down to the lowest string, rung with the fifth over it
    &[&[4, 2, 1, 0], &[3, 1, 0], &[5, 4, 2, 0], &[4, 3, 1, 0]],
];

/// The moments, as `PHRASES` numbers them.
const HOME: usize = 0;
const KNOCKED: usize = 1;
const ROSETTE: usize = 2;
const TUNE: usize = 3;
const COUNT: usize = 4;
const CLOSE: usize = 5;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    taken: [Option<Cue>; QUEUE],
    strings: Vec<Str>,
    pings: [Ping; PINGS],
    next_ping: usize,
    /// The click of a knock: a burst of noise, its loudness and colour.
    burst: f32,
    burst_tone: f32,
    burst_pan: f32,
    burst_lp: Svf,
    /// The mix rounded off above the lyre's brightest buzz before the limiter, so nothing near the
    /// top of the band (a knock's first instant) peaks between the samples once it is filmed.
    out_lp: [Svf; 2],
    /// The hand's rattle: seconds left of knocks.
    rattle: f32,
    /// The seal rolled on over the clay: seconds left of its soft pressing hush.
    press: f32,
    press_lp: Svf,
    body: [Svf; 2],
    noise: Noise,
    rate: f32,
    /// Phrase notes to come: (seconds to go, string, strength, where plucked); strength 0 is a free slot.
    notes: [(f32, u8, f32, f32); NOTES],
    /// The last phrase chosen for each moment (so the next differs), and the chooser's state.
    last: [usize; PHRASES.len()],
    seed: u32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        let mut v = Voice {
            shared,
            taken: [None; QUEUE],
            strings: (0..9).map(|k| Str::new(17 + k as u32)).collect(),
            pings: [Ping::default(); PINGS],
            next_ping: 0,
            burst: 0.0,
            burst_tone: 2000.0,
            burst_pan: 0.0,
            burst_lp: Svf::default(),
            out_lp: [Svf::default(), Svf::default()],
            rattle: 0.0,
            press: 0.0,
            press_lp: Svf::default(),
            body: [Svf::default(), Svf::default()],
            noise: Noise::new(99),
            rate: 0.0,
            notes: [(0.0, 0, 0.0, 0.2); NOTES],
            last: [usize::MAX; PHRASES.len()],
            seed: 0x5EA1,
        };
        v.retune(48_000.0);
        v
    }

    fn retune(&mut self, rate: f32) {
        if (rate - self.rate).abs() < 0.5 {
            return;
        }
        self.rate = rate;
        for (k, s) in self.strings.iter_mut().enumerate() {
            s.tune(LOW * TUNING[k], rate);
        }
    }

    /// A note of a phrase, `delay` seconds from now.
    fn note(&mut self, delay: f32, string: usize, vel: f32, at: f32) {
        let s = string.min(8) as u8;
        if let Some(n) = self.notes.iter_mut().find(|n| n.2 <= 0.0) {
            *n = (delay, s, vel, at);
        }
    }

    /// One of moment `m`'s phrases, not the one it played last.
    fn choose(&mut self, m: usize) -> &'static [u8] {
        let all = PHRASES[m];
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let mut k = (self.seed >> 16) as usize % all.len();
        if k == self.last[m] {
            k = (k + 1) % all.len();
        }
        self.last[m] = k;
        all[k]
    }

    /// A phrase from string `root`, a step every `beat` seconds after `delay`, the last note fullest; each
    /// note's time and strength a little loose, as a hand plays. When its last note sounds (seconds on).
    #[allow(clippy::too_many_arguments)] // a phrase is all of these: where, when, how and by whom
    fn phrase(
        &mut self,
        m: usize,
        root: usize,
        down: bool,
        delay: f32,
        beat: f32,
        vel: f32,
        at: f32,
    ) -> f32 {
        let tune = self.choose(m);
        let top = tune.iter().copied().max().unwrap_or(0) as usize;
        let n = tune.len();
        let mut last = delay;
        for (i, &step) in tune.iter().enumerate() {
            let s = if down {
                root.saturating_sub(top - step as usize)
            } else {
                root + step as usize
            };
            let loose = 1.0 + 0.12 * self.noise.white();
            let v = vel
                * if i + 1 == n {
                    1.25
                } else {
                    0.85 + 0.1 * self.noise.uniform()
                };
            last = delay + i as f32 * beat * loose;
            self.note(last, s, v, at);
        }
        last
    }

    fn ping(&mut self, hz: f32, amp: f32, tau: f32, pan: f32) {
        let rate = self.rate;
        self.pings[self.next_ping].start(hz, amp, tau, rate, pan);
        self.next_ping = (self.next_ping + 1) % PINGS;
    }

    /// A small hard thing struck: a click of noise and its modes.
    fn knock(&mut self, hard: f32, stone: bool, pan: f32) {
        // the dice under the lyre: heard, never over it
        let v = (hard / 900.0).clamp(0.05, 1.0) * 0.6;
        let r = 0.85 + 0.3 * self.noise.uniform();
        self.burst = self.burst.max(v * if stone { 0.5 } else { 0.7 });
        self.burst_tone = if stone { 5200.0 } else { 1300.0 };
        self.burst_pan = pan;
        if stone {
            // stone on stone: bright, ringing a moment
            for (hz, a, tau) in [
                (2650.0, 0.22, 0.03),
                (4100.0, 0.16, 0.022),
                (6300.0, 0.1, 0.015),
            ] {
                self.ping(hz * r, a * v, tau, pan);
            }
        } else {
            // a die on the dry clay ground: a dull tock
            for (hz, a, tau) in [(820.0, 0.2, 0.018), (1900.0, 0.1, 0.012)] {
                self.ping(hz * r, a * v, tau, pan);
            }
        }
    }

    /// Shell set down on shell.
    fn click(&mut self, v: f32, pan: f32) {
        let r = 0.9 + 0.2 * self.noise.uniform();
        self.burst = self.burst.max(0.35 * v);
        self.burst_tone = 3000.0;
        self.burst_pan = pan;
        for (hz, a, tau) in [
            (1750.0, 0.2, 0.02),
            (3300.0, 0.12, 0.014),
            (5200.0, 0.06, 0.01),
        ] {
            self.ping(hz * r, a * v, tau, pan);
        }
    }

    fn take(&mut self) {
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        for (k, c) in s.cues.drain(..).enumerate() {
            if k < QUEUE {
                self.taken[k] = Some(c);
            }
        }
    }

    fn play(&mut self, c: Cue) {
        match c {
            Cue::Knock { hard, other, pan } => self.knock(hard, other, pan * 1.2 - 0.6),
            Cue::Rattle => self.rattle = 0.45,
            Cue::Lift => self.click(0.35, 0.0),
            Cue::Back => self.click(0.3, 0.0),
            Cue::Pass => {
                // a muted string: plucked and stopped at once by the palm
                self.strings[0].pluck(0.2);
                for k in 0..self.strings[0].len.min(LINE) {
                    self.strings[0].line[k] *= 0.3;
                }
            }
            c => self.lyre(c),
        }
    }

    /// The game played on the lyre.
    fn lyre(&mut self, c: Cue) {
        let side_pan = |side: usize| if side == 0 { -0.15 } else { 0.15 };
        // each player's hand on the strings: player 0 plucks near the middle (round), player 1 near the
        // bridge (bright), so who moved is heard as well as seen
        let hand = |side: usize| if side == 0 { 0.32 } else { 0.11 };
        // each player's own string, the one the toy sounds when it is their throw: D and the A over it
        let own = |side: usize| if side == 0 { 0 } else { 4 };
        match c {
            Cue::Read { throw, side } => {
                // the white tips counted on the high strings, one soft pluck each, in a figure chosen
                // for this throw (never the last throw's)
                let figure = self.choose(COUNT);
                let beat = 0.08 + 0.03 * self.noise.uniform();
                for (k, &down) in figure.iter().take(throw as usize).enumerate() {
                    let at = 0.05 + k as f32 * beat * (1.0 + 0.1 * self.noise.white());
                    self.strings[8 - down as usize].later_at(at, 0.16, hand(side));
                }
            }
            Cue::Step { sq, side } => {
                // louder the further along the route
                let s = string_of(sq);
                let v = 0.16 + 0.012 * sq as f32;
                self.strings[s].pluck_at(v, hand(side));
                self.click(0.2, side_pan(side));
            }
            Cue::Land { sq, side, rosette } => {
                let s = string_of(sq);
                self.strings[s].pluck_at(0.5, hand(side));
                if rosette {
                    // a dichord: the string and the one a fifth over it (or under, at the top), then a
                    // turn round the upper one: another throw
                    let root = s.min(4);
                    self.strings[root + 4].later_at(0.02, 0.45, hand(side));
                    self.phrase(ROSETTE, root, false, 0.2, 0.11, 0.36, hand(side));
                }
                self.click(0.8, side_pan(side));
            }
            Cue::Strum { from, to, side } => {
                let a = string_of(from.max(1));
                let b = if to >= 15 { 8 } else { string_of(to) };
                for (k, s) in (a..=b).enumerate() {
                    let v = 0.26 + 0.22 * (s == b) as u8 as f32;
                    self.strings[s].later_at(k as f32 * 0.045, v, hand(side));
                }
                self.click(0.8, side_pan(side));
            }
            Cue::Capture { side } => {
                // struck hard and low, and a run falling to them in the hand of the one knocked off
                self.strings[0].pluck_at(0.8, 0.4);
                self.strings[1].later(0.01, 0.6);
                self.phrase(KNOCKED, own(side) + 3, true, 0.16, 0.1, 0.42, hand(side));
            }
            Cue::Home { count, side } => {
                // a phrase that climbs higher as the strip fills
                let root = (count as usize).min(4);
                self.phrase(HOME, root, false, 0.0, 0.13, 0.42, hand(side));
                self.press = 0.6;
            }
            Cue::Turn { side } => self.strings[own(side)].pluck_at(0.2, hand(side)),
            Cue::Won { side } => {
                for s in 0..9 {
                    self.strings[s].later_at(s as f32 * 0.07, 0.4, hand(side));
                }
                // the winner's tune, from their own string, and the close: down to the lowest string,
                // the fifth over it rung with the last note
                let tune = self.phrase(TUNE, own(side).min(1), false, 0.85, 0.2, 0.42, hand(side));
                let end = self.phrase(CLOSE, 0, false, tune + 0.45, 0.27, 0.4, 0.3);
                self.note(end + 0.015, 4, 0.36, 0.3);
            }
            _ => {}
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.retune(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        if !(8000.0..=400_000.0).contains(&rate) {
            out.iter_mut().for_each(|x| *x = 0.0);
            return;
        }
        self.retune(rate);
        self.take();
        for k in 0..QUEUE {
            if let Some(c) = self.taken[k].take() {
                self.play(c);
            }
        }
        let dt = 1.0 / rate;
        let ch = channels.max(1);
        let mut waiting = self.notes.iter().any(|n| n.2 > 0.0);
        for frame in out.chunks_mut(ch) {
            if waiting {
                waiting = false;
                for n in self.notes.iter_mut() {
                    if n.2 > 0.0 {
                        n.0 -= dt;
                        if n.0 <= 0.0 {
                            self.strings[n.1 as usize].pluck_at(n.2, n.3);
                            n.2 = 0.0;
                        } else {
                            waiting = true;
                        }
                    }
                }
            }
            // the strings, through the sound box's two low resonances
            let mut lyre = 0.0;
            for s in self.strings.iter_mut() {
                lyre += s.tick(dt);
            }
            let b0 = self.body[0].tick(lyre, 210.0, 2.0, rate).band;
            let b1 = self.body[1].tick(lyre, 480.0, 2.5, rate).band;
            let lyre = (lyre * 0.55 + b0 * 0.5 + b1 * 0.3) * 0.62;
            // the dice in a closed hand: knocks at random, softly
            if self.rattle > 0.0 {
                self.rattle -= dt;
                if self.noise.uniform() < 28.0 * dt {
                    let pan = self.noise.white() * 0.2;
                    let hard = 250.0 + 300.0 * self.noise.uniform();
                    self.knock(hard, true, pan);
                }
            }
            let mut l = lyre;
            let mut r = lyre;
            // the seal rolled on over wet clay: a soft low hush
            if self.press > 0.0 {
                self.press -= dt;
                let env = (self.press / 0.6).clamp(0.0, 1.0)
                    * (1.0 - (self.press / 0.6)).clamp(0.0, 1.0)
                    * 4.0;
                let x = self.press_lp.tick(self.noise.white(), 380.0, 0.7, rate).low * 0.12 * env;
                l += x;
                r += x;
            }
            for p in self.pings.iter_mut() {
                if p.re != 0.0 || p.im != 0.0 {
                    let x = p.tick();
                    let (gl, gr) = pan(p.pan);
                    l += x * gl;
                    r += x * gr;
                }
            }
            if self.burst > 1e-4 {
                let n = self.noise.white() * self.burst;
                let x = self.burst_lp.tick(n, self.burst_tone, 0.9, rate).band;
                let (gl, gr) = pan(self.burst_pan);
                l += x * gl;
                r += x * gr;
                self.burst *= (-dt / 0.004).exp();
            } else {
                self.burst = 0.0;
            }
            let l = self.out_lp[0].tick(l, TOP, 1.4, rate).low;
            let r = self.out_lp[1].tick(r, TOP, 1.4, rate).low;
            let (l, r) = (soft(l * LEVEL), soft(r * LEVEL));
            if ch == 1 {
                frame[0] = 0.5 * (l + r);
            } else {
                frame[0] = l;
                frame[1] = r;
                for x in frame.iter_mut().skip(2) {
                    *x = 0.0;
                }
            }
        }
    }
}

/// Where the mix is rounded off (Hz).
const TOP: f32 = 9000.0;

/// The mix's level into the limiter (about -18 LUFS over a game, its filmed true peak about -2.4 dBFS).
const LEVEL: f32 = 3.5;

/// Straight below 0.42, then bent smoothly toward 0.62 (about 4 dB under full, so a film's encoding,
/// whose peaks land between the samples, stays under -1.5 dBFS), never past it.
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.42 {
        return x;
    }
    let over = (a - 0.42) / 0.4;
    // a rational tanh: odd, smooth, under 1
    let t = over * (27.0 + over * over) / (27.0 + 9.0 * over * over);
    (0.42 + 0.20 * t.min(1.0)).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_route_climbs_the_strings() {
        assert_eq!(string_of(1), 0);
        assert_eq!(string_of(14), 8);
        for sq in 1..14 {
            assert!(string_of(sq + 1) >= string_of(sq));
        }
    }

    #[test]
    fn a_pluck_rings_at_its_strings_pitch_and_stays_finite() {
        let snd = Sound::default();
        let mut v = snd.synth();
        v.prepare(48_000.0);
        snd.cue(Cue::Land {
            sq: 1,
            side: 0,
            rosette: false,
        });
        let mut out = vec![0.0f32; 48_000 * 2];
        v.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        let loud = out.iter().map(|x| x.abs()).fold(0.0, f32::max);
        assert!(loud > 0.05, "{loud}");
        // zero crossings over half a second near the low D's 147 a second (its pitch, give or take)
        let left: Vec<f32> = out.chunks(2).map(|c| c[0]).collect();
        let part = &left[12_000..36_000];
        let crossings = part
            .windows(2)
            .filter(|w| w[0] <= 0.0 && w[1] > 0.0)
            .count();
        let hz = crossings as f32 * 2.0;
        assert!((hz - LOW).abs() < 40.0, "{hz}");
    }

    #[test]
    fn the_lyre_answers_with_a_phrase_that_varies() {
        let snd = Sound::default();
        let mut v = Voice::new(snd.0.clone());
        for m in 0..PHRASES.len() {
            let mut last = None;
            for _ in 0..12 {
                let t = v.choose(m).as_ptr();
                assert_ne!(
                    Some(t),
                    last,
                    "moment {m} played the same phrase twice running"
                );
                last = Some(t);
            }
        }
        // a piece home: the phrase still sounding new notes a third of a second on
        let mut v = snd.synth();
        v.prepare(48_000.0);
        snd.cue(Cue::Home { side: 1, count: 3 });
        let mut out = vec![0.0f32; 48_000 * 2];
        v.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        let peak = |a: usize, b: usize| {
            out[a * 2..b * 2]
                .iter()
                .map(|x| x.abs())
                .fold(0.0, f32::max)
        };
        assert!(peak(0, 2_400) > 0.02);
        assert!(
            peak(17_000, 24_000) > 0.6 * peak(9_000, 16_000),
            "the phrase stopped"
        );
    }

    #[test]
    fn the_win_closes_with_a_phrase_after_the_tune() {
        let snd = Sound::default();
        let mut v = snd.synth();
        v.prepare(48_000.0);
        snd.cue(Cue::Won { side: 0 });
        let mut out = vec![0.0f32; 48_000 * 2 * 5];
        v.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        let peak = |a: f32, b: f32| {
            let (a, b) = ((a * 48_000.0) as usize, (b * 48_000.0) as usize);
            out[a * 2..b * 2]
                .iter()
                .map(|x| x.abs())
                .fold(0.0, f32::max)
        };
        // the close still plucking new notes well after the tune's last
        assert!(peak(3.4, 4.2) > 0.4 * peak(1.0, 2.0), "no close");
    }

    #[test]
    fn each_throw_is_counted_in_its_own_figure() {
        for figure in PHRASES[COUNT] {
            assert_eq!(figure.len(), 4);
            assert!(figure.iter().all(|&d| d <= 8));
        }
        // the first two plucks (a throw of two) differ between figures, so even small throws vary
        let mut firsts: Vec<&[u8]> = PHRASES[COUNT].iter().map(|f| &f[..2]).collect();
        firsts.dedup();
        assert!(firsts.len() > 4);
    }
}
