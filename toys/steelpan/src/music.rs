//! The music: the band in the panyard and what it plays.
//!
//! The engine room keeps the time (the iron, a car's brake drum struck with a steel rod, and the
//! scratcher), the strumming pans chord on the off-beats and the bass pan walks under them, at a Panorama
//! tempo. There is one tune, the toy's own (a calypso shape in C, made for it: no one's song).
//!
//! **Free play.** Left alone, the toy's own player plays the tune on the pan, with its sticks. A finger takes
//! the pan over at once, and from then the band follows the finger: when it plays a note outside the chord,
//! the strummers and the bass move to the nearest chord round the circle of fifths that holds it, by the next
//! off-beat. Whatever a beginner plays, the band is under it.
//!
//! **Panorama.** The iron starts a round: it counts a bar in, the band plays the tune twice and closes on a
//! roll. The tenor section plays the melody softly all through; you are one of them. Each note of it falls
//! onto its dent as a drop of wet paint; struck in time, it lands in paint on the pan and a stripe of its
//! colour goes round the rim. The first time through only the strong notes fall and the time is loose; the
//! second, every note, tighter.

use crate::pan;
use crate::sound::{Ev, Kind, Sound};

pub const BPM: f64 = 116.0;
pub const BEAT: f64 = 60.0 / BPM;
pub const STEP: f64 = BEAT / 4.0;
/// How far ahead the band's events are sent to the synth (s): more than a frame, so every beat is placed at
/// its sample under frame jitter.
const AHEAD: f64 = 0.12;

/// The tune: (bar 0..8, sixteenth 0..16, MIDI note, strong). Strong notes fall in the first pass.
pub const TUNE: &[(u8, u8, u8, bool)] = &[
    (0, 0, 76, true),
    (0, 3, 79, false),
    (0, 6, 84, true),
    (0, 10, 79, false),
    (0, 12, 76, true),
    (1, 0, 79, true),
    (1, 3, 76, false),
    (1, 6, 72, true),
    (1, 12, 76, false),
    (2, 0, 77, true),
    (2, 3, 81, false),
    (2, 6, 84, true),
    (2, 10, 81, false),
    (2, 12, 77, true),
    (3, 0, 79, true),
    (3, 3, 77, false),
    (3, 6, 74, true),
    (3, 8, 71, false),
    (3, 12, 74, true),
    (4, 0, 76, true),
    (4, 3, 79, false),
    (4, 6, 84, true),
    (4, 10, 88, false),
    (4, 12, 79, true),
    (5, 0, 84, true),
    (5, 3, 81, false),
    (5, 6, 76, true),
    (5, 12, 81, false),
    (6, 0, 77, true),
    (6, 3, 81, false),
    (6, 6, 84, true),
    (6, 8, 83, true),
    (6, 10, 79, false),
    (6, 12, 74, false),
    (7, 0, 72, true),
    (7, 6, 67, false),
    (7, 8, 72, true),
];

/// The tune's chords, two to a bar: (root pitch class, minor).
pub const CHORDS: [(u8, bool); 16] = [
    (0, false),
    (0, false),
    (0, false),
    (0, false),
    (5, false),
    (5, false),
    (7, false),
    (7, false),
    (0, false),
    (0, false),
    (9, true),
    (9, true),
    (5, false),
    (7, false),
    (0, false),
    (0, false),
];

/// The iron's bar, in sixteenths: 0 rest, 1 damped, 2 open (the off-beats open, the classic calypso iron).
const IRON: [u8; 16] = [2, 0, 1, 2, 1, 0, 2, 1, 2, 0, 1, 2, 1, 0, 2, 1];

/// A note of the tune falling as paint, in a round.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub t: f64,
    pub midi: u8,
    /// how far either side of `t` a strike counts (s)
    pub window: f64,
    pub hit: bool,
    /// gone by unstruck
    pub missed: bool,
    /// its place round the rim (0..1): where its stripe goes
    pub rim: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// the toy's own player (or you) on the pan; the band following
    Free,
    /// a round from `start` (its first beat after the count-in)
    Round { start: f64 },
    /// the round's close, standing until a touch
    Done { at: f64 },
}

