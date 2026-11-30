//! The window's sound, in its style's place and time: Foldès made *Metadata* (1971) on the National
//! Research Council of Canada's key-frame system, the artist drawing the keys and the computer the
//! drawings between, and the NFB credits its music to Maurice Blackburn and Alain Clavier (SOURCES.md);
//! what they played it on is not written down. So the window is voiced on an electronic studio of those
//! years, oscillators and a ladder filter, and played the way the picture is drawn: everything the frost
//! asks of it is taken only at each key drawing (`keys::KEY_S`) and the sound between two keys is made by
//! the machine, a straight line from one to the next, so every pitch glides and every level ramps. The
//! finger plays it as before (SOUND.md: "a little more musicality"):
//!
//! - **A touch strikes the glass**: a note on the pane's pentatonic scale by the touch's height, sounding
//!   at once and gliding in from the last note struck, ringing long on bare glass and cut short on thick
//!   frost; the filter closes behind it.
//! - **The warm finger on ice**: the melt's hiss and its snaps, and the wet glass singing, a resonant tone
//!   at the finger's height, its pitch carried from key to key.
//! - **The regrowth answers**: each crystal starting rings a small high note on the scale, gliding from the
//!   one before it, so a stroke's answer is a run of slides; a shake is a sweep of the filter and a cascade
//!   down the scale.
//! - Under them the freezing's ticks, as many as cells freezing.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use toy_kit::voice::analog::{Ladder, SampleHold, Vco, Wave};
use toy_kit::voice::{soft, Ear, Noise, Svf};
use toy_kit::Synth;

/// The scale: D major pentatonic, as semitones above D.
const SCALE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
/// D4.
const ROOT: f32 = 293.66;
/// Notes the window can hand the sound between two of its buffers.
const NOTES: usize = 32;

/// The frequency of a step of the scale (0 = D4, 5 = D5, …).
pub fn note(step: i32) -> f32 {
    let o = step.div_euclid(5);
    let s = SCALE[step.rem_euclid(5) as usize];
    ROOT * 2f32.powf(o as f32 + s / 12.0)
}

/// A height on the pane (0 at the top, 1 at the foot) as a step of the scale: two octaves, the foot
/// the lowest.
pub fn step_at(height: f64) -> i32 {
    ((1.0 - height.clamp(0.0, 1.0)) * 10.0).round() as i32
}

#[derive(Clone, Copy, Debug)]
pub enum Note {
    /// The glass struck: frequency, pan (-1..1), loudness, and how much frost damps it (0..1).
    Strike {
        f: f32,
        pan: f32,
        amp: f32,
        damp: f32,
    },
    /// A crystal starting: a small high note.
    Ping { f: f32, pan: f32, amp: f32 },
    /// The stove's warmth sweeping the glass.
    Rush,
}

/// One note handed over: its kind (1 strike, 2 ping, 3 rush) and its numbers.
#[derive(Default)]
struct Slot {
    kind: Ear,
    f: Ear,
    pan: Ear,
    amp: Ear,
    damp: Ear,
}

/// What the sound hears.
#[derive(Default)]
struct Ears {
    /// the freezing's ticks a second, and where
    rate: Ear,
    pan: Ear,
    /// the finger: the melt's loudness (0..1), its snaps a second, the glass's song (Hz, 0..1), where
    sizzle: Ear,
    snaps: Ear,
    sing_f: Ear,
    sing: Ear,
    touch_pan: Ear,
    /// the notes, a ring: `written` counts every one handed over (wrapping), the one `n` in `n % NOTES`
    notes: [Slot; NOTES],
    written: std::sync::atomic::AtomicU32,
}

#[derive(Clone, Default)]
pub struct Crackle(Arc<Ears>);

