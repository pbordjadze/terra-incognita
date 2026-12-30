//! What the toy holds of the GPU once it is left: Terra lets a toy go when its card is put away, and
//! every toy together may keep 16 MB of the GPU after that, so Erebus should keep nothing. Opened at a
//! phone's size, warmed, played and drawn for a few seconds, then let go; the GPU's live bytes are
//! compared with before it opened, and what it held while open is printed. Run with
//! `cargo test -p erebus --release --test left -- --nocapture` (in `toys/`); it passes with a note where
//! there is no GPU.

use std::collections::HashMap;
use toy_kit::{Ctx, Gpu, MemoryAssets, Offscreen, Toy};

fn live_mb(g: &Gpu) -> f64 {
    let _ = g.device.poll(wgpu::PollType::wait_indefinitely());
    let c = g.device.get_internal_counters();
    (c.hal.buffer_memory.read() + c.hal.texture_memory.read()) as f64 / 1048576.0
}

#[test]
fn once_left_it_keeps_nothing_of_the_gpu() {
    let Ok(gpu) = toy_kit::check::gpu() else {
        eprintln!("no GPU here: what the toy keeps once left was not measured");
        return;
    };
    let (w, h) = (1179, 2556);
    let target = Offscreen::new(&gpu, w, h);
    let mut ctx = Ctx::new(
        gpu.clone(),
        Box::new(MemoryAssets(HashMap::new())),
        w,
        h,
        3.0,
    );
    let before = live_mb(&gpu);
    let mut toy = erebus::Erebus::new(&mut ctx).expect("the toy opens");
    while !toy.warm(&mut ctx) {}
    let mut t = 0.0;
    for _ in 0..12 {
        t += 1.0 / 30.0;
        toy.update(&mut ctx, t, 1.0 / 30.0);
        toy.draw(&mut ctx, &target.view);
    }
    let open = live_mb(&gpu);
    drop(toy);
    let left = live_mb(&gpu);
    println!("GPU: {before:.1} MB before, {open:.1} MB open, {left:.1} MB once left");
    assert!(
        left - before < 0.5,
        "the toy keeps {:.1} MB once left",
        left - before
    );
}
