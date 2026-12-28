//! The sound, as a children's musical of 1977 carried it: a small studio band scoring every move the
//! animals make, mixed to one 35 mm print's mono optical track (its highs gone soft, its grain's hiss),
//! with the birds' own calls over it. Each player's collection is their own instrument: a blue thing laid
//! on the near court strikes the next note up a pentatonic scale on a marimba, on the far court a
//! glockenspiel, so a growing hoard is heard as a rising run; a theft is the bassoon's sour fall. A plucked
//! bass walks under the round, quickening as the female comes. The birds sound as satin bowerbirds do: a
//! guard's harsh churr as he flies at a raider, the male's mechanical buzzing and whirring as he displays,
//! the beat of his wings while a finger moves him; the round is started by an eastern whipbird's crack,
//! the forest's own whip, and the count-in is a woodblock.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, optical::Track, rest, sine, soft, Ear, Glide, Noise, Svf};
use toy_kit::Synth;

/// What the sound is told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// a thing laid on a court: whose, and the scale's step
    Laid {
        seat: usize,
        step: usize,
    },
    /// a thing picked up
    Pick {
        seat: usize,
    },
    /// a thing stolen
    Steal {
        seat: usize,
    },
    /// a guard flies at a raider
    Churr {
        seat: usize,
    },
    /// a rosella's piping as it lets a feather go
    Rosella,
    /// the female seen coming
    Female,
    /// a male displaying to her (None: she chose no one)
    Display(Option<usize>),
    /// a beat of the count-in, and the go
    Beat,
    Go,
    /// the match won
    Won(usize),
}

const MAX_HITS: usize = 64;

/// What the sound reads continuously: each bird's wingbeat (0..1), the bass's level and pace.
#[derive(Default)]
pub struct Ears {
    pub wings: [Ear; 2],
    pub bed: Ear,
    pub pace: Ear,
}

#[derive(Clone)]
pub struct Sound {
    hits: Arc<Mutex<Vec<Hit>>>,
    pub ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            hits: Arc::new(Mutex::new(Vec::with_capacity(MAX_HITS))),
            ears: Arc::new(Ears::default()),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.hits.lock() {
            if v.len() < MAX_HITS {
                v.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.hits.clone(), self.ears.clone()))
    }
}

/// A note of the band: up to eight partials at set ratios, an attack, a fall, a glide and vibrato.
#[derive(Clone, Copy)]
struct Note {
    hz: f32,
    ratio: [f32; 8],
    amp: [f32; 8],
    /// each partial's fall (seconds to -60 dB), scaled
    decay: [f32; 8],
    phase: [f32; 8],
    n: usize,
    attack: f32,
    /// a sustained note's length (0: struck)
    hold: f32,
    /// semitones a second
    glide: f32,
    vib: f32,
    breath: f32,
    gain: f32,
    age: f32,
    /// starts this many seconds late (a phrase's later notes)
    wait: f32,
}

