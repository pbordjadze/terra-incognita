//! The sound: the film was silent, so it is played as a small Swedish cinema of 1921 might have played
//! it, on one harmonium in the hall (a reed organ: brass reeds speaking as the treadled bellows push wind
//! through them, the player's stops choosing which ranks sound). Each person's orca has a stop of its own,
//! the same on every phone: the first the eight-foot reeds, the second the four-foot an octave up, the
//! third the eight-foot with the tremulant, the fourth the sixteen-foot an octave down; the pod's own the
//! softest stop, swelled shut. An orca's call is a quick run of notes on its stop; a flash's bubbles a
//! staccato trill; a slap the low keys struck all at once with the swell open, and the key bed's knock; a
//! fish eaten a short note; a gull two high ones. Under it all the player's feet keep the bellows going, a
//! held fifth swelling as the ball tightens, the herring's quick pips over it; the boil is every stop out.
//!
//! Everything is made live from the sea (`Hit`s and the `Ears`), answering a touch at once; the room the
//! audio thread needs (the hall's echo) is made in `prepare`, never on its own thread.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, fall, rest, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a call: whose stop (0..3 a person's, 4 the pod's), its run's four notes (Hz), how long, how strong,
    /// where
    Call {
        who: u8,
        pitch: [f32; 4],
        dur: f32,
        vel: f32,
        pan: f32,
    },
    Slap {
        vel: f32,
        pan: f32,
        big: bool,
    },
    Splash {
        vel: f32,
        pan: f32,
    },
    Bubbles {
        vel: f32,
        pan: f32,
    },
    Eat {
        pan: f32,
    },
    Gull {
        pan: f32,
    },
}

const MOST_HITS: usize = 32;

struct Queue {
    hits: [Option<Hit>; MOST_HITS],
    n: usize,
}

/// What the sea tells the sound every frame: how tight the ball, the boil.
#[derive(Default)]
pub struct Ears {
    dense: AtomicU32,
    boil: AtomicU32,
}

fn set(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}
fn get(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

#[derive(Clone)]
pub struct Sound {
    q: Arc<Mutex<Queue>>,
    ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            q: Arc::new(Mutex::new(Queue {
                hits: [None; MOST_HITS],
                n: 0,
            })),
            ears: Arc::new(Ears::default()),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.q.lock() {
            if q.n < MOST_HITS {
                let n = q.n;
                q.hits[n] = Some(h);
                q.n += 1;
            }
        }
    }

    pub fn hear(&self, dense: f64, boil: f64) {
        set(&self.ears.dense, dense.clamp(0.0, 1.0) as f32);
        set(&self.ears.boil, boil.clamp(0.0, 1.0) as f32);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Studio::new(self.q.clone(), self.ears.clone()))
    }
}

/// The harmonium's stops: (octave against the key, the reed cell's brightness Hz, tremulant, loudness).
const STOPS: [(f32, f32, f32, f32); 5] = [
    (1.0, 1900.0, 0.0, 1.0),
    (2.0, 2600.0, 0.0, 0.7),
    (1.0, 1500.0, 1.0, 0.95),
    (0.5, 900.0, 0.0, 1.15),
    (1.0, 700.0, 0.0, 0.45),
];

/// The scale the keys are played in: D minor's pentatonic (D, F, G, A, C), so every run and chord agrees.
fn snap(hz: f32) -> f32 {
    if !(hz.is_finite() && hz > 1.0) {
        return 220.0;
    }
    const STEPS: [f32; 5] = [0.0, 3.0, 5.0, 7.0, 10.0];
    let semis = 12.0 * (hz / 146.83).log2();
    let oct = (semis / 12.0).floor();
    let within = semis - oct * 12.0;
    let mut best = STEPS[0];
    for s in STEPS.iter().chain([12.0].iter()) {
        if (within - s).abs() < (within - best).abs() {
            best = *s;
        }
    }
    146.83 * 2f32.powf((oct * 12.0 + best) / 12.0)
}

/// One key held on one stop: its reed speaking, and a run of keys played one after another.
#[derive(Clone, Copy, Default)]
struct Reed {
    on: bool,
    stop: u8,
    notes: [f32; 4],
    /// how many of `notes` are played in turn (1 a held key)
    run: u8,
    dur: f32,
    t: f32,
    vel: f32,
    pan: f32,
    phase: f32,
    env: f32,
    trem: f32,
    cell: Svf,
    shut: OnePole,
}

