//! The crater without pictures, to tune it: every second, how much sulfur is molten and set, how far down
//! the flows reach, how much burns, the gas and the flames.
//! `cd toys && cargo run --release -p ijen --example stats -- [seconds]`
use ijen::crater::{self, Crater, NX, NY};

fn main() {
    let secs: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    let mut c = Crater::new();
    if std::env::var("SPIN").is_ok() {
        c.spin_up(20.0);
        let pm = c.plume.iter().cloned().fold(0.0, f32::max);
        let cm = c.crust.iter().cloned().fold(0.0, f32::max);
        let ps: f32 = c.plume.iter().sum();
        println!("after the opening: plume max {pm:.2} sum {ps:.1}, crust max {cm:.2}");
    }
    let t0 = std::time::Instant::now();
    for s in 0..secs {
        // a phone's frames: sixty a second, half a step each
        for _ in 0..60 {
            c.advance(crater::STEP * 0.5);
        }
        let molten: f32 = c.liquid.iter().sum();
        let set: f32 = c.crust.iter().sum();
        let most = c.crust.iter().cloned().fold(0.0, f32::max);
        let crusted = c.crust.iter().filter(|&&x| x > 0.3).count();
        let mut reach = 0;
        let mut hot = 0;
        for j in 0..NY {
            for i in 0..NX {
                let k = crater::idx(i, j);
                if c.liquid[k] > 0.03 {
                    reach = reach.max(j);
                    if c.temp[k] > crater::BURNS {
                        hot += 1;
                    }
                }
            }
        }
        println!(
            "{:>3}s molten {:7.2} set {:7.2} (most {:5.2}, {:4} cells) reach row {:3}/{} burning cells {:4} burning {:6.2} gas {:7.1} licks {:4} into the lake {:5.2}",
            s + 1, molten, set, most, crusted, reach, NY, hot, c.burning, c.gas, c.licks.len(),
            c.bleed.iter().sum::<f32>()
        );
    }
    println!(
        "{:.3} ms a frame",
        t0.elapsed().as_secs_f64() * 1000.0 / (secs * 60) as f64
    );
}
