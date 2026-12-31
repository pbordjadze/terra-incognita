//! The sound: the place's own, as Ezra Wube's films carry the sounds he recorded where he painted, cut in
//! with the frames. Here nothing is recorded; it is all made from the herd as it moves, as a hand-held field
//! recorder on the near bank would take it: the river's low roar and gurgle, the herd's nasal grunting
//! (thicker as it grows restless), the zebras' barking yelps, hooves, the splash of each one hitting the water
//! (a leap off the cut louder than a slide), the slosh of the swimmers, and a heavy swirl where one goes
//! under. The recorder's own: wind on its microphone, and the cut between takes every several seconds, the
//! next take a little nearer or further, warmer or brighter, as an edit between recordings is.
//!
//! A finger is heard at once: the reader's own animal grunts close by as it is pushed on.

use crate::herd::{Beast, Herd, State, Who};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, settled, sine, soft, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Something heard once.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Grunt { pan: f32, near: bool },
    Bark { pan: f32 },
    Splash { big: bool, pan: f32, by: By },
    Under { pan: f32 },
}

const MOST_HITS: usize = 48;

/// Whose a sound is: the herd's own, the reader's, or a stranger's (heard quieter, further, darker).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Wild,
    Mine,
    Theirs,
}

pub fn by(w: Who) -> By {
    match w {
        Who::Wild => By::Wild,
        Who::Me => By::Mine,
        Who::Seat(_) => By::Theirs,
    }
}

/// What the herd is doing, read by the sound each block.
#[derive(Default)]
struct Ears {
    excite: AtomicU32,
    swimmers: AtomicU32,
    running: AtomicU32,
    pushing: AtomicU32,
}

fn put_f(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}
fn get_f(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

#[derive(Clone, Default)]
pub struct Sound {
    hits: Arc<Mutex<Vec<Hit>>>,
    ears: Arc<Ears>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.hits.lock() {
            // a hundred people's animals at once can't queue more than the audio thread takes
            if v.len() < MOST_HITS {
                v.push(h);
            }
        }
    }

    /// The herd as the sound hears it this frame.
    pub fn listen(&self, h: &Herd, me: Option<&Beast>) {
        let swim = h.b.iter().filter(|a| a.state == State::Swim).count();
        let run =
            h.b.iter()
                .filter(|a| a.speed() > 1.2 && a.state != State::Swim)
                .count();
        put_f(&self.ears.excite, h.excite.min(2.0) as f32);
        put_f(&self.ears.swimmers, swim as f32);
        put_f(&self.ears.running, run as f32);
        let push = me.is_some_and(|a| a.hold && a.who == Who::Me);
        put_f(&self.ears.pushing, f32::from(u8::from(push)));
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.hits.clone(), self.ears.clone()))
    }
}

/// One call. A wildebeest's "ga-noo": a short low "ga", then a longer nasal "noo" whose pitch rises a little
/// and falls, a voiced buzz (a rounded sawtooth) through the nose's low resonance and two formants. A zebra's
/// bark: two yelping syllables, higher.
#[derive(Clone, Copy, Default)]
struct Call {
    on: bool,
    t: f32,
    len: f32,
    /// the pitch at the start, the top and the end of the "noo" (Hz), and where the "ga" ends (share)
    f0: [f32; 3],
    ga: f32,
    formant: [f32; 3],
    phase: f32,
    gain: f32,
    pan: f32,
    /// a zebra's call is two syllables
    two: bool,
    filt: [Svf; 3],
    round: OnePole,
    near: OnePole,
}

/// A splash: the thump of a body into water, a short dark rush, and the bubbles after it, each a rising
/// ring as a bubble does (a stranger's further off: darker, fewer bubbles).
#[derive(Clone, Copy, Default)]
struct Splash {
    on: bool,
    t: f32,
    len: f32,
    gain: f32,
    pan: f32,
    low: f32,
    band: Svf,
    dark: OnePole,
    thump: f32,
    /// the bubble ringing now: its age, pitch, phase; when the next comes, and how many are left
    bub_t: f32,
    bub_hz: f32,
    bub_ph: f32,
    next_bub: f32,
    bubbles: u8,
    shade: f32,
}

