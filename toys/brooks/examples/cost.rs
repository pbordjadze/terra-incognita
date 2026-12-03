//! What a frame of clay costs on the CPU, without a GPU: the scene painted part by part (each part's time),
//! then 240 frames of the falls at twelve a second, each frame's water, figures and the half floats the
//! upload makes, timed. `cd toys && cargo run --release -p brooks --example cost`
use brooks::canvas::{Canvas, NX, NY};
use brooks::{board, falls::Falls, figures, water::Water};
use std::time::Instant;

fn main() {
    let mut c = Canvas::new();
    for part in 0..board::PARTS {
        let t = Instant::now();
        board::paint(&mut c, part);
        println!("part {part}: {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
    }
    let mut w = Water::new();
    let mut f = Falls::new();
    let mut times = Vec::new();
    let mut parts = [0.0f64; 4];
    let mut halves = vec![0u16; NX * NY * 4];
    for k in 0..240 {
        for _ in 0..5 {
            f.step(1.0 / 60.0);
            f.carry();
            f.heard.clear();
        }
        let t = Instant::now();
        c.lift_figures(0.62);
        let a = t.elapsed().as_secs_f64() * 1e3;
        w.frame(&mut c, f.t, f.churn);
        let b = t.elapsed().as_secs_f64() * 1e3;
        c.tracking = true;
        figures::press_all(&mut c, &f, k);
        c.tracking = false;
        let d = t.elapsed().as_secs_f64() * 1e3;
        for (h, x) in halves.iter_mut().zip(c.cells.iter().flatten()) {
            *h = toy_kit::field::half(*x);
        }
        let e = t.elapsed().as_secs_f64() * 1e3;
        parts[0] += a;
        parts[1] += b - a;
        parts[2] += d - b;
        parts[3] += e - d;
        times.push(e);
    }
    let n = times.len() as f64;
    println!(
        "means: laying back {:.2}, water {:.2}, figures {:.2}, halves {:.2} ms",
        parts[0] / n,
        parts[1] / n,
        parts[2] / n,
        parts[3] / n
    );
    times.sort_by(|a, b| a.total_cmp(b));
    println!(
        "frame: median {:.2} ms, 95th {:.2} ms, worst {:.2} ms",
        times[120], times[228], times[239]
    );
}
