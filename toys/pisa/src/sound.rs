//! The sound, as an Italian cut-out short of 1964 carried it: a theatre orchestra playing an overture
//! of Rossini's on the film's 35 mm optical track (its band, its hiss). The orchestra plays the tower:
//! a Rossini crescendo, one figure repeated while more of the orchestra joins in, a part for each storey
//! that stands (pizzicato basses, then the violins, then a clarinet, then the side drums and timpani);
//! the snare drums of *La gazza ladra*'s overture roll as the tower nears falling. The tower's own bells
//! (seven, one for each note of a major scale) ring as each storey is set, and all seven peal when the
//! bell chamber goes on. The mason's mallet knocks on the stone, the drills grind in the sand, the clay
//! groans as the lean runs; when the ground gives way the orchestra stops, and the fall is a bass drum,
//! a cymbal and the bells' clatter.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Ear};
use toy_kit::Synth;

/// Something struck or begun, for the audio thread.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// One of the tower's bells (0 the largest, the scale's first note, to 6), this hard.
    Bell { degree: u8, vel: f32 },
    /// All seven, largest last.
    Peal,
    /// The mason's mallet on the stone.
    Mallet,
    /// A drill going in, north (-1) or south (1).
    Drill { side: f32 },
    /// The ground giving way.
    Gives,
    /// A storey striking the lawn, this hard (0 to 1); the chamber's bells clatter.
    Lands { vel: f32, bells: bool, pan: f32 },
    /// The curtain's cloth running on its rail.
    Curtain,
    /// The curtain call: a bell for each of the round's `n` storeys, rung as they are counted, then the
    /// bass drum and the cymbal; for a heap (`stood` false), its stones knocking as they bow, then the
    /// drum alone, softly.
    Bow { n: u8, stood: bool },
    /// The basses' pizzicato answering a push on the storey coming down (north lower, south higher).
    Nudge { pan: f32 },
    /// The side drums rolling for this long (the curtain coming down).
    Roll { secs: f32 },
}

/// What the simulation says the music should be, written each frame (lock-free).
#[derive(Default)]
pub struct Ears {
    /// storeys standing (the crescendo's parts)
    pub storeys: Ear,
    /// how near it is to falling, 0 to 1 (the snare's roll)
    pub danger: Ear,
    /// how fast the lean runs (the clay's groan), radians a second
    pub groan: Ear,
    /// 1 while the orchestra plays (a round standing), 0 once it fell
    pub playing: Ear,
    /// how fast the whole tower turns over on its low edge as it goes (radians a second): its stones'
    /// groan and creak, and the side drum's roll
    pub topple: Ear,
}

const MAX_HITS: usize = 48;
const MAX_NOTES: usize = 28;
const PARTS: usize = 7;

struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    pub ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                hits: Vec::with_capacity(MAX_HITS),
            })),
            ears: Arc::default(),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone(), self.ears.clone()))
    }
}

/// The bells' notes: a major scale on E, the largest bell lowest (Hz).
const BELLS: [f32; 7] = [164.8, 185.0, 207.7, 220.0, 246.9, 277.2, 311.1];

