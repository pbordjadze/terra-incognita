//! The beach's sound, in its style's voice: Ishu Patel's Bead Game (NFB, 1977) was cut to the beat of a
//! tabla, played by Jnan Prakash Ghosh (SOURCES.md). Here the crabs play it. Teentaal's sixteen beats go
//! round at a steady pace, its theka (DHA DHIN DHIN DHA | DHA DHIN DHIN DHA | DHA TIN TIN TA | TA DHIN DHIN
//! DHA), and how much of it is heard is how busy the beach is: a few balls set down and only the beats
//! sound, more and the off-beats fill in with light strokes, a whole beach at work and the gaps run in
//! "ti re ki ta". The khali (beats 9 to 12) is open, without the left drum. A footstep is a DHA at once,
//! the left drum's pitch pushed up under the heel of the hand; the crabs bolting after it, a run of "ti re
//! ki ta"; the tide coming in, a flam (ghe then na) that starts the cycle again on sam. The drums are
//! modal: the right drum's ringing modes in whole-number ratios (the syahi's harmonic overtones), the left
//! one's low voice. It all comes off a 16 mm optical track.

use std::sync::Arc;
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, sine, soft, Ear, Noise};
use toy_kit::Synth;

/// What the sound hears from the beach.
#[derive(Default)]
pub struct Ears {
    /// Balls set down, footsteps, crabs bolting (counts since the sound last looked).
    pub laid: Ear,
    pub steps: Ear,
    pub bolted: Ear,
    /// Where the last footstep fell, -1 left .. 1 right.
    pub step_pan: Ear,
    /// The tide's water over the sand, 0..1.
    pub wash: Ear,
}

/// The pace: madhya laya, a beat in this long (s); four strokes to the beat at the most.
const BEAT_S: f32 = 0.6;
/// The right drum's tonic, tuned as a player tunes it to sa (Hz), and the left drum's open voice.
const DAYAN: f32 = 277.2;
const BAYAN: f32 = 98.0;
/// The heel pressed into the left drum as a footstep's DHA rings pushes its pitch up this much (about a
/// fourth), and the flam's na comes this long after its ghe (s).
const HEEL: f32 = 1.35;
const FLAM_S: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bol {
    /// Right drum: the syahi's edge, ringing high.
    Na,
    /// Right drum: open, the tonic ringing.
    Tin,
    /// Right drum: short, damped strokes.
    Ti,
    Re,
    /// Left drum: open and resonant; closed and flat.
    Ghe,
    Ke,
}

/// The right drum's modes: ratio to the tonic, level, seconds to die.
const NA: [(f32, f32, f32); 5] = [
    (1.0, 0.25, 0.25),
    (2.0, 0.8, 0.35),
    (3.0, 0.55, 0.22),
    (4.0, 0.35, 0.15),
    (5.0, 0.2, 0.1),
];
const TIN: [(f32, f32, f32); 5] = [
    (1.0, 1.0, 0.9),
    (2.0, 0.35, 0.5),
    (3.0, 0.15, 0.25),
    (4.0, 0.05, 0.12),
    (5.0, 0.0, 0.1),
];
const TI: [(f32, f32, f32); 5] = [
    (1.0, 0.1, 0.05),
    (2.0, 0.5, 0.06),
    (3.0, 0.5, 0.05),
    (4.0, 0.3, 0.04),
    (5.0, 0.2, 0.03),
];
const GHE: [(f32, f32, f32); 5] = [
    (1.0, 1.0, 0.7),
    (2.0, 0.25, 0.3),
    (3.0, 0.08, 0.15),
    (0.0, 0.0, 0.1),
    (0.0, 0.0, 0.1),
];

/// One stroke sounding: its modes (hz, level, per-sample decay, phase), the click of the hand, the heel's
/// push on the pitch (a ratio reached in `bend_s`), where it sits.
#[derive(Clone, Copy, Default)]
struct Stroke {
    modes: [(f32, f32, f32, f32); 5],
    click: f32,
    click_k: f32,
    dark: bool,
    bend: f32,
    bend_k: f32,
    now: f32,
    /// Its place, as (left, right) gains, and the left drum's darkening of the slap (a fixed one-pole).
    gains: (f32, f32),
    lp: f32,
    lp_k: f32,
}

