//! Terra's frames as a reader meets them, whole: for each toy it holds, its card raised and the toy opened
//! as a touch would (`Terra::open_toy`, warmed in frame-sized slices by the device's clock as on the phone),
//! played with a finger for a few seconds, then left by the Earth mark; and the Earth itself, turned. Every
//! frame is timed in three parts: the CPU's (the finger and the update), the draw's encoding (the CPU's part
//! of drawing: buffers written, passes recorded, submitted) and the GPU's (waited for, on Mesa's lavapipe:
//! the CPU rasterises, so it counts what each pixel costs, a phone's GPU doing the same work far faster).
//! The monkey (`<toy>-check chaos`) times only the first; this one is for the toys whose cost is in the
//! drawing, and for the frames around an opening, where a first draw makes its pipelines and fills its
//! caches.
//!
//!     python3 ../tools/toys/assets.py terra --link
//!     cargo run -p terra --bin terra-frame-times --release [-- [--ppp 2] [--seconds 6] [--laps 2 [--draw-every 4]] [--slow] [<toy id>…]]
//!
//! Columns, in milliseconds: `open` the worst whole frame from the touch to a second after the toy settled
//! (a first draw's stall shows here); `cpu` the inside frames' 1-in-100 for the finger and the update;
//! `draw` their median and 1-in-100 for the drawing, encoded and waited for (lavapipe runs much of a
//! submission inside `submit`, so the two are one figure here); `worst` the inside's single worst whole frame;
//! `leave` the worst whole frame leaving and putting the card away. Lavapipe's drawing is for ranking the
//! toys against each other, not a phone's number. Run on a quiet machine: a build beside it doubles every
//! figure; `--ppp 1` is four times quicker than the phone's 3 and ranks the same. Run it twice: lavapipe
//! compiles a shader at its first draw and keeps it in Mesa's cache (`~/.cache/mesa_shader_cache`), so a
//! first run's `open` holds seconds-long stalls (Swell 3.4 s, Huddle 1.8 s, the Earth 0.5 s, Nov 30) that a
//! second run doesn't; `--slow` shows where.
//!
//! `in-gpu` and `in-heap` are what the app holds with each toy open, a few seconds played, over the Earth's alone:
//! the toy's own memory, which on an older iPhone (3 GB, the iPhone XR) counts against the app's limit with the
//! Earth's.
//!
//! A long session (`--laps 2` or more): the tour again and again. `gpu` and `heap` are what the app holds after
//! leaving each toy, against the Earth's before the first (the GPU's live buffers and textures, the Rust
//! heap's live bytes); a toy left is let go, so what a lap leaves behind it is a leak, and the run fails when
//! the last lap's end has grown past `LAP_GROWTH_MB` over the first's (the first fills the caches a session
//! keeps), or when what the toys keep once left (a cache that makes a next opening quick) passes `KEPT_MB`
//! between them. `--draw-every 4` draws only every fourth frame, about three times quicker (CI's tour; its frame
//! times are then not the reader's). Each frame's sound is pulled as the phone's audio thread would, so the toys' synths go round Terra's
//! mixer and back.
use std::time::Instant;
use toy_kit::{block_on, check, Ctx, DirAssets, Gpu, Host, Phase, PointerEvent};

const DT: f64 = 1.0 / 60.0;

#[derive(Default)]
struct Parts {
    cpu: Vec<f64>,
    enc: Vec<f64>,
    gpu: Vec<f64>,
}

impl Parts {
    fn whole(&self) -> impl Iterator<Item = f64> + '_ {
        (0..self.cpu.len()).map(|i| self.cpu[i] + self.enc[i] + self.gpu[i])
    }
    fn draw(&self) -> Vec<f64> {
        (0..self.enc.len())
            .map(|i| self.enc[i] + self.gpu[i])
            .collect()
    }
    fn worst(&self) -> f64 {
        self.whole().fold(0.0, f64::max)
    }
}