impl Crackle {
    pub fn set(&self, rate: f32, pan: f32) {
        self.0.rate.set(rate);
        self.0.pan.set(pan);
    }
    /// The finger: how loud the melt is, how many snaps a second, the glass's song, where.
    pub fn touch(&self, sizzle: f32, snaps: f32, sing_f: f32, sing: f32, pan: f32) {
        let e = &self.0;
        e.sizzle.set(sizzle);
        e.snaps.set(snaps);
        e.sing_f.set(sing_f);
        e.sing.set(sing);
        e.touch_pan.set(pan);
    }
    pub fn play(&self, n: Note) {
        let e = &self.0;
        let at = e.written.load(Ordering::Relaxed);
        let s = &e.notes[at as usize % NOTES];
        match n {
            Note::Strike { f, pan, amp, damp } => {
                s.kind.set(1.0);
                s.f.set(f);
                s.pan.set(pan);
                s.amp.set(amp);
                s.damp.set(damp);
            }
            Note::Ping { f, pan, amp } => {
                s.kind.set(2.0);
                s.f.set(f);
                s.pan.set(pan);
                s.amp.set(amp);
            }
            Note::Rush => s.kind.set(3.0),
        }
        // the note's numbers are seen before its count
        e.written.store(at.wrapping_add(1), Ordering::Release);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Studio::new(self.0.clone()))
    }
}

/// A value taken at each key and drawn in a straight line from the last key's to it.
#[derive(Clone, Copy, Default)]
struct Line {
    from: f32,
    to: f32,
}

impl Line {
    fn key(&mut self, v: f32) {
        self.from = self.to;
        self.to = v;
    }
    fn at(&self, x: f32) -> f32 {
        self.from + (self.to - self.from) * x
    }
}

/// A struck or pinged note: an oscillator through the ladder, its pitch gliding from where the last one
/// was over one key's time, its level and the filter falling away.
#[derive(Default)]
struct Tone {
    vco: Vco,
    lad: Ladder,
    from_hz: f32,
    hz: f32,
    /// seconds since it began; how long it rings (seconds to fall to a third); how loud; where
    t: f32,
    ring: f32,
    amp: f32,
    pan: f32,
    wave_saw: bool,
    live: bool,
}

impl Tone {
    fn start(&mut self, from: f32, hz: f32, amp: f32, ring: f32, pan: f32, saw: bool) {
        self.from_hz = if from > 0.0 { from } else { hz };
        self.hz = hz;
        self.t = 0.0;
        self.ring = ring.max(0.02);
        self.amp = amp;
        self.pan = pan;
        self.wave_saw = saw;
        self.live = true;
    }
    fn tick(&mut self, key_s: f32, sr: f32) -> f32 {
        if !self.live {
            return 0.0;
        }
        let g = (self.t / key_s).min(1.0);
        let hz = self.from_hz * (self.hz / self.from_hz).powf(g);
        let attack = (self.t / 0.004).min(1.0);
        let env = attack * attack * (-self.t / self.ring).exp() * self.amp;
        self.t += 1.0 / sr;
        if env < 1e-5 && self.t > 0.01 {
            self.live = false;
            self.lad = Ladder::default();
            return 0.0;
        }
        let wave = if self.wave_saw {
            Wave::Saw
        } else {
            Wave::Triangle
        };
        let x = self.vco.tick(wave, hz, sr);
        // the filter opens with the note and closes behind it
        let cut = hz * (1.5 + 6.0 * (-self.t / (self.ring * 0.5)).exp());
        self.lad.tick(x, cut.min(sr * 0.4), 0.25, sr) * env
    }
}

pub struct Studio {
    ears: Arc<Ears>,
    read: u32,
    noise: Noise,
    /// samples into the key, and its length
    in_key: f32,
    key_len: f32,
    rate: Line,
    pan: Line,
    sizzle: Line,
    snaps: Line,
    sing_f: Line,
    sing: Line,
    touch_pan: Line,
    strikes: [Tone; 4],
    pings: [Tone; 8],
    next_strike: usize,
    next_ping: usize,
    last_strike: f32,
    last_ping: f32,
    // the freezing's ticks and the melt's snaps: their clocks and their rings
    ticks: SampleHold,
    tick_ring: Svf,
    /// samples each ring has left to sound since it was last struck (then it is let go, never left to
    /// decay into subnormals)
    tick_left: f32,
    snap_left: f32,
    snap_clock: SampleHold,
    snap_ring: Svf,
    hiss: Svf,
    // the song: its oscillator and filter
    song: Vco,
    song_lad: Ladder,
    // the shake: the sweep's age (negative: none), its filter, and the cascade's notes still to come
    rush: f32,
    rush_lad: Ladder,
    cascade: [(f32, i32, f32, f32); 14],
    cascade_left: usize,
}