pub struct Sound {
    ears: Arc<Ears>,
    strokes: [Stroke; 16],
    next: usize,
    /// Where in the cycle (in quarter-beats, 0..64), and samples into this quarter.
    slot: usize,
    into: f32,
    /// How busy the beach is, smoothed (balls a second), and runs of strokes owed.
    busy: f32,
    run: u32,
    ran: usize,
    /// Samples until the flam's na.
    flam: f32,
    tide: f32,
    noise: Noise,
    track: [Track; 2],
}

/// Teentaal's theka: for each beat, the right drum's bol and whether the left drum joins it.
const THEKA: [(Bol, bool); 16] = [
    (Bol::Na, true),   // DHA (sam)
    (Bol::Tin, true),  // DHIN
    (Bol::Tin, true),  // DHIN
    (Bol::Na, true),   // DHA
    (Bol::Na, true),   // DHA
    (Bol::Tin, true),  // DHIN
    (Bol::Tin, true),  // DHIN
    (Bol::Na, true),   // DHA
    (Bol::Na, false),  // DHA on the khali, played open: na
    (Bol::Tin, false), // TIN
    (Bol::Tin, false), // TIN
    (Bol::Na, false),  // TA
    (Bol::Na, false),  // TA
    (Bol::Tin, true),  // DHIN
    (Bol::Tin, true),  // DHIN
    (Bol::Na, true),   // DHA
];

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Sound {
            ears,
            strokes: [Stroke::default(); 16],
            next: 0,
            slot: 0,
            into: 0.0,
            busy: 0.0,
            run: 0,
            ran: 0,
            flam: 0.0,
            tide: 0.0,
            noise: Noise::new(0x7AB1_A77A),
            track: [Track::new(6500.0, 0.002), Track::new(6500.0, 0.002)],
        }
    }

    /// A stroke of `bol` at `amp`, placed at `pan`; the left drum's pitch pushed up by `bend` (1 none).
    fn play(&mut self, bol: Bol, amp: f32, pan_at: f32, bend: f32, sr: f32) {
        let (table, base, click, click_s, dark) = match bol {
            Bol::Na => (&NA, DAYAN, 0.5, 0.004, false),
            Bol::Tin => (&TIN, DAYAN, 0.25, 0.003, false),
            Bol::Ti => (&TI, DAYAN, 0.6, 0.006, false),
            Bol::Re => (&TI, DAYAN * 1.03, 0.4, 0.004, false),
            Bol::Ghe => (&GHE, BAYAN, 0.2, 0.004, true),
            Bol::Ke => (&GHE, BAYAN * 1.6, 1.0, 0.02, true),
        };
        let closed = bol == Bol::Ke;
        let mut modes = [(0.0, 0.0, 0.0, 0.0); 5];
        for (m, (ratio, level, die)) in modes.iter_mut().zip(table.iter()) {
            // a closed stroke stops the head: everything dies at once
            let die = if closed { die.min(0.04) } else { *die };
            *m = (
                base * ratio,
                level * amp,
                (-6.9 / (die.max(1e-3) * sr)).exp(),
                0.0,
            );
        }
        let s = &mut self.strokes[self.next];
        *s = Stroke {
            modes,
            click: click * amp,
            click_k: (-6.9 / (click_s * sr)).exp(),
            dark,
            bend,
            bend_k: 1.0 - (-1.0 / (0.12 * sr)).exp(),
            now: 1.0,
            gains: pan(pan_at * 0.6),
            lp: 0.0,
            lp_k: 1.0 - (-std::f32::consts::TAU * 600.0 / sr).exp(),
        };
        self.next = (self.next + 1) % self.strokes.len();
    }

    /// What has happened since the last buffer: the hand's strokes are played at once.
    fn listen(&mut self, sr: f32) {
        let e = self.ears.clone();
        if e.steps.take() >= 1.0 {
            let p = e.step_pan.get();
            let p = if p.is_finite() {
                p.clamp(-1.0, 1.0)
            } else {
                0.0
            };
            // DHA, with the heel pressed into the left drum as it rings
            self.play(Bol::Na, 0.9, p, 1.0, sr);
            self.play(Bol::Ghe, 1.0, p * 0.5, HEEL, sr);
        }
        let bolted = e.bolted.take();
        if bolted >= 1.0 {
            self.run = (self.run + 4 + (bolted as u32).min(8)).min(16);
        }
        self.busy += e.laid.take().max(0.0);
        let wash = e.wash.get();
        let wash = if wash.is_finite() { wash } else { 0.0 };
        if wash > 0.03 && self.tide <= 0.03 {
            // the tide coming in: the ghran flam (ghe, and na just after) on sam, and the cycle starts
            // again
            self.play(Bol::Ghe, 1.0, 0.0, 1.0, sr);
            self.flam = FLAM_S * sr;
            self.slot = 0;
            self.into = 0.0;
        }
        self.tide = wash;
    }

    /// A quarter-beat has come round: what the theka and the beach play on it.
    fn quarter(&mut self, sr: f32) {
        let (beat, sub) = (self.slot / 4 % 16, self.slot % 4);
        // the beach's work over the last beat or so: balls set down, a running sum that keeps 0.8 of
        // itself a quarter-beat, so about 0.75 of the balls a second
        let busy = self.busy;
        self.busy *= 0.8;
        let full = (busy / 60.0).min(1.0);
        let lean = (self.slot as f32 * 0.37).sin() * 0.3;
        if self.run > 0 {
            // ti re ki ta, from its start, over whatever the theka had here
            let bol = [Bol::Ti, Bol::Re, Bol::Ke, Bol::Na][self.ran % 4];
            self.play(bol, 0.55, lean, 1.0, sr);
            self.ran += 1;
            self.run -= 1;
            return;
        }
        self.ran = 0;
        match sub {
            // a still beach keeps only the cycle's turn: a soft ghe on sam
            0 if beat == 0 && busy <= 2.0 => self.play(Bol::Ghe, 0.25, 0.0, 1.0, sr),
            0 if busy > 2.0 => {
                let (right, left) = THEKA[beat];
                let accent = if beat == 0 { 1.0 } else { 0.7 };
                self.play(right, accent * (0.45 + 0.35 * full), lean, 1.0, sr);
                if left {
                    self.play(Bol::Ghe, accent * 0.8, lean * 0.5, 1.0, sr);
                }
            }
            2 if busy > 18.0 => self.play(Bol::Ti, 0.35, -lean, 1.0, sr),
            1 | 3 if busy > 45.0 => {
                let bol = if sub == 1 { Bol::Re } else { Bol::Ke };
                self.play(bol, 0.25, lean, 1.0, sr);
            }
            _ => {}
        }
    }

    fn tick(&mut self, sr: f32) -> (f32, f32) {
        let quarter = BEAT_S / 4.0 * sr;
        self.into += 1.0;
        if self.into >= quarter {
            self.into -= quarter;
            self.slot = (self.slot + 1) % 64;
            self.quarter(sr);
        }
        if self.flam > 0.0 {
            self.flam -= 1.0;
            if self.flam <= 0.0 {
                self.play(Bol::Na, 0.8, 0.0, 1.0, sr);
            }
        }
        let (mut l, mut r) = (0.0, 0.0);
        for s in self.strokes.iter_mut() {
            if s.click == 0.0 && s.modes.iter().all(|m| m.1 == 0.0) {
                continue;
            }
            s.now += (s.bend - s.now) * s.bend_k;
            let mut y = 0.0;
            for m in s.modes.iter_mut() {
                if m.1 == 0.0 {
                    continue;
                }
                m.3 = (m.3 + m.0 * s.now / sr).fract();
                y += sine(m.3) * m.1;
                m.1 *= m.2;
                // died away: exactly silent, so no slow subnormal numbers linger (wasm has no
                // flush-to-zero)
                if m.1 < 1e-6 {
                    m.1 = 0.0;
                }
            }
            // the hand's slap: noise, darker on the left drum
            let mut n = 0.0;
            if s.click > 0.0 {
                n = self.noise.white() * s.click;
                s.click *= s.click_k;
                if s.click < 1e-5 {
                    s.click = 0.0;
                }
                if s.dark {
                    s.lp += s.lp_k * (n - s.lp);
                    n = s.lp * 3.0;
                }
            }
            let y = y + n;
            let (gl, gr) = s.gains;
            l += y * gl;
            r += y * gr;
        }
        (self.track[0].tick(l, sr), self.track[1].tick(r, sr))
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.listen(sr);
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let (l, r) = self.tick(sr);
            let (l, r) = (soft(l), soft(r));
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = r;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (l + r) * 0.5;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(buf: &[f32]) -> f32 {
        buf.iter().fold(0.0f32, |m, v| m.max(v.abs()))
    }

    #[test]
    fn a_footstep_is_heard_in_the_first_buffer() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 1024];
        s.render(&mut buf, 2, 48_000.0);
        assert!(peak(&buf) < 0.01, "a still beach is quiet");
        ears.steps.add(1.0);
        s.render(&mut buf, 2, 48_000.0);
        assert!(peak(&buf) > 0.1, "{}", peak(&buf));
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }

    #[test]
    fn a_busy_beach_plays_more_strokes_than_a_quiet_one() {
        let count = |balls: f32| {
            let ears = Arc::new(Ears::default());
            let mut s = Sound::new(ears.clone());
            let mut buf = vec![0.0f32; 2 * 480];
            let mut struck = 0;
            for _ in 0..1000 {
                ears.laid.add(balls);
                let before = s.next;
                s.render(&mut buf, 2, 48_000.0);
                struck += (s.next + 16 - before) % 16;
            }
            struck
        };
        assert!(count(1.0) > 2 * count(0.1), "{} {}", count(1.0), count(0.1));
    }
    /// Each stroke struck over `frames` samples, in order, a few samples at a time, known by its lowest mode's
    /// pitch and how fast it dies (na, tin and ti share a pitch; each bol has its own decay).
    fn struck(s: &mut Sound, frames: usize) -> Vec<(f32, f32)> {
        let mut buf = vec![0.0f32; 2 * 16];
        let mut out = Vec::new();
        for _ in 0..frames / 16 {
            let before = s.next;
            s.render(&mut buf, 2, 48_000.0);
            let mut k = before;
            while k != s.next {
                let m = s.strokes[k].modes[0];
                out.push((m.0, m.2));
                k = (k + 1) % s.strokes.len();
            }
        }
        out
    }

    fn hz(bol: Bol) -> (f32, f32) {
        let mut s = Sound::new(Arc::new(Ears::default()));
        s.play(bol, 1.0, 0.0, 1.0, 48_000.0);
        let m = s.strokes[0].modes[0];
        (m.0, m.2)
    }

    // Regression (8efbd7f4): a run's bols were picked by the quarter it fell on, so its "ti" could go unheard;
    // the crabs bolting now play ti re ki ta from its start.
    #[test]
    fn a_run_of_crabs_plays_ti_re_ki_ta_from_its_start() {
        let want = [
            hz(Bol::Ti),
            hz(Bol::Re),
            hz(Bol::Ke),
            hz(Bol::Na),
            hz(Bol::Ti),
        ];
        // the crabs bolt on each quarter of a beat in turn, and between them
        for wait in 0..8 {
            let ears = Arc::new(Ears::default());
            let mut s = Sound::new(ears.clone());
            struck(
                &mut s,
                48_000 * 3 + (48_000.0 * BEAT_S / 8.0) as usize * wait,
            );
            ears.bolted.add(1.0);
            let run = struck(&mut s, (48_000.0 * BEAT_S * 2.0) as usize);
            assert!(run.len() >= want.len(), "{run:?}");
            assert_eq!(
                run[..want.len()],
                want,
                "the run doesn't start on ti (wait {wait})"
            );
        }
    }

    // Regression (8efbd7f4): the tide's ghran struck its ghe and na on one sample; the na comes just after.
    #[test]
    fn the_tides_flam_strikes_its_na_just_after_its_ghe() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        struck(&mut s, 48_000 * 3);
        ears.wash.set(1.0);
        let first = struck(&mut s, 16);
        assert_eq!(first, [hz(Bol::Ghe)], "the ghe alone first");
        let after = struck(&mut s, (48_000.0 * FLAM_S * 2.0) as usize);
        assert_eq!(after, [hz(Bol::Na)], "then the na, just after");
    }
}
