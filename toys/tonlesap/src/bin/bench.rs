//! Tonlé Sap's frame cost on the headless GPU.
//!
//!     CARGO_TARGET_DIR=... cargo run --release -p tonlesap --bin tonlesap-bench [frames=60] [WxH=1179x2556]
//!
//! Draws `frames` frames a sixtieth of a second apart (the scene, the exposure's blend, the plate), waiting
//! for the GPU after each, and prints the adapter and the median and worst milliseconds. A software
//! rasteriser on a Linux box is far slower than a phone's GPU: read it as a relative number.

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
    let mut toy = TonleSap::new(&mut ctx)?;
    let target = Offscreen::new(&ctx.gpu, ctx.width, ctx.height);
    let mut times = Vec::new();
    let mut t = 0.0;
    for i in 0..frames + 5 {
        t += 1.0 / 60.0;
        let start = Instant::now();
        toy.update(&mut ctx, t, 1.0 / 60.0);
        toy.draw(&mut ctx, &target.view);
        let _ = ctx.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        if i >= 5 {
            times.push(start.elapsed().as_secs_f64() * 1e3);
        }
    }
    times.sort_by(f64::total_cmp);
    println!(
        "{w}x{h} on {}: median {:.2} ms, worst {:.2} ms over {frames} frames",
        ctx.gpu.adapter_info.name,
        times[times.len() / 2],
        times[times.len() - 1]
    );
    Ok(())
}