fn pct(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s.get(((s.len().max(1) - 1) as f64 * q).round() as usize)
        .copied()
        .unwrap_or(0.0)
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

struct Run {
    host: Host<terra::Terra>,
    target: toy_kit::Offscreen,
    t: f64,
    points: [f64; 2],
    /// `--slow`: each frame over 50 ms printed, its parts apart (where an opening's stall is)
    slow: bool,
    /// A frame's sound, pulled as the phone's audio thread pulls it (outside the timing), so the synths a toy
    /// hands Terra's mixer go round its mailbox and back to be let go, as on the phone.
    sound: Vec<f32>,
    /// `--draw-every n`: only every n-th frame drawn (a long session's memory, whose time is mostly lavapipe
    /// drawing the Earth), and the frames counted.
    draw_every: usize,
    frames: usize,
}

impl Run {
    /// One frame at 60 Hz, with whatever the finger does in it, timed into `into`.
    fn frame(&mut self, finger: Option<(Phase, [f64; 2])>, into: &mut Parts) {
        self.t += DT;
        let c = Instant::now();
        if let Some((phase, [x, y])) = finger {
            let t = self.t;
            self.host.pointer(PointerEvent {
                id: 1,
                phase,
                x,
                y,
                t,
            });
        }
        self.host.update(self.t);
        let _ = self.host.take_events();
        into.cpu.push(ms(c));
        self.frames += 1;
        if !self.frames.is_multiple_of(self.draw_every) {
            into.enc.push(0.0);
            into.gpu.push(0.0);
            Host::<terra::Terra>::audio(self.host.synth.as_ref(), &mut self.sound, 2, 48000.0);
            return;
        }
        let e = Instant::now();
        self.host.draw(&self.target.view);
        into.enc.push(ms(e));
        let g = Instant::now();
        let _ = self
            .host
            .ctx
            .gpu
            .device
            .poll(wgpu::PollType::wait_indefinitely());
        into.gpu.push(ms(g));
        Host::<terra::Terra>::audio(self.host.synth.as_ref(), &mut self.sound, 2, 48000.0);
        let n = into.cpu.len() - 1;
        let whole = into.cpu[n] + into.enc[n] + into.gpu[n];
        if self.slow && whole > 50.0 {
            println!(
                "    {:.2} s: {whole:.0} ms (cpu {:.0}, encoding {:.0}, gpu {:.0})",
                self.t, into.cpu[n], into.enc[n], into.gpu[n]
            );
        }
    }

    fn anchor(&self, name: &str) -> Option<[f64; 2]> {
        self.host
            .anchors()
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, p)| p)
    }

    /// A finger dragged in a slow loop round the middle for `seconds`, lifted for a beat every second.
    fn play(&mut self, seconds: f64, into: &mut Parts) {
        let [w, h] = self.points;
        let n = (seconds / DT) as usize;
        for i in 0..n {
            let k = i % 60;
            let a = i as f64 * DT * 1.3;
            let p = [
                w * (0.5 + 0.25 * a.cos()),
                h * (0.5 + 0.2 * (a * 0.7).sin()),
            ];
            let phase = match k {
                0 => Some(Phase::Down),
                1..=44 => Some(Phase::Move),
                45 => Some(Phase::Up),
                _ => None,
            };
            self.frame(phase.map(|ph| (ph, p)), into);
        }
    }

    fn tap(&mut self, at: [f64; 2], into: &mut Parts) {
        self.frame(Some((Phase::Down, at)), into);
        self.frame(Some((Phase::Up, at)), into);
    }

    /// The card, if one is up, swiped down as a reader puts it away; whether there was one.
    fn card_away(&mut self, into: &mut Parts) -> bool {
        let Some(at) = self.anchor("card") else {
            return false;
        };
        self.frame(Some((Phase::Down, at)), into);
        self.frame(Some((Phase::Move, [at[0], at[1] + 120.0])), into);
        self.frame(Some((Phase::Up, [at[0], at[1] + 120.0])), into);
        true
    }

    /// A touch on `id`'s light, the toy played for `seconds` and left by the Earth mark, its card put away:
    /// the worst opening frame, the inside's frames, the worst leaving frame. None: it never opened.
    fn visit(&mut self, id: &str, seconds: f64) -> Option<(f64, Parts, f64, [f64; 2])> {
        let mut opening = Parts::default();
        // a card left up (the Earth's turn above taps a light, and an update's new light beckons) would keep
        // the passage from raising this toy's: put away first, outside the timing
        if self.card_away(&mut Parts::default()) {
            self.idle(1.5, &mut Parts::default());
        }
        self.host.toy.open_toy(id);
        // the card at 1 s, in at 1.6 s; inside once the Earth mark is a place (with a bound, for a toy
        // that never settles)
        let mut waited = 0.0;
        while self.anchor("earth").is_none() && waited < 20.0 {
            self.idle(0.1, &mut opening);
            waited += 0.1;
        }
        if waited >= 20.0 {
            return None;
        }
        self.idle(1.0, &mut opening);
        let mut inside = Parts::default();
        self.play(seconds, &mut inside);
        // (what the app holds with the toy open: the Earth's, Terra's, and the toy's own)
        let open = memory(&self.host.ctx.gpu);
        let mut leaving = Parts::default();
        if let Some(at) = self.anchor("earth") {
            self.tap(at, &mut leaving);
        }
        self.idle(2.0, &mut leaving);
        // the toy's card stays up over the Earth: swiped away, as a reader would, before the next
        self.card_away(&mut leaving);
        self.idle(1.5, &mut leaving);
        Some((opening.worst(), inside, leaving.worst(), open))
    }

    fn idle(&mut self, seconds: f64, into: &mut Parts) {
        for _ in 0..(seconds / DT) as usize {
            self.frame(None, into);
        }
    }
}

