//! The jinta: the little street band of Meiji and Taishō Tokyo (a cornet, a clarinet, drums) that played
//! marches, polkas and waltzes outside circuses and cinemas to draw the crowd in, heard here as from the
//! pavement, through the doors: a narrow band, a little out of tune with itself. It plays a waltz in the
//! yona-nuki minor (the minor scale without its fourth and seventh, la ti do mi fa), as "Utsukushiki Tennen"
//! (Tanaka Hozumi, 1902), the tune every jinta played, is said to be; the tune here is our own, not his.
//!
//! The game drives it: it falls quiet for the call, comes in on its last word, plays while the tops fight,
//! a cornet's flourish for a round won and its cadence for a match.

use toy_kit::voice::{rest, sine, Noise, Svf};

/// The waltz's tune: (semitones above A3, beats), a rest when the note is below -50; 17 bars of three.
const TUNE: [(i32, f32); 35] = [
    (7, 2.0),
    (8, 1.0),
    (7, 1.0),
    (3, 1.0),
    (2, 1.0),
    (0, 3.0),
    (2, 1.0),
    (3, 1.0),
    (7, 1.0),
    (8, 2.0),
    (7, 1.0),
    (3, 1.0),
    (2, 1.0),
    (0, 1.0),
    (2, 3.0),
    (7, 2.0),
    (7, 1.0),
    (12, 2.0),
    (14, 1.0),
    (12, 1.0),
    (8, 1.0),
    (7, 1.0),
    (8, 2.0),
    (7, 1.0),
    (3, 3.0),
    (2, 1.0),
    (3, 1.0),
    (7, 1.0),
    (8, 1.0),
    (7, 1.0),
    (3, 1.0),
    (2, 2.0),
    (3, 1.0),
    (0, 3.0),
    // (and round again, after a bar of afterbeats)
    (-99, 3.0),
];

/// Each bar's chord: its root (semitones above A2) and its third and fifth above the root.
const CHORDS: [(i32, i32, i32); 17] = [
    (0, 3, 7),
    (0, 3, 7),
    (0, 3, 7),
    (7, 4, 7),
    (5, 3, 7),
    (0, 3, 7),
    (7, 4, 7),
    (7, 4, 7),
    (0, 3, 7),
    (5, 3, 7),
    (5, 3, 7),
    (0, 3, 7),
    (7, 4, 7),
    (0, 3, 7),
    (7, 4, 7),
    (0, 3, 7),
    (0, 3, 7),
];

const A2: f32 = 110.0;
const BPM: f32 = 152.0;
/// Beats round the tune.
const LOOP: f32 = 51.0;
/// The most notes in a flourish.
const FLOURISH: usize = 9;

fn hz(semis: i32, base: f32) -> f32 {
    base * 2f32.powf(semis as f32 / 12.0)
}

#[derive(Default, Clone, Copy)]
struct Reed {
    phase: f32,
    hz: f32,
    age: f32,
    len: f32,
    amp: f32,
}

#[derive(Default, Clone, Copy)]
struct Drum {
    phase: f32,
    age: f32,
    amp: f32,
}

pub struct Band {
    /// Beats into the tune (3 a bar), and whether it plays.
    beat: f32,
    pub playing: bool,
    /// How loud (0..1) it is let be: quieter under the tops.
    pub level: f32,
    gain: f32,
    note: usize,
    note_left: f32,
    clarinet: Reed,
    cornet: [Reed; 3],
    bass: Reed,
    kick: Drum,
    snare: Drum,
    cymbal: Drum,
    flourish: [Reed; FLOURISH],
    flourish_at: f32,
    /// Whether the flourish is the match's fanfare.
    grand: bool,
    noise: Noise,
    door: [Svf; 2],
    wow: f32,
}

impl Default for Band {
    fn default() -> Band {
        Band::new()
    }
}

impl Band {
    pub fn new() -> Band {
        Band {
            beat: 0.0,
            playing: false,
            level: 0.6,
            gain: 0.0,
            note: 0,
            note_left: 0.0,
            clarinet: Reed::default(),
            cornet: [Reed::default(); 3],
            bass: Reed::default(),
            kick: Drum::default(),
            snare: Drum::default(),
            cymbal: Drum::default(),
            flourish: [Reed::default(); FLOURISH],
            flourish_at: f32::INFINITY,
            grand: false,
            noise: Noise::new(0x7a1a),
            door: [Svf::default(); 2],
            wow: 0.0,
        }
    }

    /// From the top of the tune, on its downbeat.
    pub fn strike_up(&mut self) {
        self.playing = true;
        self.beat = 0.0;
        self.note = 0;
        self.note_left = 0.0;
        self.cymbal = Drum {
            phase: 0.0,
            age: 0.0,
            amp: 0.6,
        };
    }

