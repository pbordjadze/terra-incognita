//! The sound, as a Spanish studio's sound film of 1945 carried it: everything read off an optical track
//! (its highs rolled off and the grain's hiss), mono in the hall, here panned a little.
//!
//! - Two whistles, made live from the line a finger or the shepherd draws: one pitch between 1 and 3 kHz
//!   (Silbo's range), gliding, with the breath that rides on a whistle through fingers. Yours is near,
//!   and the far wall sends it back; the one from across is fainter and duller; both come back off the
//!   ravine's walls four times, the last two seconds late, and hang there.
//! - With "Whistle, not speech" off, the far side talks instead: a voice's buzz with the vowel's formant
//!   moving as the line does, and it is lost in the wind across the ravine, as speech is.
//! - The goats' bells (cencerros), a guitar strummed in the pit when a message gets across (a soft chord
//!   when it doesn't), a card's tap, and the wind up the barranco.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{
    fall, optical::Track, pan, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Pink, Svf,
};
use toy_kit::Synth;

/// Things struck, from the game.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a goat's bell, at this place left to right (-1..1)
    Bell { pan: f32, vel: f32 },
    /// the pit's guitar: a message understood (major) or not (minor)
    Strum { got: bool },
    /// a card picked
    Tap { pan: f32 },
}

const MAX_HITS: usize = 32;

/// What the game tells the sound: each whistle's height (0..1, or below 0 silent), how loud, where.
#[derive(Default)]
pub struct Whistle {
    pub pitch: Ear,
    pub gain: Ear,
    pub pan: Ear,
}

#[derive(Default)]
pub struct Shared {
    hits: Mutex<Vec<Hit>>,
    pub near: Whistle,
    pub far: Whistle,
    /// 1 whistled, 0 spoken (the switch)
    pub whistled: Ear,
    /// the wind, 0..1
    pub wind: Ear,
}

#[derive(Clone)]
pub struct Sound(pub Arc<Shared>);

impl Default for Sound {
    fn default() -> Sound {
        let s = Shared::default();
        s.whistled.set(1.0);
        s.far.pan.set(0.45);
        s.near.pan.set(-0.35);
        if let Ok(mut h) = s.hits.lock() {
            h.reserve(MAX_HITS);
        }
        Sound(Arc::new(s))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.hits.lock() {
            if s.len() < MAX_HITS {
                s.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone(), 48_000.0))
    }
}

/// One whistle's voice.
struct Pipe {
    phase: f32,
    hz: Glide,
    amp: Glide,
    vib: f32,
    breath: Svf,
    noise: Noise,
    dull: OnePole,
    /// the talking voice (the switch off)
    buzz: f32,
    f1: Svf,
    f2: Svf,
}

impl Pipe {
    fn new(seed: u32) -> Pipe {
        Pipe {
            phase: 0.0,
            hz: Glide::default(),
            amp: Glide::default(),
            vib: 0.0,
            breath: Svf::default(),
            noise: Noise::new(seed),
            dull: OnePole::default(),
            buzz: 0.0,
            f1: Svf::default(),
            f2: Svf::default(),
        }
    }