struct Args {
    ppp: f64,
    seconds: f64,
    slow: bool,
    laps: usize,
    draw_every: usize,
    ids: Vec<String>,
}

fn args() -> Args {
    let mut o = Args {
        ppp: 3.0,
        seconds: 6.0,
        slow: false,
        laps: 1,
        draw_every: 1,
        ids: Vec::new(),
    };
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        let mut num = |d: f64| a.next().and_then(|v| v.parse().ok()).unwrap_or(d);
        match x.as_str() {
            "--ppp" => o.ppp = num(o.ppp),
            "--seconds" => o.seconds = num(o.seconds),
            "--laps" => o.laps = num(o.laps as f64).max(1.0) as usize,
            "--draw-every" => o.draw_every = num(1.0).max(1.0) as usize,
            "--slow" => o.slow = true,
            _ => o.ids.push(x),
        }
    }
    o
}

/// The memory the app holds now, MB: the GPU's live buffers and textures (wgpu's own counters) and the Rust
/// heap's live bytes (toy-kit's counting allocator, `heap.rs`).
fn memory(gpu: &Gpu) -> [f64; 2] {
    // (what a toy let go is destroyed once the device is polled: an undrawn frame polls nothing)
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    let c = gpu.device.get_internal_counters();
    let g = (c.hal.buffer_memory.read() + c.hal.texture_memory.read()) as f64;
    let h = toy_kit::heap::live_bytes().unwrap_or(0) as f64;
    [g / 1048576.0, h / 1048576.0]
}

/// What a lap round every toy may leave behind it, MB (GPU, heap), the second lap's end against the first's:
/// a toy keeps nothing once it is left (Terra lets the room go), so this is a leak's growth, with room for a
/// cache's high-water and the counters' noise (every toy's second lap left exactly what its first did, Dec 28,
/// 2026: 0.0 and 0.0).
const LAP_GROWTH_MB: [f64; 2] = [4.0, 4.0];

/// What every toy visited once may keep between them for the rest of the session, MB (GPU, heap), over the
/// Earth's: a toy may keep what makes its next opening quick (Throats keeps its hill run ahead, 6.7 MB of
/// heap, Dec 2026), but every toy that does adds to every session's memory, so the toys share this.
const KEPT_MB: [f64; 2] = [16.0, 32.0];

/// Every toy's light, in turn: its card raised and the toy opened, played, and left; a row each. Returns the
/// memory after the lap, and the toys that never opened.
fn lap(run: &mut Run, a: &Args, base: [f64; 2]) -> ([f64; 2], Vec<&'static str>) {
    let mut never = Vec::new();
    for door in terra::doors::doors() {
        if !a.ids.is_empty() && !a.ids.iter().any(|w| w == door.id) {
            continue;
        }
        if a.slow {
            println!("  {} at {:.2} s:", door.id, run.t);
        }
        let Some((open, inside, leave, held)) = run.visit(door.id, a.seconds) else {
            println!("{:<12} never opened", door.id);
            never.push(door.id);
            continue;
        };
        let m = memory(&run.host.ctx.gpu);
        println!(
            "{:<12} {open:7.1} {:7.1} {:7.1} {:7.1} {:7.1} {leave:7.1} {:+7.1} {:+7.1} {:+7.1} {:+7.1}",
            door.id,
            pct(&inside.cpu, 0.99),
            pct(&inside.draw(), 0.5),
            pct(&inside.draw(), 0.99),
            inside.worst(),
            m[0] - base[0],
            m[1] - base[1],
            held[0] - base[0],
            held[1] - base[1],
        );
    }
    (memory(&run.host.ctx.gpu), never)
}

