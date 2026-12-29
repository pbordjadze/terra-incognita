//! The sound, as a Tunisian film club's film of 1965 would have had it at its showing: the instruments of
//! Tunis's malouf ensemble played beside the projector (SOURCES.md, "The sound"), driven by the round.
//!
//! The ant's steps are what it counts, so every stride is heard: a tap on the naqqarat, the pair of small
//! kettledrums, the two drums in turn, a walk out, a roll as it runs home. The pencil is the 'ud 'arbi, the
//! four-stringed Tunisian lute: turned, it plucks a note for each few degrees, the note set by where it
//! points (the whole way round is two octaves of one mode, so a direction always sounds the same). Its line
//! is heard as the plectrum's tremolo on the way's note, over the faint graphite. The ant's find is a short
//! phrase; each mark lands on the tar, the frame drum; and the guess's answer, once the thread is laid,
//! is a phrase as long as the guess was near (as good as the ant: up the mode to the fifth and a roll on
//! the tar). Under it all, quietly, the projector's motor and its gate at 18 frames a
//! second.

use std::sync::Arc;
use toy_kit::voice::{put, rest, semis, settled, soft, Ear, Glide, Noise, Strike, Svf};
use toy_kit::Synth;

/// What the sound hears from the round.
#[derive(Default)]
pub struct Ears {
    pub strides: Ear,
    /// The pencil's angle (radians) and how far it has turned since the sound last took it.
    pub aim: Ear,
    pub turned: Ear,
    pub drawing: Ear,
    pub found: Ear,
    pub committed: Ear,
    pub home: Ear,
    pub marked: Ear,
    pub began: Ear,
    /// Running home (0/1): its strides come faster and louder.
    pub running: Ear,
    /// The guess judged: its ring (1 within the first) and whether it was as good as the ant's.
    pub judged: Ear,
    pub verdict: Ear,
    pub good: Ear,
    /// This round's guess took the flag (0/1).
    pub flag: Ear,
    /// A touch that pointed the pencil, and a knock on the table while the ant ran.
    pub tapped: Ear,
    pub knocked: Ear,
}

/// The mode, as steps above its first: a Bayati-like scale with its second three quarters of a tone up
/// (SOURCES.md: the tuning is ours).
const MODE: [f32; 7] = [0.0, 1.5, 3.0, 5.0, 7.0, 8.0, 10.0];
/// The 'ud's lowest note here (D3).
const TONIC: f32 = 146.83;
/// The longest string the plucks need at the fastest rate a device plays, samples.
const LONGEST: usize = 4096;

/// Step `k` of the mode, in Hz (k may run past one octave).
fn note(k: i32) -> f32 {
    let o = k.div_euclid(7);
    semis(TONIC, MODE[k.rem_euclid(7) as usize] + 12.0 * o as f32)
}

/// One plucked course of the 'ud (a Karplus–Strong string).
struct Course {
    buf: Vec<f32>,
    n: usize,
    i: usize,
    last: f32,
    damp: f32,
}

impl Course {
    fn new() -> Course {
        Course {
            buf: vec![0.0; LONGEST],
            n: 100,
            i: 0,
            last: 0.0,
            damp: 0.996,
        }
    }
    fn pluck(&mut self, hz: f32, sr: f32, loud: f32, noise: &mut Noise) {
        self.n = ((sr / hz.max(40.0)).round() as usize).clamp(8, LONGEST - 1);
        self.i = 0;
        // a plectrum's pluck: noise, smoothed (the 'ud's dull, woody attack)
        let mut s = 0.0;
        for v in self.buf.iter_mut().take(self.n) {
            s = 0.55 * s + 0.45 * noise.white();
            *v = s * loud;
        }
        self.damp = 0.993 + 0.004 * (1.0 - (hz / 800.0).min(1.0));
    }
    fn tick(&mut self) -> f32 {
        let j = (self.i + 1) % self.n;
        let y = self.buf[self.i];
        let next = rest(settled(self.damp * 0.5 * (y + self.buf[j])));
        self.buf[self.i] = next;
        self.i = j;
        self.last = rest(0.6 * self.last + 0.4 * y);
        self.last
    }
}

/// A drum: a pitch that falls as it rings, and its skin's noise.
#[derive(Default)]
struct Drum {
    env: Strike,
    phase: f32,
    hz: f32,
    drop: f32,
    noise_amt: f32,
}

