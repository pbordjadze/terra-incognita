//! The sound, as an Egyptian sound film of 1936 might have carried it: on the optical track beside the
//! picture (its narrow band, the grain's hiss, a crackle now and then), the music a takht of the time would
//! have played, in maqam Hijaz. What the temple and its crowd give it:
//!   the crowd: a murmur of voices in the stone, swelling to an "aah" as each face is lit
//!   the qanun: plucked, a tremolo of quick strokes, one note for each god as the sun opens his eyes
//!   the nay: breathing a slow line while the sun is in the temple; its note follows the beam across the
//!     axis, so a finger dragging the date bends it, and it falls silent when the beam misses
//!   the darbuka: the festival outside playing maqsum, heard dull through 60 m of rock
//!   the phones: a shutter's click
//!   the halls: everything rings in the stone (a Schroeder reverberator), unless the echo is switched off

use std::sync::Arc;
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, put, semis, settled, soft, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the simulation tells the sound.
#[derive(Default)]
pub struct Ears {
    /// the crowd's excitement, 0..1
    pub crowd: Ear,
    /// the beam's strength in the sanctuary, 0..1
    pub power: Ear,
    /// where the beam lies across the axis (-1 left .. 1 right)
    pub across: Ear,
    /// 1 when the halls echo
    pub echo: Ear,
    /// a god's eyes opened: which (count per god)
    pub opened: [Ear; 4],
    /// a phone's shutter, and the qanun's plucked answer to a tap
    pub click: Ear,
    pub pluck: Ear,
    /// a god tapped: which (count per god)
    pub tapped: [Ear; 4],
    /// a day passed under the finger: the day's number, and a tick
    pub day: Ear,
    pub ticks: Ear,
}

/// Maqam Hijaz on D (semitones above D): D, E flat, F sharp, G, A, B flat, C, D.
const HIJAZ: [f32; 8] = [0.0, 1.0, 4.0, 5.0, 7.0, 8.0, 10.0, 12.0];
const D3: f32 = 146.83;

/// The darbuka's tempo outside (beats a minute); the crowd bobs to it (crowd.rs).
pub const TEMPO: f64 = 104.0;

/// A gods' notes: Ptah the low D, Amun the A, Ramesses the high D, Re-Horakhty the F sharp above.
const GOD_NOTE: [f32; 4] = [-12.0, 7.0, 12.0, 16.0];

pub fn synth(ears: Arc<Ears>) -> Box<dyn Synth> {
    Box::new(Voice::new(ears))
}

/// A plucked string (Karplus and Strong), on a fixed buffer.
struct Course {
    buf: [f32; 1024],
    len: usize,
    at: usize,
    last: f32,
    /// the qanun player's tremolo: strokes left, and time to the next
    strokes: u32,
    next: f32,
    vel: f32,
    pan: f32,
}

impl Course {
    fn new() -> Course {
        Course {
            buf: [0.0; 1024],
            len: 200,
            at: 0,
            last: 0.0,
            strokes: 0,
            next: 0.0,
            vel: 0.0,
            pan: 0.0,
        }
    }
    fn pluck(&mut self, hz: f32, vel: f32, pan: f32, sr: f32, n: &mut Noise) {
        self.len = ((sr / hz.max(20.0)) as usize).clamp(8, self.buf.len());
        for i in 0..self.len {
            // a plectrum's bright stroke
            let k = i as f32 / self.len as f32;
            self.buf[i] = n.white() * vel * (1.0 - 0.5 * k);
        }
        self.at = 0;
        self.vel = vel;
        self.pan = pan;
    }
    fn tick(&mut self) -> f32 {
        let i = self.at;
        let j = (i + 1) % self.len;
        let y = 0.4985 * (self.buf[i] + self.buf[j]);
        self.buf[i] = settled(y);
        self.at = j;
        self.last = y;
        y
    }
}

/// One voice in the crowd: breath through two formants, in syllables.
/// A qanun note waiting its turn: struck after `wait` seconds, `st` semitones over low D.
#[derive(Clone, Copy, Default)]
struct Note {
    wait: f32,
    st: f32,
    strokes: u32,
    vel: f32,
    pan: f32,
    live: bool,
}

/// The qanun's phrases while the sun is in, steps of the maqam, one every two bars; each starts where the
/// light is across the gods.
const PHRASES: [[usize; 4]; 4] = [[0, 1, 2, 1], [2, 3, 4, 2], [4, 3, 2, 0], [0, 2, 4, 7]];

#[derive(Clone, Copy, Default)]
struct Talker {
    f: [Svf; 2],
    vowel: [f32; 2],
    phase: f32,
    rate: f32,
    pan: f32,
}

