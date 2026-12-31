//! The monkey, listening: a toy played as `check chaos` plays it, its sound pulled as a phone's audio thread pulls
//! it (blocks of `--block` frames at `--rate`, each frame's worth of time, none while the app is away), then let
//! alone for `--quiet` seconds with nothing touched (Terra: its toy closed and its card put away), still pulled.
//!
//! ```text
//! <toy>-check listen [--seeds 1,2,3] [--seconds 40] [--quiet 20] [--rate 48000] [--block 256] [--ftz]
//!                     [--move 44100]
//! ```
//!
//! `--move` moves the device's rate mid-stream while the monkey plays, to that rate and back every
//! `MOVE_EVERY` seconds, as an iPhone's route change does (AirPods in and out): a sound that rebuilds for
//! the new rate inside `render` asks the heap there and fails (Terra prepares its toy for the new rate on
//! its own thread instead: terra `mixer.rs`).
//!
//! It fails on: a NaN or infinity in the sound; a sample past full scale (clipping: the frames clamp what
//! they hand the platform, but a clamp is a clip you hear); a block that took longer to make than it lasts,
//! on a second hearing of the seed too (a seed whose only failures are late blocks is heard again: a loaded
//! machine can slow even a block's own CPU time once, where a sound too slow to make is slow again);
//! a quiet stuck in subnormal numbers (below); a block after the first during which the sound asked the heap
//! for memory on the thread that pulled it (an audio thread that allocates or frees can wait on the allocator's lock and
//! drop out: make what a note needs in `synth()`, and reuse it). It reports each block's cost (typical, 1 in
//! 1000, slowest) in microseconds of this thread's CPU time (so another thread's work, lavapipe's or a
//! build's, doesn't count), while played and while quiet; subnormal samples; the blocks that asked the heap;
//! the quiet tail's level and offset (DC).
//!
//! Subnormal numbers (below 1.2e-38) are many times slower on x86 (the web on a PC, Android's x86 emulators)
//! than normal ones. A filter fed silence decays into them and, in f32, can stay there for good. So the quiet
//! goes on two seconds more, two with them flushed to zero in hardware (x86_64's MXCSR), and two without
//! again: a first stretch that costs more than half as much again as both the others fails, a recursion
//! stuck in subnormals (which the flush cleared for good). The web can't flush them in
//! hardware, so each recursion must come to rest at zero itself (`toy_kit::voice::rest`). `--ftz` flushes for
//! the whole run (and skips that comparison).

use super::*;

/// What a seed heard.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Heard {
    pub seed: u64,
    pub blocks: usize,
    /// Microseconds a block took to make: typical, 1 in 1000, slowest; while played, then while quiet.
    pub play_us: [f64; 3],
    pub quiet_us: [f64; 3],
    /// The quiet's typical block a few seconds on: without subnormals flushed, with, and without again
    /// (x86_64; 0 elsewhere).
    pub flushed_us: [f64; 3],
    /// How long a block lasts, in microseconds.
    pub block_us: f64,
    /// Blocks during which the sound asked the heap for memory (allocated, grown or freed) on the thread
    /// that pulled it, after the first: an audio thread should never ask.
    pub heap_blocks: usize,
    /// The first block asked too, though the sound was told the rate first (`Synth::prepare`): a sound made
    /// for 48 kHz in `synth()` rebuilding itself in `render` for another rate, which Terra would do while
    /// its own bells play.
    pub heap_first: bool,
    pub peak: f32,
    pub over: usize,
    pub nan: usize,
    pub subnormal: usize,
    /// The quiet tail's last second: RMS in dBFS, and the largest offset of a channel.
    pub tail_db: f64,
    pub tail_dc: f64,
    pub failures: Vec<String>,
    /// The quiet cost what a stuck subnormal state would (`flushed`): a failure once the seed heard again
    /// with subnormals flushed from the start costs much less at the same moment (`stuck_or_not`).
    pub stuck: Option<String>,
    /// The slowest block, played or quiet, took longer to make than it lasts: a failure once a second
    /// hearing of the seed is late too.
    pub late: Vec<String>,
}

