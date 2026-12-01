//! How long the lava's step takes, worst and mean, over a few minutes of the toy's time on a phone-sized
//! screen (the CPU's share of a frame; the GPU's is the stencil draw and one full-screen pass at 24 Hz):
//! `cd toys && cargo run --release -p pahoehoe --example steps [seconds]`.
use pahoehoe::flow::Flow;
use std::time::Instant;

fn main() {
    let secs: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(300.0);
    let mut f = Flow::new(393.0, 852.0, 0x0B1A_C0A5);
    f.bud([196.0, 100.0], [0.0, 1.0], 1.0, false);
    let dt = 1.0 / 60.0;
    let (mut worst, mut sum, mut n) = (0.0f64, 0.0f64, 0u32);
    let mut most = 0;
    while f.t < secs {
        let t0 = Instant::now();
        f.step(dt);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        worst = worst.max(ms);
        sum += ms;
        n += 1;
        most = most.max(f.toes.len());
        f.events.clear();
        f.bake.clear();
    }
    println!(
        "{n} steps: mean {:.3} ms, worst {:.3} ms, most toes at once {most}",
        sum / n as f64,
        worst
    );
}
