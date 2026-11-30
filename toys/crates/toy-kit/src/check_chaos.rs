//! The monkey: a toy played by a seeded stream of everything a reader and a phone can do to it, at a phone's
//! sixty frames a second, its costs measured against a budget and its state held to invariants. Every toy's
//! check binary has it, so a new toy is covered the day it lands.
//!
//! ```text
//! <toy>-check chaos [--seeds 1,2,3] [--seconds 40] [--out <dir>] [--size WxH] [--ppp n]
//! ```
//!
//! What the monkey does, at random (seeded: a seed plays the same actions on every run): taps, a burst of
//! taps, holds, drags, pinches and fingers left down while others come and go (some lifted, some cancelled
//! by the system), at random places and at the places the toy names (`Toy::anchors`: Terra's lights and its
//! Earth mark, so it opens and leaves its toys over and over); shakes, as the system says them and as the
//! accelerometer feels them; tilts, magnets and headings coming and going; the sheet, its switches flipped,
//! the demo and the origins; the toy's own buttons and its way back; the app sent away and back (the clock
//! jumps by seconds to hours); the phone turned and the iPad's size; night and Reduce Motion; the toy saved
//! and given back what it saved; slow frames and hitches.
//!
//! What must hold, or the check fails:
//! - **No panic** (the release build aborts on one; the last actions before it are printed first).
//! - **No NaN or infinity** in what the toy says: its named places and buttons, what it saves.
//! - **Opening is quick**: `Toy::new`'s own work, and each slice of its warming (`Toy::warm`), under
//!   [`Budget`]: the November 22 freeze (a toy's run-ahead in `new`, 3.2 s on the web) fails here.
//! - **Frames are quick**: the fingers' events and the update (the CPU's part of a frame) of the slowest
//!   1 in 100 frames, and the single slowest (a lag spike), under the budget.
//! - **Memory is bounded**: the GPU's live bytes and the process's resident memory, from a few seconds in to
//!   the end (the toy back at its first size), grow by no more than the budget: a particle system or a
//!   cache that grows without end fails.
//!
//! A warning, not a failure: a frame that is one flat colour (a toy gone blank).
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
use std::sync::Mutex;
use std::time::Instant;