impl Studio {
    fn new(ears: Arc<Ears>) -> Studio {
        let read = ears.written.load(Ordering::Acquire);
        Studio {
            ears,
            read,
            noise: Noise::new(0x1971_0F01),
            in_key: 0.0,
            key_len: 1.0,
            rate: Line::default(),
            pan: Line::default(),
            sizzle: Line::default(),
            snaps: Line::default(),
            sing_f: Line::default(),
            sing: Line::default(),
            touch_pan: Line::default(),
            strikes: Default::default(),
            pings: Default::default(),
            next_strike: 0,
            next_ping: 0,
            last_strike: 0.0,
            last_ping: 0.0,
            ticks: SampleHold::new(0x0F01_D3E5),
            tick_ring: Svf::default(),
            tick_left: 0.0,
            snap_left: 0.0,
            snap_clock: SampleHold::new(0x5AA9_0001),
            snap_ring: Svf::default(),
            hiss: Svf::default(),
            song: Vco::default(),
            song_lad: Ladder::default(),
            rush: -1.0,
            rush_lad: Ladder::default(),
            cascade: [(0.0, 0, 0.0, 0.0); 14],
            cascade_left: 0,
        }
    }

    /// A key drawing: everything the window asks for is taken now, and drawn toward over the next key.
    fn key(&mut self) {
        let e = &self.ears;
        let c = |v: f32| if v.is_finite() { v } else { 0.0 };
        self.rate.key(c(e.rate.get()).clamp(0.0, 400.0));
        self.pan.key(c(e.pan.get()).clamp(-1.0, 1.0));
        self.sizzle.key(c(e.sizzle.get()).clamp(0.0, 1.0));
        self.snaps.key(c(e.snaps.get()).clamp(0.0, 200.0));
        let f = c(e.sing_f.get()).clamp(0.0, 4000.0);
        // the song's pitch: a new song starts on its note rather than sliding up from nothing
        // and an ending one keeps its note while it fades, rather than diving with the pitch the window
        // no longer sends
        if f <= 0.0 {
            self.sing_f.key(self.sing_f.to);
        } else {
            if self.sing.to <= 0.0 || self.sing_f.to <= 0.0 {
                self.sing_f.to = f;
            }
            self.sing_f.key(f);
        }
        self.sing.key(c(e.sing.get()).clamp(0.0, 1.0));
        self.touch_pan.key(c(e.touch_pan.get()).clamp(-1.0, 1.0));
    }

    fn strike(&mut self, hz: f32, amp: f32, damp: f32, pan: f32) {
        let ring = 0.9 * (1.0 - 0.88 * damp);
        let from = self.last_strike;
        self.strikes[self.next_strike].start(from, hz, amp, ring, pan, true);
        self.next_strike = (self.next_strike + 1) % self.strikes.len();
        self.last_strike = hz;
    }

    fn ping(&mut self, hz: f32, amp: f32, pan: f32) {
        let from = self.last_ping;
        self.pings[self.next_ping].start(from, hz, amp * 3.5, 0.3, pan, false);
        self.next_ping = (self.next_ping + 1) % self.pings.len();
        self.last_ping = hz;
    }