    fn tick(&mut self, w: &Whistle, whistled: f32, far: bool, sr: f32) -> f32 {
        let p = w.pitch.get();
        let on = p >= 0.0 && p.is_finite();
        let target = if on {
            1000.0 * 3f32.powf(p.clamp(0.0, 1.0))
        } else {
            self.hz.v.max(1000.0)
        };
        let hz = if self.hz.v < 500.0 {
            self.hz.v = target;
            target
        } else {
            self.hz.to(target, Glide::rate(0.07, sr))
        };
        let a = self.amp.to(
            if on {
                w.gain.get().clamp(0.0, 1.0)
            } else {
                0.0
            },
            Glide::rate(if on { 0.018 } else { 0.03 }, sr),
        );
        if a < 1e-5 {
            self.phase = 0.0;
            return 0.0;
        }
        self.vib = (self.vib + 5.3 / sr).fract();
        let f = hz * (1.0 + 0.0035 * (TAU * self.vib).sin());
        self.phase = (self.phase + f / sr).fract();
        let tone = (TAU * self.phase).sin() + 0.06 * (2.0 * TAU * self.phase).sin();
        let br = self.breath.tick(self.noise.white(), f, 0.25, sr).band;
        let whistle = tone * 0.85 + br * 0.35;
        let mut out = whistle * whistled;
        if whistled < 1.0 {
            // a voice: a buzz at a speaking pitch, its second formant where the whistle's height says
            self.buzz = (self.buzz + 140.0 * (1.0 + 0.04 * (p.max(0.0) - 0.5)) / sr).fract();
            let saw = 2.0 * self.buzz - 1.0;
            let f2 = 800.0 + 1700.0 * p.clamp(0.0, 1.0);
            let v =
                self.f1.tick(saw, 600.0, 0.5, sr).band + 0.7 * self.f2.tick(saw, f2, 0.3, sr).band;
            out += v * 0.5 * (1.0 - whistled);
        }
        if far {
            out = self.dull.low(out, 3200.0, sr);
        }
        settled(out * a)
    }
}

/// A goat's bell: a few inharmonic partials of a small beaten bell, struck twice as it swings.
#[derive(Clone, Copy, Default)]
struct Bell {
    t: f32,
    vel: f32,
    pan: f32,
    base: f32,
    second: f32,
}

/// The guitar: one plucked string, a delay line and its averaging (Karplus and Strong), preallocated.
struct Str {
    buf: Vec<f32>,
    len: usize,
    i: usize,
    wait: f32,
    pend: f32,
    seed: u32,
}

impl Str {
    fn new(cap: usize) -> Str {
        Str {
            buf: vec![0.0; cap],
            len: 2,
            i: 0,
            wait: 0.0,
            pend: 0.0,
            seed: 0x51b0,
        }
    }
    fn pluck(&mut self, hz: f32, sr: f32, delay: f32, vel: f32) {
        self.len = ((sr / hz.max(40.0)) as usize).clamp(2, self.buf.len());
        self.wait = delay;
        self.pend = vel;
    }
    fn tick(&mut self, sr: f32) -> f32 {
        if self.pend > 0.0 {
            self.wait -= 1.0 / sr;
            if self.wait <= 0.0 {
                let v = self.pend;
                self.pend = 0.0;
                let mut n = Noise::new(self.seed);
                self.seed = self
                    .seed
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223);
                let mut lp = 0.0;
                for k in 0..self.len {
                    lp += (n.white() - lp) * 0.5;
                    self.buf[k] = lp * v;
                }
                self.i = 0;
            }
        }
        let a = self.buf[self.i];
        let j = (self.i + 1) % self.len;
        let b = self.buf[j];
        self.buf[self.i] = rest((a + b) * 0.4985);
        self.i = j;
        a
    }
}

/// G major and E minor, as a guitar's six strings strummed down (Hz).
const MAJOR: [f32; 6] = [98.0, 123.47, 146.83, 196.0, 246.94, 392.0];
const MINOR: [f32; 6] = [82.41, 123.47, 164.81, 196.0, 246.94, 329.63];

/// The highest device rate the voice is allocated for; a higher one plays with its lines a little short.
const MOST_SR: f32 = 96_000.0;

/// The ravine's echo line at `sr`: its last wall is two seconds and a little late.
fn echo_len(sr: f32) -> usize {
    (sr * 2.2) as usize + 1
}

