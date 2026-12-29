//! The sound: two nyunga nyunga mbira, each a board of fifteen modelled keys (`lamella.rs`) in a deze, the
//! big calabash it is played in, with bottle tops wired to its board and rim. A key's ring drives the board
//! (three broad wooden resonances), the board drives the gourd's air (a Helmholtz resonance a little under
//! the lowest key, which is why a deze makes the low keys bloom), and the board's motion throws the tops
//! (the buzz). Then a small mud-brick room. Nothing is recorded.
//!
//! Timing: the sim sends each pluck with the sim time it belongs to: a touch's own time (it plays in the next
//! block, at once), or a pulse of the cycle a little ahead, which the synth plays at its exact sample by
//! counting samples against the sim's clock, so the parts keep time however the frames jitter.

use crate::hosho::Hosho;
use crate::lamella::{Cap, Key};
use crate::music;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, settled, soft, Noise, OnePole};
use toy_kit::Synth;

/// `Pluck::k` for a knock on the board or gourd (instrument `m`), and for a shake of hosho `m`.
pub const KNOCK: u8 = 15;
pub const SHAKE: u8 = 16;

/// A key plucked: on instrument `m`, key `k` (or a knock, or a shake), how hard, at sim time `at`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pluck {
    pub m: u8,
    pub k: u8,
    pub vel: f32,
    pub at: f64,
}

/// The most plucks queued for the audio thread (a storm of ten fingers can't queue forever).
const MAX_QUEUED: usize = 96;

#[derive(Default)]
struct Shared {
    plucks: Vec<Pluck>,
    now: f64,
    /// the switches: the tops buzz, the gourd holds the board
    caps: bool,
    gourd: bool,
    /// a finger resting on a key, per instrument (bit k), damping it
    held: [u16; 2],
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Mutex::new(Shared {
            plucks: Vec::with_capacity(MAX_QUEUED),
            caps: true,
            gourd: true,
            ..Default::default()
        })))
    }
}

impl Sound {
    pub fn pluck(&self, p: Pluck) {
        if let Ok(mut s) = self.0.lock() {
            if s.plucks.len() < MAX_QUEUED {
                s.plucks.push(p);
            }
        }
    }
    /// The sim's clock, each frame, and the switches.
    pub fn tell(&self, now: f64, caps: bool, gourd: bool, held: [u16; 2]) {
        if let Ok(mut s) = self.0.lock() {
            s.now = now;
            s.caps = caps;
            s.gourd = gourd;
            s.held = held;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone(), 48_000.0))
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    /// A band-pass of peak gain 1.
    fn band(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(rate * 0.45) / rate;
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * w.cos() / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        // transposed direct form II
        let y = self.b[0] * x + self.z[0];
        self.z[0] = rest(settled(self.b[1] * x - self.a[0] * y + self.z[1]));
        self.z[1] = rest(settled(self.b[2] * x - self.a[1] * y));
        y
    }
}

/// The tops on one instrument: two on the board's plate, four on the gourd's rim.
const CAPS: usize = 6;

/// One instrument: its keys, its board, its gourd, its tops.
struct Mbira {
    keys: [Key; 15],
    board: [Biquad; 3],
    helm: Biquad,
    caps: [Cap; CAPS],
    /// the board's position and last velocity (for the tops)
    xb: f32,
    vb: f32,
    low: OnePole,
    pan: f32,
    /// a knuckle's knock on the wood or the gourd: its fall and its thump's phase
    knock: f32,
    thump: f32,
}

impl Mbira {
    fn new(m: usize, rate: f32) -> Mbira {
        let mut b = Mbira {
            keys: [Key::default(); 15],
            board: [Biquad::default(); 3],
            helm: Biquad::default(),
            caps: [Cap::default(); CAPS],
            xb: 0.0,
            vb: 0.0,
            low: OnePole::default(),
            knock: 0.0,
            thump: 0.0,
            pan: if m == 0 { -0.22 } else { 0.22 },
        };
        b.tune(m, rate);
        b
    }

    fn tune(&mut self, m: usize, rate: f32) {
        for (k, key) in self.keys.iter_mut().enumerate() {
            let spread = 0.012 * ((k * 7 + m * 3) as f32).sin();
            key.tune(music::freq(m, k) as f32, spread, rate);
        }
        // a hardwood board some 14 cm by 12: its first broad resonances (ours, not measured)
        let mf = 1.0 + 0.04 * m as f32;
        self.board = [
            Biquad::band(380.0 * mf, 2.5, rate),
            Biquad::band(1150.0 * mf, 3.0, rate),
            Biquad::band(2700.0 * mf, 2.0, rate),
        ];
        // a deze of some 30 cm across with a hand-wide mouth: its air rings near 150 Hz
        self.helm = Biquad::band(148.0 * mf, 5.0, rate);
        for (i, c) in self.caps.iter_mut().enumerate() {
            c.tune(i + m * CAPS, rate);
        }
    }