const VOWELS: [[f32; 2]; 5] = [
    [730.0, 1090.0],
    [530.0, 1840.0],
    [300.0, 2200.0],
    [570.0, 840.0],
    [440.0, 1020.0],
];

struct Voice {
    ears: Arc<Ears>,
    n: Noise,
    strings: Vec<Course>,
    next_string: usize,
    notes: [Note; 16],
    /// seconds to the next phrase, and how many have been played
    bar: f32,
    phrase: usize,
    talkers: [Talker; 7],
    crowd: Glide,
    // the nay
    nay_phase: f32,
    nay_hz: Glide,
    nay_amp: Glide,
    nay_breath: Svf,
    vib: f32,
    // the darbuka
    beat: f32,
    doum: (f32, f32),
    tek: f32,
    tek_f: Svf,
    rock: [OnePole; 2],
    // the shutter
    click: f32,
    click2: f32,
    // the halls
    combs: Vec<Vec<f32>>,
    comb_at: [usize; 4],
    comb_lp: [f32; 4],
    aps: Vec<Vec<f32>>,
    ap_at: [usize; 2],
    echo: Glide,
    track: [Track; 2],
    crackle: f32,
}

const COMBS: [usize; 4] = [1687, 1601, 2053, 2251];
const APS: [usize; 2] = [389, 307];

impl Voice {
    fn new(ears: Arc<Ears>) -> Voice {
        let mut n = Noise::new(0xAB05);
        let mut talkers = [Talker::default(); 7];
        for (i, t) in talkers.iter_mut().enumerate() {
            t.rate = 3.2 + 2.4 * n.uniform();
            t.phase = n.uniform();
            t.pan = (i as f32 / 6.0) * 1.6 - 0.8;
            t.vowel = VOWELS[i % VOWELS.len()];
        }
        Voice {
            ears,
            n,
            strings: (0..8).map(|_| Course::new()).collect(),
            next_string: 0,
            notes: [Note::default(); 16],
            bar: 1.0,
            phrase: 0,
            talkers,
            crowd: Glide::default(),
            nay_phase: 0.0,
            nay_hz: Glide { v: D3 * 2.0 },
            nay_amp: Glide::default(),
            nay_breath: Svf::default(),
            vib: 0.0,
            beat: 0.0,
            doum: (0.0, 0.0),
            tek: 0.0,
            tek_f: Svf::default(),
            rock: [OnePole::default(); 2],
            click: 0.0,
            click2: -1.0,
            // sized for rates up to 96 kHz, so nothing is allocated on the audio thread
            combs: COMBS.iter().map(|l| vec![0.0; l * 2 + 4]).collect(),
            comb_at: [0; 4],
            comb_lp: [0.0; 4],
            aps: APS.iter().map(|l| vec![0.0; l * 2 + 4]).collect(),
            ap_at: [0; 2],
            echo: Glide { v: 1.0 },
            track: [Track::new(5200.0, 0.0007), Track::new(5200.0, 0.0007)],
            crackle: 0.0,
        }
    }

    /// A string struck now: `st` semitones over low D, a tremolo of `strokes`.
    fn strike(&mut self, st: f32, strokes: u32, vel: f32, pan: f32, sr: f32) {
        let s = &mut self.strings[self.next_string];
        s.strokes = strokes;
        s.next = 0.0;
        s.vel = vel;
        s.pan = pan;
        s.len = ((sr / semis(D3, st)) as usize).clamp(8, 1024);
        self.next_string = (self.next_string + 1) % self.strings.len();
    }

    /// A note to strike `wait` seconds from now (dropped if the queue is full).
    fn later(&mut self, wait: f32, st: f32, strokes: u32, vel: f32, pan: f32) {
        if let Some(n) = self.notes.iter_mut().find(|n| !n.live) {
            *n = Note {
                wait,
                st,
                strokes,
                vel,
                pan,
                live: true,
            };
        }
    }

