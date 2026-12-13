//! Terra's sound: its own bells, and the open toy's sound beside them.
//!
//! The toy's sound changes hands through a mailbox (`Sound`): Terra posts the new toy's synth, or none when
//! its card is put away, and the audio thread takes it when it next can. The audio thread then owns the
//! synths it plays, so a moment when Terra holds the mailbox never silences a block; the new one rises from
//! nothing and the old one falls away in a few milliseconds instead of stopping mid-wave (a click); and a
//! synth done with goes back through the mailbox to be dropped on Terra's thread, never freed on the audio
//! thread.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// How long a toy's sound takes to fall away once another takes its place or its card is put away.
const FADE: f64 = 0.03;
/// How many synths may fall away at once (past that, one goes silent at once: only a burst of touches).
const FALLING: usize = 4;
/// How many synths the audio thread can hand back before Terra tidies (a frame's worth, with room).
const DONE: usize = 16;
/// Samples the mixer's scratch holds without growing: 8192 stereo frames, past any platform's block.
const BUF: usize = 8192 * 2;

/// The mailbox between Terra and its audio thread.
#[derive(Default)]
pub struct Mail {
    /// A change Terra asked for (`Some(None)`: no toy's sound) that the audio thread hasn't taken yet.
    next: Option<Option<Box<dyn Synth>>>,
    /// Synths the audio thread is done with, for Terra to drop.
    done: Vec<Box<dyn Synth>>,
}

/// Terra's end of the mailbox.
#[derive(Clone)]
pub struct Sound {
    mail: Arc<Mutex<Mail>>,
    /// The toy's level (f32 bits), eased toward on the audio thread.
    want: Arc<AtomicU32>,
    /// The rate the device plays at (f64 bits; 0 until the frame tells or the first block), so each toy's
    /// synth is prepared for it here (`Synth::prepare`), not rebuilt on the audio thread.
    rate: Arc<AtomicU64>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            mail: Arc::new(Mutex::new(Mail {
                next: None,
                done: Vec::with_capacity(DONE),
            })),
            want: Arc::new(AtomicU32::new(0f32.to_bits())),
            rate: Arc::new(AtomicU64::new(0)),
        }
    }
}

impl Sound {
    /// The toy's sound from now on (none: silence), and what the audio thread has let go of, dropped here.
    pub fn play(&self, mut synth: Option<Box<dyn Synth>>) {
        let rate = f64::from_bits(self.rate.load(Ordering::Relaxed));
        if let Some(s) = synth.as_mut().filter(|_| rate > 0.0) {
            s.prepare(rate);
        }
        let gone = {
            let mut m = self.mail.lock().unwrap_or_else(|e| e.into_inner());
            m.next = Some(synth);
            std::mem::replace(&mut m.done, Vec::with_capacity(DONE))
        };
        drop(gone);
    }

    /// The toy's level, 0..1.
    pub fn level(&self, v: f32) {
        self.want.store(v.to_bits(), Ordering::Relaxed);
    }

    /// Each frame: the synths the audio thread let go of, dropped here (never waiting on it).
    pub fn tidy(&self) {
        let gone = match self.mail.try_lock() {
            Ok(mut m) if !m.done.is_empty() => {
                std::mem::replace(&mut m.done, Vec::with_capacity(DONE))
            }
            _ => return,
        };
        drop(gone);
    }

    /// The audio thread's end.
    pub fn mixer(&self, bells: Box<dyn Synth>) -> Mixer {
        Mixer {
            bells,
            mail: self.mail.clone(),
            want: self.want.clone(),
            rate: self.rate.clone(),
            now: None,
            level: 0.0,
            falling: Vec::with_capacity(FALLING),
            // (room for the largest block a platform asks for, so the audio thread never grows it)
            buf: Vec::with_capacity(BUF),
        }
    }
}

/// Terra's sound on the audio thread: its own bells, and the open toy's sound beside them.
pub struct Mixer {
    bells: Box<dyn Synth>,
    mail: Arc<Mutex<Mail>>,
    want: Arc<AtomicU32>,
    rate: Arc<AtomicU64>,
    now: Option<Box<dyn Synth>>,
    level: f32,
    /// Synths falling away, each at its level.
    falling: Vec<(Box<dyn Synth>, f32)>,
    buf: Vec<f32>,
}

impl Mixer {
    /// The mail, if Terra isn't holding it: a new synth taken (the old one set falling), and the fallen
    /// handed back.
    fn collect(&mut self) {
        let Ok(mut m) = self.mail.try_lock() else {
            return;
        };
        if let Some(next) = m.next.take() {
            if let Some(old) = self.now.take() {
                if self.falling.len() < FALLING && self.level > 0.0 {
                    self.falling.push((old, self.level));
                } else if m.done.len() < m.done.capacity() {
                    m.done.push(old);
                } else {
                    // (Terra hasn't tidied for DONE changes: freed here rather than the list grown here)
                    drop(old);
                }
            }
            self.now = next;
            self.level = 0.0;
        }
        let mut i = 0;
        while i < self.falling.len() {
            if self.falling[i].1 <= 0.0 && m.done.len() < m.done.capacity() {
                m.done.push(self.falling.swap_remove(i).0);
            } else {
                i += 1;
            }
        }
    }