impl Note {
    fn silent() -> Note {
        Note {
            hz: 0.0,
            ratio: [0.0; 8],
            amp: [0.0; 8],
            decay: [1.0; 8],
            phase: [0.0; 8],
            n: 0,
            attack: 0.002,
            hold: 0.0,
            glide: 0.0,
            vib: 0.0,
            breath: 0.0,
            gain: 0.0,
            age: f32::INFINITY,
            wait: 0.0,
        }
    }
    fn of(hz: f32, parts: &[(f32, f32, f32)], gain: f32) -> Note {
        let mut n = Note::silent();
        n.hz = hz;
        n.gain = gain;
        n.age = 0.0;
        for (k, &(r, a, d)) in parts.iter().take(8).enumerate() {
            n.ratio[k] = r;
            n.amp[k] = a;
            n.decay[k] = d;
            n.n = k + 1;
        }
        n
    }
    fn sounding(&self) -> bool {
        self.age.is_finite()
    }
    fn tick(&mut self, sr: f32, noise: f32) -> f32 {
        if !self.age.is_finite() {
            return 0.0;
        }
        if self.wait > 0.0 {
            self.wait -= 1.0 / sr;
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / sr;
        let env_a = (t / self.attack).min(1.0);
        let past = (t - self.hold).max(0.0);
        let hz = self.hz
            * (self.glide * t / 12.0).exp2()
            * (1.0 + self.vib * sine(t * 5.2) * (t * 3.0).min(1.0));
        let mut y = 0.0;
        let mut alive = false;
        for k in 0..self.n {
            let e = fall(past, self.decay[k] / 6.9);
            if e > 1e-4 {
                alive = true;
            }
            self.phase[k] = (self.phase[k] + hz * self.ratio[k] / sr).fract();
            y += sine(self.phase[k]) * self.amp[k] * e;
        }
        let b = self.breath * noise * fall(past, 0.08);
        if !alive {
            self.age = f32::INFINITY;
        }
        (y + b) * env_a * self.gain
    }
}

/// The scale both courts climb: major pentatonic.
fn step_hz(base: f32, step: usize) -> f32 {
    const PENT: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
    let s = step.min(14);
    base * ((PENT[s % 5] + 12.0 * (s / 5) as f32) / 12.0).exp2()
}

fn marimba(hz: f32, gain: f32) -> Note {
    Note::of(
        hz,
        &[(1.0, 1.0, 0.9), (3.93, 0.35, 0.25), (9.2, 0.12, 0.08)],
        gain,
    )
}

fn glock(hz: f32, gain: f32) -> Note {
    Note::of(
        hz,
        &[(1.0, 1.0, 1.6), (2.76, 0.3, 0.6), (5.4, 0.12, 0.25)],
        gain,
    )
}

fn reed(hz: f32, hold: f32, gain: f32, odd: bool) -> Note {
    // a clarinet's odd partials, or a bassoon's full low reed
    let parts: [(f32, f32, f32); 6] = if odd {
        [
            (1.0, 1.0, 0.12),
            (3.0, 0.45, 0.1),
            (5.0, 0.25, 0.08),
            (7.0, 0.12, 0.06),
            (2.0, 0.05, 0.1),
            (9.0, 0.05, 0.05),
        ]
    } else {
        [
            (1.0, 0.6, 0.12),
            (2.0, 1.0, 0.12),
            (3.0, 0.8, 0.1),
            (4.0, 0.5, 0.08),
            (5.0, 0.3, 0.06),
            (6.0, 0.15, 0.05),
        ]
    };
    let mut n = Note::of(hz, &parts, gain);
    n.attack = 0.03;
    n.hold = hold;
    n.vib = 0.004;
    n.breath = 0.04;
    n
}

fn flute(hz: f32, hold: f32, gain: f32) -> Note {
    let mut n = Note::of(hz, &[(1.0, 1.0, 0.15), (2.0, 0.18, 0.1)], gain);
    n.attack = 0.04;
    n.hold = hold;
    n.vib = 0.006;
    n.breath = 0.25;
    n
}

fn pizz(hz: f32, gain: f32) -> Note {
    Note::of(
        hz,
        &[(1.0, 1.0, 0.7), (2.0, 0.5, 0.4), (3.0, 0.2, 0.25)],
        gain,
    )
}

/// A noisy call: the guard's churr, the display's buzz, the woodblock and the whip.
#[derive(Clone, Copy)]
enum Call {
    Churr,
    Buzz,
    Block,
    Whip,
}

#[derive(Clone, Copy)]
struct Noisy {
    call: Call,
    age: f32,
    len: f32,
    gain: f32,
    phase: f32,
    svf: Svf,
}

impl Noisy {
    fn tick(&mut self, sr: f32, n: f32) -> f32 {
        if self.age >= self.len {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / sr;
        let env = (t / 0.01).min(1.0) * ((self.len - t) / 0.06).clamp(0.0, 1.0);
        let y = match self.call {
            Call::Churr => {
                // harsh: noise chopped about 30 times a second, through a nasal band
                let chop = if (t * 31.0).fract() < 0.55 { 1.0 } else { 0.15 };
                self.svf.tick(n * chop, 2300.0, 0.5, sr).band * 1.6
            }
            Call::Buzz => {
                // mechanical: a buzzing pulse whose band whirrs up and down
                self.phase = (self.phase + 92.0 / sr).fract();
                let saw = 2.0 * self.phase - 1.0;
                let whirr = 1000.0 + 700.0 * sine(t * 2.4);
                let trem = 0.6 + 0.4 * sine(t * 17.0);
                self.svf.tick(saw + 0.3 * n, whirr, 0.35, sr).band * trem
            }
            Call::Block => {
                self.phase = (self.phase + 880.0 / sr).fract();
                (sine(self.phase) + 0.5 * n * fall(t, 0.004)) * fall(t, 0.03)
            }
            Call::Whip => {
                // a long rising whistle that snaps into the crack
                let hz = if t < 0.55 {
                    1500.0 + 300.0 * t
                } else {
                    2200.0 + 30000.0 * (t - 0.55)
                };
                self.phase = (self.phase + hz.min(7000.0) / sr).fract();
                let crack = if t > 0.55 { fall(t - 0.55, 0.03) } else { 0.5 };
                sine(self.phase) * crack + 0.2 * n * fall((t - 0.55).abs(), 0.01)
            }
        };
        y * env * self.gain
    }
}

const MAX_NOTES: usize = 24;
const MAX_CALLS: usize = 6;

struct Band {
    hits: Arc<Mutex<Vec<Hit>>>,
    ears: Arc<Ears>,
    taken: Vec<Hit>,
    notes: [Note; MAX_NOTES],
    calls: [Noisy; MAX_CALLS],
    track: Track,
    noise: Noise,
    wing: [Svf; 2],
    wing_level: [Glide; 2],
    wing_phase: [f32; 2],
    bed: Glide,
    /// the bass's place in its bar (beats)
    beat: f32,
    bar: usize,
    rate: f32,
}

impl Band {
    fn new(hits: Arc<Mutex<Vec<Hit>>>, ears: Arc<Ears>) -> Band {
        let call = Noisy {
            call: Call::Block,
            age: 1.0,
            len: 0.0,
            gain: 0.0,
            phase: 0.0,
            svf: Svf::default(),
        };
        Band {
            hits,
            ears,
            taken: Vec::with_capacity(MAX_HITS),
            notes: [Note::silent(); MAX_NOTES],
            calls: [call; MAX_CALLS],
            track: Track::new(7000.0, 0.004),
            noise: Noise::new(0xB0E5),
            wing: [Svf::default(); 2],
            wing_level: [Glide::default(); 2],
            wing_phase: [0.0; 2],
            bed: Glide::default(),
            beat: 0.0,
            bar: 0,
            rate: 48_000.0,
        }
    }

