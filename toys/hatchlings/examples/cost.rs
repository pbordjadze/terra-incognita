//! What a drawing costs on the CPU: the beach run for a minute at 60 steps a second (the update's cost,
//! the worst and the mean), and every twelfth of a second its strokes laid as `draw` lays them (their
//! count and time). The GPU's share is not measured here (Linux renders on the CPU).
//!
//!     cd toys && cargo run --release -p hatchlings --example cost [seconds]
use hatchlings::beach::{Beach, Camera, Surf};
use hatchlings::brush::Stroke;
use hatchlings::figures::{self, Light};
use hatchlings::hatch::Hatchery;
use hatchlings::scene::{self, Pen, Rows};
use std::time::Instant;

fn main() {
    let secs: f64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(60.0);
    let (w, h, ppp) = (1179.0, 2556.0, 3.0f32);
    let cam = Camera::new(0.0, w, h);
    let rows = Rows::new(&cam, ppp);
    let beach = Beach::new();
    let mut surf = Surf::new(7);
    let mut hy = Hatchery::new(3);
    let mut strokes: Vec<Stroke> = Vec::with_capacity(hatchlings::brush::MOST);
    let mut order = Vec::new();
    let (mut step_worst, mut step_sum, mut steps) = (0.0f64, 0.0f64, 0usize);
    let (mut lay_worst, mut lay_sum, mut lays, mut most) = (0.0f64, 0.0f64, 0usize, 0usize);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    while t < secs {
        if hy.quiet() {
            hy.nest([0.1, 1.0]);
        }
        let a = Instant::now();
        surf.step(t);
        hy.step(&beach, &surf, t, dt as f32);
        hy.events.clear();
        let e = a.elapsed().as_secs_f64() * 1e3;
        step_worst = step_worst.max(e);
        step_sum += e;
        steps += 1;
        if steps % 5 == 0 {
            let a = Instant::now();
            let (moon, r) = scene::moon_at(&cam);
            let mut pen = Pen {
                strokes: &mut strokes,
                d: steps as f32,
                ppp,
            };
            scene::sky(&mut pen, &cam, moon, r);
            scene::stars(&mut pen, &cam);
            scene::crescent(&mut pen, moon, r);
            scene::sea(&mut pen, &cam, &rows, moon);
            scene::bores(&mut pen, &cam, &surf, t);
            figures::sand(&mut pen, &cam, &rows, &surf, t, &Light::default());
            figures::nests(&mut pen, &cam, &hy);
            figures::tracks(&mut pen, &cam, &hy);
            figures::hatchlings(&mut pen, &cam, &hy, &[], &mut order);
            figures::creepers(&mut pen, &cam, true);
            let e = a.elapsed().as_secs_f64() * 1e3;
            lay_worst = lay_worst.max(e);
            lay_sum += e;
            lays += 1;
            most = most.max(strokes.len());
            strokes.clear();
        }
        t += dt;
    }
    println!(
        "update: mean {:.3} ms, worst {:.3} ms ({steps} steps)",
        step_sum / steps as f64,
        step_worst
    );
    println!(
        "strokes laid: mean {:.3} ms, worst {:.3} ms, most {most} of {} ({lays} drawings)",
        lay_sum / lays as f64,
        lay_worst,
        hatchlings::brush::MOST
    );
}