    /// The events since the last block (`dt` seconds long): eyes opening (a qanun tremolo), taps, a day under
    /// the finger, a shutter; the notes come due, and a phrase every two bars while the sun is in.
    fn events(&mut self, sr: f32, dt: f32) {
        for g in 0..4 {
            let pan = [-0.6, -0.2, 0.2, 0.6][g];
            if self.ears.opened[g].take() > 0.0 {
                self.strike(GOD_NOTE[g], 9, 0.8, pan, sr);
            }
            if self.ears.tapped[g].take() > 0.0 {
                // a god tapped answers with his note and its octave
                self.strike(GOD_NOTE[g], 4, 0.85, pan, sr);
                self.later(0.2, GOD_NOTE[g] + 12.0, 4, 0.75, pan);
            }
        }
        if self.ears.pluck.take() > 0.0 {
            // a tap anywhere: the qanun answers, a fifth up to the octave
            self.strike(12.0 + HIJAZ[4], 2, 0.75, 0.0, sr);
            self.later(0.16, 24.0, 3, 0.7, 0.0);
        }
        if self.ears.ticks.take() > 0.0 {
            // a day turned under the finger: one soft stroke, the day's step of the maqam
            let d = self.ears.day.get();
            let step = HIJAZ[(d.rem_euclid(8.0) as usize).min(7)];
            self.strike(12.0 + step, 1, 0.28, (d / 20.0).clamp(-0.8, 0.8), sr);
        }
        if self.ears.click.take() > 0.0 {
            self.click = 1.0;
            self.click2 = 0.06;
        }
        for i in 0..self.notes.len() {
            let n = self.notes[i];
            if !n.live {
                continue;
            }
            if n.wait <= dt {
                self.notes[i].live = false;
                self.strike(n.st, n.strokes, n.vel, n.pan, sr);
            } else {
                self.notes[i].wait -= dt;
            }
        }
        self.bar -= dt;
        if self.bar <= 0.0 {
            let beat = 60.0 / TEMPO as f32;
            self.bar += 8.0 * beat;
            if self.ears.power.get() > 0.12 {
                let across = self.ears.across.get().clamp(-1.5, 1.5);
                let root = ((across + 1.5) / 3.0 * 3.0).round() as usize;
                let pat = PHRASES[self.phrase % PHRASES.len()];
                self.phrase += 1;
                for (j, step) in pat.iter().enumerate() {
                    let st = 12.0 + HIJAZ[(root + step).min(7)];
                    self.later(j as f32 * beat * 0.5, st, 3, 0.5, across / 2.0);
                }
            }
        }
    }

    /// The qanun's strings, the tremolo's strokes struck as they come due.
    fn qanun(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for s in &mut self.strings {
            if s.strokes > 0 {
                s.next -= 1.0 / sr;
                if s.next <= 0.0 {
                    let hz = sr / s.len as f32;
                    let vel = s.vel * (0.55 + 0.45 * (s.strokes as f32 / 9.0));
                    let p = s.pan;
                    s.pluck(hz, vel, p, sr, &mut self.n);
                    s.strokes -= 1;
                    s.next = 0.072;
                }
            }
            let y = s.tick();
            let (a, b) = pan(s.pan);
            l += y * a;
            r += y * b;
        }
        (l, r)
    }

    fn murmur(&mut self, sr: f32) -> (f32, f32) {
        let level = self.crowd.to(self.ears.crowd.get(), Glide::rate(0.6, sr));
        let (mut l, mut r) = (0.0, 0.0);
        for t in &mut self.talkers {
            t.phase += t.rate / sr;
            if t.phase >= 1.0 {
                t.phase -= 1.0;
                // a new syllable: a new vowel, and when the crowd is excited, more "aah"
                let k = (self.n.uniform() * VOWELS.len() as f32) as usize % VOWELS.len();
                t.vowel = if self.n.uniform() < level * 0.7 {
                    VOWELS[0]
                } else {
                    VOWELS[k]
                };
                t.rate = 2.8 + 3.0 * self.n.uniform() - level * 1.5;
            }
            let env = (t.phase * std::f32::consts::PI).sin().powi(2);
            let x = self.n.white() * env;
            let a = t.f[0].tick(x, t.vowel[0], 11.0, sr).band;
            let b = t.f[1].tick(x, t.vowel[1], 13.0, sr).band;
            let y = (a + 0.6 * b) * (0.03 + 0.11 * level);
            let (pl, pr) = pan(t.pan);
            l += y * pl;
            r += y * pr;
        }
        (l, r)
    }

    fn nay(&mut self, sr: f32) -> f32 {
        let power = self.ears.power.get().clamp(0.0, 1.0);
        let across = self.ears.across.get().clamp(-1.5, 1.5);
        // the beam's place across the axis picks the step of the maqam
        let k = ((across + 1.5) / 3.0 * 7.0).round().clamp(0.0, 7.0) as usize;
        let hz = self
            .nay_hz
            .to(semis(D3 * 2.0, HIJAZ[k]), Glide::rate(0.12, sr));
        let amp = self.nay_amp.to(power, Glide::rate(0.4, sr));
        if amp < 1e-4 {
            return 0.0;
        }
        self.vib += 5.2 / sr;
        if self.vib > 1.0 {
            self.vib -= 1.0;
        }
        let f = hz * (1.0 + 0.006 * (self.vib * std::f32::consts::TAU).sin());
        self.nay_phase = (self.nay_phase + f / sr).fract();
        let p = self.nay_phase * std::f32::consts::TAU;
        let tone = p.sin() + 0.25 * (2.0 * p).sin() + 0.08 * (3.0 * p).sin();
        let breath = self.nay_breath.tick(self.n.white(), f, 3.0, sr).band;
        (0.9 * tone + 0.45 * breath) * amp * 0.1
    }

