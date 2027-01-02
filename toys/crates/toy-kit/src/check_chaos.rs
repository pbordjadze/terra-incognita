//! The monkey: a toy played by a seeded stream of everything a reader and a phone can do to it, at a phone's
//! sixty frames a second, its costs measured against a budget and its state held to invariants. Every toy's
//! check binary has it, so a new toy is covered the day it lands.
//!
//! ```text
//! <toy>-check chaos [--seeds 1,2,3] [--seconds 40] [--out <dir>] [--size WxH] [--ppp n] [--deep]
//! ```
//!
//! What the monkey does, at random (seeded: a seed plays the same actions on every run): taps, a burst of
//! taps, holds, drags, pinches and fingers left down while others come and go (some lifted, some cancelled
//! by the system), at random places and at the places the toy names (`Toy::anchors`: Terra's lights and its
//! Earth mark, so it opens and leaves its toys over and over); shakes, as the system says them and as the
//! accelerometer feels them; tilts, magnets and headings coming and going; the sheet, its switches flipped,
//! the demo and the origins; the toy's own buttons and its way back; the app sent away and back (the clock
//! jumps by seconds to hours); the phone turned and the iPad's size; night and Reduce Motion; the toy saved
//! and given back what it saved; slow frames and hitches. With `--deep`, the rarer things too (the monkey's
//! `extras`): windows of any size down to a point, junk handed to `restore`, ten fingers, the app away with
//! fingers down, a clock stepped back, 120 Hz frames; a deep run is judged on what must hold below, not on the
//! budget (its windows and hands aren't a phone's). Between frames, the frame's own controls as a frame
//! sends them (`chrome::In`), and the toy's sound pulled as the audio thread pulls it.
//!
//! What must hold, or the check fails:
//! - **No panic** (the release build aborts on one; the last actions before it are printed first).
//! - **No NaN or infinity** in what the toy says: its named places and buttons, its label, the chrome as JSON
//!   (no `null` where a number goes: the iPhone's frame drops the whole chrome), what it saves, its sound.
//! - **Given back what it saved, it saves the same** (a field `restore` drops is lost when the app goes away).
//! - **Its sound stays within full scale** (past 1, the speaker clips).
//! - **Opening is quick**: `Toy::new`'s own work, and each slice of its warming (`Toy::warm`), under
//!   [`Budget`]: the November 22 freeze (a toy's run-ahead in `new`, 3.2 s on the web) fails here.
//! - **Every file read in `Toy::new`**: none after (`Sealed`): on the web a toy's own data comes after Terra's
//!   first frame, and its card waits until `new` can read all of it.
//! - **Warm stays done**: once `Toy::warm` has said done, asked again it says done (Grunion's said the
//!   opposite of what it meant).
//! - **Frames are quick**: the fingers' events and the update (the CPU's part of a frame) of the slowest
//!   1 in 100 frames, and the single slowest (a lag spike), under the budget.
//! - **Memory is bounded**: the GPU's live bytes and the Rust heap's (heap.rs; resident memory is reported
//!   and judged only loosely, Mesa's lavapipe keeping the pages it touched), from a few seconds in to
//!   the end (the toy back at its first size), grow by no more than the budget: a particle system or a
//!   cache that grows without end fails.
//!
//! Warnings, not failures: a frame that is one flat colour (a toy gone blank); a haptic in the toy's first
//! second, before any touch (a toy's choice, or Catatumbo's opening buzz).
//!
//! The clock is the device's here, not the plans' (`work_clock`), so a host warms a toy in frame-sized slices
//! as on the phone. Times are native, on the machine that runs the check (Mesa's lavapipe draws, but drawing is
//! not timed); the web's WebAssembly runs the same work two to three times slower on one thread, which is why
//! the frame budget is about half a 60 Hz frame (the phone's cores are faster than the machine's, the web's
//! slower). A toy that needs more says so, with its reason, in its
//! `toy.json`: `"perf": { "frame_ms": 9, "why": "…" }` (any field of [`Budget`]).
//!
//! `--out` writes `chaos.json` there: every seed's measures, for watching a toy's costs over time.

