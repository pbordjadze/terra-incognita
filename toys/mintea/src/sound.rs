//! The sound: the pour itself, then the guembri. The stream's splash is noise, and the glass sings it
//! back at the note of the air standing over the tea, a pipe closed at one end (c / 4(L + 0.62 r)):
//! the fuller the glass, the shorter the air and the higher it sings, as any glass being filled does
//! (SOURCES.md). The air drawn down rises as tiny bubbles, each a short rising chirp; beads of a broken
//! stream patter; drops that miss ring the brass tray. A glass served is answered on the guembri,
//! plucked low with the rattle of its sersara's rings, a phrase as long as its head is good, and the
//! krakebs clack as it is set at its place. While the host pours his own, the guembri keeps a slow
//! ground. While a glass waits, the hot pot's lid ticks now and then as the steam lifts it. Its tuning
//! is drawn, not measured (the sources give none).

use std::sync::Arc;
use toy_kit::voice::{pan, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Strike, Svf};
use toy_kit::Synth;

/// What the sound hears from the pour.
#[derive(Default)]
pub struct Ears {
    /// ml/s pouring, the speed it strikes at (m/s), the fraction landing in the glass, beads (0 whole .. 1)
    pub flow: Ear,
    pub hits: Ear,
    pub inside: Ear,
    pub beads: Ear,
    /// the air standing over the tea (cm), and the glass's mouth (cm)
    pub air: Ear,
    /// foam being made (ml/s)
    pub foaming: Ear,
    /// 1 while the host pours his own (the guembri's ground); 1 while a glass waits (the pot's lid)
    pub host: Ear,
    pub waiting: Ear,
    /// counters: drops thrown, glasses served (and the last one's goodness, 0..1), glasses kept,
    /// a pot taken by a player, a stream started
    pub drops: Ear,
    pub served: Ear,
    pub goodness: Ear,
    pub kept: Ear,
    pub claimed: Ear,
    pub started: Ear,
}

/// The guembri's notes (Hz): its low strings and a pentatonic over them, drawn.
const NOTES: [f32; 6] = [55.0, 73.4, 82.4, 98.0, 110.0, 130.8];
const LINE: usize = 3600;
const BUBBLES: usize = 8;
/// The speed of sound (cm/s), and the end correction of an open mouth (of its radius).
const C: f32 = 34_300.0;
const END: f32 = 0.62;

struct String1 {
    line: [f32; LINE],
    n: usize,
    i: usize,
    lp: f32,
}

impl String1 {
    fn new() -> String1 {
        String1 {
            line: [0.0; LINE],
            n: 400,
            i: 0,
            lp: 0.0,
        }
    }
    /// Plucked with the knuckle: a dull burst of noise into the line.
    fn pluck(&mut self, hz: f32, sr: f32, amp: f32, noise: &mut Noise) {
        self.n = ((sr / hz.max(20.0)) as usize).clamp(16, LINE - 1);
        self.i = 0;
        let mut prev = 0.0;
        for k in 0..self.n {
            prev = prev * 0.6 + noise.white() * amp * 0.4;
            self.line[k] = prev;
        }
    }
    fn tick(&mut self) -> f32 {
        let n = self.n.max(2);
        let a = self.line[self.i % n];
        let b = self.line[(self.i + 1) % n];
        // goat gut: a soft string, its brightness gone in a moment
        self.lp = settled(rest(self.lp * 0.3 + (a * 0.5 + b * 0.5) * 0.7));
        self.line[self.i % n] = settled(rest(self.lp * 0.993));
        self.i = (self.i + 1) % n;
        a
    }
}

