//! The toy playing itself, without pictures: each round's length, its blows and how it ended, to tune
//! the self-play's pace. `cd toys && cargo run --release -p beigoma --example selfplay -- [seconds] [players]`
use beigoma::physics::Event;
use beigoma::table::{Cue, Table};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let secs: f64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(60.0);
    let players: usize = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(2);
    let size = if players > 2 {
        [1024.0, 1366.0]
    } else {
        [393.0, 852.0]
    };
    let mut t = Table::new(size, beigoma::SEED);
    let (mut blows, mut start) = (0, 0.0);
    let mut how = String::new();
    let mut k = 0;
    while t.clock < secs {
        t.update(1.0 / 60.0);
        for c in std::mem::take(&mut t.cues) {
            match c {
                Cue::Thrown(s) if start == 0.0 => {
                    start = t.clock;
                    how = format!("thrown by {s} at {:.1}", t.clock);
                }
                Cue::Canvas(Event::Clash { blow, .. }) if blow > 3e-3 => {
                    blows += 1;
                    if std::env::var("LOUD").is_ok() {
                        let tops: Vec<String> = t
                            .round
                            .canvas
                            .tops
                            .iter()
                            .map(|o| {
                                format!(
                                    "({:+.3},{:+.3}) v{:.2} w{:.0}",
                                    o.pos[0],
                                    o.pos[1],
                                    o.vel[0].hypot(o.vel[1]),
                                    o.spin
                                )
                            })
                            .collect();
                        println!("   {:.2} blow {blow:.4} {tops:?}", t.clock);
                    }
                }
                Cue::Canvas(Event::Over { i }) => how += &format!(", {i} over at {:.1}", t.clock),
                Cue::Canvas(Event::Fell { i }) => how += &format!(", {i} fell at {:.1}", t.clock),
                Cue::Won(w) => println!("  match won by {w:?} at {:.1}", t.clock),
                _ => {}
            }
        }
        if t.ended.is_some() && start > 0.0 {
            println!(
                "round {k}: {how}; {blows} hard blows; {:?}; scores {:?}\n  {:?}",
                t.round.outcome,
                t.scores(),
                t.round
                    .throws
                    .iter()
                    .map(|x| x.to_line())
                    .collect::<Vec<_>>()
            );
            k += 1;
            start = 0.0;
            blows = 0;
        }
    }
}