use super::*;
use crate::Sensors;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// What a toy may cost (milliseconds and megabytes), natively on the machine that runs the check.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Budget {
    /// `Toy::new`'s own work (what a touch on its light does at once in Terra). 80 ms (150 until Dec 1, 2026:
    /// every toy Terra holds now opens in at most 41 ms here and 37 on CI's runner, a pipeline compiled or a
    /// picture decoded going to a `Later` and its warming).
    pub open_ms: f64,
    /// The longest slice of its warming.
    pub slice_ms: f64,
    /// The slowest 1 in 100 frames' CPU work (the fingers' events and the update).
    pub frame_ms: f64,
    /// The single slowest frame's.
    pub spike_ms: f64,
    /// The GPU's live bytes, grown from a few seconds in to the end.
    pub gpu_growth_mb: f64,
    /// The Rust heap's live bytes (the toy's and the kit's own memory, no driver's: heap.rs), grown the same
    /// way.
    pub heap_growth_mb: f64,
    /// The process's resident memory, grown the same way. Reported, judged only past this much: Mesa's
    /// lavapipe keeps the pages it touched, so on Linux it grows with targets made and let go (a resize),
    /// leak or not.
    pub rss_growth_mb: f64,
    /// Why a toy needs more than the kit's budget (its `toy.json`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Default for Budget {
    fn default() -> Budget {
        Budget {
            open_ms: 80.0,
            slice_ms: 25.0,
            frame_ms: 8.0,
            spike_ms: 50.0,
            gpu_growth_mb: 16.0,
            heap_growth_mb: 16.0,
            rss_growth_mb: 512.0,
            why: None,
        }
    }
}

impl Budget {
    /// The kit's budget, with what the toy's `toy.json` says under `"perf"`.
    pub fn of(name: &str) -> Budget {
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(name)
            .join("toy.json");
        std::fs::read_to_string(p)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v.get("perf").cloned())
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default()
    }
}

/// One seed's measures.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Measures {
    pub seed: u64,
    pub frames: usize,
    pub actions: usize,
    pub open_ms: f64,
    pub slices: usize,
    pub slice_ms: f64,
    pub frame_p50_ms: f64,
    pub frame_p99_ms: f64,
    pub spike_ms: f64,
    /// When the slowest frame came, and what was done just before it.
    pub spike_at: f64,
    pub spike_after: Vec<String>,
    pub gpu_mb: [f64; 2],
    pub heap_mb: [f64; 2],
    /// The heap halfway (settled as at the ends).
    pub heap_half_mb: f64,
    pub rss_mb: [f64; 2],
    pub flat_frames: usize,
    /// What a reader may notice but the check doesn't fail (a haptic before any touch).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    pub failures: Vec<String>,
    /// Every action, when the seed failed (to read beside the failure, or to replay).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<String>,
}

/// The last actions, for the panic hook (a release build aborts on a panic, so it is printed then).
static RECENT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static SEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn note(line: String) {
    if let Ok(mut r) = RECENT.lock() {
        if r.len() == 24 {
            r.pop_front();
        }
        r.push_back(line);
    }
}

fn recent(n: usize) -> Vec<String> {
    RECENT
        .lock()
        .map(|r| r.iter().rev().take(n).rev().cloned().collect())
        .unwrap_or_default()
}

fn panic_hook(name: &'static str) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let seed = SEED.load(std::sync::atomic::Ordering::Relaxed);
        eprintln!("chaos: {name} panicked, seed {seed}; the last actions:");
        for l in recent(24) {
            eprintln!("  {l}");
        }
        eprintln!("chaos: again with `{name}-check chaos --seeds {seed}`");
        before(info);
    }));
}