impl Reed {
    fn tick(&mut self, n: &mut Noise, wind: f32, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let (oct, bright, trem, loud) = STOPS[(self.stop as usize).min(4)];
        let k = ((self.t / self.dur.max(1e-3)) * self.run as f32).floor() as usize;
        let k = k.min(self.run.max(1) as usize - 1).min(3);
        let hz = self.notes[k] * oct;
        let open = self.t < self.dur;
        // a reed is slow to speak, quicker high than low; it stops nearly at once
        let speak = (0.05 * (220.0 / hz.max(40.0)).sqrt()).clamp(0.012, 0.09);
        let tau = if open { speak } else { 0.03 };
        let goal = if open { 1.0 } else { 0.0 };
        // between the notes of a run, the key lifted for a moment
        let step = self.dur / self.run.max(1) as f32;
        let gap = if self.run > 1 && (self.t % step) > step * 0.86 {
            0.35
        } else {
            1.0
        };
        self.env = rest(self.env + (goal * gap - self.env) * (1.0 - (-dt / tau).exp()));
        self.t += dt;
        if !open && self.env < 1e-4 {
            self.on = false;
        }
        self.trem = (self.trem + 5.8 * dt).fract();
        let tr = 1.0 - trem * 0.22 * (0.5 + 0.5 * voice::sine(self.trem));
        self.phase = (self.phase + hz * (1.0 + trem * 0.003 * voice::sine(self.trem)) * dt).fract();
        // the free reed's wave: a beating tongue, nearly square with soft corners, rich in odd and even
        let x = voice::sine(self.phase);
        let tongue = (x * 3.0).tanh() * 0.7 + (2.0 * self.phase - 1.0) * 0.3;
        let air = n.white() * 0.04;
        let y = self.cell.tick(tongue + air, bright, 0.7, sr);
        let mut out = y.low * 0.8 + y.band * 0.5;
        if self.stop >= 4 {
            out = self.shut.low(out, 1200.0, sr);
        }
        out * self.env * tr * self.vel * loud * wind
    }
}

/// The key bed's knock, the bellows' wind let go: short noises of the instrument itself.
#[derive(Clone, Copy, Default)]
struct Knock {
    on: bool,
    big: bool,
    t: f32,
    vel: f32,
    pan: f32,
    f: Svf,
}

impl Knock {
    fn tick(&mut self, n: &mut Noise, sr: f32) -> f32 {
        let t = self.t;
        self.t += 1.0 / sr;
        if t > 0.6 {
            self.on = false;
        }
        let hz = if self.big { 170.0 } else { 320.0 };
        self.f.tick(n.white(), hz, 1.8, sr).band * fall(t, 0.03) * 3.0 * self.vel
    }
}

/// A comb or all-pass line for the hall's echo, its length made in `prepare`.
struct Line {
    buf: Vec<f32>,
    len: usize,
    at: usize,
    store: f32,
}

impl Line {
    fn new() -> Line {
        Line {
            buf: Vec::new(),
            len: 1,
            at: 0,
            store: 0.0,
        }
    }
    fn size(&mut self, secs: f32, rate: f32) {
        let n = ((secs * rate) as usize).max(1);
        self.buf = vec![0.0; n];
        self.len = n;
        self.at = 0;
    }
    fn comb(&mut self, x: f32, fb: f32, damp: f32) -> f32 {
        let y = self.buf[self.at % self.len];
        self.store = rest(y * (1.0 - damp) + self.store * damp);
        self.buf[self.at % self.len] = rest(x + self.store * fb);
        self.at = (self.at + 1) % self.len;
        y
    }
    fn allpass(&mut self, x: f32) -> f32 {
        let b = self.buf[self.at % self.len];
        let y = b - x;
        self.buf[self.at % self.len] = rest(x + b * 0.5);
        self.at = (self.at + 1) % self.len;
        y
    }
}

pub struct Studio {
    q: Arc<Mutex<Queue>>,
    ears: Arc<Ears>,
    reeds: [Reed; 20],
    knocks: [Knock; 6],
    noise: Noise,
    pink: Pink,
    wind_f: Svf,
    /// the bellows: the wind's pressure, the treadles' stroke
    wind: f32,
    pedal: f32,
    held: [f32; 3],
    held_env: f32,
    held_cell: [Svf; 3],
    combs: [Line; 4],
    alls: [Line; 2],
    room: OnePole,
    pips: f32,
    sr: f32,
}

