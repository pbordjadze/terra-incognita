//! The herd without pictures, to tune it: every 5 s the jumps in that time, whether a crossing is on, and
//! how many stand on the far bank, swim, and are across. `cargo run --release -p crossing --example tune --
//! [seconds] [seed] [nofollow]`
use crossing::herd::{Event, Herd, State, FOLLOW};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let secs: f64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(180.0);
    let seed: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut h = Herd::new(seed);
    if a.iter().any(|s| s == "nofollow") {
        h.on[FOLLOW] = false;
    }
    let (mut jumps, mut takes) = (0, 0);
    let steps = (secs * 60.0) as usize;
    for k in 0..steps {
        h.run(1.0 / 60.0);
        for e in h.events.drain(..) {
            match e {
                Event::Jump { .. } => jumps += 1,
                Event::Take { .. } => takes += 1,
                _ => {}
            }
        }
        if (k + 1) % 300 == 0 {
            let n = |s: State| h.b.iter().filter(|b| b.state == s).count();
            println!(
                "{:5.0}s jumps {:3} crossing {} excite {:.2} plain {:3} swim {:3} across {:3} gone {:3} takes {}",
                h.t,
                jumps,
                h.crossing as u8,
                h.excite,
                n(State::Plain),
                n(State::Swim),
                n(State::Climb) + n(State::Away),
                n(State::Gone),
                takes
            );
            jumps = 0;
        }
    }
}