/// The watchdog's clock: when the monkey last got a frame (or a slice of warming) back from the toy,
/// in milliseconds since the run began.
static BEAT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Seconds without a frame back before the monkey calls it a hang (an update that never returns: Frost's
/// creep searching a 1×1 window for glass forever, found by the steam-press sweep).
const HANG_S: u64 = 90;

pub(super) fn beat() {
    let ms = START.get_or_init(Instant::now).elapsed().as_millis() as u64;
    BEAT.store(ms, std::sync::atomic::Ordering::Relaxed);
}

/// A thread that fails the check, with the seed and the last actions, when the toy stops giving frames back.
fn watchdog(name: &'static str) {
    beat();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let now = START.get_or_init(Instant::now).elapsed().as_millis() as u64;
        let last = BEAT.load(std::sync::atomic::Ordering::Relaxed);
        if now.saturating_sub(last) > HANG_S * 1000 {
            let seed = SEED.load(std::sync::atomic::Ordering::Relaxed);
            eprintln!(
                "chaos: {name} HUNG: no frame back for {HANG_S} s, seed {seed}; the last actions:"
            );
            for l in recent(24) {
                eprintln!("  {l}");
            }
            eprintln!("chaos: again with `{name}-check chaos --seeds {seed}`");
            std::process::exit(1);
        }
    });
}

#[path = "check_chaos_friend.rs"]
mod friend; // (a friend on a second phone, for a toy played together)
#[path = "check_chaos_monkey.rs"]
mod monkey; // (what the monkey does, and what it holds the toy to)
use monkey::Monkey;
#[cfg(test)]
use monkey::{not_a_number, Rng};

fn gpu_mb(g: &Gpu) -> f64 {
    let c = g.device.get_internal_counters();
    (c.hal.buffer_memory.read() + c.hal.texture_memory.read()) as f64 / 1048576.0
}

fn heap_mb() -> f64 {
    crate::heap::live_bytes().unwrap_or(0) as f64 / 1048576.0
}

fn rss_mb() -> f64 {
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1)?.parse::<f64>().ok())
        .map(|pages| pages * 4096.0 / 1048576.0)
        .unwrap_or(0.0)
}