/// The band's state and the round's.
pub struct Band {
    pub mode: Mode,
    /// the time of the band's beat 0
    origin: f64,
    /// sent to the synth up to here
    sent: f64,
    /// the chord now (root, minor), and the beat it last changed on
    pub chord: (u8, bool),
    changed_beat: i64,
    /// the last time a finger played (free play)
    pub touched: f64,
    pub cues: Vec<Cue>,
    pub hits: u32,
    /// the auto player's notes waiting: (time, MIDI, velocity, roll)
    pub auto: Vec<(f64, u8, f32)>,
    /// how far the auto player's tune is scheduled
    auto_sent: f64,
    /// the iron's last open strokes (their times), for the picture's rod
    pub iron_at: [f64; 4],
}

/// A round's bars: one counted in, the tune twice (16), one for the closing roll.
const ROUND_BARS: f64 = 18.0;

impl Band {
    pub fn new(t: f64) -> Band {
        Band {
            mode: Mode::Free,
            origin: t,
            sent: t,
            chord: (0, false),
            changed_beat: -1,
            touched: -100.0,
            cues: Vec::with_capacity(TUNE.len() * 2),
            hits: 0,
            auto: Vec::with_capacity(64),
            auto_sent: t,
            iron_at: [-10.0; 4],
        }
    }

    /// The bar now (fractional) since the band's origin.
    pub fn bar(&self, t: f64) -> f64 {
        (t - self.origin) / (BEAT * 4.0)
    }

    /// Whether the toy's own player has the pan (nobody has touched it for a while, and no round runs).
    pub fn auto_playing(&self, t: f64) -> bool {
        matches!(self.mode, Mode::Free) && t - self.touched > 8.0
    }

    /// A round starts: the iron counts a bar in from the next beat.
    pub fn start_round(&mut self, t: f64) {
        // the band's grid restarts on the touch, so the count-in starts at once
        self.origin = t + 0.05;
        self.sent = self.sent.min(self.origin);
        let start = self.origin + 4.0 * BEAT;
        self.mode = Mode::Round { start };
        self.hits = 0;
        self.cues.clear();
        self.auto.clear();
        let n_first = TUNE.iter().filter(|n| n.3).count();
        let total = n_first + TUNE.len();
        let mut k = 0;
        for pass in 0..2 {
            for &(bar, step, midi, strong) in TUNE {
                if pass == 0 && !strong {
                    continue;
                }
                let at = start + (pass as f64 * 8.0 + bar as f64) * 4.0 * BEAT + step as f64 * STEP;
                // loose at first, tightening through the second pass
                let p = k as f64 / total as f64;
                let window = 0.17 - 0.08 * p;
                self.cues.push(Cue {
                    t: at,
                    midi,
                    window,
                    hit: false,
                    missed: false,
                    rim: (k as f64 + 0.5) / total as f64,
                });
                k += 1;
            }
        }
        toy_kit::watch::note("start", 0.0);
    }

    /// A finger struck `midi` at `t`: in a round, the cue it lands on, if any.
    pub fn struck(&mut self, midi: u8, t: f64) -> Option<usize> {
        self.touched = t;
        self.auto.clear();
        self.follow(midi, t);
        if !matches!(self.mode, Mode::Round { .. }) {
            return None;
        }
        let mut best: Option<usize> = None;
        for (i, c) in self.cues.iter().enumerate() {
            if c.hit || c.missed || c.midi != midi || (t - c.t).abs() > c.window {
                continue;
            }
            if best.is_none_or(|b| (t - c.t).abs() < (t - self.cues[b].t).abs()) {
                best = Some(i);
            }
        }
        if let Some(i) = best {
            self.cues[i].hit = true;
            self.hits += 1;
        }
        best
    }

    /// The band follows a finger in free play: a note outside the chord moves it to the nearest chord round
    /// the fifths that holds the note (at most once a beat).
    fn follow(&mut self, midi: u8, t: f64) {
        if !matches!(self.mode, Mode::Free) {
            return;
        }
        let pc = midi % 12;
        if holds(self.chord, pc) {
            return;
        }
        let beat = ((t - self.origin) / BEAT).floor() as i64;
        if beat == self.changed_beat {
            return;
        }
        self.chord = nearest(self.chord, pc);
        self.changed_beat = beat;
    }

    /// The chord the band plays at `t`.
    fn chord_at(&self, t: f64) -> (u8, bool) {
        match self.mode {
            Mode::Round { start } => {
                let half = ((t - start) / (2.0 * BEAT)).floor();
                if half < 0.0 {
                    (0, false)
                } else {
                    CHORDS[(half as usize) % 16]
                }
            }
            Mode::Done { .. } => (0, false),
            Mode::Free => self.chord,
        }
    }