/// Flush subnormals to zero (and treat them as zero) on this thread, or stop, where the CPU can.
fn flush_to_zero(on: bool) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        // (_mm_setcsr is deprecated: the one way to set MXCSR from Rust without inline assembly)
        #[allow(deprecated)]
        unsafe {
            use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
            let bits = 0x8040; // FTZ and DAZ
            _mm_setcsr(if on {
                _mm_getcsr() | bits
            } else {
                _mm_getcsr() & !bits
            });
        }
        true
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = on;
        false
    }
}

/// This thread's CPU time in microseconds (a block's cost without the time the system gave other threads:
/// lavapipe's, a build's), or the wall clock's where there is no such clock.
fn cpu_us() -> f64 {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        #[repr(C)]
        struct Timespec {
            sec: i64,
            nsec: i64,
        }
        extern "C" {
            fn clock_gettime(clock: i32, t: *mut Timespec) -> i32;
        }
        // CLOCK_THREAD_CPUTIME_ID
        const CLOCK: i32 = if cfg!(target_os = "macos") { 16 } else { 3 };
        let mut t = Timespec { sec: 0, nsec: 0 };
        if unsafe { clock_gettime(CLOCK, &mut t) } == 0 {
            return t.sec as f64 * 1e6 + t.nsec as f64 / 1e3;
        }
    }
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1e6
}

/// The sound, pulled a block at a time, judged sample by sample.
struct Ear {
    rate: f64,
    block: usize,
    owed: f64,
    buf: Vec<f32>,
    costs: Vec<f64>,
    heard: Heard,
    /// The last second, kept while quiet.
    tail: VecDeque<[f32; 2]>,
}

impl Ear {
    fn pull<T: Toy>(&mut self, host: &Host<T>, dt: f64, keep_tail: bool) {
        self.owed += dt * self.rate;
        while self.owed >= self.block as f64 {
            self.owed -= self.block as f64;
            let calls = crate::heap::calls_here();
            let t = cpu_us();
            Host::<T>::audio(host.synth.as_ref(), &mut self.buf, 2, self.rate);
            let cost = cpu_us() - t;
            let after = crate::heap::calls_here();
            // (pushed after the count is read: the list growing is the check's asking, not the sound's)
            self.costs.push(cost);
            if let (Some(a), Some(b)) = (calls, after) {
                // (this thread's own asking: the sound's, as a phone's audio thread would ask)
                if self.heard.blocks == 0 {
                    self.heard.heap_first = b != a;
                } else {
                    self.heard.heap_blocks += usize::from(b != a);
                }
            }
            let h = &mut self.heard;
            h.blocks += 1;
            for f in self.buf.as_chunks::<2>().0 {
                for &x in f {
                    if !x.is_finite() {
                        h.nan += 1;
                    } else {
                        h.peak = h.peak.max(x.abs());
                        h.over += usize::from(x.abs() > 1.0);
                        h.subnormal += usize::from(x.is_subnormal());
                    }
                }
                if keep_tail {
                    self.tail.push_back([f[0], f[1]]);
                    if self.tail.len() > self.rate as usize {
                        self.tail.pop_front();
                    }
                }
            }
        }
    }

    /// The costs so far: typical, 1 in 1000, slowest; and starts afresh.
    fn costs(&mut self) -> [f64; 3] {
        let mut c = std::mem::take(&mut self.costs);
        c.sort_by(f64::total_cmp);
        [
            percentile(&c, 0.5),
            percentile(&c, 0.999),
            c.last().copied().unwrap_or(0.0),
        ]
    }
}

/// Frames with nothing touched, the sound still pulled (the quiet's last second kept when `tail`).
fn idle<T: Toy>(k: &mut Monkey<T>, ear: &mut Ear, frames: usize, tail: bool) {
    for i in 0..frames {
        k.t += 1.0 / 60.0;
        k.host.update(k.t);
        ear.pull(&k.host, 1.0 / 60.0, tail && i + 60 >= frames);
        beat();
    }
}

/// Seconds of play between the device's rate moves under `--move`.
const MOVE_EVERY: f64 = 3.7;