fn main() -> anyhow::Result<()> {
    let a = args();
    // the device's own (not `check::gpu`, whose headless clock warms a toy all at once): Terra warms the
    // opening toy in frame-sized slices here, as on the phone
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let gpu = block_on(Gpu::new(&instance, None))?;
    let points = [390.0, 844.0];
    let (w, h) = (
        (points[0] * a.ppp).round() as u32,
        (points[1] * a.ppp).round() as u32,
    );
    let ctx = Ctx::new(
        gpu.clone(),
        Box::new(DirAssets(check::assets_dir("terra"))),
        w,
        h,
        a.ppp,
    );
    let t0 = Instant::now();
    let host = Host::<terra::Terra>::new(ctx)?;
    println!("Terra opened in {:.0} ms at {w}x{h}", ms(t0));
    let mut run = Run {
        host,
        target: toy_kit::Offscreen::new(&gpu, w, h),
        t: 0.0,
        points,
        slow: a.slow,
        sound: vec![0.0; 800 * 2],
        draw_every: a.draw_every,
        frames: 0,
    };
    run.host.update(0.0);
    let mut earth = Parts::default();
    run.idle(2.0, &mut earth);
    run.play(a.seconds, &mut earth);
    let base = memory(&gpu);
    println!(
        "{:<12} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7}  ms; MB held after leaving (gpu, heap) and with it open (in-gpu, in-heap) against the Earth's {:.0}, {:.0}",
        "", "open", "cpu", "draw", "draw99", "worst", "leave", "gpu", "heap", "in-gpu", "in-heap", base[0], base[1]
    );
    println!(
        "{:<12} {:7.1} {:7.1} {:7.1} {:7.1} {:7.1}",
        "(the Earth)",
        0.0,
        pct(&earth.cpu, 0.99),
        pct(&earth.draw(), 0.5),
        pct(&earth.draw(), 0.99),
        earth.worst()
    );
    let mut ends = Vec::new();
    for n in 1..=a.laps {
        if a.laps > 1 {
            println!("lap {n}:");
        }
        let (end, never) = lap(&mut run, &a, base);
        if !never.is_empty() {
            anyhow::bail!("never opened, so never measured: {}", never.join(", "));
        }
        ends.push(end);
    }
    judge(base, &ends, a.ids.is_empty())
}

/// What the first lap kept over the Earth's, against `KEPT_MB` (when it went round every toy); with two laps
/// or more, the last lap's end against the first's (the first lap fills the caches a session keeps, so a
/// later one is where a leak shows), against `LAP_GROWTH_MB`.
fn judge(base: [f64; 2], ends: &[[f64; 2]], every: bool) -> anyhow::Result<()> {
    let (Some(first), Some(last)) = (ends.first(), ends.last()) else {
        return Ok(());
    };
    let kept = [first[0] - base[0], first[1] - base[1]];
    println!(
        "kept after every toy once: GPU {:+.1} MB, heap {:+.1} MB over the Earth's (at most {:.0}, {:.0})",
        kept[0], kept[1], KEPT_MB[0], KEPT_MB[1]
    );
    if every && (kept[0] > KEPT_MB[0] || kept[1] > KEPT_MB[1]) {
        anyhow::bail!("the toys keep more than they share once left (KEPT_MB): see each toy's row for whose it is");
    }
    if ends.len() < 2 {
        return Ok(());
    }
    let grew = [last[0] - first[0], last[1] - first[1]];
    println!(
        "after {} laps: GPU {:+.1} MB, heap {:+.1} MB against the first lap's end (at most {:.0}, {:.0})",
        ends.len(),
        grew[0],
        grew[1],
        LAP_GROWTH_MB[0],
        LAP_GROWTH_MB[1]
    );
    if grew[0] > LAP_GROWTH_MB[0] || grew[1] > LAP_GROWTH_MB[1] {
        anyhow::bail!(
            "Terra's memory keeps growing lap after lap: a toy left behind is not let go"
        );
    }
    Ok(())
}
