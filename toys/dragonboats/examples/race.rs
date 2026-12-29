//! The race without pictures: both crews' finishing times for a few crews' steadiness, to see what the
//! timing rules are worth.
//!
//! `cargo run --release -p dragonboats --example race -- [red's spread s] [green's spread s] [races]`
//! (each spread the crew's catches round the beat, 0.028 a steady village crew).

use dragonboats::race::{Phase, Race};

fn main() {
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let spread = [
        a.first().copied().unwrap_or(0.028),
        a.get(1).copied().unwrap_or(0.028),
    ];
    let races = a.get(2).copied().unwrap_or(5.0) as usize;
    for seed in 0..races as u64 {
        let mut r = Race::new(seed + 1);
        r.spread = spread;
        let mut t = 0.0;
        let dt = 0.004;
        let mut start = 0.0;
        while t < 300.0 {
            t += dt;
            r.step(t, dt);
            r.events.clear();
            if let Phase::Race { since } = r.phase {
                start = since;
            }
            if r.boats.iter().any(|b| b.finished.is_some()) {
                break;
            }
        }
        let f: Vec<String> = r
            .boats
            .iter()
            .map(|b| match b.finished {
                Some(f) => format!("first, {:.2} s", f - start),
                None => format!("{:.1} m behind", 200.0 - b.x),
            })
            .collect();
        println!("race {seed}: red {}  green {}", f[0], f[1]);
    }
}
