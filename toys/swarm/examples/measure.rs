//! The swarm's choice without pictures, to tune its numbers: many rounds for each setting of the switches,
//! how long each took to lift off and how often it split; then rounds with a bot "player" tapping for one
//! site (`taps` a second) against the bees, and two bots against each other.
//!
//!     cd toys && cargo run --release -p swarm --example measure [-- rounds taps]

use swarm::hive::{Event, Hive, Swarm};

fn round(seed: u64, on: [bool; 3], bots: &[(usize, f64)]) -> (f64, Option<usize>, u32) {
    let mut h = Hive::new(seed);
    h.on = on;
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut splits = 0;
    let mut next = vec![0.0; bots.len()];
    while t < 900.0 {
        for (k, &(site, rate)) in bots.iter().enumerate() {
            if rate > 0.0 && t >= next[k] {
                next[k] = t + 1.0 / rate;
                // a bot head-butts a rival dancer when there is one, else dances
                let rival = h.dancers().find(|d| d.1 != site).map(|d| d.0);
                match rival {
                    Some(i) if on[0] && k % 2 == 0 => {
                        h.stop(i, site);
                    }
                    _ => h.finger_dance(site),
                }
            }
        }
        h.run(dt);
        t += dt;
        for e in h.events.drain(..) {
            if let Event::Liftoff { site } = e {
                match site {
                    Some(s) => return (t, Some(s), splits),
                    None => splits += 1,
                }
            }
        }
        if let Swarm::Flying { site: None, .. } = h.swarm {}
    }
    (t, None, splits)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(40);
    let taps: f64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(3.0);
    let settings = [
        ("all on", [true, true, true]),
        ("no stop signals", [false, true, true]),
        ("dances never shorter", [true, false, true]),
        ("consensus, not quorum", [true, true, false]),
    ];
    let cases: Vec<(&str, Vec<(usize, f64)>)> = vec![
        ("bees alone", vec![]),
        ("one player", vec![(0, taps)]),
        ("two players", vec![(0, taps), (2, taps)]),
        ("three players", vec![(0, taps), (1, taps), (2, taps)]),
    ];
    for (name, on) in settings {
        for (case, bots) in &cases {
            let mut ts = Vec::new();
            let mut wins = [0u32; 5];
            let mut splits = 0;
            for seed in 1..=n {
                let (t, s, sp) = round(seed, on, bots);
                ts.push(t);
                wins[s.unwrap_or(4)] += 1;
                splits += sp;
            }
            ts.sort_by(|a, b| a.total_cmp(b));
            println!(
                "{name:24} {case:14} median {:5.1}s  10% {:5.1}  90% {:5.1}  wins {:?}  splits {}",
                ts[ts.len() / 2],
                ts[ts.len() / 10],
                ts[ts.len() * 9 / 10],
                wins,
                splits
            );
        }
    }
}