const COMBS: [f32; 4] = [0.0297, 0.0371, 0.0411, 0.0437];
const ALLS: [f32; 2] = [0.005, 0.0017];
/// The held fifth under it all, and its octave: D, A, D.
const HELD: [f32; 3] = [73.42, 110.0, 146.83];
/// The herring's pips: D minor's pentatonic, high.
const PIPS: [f32; 7] = [1174.7, 1396.9, 1568.0, 1760.0, 2093.0, 2349.3, 2793.8];

impl Studio {
    fn new(q: Arc<Mutex<Queue>>, ears: Arc<Ears>) -> Studio {
        let mut s = Studio {
            q,
            ears,
            reeds: [Reed::default(); 20],
            knocks: [Knock::default(); 6],
            noise: Noise::new(0xCA70_5E11),
            pink: Pink::default(),
            wind_f: Svf::default(),
            wind: 0.7,
            pedal: 0.0,
            held: [0.0; 3],
            held_env: 0.15,
            held_cell: [Svf::default(); 3],
            combs: [Line::new(), Line::new(), Line::new(), Line::new()],
            alls: [Line::new(), Line::new()],
            room: OnePole::default(),
            pips: 0.0,
            sr: 48_000.0,
        };
        s.prepare(48_000.0);
        s
    }

    /// A free reed, or the one that has spoken longest.
    fn reed(&mut self, r: Reed) {
        let i = self.reeds.iter().position(|f| !f.on).unwrap_or_else(|| {
            (0..self.reeds.len())
                .max_by(|&a, &b| self.reeds[a].t.total_cmp(&self.reeds[b].t))
                .unwrap_or(0)
        });
        self.reeds[i] = r;
    }

    fn key(&mut self, stop: u8, notes: [f32; 4], run: u8, dur: f32, vel: f32, pan: f32) {
        self.reed(Reed {
            on: true,
            stop,
            notes: notes.map(snap),
            run,
            dur,
            vel,
            pan,
            ..Reed::default()
        });
    }

    fn knock(&mut self, vel: f32, pan: f32, big: bool) {
        if let Some(k) = self.knocks.iter_mut().find(|k| !k.on) {
            *k = Knock {
                on: true,
                big,
                vel,
                pan,
                ..Knock::default()
            };
        }
    }

    fn take(&mut self) {
        let mut got = [None; MOST_HITS];
        if let Ok(mut q) = self.q.try_lock() {
            got[..q.n].copy_from_slice(&q.hits[..q.n]);
            q.n = 0;
        }
        for h in got.into_iter().flatten() {
            self.play(h);
        }
    }

    fn play(&mut self, h: Hit) {
        match h {
            Hit::Call {
                who,
                pitch,
                dur,
                vel,
                pan,
            } => self.key(who.min(4), pitch, 4, dur, vel, pan),
            Hit::Slap { vel, pan, big } => {
                // the low keys struck together with the swell thrown open
                let chord = [73.42, 110.0, 146.83, if big { 220.0 } else { 174.6 }];
                for (k, hz) in chord.iter().enumerate() {
                    let stop = if k == 0 { 3 } else { 0 };
                    let d = if big { 0.9 } else { 0.45 };
                    self.key(stop, [*hz; 4], 1, d, vel * 0.55, pan);
                }
                self.knock(vel, pan, true);
                self.wind = (self.wind + 0.25 * vel).min(1.4);
            }
            Hit::Splash { vel, pan } => self.knock(vel * 0.5, pan, false),
            Hit::Bubbles { vel, pan } => {
                let base = 587.3 + 300.0 * self.noise.uniform();
                self.key(
                    1,
                    [base, base * 1.19, base * 1.5, base * 1.78],
                    4,
                    0.36,
                    vel * 0.7,
                    pan,
                );
            }
            Hit::Eat { pan } => {
                let hz = 293.7 * [1.0, 1.19, 1.335, 1.498][(self.noise.uniform() * 3.99) as usize];
                self.key(0, [hz; 4], 1, 0.09, 0.22, pan);
            }
            Hit::Gull { pan } => self.key(1, [1174.7, 1174.7, 880.0, 880.0], 4, 0.3, 0.12, pan),
        }
    }
}

