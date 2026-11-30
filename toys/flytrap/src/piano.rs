//! The picture palace's upright piano and the pianist at it. Nature films of 1910 were shown with live
//! music: a pianist (or a photoplayer) improvising from stock moods: a light waltz for the garden, an
//! agitato tremolo on a diminished seventh while something hangs in the balance, a crashing chord when it
//! happens. The piano is a tired upright: each note two strings a few cents apart, its keys out of tune by
//! a little each, partials stretched as a real string's are, a hammer's thump at the start.

/// A key's own mistuning (cents), fixed: the hall's piano wasn't tuned last week.
fn key_cents(midi: i32) -> f32 {
    let mut x = (midi as u32).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    ((x & 0xFFFF) as f32 / 65_536.0 - 0.5) * 16.0
}

pub fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

const PARTIALS: usize = 6;
/// Oscillators a voice: two strings for the first three partials, one for the rest.
const OSC: usize = PARTIALS + 3;

struct Voice {
    /// each oscillator's phasor (cos, sin) and its rotation per sample (cos, sin), amplitude, decay
    osc: [[f32; 6]; OSC],
    hammer: f32,
    noise: u32,
    lp: f32,
    pan: f32,
    /// samples until the key is let up (then the damper)
    hold: i64,
    age: u32,
}

pub struct Piano {
    voices: Vec<Voice>,
    rate: f32,
}

impl Piano {
    pub fn new(rate: f32) -> Piano {
        Piano {
            voices: Vec::with_capacity(32),
            rate,
        }
    }

    /// Strikes `midi` at `vel` (0..1), held `dur` seconds, at `pan` (−1..1).
    pub fn note(&mut self, midi: i32, vel: f32, dur: f32, pan: f32) {
        if self.voices.len() >= 28 {
            // the oldest, quietest gives way
            self.voices.remove(0);
        }
        let f0 = hz(midi as f32 + key_cents(midi) / 100.0);
        let b = 0.0004; // the string's stiffness stretches its partials
        let tau0 = 3.2 * (220.0 / f0).powf(0.45);
        let mut osc = [[0.0f32; 6]; OSC];
        let mut n = 0;
        for k in 1..=PARTIALS {
            let kf = k as f32;
            let fk = kf * f0 * (1.0 + b * kf * kf).sqrt();
            if fk > 0.45 * self.rate {
                break;
            }
            let bright = vel.powf(0.3 * (kf - 1.0));
            let a = bright / kf.powf(1.15) * vel * 0.22;
            let tau = tau0 / (1.0 + 0.7 * (kf - 1.0));
            let decay = (-1.0 / (tau * self.rate)).exp();
            let strings: &[f32] = if k <= 3 { &[-1.0, 1.0] } else { &[0.0] };
            for &s in strings {
                // two strings of one key, 2.5 cents apart either way: the upright's slow beating
                let f = fk * (1.0 + s * 0.0015);
                let w = std::f32::consts::TAU * f / self.rate;
                let amp = if strings.len() == 2 { a * 0.5 } else { a };
                osc[n] = [1.0, 0.0, w.cos(), w.sin(), amp, decay];
                n += 1;
            }
        }
        self.voices.push(Voice {
            osc,
            hammer: vel * 0.25,
            noise: 0x1234_567 ^ (midi as u32).wrapping_mul(7919),
            lp: 0.0,
            pan: pan.clamp(-1.0, 1.0),
            hold: (dur * self.rate) as i64,
            age: 0,
        });
    }