/// The monkey's play for `seconds`, the sound pulled frame by frame (at `rates.0`, moved to `rates.1` and
/// back every `MOVE_EVERY` seconds when that is a rate).
fn play<T: Toy>(k: &mut Monkey<T>, ear: &mut Ear, gpu: &Gpu, seconds: f64, rates: (f64, f64)) {
    k.host.update(0.0);
    let (mut sim, mut next_draw) = (0.0f64, 0.0f64);
    while sim < seconds {
        if rates.1 > 0.0 {
            ear.rate = if (sim / MOVE_EVERY) as u64 % 2 == 1 {
                rates.1
            } else {
                rates.0
            };
        }
        let dt = match k.rng.below(100) {
            0 => k.rng.range(0.2, 1.5),
            1..=9 => 1.0 / 30.0,
            _ => 1.0 / 60.0,
        };
        sim += dt;
        k.t += dt;
        k.touch(dt);
        k.move_fingers();
        k.feel(dt);
        k.sheet(dt);
        k.host.update(k.t);
        beat();
        let _ = k.host.take_events();
        // (away: the clock jumps and nothing is pulled meanwhile, as a paused engine pulls nothing)
        k.life(dt);
        ear.pull(&k.host, dt, false);
        if sim >= next_draw {
            next_draw += 1.0;
            k.host.draw(&k.target.view);
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
    }
}

/// Nothing touched now: back to the start (Terra: its toy closed, its card put away), the sound still pulled.
fn back_to_start<T: Toy>(k: &mut Monkey<T>, ear: &mut Ear) {
    k.lift_all();
    k.host.info.close();
    for _ in 0..6 {
        idle(k, ear, 180, false);
        if k.host.toy.back(&k.host.ctx).is_none() {
            break;
        }
        k.host.toy.go_back(&mut k.host.ctx, k.t);
    }
}

/// Two seconds more of the same quiet without subnormals flushed, two with them flushed in hardware, and two
/// without again. Once flushed, a state stuck in them is zero for good, so a stuck recursion shows as a first
/// stretch (and the whole quiet before it) that costs much more than both the flushed one and the one after
/// it; a sound whose cost only wanders as it plays (a swarm's, a voice ringing out) doesn't hold that. (The web on a PC can't flush, so a toy stuck
/// there pays that always.)
/// With `ftz` (the whole hearing flushed), the same three stretches, all flushed, for `stuck_or_not`.
fn flushed<T: Toy>(k: &mut Monkey<T>, ear: &mut Ear, ftz: bool) {
    let mut typical = [0.0; 3];
    if ftz {
        for t in &mut typical {
            idle(k, ear, 120, false);
            *t = ear.costs()[0];
        }
        ear.heard.flushed_us = typical;
        return;
    }
    if !flush_to_zero(false) {
        return;
    }
    for (i, flush) in [false, true, false].into_iter().enumerate() {
        flush_to_zero(flush);
        idle(k, ear, 120, false);
        typical[i] = ear.costs()[0];
    }
    flush_to_zero(false);
    let [before, with, after] = typical;
    let h = &mut ear.heard;
    h.flushed_us = typical;
    let more = |a: f64, b: f64| a > 1.5 * b && a - b > 5.0;
    // (the whole quiet too: a stuck state stays stuck, where a sound's own wandering comes and goes; and
    // a stuck state, once flushed, stays cleared, so the stretch after costs about what the flushed one
    // did: one much cheaper again is a sound dying away across all three, such as a wave of bells ending)
    if more(before, with) && more(before, after) && more(h.quiet_us[0], with) && !more(with, after)
    {
        h.stuck = Some(format!(
            "its quiet sound costs {before:.1} µs a block, then {with:.1} µs with subnormal numbers flushed and {after:.1} µs after: a recursion fed silence was stuck in them (toy_kit::voice::rest)"
        ));
    }
}

/// A seed whose quiet looked stuck in subnormals, judged against the same seed heard with them flushed from
/// the start (`again`): stuck, the first stretch costs much more than it does there; a sound that only grows
/// quieter or busier by itself as the stretches pass (Huddle's colony calling, Glowworms' drips) costs the
/// same in both.
fn stuck_or_not(h: &mut Heard, again: &Heard) -> bool {
    let (a, b) = (h.flushed_us[0], again.flushed_us[0]);
    let stuck = a > 1.5 * b && a - b > 5.0;
    if let Some(s) = h.stuck.take().filter(|_| stuck) {
        h.failures.push(s);
    }
    stuck
}

/// The quiet tail's level and offset, and what fails.
fn judge(ear: &mut Ear) {
    let n = ear.tail.len().max(1) as f64;
    let (mut sq, mut dc) = (0.0f64, [0.0f64; 2]);
    for f in &ear.tail {
        for c in 0..2 {
            sq += (f[c] as f64).powi(2) / 2.0;
            dc[c] += f[c] as f64;
        }
    }
    let h = &mut ear.heard;
    h.tail_db = 10.0 * (sq / n).max(1e-30).log10();
    h.tail_dc = (dc[0] / n).abs().max((dc[1] / n).abs());
    if h.nan > 0 {
        h.failures
            .push(format!("{} samples NaN or infinite", h.nan));
    }
    if h.over > 0 {
        h.failures.push(format!(
            "{} samples past full scale (peak {:.2}): clipped",
            h.over, h.peak
        ));
    }
    if h.heap_first {
        h.failures.push("the sound asked the heap for memory in its first block, though it was told the rate first: rebuild what the rate decides in Synth::prepare (Terra tells it there, off the audio thread)".into());
    }
    if h.heap_blocks > 0 {
        h.failures.push(format!(
            "the sound asked the heap for memory in {} blocks: an audio thread that allocates or frees can wait on the allocator's lock and drop out (make what a note needs in synth(), and reuse it)",
            h.heap_blocks
        ));
    }
    for (what, c) in [("played", h.play_us), ("quiet", h.quiet_us)] {
        if c[2] > h.block_us {
            h.late.push(format!(
                "a block took {:.0} µs to make while {what}, longer than it lasts ({:.0} µs)",
                c[2], h.block_us
            ));
        }
    }
}

fn hear<T: Toy>(gpu: &Gpu, name: &str, seed: u64, o: &Opts) -> anyhow::Result<Heard> {
    SEED.store(seed, std::sync::atomic::Ordering::Relaxed);
    beat();
    let mut m = Measures::default();
    let (host, _) = open::<T>(gpu, name, (o.size, o.ppp), &mut m)?;
    let mut k = Monkey::new(
        host,
        Offscreen::new(gpu, o.size[0], o.size[1]),
        (o.size, o.ppp),
        seed,
    );
    let mut ear = Ear {
        rate: o.rate,
        block: o.block,
        owed: 0.0,
        buf: vec![0.0; o.block * 2],
        costs: Vec::new(),
        heard: Heard {
            seed,
            // (the shorter block's time, when the rate moves)
            block_us: o.block as f64 / o.rate.max(o.move_to) * 1e6,
            ..Heard::default()
        },
        tail: VecDeque::new(),
    };
    // (as a frame does before its stream starts: a sound built for another rate rebuilds here, not in its first block)
    Host::<T>::prepare_audio(k.host.synth.as_ref(), o.rate);
    play(&mut k, &mut ear, gpu, o.seconds, (o.rate, o.move_to));
    ear.rate = o.rate;
    ear.heard.play_us = ear.costs();
    back_to_start(&mut k, &mut ear);
    let _ = ear.costs();
    idle(&mut k, &mut ear, (o.quiet * 60.0) as usize, true);
    ear.heard.quiet_us = ear.costs();
    flushed(&mut k, &mut ear, o.ftz);
    judge(&mut ear);
    Ok(ear.heard)
}

struct Opts {
    ftz: bool,
    seconds: f64,
    quiet: f64,
    rate: f64,
    /// The rate moved to and back while played (`--move`; 0: never moved).
    move_to: f64,
    block: usize,
    size: [u32; 2],
    ppp: f64,
}

/// `check listen …`.
pub fn listen<T: Toy>(name: &'static str, args: &[String]) -> anyhow::Result<bool> {
    let flag = |k: &str| {
        args.iter()
            .position(|a| a == k)
            .and_then(|i| args.get(i + 1))
    };
    let num = |k: &str, d: f64| flag(k).and_then(|s| s.parse().ok()).unwrap_or(d);
    let seeds: Vec<u64> = flag("--seeds")
        .map(|s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 3]);
    let ftz = args.iter().any(|a| a == "--ftz") && flush_to_zero(true);
    let o = Opts {
        ftz,
        seconds: num("--seconds", 40.0),
        quiet: num("--quiet", 20.0).max(1.0),
        rate: num("--rate", 48000.0),
        move_to: num("--move", 0.0).max(0.0),
        block: num("--block", 256.0).max(16.0) as usize,
        size: [1179, 2556],
        ppp: 3.0,
    };
    let gpu = gpu()?;
    crate::clock::device();
    // a toy closed mid-warm at a seed's end: its compile waited for as this returns, before the process exits
    let _waits = crate::later::WaitForLetGo;
    panic_hook(name);
    watchdog(name);
    println!(
        "listen: {name}, seeds {seeds:?}, {} s played and {} s quiet, blocks of {} at {} Hz{}{}",
        o.seconds,
        o.quiet,
        o.block,
        o.rate,
        if o.move_to > 0.0 {
            format!(", moved to {} Hz and back every {MOVE_EVERY} s", o.move_to)
        } else {
            String::new()
        },
        if ftz { ", subnormals flushed" } else { "" }
    );
    let mut ok = true;
    for seed in seeds {
        let mut first = hear::<T>(&gpu, name, seed, &o)?;
        if first.stuck.is_some() {
            flush_to_zero(true);
            let flushed = hear::<T>(&gpu, name, seed, &Opts { ftz: true, ..o });
            flush_to_zero(false);
            let flushed = flushed?;
            let stuck = stuck_or_not(&mut first, &flushed);
            println!(
                "  the quiet looked stuck in subnormals: heard again flushed from the start, {:.1} µs at the same moment ({})",
                flushed.flushed_us[0],
                if stuck { "stuck" } else { "the sound's own, not stuck" }
            );
        }
        let (h, again) = settle(first, || hear::<T>(&gpu, name, seed, &o))?;
        say(&h, "");
        if let Some(a) = &again {
            println!("  late ({}): heard again", h.late.join("; "));
            say(a, "  again ");
            if a.late.is_empty() {
                println!("  no block late the second time: the machine's, not the sound's");
            }
        }
        for f in fails(&h, again.as_ref()) {
            println!("  FAIL: {f}");
        }
        ok &= fails(&h, again.as_ref()).is_empty();
    }
    println!("listen: {name} {}", if ok { "ok" } else { "FAILED" });
    Ok(ok)
}