#[derive(Clone, Copy, Default)]
struct Bubble {
    hz: f32,
    ph: f32,
    env: Strike,
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    string: Box<String1>,
    rattle: Svf,
    body: Strike,
    body_ph: f32,
    /// the glass's two resonances (the closed pipe's first and third), the splash's colour
    pipe: [Svf; 2],
    splash: OnePole,
    bubbles: [Bubble; BUBBLES],
    next_bubble: usize,
    /// the tray's brass and the glass's ring: partials struck
    brass: [(f32, f32, Strike); 3],
    clink: [(f32, f32, Strike); 3],
    clack: Strike,
    clack_f: Svf,
    clacks: [f32; 3],
    /// the phrase in progress: when each note is due (s), its note
    due: [f32; 8],
    note: [usize; 8],
    ground_clock: f32,
    ground_step: u32,
    /// the lid: seconds to its next tick (and the drop back after it), its tap and colour
    lid_due: [f32; 2],
    lid: Strike,
    lid_f: Svf,
    seen: [f32; 5],
    lv: [Glide; 6],
    out_hp: OnePole,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let seen = [
            ears.drops.get(),
            ears.served.get(),
            ears.kept.get(),
            ears.claimed.get(),
            ears.started.get(),
        ];
        Sound {
            ears,
            noise: Noise::new(0x7ea),
            string: Box::new(String1::new()),
            rattle: Svf::default(),
            body: Strike::default(),
            body_ph: 0.0,
            pipe: [Svf::default(); 2],
            splash: OnePole::default(),
            bubbles: [Bubble::default(); BUBBLES],
            next_bubble: 0,
            brass: [
                (1870.0, 0.0, Strike::default()),
                (3410.0, 0.0, Strike::default()),
                (5120.0, 0.0, Strike::default()),
            ],
            clink: [
                (3150.0, 0.0, Strike::default()),
                (4930.0, 0.0, Strike::default()),
                (7240.0, 0.0, Strike::default()),
            ],
            clack: Strike::default(),
            clack_f: Svf::default(),
            clacks: [f32::INFINITY; 3],
            due: [f32::INFINITY; 8],
            note: [0; 8],
            ground_clock: 0.0,
            ground_step: 0,
            lid_due: [0.8, f32::INFINITY],
            lid: Strike::default(),
            lid_f: Svf::default(),
            seen,
            lv: [Glide::default(); 6],
            out_hp: OnePole::default(),
        }
    }

    fn pluck(&mut self, note: usize, amp: f32, sr: f32) {
        let hz = NOTES[note % NOTES.len()];
        self.string.pluck(hz, sr, amp, &mut self.noise);
        self.body.start(0.001, 0.18);
    }

    /// A phrase of `n` notes, falling to the low string, on the guembri's long-short swing.
    fn phrase(&mut self, n: usize) {
        let n = n.clamp(1, 8);
        let beat = 0.2;
        let mut t = 0.0;
        for k in 0..8 {
            if k < n {
                self.due[k] = t;
                self.note[k] = if k + 1 == n {
                    0
                } else {
                    [4, 3, 5, 3, 2, 1, 3][k % 7]
                };
                t += if k % 2 == 0 { beat * 1.33 } else { beat * 0.67 };
            } else {
                self.due[k] = f32::INFINITY;
            }
        }
    }

    fn events(&mut self) {
        let e = &self.ears;
        let now = [
            e.drops.get(),
            e.served.get(),
            e.kept.get(),
            e.claimed.get(),
            e.started.get(),
        ];
        if now[0] != self.seen[0] {
            // a drop on the tray: the brass rings, a little differently each time
            let k = 0.9 + 0.2 * self.noise.uniform();
            for (i, p) in self.brass.iter_mut().enumerate() {
                p.0 = [1870.0, 3410.0, 5120.0][i] * k;
                p.2.start(0.0005, 0.25 + 0.2 / (i + 1) as f32);
            }
        }
        if now[1] != self.seen[1] {
            let good = e.goodness.get().clamp(0.0, 1.0);
            self.phrase(2 + (good * 6.0).round() as usize);
        }
        if now[2] != self.seen[2] {
            for (i, p) in self.clink.iter_mut().enumerate() {
                p.2.start(0.0005, 0.5 - 0.1 * i as f32);
            }
            // the krakebs: ta-ka-ta
            self.clacks = [0.0, 0.11, 0.2];
        }
        if now[3] != self.seen[3] {
            // the pot taken: the low string at once
            self.due[0] = 0.0;
            self.note[0] = 1;
            for k in 1..8 {
                self.due[k] = f32::INFINITY;
            }
        }
        if now[4] != self.seen[4] {
            for (i, p) in self.clink.iter_mut().enumerate() {
                p.2.start(0.0005, 0.15 - 0.03 * i as f32);
            }
        }
        self.seen = now;
    }

    /// The host's ground: the low string on the beat, an answer on the off-beat, slow.
    fn ground(&mut self, sr: f32, on: bool) {
        if !on {
            self.ground_clock = 0.0;
            return;
        }
        self.ground_clock += 1.0 / sr;
        let step = 0.36;
        if self.ground_clock >= step {
            self.ground_clock -= step;
            self.ground_step = self.ground_step.wrapping_add(1);
            let s = self.ground_step % 8;
            let free = self.due.iter().all(|d| !d.is_finite());
            if free && matches!(s, 0 | 3 | 5) {
                self.pluck(if s == 0 { 0 } else { 1 + (s as usize % 3) }, 0.35, sr);
            }
        }
    }
}

