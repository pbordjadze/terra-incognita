//! The mixer's invariants (steam press invariants 5, Dec 26 2026): Terra's mailbox and its audio thread played
//! by any interleaving a frame and a device can make (toys posted and put away in bursts, levels that are not
//! numbers, blocks of any size, the device's rate moving mid-stream, the frame telling the rate, Terra holding
//! the mailbox through a block, Terra slow to tidy), held to what `mixer.rs` promises:
//!
//! - a synth plays only at the rate it was prepared for, prepared on Terra's thread before it plays once the
//!   device's rate is known (one posted before that, only at the first rate it played at);
//! - the audio thread never asks the heap, and never drops a synth (each goes back to Terra's thread);
//! - every block is finite and no louder than every synth playing at full scale at once;
//! - the toy posted last plays within a few frames, after a rate move too, and rises to its level;
//! - a block at a rate no device plays (zero, NaN, infinite) is the bells' alone, and no synth is ever
//!   prepared for such a rate;
//! - once the card is put away and a few frames pass, every synth has been dropped (nothing kept).
//!
//! Two branches random play can't reach have a test each (the falling list full, a toy posted between
//! `tidy`'s two locks). Not held here: that a handover never clicks (a rate move silences by design; the
//! unit test in `mixer.rs` holds one handover to it).
//!
//! `cargo test -p terra --lib mixer::invariants` (no GPU); `INVARIANT_CASES=n` for a deeper sweep,
//! `INVARIANT_SEED=n` replays the case a failure named.
use super::*;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize};

/// splitmix64, seeded (the kit's invariants' generator: the same cases on every machine).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
}

thread_local! {
    /// Set while the mixer renders: the audio thread's stand-in.
    static ON_AUDIO: Cell<bool> = const { Cell::new(false) };
}

/// What every probe of one case shares: counts, and the first broken promise, if any.
#[derive(Default)]
struct Ledger {
    made: AtomicUsize,
    dropped: AtomicUsize,
    dropped_on_audio: AtomicUsize,
    /// Played at a rate it wasn't prepared for (or, never prepared, at a second rate).
    wrong_rate: AtomicUsize,
    /// Prepared on the audio thread.
    prepared_on_audio: AtomicUsize,
    /// Prepared for a rate no device plays.
    junk_rate: AtomicUsize,
    /// Played unprepared though posted once the device's rate was known.
    unprepared: AtomicUsize,
}

/// A synth that holds itself to the mixer's promises: a steady value, the rate it was prepared for kept.
struct Probe {
    id: usize,
    v: f32,
    /// The rate it was last prepared for (f64 bits; 0: never), or first played at if never prepared.
    at: f64,
    /// Posted once the device's rate was known: Terra's thread must have prepared it before it plays (else
    /// it would rebuild on the audio thread).
    must_prepare: bool,
    /// The probe being listened for, and whether it has been heard.
    heard: Arc<(AtomicUsize, AtomicBool)>,
    ledger: Arc<Ledger>,
}