/// Whether a frame is one flat colour (every pixel within 2 levels of the first).
fn flat(px: &[u8]) -> bool {
    let first = &px[..4];
    px.as_chunks::<4>()
        .0
        .iter()
        .step_by(7)
        .all(|p| (0..3).all(|c| p[c].abs_diff(first[c]) <= 2))
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

/// The toy's data, every read after `Toy::new` returned kept (`seal`). On the web Terra starts before a toy's
/// own files have come (`crate::Arriving`), and holds its card back until `Toy::new` can read them all; a file
/// read later (in `warm`, `update`) may not be there yet, and the toy fails for good (Lanterns' plates, Dec 28,
/// 2026). The globe's land months are read as the date moves, and wait for theirs (`Textures::set_months`).
#[derive(Clone)]
struct Sealed(Arc<(DirAssets, Mutex<Option<Vec<String>>>)>);

impl Sealed {
    fn seal(&self) {
        self.0 .1.lock().map(|mut l| *l = Some(Vec::new())).ok();
    }

    /// The files read after `seal`, once each.
    fn late(&self) -> Vec<String> {
        self.0
             .1
            .lock()
            .ok()
            .and_then(|l| l.clone())
            .unwrap_or_default()
    }
}

impl crate::Assets for Sealed {
    fn read(&self, name: &str) -> anyhow::Result<Vec<u8>> {
        let month = name.len() == 11 && name.starts_with("land-") && name.ends_with(".jpg");
        if let Ok(mut l) = self.0 .1.lock() {
            if let Some(l) = l
                .as_mut()
                .filter(|l| !month && !l.iter().any(|n| n == name))
            {
                l.push(name.to_string());
            }
        }
        self.0 .0.read(name)
    }
}

/// Opens the toy as a host would, timing `new` and each slice of its warming; its data, sealed once `new` is done.
fn open<T: Toy>(
    gpu: &Gpu,
    name: &str,
    s: ([u32; 2], f64),
    m: &mut Measures,
) -> anyhow::Result<(Host<T>, Sealed)> {
    let data = Sealed(Arc::new((DirAssets(assets_dir(name)), Mutex::new(None))));
    let mut ctx = Ctx::new(gpu.clone(), Box::new(data.clone()), s.0[0], s.0[1], s.1);
    let t0 = Instant::now();
    let mut toy = T::new(&mut ctx)?;
    m.open_ms = t0.elapsed().as_secs_f64() * 1000.0;
    // (Terra, the host, opens the toys it holds, so reads their files, long after its own `new`; it waits
    // on what hasn't come)
    if name != "terra" {
        data.seal();
    }
    loop {
        let t = Instant::now();
        let done = toy.warm(&mut ctx);
        beat();
        m.slices += 1;
        m.slice_ms = m.slice_ms.max(t.elapsed().as_secs_f64() * 1000.0);
        if done {
            break;
        }
    }
    // once warm, warm stays done (a host asks again after a resize or a restore; Grunion's once said the
    // opposite of what it meant, which a host reads as warm when it isn't)
    if !toy.warm(&mut ctx) {
        m.failures
            .push("Toy::warm said done, then not done when asked again".into());
    }
    Ok((Host::with_toy(ctx, toy), data))
}

/// One seed: the toy opened, played for `seconds`, measured.
fn run<T: Toy>(
    gpu: &Gpu,
    name: &str,
    seed: u64,
    seconds: f64,
    s: ([u32; 2], f64),
    deep: bool,
) -> anyhow::Result<Measures> {
    SEED.store(seed, std::sync::atomic::Ordering::Relaxed);
    beat();
    RECENT.lock().map(|mut r| r.clear()).ok();
    let mut m = Measures {
        seed,
        ..Measures::default()
    };
    let (host, data) = open::<T>(gpu, name, s, &mut m)?;
    let mut k = Monkey::new(host, Offscreen::new(gpu, s.0[0], s.0[1]), s, seed);
    let mut friend = friend::Friend::new(seed);
    k.deep = deep.then(|| monkey::Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) ^ 0xDEE9));
    for f in std::mem::take(&mut m.failures) {
        k.fail(f);
    }
    k.host.update(0.0);
    m.warnings.extend(k.untouched());
    let mut costs = Vec::new();
    let mut spike = (0.0f64, 0.0f64, Vec::new());
    let (mut sim, mut next_draw, mut next_deep) = (0.0f64, 0.0f64, 1.0f64);
    let warm_up = seconds.min(4.0);
    let mut readings = 0;
    while sim < seconds {
        // a phone's frames: mostly a 60th of a second, some slow ones, now and then a hitch
        let mut dt = match k.rng.below(100) {
            0 => k.rng.range(0.2, 1.5),
            1..=9 => 1.0 / 30.0,
            _ => 1.0 / 60.0,
        };
        // (`--deep`: a ProMotion phone's frames, nearly half the time)
        if dt < 0.02 && k.deep.as_mut().is_some_and(|r| r.f() < 0.4) {
            dt = 1.0 / 120.0;
        }
        sim += dt;
        k.t += dt;
        let start = Instant::now();
        k.touch(dt);
        k.move_fingers();
        k.feel(dt);
        k.sheet(dt);
        k.gifts(dt);
        k.host.update(k.t);
        beat();
        let cost = start.elapsed().as_secs_f64() * 1000.0;
        let events = k.host.take_events();
        friend.step(&mut k, events, dt);
        // (untimed: the sound is the audio thread's work, the frame's controls arrive between frames)
        k.listen(dt);
        k.frame_controls(dt);
        k.halls(dt);
        // (the first seconds are the toy settling: its pipelines made, its caches filled)
        if sim > warm_up.min(1.0) {
            costs.push(cost);
            if cost > spike.0 {
                spike = (cost, k.t, recent(4));
            }
        }
        k.life(dt);
        k.extras(dt);
        k.invariants(sim >= next_deep);
        if sim >= next_deep {
            next_deep += 1.0;
        }
        if sim >= next_draw {
            next_draw += 1.0 / 6.0;
            k.host.draw(&k.target.view);
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
        // memory read with nothing open, at the first size, as at the end (monkey.rs's `settle`): a few
        // seconds in, and halfway, so a heap still growing then is told from one that grew once and stopped
        if readings == 0 && sim >= warm_up {
            k.settle();
            (m.gpu_mb[0], m.heap_mb[0], m.rss_mb[0]) = (gpu_mb(gpu), heap_mb(), rss_mb());
            readings = 1;
        } else if readings == 1 && sim >= seconds / 2.0 {
            k.settle();
            m.heap_half_mb = heap_mb();
            readings = 2;
        }
    }
    for f in data.late() {
        k.fail(format!(
            "read {f} after Toy::new: read every file in new (on the web it may not have come yet)"
        ));
    }
    finish(&mut k, &mut m, gpu, costs, spike)?;
    Ok(m)
}