    fn play(&mut self, n: Note) {
        // the oldest note gives way when the band is full
        let k = self
            .notes
            .iter()
            .position(|x| !x.sounding())
            .unwrap_or_else(|| {
                (0..MAX_NOTES)
                    .max_by(|&a, &b| self.notes[a].age.total_cmp(&self.notes[b].age))
                    .unwrap_or(0)
            });
        self.notes[k] = n;
    }

    fn call(&mut self, call: Call, len: f32, gain: f32) {
        let k = self.calls.iter().position(|c| c.age >= c.len).unwrap_or(0);
        self.calls[k] = Noisy {
            call,
            age: 0.0,
            len,
            gain,
            phase: 0.0,
            svf: Svf::default(),
        };
    }

    fn take(&mut self, h: Hit) {
        match h {
            Hit::Laid { seat, step } => {
                let n = if seat == 0 {
                    marimba(step_hz(261.63, step), 0.32)
                } else {
                    glock(step_hz(783.99, step), 0.2)
                };
                self.play(n);
            }
            Hit::Pick { seat } => {
                let hz = if seat == 0 { 523.25 } else { 1046.5 };
                self.play(Note::of(hz, &[(1.0, 1.0, 0.08), (2.4, 0.4, 0.04)], 0.12));
            }
            Hit::Steal { .. } => {
                let mut a = reed(146.83, 0.12, 0.2, false);
                a.glide = -6.0;
                let mut b = reed(110.0, 0.16, 0.2, false);
                b.wait = 0.17;
                b.glide = -3.0;
                self.play(a);
                self.play(b);
            }
            Hit::Churr { .. } => self.call(Call::Churr, 0.55, 0.38),
            Hit::Rosella => {
                for (k, hz) in [2350.0, 2900.0, 2350.0].into_iter().enumerate() {
                    let mut n = flute(hz, 0.07, 0.07);
                    n.breath = 0.05;
                    n.wait = k as f32 * 0.13;
                    self.play(n);
                }
            }
            Hit::Female => {
                for (k, hz) in [659.25, 783.99, 1046.5].into_iter().enumerate() {
                    let mut n = flute(hz, 0.22, 0.13);
                    n.wait = k as f32 * 0.24;
                    self.play(n);
                }
            }
            Hit::Display(who) => self.display(who),
            Hit::Beat => self.call(Call::Block, 0.12, 0.42),
            Hit::Go => self.call(Call::Whip, 0.75, 0.3),
            Hit::Won(seat) => self.cadence(seat),
        }
    }