const CALLS: usize = 14;
/// The limiter's ceiling (-1.5 dBFS).
const CEILING: f32 = 0.84;
const SPLASHES: usize = 12;

struct Voice {
    hits: Arc<Mutex<Vec<Hit>>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    rate: f32,
    noise: Noise,
    calls: [Call; CALLS],
    splashes: [Splash; SPLASHES],
    river: [Svf; 2],
    brown: [f32; 2],
    gurgle: [Svf; 3],
    gurgle_hz: [f32; 3],
    slosh: Svf,
    slosh_lfo: f32,
    hooves: OnePole,
    thud: f32,
    thud_ring: Svf,
    knock: Svf,
    knock_hz: f32,
    wind: OnePole,
    gust: f32,
    gust_to: f32,
    /// the take: its level, brightness and width, and when the next cut comes
    take: [f32; 3],
    take_to: [f32; 3],
    next_cut: f32,
    hp: [OnePole; 2],
    tone: [OnePole; 2],
    murmur: f32,
    /// the limiter's gain
    limit: f32,
}

impl Voice {
    fn new(hits: Arc<Mutex<Vec<Hit>>>, ears: Arc<Ears>) -> Voice {
        Voice {
            hits,
            ears,
            pending: Vec::with_capacity(MOST_HITS),
            rate: 48_000.0,
            noise: Noise::new(0x5EED),
            calls: [Call::default(); CALLS],
            splashes: [Splash::default(); SPLASHES],
            river: [Svf::default(); 2],
            brown: [0.0; 2],
            gurgle: [Svf::default(); 3],
            gurgle_hz: [170.0, 240.0, 330.0],
            slosh: Svf::default(),
            slosh_lfo: 0.0,
            hooves: OnePole::default(),
            thud: 0.0,
            thud_ring: Svf::default(),
            knock: Svf::default(),
            knock_hz: 200.0,
            limit: 1.0,
            wind: OnePole::default(),
            gust: 0.3,
            gust_to: 0.3,
            take: [1.0, 0.5, 0.7],
            take_to: [1.0, 0.5, 0.7],
            next_cut: 8.0,
            hp: [OnePole::default(); 2],
            tone: [OnePole::default(); 2],
            // two far calls in the first moment, so the bank is heard from the start
            murmur: 2.0,
        }
    }

    fn u(&mut self) -> f32 {
        self.noise.uniform()
    }

    fn call(&mut self, pan: f32, near: bool, zebra: bool) {
        // a free voice; if none, a close call takes the one furthest through, a far one is left out
        let free = self.calls.iter().position(|c| !c.on);
        let oldest = || {
            (0..CALLS).max_by(|&a, &b| {
                let (x, y) = (&self.calls[a], &self.calls[b]);
                (x.t / x.len).total_cmp(&(y.t / y.len))
            })
        };
        let Some(slot) = free.or_else(|| if near { oldest() } else { None }) else {
            return;
        };
        let (a, b, c) = (self.u(), self.u(), self.u());
        let (f0, ga, formant, len, gain) = if zebra {
            let f = 430.0 + 70.0 * a;
            (
                [f, f * 1.1, f * 0.72],
                0.0,
                [720.0, 1300.0, 2200.0],
                0.4,
                0.07,
            )
        } else {
            // a bull's lower, a young one's higher; each "noo" its own
            let f = if near { 100.0 } else { 92.0 + 40.0 * a };
            (
                [f * 0.92, f * 1.1, f * 0.8],
                0.2 + 0.08 * c,
                [240.0, 430.0 + 70.0 * b, 820.0 + 160.0 * c],
                0.42 + 0.22 * b,
                0.15,
            )
        };
        let far = if near { 1.0 } else { 0.3 + 0.4 * c };
        self.calls[slot] = Call {
            on: true,
            t: 0.0,
            len,
            f0,
            ga,
            formant,
            phase: 0.0,
            gain: gain * far * if near { 2.4 } else { 1.0 },
            pan: if near { pan * 0.5 } else { pan },
            two: zebra,
            filt: [Svf::default(); 3],
            round: OnePole::default(),
            near: OnePole::default(),
        };
    }