/// The run's end: the fingers lifted, the toy back at its first size for a second, the last frame looked
/// at, the measures taken.
fn finish<T: Toy>(
    k: &mut Monkey<T>,
    m: &mut Measures,
    gpu: &Gpu,
    mut costs: Vec<f64>,
    spike: (f64, f64, Vec<String>),
) -> anyhow::Result<()> {
    k.settle();
    // (before the frame is read back: its pixels are 12 MB of the heap)
    (m.gpu_mb[1], m.heap_mb[1], m.rss_mb[1]) = (gpu_mb(gpu), heap_mb(), rss_mb());
    k.host.draw(&k.target.view);
    let px = k.target.read(&k.host.ctx.gpu);
    if flat(&px) {
        m.flat_frames += 1;
    }
    k.invariants(true);
    if k.loudest > 1.0 {
        k.fail(format!(
            "its sound went past full scale: {:.2} (the speaker clips it)",
            k.loudest
        ));
    }
    costs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    m.frames = costs.len();
    m.actions = k.actions.len();
    if !k.failures.is_empty() {
        m.log = std::mem::take(&mut k.actions);
    }
    m.frame_p50_ms = percentile(&costs, 0.5);
    m.frame_p99_ms = percentile(&costs, 0.99);
    (m.spike_ms, m.spike_at, m.spike_after) = spike;
    m.failures = std::mem::take(&mut k.failures);
    Ok(())
}