    /// Runs the band to `t`: the round's misses and end, and every event due within `AHEAD` sent to the synth.
    /// Returns the strokes the toy's own player makes (for the picture and the paint): (time, MIDI, vel).
    pub fn run(&mut self, t: f64, sound: &Sound, auto_out: &mut Vec<(f64, u8, f32)>) {
        if let Mode::Round { start } = self.mode {
            for c in self.cues.iter_mut() {
                if !c.hit && !c.missed && t > c.t + c.window {
                    c.missed = true;
                }
            }
            let end = start + (ROUND_BARS - 1.0) * 4.0 * BEAT;
            if t >= end {
                self.mode = Mode::Done { at: end };
                toy_kit::watch::note("end", self.hits as f64);
            }
        }
        if let Mode::Done { at } = self.mode {
            // the close stands for a while, then the band plays on as before
            if t > at + 9.0 {
                self.mode = Mode::Free;
                self.origin = t;
                self.sent = t;
                self.touched = t - 4.0;
            }
        }
        if self.auto_playing(t) {
            self.schedule_auto(t);
        }
        let until = t + AHEAD;
        if self.sent < t - 0.5 {
            self.sent = t;
        }
        let first = ((self.sent - self.origin) / STEP).floor() as i64 + 1;
        let last = ((until - self.origin) / STEP).floor() as i64;
        for s in first.max(0)..=last {
            let at = self.origin + s as f64 * STEP;
            if at <= self.sent {
                continue;
            }
            self.step(s, at, sound);
        }
        self.sent = self.sent.max(until);
        // the auto player's strokes due
        auto_out.clear();
        let mut k = 0;
        while k < self.auto.len() {
            if self.auto[k].0 <= until {
                auto_out.push(self.auto.swap_remove(k));
            } else {
                k += 1;
            }
        }
    }

    /// The toy's own player: the tune again and again, a bar ahead.
    fn schedule_auto(&mut self, t: f64) {
        let bar_len = 4.0 * BEAT;
        if self.auto_sent < t {
            self.auto_sent = t;
        }
        while self.auto_sent < t + bar_len && self.auto.len() < 48 {
            let bar_i = ((self.auto_sent - self.origin) / bar_len).floor().max(0.0) as i64;
            let bar_start = self.origin + bar_i as f64 * bar_len;
            let tune_bar = (bar_i % 8) as u8;
            for &(bar, step, midi, strong) in TUNE {
                if bar != tune_bar {
                    continue;
                }
                let at = bar_start + step as f64 * STEP;
                if at > self.auto_sent && at > t {
                    let vel = if strong { 0.62 } else { 0.45 };
                    self.auto.push((at, in_key(midi, shift_of(bar_i)), vel));
                }
            }
            // follow the tune's chords while the toy plays it
            self.auto_sent = bar_start + bar_len + 1e-6;
        }
    }

    /// The band's sixteenth `s` (since its origin), sounding at `at`.
    fn step(&mut self, s: i64, at: f64, sound: &Sound) {
        let k = (s.rem_euclid(16)) as usize;
        let bar = s.div_euclid(16);
        let counting = matches!(self.mode, Mode::Round { .. }) && bar == 0;
        let closing = matches!(self.mode, Mode::Round { .. }) && bar as f64 >= ROUND_BARS - 1.0;
        let done = matches!(self.mode, Mode::Done { .. });
        if done {
            return;
        }
        if counting {
            // the iron counts the bar in: four open strokes on the beats
            if k.is_multiple_of(4) {
                self.struck_iron(at);
                sound.play(Ev {
                    t: at,
                    x: -0.4,
                    kind: Kind::Iron {
                        vel: 0.9,
                        open: true,
                    },
                });
            }
            return;
        }
        if closing {
            if k == 0 {
                self.close(at, sound);
            }
            return;
        }
        if self.auto_playing(at) || !matches!(self.mode, Mode::Free) {
            // the tune's chords while the toy or the section plays it
            self.chord = self.chord_at(at);
            if matches!(self.mode, Mode::Free) {
                let half = (s.div_euclid(8)).rem_euclid(16) as usize;
                let (root, minor) = CHORDS[half];
                let bar_i = s.div_euclid(16);
                self.chord = ((root + key_of(bar_i)) % 12, minor);
            }
        }
        if self.auto_playing(at) && in_break(bar, k) {
            // the break: the band out, the pan alone to the bar's end
            return;
        }
        if IRON[k] == 2 {
            self.struck_iron(at);
        }
        self.engine(k, at, sound);
        self.harmony(k, at, sound);
        self.section(at, sound);
    }

