//! The two pilots fought headless, to tune the fight: how long each round lasts and who wins, at a phone's
//! size, every switch on unless named. `cd toys && cargo run --release -p kites --example duel -- [seconds]
//! [glass|fresh|wind ...switched off]`
use kites::pilot::Pilot;
use kites::sky::{Event, Sky, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let secs: f64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(120.0);
    let w = World {
        across: 390.0,
        deep: 844.0,
    };
    let mut s = Sky::new(w);
    for (i, name) in ["glass", "fresh", "wind"].iter().enumerate() {
        if args.iter().any(|a| a == name) {
            s.on[i] = false;
        }
    }
    let mut p = [Pilot::new(1), Pilot::new(2)];
    let dt = 1.0 / 60.0;
    let (mut t, mut start, mut crossed) = (0.0, 0.0, 0.0);
    let mut again: [Option<f64>; 2] = [None; 2];
    while t < secs {
        for i in 0..2 {
            let a = p[i].aim(&s, i, t);
            if s.k[i].free.is_none() {
                s.k[i].want = a;
            }
        }
        s.run(dt, true);
        s.trail(dt);
        if s.crossed() {
            crossed += dt;
            if std::env::var("SLIP").is_ok() && ((t * 60.0) as i64) % 15 == 0 {
                println!(
                    "{t:6.2} slip {:6.0} {:6.0}  wear {:.2} {:.2}",
                    s.k[0].line.slip,
                    s.k[1].line.slip,
                    s.k[0].line.here(),
                    s.k[1].line.here()
                );
            }
        }
        for e in s.events.drain(..) {
            if let Event::Cut(i) = e {
                println!(
                    "{t:6.1}s  seat {i} cut after {:4.1}s (crossed {crossed:4.1}s)",
                    t - start
                );
                again[i] = Some(t + 2.6);
            }
        }
        for i in 0..2 {
            if again[i].is_some_and(|a| t >= a) {
                again[i] = None;
                s.relaunch_one(i);
                start = t;
                crossed = 0.0;
            }
        }
        t += dt;
    }
}