    /// One sample of the instrument (mono), with the switches.
    #[inline]
    fn tick(&mut self, noise: &mut Noise, rate: f32, caps: bool, gourd: bool) -> f32 {
        let mut s = 0.0;
        for k in &mut self.keys {
            s += k.tick(noise, rate);
        }
        if self.knock > 1e-4 {
            // a knock: a short low thump of the wood and the gourd's air, and a click of the knuckle
            self.thump = (self.thump + 95.0 / rate).fract();
            s += self.knock * (0.5 * (TAU * self.thump).sin() + 0.25 * noise.white());
            self.knock *= (-1.0 / (0.012 * rate)).exp();
        } else {
            self.knock = 0.0;
        }
        let wood = 0.55 * s
            + 0.9 * self.board[0].tick(s)
            + 0.7 * self.board[1].tick(s)
            + 0.45 * self.board[2].tick(s);
        let mut out = wood;
        if gourd {
            out = 0.8 * wood + 2.2 * self.helm.tick(s);
        } else {
            // held in the hands alone, the board radiates thinly
            out *= 0.6;
        }
        // the board moves with the keys' drive, the heavy board only with their low notes; the tops ride it
        let vb = self.low.low(s, 500.0, rate);
        let ab = (vb - self.vb) * rate;
        self.xb = rest(self.xb * 0.9995 + vb / rate);
        self.vb = vb;
        if caps {
            let mut buzz = 0.0;
            for (i, c) in self.caps.iter_mut().enumerate() {
                // the rim's tops ride the gourd, which moves less than the board
                let k = if i < 2 { 1.0 } else { 0.6 };
                buzz += c.tick(self.xb * k, vb * k, ab * k, rate);
            }
            out += 0.02 * buzz;
        }
        out
    }
}

/// A small room's reverberation (Schroeder's: four combs into two all-passes).
struct Room {
    combs: [(Vec<f32>, usize, f32); 4],
    alls: [(Vec<f32>, usize); 2],
}

impl Room {
    fn new(rate: f32) -> Room {
        let s = rate / 44_100.0;
        let comb = |n: f32, fb: f32| (vec![0.0; ((n * s) as usize).max(1)], 0, fb);
        let all = |n: f32| (vec![0.0; ((n * s) as usize).max(1)], 0);
        Room {
            combs: [
                comb(1116.0, 0.74),
                comb(1277.0, 0.72),
                comb(1422.0, 0.7),
                comb(1617.0, 0.68),
            ],
            alls: [all(556.0), all(341.0)],
        }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for (buf, i, fb) in &mut self.combs {
            let d = buf[*i];
            buf[*i] = rest(settled(x + d * *fb));
            *i = (*i + 1) % buf.len();
            y += d;
        }
        y *= 0.25;
        for (buf, i) in &mut self.alls {
            let d = buf[*i];
            let v = rest(settled(y + d * 0.5));
            buf[*i] = v;
            *i = (*i + 1) % buf.len();
            y = d - 0.5 * v;
        }
        y
    }
}