    fn take_notes(&mut self) {
        let written = self.ears.written.load(Ordering::Acquire);
        // overrun: the latest notes but one, so the slot the window writes next is never read
        if written.wrapping_sub(self.read) >= NOTES as u32 {
            self.read = written.wrapping_sub(NOTES as u32 - 1);
        }
        while self.read != written {
            let s = &self.ears.notes[self.read as usize % NOTES];
            let c = |v: f32| if v.is_finite() { v } else { 0.0 };
            let (f, pan, amp) = (
                c(s.f.get()).clamp(20.0, 8000.0),
                c(s.pan.get()).clamp(-1.0, 1.0),
                c(s.amp.get()).clamp(0.0, 1.0),
            );
            match s.kind.get() as i32 {
                1 => {
                    let damp = c(s.damp.get()).clamp(0.0, 1.0);
                    self.strike(f, amp, damp, pan);
                }
                2 => self.ping(f, amp, pan),
                3 => self.shake(),
                _ => {}
            }
            self.read = self.read.wrapping_add(1);
        }
    }

    /// The shake: the filter swept open over noise, and a cascade down the scale from the top of the pane
    /// to its foot, each note sliding into the next.
    fn shake(&mut self) {
        self.rush = 0.0;
        for i in 0..14 {
            let r = self.noise.white() * 0.5 + 0.5;
            let at = 0.11 * i as f32 + 0.02 * r;
            let step = 15 - i as i32 - if self.noise.white() < -0.4 { 1 } else { 0 };
            let pan = -0.6 + 1.2 * i as f32 / 13.0;
            let amp = 0.10 * (1.0 - 0.5 * i as f32 / 13.0);
            self.cascade[i] = (at, step, pan, amp);
        }
        self.cascade_left = 14;
    }
}

fn place(s: f32, pan: f32) -> (f32, f32) {
    let p = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (s * p.cos(), s * p.sin())
}

impl Synth for Studio {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let dt = 1.0 / sr;
        self.take_notes();
        let key_s = crate::keys::KEY_S as f32;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            if self.in_key <= 0.0 {
                self.key();
                self.key_len = key_s * sr;
                self.in_key = self.key_len;
            }
            let x = 1.0 - self.in_key / self.key_len;
            self.in_key -= 1.0;
            let (mut l, mut r) = (0.0f32, 0.0f32);
            // the struck notes and the crystals' answers
            for t in self.strikes.iter_mut() {
                let y = t.tick(key_s, sr);
                let (a, b) = place(y, t.pan);
                l += a;
                r += b;
            }
            for t in self.pings.iter_mut() {
                let y = t.tick(key_s, sr);
                let (a, b) = place(y, t.pan);
                l += a;
                r += b;
            }
            // the freezing's ticks: a random clock, each tick a short ring high up
            let rate_now = self.rate.at(x);
            let mut imp = 0.0;
            if rate_now > 0.05 {
                let (v, new) = self.ticks.tick(rate_now * 2.0, sr);
                if new && v < 0.5 {
                    imp = 0.5 + v;
                }
            }
            let mut tick = 0.0;
            if imp > 0.0 {
                self.tick_left = 0.03 * sr;
            }
            if self.tick_left > 0.0 {
                self.tick_left -= 1.0;
                tick = self.tick_ring.tick(imp, 5200.0, 0.15, sr).band * 0.25;
                if self.tick_left <= 0.0 {
                    self.tick_ring = Svf::default();
                }
            }
            let (a, b) = place(tick, self.pan.at(x));
            l += a;
            r += b;
            // the finger: the melt's hiss and snaps, and the glass's song
            let tp = self.touch_pan.at(x);
            let sz = self.sizzle.at(x);
            let mut finger = 0.0;
            if sz > 1e-3 {
                finger += self.hiss.tick(self.noise.white(), 3400.0, 0.8, sr).band * sz * 0.06;
            }
            let sn = self.snaps.at(x);
            let mut snap = 0.0;
            if sn > 0.05 {
                let (v, new) = self.snap_clock.tick(sn * 2.0, sr);
                if new && v < 0.5 {
                    snap = 0.6 + v;
                }
            }
            if snap > 0.0 {
                self.snap_left = 0.04 * sr;
            }
            if self.snap_left > 0.0 {
                self.snap_left -= 1.0;
                finger += self.snap_ring.tick(snap, 2100.0, 0.2, sr).band * 0.1;
                if self.snap_left <= 0.0 {
                    self.snap_ring = Svf::default();
                }
            }
            let sing = self.sing.at(x);
            if sing > 1e-3 {
                let hz = self.sing_f.at(x).max(40.0);
                let o = self.song.tick(Wave::Saw, hz, sr);
                finger += self.song_lad.tick(o, hz * 2.2, 0.6, sr) * sing * 0.07;
            }
            let (a, b) = place(finger, tp);
            l += a;
            r += b;
            // the shake: the filter swept open over noise, and its cascade
            if self.rush >= 0.0 {
                let age = self.rush;
                let cut = 150.0 * (5000.0f32 / 150.0).powf((age / 0.9).min(1.0));
                let lvl = (age / 0.05).min(1.0) * (-(age - 0.9).max(0.0) / 0.3).exp();
                let y = self.rush_lad.tick(self.noise.white(), cut, 0.35, sr) * lvl * 0.12;
                l += y;
                r += y;
                self.rush += dt;
                while self.cascade_left > 0 {
                    let i = 14 - self.cascade_left;
                    let (at, step, pan, amp) = self.cascade[i];
                    if age < at {
                        break;
                    }
                    self.ping(note(step), amp, pan);
                    self.cascade_left -= 1;
                }
                if age > 2.5 && self.cascade_left == 0 {
                    self.rush = -1.0;
                    self.rush_lad = Ladder::default();
                }
            }
            let (l, r) = (soft(l * 2.3), soft(r * 2.3));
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