    /// One sample, added to (l, r).
    pub fn render(&mut self, l: &mut f32, r: &mut f32) {
        for v in &mut self.voices {
            let mut s = 0.0;
            let damp = if v.hold <= 0 {
                (-1.0 / (0.12 * self.rate)).exp()
            } else {
                1.0
            };
            for o in v.osc.iter_mut() {
                if o[4] == 0.0 {
                    continue;
                }
                let (c, sn) = (o[0] * o[2] - o[1] * o[3], o[0] * o[3] + o[1] * o[2]);
                o[0] = c;
                o[1] = sn;
                s += sn * o[4];
                o[4] *= o[5] * damp;
            }
            if v.age & 1023 == 0 {
                for o in v.osc.iter_mut() {
                    let m = (o[0] * o[0] + o[1] * o[1]).sqrt().max(1e-6);
                    o[0] /= m;
                    o[1] /= m;
                }
            }
            // the hammer's felt on the string: a short dull knock
            if v.hammer > 1e-4 {
                v.noise ^= v.noise << 13;
                v.noise ^= v.noise >> 17;
                v.noise ^= v.noise << 5;
                let n = (v.noise as f32 / u32::MAX as f32) * 2.0 - 1.0;
                v.lp += (n - v.lp) * 0.08;
                s += v.lp * v.hammer;
                v.hammer *= 0.994;
            }
            v.hold -= 1;
            v.age = v.age.wrapping_add(1);
            let p = (v.pan + 1.0) * 0.25 * std::f32::consts::PI;
            *l += s * p.cos();
            *r += s * p.sin();
        }
        if self.voices.len() > 0 && self.voices[0].age & 255 == 0 {
            self.voices
                .retain(|v| v.osc.iter().any(|o| o[4].abs() > 2e-5) || v.hammer > 1e-4);
        }
    }
}

/// The waltz's harmony: F major, eight bars, then the second strain (scale degrees as chords).
const STRAIN_A: [[i32; 4]; 8] = [
    [53, 57, 60, 65], // F
    [53, 57, 60, 65],
    [48, 55, 58, 64], // C7
    [48, 55, 58, 64],
    [48, 55, 58, 64],
    [48, 52, 58, 64],
    [53, 57, 60, 65], // F
    [53, 57, 60, 65],
];
const STRAIN_B: [[i32; 4]; 8] = [
    [46, 58, 62, 65], // B♭
    [46, 58, 62, 65],
    [53, 57, 60, 65], // F
    [50, 57, 62, 65], // Dm
    [43, 55, 58, 62], // Gm
    [48, 55, 58, 64], // C7
    [53, 57, 60, 65], // F
    [53, 57, 60, 65],
];
/// F major's scale, for the tune's passing notes.
const SCALE: [i32; 7] = [0, 2, 4, 5, 7, 9, 10];

/// What the pianist is playing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// The light waltz of a garden scene.
    Waltz,
    /// A tremolo on a diminished seventh: something hangs in the balance.
    Agitato,
    /// Resting a bar after a crash.
    Rest,
}

pub struct Pianist {
    rate: f32,
    /// samples into the current beat, samples a beat
    at: u32,
    beat_len: u32,
    beat: u32,
    pub mood: Mood,
    rest_beats: u32,
    tune: i32,
    trem: u32,
    seed: u32,
}