/// The audio thread's side.
pub struct Voice {
    shared: Arc<Mutex<Shared>>,
    rate: f32,
    mbira: [Mbira; 2],
    hosho: [Hosho; 2],
    room: Room,
    noise: Noise,
    queue: [Pluck; MAX_QUEUED],
    queued: usize,
    /// the audio clock (seconds of samples played) and the sim's clock less it
    clock: f64,
    offset: Option<f64>,
    caps: bool,
    gourd: bool,
    held: [u16; 2],
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, rate: f32) -> Voice {
        Voice {
            shared,
            rate,
            mbira: [Mbira::new(0, rate), Mbira::new(1, rate)],
            hosho: [Hosho::new(0, rate), Hosho::new(1, rate)],
            room: Room::new(rate),
            noise: Noise::new(0x6b1a),
            queue: [Pluck::default(); MAX_QUEUED],
            queued: 0,
            clock: 0.0,
            offset: None,
            caps: true,
            gourd: true,
            held: [0; 2],
        }
    }

    /// Takes what the sim sent, and lines its clock up with the samples.
    fn take(&mut self) {
        let Ok(mut s) = self.shared.lock() else {
            return;
        };
        let now = s.now;
        for p in s.plucks.drain(..) {
            // (one sent for a time far ahead of the sim's clock would sit in the queue for good)
            if self.queued < MAX_QUEUED && p.at < now + 1.0 {
                self.queue[self.queued] = p;
                self.queued += 1;
            }
        }
        self.caps = s.caps;
        self.gourd = s.gourd;
        self.held = s.held;
        drop(s);
        let seen = now - self.clock;
        self.offset = Some(match self.offset {
            // a jump (a pause, a restore) is taken at once; frame jitter is smoothed away
            Some(o) if (seen - o).abs() < 0.25 => o + 0.03 * (seen - o),
            _ => seen,
        });
    }

    fn start(&mut self, p: Pluck) {
        let i = (p.m as usize).min(1);
        match p.k {
            KNOCK => {
                self.mbira[i].knock = (self.mbira[i].knock + 0.35 * p.vel).min(0.6);
                return;
            }
            SHAKE => {
                self.hosho[i].shake(p.vel);
                return;
            }
            _ => {}
        }
        let m = &mut self.mbira[i];
        // the newest note leads: the others on that instrument give way a little
        for (k, key) in m.keys.iter_mut().enumerate() {
            if k != p.k as usize {
                key.damp(0.9);
            }
        }
        if let Some(key) = m.keys.get_mut(p.k as usize) {
            key.pluck(p.vel);
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let r = rate as f32;
        if (r - self.rate).abs() > 0.5 {
            self.rate = r;
            for (m, b) in self.mbira.iter_mut().enumerate() {
                b.tune(m, r);
            }
            self.room = Room::new(r);
            self.hosho = [Hosho::new(0, r), Hosho::new(1, r)];
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 {
            // (a rate nobody told us of: keep playing at the rate we were built for rather than allocate here)
        }
        let rate_f = self.rate;
        self.take();
        let ch = channels.max(1);
        let n = out.len() / ch;
        let off = self.offset.unwrap_or(0.0);
        let start = self.clock;
        for (i, frame) in out.chunks_mut(ch).enumerate() {
            let t = start + i as f64 / rate;
            // the plucks due by this sample (a touch's are already past: they play at once)
            let mut j = 0;
            while j < self.queued {
                if self.queue[j].at - off <= t {
                    let p = self.queue[j];
                    self.queued -= 1;
                    self.queue[j] = self.queue[self.queued];
                    self.start(p);
                } else {
                    j += 1;
                }
            }
            if i % 64 == 0 {
                for (m, b) in self.mbira.iter_mut().enumerate() {
                    let h = self.held[m];
                    if h != 0 {
                        for (k, key) in b.keys.iter_mut().enumerate() {
                            if h & (1 << k) != 0 {
                                key.damp(0.985);
                            }
                        }
                    }
                }
            }
            let (mut l, mut r) = (0.0, 0.0);
            let mut dry = 0.0;
            for b in &mut self.mbira {
                let s = b.tick(&mut self.noise, rate_f, self.caps, self.gourd);
                let (gl, gr) = pan(b.pan);
                l += s * gl;
                r += s * gr;
                dry += s;
            }
            for (i, h) in self.hosho.iter_mut().enumerate() {
                let x = h.tick(&mut self.noise);
                let (gl, gr) = pan(if i == 0 { -0.45 } else { 0.45 });
                l += x * gl;
                r += x * gr;
                dry += x;
            }
            let wet = self.room.tick(dry) * 0.22;
            let l = soft(0.75 * (l + wet));
            let r = soft(0.75 * (r + wet * 0.92));
            put(frame, l, r);
        }
        self.clock = start + n as f64 / rate;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Renders `secs` of one pluck of key `k` (Maraire's number), caps on or off; gives (rms, rms of the
    /// last half second).
    fn one(k: u8, caps: bool, secs: f64) -> (f32, f32) {
        let s = Sound::default();
        s.tell(0.0, caps, true, [0; 2]);
        s.pluck(Pluck {
            m: 0,
            k: k - 1,
            vel: 0.85,
            at: 0.0,
        });
        let mut v = s.synth();
        let mut buf = vec![0.0f32; 512 * 2];
        let (mut all, mut late, mut n, mut nl) = (0.0f64, 0.0f64, 0usize, 0usize);
        let blocks = (secs * 48_000.0 / 512.0) as usize;
        for b in 0..blocks {
            v.render(&mut buf, 2, 48_000.0);
            for x in &buf {
                all += (*x as f64).powi(2);
                n += 1;
                if b > blocks - 47 {
                    late += (*x as f64).powi(2);
                    nl += 1;
                }
            }
        }
        (
            (all / n as f64).sqrt() as f32,
            (late / nl.max(1) as f64).sqrt() as f32,
        )
    }

    #[test]
    fn a_pluck_dies_away_and_the_caps_add_only_a_little() {
        for k in [9u8, 5, 8] {
            let (on, on_late) = one(k, true, 4.0);
            let (off, off_late) = one(k, false, 4.0);
            println!("key {k}: rms {on:.4} (caps off {off:.4}); last half second {on_late:.5} / {off_late:.5}");
            assert!(on < off * 1.6, "the buzz is louder than the key");
            assert!(on_late < on * 0.5);
        }
    }
}