    pub fn stop(&mut self) {
        self.playing = false;
    }

    /// The cornet's flourish (a round won), or with `cadence` the match's fanfare: the snare rolling under
    /// a call of three and a long note, then a run up to the top, held over its chord, the cymbal and the
    /// bass drum on it.
    pub fn flourish(&mut self, cadence: bool) {
        // (semitones above A3, when, how long, how loud)
        const ROUND: [(i32, f32, f32, f32); 4] = [
            (12, 0.0, 0.1, 0.5),
            (15, 0.11, 0.1, 0.5),
            (19, 0.22, 0.1, 0.5),
            (24, 0.33, 0.7, 0.5),
        ];
        const MATCH: [(i32, f32, f32, f32); 9] = [
            (7, 0.0, 0.08, 0.5),
            (7, 0.13, 0.08, 0.5),
            (7, 0.26, 0.08, 0.5),
            (12, 0.39, 0.32, 0.55),
            (15, 0.8, 0.09, 0.5),
            (19, 0.92, 0.09, 0.5),
            (24, 1.04, 1.5, 0.6),
            (15, 1.04, 1.5, 0.3),
            (19, 1.04, 1.5, 0.3),
        ];
        let notes: &[(i32, f32, f32, f32)] = if cadence { &MATCH } else { &ROUND };
        self.flourish = [Reed::default(); FLOURISH];
        for (k, &(n, at, len, amp)) in notes.iter().enumerate() {
            self.flourish[k] = Reed {
                phase: 0.0,
                hz: hz(n, A2 * 2.0) * (1.0 + 0.004 * k as f32),
                age: -at,
                len,
                amp,
            };
        }
        self.flourish_at = 0.0;
        self.grand = cadence;
        if cadence {
            self.playing = false;
        }
    }

    /// The match's fanfare's drums: a snare roll swelling to the top note, then the crash on it.
    fn fanfare_drums(&mut self, before: f32) {
        let now = self.flourish_at;
        let step = 1.0 / 18.0;
        if now < 0.98 && (now / step).floor() != (before / step).floor() {
            self.snare = Drum {
                phase: 0.0,
                age: 0.0,
                amp: 0.25 + 0.55 * now,
            };
        }
        if before < 1.04 && now >= 1.04 {
            self.cymbal = Drum {
                phase: 0.0,
                age: 0.0,
                amp: 1.0,
            };
            self.kick = Drum {
                phase: 0.0,
                age: 0.0,
                amp: 1.0,
            };
        }
    }

    fn next_beat(&mut self) {
        let bar = (self.beat / 3.0) as usize % CHORDS.len();
        let in_bar = (self.beat % 3.0).round() as i32;
        let (root, third, fifth) = CHORDS[bar];
        if in_bar == 0 {
            self.kick = Drum {
                phase: 0.0,
                age: 0.0,
                amp: 0.9,
            };
            self.bass = Reed {
                phase: 0.0,
                hz: hz(root - 12, A2),
                age: 0.0,
                len: 0.32,
                amp: 0.7,
            };
        } else {
            self.snare = Drum {
                phase: 0.0,
                age: 0.0,
                amp: 0.35,
            };
            for (k, n) in [root + third, root + fifth, root + 12].iter().enumerate() {
                self.cornet[k] = Reed {
                    phase: self.cornet[k].phase,
                    hz: hz(*n, A2) * 1.004,
                    age: 0.0,
                    len: 0.16,
                    amp: 0.32,
                };
            }
        }
    }

    fn next_note(&mut self) {
        let (n, beats) = TUNE[self.note % TUNE.len()];
        self.note = (self.note + 1) % TUNE.len();
        self.note_left += beats;
        if n > -50 {
            // the clarinet a hair sharp of the cornet
            self.clarinet = Reed {
                phase: self.clarinet.phase,
                hz: hz(n, A2 * 2.0) * 1.009,
                age: 0.0,
                len: beats * 60.0 / BPM * 0.92,
                amp: 0.55,
            };
        }
    }

