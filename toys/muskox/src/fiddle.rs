//! The instruments: a Hardanger fiddle (four bowed strings over sympathetic understrings that ring when the
//! bowed notes meet them), a two-reed accordion for a friend, a musical saw for the wolves' howl, and the
//! foley a studio made by hand: snow crunched underfoot, a bull's bellow, a calf's bleat.
//!
//! Every voice is a small state the audio thread steps; the delay lines are made in `prepare`, off it.

use std::f32::consts::{PI, TAU};
use toy_kit::voice::{fall, rest, settled, Noise, OnePole, Svf};

/// A sawtooth with its step smoothed over a sample (polyBLEP), as a bow's stick-slip makes a string's.
fn saw(phase: f32, dphase: f32) -> f32 {
    let mut s = 2.0 * phase - 1.0;
    let dt = dphase.clamp(1e-6, 0.5);
    if phase < dt {
        let t = phase / dt;
        s -= t + t - t * t - 1.0;
    } else if phase > 1.0 - dt {
        let t = (phase - 1.0) / dt;
        s -= t * t + t + t + 1.0;
    }
    s
}

/// One bowed string: a note's glide, the bow's pressure rising and falling, vibrato once held.
#[derive(Clone, Copy, Default)]
pub struct Bow {
    pub on: bool,
    pub hz: f32,
    pub target: f32,
    phase: f32,
    t: f32,
    pub dur: f32,
    pub vel: f32,
    pub pan: f32,
    env: f32,
    vib: f32,
    /// Hz to slide to across the note (a breach's fall), or 0.
    pub slide: f32,
    noise: f32,
}

impl Bow {
    pub fn start(&mut self, hz: f32, dur: f32, vel: f32, pan: f32, slide: f32) {
        *self = Bow {
            on: true,
            hz,
            target: hz,
            phase: self.phase,
            t: 0.0,
            dur,
            vel,
            pan,
            env: 0.0,
            vib: 0.0,
            slide,
            noise: 0.0,
        };
    }

    pub fn tick(&mut self, sr: f32, n: &mut Noise) -> f32 {
        let dt = 1.0 / sr;
        let u = (self.t / self.dur.max(1e-3)).min(1.0);
        let f0 = if self.slide > 0.0 {
            self.target * (self.slide / self.target).powf(u * u)
        } else {
            self.target
        };
        self.hz += (f0 - self.hz) * (1.0 - (-dt / 0.012).exp());
        self.vib = (self.vib + 5.4 * dt).fract();
        let depth = 0.006 * ((self.t - 0.12) / 0.2).clamp(0.0, 1.0);
        let f = self.hz * (1.0 + depth * (TAU * self.vib).sin());
        let dp = f * dt;
        self.phase = settled((self.phase + dp).fract());
        let held = self.t < self.dur;
        let goal = if held { 1.0 } else { 0.0 };
        let tau = if held { 0.028 } else { 0.11 };
        self.env = rest(self.env + (goal - self.env) * (1.0 - (-dt / tau).exp()));
        self.t += dt;
        if !held && self.env < 1e-4 {
            self.on = false;
        }
        // the hair on the string: a little rosin noise, more as the bow bites at the start
        self.noise = 0.8 * self.noise + 0.2 * n.white();
        let bite = 1.0 + 2.5 * fall(self.t, 0.05);
        (saw(self.phase, dp) + 0.05 * bite * self.noise) * self.env * self.vel
    }
}

/// The fiddle's wooden body: three resonances, the air's low, the wood's middle, the bridge's high.
#[derive(Default)]
pub struct Body {
    r: [Svf; 3],
    lp: OnePole,
}

impl Body {
    pub fn tick(&mut self, x: f32, sr: f32) -> f32 {
        let a = self.r[0].tick(x, 290.0, 0.5, sr).band;
        let b = self.r[1].tick(x, 520.0, 0.7, sr).band;
        let c = self.r[2].tick(x, 2900.0, 0.9, sr).band;
        self.lp
            .low(0.35 * x + 0.9 * a + 0.7 * b + 0.45 * c, 5200.0, sr)
    }
}

/// A delay line made for the slowest note it holds at the rate it was prepared for.
#[derive(Default)]
pub struct Line {
    buf: Vec<f32>,
    at: usize,
    lp: f32,
}