impl Sound {
    /// The pot's lid while a glass waits: lifted by the steam and dropped back, a light tick-tick of
    /// metal now and then.
    fn lid(&mut self, sr: f32, on: bool) -> f32 {
        if !on {
            self.lid_due = [0.8, f32::INFINITY];
        } else {
            for k in 0..2 {
                self.lid_due[k] -= 1.0 / sr;
                if self.lid_due[k] <= 0.0 {
                    self.lid.start(0.0002, if k == 0 { 0.03 } else { 0.05 });
                    if k == 0 {
                        self.lid_due = [
                            1.3 + 1.1 * self.noise.uniform(),
                            0.07 + 0.04 * self.noise.uniform(),
                        ];
                    } else {
                        self.lid_due[1] = f32::INFINITY;
                    }
                }
            }
        }
        if !self.lid.sounding() {
            return 0.0;
        }
        let env = self.lid.tick(sr);
        self.lid_f.tick(self.noise.white(), 5200.0, 0.12, sr).band * env
    }

    /// Bubbles: chirps, more the more air is drawn down.
    fn fizz(&mut self, foaming: f32, sr: f32) -> f32 {
        if foaming > 0.05 && self.noise.uniform() < foaming * 0.0009 {
            let b = &mut self.bubbles[self.next_bubble % BUBBLES];
            b.hz = 1500.0 + 4000.0 * self.noise.uniform();
            b.ph = 0.0;
            b.env.start(0.0004, 0.025 + 0.03 * self.noise.uniform());
            self.next_bubble = self.next_bubble.wrapping_add(1);
        }
        let mut fizz = 0.0;
        for b in self.bubbles.iter_mut() {
            if b.env.sounding() {
                let env = b.env.tick(sr);
                b.hz *= 1.0 + 3.0 / sr;
                b.ph = (b.ph + b.hz / sr).fract();
                fizz += (b.ph * std::f32::consts::TAU).sin() * env;
            }
        }
        fizz
    }

    /// The brass tray and the glass, their partials ringing.
    fn rings(&mut self, sr: f32) -> f32 {
        let mut ring = 0.0;
        for p in self.brass.iter_mut().chain(self.clink.iter_mut()) {
            if p.2.sounding() {
                let env = p.2.tick(sr);
                p.1 = (p.1 + p.0 / sr).fract();
                ring += (p.1 * std::f32::consts::TAU).sin() * env;
            }
        }
        ring
    }