    /// The iron's open stroke at `at`, kept for the picture.
    fn struck_iron(&mut self, at: f64) {
        self.iron_at.rotate_right(1);
        self.iron_at[0] = at;
    }

    /// The iron's latest open stroke at or before `t`.
    pub fn iron_before(&self, t: f64) -> f64 {
        self.iron_at
            .iter()
            .copied()
            .filter(|&a| a <= t)
            .fold(-10.0, f64::max)
    }

    /// The engine room's sixteenth: the iron and the scratcher.
    fn engine(&self, k: usize, at: f64, sound: &Sound) {
        let accent = k % 4 == 2;
        match IRON[k] {
            0 => {}
            kind => sound.play(Ev {
                t: at,
                x: -0.4,
                kind: Kind::Iron {
                    vel: if accent { 0.85 } else { 0.55 },
                    open: kind == 2,
                },
            }),
        }
        if k.is_multiple_of(2) {
            sound.play(Ev {
                t: at,
                x: 0.3,
                kind: Kind::Scratch {
                    vel: if k.is_multiple_of(4) { 0.8 } else { 0.5 },
                    long: k.is_multiple_of(4),
                },
            });
        }
    }

    /// The bass pan and the strummers on the chord.
    fn harmony(&self, k: usize, at: f64, sound: &Sound) {
        let (root, minor) = self.chord;
        let third = if minor { 3 } else { 4 };
        // the bass pan: the root on one, again on the and of two, the fifth on three
        let bass = match k {
            0 | 6 => Some(root),
            8 => Some((root + 7) % 12),
            14 => Some((root + third) % 12),
            _ => None,
        };
        if let Some(pc) = bass {
            let midi = 36 + pc;
            sound.play(Ev {
                t: at,
                x: 0.0,
                kind: Kind::Bass {
                    hz: pan::hz(midi) as f32,
                    vel: if k == 0 { 0.9 } else { 0.7 },
                },
            });
        }
        // the strummers: the chord on the off-beats, two pans a few milliseconds apart
        if k % 4 == 2 || k == 7 || k == 15 {
            let vel = if k % 4 == 2 { 0.5 } else { 0.32 };
            for (j, iv) in [0u8, third, 7].iter().enumerate() {
                let midi = 55 + ((root + iv + 5) % 12);
                sound.play(Ev {
                    t: at + j as f64 * 0.006,
                    x: 0.5 - 0.3 * j as f32,
                    kind: Kind::Strum {
                        hz: pan::hz(midi) as f32,
                        vel,
                    },
                });
            }
        }
    }

    /// The tenor section's melody, in a round.
    fn section(&self, at: f64, sound: &Sound) {
        // the tenor section plays the melody in a round
        if let Mode::Round { start } = self.mode {
            let into = at - start;
            if into >= -1e-6 {
                let bar_i = (into / (4.0 * BEAT) + 1e-6).floor() as i64;
                let step = ((into - bar_i as f64 * 4.0 * BEAT) / STEP).round() as i64;
                let tb = (bar_i % 8) as u8;
                for &(bar, st, midi, _) in TUNE {
                    if bar == tb && st as i64 == step && bar_i < 16 {
                        sound.play(Ev {
                            t: at,
                            x: 0.7,
                            kind: Kind::Strum {
                                hz: pan::hz(midi) as f32,
                                vel: 0.42,
                            },
                        });
                    }
                }
            }
        }
    }

    /// The round's close: the whole band on C, the iron's last open stroke.
    fn close(&mut self, at: f64, sound: &Sound) {
        self.struck_iron(at);
        sound.play(Ev {
            t: at,
            x: -0.4,
            kind: Kind::Iron {
                vel: 1.0,
                open: true,
            },
        });
        sound.play(Ev {
            t: at,
            x: 0.0,
            kind: Kind::Bass {
                hz: pan::hz(36) as f32,
                vel: 1.0,
            },
        });
        // the section's closing roll on the chord, a little under two seconds
        for r in 0..24 {
            for (j, m) in [60u8, 64, 67, 72].iter().enumerate() {
                if (r + j) % 2 == 0 {
                    sound.play(Ev {
                        t: at + r as f64 * 0.072 + j as f64 * 0.009,
                        x: 0.6 - 0.35 * j as f32,
                        kind: Kind::Strum {
                            hz: pan::hz(*m) as f32,
                            vel: 0.45 * (1.0 - r as f32 / 30.0),
                        },
                    });
                }
            }
        }
    }

