//! The chant without pictures: how the fire goes for some people keeping arcs, each tapping their own
//! counts a little early or late (a gaussian of `sloppy` seconds), printed every five seconds, and when
//! (if) it reached the top.
//!
//!     cd toys && cargo run --release -p kecak --example measure -- [sloppy] [seat,seat,...]
//!
//! e.g. `-- 0.035 0,1,5` (three people, one of each voice), `-- 0.03 0` (one alone), `-- 0 ""` (nobody).

use kecak::chant::{Chant, PULSES};
use kecak::game::PASSAGE;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let sloppy: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.035);
    let seats: Vec<usize> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![0, 1, 5]);
    let mut c = Chant::new();
    let dt = 1.0 / 60.0;
    let mut rng = 0x2545_F491_4F6C_DD1Du64;
    let mut gauss = || {
        let mut s = 0.0;
        for _ in 0..12 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            s += (rng >> 11) as f64 / (1u64 << 53) as f64;
        }
        s - 6.0
    };
    // each person's next tap: (seat, time)
    let mut due: Vec<(usize, f64)> = Vec::new();
    let mut t = 0.0;
    let mut next_print = 0.0;
    let mut reached = None;
    while t < PASSAGE {
        let rate = Chant::rate(t);
        // schedule each person's taps for the pulses of the next step
        let next = c.pos + rate * dt;
        for n in (c.pos.floor() as i64 + 1)..=(next.floor() as i64) {
            for &s in &seats {
                if c.calls_on(s, n) {
                    let at = t + (n as f64 - c.pos) / rate + gauss() * sloppy;
                    due.push((s, at));
                }
            }
        }
        due.sort_by(|a, b| a.1.total_cmp(&b.1));
        while let Some(&(s, at)) = due.first() {
            if at > t + dt {
                break;
            }
            due.remove(0);
            c.tap(s, (at - t).max(0.0), rate);
        }
        c.run(dt, t, true);
        c.calls.clear();
        t += dt;
        if t >= next_print {
            println!("{t:5.1} s  fire {:.2}  people {}", c.fire, c.people());
            next_print += 5.0;
        }
        if c.topped && reached.is_none() {
            reached = Some(t);
            break;
        }
    }
    match reached {
        Some(t) => println!("the top at {t:.1} s ({} pulses a cycle)", PULSES),
        None => println!("no top: {:.2} at the end", c.fire),
    }
}