/// What a toy may cost (milliseconds and megabytes), natively on the machine that runs the check.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Budget {
    /// `Toy::new`'s own work (what a touch on its light does at once in Terra).
    pub open_ms: f64,
    /// The longest slice of its warming.
    pub slice_ms: f64,
    /// The slowest 1 in 100 frames' CPU work (the fingers' events and the update).
    pub frame_ms: f64,
    /// The single slowest frame's.
    pub spike_ms: f64,
    /// The GPU's live bytes, grown from a few seconds in to the end.
    pub gpu_growth_mb: f64,
    /// The process's resident memory, grown the same way.
    pub rss_growth_mb: f64,
    /// Why a toy needs more than the kit's budget (its `toy.json`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Default for Budget {
    fn default() -> Budget {
        Budget {
            open_ms: 150.0,
            slice_ms: 25.0,
            frame_ms: 8.0,
            spike_ms: 50.0,
            gpu_growth_mb: 16.0,
            rss_growth_mb: 96.0,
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
    pub rss_mb: [f64; 2],
    pub flat_frames: usize,
    pub failures: Vec<String>,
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

/// splitmix64: small, seeded, the same everywhere.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// In [0, 1).
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    /// True about `per_second` times a second at `dt` a frame.
    fn every(&mut self, per_second: f64, dt: f64) -> bool {
        self.f() < per_second * dt
    }
}

/// A finger the monkey has down: from `from` to `to` over its life, wandering a little.
struct Finger {
    id: u64,
    from: [f64; 2],
    to: [f64; 2],
    start: f64,
    end: f64,
    wobble: f64,
}

impl Finger {
    fn at(&self, t: f64) -> [f64; 2] {
        let u = ((t - self.start) / (self.end - self.start).max(1e-6)).clamp(0.0, 1.0);
        let w = self.wobble * (t * 13.0).sin();
        [
            self.from[0] + (self.to[0] - self.from[0]) * u + w,
            self.from[1] + (self.to[1] - self.from[1]) * u - w,
        ]
    }
}

/// The phone's shapes the monkey turns to: a phone upright and on its side, a small phone, an iPad.
const SIZES: [([u32; 2], f64); 4] = [
    ([1179, 2556], 3.0),
    ([2556, 1179], 3.0),
    ([750, 1334], 2.0),
    ([2048, 2732], 2.0),
];

/// A toy, its target and the monkey's state for one seed.
struct Monkey<T: Toy> {
    host: Host<T>,
    target: Offscreen,
    size: ([u32; 2], f64),
    first: ([u32; 2], f64),
    rng: Rng,
    t: f64,
    fingers: Vec<Finger>,
    next_id: u64,
    actions: usize,
    failures: Vec<String>,
}

impl<T: Toy> Monkey<T> {
    fn act(&mut self, what: String) {
        self.actions += 1;
        note(format!("t={:.2} {what}", self.t));
    }

    fn fail(&mut self, what: String) {
        if self.failures.len() < 20 && !self.failures.contains(&what) {
            self.failures.push(what);
        }
    }

    fn points(&self) -> [f64; 2] {
        self.host.ctx.points()
    }

    /// A place: one the toy names (about half the time, when it names any), or anywhere on the screen.
    fn place(&mut self) -> ([f64; 2], String) {
        let named = self.host.anchors();
        if !named.is_empty() && self.rng.f() < 0.5 {
            let (n, p) = named[self.rng.below(named.len())].clone();
            return (p, n);
        }
        let [w, h] = self.points();
        let p = [self.rng.range(0.0, w), self.rng.range(0.0, h)];
        (p, format!("[{:.0}, {:.0}]", p[0], p[1]))
    }

    fn down(&mut self, from: [f64; 2], to: [f64; 2], seconds: f64, wobble: f64) -> u64 {
        self.next_id += 1;
        let f = Finger {
            id: self.next_id,
            from,
            to,
            start: self.t,
            end: self.t + seconds,
            wobble,
        };
        self.pointer(f.id, Phase::Down, from);
        self.fingers.push(f);
        self.next_id
    }

    fn pointer(&mut self, id: u64, phase: Phase, [x, y]: [f64; 2]) {
        let t = self.t;
        self.host.pointer(PointerEvent { id, phase, x, y, t });
    }

    /// New fingers: a tap, a burst, a hold, a drag, a pinch.
    fn touch(&mut self, dt: f64) {
        let r = &mut self.rng;
        let (tap, burst, hold, drag, pinch) = (
            r.every(1.2, dt),
            r.every(0.08, dt),
            r.every(0.25, dt),
            r.every(0.6, dt),
            r.every(0.15, dt),
        );
        if tap {
            let (p, n) = self.place();
            self.down(p, p, 0.06, 0.0);
            self.act(format!("tap {n}"));
        }
        if burst {
            let (p, n) = self.place();
            for k in 0..5 {
                self.next_id += 1;
                let id = self.next_id;
                self.pointer(id, Phase::Down, p);
                self.pointer(id, Phase::Up, [p[0] + k as f64, p[1]]);
            }
            self.act(format!("five taps at once on {n}"));
        }
        if hold {
            let (p, n) = self.place();
            let s = self.rng.range(0.3, 3.0);
            self.down(p, p, s, 2.0);
            self.act(format!("hold {n} for {s:.1}s"));
        }
        if drag {
            let (a, n) = self.place();
            let (b, m) = self.place();
            let s = self.rng.range(0.05, 1.2);
            self.down(a, b, s, 6.0);
            self.act(format!("drag {n} to {m} in {s:.2}s"));
        }
        if pinch {
            self.pinch();
        }
    }

    fn pinch(&mut self) {
        let [w, h] = self.points();
        let c = [self.rng.range(0.2, 0.8) * w, self.rng.range(0.2, 0.8) * h];
        let (a, b) = (self.rng.range(10.0, 80.0), self.rng.range(10.0, 160.0));
        let s = self.rng.range(0.2, 1.0);
        self.down([c[0] - a, c[1]], [c[0] - b, c[1]], s, 0.0);
        self.down([c[0] + a, c[1]], [c[0] + b, c[1]], s, 0.0);
        self.act(format!(
            "pinch at [{:.0}, {:.0}] {a:.0} to {b:.0}",
            c[0], c[1]
        ));
    }

    /// The fingers down move; those whose time is up lift (one in twenty is cancelled by the system).
    fn move_fingers(&mut self) {
        let t = self.t;
        let mut lifted = Vec::new();
        for (i, f) in self.fingers.iter().enumerate() {
            let p = f.at(t);
            let phase = if t >= f.end { Phase::Up } else { Phase::Move };
            self.host.pointer(PointerEvent {
                id: f.id,
                phase: if phase == Phase::Up && f.id % 20 == 7 {
                    Phase::Cancel
                } else {
                    phase
                },
                x: p[0],
                y: p[1],
                t,
            });
            if phase == Phase::Up {
                lifted.push(i);
            }
        }
        for i in lifted.into_iter().rev() {
            self.fingers.remove(i);
        }
    }

    fn lift_all(&mut self) {
        let t = self.t;
        for f in std::mem::take(&mut self.fingers) {
            let [x, y] = f.at(t);
            self.host.pointer(PointerEvent {
                id: f.id,
                phase: Phase::Up,
                x,
                y,
                t,
            });
        }
    }

    /// What the phone feels: a shake, a tilt, a magnet, a heading, coming and going.
    fn feel(&mut self, dt: f64) {
        if self.rng.every(0.08, dt) {
            self.host.shaken(self.t);
            self.act("shake".into());
        }
        if self.rng.every(0.05, dt) {
            let a = [self.rng.range(-3.0, 3.0), self.rng.range(-3.0, 3.0), 0.5];
            for k in 0..8 {
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                self.host
                    .motion([a[0] * s, a[1] * s, a[2]], self.t + k as f64 / 60.0);
            }
            self.act("shaken hard (the accelerometer)".into());
        }
        if self.rng.every(0.2, dt) {
            let mut s = self.host.ctx.sensors;
            match self.rng.below(4) {
                0 => {
                    let g = [self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), -0.6];
                    let n = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
                    s.gravity = Some([g[0] / n, g[1] / n, g[2] / n]);
                }
                1 => {
                    let m = if self.rng.f() < 0.3 { 2000.0 } else { 50.0 };
                    s.field = Some([0.0, 0.0, 0.0].map(|_: f64| self.rng.range(-m, m)));
                }
                2 => s.heading = Some(self.rng.range(0.0, 360.0)),
                _ => s = Sensors::default(),
            }
            self.host.sense(s);
            self.act(format!("senses {s:?}"));
        }
    }

    /// The sheet and its switches, the demo, the origins, the toy's buttons and its way back.
    fn sheet(&mut self, dt: f64) {
        let n = self.host.toy.switches().len();
        if n > 0 && self.rng.every(0.15, dt) {
            if !self.host.info.sheet_open() {
                self.host.open_rules();
            }
            let (i, on) = (self.rng.below(n), self.rng.f() < 0.5);
            self.host.set_switch(i, on);
            if self.rng.f() < 0.5 {
                self.host.info.close();
            }
            self.act(format!("switch {i} {}", if on { "on" } else { "off" }));
        }
        if self.rng.every(0.1, dt) {
            self.host.open_mark(self.t);
            self.act("the mark".into());
        }
        if self.rng.every(0.05, dt) {
            self.host.open_info(self.t);
            self.act("show me (the demo)".into());
        }
        if self.rng.every(0.03, dt) {
            self.host.open_origins();
            self.act("where this comes from".into());
        }
        let buttons = self.host.toy.buttons(&self.host.ctx).len();
        if buttons > 0 && self.rng.every(0.05, dt) {
            let i = self.rng.below(buttons);
            self.host.press(i, self.t);
            self.act(format!("press button {i}"));
        }
        if self.rng.every(0.05, dt) && self.host.toy.back(&self.host.ctx).is_some() {
            self.host.toy.go_back(&mut self.host.ctx, self.t);
            self.act("back".into());
        }
    }

    /// The app away and back, the phone turned, night, Reduce Motion, saved and given back.
    fn life(&mut self, dt: f64) {
        if self.rng.every(0.03, dt) {
            self.lift_all();
            self.host.pause();
            let away = if self.rng.f() < 0.2 {
                self.rng.range(600.0, 10800.0)
            } else {
                self.rng.range(1.0, 60.0)
            };
            self.t += away;
            self.act(format!("away for {away:.0}s"));
        }
        if self.rng.every(0.03, dt) {
            let s = SIZES[self.rng.below(SIZES.len())];
            self.resize(s);
            self.act(format!("size {:?} at {} pixels a point", s.0, s.1));
        }
        if self.rng.every(0.03, dt) {
            let on = !self.host.ctx.night;
            self.host.set_night(on);
            self.act(format!("night {on}"));
        }
        if self.rng.every(0.03, dt) {
            let on = !self.host.ctx.reduce_motion;
            self.host.set_reduce_motion(on);
            self.act(format!("reduce motion {on}"));
        }
        if self.rng.every(0.05, dt) {
            if let Some(s) = self.host.toy.save() {
                self.host.toy.restore(&mut self.host.ctx, &s);
            }
            self.act("saved and restored".into());
        }
    }

    fn resize(&mut self, s: ([u32; 2], f64)) {
        if s != self.size {
            self.size = s;
            self.target = Offscreen::new(&self.host.ctx.gpu, s.0[0], s.0[1]);
            self.host.resize(s.0[0], s.0[1], s.1);
        }
    }

    /// What the toy says must be numbers: its places, its buttons, what it saves.
    fn invariants(&mut self, deep: bool) {
        let bad = |p: &[f64; 2]| !p[0].is_finite() || !p[1].is_finite();
        for (n, p) in self.host.anchors() {
            if bad(&p) {
                self.fail(format!("place \"{n}\" is {p:?}"));
            }
        }
        if !deep {
            return;
        }
        for (n, p) in self.host.toy.buttons(&self.host.ctx) {
            if bad(&p) {
                self.fail(format!("button \"{n}\" is at {p:?}"));
            }
        }
        if let Some(s) = self.host.toy.save() {
            if let Some(w) = not_a_number(&s) {
                let at = s.find(w).unwrap_or(0);
                let clip: String = s.chars().skip(at.saturating_sub(40)).take(80).collect();
                self.fail(format!("what it saves has {w}: …{clip}…"));
            }
        }
    }
}