    /// `synth`'s sound added into `out` at a `level` moving toward `to` by `step` a frame.
    fn add(
        synth: &mut dyn Synth,
        buf: &mut Vec<f32>,
        out: &mut [f32],
        (channels, rate): (usize, f64),
        (level, to, step): (&mut f32, f32, f32),
    ) {
        buf.resize(out.len(), 0.0);
        buf.fill(0.0);
        synth.render(buf, channels, rate);
        for (i, o) in out.iter_mut().enumerate() {
            if i % channels == 0 {
                *level += (to - *level).clamp(-step, step);
            }
            *o += buf[i] * *level;
        }
    }
}

impl Synth for Mixer {
    fn prepare(&mut self, rate: f64) {
        self.rate.store(rate.to_bits(), Ordering::Relaxed);
        self.bells.prepare(rate);
        if let Some(s) = self.now.as_mut() {
            s.prepare(rate);
        }
        // (and one Terra posted before anyone knew the rate, not yet taken: this is a frame's thread)
        let mut m = self.mail.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(Some(s)) = m.next.as_mut() {
            s.prepare(rate);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.bells.render(out, channels, rate);
        if channels == 0 || rate <= 0.0 {
            return;
        }
        // (the rate as the device plays it, for the next toy's synth: a store, never a wait)
        self.rate.store(rate.to_bits(), Ordering::Relaxed);
        self.collect();
        let want = f32::from_bits(self.want.load(Ordering::Relaxed));
        let want = if want.is_finite() {
            want.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if let Some(s) = self.now.as_mut() {
            let step = (1.0 / (0.4 * rate)) as f32;
            Mixer::add(
                s.as_mut(),
                &mut self.buf,
                out,
                (channels, rate),
                (&mut self.level, want, step),
            );
        } else {
            self.level = 0.0;
        }
        let step = (1.0 / (FADE * rate)) as f32;
        for (s, level) in self.falling.iter_mut() {
            if *level > 0.0 {
                Mixer::add(
                    s.as_mut(),
                    &mut self.buf,
                    out,
                    (channels, rate),
                    (level, 0.0, step),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// A steady tone (`v` in every sample), which counts where it was dropped.
    struct Steady {
        v: f32,
        dropped_off_thread: Arc<AtomicUsize>,
        made_on: std::thread::ThreadId,
    }

    impl Synth for Steady {
        fn render(&mut self, out: &mut [f32], _: usize, _: f64) {
            out.fill(self.v);
        }
    }

    impl Drop for Steady {
        fn drop(&mut self) {
            if std::thread::current().id() != self.made_on {
                self.dropped_off_thread.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    struct Quiet;
    impl Synth for Quiet {
        fn render(&mut self, out: &mut [f32], _: usize, _: f64) {
            out.fill(0.0);
        }
    }

    const RATE: f64 = 48_000.0;

    fn steady(v: f32, off: &Arc<AtomicUsize>) -> Option<Box<dyn Synth>> {
        Some(Box::new(Steady {
            v,
            dropped_off_thread: off.clone(),
            made_on: std::thread::current().id(),
        }))
    }

    /// `blocks` blocks of 256 frames, stereo, appended to `heard`, pulled on a thread of their own (the
    /// audio thread's stand-in: a synth dropped there counts).
    fn pull(m: &mut Mixer, blocks: usize, heard: &mut Vec<f32>) {
        std::thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..blocks {
                    let mut b = vec![0.0f32; 512];
                    m.render(&mut b, 2, RATE);
                    heard.extend_from_slice(&b);
                }
            });
        });
    }

    fn largest_step(s: &[f32]) -> f32 {
        s.as_chunks::<2>()
            .0
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_toy_handed_to_another_falls_away_and_the_new_one_rises_without_a_click() {
        let off = Arc::new(AtomicUsize::new(0));
        let sound = Sound::default();
        let mut m = sound.mixer(Box::new(Quiet));
        let mut heard = Vec::new();
        sound.level(0.35);
        sound.play(steady(0.8, &off));
        pull(&mut m, 200, &mut heard);
        assert!(
            (heard[heard.len() - 2] - 0.28).abs() < 1e-3,
            "risen to its level"
        );
        // another light touched while the first card is up: the sound swaps at once
        sound.play(steady(-0.8, &off));
        pull(&mut m, 200, &mut heard);
        // the card put away: no toy's sound
        sound.level(0.0);
        sound.play(None);
        pull(&mut m, 50, &mut heard);
        // (the old one falling and the new one rising at once, each at its own pace: a few ten-thousandths
        // a sample, where a sound cut or started at its level steps 0.28 at once, twice over here)
        let most = 0.8 * (1.0 / (FADE * RATE) + 1.0 / (0.4 * RATE)) as f32 + 1e-6;
        assert!(
            largest_step(&heard) <= most,
            "a step of {} (most {most})",
            largest_step(&heard)
        );
        assert_eq!(heard[heard.len() - 2], 0.0, "silent once put away");
        sound.tidy();
        assert_eq!(
            off.load(Ordering::Relaxed),
            0,
            "dropped on the audio thread"
        );
        assert!(m.falling.is_empty() && m.now.is_none());
    }

    #[test]
    fn terra_holding_the_mailbox_never_silences_the_toy() {
        let off = Arc::new(AtomicUsize::new(0));
        let sound = Sound::default();
        let mut m = sound.mixer(Box::new(Quiet));
        sound.level(1.0);
        sound.play(steady(0.5, &off));
        let mut heard = Vec::new();
        pull(&mut m, 200, &mut heard);
        let held = sound.mail.lock().unwrap();
        let mut b = Vec::new();
        pull(&mut m, 1, &mut b);
        drop(held);
        assert!(b.iter().all(|&x| (x - 0.5).abs() < 1e-6), "{:?}", &b[..4]);
    }

    #[test]
    fn a_burst_of_touches_keeps_the_falling_bounded_and_frees_nothing_on_the_audio_thread() {
        let off = Arc::new(AtomicUsize::new(0));
        let sound = Sound::default();
        let mut m = sound.mixer(Box::new(Quiet));
        sound.level(0.35);
        let mut heard = Vec::new();
        for k in 0..40 {
            sound.play(steady(if k % 2 == 0 { 0.6 } else { -0.6 }, &off));
            pull(&mut m, 1 + k % 3, &mut heard);
            assert!(m.falling.len() <= FALLING + 1, "{}", m.falling.len());
        }
        sound.play(None);
        pull(&mut m, 100, &mut heard);
        sound.tidy();
        pull(&mut m, 10, &mut heard);
        sound.tidy();
        assert_eq!(off.load(Ordering::Relaxed), 0);
        assert!(heard.iter().all(|x| x.is_finite() && x.abs() <= 0.6));
    }

    #[test]
    fn a_level_that_is_not_a_number_is_silence() {
        let off = Arc::new(AtomicUsize::new(0));
        let sound = Sound::default();
        let mut m = sound.mixer(Box::new(Quiet));
        sound.play(steady(0.5, &off));
        sound.level(f32::NAN);
        let mut heard = Vec::new();
        pull(&mut m, 10, &mut heard);
        assert!(heard.iter().all(|&x| x == 0.0));
    }

    /// What a synth was told: prepared or rendered, at what rate, and whether on Terra's thread.
    type Told = Arc<Mutex<Vec<(&'static str, f64, bool)>>>;

    /// A synth that keeps the rates it was prepared for and rendered at, and where it was prepared.
    struct Picky {
        log: Told,
        made_on: std::thread::ThreadId,
    }

    impl Synth for Picky {
        fn prepare(&mut self, rate: f64) {
            let here = std::thread::current().id() == self.made_on;
            self.log.lock().unwrap().push(("prepare", rate, here));
        }
        fn render(&mut self, out: &mut [f32], _: usize, rate: f64) {
            out.fill(0.0);
            let mut l = self.log.lock().unwrap();
            if l.last().is_none_or(|e| e.0 != "render") {
                l.push(("render", rate, false));
            }
        }
    }

    #[test]
    fn a_toy_is_prepared_for_the_device_rate_on_terras_thread_before_it_plays() {
        let sound = Sound::default();
        let mut m = sound.mixer(Box::new(Quiet));
        let log: Told = Arc::new(Mutex::new(Vec::new()));
        let picky = || -> Option<Box<dyn Synth>> {
            Some(Box::new(Picky {
                log: log.clone(),
                made_on: std::thread::current().id(),
            }))
        };
        // before any block, nobody knows the rate: nothing to prepare for (it rebuilds in its first block)
        sound.play(picky());
        assert!(log.lock().unwrap().is_empty());
        // the device plays at 44.1 kHz (a browser, many headsets)
        std::thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..4 {
                    m.render(&mut [0.0f32; 512], 2, 44_100.0);
                }
            });
        });
        log.lock().unwrap().clear();
        sound.play(picky());
        let l = log.lock().unwrap().clone();
        assert_eq!(l, vec![("prepare", 44_100.0, true)], "told here, at once");
        // a frame that says the rate before its stream starts reaches the toy playing then
        // whether the toy's sound is playing or still in the mailbox
        for taken in [true, false] {
            let sound = Sound::default();
            let mut m = sound.mixer(Box::new(Quiet));
            sound.play(picky());
            if taken {
                m.collect();
            }
            log.lock().unwrap().clear();
            m.prepare(22_050.0);
            assert_eq!(
                log.lock().unwrap().clone(),
                vec![("prepare", 22_050.0, true)]
            );
        }
    }
}