pub struct Voice {
    s: Arc<Shared>,
    sr: f32,
    near: Pipe,
    far: Pipe,
    track: Track,
    /// the ravine's walls: four echoes, the last two seconds late, and what they send back again
    echo: Vec<f32>,
    /// how much of `echo` this rate uses (it is allocated for `MOST_SR`)
    echo_n: usize,
    ei: usize,
    elp: OnePole,
    bells: [Bell; 6],
    strings: Vec<Str>,
    tap: (f32, f32, Svf, Noise),
    wind: (Pink, Noise, OnePole, Glide, f32),
    hits: Vec<Hit>,
}

impl Voice {
    fn new(s: Arc<Shared>, sr: f32) -> Voice {
        let mut v = Voice {
            s,
            sr,
            near: Pipe::new(11),
            far: Pipe::new(23),
            track: Track::new(6500.0, 0.004),
            echo: vec![0.0; echo_len(MOST_SR)],
            echo_n: 1,
            ei: 0,
            elp: OnePole::default(),
            bells: [Bell::default(); 6],
            strings: (0..6)
                .map(|_| Str::new((MOST_SR / 60.0) as usize + 2))
                .collect(),
            tap: (10.0, 0.0, Svf::default(), Noise::new(77)),
            wind: (
                Pink::default(),
                Noise::new(5),
                OnePole::default(),
                Glide::default(),
                0.0,
            ),
            hits: Vec::with_capacity(MAX_HITS),
        };
        v.build(sr);
        v
    }

    /// Sized for `sr` within what `new` allocated: nothing is allocated here.
    fn build(&mut self, sr: f32) {
        self.sr = sr;
        self.echo_n = echo_len(sr.min(MOST_SR)).min(self.echo.len());
        self.echo[..self.echo_n].fill(0.0);
        self.ei = 0;
        for s in &mut self.strings {
            s.pend = 0.0;
            s.len = 2;
            s.i = 0;
        }
    }

    fn take_hits(&mut self) {
        if let Ok(mut h) = self.s.hits.try_lock() {
            std::mem::swap(&mut *h, &mut self.hits);
        }
        for k in 0..self.hits.len() {
            match self.hits[k] {
                Hit::Bell { pan, vel } => {
                    // the quietest (or oldest) bell rings again
                    if let Some(b) = self.bells.iter_mut().max_by(|a, b| a.t.total_cmp(&b.t)) {
                        *b = Bell {
                            t: 0.0,
                            vel: vel.clamp(0.0, 1.0),
                            pan: pan.clamp(-1.0, 1.0),
                            base: 820.0 + 160.0 * (pan * 7.3).sin().abs(),
                            second: 0.16 + 0.05 * (pan * 3.1).cos().abs(),
                        };
                    }
                }
                Hit::Strum { got } => {
                    let (notes, vel) = if got { (MAJOR, 0.5) } else { (MINOR, 0.3) };
                    for (i, s) in self.strings.iter_mut().enumerate() {
                        s.pluck(notes[i], self.sr, i as f32 * 0.028, vel);
                    }
                }
                Hit::Tap { pan } => {
                    self.tap.0 = 0.0;
                    self.tap.1 = pan.clamp(-1.0, 1.0);
                }
            }
        }
        self.hits.clear();
    }