impl Drum {
    fn hit(&mut self, hz: f32, decay: f32, noise_amt: f32) {
        self.env.start(0.001, decay);
        self.hz = hz;
        self.drop = 1.0;
        self.noise_amt = noise_amt;
    }
    fn tick(&mut self, sr: f32, n: f32) -> f32 {
        if !self.env.sounding() {
            return 0.0;
        }
        let e = self.env.tick(sr);
        self.drop = 1.0 + (self.drop - 1.0) * 0.9995;
        self.phase = (self.phase + self.hz * (0.85 + 0.15 * self.drop) / sr).fract();
        (self.phase * std::f32::consts::TAU).sin() * e + n * e * e * self.noise_amt
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    ud: [Course; 4],
    next_course: usize,
    naq: [Drum; 2],
    naq_side: usize,
    tar: Drum,
    jingle: Svf,
    tar_env: Strike,
    scratch: Svf,
    scratch_lv: Glide,
    scratch_am: f32,
    hum: f32,
    gate: f32,
    gate_env: Strike,
    /// The gate's click, dulled: the projector heard through the club's wall, not a hiss.
    gate_lp: Svf,
    /// The drums' skins dulled: a naqqara's slap, not a hiss under every step.
    skin_lp: Svf,
    turned: f32,
    /// A phrase under way: its notes (mode steps), how many played, the time to the next.
    phrase: [i32; 5],
    phrase_len: usize,
    phrase_at: usize,
    phrase_wait: f32,
    run_lv: Glide,
    /// The 'ud's tremolo while the line is drawn: the time to its next stroke.
    trem_wait: f32,
    trem_note: i32,
    /// A roll on the tar under way: hits left and the time to the next.
    roll: u32,
    roll_wait: f32,
}

/// The mode step the pencil's way sounds at (the whole way round is two octaves).
fn aim_note(a: f32) -> i32 {
    let a = if a.is_finite() { a } else { 0.0 };
    ((a.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * 14.0).floor() as i32)
        .clamp(0, 13)
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            noise: Noise::new(0x7A5_1965),
            ud: [Course::new(), Course::new(), Course::new(), Course::new()],
            next_course: 0,
            naq: [Drum::default(), Drum::default()],
            naq_side: 0,
            tar: Drum::default(),
            jingle: Svf::default(),
            tar_env: Strike::default(),
            scratch: Svf::default(),
            scratch_lv: Glide::default(),
            scratch_am: 0.0,
            hum: 0.0,
            gate: 0.0,
            gate_env: Strike::default(),
            gate_lp: Svf::default(),
            skin_lp: Svf::default(),
            turned: 0.0,
            phrase: [0; 5],
            phrase_len: 0,
            phrase_at: 0,
            phrase_wait: 0.0,
            run_lv: Glide::default(),
            trem_wait: 0.0,
            trem_note: 0,
            roll: 0,
            roll_wait: 0.0,
        }
    }

    fn pluck(&mut self, k: i32, sr: f32, loud: f32) {
        let c = self.next_course;
        self.next_course = (c + 1) % self.ud.len();
        self.ud[c].pluck(note(k), sr, loud, &mut self.noise);
    }

    fn play(&mut self, notes: &[i32]) {
        let n = notes.len().min(self.phrase.len());
        self.phrase[..n].copy_from_slice(&notes[..n]);
        self.phrase_len = n;
        self.phrase_at = 0;
        self.phrase_wait = 0.0;
    }

    /// The answer to a guess, once the thread is laid: as good as the ant, the 'ud climbs the mode to its
    /// octave and the tar rolls; nearer the ring, the more of the phrase it plays before coming home to
    /// the first note (never a sour one: the farthest still rests on it).
    fn answer(&mut self, ring: u32, good: bool, flag: bool) {
        if good || flag {
            self.play(&[0, 2, 4, 5, 7]);
            // taking the flag: the tar rolls on, the club cheering its own
            self.roll = if flag { 9 } else { 4 };
            self.roll_wait = 0.95;
        } else {
            let all = [4, 3, 1, 0];
            let n = 4usize
                .saturating_sub(ring.saturating_sub(1) as usize)
                .max(1);
            self.play(&all[4 - n..]);
            self.roll = 1;
            self.roll_wait = 0.2 + 0.17 * n as f32;
        }
        self.phrase_wait = 0.45;
    }

    /// What the round did since the last block, taken once a block.
    fn hear(&mut self, sr: f32) {
        let e = self.ears.clone();
        let strides = e.strides.take().min(8.0) as u32;
        let run = e.running.get();
        for _ in 0..strides {
            let side = self.naq_side;
            self.naq_side ^= 1;
            let hz = if side == 0 { 330.0 } else { 247.0 };
            self.naq[side].hit(hz * (1.0 + 0.1 * run), 0.09 + 0.05 * (1.0 - run), 0.5);
        }
        // the pencil turning: a pluck each sixth of a quarter turn, at the note of where it points
        self.turned += e.turned.take().abs();
        if self.turned > 0.26 {
            self.turned = 0.0;
            let k = aim_note(e.aim.get());
            self.pluck(k, sr, 0.8);
        }
        if e.found.take() > 0.0 {
            self.play(&[4, 6]);
        }
        if e.committed.take() > 0.0 {
            let k = aim_note(e.aim.get());
            self.pluck(k - 7, sr, 0.9);
            self.pluck(k, sr, 0.7);
        }
        self.trem_note = aim_note(e.aim.get());
        if e.home.take() > 0.0 {
            // down the hole: a soft low drum
            self.naq[0].hit(150.0, 0.25, 0.15);
        }
        if e.judged.take() > 0.0 {
            self.answer(
                e.verdict.get().max(1.0) as u32,
                e.good.get() > 0.5,
                e.flag.get() > 0.5,
            );
        }
        if e.marked.take() > 0.0 {
            self.tar.hit(110.0, 0.25, 0.9);
            self.tar_env.start(0.001, 0.22);
        }
        if e.tapped.take() > 0.0 {
            // a touch: the 'ud answers at once, at the note of the way it now points
            let k = aim_note(e.aim.get());
            self.pluck(k, sr, 0.9);
        }
        if e.knocked.take() > 0.0 {
            // a knuckle on the table
            self.tar.hit(82.0, 0.14, 0.25);
        }
        if e.began.take() > 0.0 {
            self.play(&[0, 4]);
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).max(8000.0);
        self.hear(sr);
        let drawing = self.ears.drawing.get();
        let running = self.ears.running.get();
        let g = Glide::rate(0.05, sr);
        for frame in out.chunks_mut(channels.max(1)) {
            // a phrase's notes, a sixth of a second apart
            if self.phrase_at < self.phrase_len {
                self.phrase_wait -= 1.0 / sr;
                if self.phrase_wait <= 0.0 {
                    let k = self.phrase[self.phrase_at];
                    self.phrase_at += 1;
                    self.phrase_wait = 0.17;
                    self.pluck(k, sr, 0.85);
                }
            }
            // the line drawn: a soft tremolo of the plectrum on the way's note
            self.trem_wait -= 1.0 / sr;
            if drawing > 0.5 && self.trem_wait <= 0.0 {
                self.trem_wait = 0.115;
                let k = self.trem_note;
                self.pluck(k, sr, 0.3);
            }
            if self.roll > 0 {
                self.roll_wait -= 1.0 / sr;
                if self.roll_wait <= 0.0 {
                    self.roll -= 1;
                    self.roll_wait = 0.09;
                    self.tar.hit(110.0, 0.2, 0.8);
                    self.tar_env.start(0.001, 0.18);
                }
            }
            let n = self.noise.white();
            let mut ud = 0.0;
            for c in self.ud.iter_mut() {
                ud += c.tick();
            }
            let skin = self.skin_lp.tick(n, 1800.0, 0.7, sr).low * 1.6;
            let naq = self.naq[0].tick(sr, skin) + self.naq[1].tick(sr, skin);
            let tar_skin = self.tar.tick(sr, skin);
            let jingles = self.jingle.tick(n, 6500.0, 2.0, sr).band * self.tar_env.tick(sr);
            // graphite on the crust: a hiss with the hand's grain in it
            self.scratch_lv.to(drawing, g);
            self.scratch_am = rest(0.999 * self.scratch_am + 0.001 * n.abs() * 2.0);
            let scratch = self.scratch.tick(skin, 1500.0, 1.2, sr).band
                * self.scratch_lv.v
                * (0.4 + 2.0 * self.scratch_am);
            // the projector: its motor, and its gate at eighteen frames a second
            self.hum = (self.hum + 50.0 / sr).fract();
            self.gate += 18.0 / sr;
            if self.gate >= 1.0 {
                self.gate -= 1.0;
                self.gate_env.start(0.0005, 0.012);
            }
            let click = self
                .gate_lp
                .tick(n * self.gate_env.tick(sr), 420.0, 0.7, sr)
                .low;
            let proj = 0.008 * (self.hum * std::f32::consts::TAU).sin() + 0.05 * click;
            self.run_lv.to(running, g);
            let drums = naq * (0.3 - 0.1 * self.run_lv.v) + tar_skin * 0.3 + jingles * 0.35;
            let l = ud * 0.7 + drums + scratch * 0.025 + proj;
            let r = ud * 0.6 + drums * 0.9 + scratch * 0.025 + proj;
            put(frame, soft(l * 2.6), soft(r * 2.6));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_sounds_in_bounds() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 512];
        let mut loud = 0.0f32;
        for i in 0..400 {
            ears.strides.add(1.0);
            ears.turned.add(0.3);
            ears.aim.set(i as f32 * 0.1);
            ears.drawing.set(if i % 50 < 25 { 1.0 } else { 0.0 });
            if i % 90 == 0 {
                ears.home.add(1.0);
                ears.judged.add(1.0);
                ears.verdict.set((i / 90 % 6) as f32);
                ears.good.set((i / 90 % 2) as f32);
                ears.marked.add(1.0);
            }
            s.render(&mut out, 2, 48_000.0);
            assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            loud = loud.max(out.iter().fold(0.0, |m, v| m.max(v.abs())));
        }
        assert!(loud > 0.05);
    }
}
