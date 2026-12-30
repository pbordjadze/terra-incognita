//! The pour measured without pictures: for each spout height and tip, a glass poured steadily for a few
//! seconds and left to settle, and what it ends with (tea, head, spill, the score the sprig goes by).
//! For tuning the pour's numbers (`src/pour.rs`).
//!
//!     cd toys && cargo run --release -p mintea --example measure [-- <seconds poured>]
use mintea::tea::{Hand, Phase, Tea};

fn main() {
    let secs: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(3.0);
    println!("height  tip   tea ml  head mm  spilled  score   (poured {secs} s)");
    for h in [6.0, 14.0, 22.0, 30.0, 38.0, 46.0, 54.0, 60.0] {
        for tip in [0.4, 0.6, 0.8, 1.0] {
            let mut t = Tea::new(5);
            t.claim();
            let hand = Hand { tip, height: h };
            for _ in 0..(secs * 60.0) as usize {
                t.step(1.0 / 60.0, Some(hand));
            }
            while !matches!(t.phase, Phase::Wait(_)) {
                t.step(1.0 / 60.0, None);
            }
            let m = t.marks[0].clone().unwrap_or_default();
            let g = m.glass(0);
            println!(
                "{h:6.0} {tip:4.1} {:8.1} {:8.1} {:8.1} {:6.1}",
                m.tea,
                g.head() * 10.0,
                m.spilled,
                m.score()
            );
        }
    }
}