    const R: f64 = 48000.0;

    fn render(c: &Crackle, s: &mut Box<dyn Synth>, secs: f64) -> Vec<f32> {
        let mut out = vec![0.0; (secs * R) as usize * 2];
        for chunk in out.chunks_mut(960) {
            s.render(chunk, 2, R);
        }
        let _ = c;
        out.chunks(2).map(|f| (f[0] + f[1]) * 0.5).collect()
    }

    /// The strongest frequency in a stretch (a plain DFT over a band, fine enough for a test).
    fn peak_hz(x: &[f32], lo: f32, hi: f32) -> f32 {
        let mut best = (0.0, lo);
        let mut f = lo;
        while f < hi {
            let w = std::f32::consts::TAU * f / R as f32;
            let (mut re, mut im) = (0.0f32, 0.0f32);
            for (i, v) in x.iter().enumerate() {
                re += v * (w * i as f32).cos();
                im += v * (w * i as f32).sin();
            }
            let m = re * re + im * im;
            if m > best.0 {
                best = (m, f);
            }
            f += 1.0;
        }
        best.1
    }

    #[test]
    fn a_strike_rings_at_the_height_s_note_without_a_click() {
        for (h, want) in [
            (0.95, note(step_at(0.95))),
            (0.5, note(step_at(0.5))),
            (0.05, note(step_at(0.05))),
        ] {
            let c = Crackle::default();
            let mut s = c.synth();
            c.play(Note::Strike {
                f: want,
                pan: 0.0,
                amp: 0.25,
                damp: 0.0,
            });
            let x = render(&c, &mut s, 1.0);
            let got = peak_hz(&x[2400..2400 + 9600], want * 0.8, want * 1.2);
            // the onset rises, not steps: the level in its first 0.1 ms against its loudest 1 ms
            let lvl = |a: usize, b: usize| x[a..b].iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let first = lvl(0, 5);
            let loud = (0..20)
                .map(|k| lvl(k * 48, k * 48 + 48))
                .fold(0.0f32, f32::max);
            let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            println!("measured: strike at height {h}: wants {want:.1} Hz, rings at {got:.1} Hz; its first 0.1 ms at {:.0}% of its loudest; peak {peak:.2}", 100.0 * first / loud);
            assert!(first < loud * 0.1);
            assert!((got - want).abs() < want * 0.01 + 2.0, "{got} vs {want}");
            assert!(peak < 0.5);
        }
    }

