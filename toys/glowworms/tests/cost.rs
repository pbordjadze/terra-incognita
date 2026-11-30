//! What a frame of the simulation and the projector costs on the CPU at its busiest: midges in the air,
//! disturbances spreading, the water ringing (`cargo test --release -p glowworms --test cost -- --nocapture`).
use glowworms::cave::Camera;
use glowworms::colony::Colony;
use glowworms::projector::{Frame, Projector};
use glowworms::water::Water;

#[test]
fn a_busy_frame_is_cheap() {
    let mut p = Projector::new(7);
    let mut c = Colony::new(&p.places(), 9);
    let mut w = Water::default();
    let mut f = Frame::default();
    let cam = Camera::new([0.0, 0.8, 2.0], 0.0, 0.36, 0.0, 1179.0, 2556.0);
    let mut worst = 0.0f64;
    let mut sum = 0.0;
    let mut sim = 0.0;
    for i in 0..600 {
        let t = i as f32 / 60.0;
        if i % 3 == 0 {
            let x = (i % 7) as f32 * 0.5 - 1.5;
            c.hatch([x, 0.05, 3.0 + (i % 11) as f32 * 0.6], [0.0, 0.6, 0.0]);
        }
        if i % 90 == 0 {
            c.disturb([0.0, 3.0, 5.0], 1.0, t);
            w.strike([0.0, 4.0], 1.0, t);
        }
        let s = std::time::Instant::now();
        c.step(1.0 / 60.0, t);
        w.step(t);
        sim += s.elapsed().as_secs_f64() * 1000.0;
        p.frame(&c, &cam, &w, t, &mut f);
        let ms = s.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(ms);
        sum += ms;
    }
    println!(
        "frame: mean {:.2} ms (the colony {:.2}), worst {:.2} ms, {} spots, {} midges",
        sum / 600.0,
        sim / 600.0,
        worst,
        f.spots.len(),
        c.midges.len()
    );
}