    /// The krakebs: bursts of bright noise as they fall due.
    fn clacks(&mut self, sr: f32) -> f32 {
        for c in self.clacks.iter_mut() {
            if c.is_finite() {
                *c -= 1.0 / sr;
                if *c <= 0.0 {
                    *c = f32::INFINITY;
                    self.clack.start(0.0003, 0.05);
                }
            }
        }
        if !self.clack.sounding() {
            return 0.0;
        }
        let env = self.clack.tick(sr);
        self.clack_f.tick(self.noise.white(), 3300.0, 0.4, sr).band * env
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if sr.is_nan() || sr <= 1000.0 || channels == 0 {
            return;
        }
        self.events();
        let e = &self.ears;
        let targets = [
            e.flow.get().clamp(0.0, 60.0) / 45.0,
            e.hits.get().clamp(0.0, 5.0),
            e.inside.get().clamp(0.0, 1.0),
            e.beads.get().clamp(0.0, 1.0),
            e.air.get().clamp(0.5, 20.0),
            e.foaming.get().clamp(0.0, 40.0),
        ];
        let host = e.host.get() > 0.5;
        let waiting = e.waiting.get() > 0.5;
        let g = Glide::rate(0.04, sr);
        for frame in out.chunks_mut(channels) {
            for (k, t) in targets.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [flow, hits, inside, beads, air, foaming] = self.lv.map(|l| l.v);
            // the phrase's notes as they fall due
            for k in 0..8 {
                if self.due[k].is_finite() {
                    self.due[k] -= 1.0 / sr;
                    if self.due[k] <= 0.0 {
                        self.due[k] = f32::INFINITY;
                        let n = self.note[k];
                        self.pluck(n, 0.6, sr);
                    }
                }
            }
            self.ground(sr, host);
            // the stream striking: its splash, patter when broken
            let pour = flow * (0.35 + 0.25 * hits);
            let mut hit = self.noise.white() * pour;
            if beads > 0.05 && self.noise.uniform() < beads * flow * 0.02 {
                hit += self.noise.white() * 3.0 * beads;
            }
            let splash = self.splash.low(hit, 2400.0, sr);
            // the glass sings it at the air column's note: the closed pipe and its third
            let f1 = C / (4.0 * (air + END * 3.0));
            let p1 = self.pipe[0].tick(splash, f1, 0.05, sr).band;
            let p3 = self.pipe[1].tick(splash, f1 * 3.0, 0.08, sr).band;
            let sung = (p1 * 0.5 + p3 * 0.18) * (0.25 + 0.75 * inside);
            let wash = splash * 0.05;
            let fizz = self.fizz(foaming, sr);
            let ring = self.rings(sr);
            let clack = self.clacks(sr) + self.lid(sr, waiting) * 0.5;
            // the guembri: the string, the sersara's rings rattling while it is loud, the body's knock
            let s = self.string.tick();
            let buzz_gate = (s.abs() - 0.04).max(0.0) * 6.0;
            let buzz = self.rattle.tick(self.noise.white(), 2600.0, 0.5, sr).band * buzz_gate;
            let ke = self.body.tick(sr);
            self.body_ph = (self.body_ph + 70.0 / sr).fract();
            let knock = (self.body_ph * std::f32::consts::TAU).sin() * ke;
            let guembri = s * 2.4 + buzz * 0.7 + knock * 0.7;
            let tea = sung * 2.2 + wash + fizz * 0.25;
            let (pl, pr) = pan(0.15);
            let l = tea * pl + guembri * 0.75 + ring * 0.18 + clack * 0.6;
            let r = tea * pr + guembri * 0.6 + ring * 0.22 + clack * 0.5;
            // a little of the lowest rumble taken out
            let dc = self.out_hp.low(0.5 * (l + r), 25.0, sr);
            put(frame, soft((l - dc) * 0.4), soft((r - dc) * 0.4));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pour_and_a_served_glass_sound_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.flow.set(30.0);
        ears.hits.set(2.5);
        ears.inside.set(1.0);
        ears.air.set(4.0);
        ears.foaming.set(8.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().any(|v| v.abs() > 0.02));
        ears.served.set(1.0);
        ears.goodness.set(1.0);
        ears.kept.set(1.0);
        ears.drops.set(3.0);
        s.render(&mut out, 2, 44_100.0);
        s.render(&mut out, 1, 192_000.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }

    #[test]
    fn a_waiting_glass_is_not_silent() {
        let ears = Arc::new(Ears::default());
        ears.air.set(9.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 48_000 * 3];
        s.render(&mut out, 2, 48_000.0);
        let quiet = out.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        ears.waiting.set(1.0);
        s.render(&mut out, 2, 48_000.0);
        let lid = out.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!(lid > quiet + 0.01 && lid < 0.5, "{quiet} {lid}");
    }
}
