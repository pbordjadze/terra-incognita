//! The toy's frames timed as Terra's `terra-frame-times` times them (the update, then the drawing encoded
//! and waited for on Mesa's lavapipe, where the CPU rasterises, so it counts what each pixel costs), but
//! for this toy alone, without Terra: a finger dragged in a slow loop and lifted for a beat each second.
//! Ranks the drawing's cost against the other toys' `terra-frame-times` figures at the same `--ppp`.
//!
//!     python3 tools/toys/assets.py lighthouses --link
//!     cargo run -p lighthouses --bin lighthouses-times --release [-- [--ppp 1] [--seconds 6]]
//!
//! Prints the median and 1-in-100 of the drawing, and the update's 1-in-100, in milliseconds. Run it on a
//! quiet machine, twice (the first run compiles the shaders into Mesa's cache).
use std::time::Instant;
use toy_kit::{block_on, check, Ctx, DirAssets, Gpu, Host, Phase, PointerEvent};

fn pct(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s.get(((s.len().max(1) - 1) as f64 * q).round() as usize)
        .copied()
        .unwrap_or(0.0)
}

fn main() -> anyhow::Result<()> {
    let (mut ppp, mut seconds) = (1.0f64, 6.0f64);
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        match x.as_str() {
            "--ppp" => ppp = a.next().and_then(|v| v.parse().ok()).unwrap_or(ppp),
            "--seconds" => seconds = a.next().and_then(|v| v.parse().ok()).unwrap_or(seconds),
            _ => {}
        }
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let gpu = block_on(Gpu::new(&instance, None))?;
    let points = [390.0, 844.0];
    let (w, h) = (
        (points[0] * ppp).round() as u32,
        (points[1] * ppp).round() as u32,
    );
    let assets = Box::new(DirAssets(check::assets_dir("lighthouses")));
    let ctx = Ctx::new(gpu.clone(), assets, w, h, ppp);
    let mut host = Host::<lighthouses::Lighthouses>::new(ctx)?;
    let target = toy_kit::Offscreen::new(&gpu, w, h);
    let dt = 1.0 / 60.0;
    let (mut cpu, mut draw) = (Vec::new(), Vec::new());
    let n = ((seconds + 1.0) / dt) as usize;
    for i in 0..n {
        let t = i as f64 * dt;
        let k = i % 60;
        let ang = t * 1.3;
        let p = [
            points[0] * (0.5 + 0.25 * ang.cos()),
            points[1] * (0.5 + 0.2 * (ang * 0.7).sin()),
        ];
        let phase = match k {
            0 => Some(Phase::Down),
            1..=44 => Some(Phase::Move),
            45 => Some(Phase::Up),
            _ => None,
        };
        let c = Instant::now();
        if let Some(phase) = phase {
            host.pointer(PointerEvent {
                id: 1,
                phase,
                x: p[0],
                y: p[1],
                t,
            });
        }
        host.update(t);
        let _ = host.take_events();
        let cpu_ms = c.elapsed().as_secs_f64() * 1000.0;
        let d = Instant::now();
        host.draw(&target.view);
        let _ = host
            .ctx
            .gpu
            .device
            .poll(wgpu::PollType::wait_indefinitely());
        // the first second warms the shaders and the toy
        if t >= 1.0 {
            cpu.push(cpu_ms);
            draw.push(d.elapsed().as_secs_f64() * 1000.0);
        }
    }
    println!(
        "lighthouses at {w}x{h}: draw median {:.1} ms, 1-in-100 {:.1} ms; update 1-in-100 {:.2} ms",
        pct(&draw, 0.5),
        pct(&draw, 0.99),
        pct(&cpu, 0.99)
    );
    Ok(())
}
