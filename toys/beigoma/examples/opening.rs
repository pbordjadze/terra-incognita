//! Chooses the toy's opening (its seed and how long it has been playing before the first frame) so the
//! film a reader first sees has a top knocked over the rim in its first seconds: plays the toy by itself
//! from many seeds, without pictures, and prints for each the knockouts (the blow and the top going over),
//! when, and which way it went.
//! `cd toys && cargo run --release -p beigoma --example opening -- [seeds] [seconds] [players]`
use beigoma::physics::Event;
use beigoma::table::{Cue, Table};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seeds: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(200);
    let secs: f64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(16.0);
    let players: usize = args.get(3).and_then(|a| a.parse().ok()).unwrap_or(2);
    let size = if players > 2 {
        [1024.0, 1366.0]
    } else {
        [393.0, 852.0]
    };
    for k in 0..seeds {
        let seed = 0x1917_0630 + k;
        let mut t = Table::new(size, seed);
        let mut last_blow = (0.0, 0.0);
        let mut landed = Vec::new();
        let mut outs = Vec::new();
        while t.clock < secs {
            t.update(1.0 / 60.0);
            for c in std::mem::take(&mut t.cues) {
                match c {
                    Cue::Canvas(Event::Landed { .. }) if landed.len() < players => {
                        landed.push(t.clock)
                    }
                    Cue::Canvas(Event::Clash { blow, .. }) if blow > 1.5e-3 => {
                        last_blow = (t.clock, blow)
                    }
                    Cue::Canvas(Event::Over { i }) => {
                        let top = &t.round.canvas.tops[i];
                        let fresh = t.clock - last_blow.0 < 0.4;
                        outs.push(format!(
                            "{:.2}{} dir({:+.2},{:+.2}) blow{:.4}",
                            t.clock,
                            if fresh { "!" } else { "" },
                            top.vel[0],
                            top.vel[1],
                            last_blow.1
                        ));
                    }
                    _ => {}
                }
            }
        }
        let landed: Vec<String> = landed.iter().map(|l| format!("{l:.2}")).collect();
        println!("{seed:#x} landed {landed:?} overs {outs:?}");
    }
}