impl Pianist {
    pub fn new(rate: f32) -> Pianist {
        let beat_len = (rate * 60.0 / 104.0) as u32;
        Pianist {
            rate,
            at: 0,
            beat_len,
            beat: 0,
            mood: Mood::Waltz,
            rest_beats: 0,
            tune: 72,
            trem: 0,
            seed: 0x51f1_5eed,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    /// The pianist stops for a bar (after a crash).
    pub fn rest(&mut self) {
        self.mood = Mood::Rest;
        self.rest_beats = 3;
    }

    /// One sample's worth of time: plays what falls due. `tension`: how near a trap is to snapping.
    pub fn tick(&mut self, piano: &mut Piano, tension: f32) {
        // the tremolo: two notes of a diminished seventh, alternating twelve times a second
        if self.mood == Mood::Agitato {
            let step = (self.rate / 12.0) as u32;
            if self.trem.is_multiple_of(step) {
                let chord = [61, 64, 67, 70];
                let i = (self.trem / step) as usize;
                let lo = chord[i % 2];
                let hi = chord[2 + (i % 2)] + 12;
                let v = 0.14 + 0.2 * tension.min(1.5);
                piano.note(lo, v, 0.08, -0.2);
                piano.note(hi, v * 0.9, 0.08, 0.25);
            }
            self.trem += 1;
        }
        self.at += 1;
        if self.at < self.beat_len {
            return;
        }
        self.at = 0;
        self.beat = self.beat.wrapping_add(1);
        let in_bar = self.beat % 3;
        match self.mood {
            Mood::Rest => {
                self.rest_beats = self.rest_beats.saturating_sub(1);
                if self.rest_beats == 0 {
                    self.mood = Mood::Waltz;
                }
            }
            Mood::Agitato => {
                // the left hand's low pulse under the tremolo
                if in_bar == 0 {
                    piano.note(49, 0.32, 0.4, -0.4);
                    piano.note(37, 0.22, 0.4, -0.4);
                }
                if tension < 0.55 && in_bar == 0 {
                    self.mood = Mood::Waltz;
                }
            }
            Mood::Waltz => {
                if tension > 0.75 && in_bar == 0 {
                    self.mood = Mood::Agitato;
                    self.trem = 0;
                    return;
                }
                self.waltz_beat(piano, in_bar);
            }
        }
    }

    fn waltz_beat(&mut self, piano: &mut Piano, in_bar: u32) {
        let bar = (self.beat / 3) as usize % 16;
        let chord = if bar < 8 {
            STRAIN_A[bar]
        } else {
            STRAIN_B[bar - 8]
        };
        let beat_s = self.beat_len as f32 / self.rate;
        if in_bar == 0 {
            // oom: the bass, root and its octave
            piano.note(chord[0] - 12, 0.42, beat_s * 0.9, -0.35);
            piano.note(chord[0], 0.3, beat_s * 0.9, -0.3);
        } else {
            // pah-pah: the chord, light, detached
            for &n in &chord[1..] {
                piano.note(n, 0.2, beat_s * 0.45, -0.05);
            }
        }
        // the tune: on the chord's tones on the downbeat, stepping along the scale between
        let play = in_bar == 0 || self.rnd() < 0.55;
        if play {
            let target = if in_bar == 0 {
                let mut best = self.tune;
                let mut bd = 99;
                for &c in &chord[1..] {
                    for o in [12, 24] {
                        let d = (c + o - self.tune).abs();
                        if d < bd && (c + o) <= 86 && (c + o) >= 67 {
                            bd = d;
                            best = c + o;
                        }
                    }
                }
                best
            } else {
                let up = if self.tune > 81 {
                    -1
                } else if self.tune < 70 {
                    1
                } else if self.rnd() < 0.5 {
                    1
                } else {
                    -1
                };
                step_scale(self.tune, up * (1 + (self.rnd() < 0.25) as i32))
            };
            self.tune = target;
            let dur = if in_bar == 0 {
                beat_s * 1.6
            } else {
                beat_s * 0.8
            };
            piano.note(self.tune, 0.34 + 0.08 * self.rnd(), dur, 0.25);
        }
    }
}

/// `n` steps along F major from `midi`.
pub fn step_scale(midi: i32, n: i32) -> i32 {
    let mut m = midi;
    let dir = n.signum();
    for _ in 0..n.abs() {
        m += dir;
        while !SCALE.contains(&((m - 65).rem_euclid(12))) {
            m += dir;
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_sounds_and_rings_down() {
        let mut p = Piano::new(48_000.0);
        p.note(60, 0.8, 0.2, 0.0);
        let mut peak = 0.0f32;
        for _ in 0..4800 {
            let (mut l, mut r) = (0.0, 0.0);
            p.render(&mut l, &mut r);
            peak = peak.max(l.abs());
        }
        assert!(peak > 0.02 && peak < 1.0, "{peak}");
        for _ in 0..48_000 * 2 {
            let (mut l, mut r) = (0.0, 0.0);
            p.render(&mut l, &mut r);
        }
        let (mut l, mut r) = (0.0, 0.0);
        p.render(&mut l, &mut r);
        assert!(l.abs() < 1e-3, "{l}");
    }

    #[test]
    fn the_tune_stays_in_f_major() {
        let mut m = 72;
        for n in [1, 2, -1, -3, 4] {
            m = step_scale(m, n);
            assert!(SCALE.contains(&((m - 65).rem_euclid(12))), "{m}");
        }
    }
}
