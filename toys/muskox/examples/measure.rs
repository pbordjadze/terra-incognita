//! The herd without pictures: each seed's first round played by the herd alone (no player), and with a
//! simple player who charges the nearest staring wolf in front of slot 0, printing how long the round took,
//! how it ended and what happened in it, to tune the pack's nerve and the herd's charges.
//!
//! `cd toys && cargo run --release -p muskox --example measure [-- seeds] [off-rule-index]`; `-- opening`
//! prints the toy's own opening (seed 7) event by event.
use muskox::herd::{ox_at, Kind, Phase, World};

fn play(seed: u64, player: bool, off: Option<usize>) -> (f64, Phase, [u32; 4]) {
    let mut w = World::new(seed);
    w.played[0] = player;
    if let Some(i) = off {
        w.on[i] = false;
    }
    let mut seen = 0u32;
    let mut n = [0u32; 4];
    for _ in 0..(240 * 60) {
        w.step(1.0 / 60.0);
        if player && w.oxen[0].home() {
            let at = ox_at(0, &w.oxen[0]);
            if let Some(p) = w.pack.close_in_front(at, w.oxen[0].face, 4.5) {
                w.charge(0, p);
            }
        }
        for e in &w.events {
            if e.id > seen {
                seen = e.id;
                match e.kind {
                    Kind::Balk => n[0] += 1,
                    Kind::Breach => n[1] += 1,
                    Kind::Charge => n[2] += 1,
                    Kind::Hit => n[3] += 1,
                    _ => {}
                }
            }
        }
        if matches!(w.phase, Phase::Won | Phase::Lost) {
            return (w.t, w.phase, n);
        }
    }
    (w.t, w.phase, n)
}

/// The opening the toy plays (seed 7), its events as they come, with no one touching it.
fn opening() {
    let seed = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let mut w = World::new(seed);
    w.played[0] = true;
    let mut seen = 0u32;
    for _ in 0..(90 * 60) {
        w.step(1.0 / 60.0);
        for e in &w.events {
            if e.id > seen {
                seen = e.id;
                println!(
                    "{:6.2} {:?} slot {} nerve {:.0}",
                    w.t, e.kind, e.slot, w.nerve
                );
            }
        }
    }
}

/// Seeds whose opening has no calf lost and the pack giving up between 18 and 30 s.
fn openings() {
    for seed in 1..200u64 {
        let mut w = World::new(seed);
        // as in the toy: slot 0 is the reader's, and its bull charges only when told
        w.played[0] = true;
        let mut seen = 0u32;
        let (mut breach, mut balks, mut won) = (0, 0, None);
        for _ in 0..(40 * 60) {
            w.step(1.0 / 60.0);
            for e in &w.events {
                if e.id > seen {
                    seen = e.id;
                    match e.kind {
                        Kind::Breach => breach += 1,
                        Kind::Balk => balks += 1,
                        Kind::Won => won = won.or(Some(w.t)),
                        _ => {}
                    }
                }
            }
        }
        if let Some(t) = won.filter(|t| (18.0..30.0).contains(t)) {
            if breach == 0 {
                println!("seed {seed}: won at {t:.1} s, {balks} balks");
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("openings") {
        return openings();
    }
    if args.get(1).map(String::as_str) == Some("opening") {
        return opening();
    }
    let seeds: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(12);
    let off = args.get(2).and_then(|s| s.parse().ok());
    for player in [false, true] {
        let mut tot = [0.0f64; 5];
        for seed in 1..=seeds {
            let (t, p, n) = play(seed, player, off);
            println!("player {player} seed {seed}: {t:.1} s {p:?} balks {} breaches {} charges {} hits {}", n[0], n[1], n[2], n[3]);
            tot[0] += t;
            for i in 0..4 {
                tot[i + 1] += n[i] as f64;
            }
        }
        let s = seeds as f64;
        println!("== player {player}: mean {:.1} s, balks {:.1}, breaches {:.2}, charges {:.1}, hits {:.1}", tot[0] / s, tot[1] / s, tot[2] / s, tot[3] / s, tot[4] / s);
    }
}