    fn darbuka(&mut self, sr: f32) -> f32 {
        // maqsum at 104 beats a minute: doum tek - tek doum - tek -
        // a bar of eight eighths: four beats
        let step = TEMPO as f32 / 60.0 / 4.0 / sr;
        let before = (self.beat * 8.0) as usize;
        self.beat = (self.beat + step).fract();
        let after = (self.beat * 8.0) as usize;
        if after != before {
            match after {
                0 | 4 => self.doum = (1.0, 1.0),
                1 | 3 | 6 => self.tek = 1.0,
                _ => {}
            }
        }
        let mut y = 0.0;
        if self.doum.0 > 1e-4 {
            self.doum.1 = (self.doum.1 + 85.0 * (0.8 + 0.4 * self.doum.0) / sr).fract();
            y += (self.doum.1 * std::f32::consts::TAU).sin() * self.doum.0;
            self.doum.0 *= 1.0 - 9.0 / sr;
        }
        if self.tek > 1e-4 {
            y += self.tek_f.tick(self.n.white(), 2600.0, 2.0, sr).band * self.tek * 0.8;
            self.tek *= 1.0 - 60.0 / sr;
        }
        // through the rock: only the low end gets in
        let a = self.rock[0].low(y, 380.0, sr);
        self.rock[1].low(a, 380.0, sr) * 0.12
    }

    fn shutter(&mut self, sr: f32) -> f32 {
        let mut y = 0.0;
        if self.click > 1e-3 {
            y += self.n.white() * self.click * 0.5;
            self.click *= 1.0 - 400.0 / sr;
        }
        if self.click2 > 0.0 {
            self.click2 -= 1.0 / sr;
            if self.click2 <= 0.0 {
                self.click = 0.7;
            }
        }
        y
    }

    fn halls(&mut self, x: f32, sr: f32) -> f32 {
        let k = (sr / 48_000.0).clamp(0.5, 2.0);
        let mut y = 0.0;
        for i in 0..4 {
            let len = ((COMBS[i] as f32 * k) as usize).min(self.combs[i].len());
            let at = self.comb_at[i] % len;
            let out = self.combs[i][at];
            // the stone soaks up the highs a little at each reflection
            self.comb_lp[i] = settled(out + (self.comb_lp[i] - out) * 0.3);
            self.combs[i][at] = settled(x + self.comb_lp[i] * 0.83);
            self.comb_at[i] = (at + 1) % len;
            y += out;
        }
        for i in 0..2 {
            let len = ((APS[i] as f32 * k) as usize).min(self.aps[i].len());
            let at = self.ap_at[i] % len;
            let d = self.aps[i][at];
            let w = y + d * 0.7;
            self.aps[i][at] = settled(w);
            y = d - w * 0.7;
            self.ap_at[i] = (at + 1) % len;
        }
        y * 0.25
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let ch = channels.max(1);
        self.events(sr, (out.len() / ch) as f32 / sr);
        for frame in out.chunks_mut(ch) {
            let (ql, qr) = self.qanun(sr);
            let (ml, mr) = self.murmur(sr);
            let nay = self.nay(sr);
            let drum = self.darbuka(sr);
            let click = self.shutter(sr);
            let dry_l = 1.8 * ql + ml + nay + drum + click * 0.6;
            let dry_r = 1.8 * qr + mr + nay + drum + click * 0.4;
            let echo = self.echo.to(self.ears.echo.get(), Glide::rate(0.3, sr));
            let wet = self.halls(0.5 * (dry_l + dry_r), sr) * echo;
            // the track's crackle
            self.crackle *= 0.9;
            if self.n.uniform() < 1.2 / sr {
                self.crackle = 0.1 * self.n.signed_pop();
            }
            let l = self.track[0].tick(dry_l * 0.8 + wet + self.crackle, sr);
            let r = self.track[1].tick(dry_r * 0.8 + wet * 0.92 + self.crackle, sr);
            put(frame, soft(l * 2.4), soft(r * 2.4));
        }
    }
}

trait Pop {
    fn signed_pop(&mut self) -> f32;
}

impl Pop for Noise {
    fn signed_pop(&mut self) -> f32 {
        if self.uniform() < 0.5 {
            -1.0
        } else {
            1.0
        }
    }
}