    /// A score from 0 to 1 (hits over cues).
    pub fn share(&self) -> f64 {
        if self.cues.is_empty() {
            0.0
        } else {
            self.hits as f64 / self.cues.len() as f64
        }
    }
}

/// The toy's own player takes the tune a major third on each time through (C, E, A flat, C again): a key's
/// seven notes cover seven neighbours round the fifths, and the three keys a third apart together cover all
/// twelve, so its paint goes round the whole face in under a minute. Each change comes out of the tune's
/// break, the band crashing back in on the new key, as a Panorama arrangement's modulations do. E and A flat
/// are taken below C (by a minor sixth and a major third), so the tune reaches down into the outer circle's
/// big low notes as well as the middle's.
pub const SHIFTS: [i32; 3] = [0, -8, -4];

/// How far the tune is moved in bar `bar` of the toy's own playing (semitones).
pub fn shift_of(bar: i64) -> i32 {
    SHIFTS[bar.div_euclid(8).rem_euclid(3) as usize]
}

/// The key (pitch class) of bar `bar`.
pub fn key_of(bar: i64) -> u8 {
    shift_of(bar).rem_euclid(12) as u8
}

/// Whether sixteenth `k` of bar `bar` is in the break: the tune's last bar, the band out after its downbeat
/// and the pan alone, while the toy's own player has it.
pub fn in_break(bar: i64, k: usize) -> bool {
    bar.rem_euclid(8) == 7 && k > 0
}

/// A note of the tune moved into `key`, folded into the tenor's range (C4..E6).
pub fn in_key(midi: u8, shift: i32) -> u8 {
    let mut m = midi as i32 + shift;
    while m > 88 {
        m -= 12;
    }
    while m < 60 {
        m += 12;
    }
    m as u8
}

/// Whether a chord holds a pitch class.
pub fn holds((root, minor): (u8, bool), pc: u8) -> bool {
    let third = if minor { 3 } else { 4 };
    [0, third, 7].iter().any(|iv| (root + iv) % 12 == pc)
}

/// The nearest chord round the circle of fifths from `now` that holds `pc` (major before minor).
pub fn nearest(now: (u8, bool), pc: u8) -> (u8, bool) {
    let place = |c: (u8, bool)| {
        // a minor chord sits with its relative major
        let r = if c.1 { (c.0 + 3) % 12 } else { c.0 };
        pan::FIFTHS.iter().position(|&f| f == r).unwrap_or(0) as i32
    };
    let here = place(now);
    let mut best = now;
    let mut best_d = i32::MAX;
    for minor in [false, true] {
        let third = if minor { 3 } else { 4 };
        for iv in [0u8, third, 7] {
            let root = (pc + 12 - iv) % 12;
            let c = (root, minor);
            let d = (place(c) - here).rem_euclid(12);
            let d = d.min(12 - d) * 2 + i32::from(minor);
            if d < best_d {
                best_d = d;
                best = c;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_finds_a_chord_for_every_note() {
        for pc in 0..12 {
            let c = nearest((0, false), pc);
            assert!(holds(c, pc), "{pc} {c:?}");
        }
        // G is in C: no move; F# moves to D or B minor, near C
        assert!(holds((0, false), 7));
        let c = nearest((0, false), 6);
        assert!(c == (2, false) || c == (11, true), "{c:?}");
    }

    #[test]
    fn every_key_stays_on_the_pan() {
        for k in 0..12 {
            for &(_, _, midi, _) in TUNE {
                let m = in_key(midi, pan::FIFTHS[k] as i32);
                assert!((60..=88).contains(&m));
            }
        }
        for shift in SHIFTS {
            for &(_, _, midi, _) in TUNE {
                let m = in_key(midi, shift);
                assert!((60..=88).contains(&m));
            }
        }
    }

    #[test]
    fn the_tune_fits_its_chords() {
        for &(bar, step, midi, strong) in TUNE {
            let c = CHORDS[bar as usize * 2 + (step as usize / 8)];
            if strong {
                assert!(
                    holds(c, midi % 12),
                    "bar {bar} step {step} {midi} over {c:?}"
                );
            }
        }
    }
}
