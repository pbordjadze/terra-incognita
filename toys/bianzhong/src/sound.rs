//! The sound: the bells themselves, modelled the long way. Each strike rings the bell's twelve measured
//! modes (bells.rs) as decaying resonators, as loud as where the mallet landed reaches each one, through the
//! wooden mallet's soft contact and its knock on the bronze. The drum that keeps the time is the tomb's
//! jiangu, a membrane's first Bessel modes. All of it in a stone hall's reverberation (the museum's), a
//! four-line feedback delay network.
//!
//! The simulation sends strikes; one now (a finger) starts in the next block, one for a time (the ghost
//! players' calls, the drum's beats) starts at its sample: the synth keeps its own count of samples and
//! learns where the simulation's clock sits against it (the least lag it has seen), so a phrase plays in
//! time under any frame's jitter. Nothing here allocates once made.

use crate::bells::{self, Cast, Mode, PARTIALS};
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// What the simulation asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// bell `i` struck at `x` across its face with `force` (0..1); `pan` −1..1
    Bell {
        i: usize,
        x: f32,
        force: f32,
        pan: f32,
    },
    /// the drum, struck with `force`
    Drum { force: f32 },
    /// every ringing bell stilled by hand
    Still,
    /// bell `i` caught by the player's palm: stopped dead, a dull clank of hand on bronze
    Choke { i: usize },
}

#[derive(Clone, Copy, Debug)]
struct Cmd {
    /// the simulation's time to sound it, or NaN for at once
    at: f64,
    what: What,
}

const INBOX: usize = 64;
/// How near its time a painted player's strike is taken over by a finger on the same bell (seconds).
pub const TAKEN_S: f64 = 0.3;

struct Inbox {
    cmds: [Cmd; INBOX],
    /// how many were ever sent
    sent: u64,
    /// the simulation's clock at its last update
    now: f64,
    cast: Cast,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Inbox>>);

impl Default for Sound {
    fn default() -> Sound {
        Sound(Arc::new(Mutex::new(Inbox {
            cmds: [Cmd {
                at: f64::NAN,
                what: What::Still,
            }; INBOX],
            sent: 0,
            now: 0.0,
            cast: Cast::default(),
        })))
    }
}

impl Sound {
    fn send(&self, at: f64, what: What) {
        if let Ok(mut b) = self.0.lock() {
            let k = (b.sent % INBOX as u64) as usize;
            b.cmds[k] = Cmd { at, what };
            b.sent += 1;
        }
    }
    /// At once (a finger's strike).
    pub fn now(&self, what: What) {
        self.send(f64::NAN, what);
    }
    /// At the simulation's time `at` (a little ahead of now).
    pub fn at(&self, at: f64, what: What) {
        self.send(if at.is_finite() { at } else { f64::NAN }, what);
    }
    /// The simulation's clock and the rules, each update.
    pub fn tick(&self, now: f64, cast: Cast) {
        if let Ok(mut b) = self.0.lock() {
            if now.is_finite() {
                b.now = now;
            }
            b.cast = cast;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voices::new(self.0.clone()))
    }
}

/// One mode ringing: a two-pole resonator, `y = c·y1 − r2·y2`.
#[derive(Clone, Copy, Default)]
struct Res {
    y1: f32,
    y2: f32,
    c: f32,
    r2: f32,
    /// The frequency it rings at: a strike that puts another mode in this slot starts it from rest, so the
    /// old mode's ringing isn't retuned (a bell struck at the centre, then the side, skips other modes).
    hz: f32,
}

