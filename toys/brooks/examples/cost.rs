//! What a frame of clay costs on the CPU, without a GPU: the scene painted part by part (each part's time),
//! then 240 frames of the falls at twelve a second: the simulation (an update's), the painter's four steps
//! and the picture's half floats, each timed. `cd toys && cargo run --release -p brooks --example cost`
use brooks::canvas::{Canvas, NX, NY};
use brooks::painter::Studio;
use brooks::{board, falls::Falls};
use std::time::Instant;

fn main() {
    let mut c = Canvas::new();
    for part in 0..board::PARTS {
        let t = Instant::now();
        board::paint(&mut c, part);
        println!("part {part}: {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
    }
    let mut studio = Studio::new();
    std::mem::swap(&mut studio.canvas, &mut c);
    let mut f = Falls::new();
    let mut out = vec![0u16; NX * NY * 4];
    // the painter's four steps and the picture's half floats
    let mut steps: [Vec<f64>; 6] = Default::default();
    for k in 0..240 {
        let t = Instant::now();
        for _ in 0..5 {
            f.step(1.0 / 60.0);
            f.carry();
            f.heard.clear();
        }
        steps[0].push(t.elapsed().as_secs_f64() * 1e3 / 5.0);
        for s in 0..4u8 {
            let t = Instant::now();
            studio.step(s, &f, k);
            steps[s as usize + 1].push(t.elapsed().as_secs_f64() * 1e3);
        }
        f.pushes.clear();
        let t = Instant::now();
        studio.halves(&mut out, 0, NY);
        steps[5].push(t.elapsed().as_secs_f64() * 1e3);
    }
    println!("(a check that the halves are used: {})", out[k_index()]);
    for (name, mut v) in ["sim", "face", "pool", "back", "front", "halves"]
        .into_iter()
        .zip(steps)
    {
        v.sort_by(|a, b| a.total_cmp(b));
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        println!(
            "{name}: mean {mean:.2} ms, 99th {:.2} ms, worst {:.2} ms",
            v[237], v[239]
        );
    }
}

fn k_index() -> usize {
    std::hint::black_box(NX * 200 * 4 + 3)
}
