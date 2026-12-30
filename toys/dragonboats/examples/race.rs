//! The race without pictures: how far behind the green boat's home crew the red boat finishes (or how far
//! ahead), for each way the room might paddle the red boat, to see that trying always beats doing nothing.
//!
//! `cargo run --release -p dragonboats --example race -- [phones in the red boat] [races]`
//!
//! Each line is one way of paddling: the phones idle, pulling wildly (a stroke at random, two or three a
//! beat), raggedly (one a beat, a fifth of a second off), well (a twentieth off); and alone, the reader not
//! drumming, or drumming steadily.

use dragonboats::race::{Phase, Race, Rng, RACE_M};

#[derive(Clone, Copy, Debug)]
enum Way {
    Idle,
    Wild,
    Ragged,
    Well,
    NoDrum,
    Drum,
}

/// Red's lead over green at red's or green's finish (m; below 0 behind) and red's time (s).
fn race(way: Way, phones: usize, seed: u64) -> (f64, f64) {
    let mut r = Race::new(seed);
    let mut rng = Rng::new(seed + 99);
    let alone = matches!(way, Way::NoDrum | Way::Drum);
    if alone {
        r.hand = Some(0);
    } else {
        for k in 0..phones {
            r.boats[0].benches[k].human = Some(k as u8 + 1);
        }
    }
    let dt = 0.004;
    let mut t = 0.0;
    let mut start = 0.0;
    let mut next_tap = 4.0;
    let mut due: Vec<(f64, usize, i64, f64)> = Vec::new();
    let mut seen = 0;
    let mut wild_at = 4.0;
    while t < 200.0 {
        t += dt;
        // the phones hear each beat and pull to it
        let d = &r.boats[0].drum;
        if d.n as usize != seen && matches!(r.phase, Phase::Race { .. }) {
            seen = d.n as usize;
            let beat = d.last;
            for k in 0..phones {
                let off = match way {
                    Way::Ragged => rng.n() * 0.2,
                    Way::Well => rng.n() * 0.05,
                    _ => continue,
                };
                due.push((beat + off.max(-0.2), k, d.n as i64 - 1, off));
            }
        }
        if matches!(way, Way::Wild) && t > wild_at && matches!(r.phase, Phase::Race { .. }) {
            wild_at = t + 0.25 + 0.2 * rng.f();
            for k in 0..phones {
                let (n, bt) = r.boats[0].drum.nearest(t);
                r.pull(0, k, n as i64, t - bt, 1.0, t);
            }
        }
        due.retain(|&(at, k, n, off)| {
            if t >= at {
                r.pull(0, k, n, off, 1.0, t);
                false
            } else {
                true
            }
        });
        if matches!(way, Way::Drum) && t >= next_tap {
            r.tap(0, t);
            next_tap += 60.0 / 76.0;
        }
        r.step(t, dt);
        r.events.clear();
        if let Phase::Race { since } = r.phase {
            start = since;
        }
        if r.boats.iter().any(|b| b.finished.is_some()) {
            break;
        }
    }
    let lead = r.boats[0].x - r.boats[1].x;
    (lead, t - start)
}

fn main() {
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let phones = a.first().copied().unwrap_or(1.0).clamp(1.0, 10.0) as usize;
    let races = a.get(1).copied().unwrap_or(5.0).max(1.0) as u64;
    println!("{RACE_M} m; red against green's home crew; {phones} phone(s) in red");
    for way in [
        Way::Idle,
        Way::Wild,
        Way::Ragged,
        Way::Well,
        Way::NoDrum,
        Way::Drum,
    ] {
        let mut sum = 0.0;
        let mut time = 0.0;
        for seed in 1..=races {
            let (lead, t) = race(way, phones, seed);
            sum += lead;
            time += t;
        }
        println!(
            "{way:?}: red {:+.1} m at the line, {:.1} s",
            sum / races as f64,
            time / races as f64
        );
    }
}