/// A hearing's numbers, on one line.
fn say(h: &Heard, again: &str) {
    println!(
        "{again}seed {}: {} blocks of {:.0} µs; made in {:.1} / {:.1} / {:.1} µs played, {:.1} / {:.1} / {:.1} µs quiet (typical / 1 in 1000 / slowest), then {:.1} µs typical, {:.1} µs with subnormals flushed, {:.1} µs after; peak {:.3}; {} subnormal samples; the heap asked in {} blocks{}; the quiet's last second {:.1} dBFS, offset {:.5}",
        h.seed, h.blocks, h.block_us, h.play_us[0], h.play_us[1], h.play_us[2], h.quiet_us[0],
        h.quiet_us[1], h.quiet_us[2], h.flushed_us[0], h.flushed_us[1], h.flushed_us[2], h.peak, h.subnormal, h.heap_blocks, if h.heap_first { " (and in the first)" } else { "" }, h.tail_db, h.tail_dc
    );
}

/// A seed whose only failures are late blocks is heard once more (`hear`): a loaded machine (a CI runner
/// with dozens of jobs) can slow a block's own CPU time (caches, the clock's frequency), which doesn't come
/// back at the same strength; a sound too slow to make is slow again.
fn settle(
    h: Heard,
    hear: impl FnOnce() -> anyhow::Result<Heard>,
) -> anyhow::Result<(Heard, Option<Heard>)> {
    if h.failures.is_empty() && !h.late.is_empty() {
        let again = hear()?;
        Ok((h, Some(again)))
    } else {
        Ok((h, None))
    }
}