/// A sounding partial: a phasor turned each sample.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32, phase: f32) -> Partial {
        let w = TAU * freq.min(0.45 * rate) / rate;
        Partial {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau.max(1e-3) * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

/// A note of partials, its place left to right, waiting `wait` samples before it sounds; `attack`
/// samples of swell (a clarinet's breath; 0 for a struck note).
#[derive(Clone, Copy, Default)]
struct Note {
    parts: [Partial; PARTS],
    len: usize,
    pan: f32,
    wait: u32,
    attack: f32,
    age: f32,
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn band(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * w.cos() / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn pass(f: f32, rate: f32, high: bool) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
        let al = w.sin() / (2.0 * 0.707);
        let c = w.cos();
        let a0 = 1.0 + al;
        let (b0, b1) = if high {
            ((1.0 + c) / 2.0, -(1.0 + c))
        } else {
            ((1.0 - c) / 2.0, 1.0 - c)
        };
        Biquad {
            b: [b0 / a0, b1 / a0, b0 / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// The filters and bursts of noise: the snare (its wires and its shell), the cymbal, the drill, the
/// clay, the cloth, the track's band. All rebuilt for a rate in `prepare`.
#[derive(Default)]
struct Kit {
    wires: Biquad,
    shell: Biquad,
    cymbal: Biquad,
    drill: [Biquad; 2],
    clay: [Biquad; 2],
    cloth: Biquad,
    /// the stones grinding on one another as the tower goes over: two hollow resonances of the masonry
    creak: [Biquad; 2],
    /// the deep groan of the whole: a low band swept down as it turns
    groan: Biquad,
    band: [[Biquad; 2]; 2],
}

/// The orchestra's figure: a bar of eight quavers (scale degrees from E; 99 a rest) for the basses, the
/// violins and the clarinet.
const BASS: [i32; 8] = [0, 99, 4, 99, 0, 99, 4, 99];
const VIOLINS: [i32; 8] = [7, 9, 11, 9, 7, 11, 14, 11];
const CLARINET: [i32; 8] = [11, 12, 14, 12, 11, 9, 7, 9];
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

fn degree_hz(base: f32, d: i32) -> f32 {
    let oct = d.div_euclid(7);
    let st = MAJOR[d.rem_euclid(7) as usize] + 12 * oct;
    base * 2f32.powf(st as f32 / 12.0)
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    notes: Vec<Note>,
    kit: Kit,
    rate: f32,
    seed: u32,
    /// the figure's clock (quavers) and the last quaver played
    beat: f32,
    played: i64,
    /// envelopes of the noises: snare stroke, cymbal, drill (and its side), cloth, the bass drum
    snare: f32,
    roll: f32,
    cymbal: f32,
    drill: f32,
    drill_pan: f32,
    cloth: f32,
    drum: (f32, f32),
    mallet: f32,
    /// the clay's stick-slip: time to the next slip; the masonry's, as it topples
    slip: f32,
    crack: f32,
    /// the curtain call's drum and cymbal: samples until they strike, and whether the cymbal joins
    finale: u32,
    cymbal_too: bool,
    /// seconds of the side drums' roll left
    rolling: f32,
    loud: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        Voice {
            shared,
            ears,
            pending: Vec::with_capacity(MAX_HITS),
            notes: Vec::with_capacity(MAX_NOTES),
            kit: Kit::default(),
            rate: 0.0,
            seed: 0x1173_0b11,
            beat: 0.0,
            played: -1,
            snare: 0.0,
            roll: 0.0,
            cymbal: 0.0,
            drill: 0.0,
            drill_pan: 0.0,
            cloth: 0.0,
            drum: (0.0, 0.0),
            mallet: 0.0,
            slip: 0.0,
            crack: 0.0,
            finale: 0,
            cymbal_too: true,
            rolling: 0.0,
            loud: 0.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn build(&mut self, rate: f32) {
        self.rate = rate;
        self.kit = Kit {
            wires: Biquad::band(3800.0, 0.9, rate),
            shell: Biquad::band(190.0, 6.0, rate),
            cymbal: Biquad::pass(5200.0, rate, true),
            drill: [
                Biquad::band(320.0, 3.0, rate),
                Biquad::band(1300.0, 4.0, rate),
            ],
            clay: [
                Biquad::band(95.0, 8.0, rate),
                Biquad::band(230.0, 7.0, rate),
            ],
            cloth: Biquad::band(2400.0, 0.7, rate),
            creak: [
                Biquad::band(540.0, 14.0, rate),
                Biquad::band(910.0, 11.0, rate),
            ],
            groan: Biquad::band(70.0, 5.0, rate),
            band: [[
                Biquad::pass(70.0, rate, true),
                Biquad::pass(7500.0, rate, false),
            ]; 2],
        };
    }

    fn push(&mut self, n: Note) {
        if self.notes.len() >= MAX_NOTES {
            let old = (0..self.notes.len())
                .max_by(|&a, &b| self.notes[a].age.total_cmp(&self.notes[b].age))
                .unwrap_or(0);
            self.notes.swap_remove(old);
        }
        self.notes.push(n);
    }

    /// A bell: a church bell's partials (the hum an octave down, the prime, the minor third, the fifth,
    /// the nominal an octave up), the low ones ringing longest.
    fn bell(&mut self, f: f32, vel: f32, pan: f32, wait: u32) {
        let ring = [
            (0.5, 0.5, 5.0),
            (1.0, 0.8, 3.6),
            (1.2, 0.45, 2.6),
            (1.5, 0.3, 2.0),
            (2.0, 0.6, 1.8),
            (2.52, 0.22, 1.0),
            (3.0, 0.15, 0.7),
        ];
        let mut parts = [Partial::default(); PARTS];
        for (p, &(r, a, tau)) in parts.iter_mut().zip(&ring) {
            let ph = self.noise() * 3.1;
            *p = Partial::new(f * r, a * vel * 0.07, tau, self.rate, ph);
        }
        self.push(Note {
            parts,
            len: PARTS,
            pan,
            wait,
            attack: 0.0,
            age: 0.0,
        });
    }

    /// A plucked string (`tau` its ring) or, with `breath`, a clarinet's reedy odd partials swelling in.
    fn string(&mut self, f: f32, vel: f32, pan: f32, tau: f32, breath: bool) {
        let mut parts = [Partial::default(); PARTS];
        let mut len = 0;
        for k in 1..=5 {
            let kf = k as f32;
            if breath && k % 2 == 0 {
                continue;
            }
            let amp = vel * 0.06 / kf.powf(if breath { 1.0 } else { 0.8 });
            parts[len] = Partial::new(f * kf, amp, tau / kf.sqrt(), self.rate, 0.0);
            len += 1;
        }
        self.push(Note {
            parts,
            len,
            pan,
            wait: 0,
            attack: if breath { 0.03 * self.rate } else { 0.0 },
            age: 0.0,
        });
    }

    /// A block of stone knocked on stone: a short, low, inharmonic thud.
    fn stone(&mut self, f: f32, vel: f32, pan: f32, wait: u32) {
        let ring = [(1.0, 1.0, 0.16), (1.73, 0.5, 0.09), (2.61, 0.3, 0.05)];
        let mut parts = [Partial::default(); PARTS];
        for (p, &(r, a, tau)) in parts.iter_mut().zip(&ring) {
            *p = Partial::new(f * r, a * vel * 0.12, tau, self.rate, 0.0);
        }
        self.push(Note {
            parts,
            len: ring.len(),
            pan,
            wait,
            attack: 0.0,
            age: 0.0,
        });
    }

    fn take_hits(&mut self) {
        // never wait on the game's thread here: if it holds the list, its hits come next block
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Bell { degree, vel } => {
                    let d = degree.min(6) as usize;
                    self.bell(BELLS[d], vel, 0.2, 0);
                }
                Hit::Peal => {
                    for (k, d) in (0..7).rev().enumerate() {
                        let wait = (k as f32 * 0.26 * self.rate) as u32;
                        self.bell(BELLS[d], 0.9, 0.15, wait);
                    }
                }
                Hit::Mallet => self.mallet = 1.0,
                Hit::Drill { side } => {
                    self.drill = 1.0;
                    self.drill_pan = side * 0.5;
                }
                Hit::Gives => {
                    self.drum = (1.0, 0.0);
                    self.roll = 1.0;
                }
                Hit::Lands { vel, bells, pan } => {
                    self.drum = (self.drum.0.max(vel), 0.0);
                    self.cymbal = self.cymbal.max(vel * 0.8);
                    if bells {
                        for d in 0..7 {
                            let wait = (self.noise().abs() * 0.4 * self.rate) as u32;
                            let f = BELLS[d] * (1.0 + 0.02 * self.noise());
                            self.bell(f, 0.5, pan, wait);
                        }
                    }
                }
                Hit::Curtain => self.cloth = 1.0,
                Hit::Bow { n, stood } => {
                    // timed to the numerals as they are cut out, or the heap's stones as they bow
                    // (`call.rs`): the first after 0.13 s, the count over 1.4 s; past seven the bells come
                    // round an octave up
                    let n = n.max(1) as usize;
                    for k in 0..n {
                        let at = 0.13 + 1.38 * k as f32 / n as f32;
                        let pan = -0.2 + 0.4 * k as f32 / n as f32;
                        let wait = (at * self.rate) as u32;
                        if stood {
                            let f = BELLS[k % 7] * if k >= 7 { 2.0 } else { 1.0 };
                            self.bell(f, 0.8, pan, wait);
                        } else {
                            self.stone(110.0 - 4.0 * k as f32, 0.8, pan, wait);
                        }
                    }
                    self.finale = (1.65 * self.rate) as u32;
                    self.cymbal_too = stood;
                }
                Hit::Nudge { pan } => {
                    let d = if pan < 0.0 { 0 } else { 4 };
                    self.string(degree_hz(82.4, d), 0.9, pan, 0.3, false);
                    self.string(degree_hz(164.8, d), 0.5, pan, 0.2, false);
                }
                Hit::Roll { secs } => self.rolling = secs.clamp(0.0, 4.0),
            }
        }
        self.pending.clear();
    }

    /// The orchestra's next quaver, if one is due: the parts the storeys standing call for.
    fn figure(&mut self, dt: f32) {
        let playing = self.ears.playing.get() > 0.5;
        let n = self.ears.storeys.get();
        // the tempo quickens a little as the tower climbs
        self.beat += dt * (4.2 + 0.12 * n.min(12.0));
        let q = self.beat.floor() as i64;
        if q == self.played {
            return;
        }
        self.played = q;
        if !playing || n < 1.0 {
            return;
        }
        let i = q.rem_euclid(8) as usize;
        let loud = 0.35 + 0.06 * n.min(12.0);
        if BASS[i] != 99 {
            self.string(degree_hz(82.4, BASS[i]), loud * 1.2, -0.3, 0.35, false);
        }
        if n >= 4.0 {
            self.string(degree_hz(164.8, VIOLINS[i]), loud * 0.8, 0.35, 0.25, false);
        }
        if n >= 6.0 && i.is_multiple_of(2) {
            self.string(degree_hz(164.8, CLARINET[i]), loud * 0.9, -0.1, 0.5, true);
        }
        if n >= 8.0 && i % 2 == 1 {
            self.snare = self.snare.max(0.5 * loud);
        }
        if n >= 8.0 && i.is_multiple_of(4) {
            self.drum = (self.drum.0.max(0.35 * loud), 0.0);
        }
    }

    /// The drums, the cymbal, the drill, the cloth, the mallet and the clay: one sample of each.
    fn noises(&mut self, danger: f32, groan: f32, topple: f32) -> [f32; 2] {
        let sr = self.rate;
        let w = self.noise();
        // the snare roll: strokes ever closer and louder as it nears falling, and through its going over
        // a roll swelling to the crash, as an overture's drums carry a crescendo to its last chord
        let going = (topple * 1.2).min(1.0);
        self.rolling = (self.rolling - 1.0 / sr).max(0.0);
        let curtain = self.rolling > 0.0;
        let roll_rate = if curtain {
            26.0
        } else {
            10.0 + 18.0 * danger + 14.0 * going
        };
        self.roll = (self.roll - roll_rate / sr).max(0.0);
        let standing = danger > 0.25 && self.ears.playing.get() > 0.5;
        if self.roll <= 0.0 && (standing || topple > 0.0 || curtain) {
            self.roll = 1.0;
            let v = if curtain {
                // a crescendo into the bow
                0.3 + 0.4 * (1.0 - self.rolling / 1.0).clamp(0.0, 1.0)
            } else if topple > 0.0 {
                0.35 + 0.5 * going
            } else {
                (danger - 0.2) * 0.9
            };
            self.snare = self.snare.max(v);
        }
        if self.finale > 0 {
            self.finale -= 1;
            if self.finale == 0 {
                if self.cymbal_too {
                    self.drum = (0.9, 0.0);
                    self.cymbal = 0.8;
                } else {
                    self.drum = (0.5, 0.0);
                }
            }
        }
        self.snare = rest(self.snare * (1.0 - 28.0 / sr));
        let wires = self.kit.wires.run(w) * self.snare * 0.55;
        let shell = self.kit.shell.run(w) * self.snare * 2.0;
        self.cymbal = rest(self.cymbal * (1.0 - 1.1 / sr));
        let cym = self.kit.cymbal.run(w) * self.cymbal * 0.3;
        let (amp, ph) = self.drum;
        let f = 48.0 + 40.0 * amp;
        let drum = (TAU * ph).sin() * amp * 0.5;
        self.drum = (rest(amp * (1.0 - 6.0 / sr)), (ph + f / sr).fract());
        self.drill = rest(self.drill * (1.0 - 1.6 / sr));
        let grind = (1.0 + (TAU * self.beat * 2.0).sin()) * 0.5;
        let dr =
            (self.kit.drill[0].run(w) * 0.8 + self.kit.drill[1].run(w) * 0.3) * self.drill * grind;
        self.cloth = rest(self.cloth * (1.0 - 2.2 / sr));
        let cloth = self.kit.cloth.run(w) * self.cloth * 0.2;
        // the mallet: a knock of wood on marble, a click and a short low thud
        self.mallet = rest(self.mallet * (1.0 - 60.0 / sr));
        let knock = self.mallet * self.mallet * (w * 0.15 + (TAU * self.mallet * 9.0).sin() * 0.25);
        // the clay: stick-slip pulses, closer together the faster the lean runs
        self.slip -= 1.0 / sr;
        let mut pulse = 0.0;
        let g = (groan.abs() * 60.0).min(1.0);
        if self.slip <= 0.0 && g > 0.05 {
            pulse = g * (0.6 + 0.4 * w);
            self.slip = 0.02 + 0.06 * (1.0 - g) * (0.5 + 0.5 * w.abs());
        }
        let clay = self.kit.clay[0].run(pulse) * 0.9 + self.kit.clay[1].run(pulse) * 0.4;
        let mid = wires + shell + drum + knock + clay + self.going_over(topple, w);
        let l = mid + cym * 0.9 + dr * (0.5 - self.drill_pan) + cloth;
        let r = mid + cym * 1.1 + dr * (0.5 + self.drill_pan) + cloth;
        [l, r]
    }

    /// The tower going over: its masonry creaking, joint by joint, faster as it turns, and the whole
    /// groaning low.
    fn going_over(&mut self, topple: f32, w: f32) -> f32 {
        if topple <= 0.0 {
            return rest(
                self.kit.creak[0].run(0.0) + self.kit.creak[1].run(0.0) + self.kit.groan.run(0.0),
            );
        }
        let sr = self.rate;
        let g = (0.35 + topple).min(1.4);
        self.crack -= 1.0 / sr;
        let mut pulse = 0.0;
        if self.crack <= 0.0 {
            pulse = (0.5 + 0.5 * w.abs()) * g;
            self.crack = (0.09 - 0.05 * g.min(1.0)) * (0.4 + 0.9 * w.abs());
        }
        let creak = self.kit.creak[0].run(pulse) * 1.6 + self.kit.creak[1].run(pulse) * 0.9;
        let groan = self.kit.groan.run(w) * 0.9 * g;
        creak + groan
    }

    fn notes(&mut self) -> [f32; 2] {
        let mut out = [0.0; 2];
        let rate = self.rate;
        let mut i = 0;
        while i < self.notes.len() {
            let n = &mut self.notes[i];
            if n.wait > 0 {
                n.wait -= 1;
                i += 1;
                continue;
            }
            n.age += 1.0 / rate;
            let swell = if n.attack > 0.0 {
                (n.age * rate / n.attack).min(1.0)
            } else {
                1.0
            };
            let mut x = 0.0;
            let mut amp = 0.0;
            for p in &mut n.parts[..n.len] {
                x += p.tick();
                amp += p.re.abs() + p.im.abs();
            }
            x *= swell;
            out[0] += x * (0.5 - 0.4 * n.pan);
            out[1] += x * (0.5 + 0.4 * n.pan);
            if amp < 1e-5 && n.age > 0.05 {
                self.notes.swap_remove(i);
            } else {
                i += 1;
            }
        }
        out
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 {
            self.build(rate as f32);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        if (rate - self.rate).abs() > 0.5 {
            // (a rate the device never told us of: rebuilt here, which allocates nothing)
            self.build(rate);
        }
        self.take_hits();
        let danger = self.ears.danger.get().clamp(0.0, 1.0);
        let groan = self.ears.groan.get();
        let topple = self.ears.topple.get().max(0.0);
        let ch = channels.max(1);
        let dt = 1.0 / rate;
        for frame in out.chunks_mut(ch) {
            self.figure(dt);
            let a = self.notes();
            let b = self.noises(danger, groan, topple);
            // the 35 mm optical track: its band and its faint ground noise
            let hiss = self.noise() * 0.002;
            let mut lr = [a[0] + b[0] + hiss, a[1] + b[1] + hiss];
            for (k, v) in lr.iter_mut().enumerate() {
                let x = self.kit.band[k][0].run(*v);
                let y = self.kit.band[k][1].run(x);
                *v = (y * 4.5).tanh() * 0.62;
            }
            self.loud = rest(self.loud * 0.999 + lr[0].abs() * 0.001);
            match frame.len() {
                1 => frame[0] = 0.5 * (lr[0] + lr[1]),
                _ => {
                    frame[0] = lr[0];
                    frame[1] = lr[1];
                    for x in frame.iter_mut().skip(2) {
                        *x = 0.0;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rings_and_stays_finite() {
        let s = Sound::default();
        let mut v = s.synth();
        v.prepare(48_000.0);
        s.ears.storeys.set(9.0);
        s.ears.playing.set(1.0);
        s.ears.danger.set(0.8);
        s.hit(Hit::Peal);
        s.hit(Hit::Gives);
        s.hit(Hit::Lands {
            vel: 1.0,
            bells: true,
            pan: 0.3,
        });
        let mut buf = vec![0.0f32; 2 * 48_000];
        v.render(&mut buf, 2, 48_000.0);
        assert!(buf.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        assert!(buf.iter().map(|x| x.abs()).fold(0.0, f32::max) > 0.05);
    }
}
