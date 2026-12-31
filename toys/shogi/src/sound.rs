//! The sound: wood, as an Osaka room of the 1840s heard it, and the theatre the prints came from. Every
//! sound is made from the table as it plays (`table::Hit`), from struck modes and filtered noise; nothing
//! is recorded.
//!
//! - The snap of a piece set down (ぱちん): a boxwood piece's own ringing click, and under it the thick
//!   kaya board's body; harder when the move gives check.
//! - A piece lifted off the wood, laid on a stand of dark wood, turned over to promote.
//! - Check: the tsuke, oak clappers beaten on a zelkova board at the stage's front left to point a kabuki
//!   pose (in Kamigata, a junior of the playwrights' room beat them).
//! - A new game: the ki (hyōshigi), oak clappers struck together, as for a curtain: two strokes, then
//!   quickening.
//! - A won game: the futozao shamisen of gidayū, Osaka's chanted drama, a falling phrase with the low
//!   string's buzz (sawari), then the ki to close.

use crate::table::Hit;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, Noise};
use toy_kit::Synth;

const MAX_QUEUE: usize = 32;

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Vec<Hit>>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.0.lock() {
            if q.len() < MAX_QUEUE {
                q.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// One ringing mode: a phasor turned each sample, decaying, panned.
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
    l: f32,
    r: f32,
}

impl Mode {
    fn tick(&mut self) -> (f32, f32) {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        (self.im * self.l, self.im * self.r)
    }
    fn alive(&self) -> bool {
        self.re != 0.0 || self.im != 0.0
    }
}

/// A burst of noise through a resonant band: the impact itself, a scrape.
#[derive(Clone, Copy, Default)]
struct Burst {
    left: u32,
    amp: f32,
    decay: f32,
    /// a two-pole band-pass
    b0: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
    l: f32,
    r: f32,
}

/// A shamisen string: plucked delay line (Karplus and Strong), its low string buzzing on the nut.
struct Pluck {
    line: Vec<f32>,
    len: usize,
    at: usize,
    damp: f32,
    last: f32,
    sawari: f32,
    amp: f32,
    /// samples left before it is let go (silent by then)
    life: u32,
}

impl Pluck {
    fn new() -> Pluck {
        Pluck {
            line: vec![0.0; 4096],
            len: 1,
            at: 0,
            damp: 0.996,
            last: 0.0,
            sawari: 0.0,
            amp: 0.0,
            life: 0,
        }
    }
    fn tick(&mut self) -> f32 {
        if self.amp == 0.0 {
            return 0.0;
        }
        let i = self.at;
        let j = (i + 1) % self.len;
        let mut v = 0.5 * (self.line[i] + self.line[j]) * self.damp;
        // sawari: the string grazing the nut's cavity folds its peaks back, a bright buzz that keeps it alive
        if self.sawari > 0.0 {
            let lim = 0.35;
            if v.abs() > lim {
                v = v.signum() * (lim - (v.abs() - lim) * self.sawari);
            }
        }
        let out = rest(v);
        self.line[i] = out;
        self.at = j;
        self.last = out;
        self.life = self.life.saturating_sub(1);
        if self.life == 0 {
            self.amp = 0.0;
            self.line.iter_mut().take(self.len).for_each(|x| *x = 0.0);
        }
        out
    }
}

/// A sound due later in a pattern (the tsuke's second blow, the ki quickening, a phrase's notes).
#[derive(Clone, Copy)]
enum Later {
    Clack {
        vel: f32,
    },
    Tsuke {
        vel: f32,
    },
    /// one of the tsuke's two clappers meeting the board, a hair after the other
    Blow {
        vel: f32,
    },
    Note {
        hz: f32,
        vel: f32,
        sawari: bool,
    },
    Tap {
        vel: f32,
        pan: f32,
    },
}

const MODES: usize = 96;
const BURSTS: usize = 12;
const LATER: usize = 40;

struct Voice {
    q: Arc<Mutex<Vec<Hit>>>,
    rate: f32,
    modes: [Mode; MODES],
    next_mode: usize,
    bursts: [Burst; BURSTS],
    next_burst: usize,
    strings: [Pluck; 3],
    next_string: usize,
    later: [(u32, Option<Later>); LATER],
    noise: Noise,
    taken: Vec<Hit>,
    /// the small room's two early reflections (a tatami room), a short delay line each side
    room: Vec<f32>,
    room_at: usize,
    /// the room's tail after them: four damped combs (Schroeder's), made here at the largest rate's size
    combs: [Comb; 4],
}

/// A damped feedback comb: one of the room's tails.
struct Comb {
    line: Vec<f32>,
    at: usize,
    low: f32,
}

impl Comb {
    fn new() -> Comb {
        Comb {
            line: vec![0.0; 4800],
            at: 0,
            low: 0.0,
        }
    }
    fn tick(&mut self, x: f32, len: usize, fb: f32) -> f32 {
        let len = len.clamp(1, self.line.len());
        let i = self.at % len;
        let y = self.line[i];
        // the walls take the highs a little more each time round
        self.low = rest(y + 0.35 * (self.low - y));
        self.line[i] = rest(x + self.low * fb);
        self.at = (i + 1) % len;
        y
    }
}

impl Voice {
    fn new(q: Arc<Mutex<Vec<Hit>>>) -> Voice {
        Voice {
            q,
            rate: 48_000.0,
            modes: [Mode::default(); MODES],
            next_mode: 0,
            bursts: [Burst::default(); BURSTS],
            next_burst: 0,
            strings: [Pluck::new(), Pluck::new(), Pluck::new()],
            next_string: 0,
            later: [(0, None); LATER],
            noise: Noise::new(0x5A17),
            taken: Vec::with_capacity(MAX_QUEUE),
            room: vec![0.0; 8192],
            room_at: 0,
            combs: [Comb::new(), Comb::new(), Comb::new(), Comb::new()],
        }
    }

    fn mode(&mut self, hz: f32, amp: f32, tau: f32, p: f32) {
        if hz >= self.rate * 0.45 {
            return;
        }
        let w = TAU * hz / self.rate;
        let (l, r) = pan(p);
        let phase = self.noise.uniform() * TAU;
        self.modes[self.next_mode] = Mode {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * self.rate)).exp(),
            l,
            r,
        };
        self.next_mode = (self.next_mode + 1) % MODES;
    }

    fn burst(&mut self, hz: f32, q: f32, amp: f32, secs: f32, tau: f32, p: f32) {
        let w = TAU * (hz / self.rate).min(0.45);
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        let (l, r) = pan(p);
        self.bursts[self.next_burst] = Burst {
            left: (secs * self.rate) as u32,
            amp,
            decay: (-1.0 / (tau * self.rate)).exp(),
            b0: al / a0,
            a1: -2.0 * w.cos() / a0,
            a2: (1.0 - al) / a0,
            z1: 0.0,
            z2: 0.0,
            l,
            r,
        };
        self.next_burst = (self.next_burst + 1) % BURSTS;
    }

    fn later(&mut self, secs: f32, what: Later) {
        let n = (secs * self.rate) as u32;
        if let Some(slot) = self.later.iter_mut().find(|s| s.1.is_none()) {
            *slot = (n, Some(what));
        }
    }

    /// A boxwood piece meeting kaya: its own high ringing click and the board's body.
    fn snap(&mut self, hard: f32, p: f32) {
        let v = 0.25 + 0.75 * hard;
        // heard across a quiet room: the snap is the toy's loudest everyday sound
        let g = 1.8;
        self.burst(3_400.0, 1.2, 0.9 * v * g, 0.0025, 0.0009, p);
        for (hz, a, tau) in [
            (2_870.0, 0.16, 0.010),
            (4_310.0, 0.12, 0.007),
            (5_980.0, 0.07, 0.005),
        ] {
            let j = 1.0 + 0.03 * self.noise.white();
            self.mode(hz * j, a * v * g, tau, p);
        }
        // the thick board (about six centimetres of kaya) under it
        for (hz, a, tau) in [
            (182.0, 0.20, 0.050),
            (411.0, 0.16, 0.035),
            (733.0, 0.11, 0.026),
            (1_160.0, 0.07, 0.018),
            (1_690.0, 0.05, 0.012),
        ] {
            self.mode(hz, a * v * v * g, tau, p * 0.6);
        }
    }

    fn tap(&mut self, vel: f32, p: f32) {
        self.burst(4_200.0, 1.5, 0.35 * vel, 0.0015, 0.0006, p);
        for (hz, a, tau) in [(2_650.0, 0.08, 0.008), (3_900.0, 0.05, 0.005)] {
            self.mode(hz, a * vel, tau, p);
        }
    }

    /// Oak on oak: a ki's clack, bright and ringing a moment.
    fn clack(&mut self, vel: f32) {
        self.burst(2_600.0, 0.9, 0.9 * vel, 0.002, 0.0008, 0.0);
        for (hz, a, tau) in [
            (1_870.0, 0.22, 0.085),
            (2_950.0, 0.16, 0.06),
            (4_420.0, 0.09, 0.04),
            (6_100.0, 0.05, 0.025),
        ] {
            let j = 1.0 + 0.015 * self.noise.white();
            self.mode(hz * j, a * vel, tau, 0.0);
        }
    }

    /// The tsuke: two oak clappers beaten flat on a zelkova board on the stage floor. They never land
    /// together: the second follows by a hair (the "ba-tan" in one blow), and wood is never struck the same
    /// twice, so every blow's modes are found afresh.
    fn tsuke(&mut self, vel: f32) {
        self.blow(vel * 0.75);
        let flam = 0.011 + 0.006 * self.noise.uniform();
        self.later(flam, Later::Blow { vel });
    }

    fn blow(&mut self, vel: f32) {
        let p = -0.2 + 0.06 * self.noise.white();
        // the crack of the faces meeting, and the air pushed out between them
        self.burst(3_600.0, 0.5, 0.75 * vel, 0.0012, 0.0005, p);
        self.burst(1_250.0, 0.9, 0.45 * vel, 0.007, 0.0022, p);
        // the board: a thick plank (a free-free beam's modes, 1 : 2.76 : 5.40 : 8.93, and its width's)
        let f0 = 236.0 * (1.0 + 0.05 * self.noise.white());
        for (ratio, a, tau) in [
            (1.0, 0.2, 0.045),
            (1.63, 0.08, 0.03),
            (2.76, 0.14, 0.024),
            (3.9, 0.06, 0.016),
            (5.4, 0.08, 0.012),
            (8.93, 0.04, 0.007),
        ] {
            let j = 1.0 + 0.02 * self.noise.white();
            let g = 0.7 + 0.6 * self.noise.uniform();
            self.mode(f0 * ratio * j, a * vel * g, tau, p);
        }
        // the clapper itself, a short bar of oak
        let c0 = 1_180.0 * (1.0 + 0.04 * self.noise.white());
        for (ratio, a, tau) in [(1.0, 0.12, 0.022), (2.76, 0.07, 0.012), (5.4, 0.035, 0.007)] {
            self.mode(c0 * ratio, a * vel, tau, p);
        }
        // the stage's floor under the board
        let floor = 92.0 * (1.0 + 0.03 * self.noise.white());
        self.mode(floor, 0.18 * vel, 0.05, p * 0.5);
    }

    /// The tsuke for a mie (battari): blows quickening, then the two hardest together, when the pose is
    /// struck.
    fn battari(&mut self) {
        for (at, vel) in [(0.0, 0.5), (0.2, 0.55), (0.35, 0.6), (0.46, 0.66)] {
            self.later(at, Later::Tsuke { vel });
        }
        self.later(0.58, Later::Tsuke { vel: 0.85 });
        self.later(0.64, Later::Tsuke { vel: 0.9 });
    }

    fn note(&mut self, hz: f32, vel: f32, sawari: bool) {
        let rate = self.rate;
        let len = ((rate / hz.max(40.0)) as usize).clamp(2, 4095);
        // the bachi: a hard plectrum, so a bright, ragged start; and its blow on the skin
        let mut lp = 0.0;
        let s = &mut self.strings[self.next_string];
        s.len = len;
        s.at = 0;
        s.damp = 0.9965;
        s.sawari = if sawari { 0.6 } else { 0.0 };
        s.amp = 1.0;
        s.life = (rate * 3.5) as u32;
        for k in 0..len {
            let w = self.noise.white();
            lp += 0.6 * (w - lp);
            s.line[k] = lp * vel * 0.5;
        }
        self.next_string = (self.next_string + 1) % self.strings.len();
        self.burst(900.0, 0.8, 0.45 * vel, 0.004, 0.0015, 0.1);
        self.mode(220.0, 0.08 * vel, 0.03, 0.1);
    }

    fn take(&mut self, h: Hit) {
        match h {
            Hit::Set { hard, pan } => self.snap(hard, pan),
            Hit::Lift { pan } => self.burst(2_200.0, 1.0, 0.06, 0.05, 0.02, pan),
            Hit::Stand { pan } => {
                self.tap(0.8, -pan);
                for (hz, a, tau) in [(640.0, 0.06, 0.02), (1_330.0, 0.05, 0.014)] {
                    self.mode(hz, a, tau, -pan);
                }
            }
            Hit::Flip { pan } => {
                self.tap(0.7, pan);
                self.later(0.05, Later::Tap { vel: 0.9, pan });
            }
            Hit::Check => {
                // bata-tan: a lighter blow, then the full one
                self.tsuke(0.5);
                self.later(0.1, Later::Tsuke { vel: 1.0 });
            }
            Hit::Begin => {
                self.clack(0.9);
                self.later(0.55, Later::Clack { vel: 0.9 });
                // then quickening, softer (kizami)
                let mut at = 1.3;
                let mut gap = 0.32;
                for k in 0..9 {
                    self.later(
                        at,
                        Later::Clack {
                            vel: 0.45 + 0.03 * k as f32,
                        },
                    );
                    at += gap;
                    gap *= 0.8;
                }
            }
            Hit::Won { .. } => {
                // the mie's tsuke, then honchōshi on a low futozao: B, E, B; a falling phrase to the
                // buzzing open low string, and the ki
                self.battari();
                let phrase = [
                    (0.95, 246.9, 0.9, false),
                    (1.25, 220.0, 0.7, false),
                    (1.5, 185.0, 0.75, false),
                    (1.75, 164.8, 0.8, false),
                    (2.25, 123.5, 1.0, true),
                ];
                for (at, hz, vel, sawari) in phrase {
                    self.later(at, Later::Note { hz, vel, sawari });
                }
                self.later(3.4, Later::Clack { vel: 0.8 });
                self.later(3.85, Later::Clack { vel: 0.8 });
            }
            Hit::Drawn => {
                self.note(123.5, 0.6, true);
                self.later(1.2, Later::Clack { vel: 0.6 });
            }
            Hit::Back { pan } => {
                self.burst(1_800.0, 0.9, 0.05, 0.12, 0.05, pan);
                self.later(0.2, Later::Tap { vel: 0.5, pan });
            }
        }
    }

    fn due(&mut self, n: u32) {
        for i in 0..LATER {
            let (left, what) = self.later[i];
            let Some(w) = what else { continue };
            if left > n {
                self.later[i].0 = left - n;
                continue;
            }
            self.later[i] = (0, None);
            match w {
                Later::Clack { vel } => self.clack(vel),
                Later::Tsuke { vel } => self.tsuke(vel),
                Later::Blow { vel } => self.blow(vel),
                Later::Note { hz, vel, sawari } => self.note(hz, vel, sawari),
                Later::Tap { vel, pan } => self.tap(vel, pan),
            }
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = (rate as f32).max(8_000.0);
        self.modes = [Mode::default(); MODES];
        self.bursts = [Burst::default(); BURSTS];
        for s in &mut self.strings {
            s.amp = 0.0;
            s.line.iter_mut().for_each(|x| *x = 0.0);
        }
        self.room.iter_mut().for_each(|x| *x = 0.0);
        for c in &mut self.combs {
            c.line.iter_mut().for_each(|x| *x = 0.0);
            c.low = 0.0;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 1.0 {
            self.rate = rate as f32;
        }
        if let Ok(mut q) = self.q.try_lock() {
            self.taken.extend(q.drain(..));
        }
        while let Some(h) = self.taken.pop() {
            self.take(h);
        }
        let ch = channels.max(1);
        let frames = out.len() / ch;
        // patterns run a block at a time: due sounds start at the block's head (a few ms early at worst)
        self.due(frames as u32);
        let d1 = ((0.007 * self.rate) as usize).min(self.room.len() - 1);
        let d2 = ((0.013 * self.rate) as usize).min(self.room.len() - 1);
        let room_len = self.room.len();
        // the combs' lengths, 29 to 43 ms, prime to one another in samples
        let ms = self.rate / 1000.0;
        let lens = [29.7f32, 37.1, 41.1, 43.7].map(|d| (d * ms) as usize);
        for f in 0..frames {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for m in self.modes.iter_mut().filter(|m| m.alive()) {
                let (a, b) = m.tick();
                l += a;
                r += b;
            }
            for b in self.bursts.iter_mut().filter(|b| b.left > 0) {
                let x = self.noise.white() * b.amp;
                let y = b.b0 * x - b.a1 * b.z1 - b.a2 * b.z2;
                b.z2 = rest(b.z1);
                b.z1 = rest(y);
                // the band-pass's zero at DC: y minus the input two back is folded into its gain
                l += y * b.l;
                r += y * b.r;
                b.amp = rest(b.amp * b.decay);
                b.left -= 1;
            }
            let mut s = 0.0;
            for st in self.strings.iter_mut() {
                s += st.tick();
            }
            l += s * 0.8;
            r += s * 0.8;
            // the room: two early reflections off the walls, a little duller
            let mono = (l + r) * 0.5;
            let at = self.room_at;
            let e1 = self.room[(at + room_len - d1) % room_len];
            let e2 = self.room[(at + room_len - d2) % room_len];
            self.room[at] = mono;
            self.room_at = (at + 1) % room_len;
            l += 0.22 * e1 + 0.12 * e2;
            r += 0.12 * e1 + 0.22 * e2;
            // and its tail: wood and paper walls, a short one
            let send = mono * 0.09;
            let mut tail = [0.0f32; 4];
            for (k, c) in self.combs.iter_mut().enumerate() {
                tail[k] = c.tick(send, lens[k], 0.72);
            }
            l += tail[0] + tail[2] - 0.5 * tail[1];
            r += tail[1] + tail[3] - 0.5 * tail[2];
            let (l, r) = (soft(l), soft(r));
            let frame = &mut out[f * ch..(f + 1) * ch];
            if ch == 1 {
                frame[0] = (l + r) * 0.5;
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

/// A gentle limit, so a pile of snaps never clips.
fn soft(x: f32) -> f32 {
    let x = x * 1.9;
    x / (1.0 + x.abs() * 0.6)
}