/// "NaN" or "inf" as a word in what a toy saves (a float printed by Rust's `{}`), or None.
fn not_a_number(s: &str) -> Option<&'static str> {
    let b = s.as_bytes();
    let word = |w: &str| {
        s.match_indices(w).any(|(i, _)| {
            let before = i == 0 || !b[i - 1].is_ascii_alphanumeric();
            let j = i + w.len();
            let after = j >= b.len() || !b[j].is_ascii_alphanumeric();
            before && after
        })
    };
    ["NaN", "inf"].into_iter().find(|w| word(w))
}

fn gpu_mb(g: &Gpu) -> f64 {
    let c = g.device.get_internal_counters();
    (c.hal.buffer_memory.read() + c.hal.texture_memory.read()) as f64 / 1048576.0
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

/// Opens the toy as a host would, timing `new` and each slice of its warming.
fn open<T: Toy>(
    gpu: &Gpu,
    name: &str,
    s: ([u32; 2], f64),
    m: &mut Measures,
) -> anyhow::Result<Host<T>> {
    let mut ctx = Ctx::new(
        share(gpu),
        Box::new(DirAssets(assets_dir(name))),
        s.0[0],
        s.0[1],
        s.1,
    );
    let t0 = Instant::now();
    let mut toy = T::new(&mut ctx)?;
    m.open_ms = t0.elapsed().as_secs_f64() * 1000.0;
    loop {
        let t = Instant::now();
        let done = toy.warm(&mut ctx);
        m.slices += 1;
        m.slice_ms = m.slice_ms.max(t.elapsed().as_secs_f64() * 1000.0);
        if done {
            break;
        }
    }
    Ok(Host::with_toy(ctx, toy))
}

/// One seed: the toy opened, played for `seconds`, measured.
fn run<T: Toy>(
    gpu: &Gpu,
    name: &str,
    seed: u64,
    seconds: f64,
    s: ([u32; 2], f64),
) -> anyhow::Result<Measures> {
    SEED.store(seed, std::sync::atomic::Ordering::Relaxed);
    RECENT.lock().map(|mut r| r.clear()).ok();
    let mut m = Measures {
        seed,
        ..Measures::default()
    };
    let host = open::<T>(gpu, name, s, &mut m)?;
    let mut k = Monkey {
        target: Offscreen::new(gpu, s.0[0], s.0[1]),
        host,
        size: s,
        first: s,
        rng: Rng(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ 0x5EED),
        t: 0.0,
        fingers: Vec::new(),
        next_id: 100,
        actions: 0,
        failures: Vec::new(),
    };
    k.host.update(0.0);
    let mut costs = Vec::new();
    let mut spike = (0.0f64, 0.0f64, Vec::new());
    let (mut sim, mut next_draw, mut next_deep) = (0.0f64, 0.0f64, 1.0f64);
    let warm_up = seconds.min(4.0);
    while sim < seconds {
        // a phone's frames: mostly a 60th of a second, some slow ones, now and then a hitch
        let dt = match k.rng.below(100) {
            0 => k.rng.range(0.2, 1.5),
            1..=9 => 1.0 / 30.0,
            _ => 1.0 / 60.0,
        };
        sim += dt;
        k.t += dt;
        let start = Instant::now();
        k.touch(dt);
        k.move_fingers();
        k.feel(dt);
        k.sheet(dt);
        k.host.update(k.t);
        let cost = start.elapsed().as_secs_f64() * 1000.0;
        let _ = k.host.take_events();
        // (the first seconds are the toy settling: its pipelines made, its caches filled)
        if sim > warm_up.min(1.0) {
            costs.push(cost);
            if cost > spike.0 {
                spike = (cost, k.t, recent(4));
            }
        }
        k.life(dt);
        k.invariants(sim >= next_deep);
        if sim >= next_deep {
            next_deep += 1.0;
        }
        if sim >= next_draw {
            next_draw += 1.0 / 6.0;
            k.host.draw(&k.target.view);
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
        if m.gpu_mb[0] == 0.0 && sim >= warm_up {
            (m.gpu_mb[0], m.rss_mb[0]) = (gpu_mb(gpu), rss_mb());
        }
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
    k.lift_all();
    k.host.info.close();
    let first = k.first;
    k.resize(first);
    for _ in 0..60 {
        k.t += 1.0 / 60.0;
        k.host.update(k.t);
    }
    k.host.draw(&k.target.view);
    let px = k.target.read(&k.host.ctx.gpu);
    if flat(&px) {
        m.flat_frames += 1;
    }
    k.invariants(true);
    (m.gpu_mb[1], m.rss_mb[1]) = (gpu_mb(gpu), rss_mb());
    costs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    m.frames = costs.len();
    m.actions = k.actions;
    m.frame_p50_ms = percentile(&costs, 0.5);
    m.frame_p99_ms = percentile(&costs, 0.99);
    (m.spike_ms, m.spike_at, m.spike_after) = spike;
    m.failures = std::mem::take(&mut k.failures);
    Ok(())
}

/// The budget's verdicts on one seed's measures.
fn judge(m: &mut Measures, b: &Budget) {
    let over = |what: &str, v: f64, limit: f64, unit: &str| {
        (v > limit).then(|| format!("{what} {v:.1} {unit} (budget {limit:.1})"))
    };
    let fails = [
        over("opening (Toy::new)", m.open_ms, b.open_ms, "ms"),
        over("the longest slice of warming", m.slice_ms, b.slice_ms, "ms"),
        over("1-in-100 frame", m.frame_p99_ms, b.frame_ms, "ms"),
        over("the slowest frame", m.spike_ms, b.spike_ms, "ms"),
        over(
            "GPU memory grew",
            m.gpu_mb[1] - m.gpu_mb[0],
            b.gpu_growth_mb,
            "MB",
        ),
        over(
            "resident memory grew",
            m.rss_mb[1] - m.rss_mb[0],
            b.rss_growth_mb,
            "MB",
        ),
    ];
    m.failures.extend(fails.into_iter().flatten());
}

/// `chaos [--seeds 1,2,3] [--seconds 40] [--out dir] [--size WxH] [--ppp n]`: every seed played, judged and
/// printed; false if any failed.
pub fn chaos<T: Toy>(name: &'static str, args: &[String]) -> anyhow::Result<bool> {
    let flag = |k: &str| {
        args.iter()
            .position(|a| a == k)
            .and_then(|i| args.get(i + 1))
    };
    let seeds: Vec<u64> = flag("--seeds")
        .map(|s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 3]);
    let seconds: f64 = flag("--seconds")
        .and_then(|s| s.parse().ok())
        .unwrap_or(40.0);
    let size = flag("--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some([a.parse().ok()?, b.parse().ok()?])
        })
        .unwrap_or([1179, 2556]);
    let ppp = flag("--ppp").and_then(|s| s.parse().ok()).unwrap_or(3.0);
    let budget = Budget::of(name);
    let gpu = gpu()?;
    // the device's clock: a host warms its toys in slices that fit a frame, as on the phone
    crate::clock::device();
    panic_hook(name);
    println!("chaos: {name}, seeds {seeds:?}, {seconds} s each; budget {budget:?}");
    let mut all = Vec::new();
    for seed in seeds {
        let mut m = run::<T>(&gpu, name, seed, seconds, (size, ppp))?;
        judge(&mut m, &budget);
        print(&m);
        all.push(m);
    }
    if let Some(out) = flag("--out") {
        std::fs::create_dir_all(out)?;
        let doc = serde_json::json!({ "toy": name, "budget": budget, "seeds": all });
        std::fs::write(
            Path::new(out).join("chaos.json"),
            serde_json::to_string_pretty(&doc)?,
        )?;
    }
    Ok(all.iter().all(|m| m.failures.is_empty()))
}

fn print(m: &Measures) {
    println!(
        "seed {}: {} frames, {} actions; open {:.1} ms, {} warming slices (longest {:.1} ms); frames {:.2} ms typical, {:.2} ms 1 in 100, slowest {:.1} ms at t={:.1}; GPU {:.1} -> {:.1} MB, resident {:.0} -> {:.0} MB",
        m.seed, m.frames, m.actions, m.open_ms, m.slices, m.slice_ms, m.frame_p50_ms, m.frame_p99_ms,
        m.spike_ms, m.spike_at, m.gpu_mb[0], m.gpu_mb[1], m.rss_mb[0], m.rss_mb[1]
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
    for f in &m.failures {
        println!("  FAIL: {f}");
    }
    if m.failures.is_empty() {
        println!("  ok");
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