    #[test]
    fn a_second_strike_slides_in_from_the_first() {
        let c = Crackle::default();
        let mut s = c.synth();
        let (a, b) = (note(0), note(4));
        let strike = |f| Note::Strike {
            f,
            pan: 0.0,
            amp: 0.25,
            damp: 0.0,
        };
        c.play(strike(a));
        render(&c, &mut s, 0.5);
        c.play(strike(b));
        let x = render(&c, &mut s, 0.6);
        let early = peak_hz(&x[0..2400], a * 0.8, b * 1.2);
        let late = peak_hz(&x[12000..21600], a * 0.8, b * 1.2);
        println!("measured: a second strike: {early:.0} Hz at first, {late:.0} Hz a key later (from {a:.0} to {b:.0})");
        assert!(early < (a * b).sqrt(), "{early}");
        assert!((late - b).abs() < b * 0.02, "{late}");
    }

    #[test]
    fn a_song_let_go_keeps_its_note_as_it_fades() {
        let c = Crackle::default();
        let mut s = c.synth();
        let f = note(5);
        c.touch(0.0, 0.0, f, 0.8, 0.0);
        render(&c, &mut s, 0.6);
        c.touch(0.0, 0.0, 0.0, 0.0, 0.0);
        // the next key takes the lift (at once: keys fall every 0.2 s); over the fade it stays at its note
        let x = render(&c, &mut s, 0.5);
        let tail = &x[480..7680];
        let got = peak_hz(tail, 40.0, f * 1.5);
        println!("measured: the song let go sounds at {got:.0} Hz as it fades (its note {f:.0})");
        assert!((got - f).abs() < f * 0.03, "{got}");
    }

    #[test]
    fn frost_damps_the_strike() {
        let ring = |damp: f32| {
            let c = Crackle::default();
            let mut s = c.synth();
            c.play(Note::Strike {
                f: note(5),
                pan: 0.0,
                amp: 0.25,
                damp,
            });
            let x = render(&c, &mut s, 1.2);
            let tail = &x[(0.4 * R) as usize..(0.5 * R) as usize];
            (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt()
        };
        let (bare, frost) = (ring(0.0), ring(1.0));
        println!(
            "measured: strike's ring 0.4 s on: bare glass {:.1} dBFS, under thick frost {:.1} dBFS",
            20.0 * bare.log10(),
            20.0 * frost.log10()
        );
        assert!(bare > frost * 6.0);
    }

    #[test]
    fn the_scale_is_pentatonic_and_rises_up_the_pane() {
        let notes: Vec<f32> = (0..=10).map(note).collect();
        println!(
            "measured: the scale, foot to top: {:?}",
            notes.iter().map(|f| format!("{f:.0}")).collect::<Vec<_>>()
        );
        assert!(step_at(0.0) > step_at(1.0));
        assert!((note(5) / note(0) - 2.0).abs() < 1e-3);
    }

    #[test]
    fn many_pings_stay_soft() {
        let c = Crackle::default();
        let mut s = c.synth();
        // a hard stroke and its answer: a strike, the finger's sizzle and song at their loudest, then
        // eighteen pings 0.08 s apart over it, and a shake
        c.play(Note::Strike {
            f: note(3),
            pan: 0.0,
            amp: 0.22,
            damp: 0.0,
        });
        c.play(Note::Rush);
        c.touch(1.0, 60.0, note(4), 1.0, 0.0);
        let mut x = render(&c, &mut s, 0.6);
        for k in 0..18 {
            c.play(Note::Ping {
                f: note(5 + k % 7),
                pan: 0.0,
                amp: 0.14,
            });
            x.extend(render(&c, &mut s, 0.08));
        }
        x.extend(render(&c, &mut s, 1.0));
        let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        println!("measured: a strike, a rush, the sizzle, snaps and song at their loudest, eighteen pings: peak {peak:.2}");
        assert!(peak < 0.6);
    }
}