/// What fails a seed: its failures, and its late blocks unless a second hearing had none (and no other failure).
fn fails(h: &Heard, again: Option<&Heard>) -> Vec<String> {
    match again {
        Some(a) => a.failures.iter().chain(&a.late).cloned().collect(),
        None => h.failures.iter().chain(&h.late).cloned().collect(),
    }
}

/// `check listen …`; a binary that checks several toys calls it with the rest of its arguments.
pub fn listen_main<T: Toy>(name: &'static str, args: &[String]) {
    match listen::<T>(name, args) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("check: {e:#}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(failures: &[&str], late: &[&str]) -> Heard {
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        Heard {
            failures: own(failures),
            late: own(late),
            ..Heard::default()
        }
    }

    #[test]
    fn one_late_block_is_heard_again_and_passes_if_it_doesnt_come_back() {
        let (h, again) = settle(heard(&[], &["late"]), || Ok(heard(&[], &[]))).unwrap();
        assert!(again.is_some());
        assert!(fails(&h, again.as_ref()).is_empty());
    }

    #[test]
    fn a_block_late_on_both_hearings_fails() {
        let (h, again) = settle(heard(&[], &["late"]), || Ok(heard(&[], &["late again"]))).unwrap();
        assert_eq!(fails(&h, again.as_ref()), vec!["late again".to_string()]);
    }

    #[test]
    fn a_second_hearing_that_fails_otherwise_fails() {
        let (h, again) = settle(heard(&[], &["late"]), || Ok(heard(&["NaN"], &[]))).unwrap();
        assert_eq!(fails(&h, again.as_ref()), vec!["NaN".to_string()]);
    }

    #[test]
    fn a_seed_with_another_failure_is_not_heard_again() {
        let (h, again) = settle(heard(&["clip"], &["late"]), || panic!("heard again")).unwrap();
        assert!(again.is_none());
        assert_eq!(
            fails(&h, None),
            vec!["clip".to_string(), "late".to_string()]
        );
    }

    #[test]
    fn judge_puts_a_late_block_in_late_and_the_rest_in_failures() {
        let mut ear = Ear {
            rate: 48000.0,
            block: 256,
            owed: 0.0,
            buf: Vec::new(),
            costs: Vec::new(),
            heard: Heard {
                block_us: 5333.0,
                play_us: [100.0, 200.0, 6000.0],
                quiet_us: [10.0, 20.0, 5400.0],
                nan: 1,
                ..Heard::default()
            },
            tail: VecDeque::new(),
        };
        judge(&mut ear);
        let h = &ear.heard;
        assert_eq!(h.late.len(), 2, "{:?}", h.late);
        assert!(h.late.iter().all(|l| l.contains("longer than it lasts")));
        assert_eq!(h.failures.len(), 1, "{:?}", h.failures);
        assert!(h.failures[0].contains("NaN"));
    }

    #[test]
    fn a_quiet_as_dear_flushed_from_the_start_is_not_stuck() {
        let looked = |before: f64| Heard {
            flushed_us: [before, 38.0, 44.0],
            stuck: Some("stuck".into()),
            ..Heard::default()
        };
        let flushed = |before: f64| Heard {
            flushed_us: [before, before, before],
            ..Heard::default()
        };
        // Huddle's seed 2: as costly flushed from the start, so its own calling, not a stuck state
        let mut h = looked(88.0);
        assert!(!stuck_or_not(&mut h, &flushed(86.0)));
        assert!(h.failures.is_empty() && h.stuck.is_none());
        // a state stuck in subnormals: cheap at the same moment once they were never kept
        let mut h = looked(88.0);
        assert!(stuck_or_not(&mut h, &flushed(40.0)));
        assert_eq!(h.failures, vec!["stuck".to_string()]);
    }

    #[test]
    fn a_clean_seed_is_not_heard_again() {
        let (h, again) = settle(heard(&[], &[]), || panic!("heard again")).unwrap();
        assert!(again.is_none() && fails(&h, None).is_empty());
    }
}