    fn display(&mut self, who: Option<usize>) {
        match who {
            Some(seat) => {
                self.call(Call::Buzz, 1.5, 0.3);
                let base = if seat == 0 { 261.63 } else { 392.0 };
                for (k, s) in [0usize, 2, 4, 5].into_iter().enumerate() {
                    let mut n = reed(step_hz(base, s), 0.14, 0.12, true);
                    n.wait = 0.25 + k as f32 * 0.16;
                    self.play(n);
                }
            }
            None => {
                for (k, hz) in [196.0, 185.0].into_iter().enumerate() {
                    let mut n = reed(hz, 0.25, 0.18, false);
                    n.wait = k as f32 * 0.32;
                    self.play(n);
                }
            }
        }
    }

    fn cadence(&mut self, seat: usize) {
        let base = if seat == 0 { 261.63 } else { 392.0 };
        for (k, s) in [4usize, 3, 1, 0].into_iter().enumerate() {
            let mut n = reed(step_hz(base, s + 5), 0.18, 0.12, true);
            n.wait = k as f32 * 0.2;
            self.play(n);
        }
        for s in [0usize, 2, 3, 5] {
            let mut n = marimba(step_hz(base * 0.5, s), 0.14);
            n.wait = 0.8;
            self.play(n);
        }
        let mut b = pizz(base * 0.25, 0.4);
        b.wait = 0.8;
        self.play(b);
    }

    /// The walking bass: root, fifth, sixth, fifth, a bar on the tonic, a bar on the fourth.
    fn bass(&mut self, sr: f32) {
        let level = self
            .bed
            .to(self.ears.bed.get().clamp(0.0, 1.0), 1.0 / (0.5 * sr));
        let pace = self.ears.pace.get().clamp(80.0, 200.0);
        self.beat += pace / 60.0 / sr;
        if self.beat >= 1.0 {
            self.beat -= 1.0;
            self.bar = (self.bar + 1) % 8;
            if level > 0.02 {
                const WALK: [f32; 8] = [0.0, 7.0, 9.0, 7.0, 5.0, 12.0, 9.0, 7.0];
                let hz = 65.41 * (WALK[self.bar] / 12.0).exp2();
                self.play(pizz(hz, 0.38 * level));
            }
        }
    }

    fn wings(&mut self, sr: f32) -> f32 {
        let mut y = 0.0;
        for s in 0..2 {
            let w = self.ears.wings[s].get().clamp(0.0, 1.0);
            let l = self.wing_level[s].to(w, 1.0 / (0.04 * sr));
            if l <= 0.0 {
                continue;
            }
            self.wing_phase[s] = (self.wing_phase[s] + (7.0 + 3.0 * s as f32) / sr).fract();
            let beat = fall(self.wing_phase[s], 0.06);
            let n = self.noise.white();
            y += self.wing[s].tick(n * beat, 700.0, 0.9, sr).band * l * 0.55;
        }
        y
    }
}

impl Synth for Band {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).max(8000.0);
        if let Ok(mut v) = self.hits.try_lock() {
            self.taken.extend(v.drain(..).take(MAX_HITS));
        }
        let mut taken = std::mem::take(&mut self.taken);
        for h in taken.drain(..) {
            self.take(h);
        }
        self.taken = taken;
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            self.bass(sr);
            let n = self.noise.white();
            let mut y = 0.0;
            for note in &mut self.notes {
                y += note.tick(sr, n);
            }
            for c in &mut self.calls {
                y += c.tick(sr, n);
            }
            y += self.wings(sr);
            let y = rest(soft(self.track.tick(y, sr) * 1.1));
            toy_kit::voice::put(frame, y, y);
        }
    }
}
