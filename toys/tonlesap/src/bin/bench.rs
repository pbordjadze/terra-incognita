//! Tonlé Sap's frame cost on the headless GPU.
//!
//!     CARGO_TARGET_DIR=... cargo run --release -p tonlesap --bin tonlesap-bench [frames=60] [WxH=1179x2556]
//!
//! Draws `frames` frames a sixtieth of a second apart (the scene, the exposure's blend, the plate), waiting
//! for the GPU after each, and prints the adapter and the median and worst milliseconds. A software
//! rasteriser on a Linux box is far slower than a phone's GPU: read it as a relative number.
//!
//! To rank it, bench another toy the same way for a run (`bench::<uyuni::Uyuni>`, its crate added as a
//! dependency for that run only). December 3, 2026, a loaded 4-core box, two rounds of 20 frames at
//! 1179x2556, medians: Tonlé Sap 96 and 111 ms, Uyuni 133 and 138, Mosquito Bay 140 and 145.

use std::time::Instant;
use tonlesap::TonleSap;
use toy_kit::assets::DirAssets;
use toy_kit::gpu::Offscreen;
use toy_kit::{Ctx, Toy};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let frames: usize = args.first().and_then(|s| s.parse().ok()).unwrap_or(60);
    let [w, h] = args
        .get(1)
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some([a.parse().ok()?, b.parse().ok()?])
        })
        .unwrap_or([1179, 2556]);
    let gpu = toy_kit::check::gpu()?;
    let mut ctx = Ctx::new(gpu, Box::new(DirAssets(".".into())), w, h, 3.0);
    let (median, worst) = bench::<TonleSap>(&mut ctx, frames)?;
    println!(
        "{w}x{h} on {}: median {median:.2} ms, worst {worst:.2} ms over {frames} frames",
        ctx.gpu.adapter_info.name
    );
    Ok(())
}

/// Draws `frames` frames of toy `T` a sixtieth of a second apart, each waited for: (median, worst) ms.
fn bench<T: Toy>(ctx: &mut Ctx, frames: usize) -> anyhow::Result<(f64, f64)> {
    let mut toy = T::new(ctx)?;
    let target = Offscreen::new(&ctx.gpu, ctx.width, ctx.height);
    let mut times = Vec::new();
    let mut t = 0.0;
    for i in 0..frames.max(1) + 5 {
        t += 1.0 / 60.0;
        let start = Instant::now();
        toy.update(ctx, t, 1.0 / 60.0);
        toy.draw(ctx, &target.view);
        let _ = ctx.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        if i >= 5 {
            times.push(start.elapsed().as_secs_f64() * 1e3);
        }
    }
    times.sort_by(f64::total_cmp);
    Ok((times[times.len() / 2], times[times.len() - 1]))
}