impl Line {
    pub fn make(&mut self, len: usize) {
        self.buf = vec![0.0; len.max(2)];
        self.at = 0;
        self.lp = 0.0;
    }

    /// A string `hz` ringing in sympathy: what reaches it from the bridge, `fb` how long it rings.
    pub fn string(&mut self, x: f32, hz: f32, fb: f32, sr: f32) -> f32 {
        let n = self.buf.len();
        if n < 2 {
            return 0.0;
        }
        let len = ((sr / hz.max(20.0)) as usize).clamp(2, n);
        let read = (self.at + n - len) % n;
        let y = self.buf[read];
        self.lp = rest(0.6 * y + 0.4 * self.lp);
        self.buf[self.at] = settled(rest(x + self.lp * fb));
        self.at = (self.at + 1) % n;
        y
    }

    /// A room's comb: `len` samples, `fb` its feedback, damped.
    pub fn comb(&mut self, x: f32, len: usize, fb: f32) -> f32 {
        let n = self.buf.len();
        if n < 2 {
            return 0.0;
        }
        let len = len.clamp(1, n - 1);
        let read = (self.at + n - len) % n;
        let y = self.buf[read];
        self.lp = rest(0.7 * y + 0.3 * self.lp);
        self.buf[self.at] = settled(rest(x + self.lp * fb));
        self.at = (self.at + 1) % n;
        y
    }
}

/// The understrings of a Hardanger fiddle in its common tuning (A-D-A-E above): D, E, F♯, A, and the
/// octave D.
pub const UNDER: [f32; 5] = [293.66, 329.63, 369.99, 440.0, 587.33];

/// One accordion reed pair (musette: two reeds a few cents apart) and the bellows' swell.
#[derive(Clone, Copy, Default)]
pub struct Reed {
    pub on: bool,
    hz: f32,
    p: [f32; 3],
    t: f32,
    dur: f32,
    vel: f32,
    pub pan: f32,
    env: f32,
    lp: OnePole,
}

impl Reed {
    pub fn start(&mut self, hz: f32, dur: f32, vel: f32, pan: f32) {
        self.on = true;
        self.hz = hz;
        self.t = 0.0;
        self.dur = dur;
        self.vel = vel;
        self.pan = pan;
    }

    pub fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let det = [1.0, 1.0035, 0.5];
        let mut s = 0.0;
        for i in 0..3 {
            self.p[i] = (self.p[i] + self.hz * det[i] * dt).fract();
            // a reed's tone: a narrow pulse, bright and nasal
            let x = if self.p[i] < 0.28 { 1.0 } else { -0.39 };
            s += x * if i == 2 { 0.45 } else { 0.5 };
        }
        let held = self.t < self.dur;
        let goal = if held { 1.0 } else { 0.0 };
        let tau = if held { 0.045 } else { 0.09 };
        self.env = rest(self.env + (goal - self.env) * (1.0 - (-dt / tau).exp()));
        self.t += dt;
        if !held && self.env < 1e-4 {
            self.on = false;
        }
        self.lp.low(s, 2400.0, sr) * self.env * self.vel
    }
}

/// The musical saw: a bowed blade bent to a pitch, swooping between them, a wide slow vibrato.
#[derive(Clone, Copy, Default)]
pub struct Saw {
    pub on: bool,
    pts: [f32; 4],
    t: f32,
    dur: f32,
    vel: f32,
    pub pan: f32,
    phase: f32,
    vib: f32,
    env: f32,
}

impl Saw {
    pub fn start(&mut self, pts: [f32; 4], dur: f32, vel: f32, pan: f32) {
        *self = Saw {
            on: true,
            pts,
            t: 0.0,
            dur,
            vel,
            pan,
            phase: 0.0,
            vib: 0.0,
            env: 0.0,
        };
    }

