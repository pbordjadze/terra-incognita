//! Prints the taps the handless player (`player.rs`) makes on a go, as a plan's events, and how the go
//! ended: for writing a gesture plan that wins.
//!
//!     cd toys && cargo run --release -p falaj --example solve -- <level> <seed> [skip seconds]
//!
//! `skip` is how far the go has run before the plan's first frame (the toy runs 1.5 s ahead as it opens).
use falaj::{level, player, sim};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let lv: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let seed: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let skip: f64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1.5);
    let mut w = sim::Water::new(level::plan(lv, seed));
    let dt = 0.05;
    let mut t = 0.0;
    while t + 1e-9 < skip {
        w.run(dt);
        t += dt;
    }
    w.events.clear();
    let mut taps = Vec::new();
    while w.phase == sim::Phase::Running {
        player::greedy(&mut w);
        // (a second tap in the same step goes a little later: one finger at a time)
        let mut k = 0.0;
        for e in &w.events {
            if let sim::Event::Opened(i) | sim::Event::Shut(i) = e {
                taps.push(format!(
                    "{{\"t\": {:.2}, \"tap\": \"garden-{i}\"}}",
                    t - skip + k
                ));
                k += 0.2;
            }
        }
        w.events.clear();
        w.run(dt);
        t += dt;
    }
    println!("[{}]", taps.join(", "));
    println!("ended {:?} at {:.1} s of the plan", w.phase, t - skip);
}
