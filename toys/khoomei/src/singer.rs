//! The singers: what their folds and mouths do, frame by frame, and what the sound and the picture are
//! told of it.
//!
//! Left alone, the first singer sings phrases the way Tuvan melodies are made, "by isolating the 6th, 7th,
//! 8th, 9th, 10th, 12th and 13th partial" (Wikipedia, Tuvan throat singing): sygyt high and whistled,
//! khoomei lower and softer, kargyraa an octave down on the false folds, a breath between phrases; the
//! second sometimes holds a kargyraa drone under him. A finger takes a singer's mouth: its height is the
//! focus, which can only ever pick out a harmonic of the drone (a filter over the folds' harmonics, so
//! nothing it does is out of tune); held still, the mouth settles on the nearest harmonic, as a singer's
//! does. On the ground, it is kargyraa, the finger's height its vowel.

use crate::sound::Ears;
use crate::tract::{self, Glottis, Mouth, Rules, F0};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Sygyt,
    Khoomei,
    Kargyraa,
}

/// A phrase: its style and its notes (harmonic of the drone, or of the undertone in kargyraa; beats).
type Phrase = (Style, &'static [(f32, f32)]);

const PHRASES: [Phrase; 4] = [
    (
        Style::Sygyt,
        &[
            (8.0, 2.0),
            (9.0, 1.0),
            (10.0, 3.0),
            (9.0, 1.0),
            (8.0, 1.0),
            (6.0, 2.0),
            (8.0, 4.0),
            (9.0, 1.0),
            (10.0, 1.0),
            (12.0, 2.0),
            (10.0, 1.0),
            (9.0, 1.0),
            (8.0, 5.0),
        ],
    ),
    (
        Style::Kargyraa,
        &[
            (6.0, 2.0),
            (8.0, 2.0),
            (10.0, 3.0),
            (8.0, 1.0),
            (6.0, 2.0),
            (5.0, 2.0),
            (6.0, 4.0),
            (8.0, 2.0),
            (6.0, 5.0),
        ],
    ),
    (
        Style::Khoomei,
        &[
            (6.0, 2.0),
            (8.0, 2.0),
            (9.0, 2.0),
            (8.0, 1.0),
            (6.0, 1.0),
            (5.0, 2.0),
            (6.0, 3.0),
            (8.0, 2.0),
            (9.0, 1.0),
            (10.0, 2.0),
            (9.0, 1.0),
            (8.0, 1.0),
            (6.0, 5.0),
        ],
    ),
    (
        Style::Sygyt,
        &[
            (12.0, 2.0),
            (13.0, 1.0),
            (12.0, 1.0),
            (10.0, 2.0),
            (9.0, 2.0),
            (8.0, 3.0),
            (9.0, 1.0),
            (10.0, 2.0),
            (8.0, 2.0),
            (6.0, 3.0),
            (7.0, 1.0),
            (8.0, 6.0),
        ],
    ),
];

/// A beat of the phrases (s).
const BEAT: f64 = 0.3;
/// The drone before the mouth focuses, the release, the inhale (s).
const ONSET: f64 = 0.7;
pub const RELEASE: f64 = 0.45;
const INHALE: f64 = 1.1;
/// After the last finger lets go, the singers wait this long before singing again (s).
const WAIT: f64 = 2.6;

/// The mouth's settled sharpness for a focus in the sky: khoomei soft below 1 kHz, sygyt's whistle above.
pub fn sharp_for(focus: f32) -> f32 {
    let t = ((focus - 900.0) / 500.0).clamp(0.0, 1.0);
    0.68 + 0.32 * t * t * (3.0 - 2.0 * t)
}

/// A finger on a singer's mouth.
#[derive(Clone, Copy, Debug)]
pub struct Finger {
    pub id: u64,
    /// the height's frequency (Hz) and whether it is on the ground (kargyraa)
    pub hz: f32,
    pub ground: bool,
    /// how fast the height has been moving (Hz/s, smoothed) and since when it is still (s)
    pub speed: f32,
    pub still: f64,
}

/// One singer's state.
#[derive(Clone, Debug)]
pub struct Singer {
    pub mouth: Mouth,
    pub amp: f32,
    pub breath: f32,
    pub f0: f32,
    pub finger: Option<Finger>,
    /// time since the finger let go (s), for the release
    pub since_up: f64,
    /// lungs: 1 full, falling while singing
    pub lungs: f32,
    /// the mouth's focus as it moves (smoothed toward the harmonic)
    settle: f32,
}

impl Singer {
    fn new() -> Singer {
        Singer {
            mouth: Mouth {
                focus: F0 * 8.0,
                sharp: 0.0,
                karg: 0.0,
            },
            amp: 0.0,
            breath: 0.0,
            f0: F0,
            finger: None,
            since_up: 99.0,
            lungs: 1.0,
            settle: 0.0,
        }
    }

    /// The mouth a finger asks for now.
    fn follow(&mut self, f: Finger, rules: Rules, dt: f32) {
        if f.ground {
            self.mouth = Mouth {
                focus: f.hz,
                sharp: 0.15,
                karg: 1.0,
            };
            return;
        }
        // held still, the mouth finds the nearest harmonic; moving, it slides through them
        let h = (f.hz / F0).round().max(2.0) * F0;
        let want = if rules.folds {
            (1.0 - (-(f.still as f32) / 0.12).exp()) * (-(f.speed / 900.0)).exp()
        } else {
            0.0
        };
        self.settle += (want - self.settle) * (1.0 - (-dt / 0.06).exp());
        let focus = f.hz + (h - f.hz) * self.settle;
        self.mouth = Mouth {
            focus,
            sharp: sharp_for(focus),
            karg: 0.0,
        };
    }
}

/// Where the singers are in their own phrases.
#[derive(Clone, Debug, Default)]
struct Script {
    phrase: usize,
    /// time into the phrase (s), negative while inhaling before it
    t: f64,
}

pub struct Choir {
    pub s: [Singer; 2],
    script: Script,
    /// time since every finger let go (s)
    alone: f64,
    pub rules: Rules,
    /// the half-harmonic combs' levels (dB), index k for k·F0/2
    pub combs: [f32; 34],
    /// how much of each comb is the second singer's (0..1), so his strips can be cut his own way
    pub second: [f32; 34],
    /// the singers' each loudness for the picture (0..1)
    pub heard: [f32; 2],
    spectrum: [f32; 40],
}

/// The level of a mouth's sound, and each harmonic's (linear).
struct Level {
    gain: f32,
}

impl Default for Choir {
    fn default() -> Choir {
        Choir::new()
    }
}

impl Choir {
    pub fn new() -> Choir {
        let mut c = Choir {
            s: [Singer::new(), Singer::new()],
            script: Script {
                phrase: 0,
                t: ONSET + 1.2,
            },
            alone: 99.0,
            rules: Rules::default(),
            combs: [-90.0; 34],
            second: [0.0; 34],
            heard: [0.0; 2],
            spectrum: [0.0; 40],
        };
        // it opens singing: a second into its first phrase
        c.run_script(0.0);
        c
    }

    pub fn fingers(&self) -> usize {
        self.s.iter().filter(|s| s.finger.is_some()).count()
    }

    /// A finger comes down: the first free singer is its.
    pub fn down(&mut self, f: Finger) -> Option<usize> {
        let i = self.s.iter().position(|s| s.finger.is_none())?;
        let s = &mut self.s[i];
        s.finger = Some(f);
        s.settle = 0.0;
        s.f0 = F0;
        s.since_up = 0.0;
        s.breath = 0.0;
        s.lungs = s.lungs.max(0.6);
        s.follow(f, self.rules, 0.0);
        s.amp = 1.0;
        self.alone = 0.0;
        Some(i)
    }

    pub fn moved(&mut self, id: u64, hz: f32, ground: bool, dt: f32) {
        let rules = self.rules;
        for s in &mut self.s {
            if let Some(f) = s.finger.as_mut().filter(|f| f.id == id) {
                let v = (hz - f.hz).abs() / dt.max(1e-3);
                f.speed += (v - f.speed) * 0.5;
                if (hz - f.hz).abs() > 6.0 || ground != f.ground {
                    f.still = 0.0;
                }
                f.hz = hz;
                f.ground = ground;
                let f = *f;
                s.follow(f, rules, 0.0);
            }
        }
    }

    pub fn up(&mut self, id: u64) {
        for s in &mut self.s {
            if s.finger.is_some_and(|f| f.id == id) {
                s.finger = None;
                s.since_up = 0.0;
            }
        }
    }

    /// The singers' next `dt` seconds.
    pub fn run(&mut self, dt: f64) {
        let fingers = self.fingers();
        if fingers == 0 {
            self.alone += dt;
        } else {
            self.alone = 0.0;
        }
        let rules = self.rules;
        // with every finger up, the wait's fade: the first singer's held voice dies away over its last
        // stretch, into his breath before his song (the second's drone carries on under it)
        let fade = ((WAIT - self.alone) / 0.6).clamp(0.0, 1.0) as f32;
        for (i, s) in self.s.iter_mut().enumerate() {
            // what a released voice holds while they wait (none while another finger sings)
            let hold = if fingers == 0 { held(i, s, fade) } else { 0.0 };
            if let Some(f) = s.finger.as_mut() {
                f.still += dt;
                f.speed *= (-dt / 0.08).exp() as f32;
                let f = *f;
                s.follow(f, rules, dt as f32);
                s.amp = 1.0;
                s.lungs = (s.lungs - dt as f32 / 40.0).max(0.0);
            } else if s.since_up < RELEASE {
                // the breath's end: the drone sags a little and fades, or eases down to the voice he
                // holds through the wait
                s.since_up += dt;
                let u = (s.since_up / RELEASE).min(1.0) as f32;
                s.amp = hold + (1.0 - hold) * (1.0 - u).powi(2);
                s.f0 = F0 * (1.0 - 0.025 * u * u * (1.0 - hold.min(1.0)));
            }
        }
        if fingers == 0 && self.alone <= WAIT {
            self.wait(dt, fade);
        }
        if fingers == 0 && self.alone > WAIT {
            if self.alone - dt <= WAIT {
                // back to their own song, from a breath
                self.script = Script {
                    phrase: (self.script.phrase + 1) % PHRASES.len(),
                    t: -INHALE,
                };
            }
            self.run_script(dt);
        } else if fingers == 1 && self.s[1].finger.is_none() && self.s[1].since_up >= RELEASE {
            // a second singer is quiet while one finger sings
            self.s[1].amp = 0.0;
        }
    }

    /// The wait after the fingers.
    fn wait(&mut self, dt: f64, fade: f32) {
        // while they wait to sing again the drone and the whistle carry on: the first singer holds his
        // last note softly, the second growls the drone at full voice (his own note if a finger left him
        // one), so the steppe never falls to the wind alone and his part is as full as the first's
        for (i, b) in self.s.iter_mut().enumerate() {
            if b.since_up < RELEASE {
                continue;
            }
            if i == 1 && b.mouth.karg < 0.5 && b.amp < 0.05 {
                b.mouth = Mouth {
                    focus: F0 * 0.5 * 5.0,
                    sharp: 0.1,
                    karg: 1.0,
                };
            }
            let target = held(i, b, fade);
            b.f0 = F0;
            b.amp += (target - b.amp) * (1.0 - (-dt / 0.2).exp()) as f32;
            b.breath = 0.0;
        }
    }

    /// The singers' own song.
    fn run_script(&mut self, dt: f64) {
        self.script.t += dt;
        let (style, notes) = PHRASES[self.script.phrase];
        let length: f64 = notes.iter().map(|n| n.1 as f64).sum::<f64>() * BEAT + ONSET;
        let t = self.script.t;
        let a = &mut self.s[0];
        if t < 0.0 {
            // inhaling
            a.amp = 0.0;
            a.breath = (0.5 * (1.0 - ((t / INHALE) * std::f64::consts::PI).cos())) as f32 * 0.5;
            a.lungs = (a.lungs + dt as f32 / INHALE as f32).min(1.0);
            a.f0 = F0;
            // an open throat drawing breath, not a whistle
            a.mouth = Mouth {
                focus: 700.0,
                sharp: 0.0,
                karg: 0.0,
            };
        } else if t < length {
            a.breath = 0.0;
            a.f0 = F0;
            a.amp = ((t / 0.08).min(1.0)) as f32;
            a.lungs = (1.0 - (t / length) as f32 * 0.85).max(0.0);
            a.mouth = scripted(style, notes, t);
        } else if t < length + RELEASE {
            let u = ((t - length) / RELEASE) as f32;
            a.amp = (1.0 - u).powi(2);
            a.f0 = F0 * (1.0 - 0.025 * u * u);
        } else {
            a.amp = 0.0;
            self.script = Script {
                phrase: (self.script.phrase + 1) % PHRASES.len(),
                t: -INHALE,
            };
        }
        // the second singer holds a kargyraa drone under the last phrase's sygyt, and carries the drone
        // softly through the first one's every breath, as an ensemble staggers its breathing, so the
        // steppe never falls to the wind alone between phrases
        let b = &mut self.s[1];
        let under = self.script.phrase == 3 && t > 0.0 && t < length + RELEASE;
        let gap = t < 0.25 || t > length - 0.1;
        if b.finger.is_none() {
            b.f0 = F0;
            let target = if under {
                0.55
            } else if gap {
                0.62
            } else {
                0.0
            };
            b.amp += (target - b.amp) * (1.0 - (-dt / 0.4).exp()) as f32;
            b.mouth = Mouth {
                focus: F0 * 0.5 * 5.0,
                sharp: 0.1,
                karg: 1.0,
            };
            b.breath = 0.0;
        }
    }

    /// Writes what the sound needs, and works out the combs.
    pub fn tell(&mut self, ears: &Ears) {
        ears.set_rules(self.rules);
        let mut each = [[0.0f32; 34]; 2];
        for i in 0..2 {
            let s = self.s[i].clone();
            let level = self.level(&s);
            let e = &ears.v[i];
            e.amp.set(s.amp);
            e.f0.set(s.f0);
            e.focus.set(s.mouth.focus);
            e.sharp.set(s.mouth.sharp);
            e.karg.set(s.mouth.karg);
            e.gain.set(level.gain);
            e.breath.set(s.breath);
            self.heard[i] = s.amp;
            self.add_combs(&s, level.gain, &mut each[i]);
        }
        for k in 0..34 {
            let (a, b) = (each[0][k], each[1][k]);
            self.combs[k] = 20.0 * (a + b).max(1e-6).log10();
            self.second[k] = b / (a + b).max(1e-6);
        }
    }

    /// The gain that brings this mouth's sound to the film's level.
    fn level(&mut self, s: &Singer) -> Level {
        let g = Glottis::of(s.mouth);
        tract::source_spectrum(g, &mut self.spectrum);
        let fm = tract::cascade(&tract::formants(s.mouth, self.rules), 48_000.0);
        let mut p = 0.0f32;
        for n in 1..self.spectrum.len() {
            let a = self.spectrum[n] * tract::gain_at(&fm, F0 * n as f32, 48_000.0);
            p += a * a * 0.5;
        }
        let rms = p.sqrt().max(1e-6);
        // kargyraa and the whisper are a little quieter than a whistle, as they are
        let want = if self.rules.folds { 0.12 } else { 0.045 } * (1.0 - 0.08 * s.mouth.karg);
        Level {
            gain: (want / rms).min(40.0),
        }
    }

    fn add_combs(&self, s: &Singer, gain: f32, combs: &mut [f32; 34]) {
        if s.amp <= 1e-4 {
            return;
        }
        let fm = tract::cascade(&tract::formants(s.mouth, self.rules), 48_000.0);
        let k = if self.rules.false_folds {
            s.mouth.karg
        } else {
            0.0
        };
        let voiced = if self.rules.folds { 1.0 } else { 0.0 };
        for (j, c) in combs.iter_mut().enumerate().skip(2) {
            let hz = F0 * 0.5 * j as f32;
            let h = tract::gain_at(&fm, hz, 48_000.0) * gain * s.amp;
            let src = if j % 2 == 0 {
                self.spectrum.get(j / 2).copied().unwrap_or(0.0) * (1.0 - 0.27 * k)
            } else {
                let lo = self.spectrum.get(j / 2).copied().unwrap_or(0.0);
                let hi = self.spectrum.get(j / 2 + 1).copied().unwrap_or(0.0);
                0.27 * k * (lo + hi) * 0.5
            };
            // a whisper has no harmonics: the noise through the mouth shows as its envelope, rough
            let whisper = (1.0 - voiced) * 0.03;
            *c += h * (src * voiced + whisper);
        }
    }
}

/// The level singer `i` holds through the wait after the fingers: the second's growl as full as a sung
/// note, the first's whistle (or whatever his finger left him) softer, under it, dying away by `fade`.
fn held(i: usize, s: &Singer, fade: f32) -> f32 {
    if i == 1 && s.mouth.karg >= 0.5 {
        0.9
    } else if i == 1 {
        0.6
    } else {
        0.45 * fade
    }
}

/// The scripted mouth at time `t` into a phrase.
fn scripted(style: Style, notes: &[(f32, f32)], t: f64) -> Mouth {
    let base = if style == Style::Kargyraa {
        F0 * 0.5
    } else {
        F0
    };
    let mut at = ONSET;
    let mut prev = notes[0].0;
    let mut h = prev;
    for &(n, beats) in notes {
        if t < at {
            break;
        }
        prev = h;
        h = n;
        at += beats as f64 * BEAT;
        if t < at {
            // a quick glide into each note from the last
            let since = (t - (at - beats as f64 * BEAT)) as f32;
            let u = (since / 0.06).min(1.0);
            h = prev + (n - prev) * u;
            break;
        }
    }
    let focus = base * h;
    let onset = ((t / ONSET) as f32).min(1.0);
    match style {
        Style::Kargyraa => Mouth {
            focus,
            sharp: 0.15,
            karg: 1.0,
        },
        Style::Khoomei => Mouth {
            focus,
            sharp: 0.7 * onset,
            karg: 0.0,
        },
        Style::Sygyt => Mouth {
            focus,
            sharp: onset,
            karg: 0.0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_sings_alone_and_breathes() {
        let mut c = Choir::new();
        let ears = Ears::default();
        let (mut sang, mut rested) = (false, false);
        for _ in 0..(60 * 40) {
            c.run(1.0 / 60.0);
            c.tell(&ears);
            sang |= c.s[0].amp > 0.9;
            rested |= c.s[0].amp == 0.0 && c.s[0].breath > 0.1;
        }
        assert!(sang && rested);
    }

    #[test]
    fn the_drone_carries_through_the_breaths() {
        let mut c = Choir::new();
        let mut least = 1.0f32;
        for i in 0..(60 * 60) {
            c.run(1.0 / 60.0);
            if i > 60 {
                least = least.min(c.s[0].amp.max(c.s[1].amp));
            }
        }
        assert!(least > 0.12, "{least}");
    }

    #[test]
    fn the_drone_carries_through_the_wait_after_a_finger() {
        let mut c = Choir::new();
        let f = Finger {
            id: 1,
            hz: F0 * 9.0,
            ground: false,
            speed: 0.0,
            still: 0.0,
        };
        c.down(f);
        for _ in 0..60 {
            c.run(1.0 / 60.0);
        }
        c.up(1);
        let mut least = 1.0f32;
        for i in 0..(60 * 6) {
            c.run(1.0 / 60.0);
            if i > 30 {
                least = least.min(c.s[0].amp.max(c.s[1].amp));
            }
        }
        assert!(least > 0.12, "{least}");
    }

    #[test]
    fn a_still_finger_settles_on_a_harmonic() {
        let mut c = Choir::new();
        let f = Finger {
            id: 1,
            hz: F0 * 9.3,
            ground: false,
            speed: 0.0,
            still: 0.0,
        };
        c.down(f);
        for _ in 0..60 {
            c.run(1.0 / 60.0);
        }
        let n = c.s[0].mouth.focus / F0;
        assert!((n - 9.0).abs() < 0.02, "{n}");
    }
}