    pub fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let u = (self.t / self.dur.max(1e-3)).clamp(0.0, 1.0) * 3.0;
        let i = (u as usize).min(2);
        let f = u - i as f32;
        let f = f * f * (3.0 - 2.0 * f);
        let hz = self.pts[i] + (self.pts[i + 1] - self.pts[i]) * f;
        self.vib = (self.vib + 6.2 * dt).fract();
        let hz = hz * (1.0 + 0.012 * (TAU * self.vib).sin());
        self.phase = (self.phase + hz * dt).fract();
        let held = self.t < self.dur;
        let goal = if held { 1.0 } else { 0.0 };
        let tau = if held { 0.18 } else { 0.35 };
        self.env = rest(self.env + (goal - self.env) * (1.0 - (-dt / tau).exp()));
        self.t += dt;
        if !held && self.env < 1e-4 {
            self.on = false;
        }
        let s = (TAU * self.phase).sin();
        (s + 0.08 * (2.0 * TAU * self.phase).sin()) * self.env * self.vel
    }
}

/// A short burst of filtered noise: a hoof in the cotton-wool snow, a bull's bellow, a calf's bleat.
#[derive(Clone, Copy, Default)]
pub struct Burst {
    pub on: bool,
    t: f32,
    dur: f32,
    vel: f32,
    pub pan: f32,
    /// The burst's colour (Hz) and whether it is a voice (a bellow: a low buzz under the noise).
    hz: f32,
    buzz: f32,
    phase: f32,
    f: Svf,
    g: Svf,
}

impl Burst {
    pub fn start(&mut self, hz: f32, buzz: f32, dur: f32, vel: f32, pan: f32) {
        self.on = true;
        self.t = 0.0;
        self.hz = hz;
        self.buzz = buzz;
        self.dur = dur;
        self.vel = vel;
        self.pan = pan;
    }

    pub fn tick(&mut self, sr: f32, n: &mut Noise) -> f32 {
        let dt = 1.0 / sr;
        let u = self.t / self.dur.max(1e-3);
        self.t += dt;
        if u >= 1.0 {
            self.on = false;
            return 0.0;
        }
        let env = (u * 12.0).min(1.0) * (1.0 - u) * (1.0 - u);
        let x = n.white();
        let mut y = self.f.tick(x, self.hz, 1.2, sr).band;
        if self.buzz > 0.0 {
            // a voice: a pulse at the throat's pitch, through the mouth's two shapes
            let hz = self.buzz * (1.0 - 0.15 * u) * (1.0 + 0.02 * (u * 40.0).sin());
            self.phase = (self.phase + hz * dt).fract();
            let p = if self.phase < 0.15 { 1.0 } else { -0.18 };
            let m = self.g.tick(p + 0.3 * x, self.hz, 0.35, sr);
            y = 0.25 * y + m.band + 0.4 * m.low;
        }
        y * env * self.vel
    }
}

/// The hall: four damped combs and a slow fade, the studio's short room.
#[derive(Default)]
pub struct Room {
    combs: [Line; 4],
    lens: [usize; 4],
}

impl Room {
    pub fn make(&mut self, sr: f32) {
        let ms = [29.7, 37.1, 41.1, 43.7];
        for i in 0..4 {
            self.lens[i] = (ms[i] * 0.001 * sr) as usize;
            self.combs[i].make(self.lens[i] + 2);
        }
    }

    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        for i in 0..4 {
            let y = self.combs[i].comb(x, self.lens[i], 0.72);
            if i % 2 == 0 {
                l += y;
            } else {
                r += y;
            }
        }
        (l * 0.25, r * 0.25)
    }
}

/// A pluck on the fiddle (pizzicato): a struck string's quick fall.
#[derive(Clone, Copy, Default)]
pub struct Pluck {
    pub on: bool,
    hz: f32,
    phase: f32,
    t: f32,
    vel: f32,
    pub pan: f32,
}

impl Pluck {
    pub fn start(&mut self, hz: f32, vel: f32, pan: f32) {
        *self = Pluck {
            on: true,
            hz,
            phase: 0.0,
            t: 0.0,
            vel,
            pan,
        };
    }

    pub fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        self.phase = (self.phase + self.hz * dt).fract();
        self.t += dt;
        let e = fall(self.t, 0.22) * (self.t / 0.002).min(1.0);
        if self.t > 1.5 {
            self.on = false;
        }
        let s =
            (TAU * self.phase).sin() + 0.3 * (2.0 * TAU * self.phase).sin() * fall(self.t, 0.05);
        s * e * self.vel * (PI * 0.25)
    }
}
