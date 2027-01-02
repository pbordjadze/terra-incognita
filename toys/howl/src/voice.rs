//! One howling voice: a wolf's (the room's, the place's, or the pack across the lake) or the naturalist's.
//! Its pitch glides to where it is aimed, its loudness swells and falls, and it keeps the last seconds of
//! itself as a ribbon (a sonogram's line: time along, pitch up) for the painting. How much it bends is
//! measured from its own last second, for the judging (Harrington 1989: modulated howls may make a few
//! wolves sound like many).

/// The ribbon's samples a second (one a drawing), and how many are kept (seconds × that).
pub const RIBBON_HZ: f32 = 12.0;
pub const RIBBON: usize = 84;
/// The lowest and highest pitch (Hz) a howl is mapped to: wolves' fundamental lies between about 150 and
/// 780 Hz (Mech 1974, SOURCES.md); a pitch of 0..1 spans this, evenly in octaves.
pub const LOW_HZ: f32 = 190.0;
pub const HIGH_HZ: f32 = 760.0;

/// A pitch 0..1 in Hz.
pub fn hz(p: f32) -> f32 {
    LOW_HZ * (HIGH_HZ / LOW_HZ).powf(p.clamp(0.0, 1.0))
}

/// The distance between two pitches 0..1, in cents.
pub fn cents(a: f32, b: f32) -> f32 {
    (a - b).abs() * 1200.0 * (HIGH_HZ / LOW_HZ).log2()
}

/// A pitch 0..1 from `c` cents.
pub fn from_cents(c: f32) -> f32 {
    c / (1200.0 * (HIGH_HZ / LOW_HZ).log2())
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Sample {
    pub pitch: f32,
    pub level: f32,
}

#[derive(Clone, Debug)]
pub struct Voice {
    /// held (sounding toward full), the pitch it is going for, where it is, its loudness
    pub on: bool,
    pub aim: f32,
    pub pitch: f32,
    pub level: f32,
    /// seconds sounding since it began, and since it stopped
    pub since: f32,
    pub quiet: f32,
    /// how much it bends (0..1), from its last second
    pub bend: f32,
    /// on another voice's note (within `UNISON` cents)
    pub near: bool,
    /// the ribbon: newest at `head`
    pub ribbon: [Sample; RIBBON],
    pub head: usize,
    acc: f32,
    /// the last second's pitches, for `bend`
    recent: [f32; 12],
    ri: usize,
    /// the sound's slot on this device (None: heard elsewhere, or no room)
    pub slot: Option<usize>,
}

/// Two voices closer than this (cents) are one note to a listener across a lake.
pub const UNISON: f32 = 45.0;

impl Voice {
    pub fn new(pitch: f32) -> Voice {
        Voice {
            on: false,
            aim: pitch,
            pitch,
            level: 0.0,
            since: 0.0,
            quiet: 99.0,
            bend: 0.0,
            near: false,
            ribbon: [Sample::default(); RIBBON],
            head: 0,
            acc: 0.0,
            recent: [pitch; 12],
            ri: 0,
            slot: None,
        }
    }

    /// Starts (or goes on) howling at `p`. A howl begins below its note and climbs to it, as wolves' do.
    pub fn hold(&mut self, p: f32) {
        let p = if p.is_finite() {
            p.clamp(0.0, 1.0)
        } else {
            0.5
        };
        if !self.on && self.level < 0.05 {
            self.pitch = (p - 0.07).max(0.0);
            self.since = 0.0;
        }
        self.on = true;
        self.aim = p;
    }

    pub fn release(&mut self) {
        self.on = false;
    }

    pub fn sounding(&self) -> bool {
        self.level > 0.04
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        if self.on {
            self.since += dt;
            self.quiet = 0.0;
            // the swell: about a quarter second to full voice
            self.level += (1.0 - self.level) * (1.0 - (-dt / 0.12).exp());
            self.pitch += (self.aim - self.pitch) * (1.0 - (-dt / 0.09).exp());
        } else {
            self.quiet += dt;
            // the tail: the note falls as the breath ends
            self.level *= (-dt / 0.22).exp();
            self.pitch -= dt * 0.05 * self.level;
            if self.level < 1e-4 {
                self.level = 0.0;
            }
        }
        self.pitch = self.pitch.clamp(0.0, 1.0);
        self.acc += dt;
        while self.acc >= 1.0 / RIBBON_HZ {
            self.acc -= 1.0 / RIBBON_HZ;
            self.head = (self.head + 1) % RIBBON;
            self.ribbon[self.head] = Sample {
                pitch: self.pitch,
                level: self.level,
            };
            self.recent[self.ri] = self.pitch;
            self.ri = (self.ri + 1) % self.recent.len();
            self.bend = if self.since > 0.8 && self.on {
                let lo = self.recent.iter().copied().fold(1.0, f32::min);
                let hi = self.recent.iter().copied().fold(0.0, f32::max);
                (cents(hi, lo) / 150.0).min(1.0)
            } else {
                self.bend * 0.8
            };
        }
    }

    /// The ribbon's samples from the newest (age 0) back, `i` steps old.
    pub fn at_age(&self, i: usize) -> Sample {
        self.ribbon[(self.head + RIBBON - (i % RIBBON)) % RIBBON]
    }

    /// Whether any of the ribbon still shows.
    pub fn trail(&self) -> bool {
        self.level > 0.0 || self.ribbon.iter().any(|s| s.level > 0.02)
    }
}

/// How many wolves a chorus sounds like: its notes counted once each however many sing them (unison is
/// one voice), each counting for more the more it bends (the Beau Geste effect, Harrington 1989).
pub fn sounds_like(voices: &[(f32, f32, f32)]) -> f32 {
    // (pitch, level, bend) of each voice sounding
    let mut v: Vec<(f32, f32)> = voices
        .iter()
        .filter(|(_, l, _)| *l > 0.3)
        .map(|(p, _, b)| (*p, *b))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut size = 0.0;
    let mut i = 0;
    while i < v.len() {
        let mut bend = v[i].1;
        let mut j = i + 1;
        while j < v.len() && cents(v[j].0, v[j - 1].0) < UNISON {
            bend = bend.max(v[j].1);
            j += 1;
        }
        size += 1.0 + 0.8 * bend;
        i = j;
    }
    size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unison_is_one_voice_and_bending_counts_more() {
        let one = sounds_like(&[(0.5, 1.0, 0.0), (0.501, 1.0, 0.0), (0.502, 1.0, 0.0)]);
        assert!((one - 1.0).abs() < 1e-4);
        let three = sounds_like(&[(0.2, 1.0, 0.0), (0.5, 1.0, 0.0), (0.8, 1.0, 0.0)]);
        assert!((three - 3.0).abs() < 1e-4);
        let bent = sounds_like(&[(0.2, 1.0, 1.0), (0.5, 1.0, 1.0)]);
        assert!(bent > 3.5);
    }

    #[test]
    fn a_howl_climbs_to_its_note_and_falls_away() {
        let mut v = Voice::new(0.5);
        v.hold(0.6);
        assert!(v.pitch < 0.6);
        for _ in 0..60 {
            v.step(1.0 / 60.0);
        }
        assert!((v.pitch - 0.6).abs() < 0.01 && v.level > 0.9);
        v.release();
        for _ in 0..240 {
            v.step(1.0 / 60.0);
        }
        assert!(!v.sounding() && v.pitch < 0.6);
        assert!(v.ribbon.iter().any(|s| s.level > 0.5));
    }
}