    fn splash(&mut self, big: bool, pan: f32, under: bool, by: By) {
        let slot = self
            .splashes
            .iter()
            .position(|s| !s.on)
            .unwrap_or_else(|| (self.noise.uniform() * SPLASHES as f32) as usize % SPLASHES);
        let a = self.u();
        let level = match by {
            By::Mine => 1.3,
            By::Wild => 1.0,
            By::Theirs => 0.45,
        };
        let (len, gain) = if under {
            (1.6, 0.26)
        } else if big {
            (0.9, 0.3)
        } else {
            (0.5, 0.16)
        };
        self.splashes[slot] = Splash {
            on: true,
            t: 0.0,
            len,
            gain: gain * level * (0.7 + 0.3 * a),
            pan: if by == By::Mine { pan * 0.4 } else { pan },
            low: if under { 1.0 } else { 0.6 },
            band: Svf::default(),
            dark: OnePole::default(),
            thump: if big || under { 1.0 } else { 0.5 },
            bub_t: 1.0,
            bub_hz: 400.0,
            bub_ph: 0.0,
            next_bub: 0.06 + 0.05 * a,
            bubbles: if by == By::Theirs {
                2
            } else {
                4 + (a * 4.0) as u8
            },
            shade: if by == By::Theirs { 700.0 } else { 1600.0 },
        };
    }

