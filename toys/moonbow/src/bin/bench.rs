//! Moonbow's own bench and chaos run, until the kit's `chaos` subcommand lands (then use that).
//!
//!     cargo run --release -p moonbow --bin moonbow-bench [frames=120] [WxH=1179x2556]
//!
//! 1. Frame cost: draws `frames` frames on the headless GPU, every one a new drawing (the worst case:
//!    the print is remade 14 times a second on a phone, projected every frame), waiting for the GPU each
//!    time; prints the adapter (a software rasteriser on a Linux box is far slower than a phone's GPU: read
//!    it as a relative number) and the median and worst milliseconds, and the same for projection only.
//! 2. Chaos: three seeds of 30 simulated seconds of pointer storms (up to ten fingers, downs without ups,
//!    stray ids), resizes (to 1×1 and back), garbage restores and switch flips, the synth rendered as it
//!    goes; fails on a panic or a non-finite sample, and prints the resident memory before and after.

use moonbow::Moonbow;
use std::time::Instant;
use toy_kit::assets::DirAssets;
use toy_kit::gpu::Offscreen;
use toy_kit::{Ctx, Phase, PointerEvent, Toy};

fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok())
        .map_or(0, |pages| pages * 4)
}

struct Rand(u32);
impl Rand {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
}

fn wait(ctx: &Ctx) {
    let _ = ctx.gpu.device.poll(wgpu::PollType::wait_indefinitely());
}

fn frame(toy: &mut Moonbow, ctx: &mut Ctx, target: &Offscreen, t: f64, dt: f64) {
    toy.update(ctx, t, dt);
    toy.draw(ctx, &target.view);
}

fn bench(ctx: &mut Ctx, frames: usize) -> anyhow::Result<()> {
    let mut toy = Moonbow::new(ctx)?;
    let target = Offscreen::new(&ctx.gpu, ctx.width, ctx.height);
    let mut t = 0.0;
    let mut made = Vec::new();
    let mut shown = Vec::new();
    for i in 0..frames + 5 {
        // a new drawing every frame: t steps a fourteenth of a second
        t += 1.0 / 14.0;
        let start = Instant::now();
        frame(&mut toy, ctx, &target, t, 1.0 / 60.0);
        wait(ctx);
        let a = start.elapsed().as_secs_f64() * 1e3;
        // the same drawing again: projection only
        let start = Instant::now();
        frame(&mut toy, ctx, &target, t + 0.001, 0.001);
        wait(ctx);
        let b = start.elapsed().as_secs_f64() * 1e3;
        if i >= 5 {
            made.push(a);
            shown.push(b);
        }
    }
    let stat = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        (v[v.len() / 2], v[v.len() - 1])
    };
    let (m, w) = stat(&mut made);
    let (pm, pw) = stat(&mut shown);
    println!(
        "{}x{} on {}: a new drawing + projection median {m:.2} ms (worst {w:.2}); projection only median {pm:.2} ms (worst {pw:.2})",
        ctx.width,
        ctx.height,
        ctx.gpu.adapter_info.name
    );
    Ok(())
}

fn chaos(ctx: &mut Ctx, seed: u32, seconds: f64) -> anyhow::Result<()> {
    let mut r = Rand(seed.wrapping_mul(2_654_435_761).max(1));
    let (w0, h0) = (ctx.width, ctx.height);
    let mut toy = Moonbow::new(ctx)?;
    let mut synth = toy.synth().expect("a synth");
    let mut target = Offscreen::new(&ctx.gpu, ctx.width, ctx.height);
    let mut audio = vec![0.0f32; 2 * 800];
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let before = rss_kb();
    while t < seconds {
        t += dt;
        for _ in 0..(r.next() * 6.0) as usize {
            let phase =
                [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel][(r.next() * 4.0) as usize % 4];
            let e = PointerEvent {
                id: (r.next() * 10.0) as u64,
                phase,
                x: (r.next() as f64 * 1.4 - 0.2) * 400.0,
                y: (r.next() as f64 * 1.4 - 0.2) * 900.0,
                t,
            };
            toy.pointer(ctx, e);
        }
        let roll = r.next();
        if roll < 0.01 {
            let (w, h) = if r.next() < 0.3 {
                (1, 1)
            } else {
                (
                    8 + (r.next() * w0 as f32) as u32,
                    8 + (r.next() * h0 as f32) as u32,
                )
            };
            ctx.width = w;
            ctx.height = h;
            toy.resize(ctx);
            target = Offscreen::new(&ctx.gpu, w, h);
        } else if roll < 0.02 {
            let garbage = ["", "-1", "NaN", "99999999999999999999999", "x\u{0}y", "3"];
            toy.restore(ctx, garbage[(r.next() * 6.0) as usize % 6]);
        } else if roll < 0.04 {
            let i = (r.next() * 5.0) as usize;
            toy.set_switch(ctx, i, r.next() < 0.5);
        }
        // the shell's clock jumps now and then
        let step = if r.next() < 0.01 { 5.0 } else { dt };
        frame(&mut toy, ctx, &target, t, step);
        synth.render(&mut audio, 2, 48_000.0);
        if audio.iter().any(|s| !s.is_finite()) {
            anyhow::bail!("seed {seed}: a non-finite sample at {t:.2} s");
        }
        if ((t / dt) as u64).is_multiple_of(120) {
            wait(ctx);
        }
    }
    wait(ctx);
    println!(
        "chaos seed {seed}: {seconds} s survived; resident memory {} → {} MB",
        before / 1024,
        rss_kb() / 1024
    );
    ctx.width = w0;
    ctx.height = h0;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let frames = args.first().and_then(|s| s.parse().ok()).unwrap_or(120);
    let [w, h] = args
        .get(1)
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some([a.parse().ok()?, b.parse().ok()?])
        })
        .unwrap_or([1179, 2556]);
    let gpu = toy_kit::check::gpu()?;
    let mut ctx = Ctx::new(gpu, Box::new(DirAssets(".".into())), w, h, 3.0);
    bench(&mut ctx, frames)?;
    for seed in 1..=3 {
        chaos(&mut ctx, seed, 30.0)?;
    }
    Ok(())
}