    /// One sample.
    pub fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let target = if self.playing { self.level } else { 0.0 };
        self.gain += (target - self.gain) * (dt * 4.0).min(1.0);
        self.gain = rest(self.gain);
        if self.playing {
            let before = self.beat;
            self.beat += dt * BPM / 60.0;
            if self.beat.floor() != before.floor() || before == 0.0 && self.note_left <= 0.0 {
                self.next_beat();
            }
            if self.beat >= self.note_left {
                self.next_note();
            }
            if self.beat >= LOOP {
                self.beat -= LOOP;
                self.note_left -= LOOP;
            }
        }
        self.wow += dt * 0.6;
        self.wow -= self.wow.floor();
        let wow = 1.0 + 0.003 * sine(self.wow);
        let mut x = 0.0;
        x += clarinet(&mut self.clarinet, dt, wow, &mut self.noise);
        for c in &mut self.cornet {
            x += cornet(c, dt, wow);
        }
        x += cornet(&mut self.bass, dt, wow) * 1.2;
        let drums = kick(&mut self.kick, dt)
            + snare(&mut self.snare, dt, &mut self.noise)
            + cymbal(&mut self.cymbal, dt, &mut self.noise);
        // the fanfare's drums play on with the band stopped
        let fanfare = self.grand && self.flourish_at.is_finite();
        let band = (x + if fanfare { 0.0 } else { drums }) * self.gain;
        let mut fl = 0.0;
        if self.flourish_at.is_finite() {
            let before = self.flourish_at;
            self.flourish_at += dt;
            for f in &mut self.flourish {
                fl += cornet(f, dt, wow);
            }
            if self.grand {
                self.fanfare_drums(before);
                fl += drums;
            }
            if self.flourish_at > if self.grand { 3.2 } else { 2.0 } {
                self.flourish_at = f32::INFINITY;
            }
        }
        // heard through the cinema's doors: the lows and the highs both lost
        let y = band + fl * 0.8;
        let lo = self.door[0].tick(y, 3400.0, 0.7, sr).low;
        self.door[1].tick(lo, 240.0, 0.7, sr).high
    }
}

fn env(r: &Reed, attack: f32, release: f32) -> f32 {
    if r.age < 0.0 || r.amp <= 0.0 {
        return 0.0;
    }
    let a = (r.age / attack).min(1.0);
    let tail = if r.age > r.len {
        (-(r.age - r.len) / release).exp()
    } else {
        1.0
    };
    a * tail
}

fn clarinet(r: &mut Reed, dt: f32, wow: f32, noise: &mut Noise) -> f32 {
    let e = env(r, 0.03, 0.06);
    r.age += dt;
    if e < 1e-4 {
        return 0.0;
    }
    let vib = 1.0 + 0.004 * sine(r.age * 5.2);
    r.phase += r.hz * vib * wow * dt;
    r.phase -= r.phase.floor();
    let p = r.phase;
    // a stopped pipe: the odd harmonics
    let tone = sine(p) + 0.42 * sine(3.0 * p) + 0.22 * sine(5.0 * p) + 0.1 * sine(7.0 * p);
    (tone + 0.04 * noise.white()) * e * r.amp * 0.5
}

fn cornet(r: &mut Reed, dt: f32, wow: f32) -> f32 {
    let e = env(r, 0.012, 0.05);
    r.age += dt;
    if e < 1e-4 {
        return 0.0;
    }
    r.phase += r.hz * wow * dt;
    r.phase -= r.phase.floor();
    let p = r.phase;
    // brass: every harmonic, brighter as it speaks
    let bright = 0.5 + 0.5 * (-r.age * 8.0).exp();
    let mut tone = 0.0;
    let mut w = 1.0;
    for h in 1..=7 {
        tone += w * sine(h as f32 * p);
        w *= 0.55 + 0.25 * bright;
    }
    tone * e * r.amp * 0.3
}

fn kick(d: &mut Drum, dt: f32) -> f32 {
    if d.amp <= 0.0 || d.age > 0.6 {
        return 0.0;
    }
    let f = 58.0 + 40.0 * (-d.age * 25.0).exp();
    d.phase += f * dt;
    d.phase -= d.phase.floor();
    let x = sine(d.phase) * (-d.age / 0.18).exp() * d.amp;
    d.age += dt;
    x
}

fn snare(d: &mut Drum, dt: f32, noise: &mut Noise) -> f32 {
    if d.amp <= 0.0 || d.age > 0.4 {
        return 0.0;
    }
    d.phase += 190.0 * dt;
    d.phase -= d.phase.floor();
    let x = (0.5 * sine(d.phase) + noise.white()) * (-d.age / 0.07).exp() * d.amp * 0.4;
    d.age += dt;
    x
}

fn cymbal(d: &mut Drum, dt: f32, noise: &mut Noise) -> f32 {
    if d.amp <= 0.0 || d.age > 2.5 {
        return 0.0;
    }
    let n = noise.white();
    let hi = n - d.phase;
    d.phase = n;
    let x = hi * (-d.age / 0.7).exp() * d.amp * 0.25;
    d.age += dt;
    x
}