    fn bells(&mut self) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let dt = 1.0 / self.sr;
        for b in &mut self.bells {
            if b.t > 3.0 {
                continue;
            }
            b.t += dt;
            let mut x = 0.0;
            for (strike, at) in [(1.0, 0.0), (0.6, b.second)] {
                let t = b.t - at;
                if t < 0.0 {
                    continue;
                }
                let env = fall(t, 0.32) * strike;
                for (k, m) in [1.0, 1.52, 2.11, 2.74, 3.37].iter().enumerate() {
                    x += (TAU * b.base * m * t).sin() * env * fall(t, 0.5 / (1.0 + k as f32))
                        / (1.0 + k as f32);
                }
            }
            let (gl, gr) = pan(b.pan);
            l += x * gl * b.vel * 0.12;
            r += x * gr * b.vel * 0.12;
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let sr = rate as f32;
        if (sr - self.sr).abs() > 0.5 && sr > 1000.0 {
            self.build(sr);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).max(1000.0);
        let ch = channels.max(1);
        self.take_hits();
        let whistled = self.s.whistled.get().clamp(0.0, 1.0);
        let wind_to = self.s.wind.get().clamp(0.0, 1.0);
        let (nl, nr) = pan(self.s.near.pan.get());
        let (fl, fr) = pan(self.s.far.pan.get());
        let n_echo = self.echo_n.clamp(1, self.echo.len());
        let tap = |s: f32| ((s * sr) as usize).min(n_echo - 1);
        let (d1, d2, d3, d4) = (tap(0.42), tap(0.93), tap(1.47), tap(2.05));
        for frame in out.chunks_mut(ch) {
            let near = self.near.tick(&self.s.near, 1.0, false, sr) * 0.5;
            let far = self.far.tick(&self.s.far, whistled, true, sr) * 0.42;
            // the ravine's walls: each whistle comes back four times, duller and further each time, and
            // the echoes are sent back again, softly, so the last of a word hangs in the barranco
            let e = |d: usize| self.echo[(self.ei + n_echo - d) % n_echo];
            let back = self.elp.low(
                e(d1) * 0.3 + e(d2) * 0.2 + e(d3) * 0.12 + e(d4) * 0.07,
                2200.0,
                sr,
            );
            self.echo[self.ei] = rest(far + near * 0.55 + back * 0.3);
            self.ei = (self.ei + 1) % n_echo;
            // the wind: pink noise, low, in slow gusts (louder when the far side only talks)
            let (pink, white, lp, gust, ph) = &mut self.wind;
            *ph = (*ph + 0.09 / sr).fract();
            let g = gust.to(
                wind_to * (0.6 + 0.4 * (TAU * *ph).sin()),
                Glide::rate(0.5, sr),
            );
            let w = lp.low(pink.tick(white.white()), 420.0, sr) * g * 0.5;
            let mut strum = 0.0;
            for s in &mut self.strings {
                strum += s.tick(sr);
            }
            let (t, tp, ref mut tf, ref mut tn) = self.tap;
            // a card laid down on the rock: a soft wooden tock, not a knock
            let tap = if t < 0.12 {
                let body = (TAU * 620.0 * t).sin() * fall(t, 0.022);
                let grain = tf.tick(tn.white(), 900.0, 0.6, sr).low * fall(t, 0.006);
                (body * 0.12 + grain * 0.05) * (t / 0.002).min(1.0)
            } else {
                0.0
            };
            self.tap.0 = t + 1.0 / sr;
            let (bl, br) = self.bells();
            let (tl, tr) = pan(tp);
            let l = near * nl + far * fl + back * 0.8 + w + strum * 0.35 + bl + tap * tl;
            let r = near * nr + far * fr + back * 0.8 + w + strum * 0.35 + br + tap * tr;
            // one optical track carries it all (mono's band and hiss), the pan kept for the phone
            let mid = self.track.tick(0.5 * (l + r), sr) * 2.4;
            let side = 0.5 * (l - r) * 1.4;
            // near -16 LUFS through a game
            put(frame, soft(mid + side) * 0.6, soft(mid - side) * 0.6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_rate_is_taken_in_the_lines_already_made() {
        let mut v = Voice::new(Arc::new(Shared::default()), 48_000.0);
        let (echo, string) = (v.echo.as_ptr(), v.strings[0].buf.as_ptr());
        for rate in [44_100.0, 96_000.0, 192_000.0, 22_050.0] {
            v.prepare(rate);
            assert_eq!(v.echo.as_ptr(), echo);
            assert_eq!(v.strings[0].buf.as_ptr(), string);
            assert!(v.echo_n <= v.echo.len());
            let mut out = [0.0f32; 512];
            v.render(&mut out, 2, rate);
            assert!(out.iter().all(|x| x.is_finite()));
        }
    }
}