/// The budget's verdicts on every seed's measures. Opening and memory are judged on each seed; the frames
/// on the median seed's (its 1-in-100 and its slowest frame), so one hiccup of a shared machine on one seed
/// doesn't fail a toy while a toy slow on most seeds does.
fn judge(all: &[Measures], b: &Budget) -> Vec<String> {
    let over = |what: &str, v: f64, limit: f64, unit: &str| {
        (v > limit).then(|| format!("{what} {v:.1} {unit} (budget {limit:.1})"))
    };
    let median = |f: fn(&Measures) -> f64| {
        let mut v: Vec<f64> = all.iter().map(f).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    let most = |f: fn(&Measures) -> f64| all.iter().map(f).fold(0.0, f64::max);
    [
        over("opening (Toy::new)", most(|m| m.open_ms), b.open_ms, "ms"),
        over(
            "the longest slice of warming",
            most(|m| m.slice_ms),
            b.slice_ms,
            "ms",
        ),
        over(
            "1-in-100 frame (the median seed)",
            median(|m| m.frame_p99_ms),
            b.frame_ms,
            "ms",
        ),
        over(
            "the slowest frame (the median seed)",
            median(|m| m.spike_ms),
            b.spike_ms,
            "ms",
        ),
        over(
            "GPU memory grew",
            most(|m| m.gpu_mb[1] - m.gpu_mb[0]),
            b.gpu_growth_mb,
            "MB",
        ),
        over(
            "the Rust heap grew",
            most(|m| m.heap_mb[1] - m.heap_mb[0]),
            b.heap_growth_mb,
            "MB",
        ),
        over(
            // past the most it held at either earlier reading: a buffer's high-water that comes and goes
            // (a toy remade by a restore starts its shape list empty) is not growth; a climbing heap is
            "the Rust heap still growing in the second half",
            most(|m| m.heap_mb[1] - m.heap_half_mb.max(m.heap_mb[0])),
            b.heap_growth_mb / 2.0,
            "MB",
        ),
        over(
            "resident memory grew",
            most(|m| m.rss_mb[1] - m.rss_mb[0]),
            b.rss_growth_mb,
            "MB",
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What `chaos` was asked to play.
struct Asked {
    seeds: Vec<u64>,
    seconds: f64,
    size: [u32; 2],
    ppp: f64,
    deep: bool,
    out: Option<String>,
}

impl Asked {
    fn from(args: &[String]) -> Asked {
        let flag = |k: &str| {
            args.iter()
                .position(|a| a == k)
                .and_then(|i| args.get(i + 1))
        };
        Asked {
            seeds: flag("--seeds")
                .map(|s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect())
                .unwrap_or_else(|| vec![1, 2, 3]),
            seconds: flag("--seconds")
                .and_then(|s| s.parse().ok())
                .unwrap_or(40.0),
            size: flag("--size")
                .and_then(|s| {
                    let (a, b) = s.split_once('x')?;
                    Some([a.parse().ok()?, b.parse().ok()?])
                })
                .unwrap_or([1179, 2556]),
            ppp: flag("--ppp").and_then(|s| s.parse().ok()).unwrap_or(3.0),
            deep: args.iter().any(|a| a == "--deep"),
            out: flag("--out").cloned(),
        }
    }
}

/// `chaos [--seeds 1,2,3] [--seconds 40] [--out dir] [--size WxH] [--ppp n] [--deep]`: every seed played, judged and
/// printed; false if any failed.
pub fn chaos<T: Toy>(name: &'static str, args: &[String]) -> anyhow::Result<bool> {
    let Asked {
        seeds,
        seconds,
        size,
        ppp,
        deep,
        out,
    } = Asked::from(args);
    let budget = Budget::of(name);
    let gpu = gpu()?;
    // the device's clock: a host warms its toys in slices that fit a frame, as on the phone
    crate::clock::device();
    // a toy closed mid-warm at a seed's end: its compile waited for as this returns, before the process exits
    let _waits = crate::later::WaitForLetGo;
    panic_hook(name);
    watchdog(name);
    println!(
        "chaos: {name}, seeds {seeds:?}, {seconds} s each{}; budget {budget:?}",
        if deep {
            ", with the extras (--deep)"
        } else {
            ""
        }
    );
    let mut all = Vec::new();
    for seed in seeds {
        let m = run::<T>(&gpu, name, seed, seconds, (size, ppp), deep)?;
        print(&m);
        all.push(m);
    }
    // (the extras' windows, a point wide or a desktop's, and their fingers are not a phone's: with them the
    // run holds the toy to what must never happen, not to its budget)
    let over = if deep {
        Vec::new()
    } else {
        judge(&all, &budget)
    };
    for f in &over {
        println!("FAIL: {f}");
    }
    let ok = over.is_empty() && all.iter().all(|m| m.failures.is_empty());
    println!("chaos: {name} {}", if ok { "ok" } else { "FAILED" });
    if let Some(out) = &out {
        std::fs::create_dir_all(out)?;
        let doc = serde_json::json!({ "toy": name, "ok": ok, "over_budget": over, "budget": budget, "seeds": all });
        std::fs::write(
            Path::new(out).join("chaos.json"),
            serde_json::to_string_pretty(&doc)?,
        )?;
    }
    Ok(ok)
}

fn print(m: &Measures) {
    println!(
        "seed {}: {} frames, {} actions; open {:.1} ms, {} warming slices (longest {:.1} ms); frames {:.2} ms typical, {:.2} ms 1 in 100, slowest {:.1} ms at t={:.1}; GPU {:.1} -> {:.1} MB, heap {:.1} -> {:.1} MB, resident {:.0} -> {:.0} MB",
        m.seed, m.frames, m.actions, m.open_ms, m.slices, m.slice_ms, m.frame_p50_ms, m.frame_p99_ms,
        m.spike_ms, m.spike_at, m.gpu_mb[0], m.gpu_mb[1], m.heap_mb[0], m.heap_mb[1], m.rss_mb[0], m.rss_mb[1]
    );
    if m.spike_ms > 0.0 {
        println!(
            "  the slowest frame came after: {}",
            m.spike_after.join("; ")
        );
    }
    if m.flat_frames > 0 {
        println!("  WARN: its last frame is one flat colour");
    }
    for w in &m.warnings {
        println!("  WARN: {w}");
    }
    for f in &m.failures {
        println!("  FAIL: {f}");
    }
}

/// `check chaos …`; a binary that checks several toys calls it with the rest of its arguments.
pub fn chaos_main<T: Toy>(name: &'static str, args: &[String]) {
    match chaos::<T>(name, args) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("check: {e:#}");
            std::process::exit(1);
        }
    }
}

/// The check's modes by name: the monkey's `chaos` and `listen`, and `flashes`.
pub(super) fn mode<T: Toy>(cmd: &str) -> Option<fn(&'static str, &[String])> {
    match cmd {
        "chaos" => Some(chaos_main::<T>),
        "listen" => Some(listen_main::<T>),
        "flashes" => Some(super::flashes::flashes_main::<T>),
        "playtest" => Some(playtest::playtest_main::<T>),
        _ => None,
    }
}

#[path = "check_listen.rs"]
mod listen; // (the monkey, listening: the sound pulled as a phone pulls it, judged)
pub use listen::{listen, listen_main};

#[path = "check_playtest.rs"]
mod playtest; // (is it fun to touch, and is a game fun to play: measured, not felt)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_a_number_is_a_word() {
        assert_eq!(not_a_number("[1.0, NaN]"), Some("NaN"));
        assert_eq!(not_a_number("{\"x\":inf}"), Some("inf"));
        assert_eq!(not_a_number("-inf"), Some("inf"));
        assert_eq!(not_a_number("info, infinite, NaNa"), None);
        assert_eq!(not_a_number("{\"x\":1e300}"), None);
    }

    #[test]
    fn a_seed_plays_the_same() {
        let (mut a, mut b) = (Rng(7), Rng(7));
        assert!((0..100).all(|_| a.next() == b.next()));
        let mut r = Rng(1);
        assert!((0..1000).map(|_| r.f()).all(|v| (0.0..1.0).contains(&v)));
    }

    #[test]
    fn a_toy_budget_overrides_the_kit() {
        // (toys/terra/toy.json says what Terra needs; a toy without "perf" gets the kit's)
        assert!(Budget::of("terra").open_ms > Budget::default().open_ms);
        assert_eq!(
            Budget::of("no-such-toy").frame_ms,
            Budget::default().frame_ms
        );
    }

    #[test]
    fn percentiles() {
        let v: Vec<f64> = (0..100).map(f64::from).collect();
        assert_eq!(percentile(&v, 0.5), 50.0);
        assert_eq!(percentile(&v, 0.99), 98.0);
        assert_eq!(percentile(&[], 0.99), 0.0);
    }
}