impl Synth for Probe {
    fn prepare(&mut self, rate: f64) {
        if ON_AUDIO.get() {
            self.ledger
                .prepared_on_audio
                .fetch_add(1, Ordering::Relaxed);
        }
        if !(rate.is_finite() && rate > 0.0) {
            self.ledger.junk_rate.fetch_add(1, Ordering::Relaxed);
        }
        self.at = rate;
    }
    fn render(&mut self, out: &mut [f32], _: usize, rate: f64) {
        if self.at == 0.0 && self.must_prepare {
            self.ledger.unprepared.fetch_add(1, Ordering::Relaxed);
            self.at = rate;
        } else if self.at == 0.0 {
            self.at = rate;
        } else if self.at != rate {
            self.ledger.wrong_rate.fetch_add(1, Ordering::Relaxed);
        }
        if self.heard.0.load(Ordering::Relaxed) == self.id {
            self.heard.1.store(true, Ordering::Relaxed);
        }
        out.fill(self.v);
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.ledger.dropped.fetch_add(1, Ordering::Relaxed);
        if ON_AUDIO.get() {
            self.ledger.dropped_on_audio.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Terra's bells: silent, but held to the same thread rules.
struct Bells(Arc<AtomicBool>);
impl Synth for Bells {
    fn prepare(&mut self, _: f64) {
        if ON_AUDIO.get() {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    fn render(&mut self, out: &mut [f32], _: usize, _: f64) {
        out.fill(0.0);
    }
}

const RATES: [f64; 5] = [48_000.0, 44_100.0, 96_000.0, 24_000.0, 16_000.0];

/// One case: Terra's frame and the device's blocks, interleaved as `rng` says.
struct Case {
    rng: Rng,
    sound: Sound,
    mixer: Mixer,
    ledger: Arc<Ledger>,
    heard: Arc<(AtomicUsize, AtomicBool)>,
    bells_on_audio: Arc<AtomicBool>,
    rate: f64,
    /// The last probe posted (0: none, the card put away).
    posted: usize,
    out: Vec<f32>,
    failures: Vec<String>,
}

impl Case {
    fn new(seed: u64) -> Case {
        let bells_on_audio = Arc::new(AtomicBool::new(false));
        let sound = Sound::default();
        let mixer = sound.mixer(Box::new(Bells(bells_on_audio.clone())));
        let mut rng = Rng(seed ^ 0x51EE_D0F0_1A7E_5EED);
        let rate = RATES[rng.below(RATES.len())];
        Case {
            rng,
            sound,
            mixer,
            ledger: Arc::default(),
            heard: Arc::default(),
            bells_on_audio,
            rate,
            posted: 0,
            out: Vec::with_capacity(BUF),
            failures: Vec::new(),
        }
    }

    fn post(&mut self) {
        let v = (self.rng.f() * 2.0 - 1.0) as f32;
        self.post_at(v);
    }

    fn post_at(&mut self, v: f32) {
        let id = self.ledger.made.fetch_add(1, Ordering::Relaxed) + 1;
        self.sound.play(Some(Box::new(Probe {
            id,
            v,
            at: 0.0,
            must_prepare: self.sound.rate.load(Ordering::Relaxed) != 0,
            heard: self.heard.clone(),
            ledger: self.ledger.clone(),
        })));
        self.posted = id;
    }

    /// A block of `frames` frames at the device's rate, Terra perhaps holding the mailbox through it.
    fn block(&mut self, frames: usize, held: bool) {
        self.block_at(frames, held, self.rate);
    }

    fn block_at(&mut self, frames: usize, held: bool, rate: f64) {
        let channels = 1 + self.rng.below(2);
        let n = (frames * channels).min(BUF);
        self.out.clear();
        self.out.resize(n, 0.0);
        let mail = self.sound.mail.clone();
        let guard = held.then(|| mail.lock().unwrap_or_else(|e| e.into_inner()));
        ON_AUDIO.set(true);
        let before = toy_kit::heap::calls_here();
        self.mixer.render(&mut self.out, channels, rate);
        let after = toy_kit::heap::calls_here();
        ON_AUDIO.set(false);
        drop(guard);
        if let (Some(a), Some(b)) = (before, after) {
            if b != a {
                self.failures
                    .push(format!("the audio thread asked the heap {} times", b - a));
            }
        }
        // every synth at full scale at once: the toy's and those falling (the bells are silent here)
        let loudest = (1 + FALLING) as f32 + 1e-4;
        if let Some(x) = self
            .out
            .iter()
            .find(|x| !x.is_finite() || x.abs() > loudest)
        {
            self.failures
                .push(format!("a sample of {x} (loudest {loudest})"));
        }
    }

    /// Terra's frame: maybe a toy posted or put away, a level, then the tidy (unless Terra is slow).
    fn frame(&mut self) {
        match self.rng.below(10) {
            0..=1 => self.post(),
            2 => {
                self.sound.play(None);
                self.posted = 0;
            }
            3 => {
                let wild = [f32::NAN, f32::INFINITY, -1.0, 2.0, 0.0, 1e-30];
                self.sound.level(wild[self.rng.below(wild.len())]);
            }
            4..=6 => self.sound.level(self.rng.f() as f32),
            _ => {}
        }
        if !self.rng.chance(0.15) {
            self.sound.tidy();
        }
    }

    fn step(&mut self) {
        match self.rng.below(20) {
            0..=7 => self.frame(),
            8..=15 => {
                let frames = [1, 64, 256, 441, 512, 1024, 4096, 8192][self.rng.below(8)];
                let held = self.rng.chance(0.1);
                self.block(frames, held);
            }
            16 => self.rate = RATES[self.rng.below(RATES.len())],
            // a platform's junk: a block at a rate no device plays
            17 if self.rng.chance(0.3) => {
                let junk = [0.0, -48_000.0, f64::NAN, f64::INFINITY][self.rng.below(4)];
                self.block_at(256, false, junk);
                if self.out.iter().any(|&x| x != 0.0) {
                    self.failures
                        .push(format!("a block at a rate of {junk} not the bells' alone"));
                }
            }
            17 => {
                // the frame tells the device's rate (a platform's prepare, off the audio thread)
                if self.rng.chance(0.1) {
                    self.mixer.prepare([0.0, f64::NAN][self.rng.below(2)]);
                } else {
                    self.rate = RATES[self.rng.below(RATES.len())];
                    self.mixer.prepare(self.rate);
                }
            }
            _ => {
                // a burst of touches: lights hopped faster than a block
                for _ in 0..1 + self.rng.below(8) {
                    self.post();
                }
            }
        }
    }

    /// The device and Terra's frame, steady: `n` blocks of 256 frames, each followed by a frame's tidy.
    fn steady(&mut self, n: usize) {
        for _ in 0..n {
            self.block(256, false);
            self.sound.tidy();
        }
    }

    fn run(mut self, steps: usize) -> Vec<String> {
        for _ in 0..steps {
            self.step();
        }
        // the toy posted last is heard within a few frames, after a rate move too
        self.sound.level(1.0);
        self.post_at(0.5);
        self.heard.0.store(self.posted, Ordering::Relaxed);
        if self.rng.chance(0.5) {
            self.steady(2);
            self.rate =
                RATES[(RATES.iter().position(|&r| r == self.rate).unwrap_or(0) + 1) % RATES.len()];
            // (played before the move doesn't count)
            self.heard.1.store(false, Ordering::Relaxed);
        }
        self.steady(4);
        if !self.heard.1.load(Ordering::Relaxed) {
            self.failures
                .push("the toy posted last not played in four frames".into());
        }
        // and it rises to its level: 0.5 at full, once its 0.4 s rise and the others' falls are done
        self.steady((0.5 * self.rate / 256.0) as usize);
        if let Some(x) = self.out.iter().find(|&&x| (x - 0.5).abs() > 1e-4) {
            self.failures.push(format!(
                "the toy posted last at {x} after half a second, not its level 0.5"
            ));
        }
        // the card put away: every synth dropped once its fall is done (Terra's frames go on)
        self.sound.play(None);
        self.steady(40);
        let (made, dropped) = (
            self.ledger.made.load(Ordering::Relaxed),
            self.ledger.dropped.load(Ordering::Relaxed),
        );
        if made != dropped {
            self.failures.push(format!(
                "{} of {made} synths still kept after the card was put away",
                made - dropped
            ));
        }
        let l = &self.ledger;
        for (n, what) in [
            (&l.dropped_on_audio, "dropped on the audio thread"),
            (&l.wrong_rate, "played at a rate they weren't prepared for"),
            (&l.prepared_on_audio, "prepared on the audio thread"),
            (&l.junk_rate, "prepared for a rate no device plays"),
            (
                &l.unprepared,
                "played unprepared though posted once the rate was known",
            ),
        ] {
            let n = n.load(Ordering::Relaxed);
            if n > 0 {
                self.failures.push(format!("{n} synths {what}"));
            }
        }
        if self.bells_on_audio.load(Ordering::Relaxed) {
            self.failures
                .push("the bells prepared on the audio thread".into());
        }
        self.failures
    }
}

fn env(name: &str) -> Option<u64> {
    std::env::var(name).ok()?.parse().ok()
}

#[test]
fn the_mailbox_keeps_its_promises_under_any_interleaving() {
    let seeds: Vec<u64> = match env("INVARIANT_SEED") {
        Some(s) => vec![s],
        None => (1..=env("INVARIANT_CASES").unwrap_or(400)).collect(),
    };
    let mut broken = Vec::new();
    for seed in seeds {
        let failures = Case::new(seed).run(120);
        if !failures.is_empty() {
            let mut failures = failures;
            failures.dedup();
            failures.truncate(4);
            broken.push(format!("seed {seed}: {}", failures.join("; ")));
        }
    }
    assert!(
        broken.is_empty(),
        "{} cases broke the mixer's promises (INVARIANT_SEED=n replays one):\n{}",
        broken.len(),
        broken
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// Two branches random play can't reach, each tested on its own below: rises are slow and falls fast, so no
// more than three synths fall at once, and one thread never posts between `tidy`'s two locks.

/// A probe made for one of those tests.
fn probe(case: &Case, id: usize, v: f32) -> Box<dyn Synth> {
    case.ledger.made.fetch_add(1, Ordering::Relaxed);
    Box::new(Probe {
        id,
        v,
        at: 0.0,
        must_prepare: false,
        heard: case.heard.clone(),
        ledger: case.ledger.clone(),
    })
}

#[test]
fn past_falling_synths_one_goes_silent_and_the_audio_thread_still_asks_nothing_of_the_heap() {
    let mut case = Case::new(1);
    case.rate = 48_000.0;
    case.sound.level(1.0);
    case.post_at(0.5);
    case.steady(200);
    // four falling at once, at their full level (on Terra's thread: the list's room is the audio thread's)
    for id in 0..FALLING {
        let s = probe(&case, 100 + id, 0.1);
        case.mixer.falling.push((s, 1.0, case.rate));
    }
    case.post_at(-0.5);
    case.block(256, false);
    assert!(case.mixer.falling.len() <= FALLING);
    case.sound.play(None);
    case.steady(40);
    let failures = case.run(0);
    assert!(failures.is_empty(), "{failures:?}");
}

/// A synth whose preparing stands in for another thread posting a toy between `tidy`'s two locks.
struct Overtaken {
    inner: Box<dyn Synth>,
    sound: Option<Sound>,
    newer: Option<Box<dyn Synth>>,
    /// Prepared how many times: the post comes at the second (the first is `play`'s own).
    prepared: usize,
}

impl Synth for Overtaken {
    fn prepare(&mut self, rate: f64) {
        self.inner.prepare(rate);
        self.prepared += 1;
        if self.prepared < 2 {
            return;
        }
        if let (Some(sound), Some(newer)) = (self.sound.take(), self.newer.take()) {
            sound.play(Some(newer));
        }
    }
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.inner.render(out, channels, rate);
    }
}

#[test]
fn a_toy_posted_while_tidy_prepares_the_old_one_for_a_new_rate_wins() {
    let mut case = Case::new(2);
    case.rate = 48_000.0;
    case.sound.level(1.0);
    case.steady(1);
    let old = probe(&case, 1, -0.5);
    let newer = probe(&case, 2, 0.5);
    case.sound.play(Some(Box::new(Overtaken {
        inner: old,
        sound: Some(case.sound.clone()),
        newer: Some(newer),
        prepared: 0,
    })));
    case.steady(1);
    // the device's rate moves: the old one goes back to be prepared, and is overtaken while it is
    case.rate = 44_100.0;
    case.steady((0.5 * 44_100.0 / 256.0) as usize);
    assert!(
        case.out.iter().all(|&x| (x - 0.5).abs() < 1e-4),
        "the newer toy plays alone: {:?}",
        &case.out[..2]
    );
    case.heard.0.store(1, Ordering::Relaxed);
    case.heard.1.store(false, Ordering::Relaxed);
    case.steady(4);
    assert!(
        !case.heard.1.load(Ordering::Relaxed),
        "the overtaken one came back"
    );
}