    fn take_hits(&mut self) {
        match self.hits.try_lock() {
            Ok(mut v) => self.pending.append(&mut v),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Grunt { pan, near } => self.call(pan, near, false),
                Hit::Bark { pan } => self.call(pan, false, true),
                Hit::Splash { big, pan, by } => self.splash(big, pan, false, by),
                Hit::Under { pan } => self.splash(true, pan, true, By::Wild),
            }
        }
        self.pending.clear();
    }

    fn calls(&mut self, dt: f32) -> [f32; 2] {
        let rate = self.rate;
        let mut out = [0.0; 2];
        for c in self.calls.iter_mut().filter(|c| c.on) {
            c.t += dt;
            let u = (c.t / c.len).min(1.0);
            let (f, env) = call_shape(c, u);
            c.phase = (c.phase + f * dt).fract();
            // the voice: a sawtooth rounded off, so it buzzes rather than clicks
            let saw = c.round.low(1.0 - 2.0 * c.phase, 1400.0, rate);
            let x = saw * env;
            let nose = c.filt[0].tick(x, c.formant[0], 0.3, rate).band;
            let f1 = c.filt[1].tick(x, c.formant[1], 0.35, rate).band;
            let f2 = c.filt[2].tick(x, c.formant[2], 0.5, rate).band;
            let y = c.near.low(nose * 1.1 + f1 + 0.45 * f2, 3000.0, rate) * c.gain;
            let (l, r) = pan(c.pan);
            out[0] += y * l;
            out[1] += y * r;
            if c.t >= c.len {
                c.on = false;
            }
        }
        out
    }

    fn splashes(&mut self, dt: f32) -> [f32; 2] {
        let rate = self.rate;
        let mut out = [0.0; 2];
        for k in 0..SPLASHES {
            if !self.splashes[k].on {
                continue;
            }
            let n = self.noise.white();
            let r = self.noise.uniform();
            let s = &mut self.splashes[k];
            s.t += dt;
            let u = s.t / s.len;
            // the rush: noise through a band falling from the impact, darker than it is bright
            let hz = 1500.0 - 1100.0 * u.min(1.0) * s.low;
            let rush = s.band.tick(n, hz, 0.9, rate).band * fall(s.t, s.len * 0.22);
            let rush = s.dark.low(rush, s.shade, rate);
            let thump = sine(52.0 * s.t) * fall(s.t, 0.1) * s.thump;
            // the bubbles, one after another
            s.next_bub -= dt;
            if s.next_bub <= 0.0 && s.bubbles > 0 {
                s.bubbles -= 1;
                s.bub_t = 0.0;
                s.bub_hz = 180.0 + 240.0 * r;
                s.next_bub = 0.05 + 0.12 * r;
            }
            s.bub_t += dt;
            let hzb = s.bub_hz * (1.0 + 1.2 * s.bub_t);
            s.bub_ph = (s.bub_ph + hzb * dt).fract();
            let bubble = sine(s.bub_ph) * fall(s.bub_t, 0.025) * 0.5;
            let y = (rush * 1.3 + thump * 0.9 + bubble) * s.gain;
            let (l, r) = pan(s.pan);
            out[0] += y * l;
            out[1] += y * r;
            if s.t > s.len * 2.0 {
                s.on = false;
            }
        }
        out
    }

    /// The river, the swimmers, the hooves: the bed of the recording.
    fn bed(&mut self, swim: f32, run: f32) -> [f32; 2] {
        let rate = self.rate;
        let mut out = [0.0; 2];
        for c in 0..2 {
            let w = self.noise.white();
            self.brown[c] = settled(rest(self.brown[c] * 0.996 + w * 0.06));
            let low = self.river[c].tick(self.brown[c], 380.0, 1.2, rate).low;
            out[c] = low * 0.07;
        }
        // gurgles: the water knocking over stones, a ping now and then
        for k in 0..3 {
            let kick = if self.noise.uniform() < 3.0 / rate {
                self.gurgle_hz[k] = 140.0 + 240.0 * self.noise.uniform();
                0.6
            } else {
                0.0
            };
            let g = self.gurgle[k]
                .tick(kick, self.gurgle_hz[k], 0.06, rate)
                .band
                * 0.018;
            out[k % 2] += g;
        }
        let n = self.noise.white();
        self.slosh_lfo += 1.0 / rate;
        let lfo = 0.6 + 0.4 * (self.slosh_lfo * 2.3).sin() * (self.slosh_lfo * 0.7).cos();
        let slosh =
            self.slosh.tick(n, 900.0, 0.9, rate).band * (swim.min(60.0).powf(0.75) * 0.0052) * lfo;
        out[0] += slosh;
        out[1] += slosh * 0.8;
        // hooves: a low rumble and the thuds in it
        let h =
            self.hooves.low(self.noise.white(), 140.0, rate) * (run.min(60.0).powf(0.75) * 0.013);
        if self.noise.uniform() < run.min(40.0) * 0.4 / rate {
            self.thud = 0.5;
            // a hoof on hard ground knocks at a pitch of its own
            self.knock_hz = 170.0 + 90.0 * self.noise.uniform();
        }
        self.thud = rest(self.thud * 0.97);
        let t = self.thud_ring.tick(self.thud, 75.0, 0.3, rate).band * 0.25
            + self.knock.tick(self.thud, self.knock_hz, 0.12, rate).band * 0.05;
        out[0] += h + t;
        out[1] += h + t;
        out
    }

    /// The recorder: wind on the microphone, the cut between takes, its low cut and a gentle limit.
    fn recorder(&mut self, x: [f32; 2], dt: f32) -> [f32; 2] {
        let rate = self.rate;
        self.next_cut -= dt;
        if self.next_cut <= 0.0 {
            // each take recorded from its own distance: some close and full, some from further up the
            // hill, so the loudness rises and falls between cuts as a film's track does
            self.next_cut = 5.0 + 5.0 * self.noise.uniform();
            self.take_to = [
                0.62 + 0.55 * self.noise.uniform(),
                0.3 + 0.5 * self.noise.uniform(),
                0.5 + 0.4 * self.noise.uniform(),
            ];
        }
        // the edit is a cut, softened over a few milliseconds
        let k = (dt / 0.012).min(1.0);
        for (a, b) in self.take.iter_mut().zip(self.take_to) {
            *a += (b - *a) * k;
        }
        if self.noise.uniform() < 0.6 / rate {
            self.gust_to = self.noise.uniform();
        }
        self.gust += (self.gust_to - self.gust) * (dt / 1.5);
        let wind = self.wind.low(self.noise.white(), 45.0, rate) * 0.06 * self.gust;
        let mid = 0.5 * (x[0] + x[1]);
        let side = 0.5 * (x[0] - x[1]) * self.take[2] * 1.4;
        let mut out = [mid + side + wind, mid - side + wind];
        for c in 0..2 {
            let low = self.hp[c].low(out[c], 35.0, rate);
            let s = out[c] - low;
            let dull = self.tone[c].low(s, 2500.0, rate);
            let s = dull + (s - dull) * (0.5 + self.take[1]);
            out[c] = soft(s * 2.2 * self.take[0]);
        }
        // a limiter: never past -1.5 dBFS, quick to duck and slow to come back
        let peak = out[0].abs().max(out[1].abs());
        let want = if peak * self.limit > CEILING {
            CEILING / peak
        } else {
            1.0
        };
        self.limit = if want < self.limit {
            want
        } else {
            self.limit + (1.0 - self.limit) * (dt / 0.25).min(1.0)
        };
        [out[0] * self.limit, out[1] * self.limit]
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = rate as f32;
        self.take_hits();
        let channels = channels.max(1);
        let dt = 1.0 / self.rate;
        let excite = get_f(&self.ears.excite);
        let swim = get_f(&self.ears.swimmers);
        let run = get_f(&self.ears.running);
        let push = get_f(&self.ears.pushing);
        let frames = out.len() / channels;
        // the herd's far grunting, thicker as it grows restless; and the reader's own, pushed on
        let chorus = (1.3 + 2.5 * excite) * frames as f32 * dt;
        self.murmur += chorus;
        while self.murmur >= 1.0 {
            self.murmur -= 1.0;
            let p = self.noise.white() * 0.9;
            self.call(p, false, false);
        }
        if push > 0.5 && self.noise.uniform() < 0.9 * frames as f32 * dt {
            self.call(0.0, true, false);
        }
        for f in 0..frames {
            let a = self.calls(dt);
            let b = self.splashes(dt);
            let c = self.bed(swim, run);
            let o = self.recorder([a[0] + b[0] + c[0], a[1] + b[1] + c[1]], dt);
            put(&mut out[f * channels..(f + 1) * channels], o[0], o[1]);
        }
    }
}

/// A call's pitch and loudness a share `u` through it: the "ga" a short low knock, a breath, then the
/// "noo" rising a little and falling away; a bark's two syllables.
fn call_shape(c: &Call, u: f32) -> (f32, f32) {
    if c.two {
        let syl = (u * 2.0).fract();
        let f = c.f0[0] + (c.f0[1] - c.f0[0]) * syl.min(0.3) / 0.3 - (c.f0[1] - c.f0[2]) * syl;
        let env = (syl / 0.06).min(1.0) * (1.0 - syl).powf(1.4);
        return (f, env);
    }
    if u < c.ga {
        let k = u / c.ga;
        let env = (k / 0.15).min(1.0) * (1.0 - k).powf(0.8) * 0.75;
        return (c.f0[0] * (1.0 - 0.1 * k), env);
    }
    let k = ((u - c.ga) / (1.0 - c.ga)).clamp(0.0, 1.0);
    let f = if k < 0.3 {
        c.f0[0] + (c.f0[1] - c.f0[0]) * k / 0.3
    } else {
        c.f0[1] + (c.f0[2] - c.f0[1]) * (k - 0.3) / 0.7
    };
    let env = (k / 0.12).min(1.0) * (1.0 - k).powf(1.2);
    (f, env)
}