impl Synth for Studio {
    fn prepare(&mut self, rate: f64) {
        let r = rate as f32;
        self.sr = r;
        for (l, s) in self.combs.iter_mut().zip(COMBS) {
            l.size(s, r);
        }
        for (l, s) in self.alls.iter_mut().zip(ALLS) {
            l.size(s, r);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, _rate: f64) {
        self.take();
        let sr = self.sr;
        let dense = get(&self.ears.dense);
        let boil = get(&self.ears.boil);
        let ch = channels.max(1);
        let dt = 1.0 / sr;
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            // the treadles: quicker strokes as the ball tightens, the wind's pressure riding them
            self.pedal = (self.pedal + (0.7 + 0.9 * dense + 0.6 * boil) * dt).fract();
            let stroke = voice::sine(self.pedal);
            let goal = 0.62 + 0.3 * dense + 0.25 * boil;
            self.wind = rest(self.wind + (goal - self.wind) * (1.0 - (-dt / 0.6).exp()));
            let wind = self.wind * (1.0 + 0.04 * stroke);
            for f in self.reeds.iter_mut().filter(|f| f.on) {
                let y = f.tick(&mut self.noise, wind, sr);
                let (a, b) = voice::pan(f.pan);
                l += y * a;
                r += y * b;
            }
            for k in self.knocks.iter_mut().filter(|k| k.on) {
                let y = k.tick(&mut self.noise, sr);
                let (a, b) = voice::pan(k.pan);
                l += y * a;
                r += y * b;
            }
            // the held fifth on the softest stop, opening as the ball tightens
            let he = 0.15 + 0.06 * dense + 0.05 * boil;
            self.held_env = rest(self.held_env + (he - self.held_env) * (1.0 - (-dt / 1.5).exp()));
            let mut held = 0.0;
            for k in 0..3 {
                self.held[k] = (self.held[k] + HELD[k] * dt).fract();
                let x = (voice::sine(self.held[k]) * 2.5).tanh();
                held += self.held_cell[k]
                    .tick(x, 600.0 + 500.0 * dense, 0.6, sr)
                    .low;
            }
            held *= self.held_env * wind * 0.5;
            // the herring: quick high pips, more of them the tighter the ball
            self.pips += (2.0 + 5.0 * dense * dense + 8.0 * boil) / sr;
            if self.pips >= 1.0 {
                self.pips -= 1.0;
                let k = (self.noise.uniform() * 6.99) as usize;
                let pan = self.noise.white() * 0.7;
                let hz = PIPS[k.min(6)];
                self.key(4, [hz * 0.5; 4], 1, 0.05, 0.25 + 0.2 * dense, pan);
            }
            // the bellows' breath, on each stroke of the treadles
            let breath = self
                .wind_f
                .tick(self.pink.tick(self.noise.white()), 520.0, 0.9, sr)
                .low
                * (0.07 + 0.07 * (0.5 + 0.5 * stroke).powi(4));
            l += held + breath;
            r += held * 0.95 + breath;
            // the hall
            let send = self.room.low((l + r) * 0.5, 3500.0, sr);
            let mut wet = 0.0;
            for c in &mut self.combs {
                wet += c.comb(send, 0.78, 0.35);
            }
            for a in &mut self.alls {
                wet = a.allpass(wet);
            }
            l += wet * 0.14;
            r += wet * 0.14;
            voice::put(frame, voice::soft(l * 0.7), voice::soft(r * 0.7));
        }
    }
}

/// A call's run for each orca: four notes rising and turning down (Hz, snapped to the scale as played).
pub fn call(who: u8, k: u32, rise: bool) -> [f32; 4] {
    let base = match who {
        0 => 660.0,
        1 => 587.3,
        2 => 440.0,
        3 => 220.0,
        _ => 520.0,
    };
    let shapes: [[f32; 4]; 4] = [
        [1.0, 1.26, 1.5, 1.12],
        [1.12, 1.5, 1.34, 1.0],
        [0.9, 1.0, 1.34, 1.5],
        [1.0, 1.5, 1.68, 1.26],
    ];
    let s = shapes[(k % 4) as usize];
    if rise {
        s.map(|x| base * x)
    } else {
        [s[3], s[2], s[1], s[0]].map(|x| base * x * 0.84)
    }
}

/// Where on the stereo stage an angle round the ball is heard.
pub fn pan_of(a: f64) -> f32 {
    (a.cos() * 0.8) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_makes_sound_and_never_a_nan() {
        let s = Sound::default();
        let mut syn = s.synth();
        syn.prepare(44_100.0);
        s.hit(Hit::Slap {
            vel: 1.0,
            pan: 0.0,
            big: true,
        });
        s.hit(Hit::Call {
            who: 1,
            pitch: call(1, 0, true),
            dur: 0.5,
            vel: 0.5,
            pan: 0.2,
        });
        s.hear(0.9, 1.0);
        let mut buf = vec![0.0; 2 * 44_100];
        syn.render(&mut buf, 2, 44_100.0);
        assert!(buf.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        assert!(buf.iter().map(|x| x.abs()).fold(0.0, f32::max) > 0.05);
    }
}