impl Res {
    fn start(&mut self, m: Mode, rate: f32) {
        let w = std::f32::consts::TAU * (m.hz / rate).min(0.49);
        // falls 60 dB (a factor of 1000) in t60 seconds
        let r = (-6.9078 / (m.t60.max(0.01) * rate)).exp();
        if (m.hz - self.hz).abs() > 0.01 * m.hz {
            self.y1 = 0.0;
            self.y2 = 0.0;
        }
        self.hz = m.hz;
        self.c = 2.0 * r * w.cos();
        self.r2 = r * r;
        self.y1 += m.amp * w.sin();
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let y = self.c * self.y1 - self.r2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

const VOICES: usize = 14;

#[derive(Clone, Copy, Default)]
struct Voice {
    on: bool,
    bell: usize,
    modes: [Res; PARTIALS],
    n: usize,
    gain: f32,
    aim: f32,
    l: f32,
    r: f32,
    /// the mallet's knock: a short band of noise, its level and the band's state
    knock: f32,
    bp: [f32; 2],
    knock_hz: f32,
    age: u32,
}

/// The jiangu: a membrane's modes (Bessel zeros' ratios 1, 1.59, 2.14, 2.30, 2.65, 2.92).
const DRUM: [(f32, f32, f32); 6] = [
    (1.00, 1.0, 0.95),
    (1.59, 0.55, 0.55),
    (2.14, 0.38, 0.45),
    (2.30, 0.26, 0.40),
    (2.65, 0.20, 0.32),
    (2.92, 0.14, 0.28),
];
const DRUM_HZ: f32 = 74.0;

/// The hall: four delays (ms) and the ring of the room.
const HALL_MS: [f32; 4] = [37.1, 41.3, 47.9, 53.3];
const HALL_T60: f32 = 1.9;
/// The longest delay at the highest rate a device asks for.
const HALL_MAX: usize = 192_000 * 60 / 1000;

struct Voices {
    inbox: Arc<Mutex<Inbox>>,
    heard: u64,
    cast: Cast,
    pending: [Option<(f64, What)>; INBOX],
    voices: [Voice; VOICES],
    drum: [Res; 6],
    slap: f32,
    /// the palm on the bronze: a short, low, dull resonance
    thud: Res,
    stilling: f32,
    seed: u32,
    /// samples rendered, and where the simulation's clock sits against them (seconds)
    clock: f64,
    offset: Option<f64>,
    rate: f32,
    hall: [Vec<f32>; 4],
    hall_len: [usize; 4],
    hall_at: usize,
    hall_lp: [f32; 4],
    hall_g: f32,
    hi: [f32; 2],
    scratch: [Mode; PARTIALS],
}

impl Voices {
    fn new(inbox: Arc<Mutex<Inbox>>) -> Voices {
        let mut v = Voices {
            inbox,
            heard: 0,
            cast: Cast::default(),
            pending: [None; INBOX],
            voices: [Voice::default(); VOICES],
            drum: [Res::default(); 6],
            slap: 0.0,
            thud: Res::default(),
            stilling: 0.0,
            seed: 0x2E4C_0433,
            clock: 0.0,
            offset: None,
            rate: 48_000.0,
            hall: std::array::from_fn(|_| vec![0.0; HALL_MAX]),
            hall_len: [1; 4],
            hall_at: 0,
            hall_lp: [0.0; 4],
            hall_g: 0.0,
            hi: [0.0; 2],
            scratch: [Mode::default(); PARTIALS],
        };
        if let Ok(b) = v.inbox.lock() {
            // what was sent before the sound began is not played late
            v.heard = b.sent;
        }
        v.prepare_hall(48_000.0);
        v
    }

    fn prepare_hall(&mut self, rate: f32) {
        self.rate = rate;
        for (k, ms) in HALL_MS.iter().enumerate() {
            self.hall_len[k] = ((ms * rate / 1000.0) as usize).clamp(1, HALL_MAX - 1);
            self.hall[k].iter_mut().for_each(|x| *x = 0.0);
        }
        self.hall_lp = [0.0; 4];
        let mean = HALL_MS.iter().sum::<f32>() / 4000.0;
        self.hall_g = 10f32.powf(-3.0 * mean / HALL_T60);
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn strike(&mut self, i: usize, x: f32, force: f32, pan: f32) {
        let force = if force.is_finite() {
            force.clamp(0.05, 1.0)
        } else {
            0.6
        };
        // the newest note leads: the others make room under it
        for v in self.voices.iter_mut().filter(|v| v.on) {
            v.aim *= if v.bell == i { 0.35 } else { 0.78 };
        }
        // the same bell struck again takes its own voice (its modes ring on from where they are);
        // otherwise a free voice, or the quietest
        let slot = self
            .voices
            .iter()
            .position(|v| v.on && v.bell == i)
            .or_else(|| self.voices.iter().position(|v| !v.on))
            .unwrap_or_else(|| {
                (0..VOICES)
                    .min_by(|&a, &b| {
                        let e = |v: &Voice| v.aim / (1.0 + v.age as f32 / 48_000.0);
                        e(&self.voices[a]).total_cmp(&e(&self.voices[b]))
                    })
                    .unwrap_or(0)
            });
        let n = bells::strike_modes(i, x, force, self.cast, &mut self.scratch);
        let rate = self.rate;
        let v = &mut self.voices[slot];
        if !v.on || v.bell != i {
            *v = Voice::default();
        }
        v.on = true;
        v.bell = i;
        v.n = n;
        for k in 0..n {
            v.modes[k].start(self.scratch[k], rate);
        }
        for m in v.modes[n..].iter_mut() {
            *m = Res::default();
        }
        v.gain = 1.0;
        v.aim = 1.0;
        let (l, r) = toy_kit::voice::pan(pan.clamp(-1.0, 1.0) * 0.6);
        v.l = l;
        v.r = r;
        // off the sweet spots the mallet's knock speaks louder than the bell
        let (f, s) = bells::reach(x);
        v.knock = force * (0.10 + 0.25 * (1.0 - f.max(s)));
        v.knock_hz = 900.0 + 500.0 * force;
        v.age = 0;
    }

    fn drum(&mut self, force: f32) {
        let force = force.clamp(0.0, 1.0);
        for (k, &(ratio, amp, t60)) in DRUM.iter().enumerate() {
            self.drum[k].start(
                Mode {
                    hz: DRUM_HZ * ratio,
                    amp: amp * force,
                    t60,
                },
                self.rate,
            );
        }
        self.slap = 0.25 * force;
    }

    fn act(&mut self, what: What) {
        match what {
            What::Bell { i, x, force, pan } => self.strike(i.min(bells::COUNT - 1), x, force, pan),
            What::Drum { force } => self.drum(force),
            What::Still => {
                self.stilling = 1.0;
                for v in self.voices.iter_mut().filter(|v| v.on) {
                    v.aim = 0.0;
                }
                self.palm(0.35);
            }
            What::Choke { i } => {
                let mut caught = false;
                for v in self.voices.iter_mut().filter(|v| v.on && v.bell == i) {
                    v.aim = 0.0;
                    // the hand slaps the rim: the bronze's knock, low and short
                    v.knock = 0.32;
                    v.knock_hz = 420.0;
                    caught = true;
                }
                if caught {
                    self.palm(0.6);
                }
            }
        }
    }

    /// A palm laid on the bronze, this hard.
    fn palm(&mut self, force: f32) {
        self.thud.start(
            Mode {
                hz: 190.0,
                amp: 0.45 * force,
                t60: 0.11,
            },
            self.rate,
        );
    }

    /// Reads what the simulation sent: at once, or kept for its sample.
    fn read(&mut self, block: f64) {
        let Ok(b) = self.inbox.try_lock() else {
            return;
        };
        let lag = self.clock - b.now;
        // the least lag seen is where the clocks truly sit (creeping up, in case the clocks drift); a jump up
        // (the sound kept running while the simulation did not: a hidden tab, a pause) starts it again
        self.offset = Some(match self.offset {
            Some(o) if lag > o && lag - o < 0.25 => o + (lag - o).min(block * 0.01),
            _ => lag,
        });
        self.cast = b.cast;
        let sent = b.sent;
        let mut got = [None; INBOX];
        let from = self.heard.max(sent.saturating_sub(INBOX as u64));
        for (j, n) in (from..sent).enumerate() {
            got[j] = Some(b.cmds[(n % INBOX as u64) as usize]);
        }
        drop(b);
        self.heard = sent;
        let offset = self.offset.unwrap_or(0.0);
        for c in got.into_iter().flatten() {
            if c.at.is_nan() {
                // a finger on a bell takes the strike a painted player was about to make on it
                if let What::Bell { i, .. } = c.what {
                    let now = self.clock;
                    for p in self.pending.iter_mut() {
                        if matches!(*p, Some((at, What::Bell { i: j, .. })) if j == i && (at - now).abs() < TAKEN_S)
                        {
                            *p = None;
                        }
                    }
                }
                self.act(c.what);
            } else if let Some(p) = self.pending.iter_mut().find(|p| p.is_none()) {
                *p = Some((c.at + offset, c.what));
            }
        }
    }

    fn sample(&mut self) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        let k_gain = 1.0 - (-1.0 / (0.03 * self.rate)).exp();
        let still = if self.stilling > 0.0 { 0.0 } else { 1.0 };
        let mut knock = 0.0;
        for k in 0..VOICES {
            if !self.voices[k].on {
                continue;
            }
            let n = self.noise();
            let rate = self.rate;
            let v = &mut self.voices[k];
            let mut s = 0.0;
            for m in v.modes[..v.n].iter_mut() {
                s += m.tick();
            }
            // a hand on the bell stills it in a tenth of a second
            let speed = if v.aim < v.gain {
                k_gain * (2.0 - still)
            } else {
                k_gain
            };
            v.gain = rest(v.gain + (v.aim - v.gain) * speed);
            // the knock: noise through a band at the mallet's wood, gone in a few milliseconds
            let f = 2.0 * (std::f32::consts::PI * v.knock_hz / rate).sin();
            let [lo, bd] = v.bp;
            let lo = lo + f * bd;
            let hi = n * v.knock - lo - 0.7 * bd;
            let bd = bd + f * hi;
            v.bp = [rest(lo), rest(bd)];
            v.knock = rest(v.knock * 0.9965);
            knock += bd;
            let out = s * v.gain + bd * 0.6;
            l += out * v.l;
            r += out * v.r;
            v.age = v.age.saturating_add(1);
            if v.age.is_multiple_of(256) {
                let e: f32 = v.modes[..v.n].iter().map(|m| m.y1.abs() + m.y2.abs()).sum();
                if e * v.gain < 1e-5 && v.knock < 1e-5 {
                    v.on = false;
                    v.modes = [Res::default(); PARTIALS];
                    v.bp = [0.0; 2];
                }
            }
        }
        let _ = knock;
        // the drum
        let mut d = 0.0;
        for m in self.drum.iter_mut() {
            d += m.tick();
            m.y1 = rest(m.y1);
            m.y2 = rest(m.y2);
        }
        d += self.thud.tick() * 1.4;
        self.thud.y1 = rest(self.thud.y1);
        self.thud.y2 = rest(self.thud.y2);
        let n = self.noise();
        self.slap = rest(self.slap * 0.995);
        d += n * self.slap * 0.3;
        l += d * 0.55;
        r += d * 0.55;
        self.stilling = rest(self.stilling - 1.0 / (0.12 * self.rate));
        (l, r)
    }

    fn hall(&mut self, l: f32, r: f32) -> (f32, f32) {
        let at = self.hall_at;
        let mut y = [0.0; 4];
        for (k, out) in y.iter_mut().enumerate() {
            let len = self.hall_len[k];
            *out = self.hall[k][(at + HALL_MAX - len) % HALL_MAX];
        }
        // a Householder mix of the four, damped above a few kHz as stone and air damp it
        let sum = (y[0] + y[1] + y[2] + y[3]) * 0.5;
        for k in 0..4 {
            let m = y[k] - sum;
            self.hall_lp[k] = rest(self.hall_lp[k] + 0.45 * (m - self.hall_lp[k]));
            let input = if k % 2 == 0 { l } else { r };
            self.hall[k][at] = rest(self.hall_lp[k] * self.hall_g + input * 0.35);
        }
        self.hall_at = (at + 1) % HALL_MAX;
        (y[0] + y[2], y[1] + y[3])
    }
}

impl Synth for Voices {
    fn prepare(&mut self, rate: f64) {
        let rate = rate as f32;
        if rate.is_finite() && rate > 1000.0 && (rate - self.rate).abs() > 1.0 {
            // the ringing modes were tuned for the old rate: let them go rather than play them wrong
            for v in self.voices.iter_mut() {
                v.on = false;
            }
            self.drum = [Res::default(); 6];
            self.thud = Res::default();
            self.prepare_hall(rate);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let frames = out.len() / ch;
        if rate.is_finite() && rate > 1000.0 && (rate as f32 - self.rate).abs() > 1.0 {
            self.prepare(rate);
        }
        let dt = 1.0 / self.rate as f64;
        self.read(frames as f64 * dt);
        for fr in 0..frames {
            // the kept strikes whose sample this is
            for p in 0..INBOX {
                if let Some((at, what)) = self.pending[p] {
                    if at <= self.clock {
                        self.pending[p] = None;
                        self.act(what);
                    }
                }
            }
            let (dl, dr) = self.sample();
            let (wl, wr) = self.hall(dl, dr);
            let l = dl + wl * 0.22;
            let r = dr + wr * 0.22;
            // a gentle high shelf off the top, as a room's air takes it
            self.hi[0] = rest(self.hi[0] + 0.6 * (l - self.hi[0]));
            self.hi[1] = rest(self.hi[1] + 0.6 * (r - self.hi[1]));
            let (l, r) = (soft(self.hi[0] * 0.66), soft(self.hi[1] * 0.66));
            let o = &mut out[fr * ch..fr * ch + ch];
            if ch >= 2 {
                o[0] = l;
                o[1] = r;
                o[2..].iter_mut().for_each(|x| *x = 0.0);
            } else {
                o[0] = 0.5 * (l + r);
            }
            self.clock += dt;
        }
    }
}

/// Soft above full scale, straight below: a pile of bells never clips.
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.6 {
        x
    } else {
        x.signum() * (0.6 + 0.34 * ((a - 0.6) / 0.34).tanh())
    }
}
