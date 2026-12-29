//! The veld without pictures: the veld's own player on both sides for many rounds under each setting of
//! the switches and the sky, printing how long a round takes, how far the winning ball wandered for the
//! distance it made (1 is a straight line), and how many wrestles and dances a round had. For checking
//! that a cloud makes a crossing about three times as long, and that each switch changes the game.
//!
//!     cd toys && cargo run --release -p dungbeetles --example measure [-- rounds]
use dungbeetles::beetle::Doing;
use dungbeetles::game::{dist, Game};

fn main() {
    let rounds: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(200);
    let cases: [(&str, [bool; 3], bool); 9] = [
        ("hands off, clear", [true, true, false], false),
        ("hands off, cloud", [true, true, false], true),
        ("clear sky, every rule", [true; 3], false),
        ("under cloud", [true; 3], true),
        ("clear, no stealing", [true, true, false], false),
        ("cloud, no stealing", [true, true, false], true),
        ("no Milky Way", [false, true, true], false),
        ("no dance", [true, false, true], false),
        ("no dance, no stealing", [true, false, false], false),
    ];
    for (name, on, cloudy) in cases {
        // (hands off: no one steers, as the beetles roll in the study)
        let alone = name.starts_with("hands off");
        let (mut time, mut wander, mut fights, mut dances, mut done) =
            (0.0, 0.0, 0usize, 0u32, 0usize);
        for r in 0..rounds {
            let mut g = Game::new([393.0, 852.0], 1 + r as u64 * 7919);
            g.on = on;
            g.next_cloud = 1e9;
            g.go();
            if alone {
                for b in g.beetles.iter_mut() {
                    b.human = true;
                    b.idle = -1e9;
                    // (let go for good, it rolls on by itself and never waits)
                    b.coast = 1e9;
                }
            }
            let start = [g.balls[0].p, g.balls[1].p];
            let mut path = [0.0f64; 2];
            let mut last = start;
            let dt = 1.0 / 60.0;
            let mut t = 0.0;
            let mut was = false;
            while t < 45.0 {
                if cloudy {
                    g.cloud.up = true;
                    g.cloud.at = g.middle();
                    g.cloud.half = [2000.0, 2000.0];
                    g.cloud.v = [1e-9, 0.0];
                }
                let won = g.step(dt);
                for i in 0..2 {
                    if let Some(k) = g.beetles[i].ball {
                        let p = g.balls[k].p;
                        if g.beetles[i].doing == Doing::Rolling {
                            path[i] += dist(last[i], p);
                        }
                        last[i] = p;
                    }
                }
                let now = g.wrestle.is_some();
                if now && !was {
                    fights += 1;
                }
                was = now;
                dances += g.heard.dance[0] + g.heard.dance[1];
                g.heard = Default::default();
                t += dt;
                if let Some(i) = won {
                    time += t;
                    let made = dist(start[i], last[i]).max(1.0);
                    wander += path[i] / made;
                    done += 1;
                    break;
                }
            }
        }
        let n = done.max(1) as f64;
        println!(
            "{name:24} rounds home {done:4}/{rounds}  mean {:5.1} s  wander {:4.2}  wrestles {:4.2}  dances {:4.1} a round",
            time / n,
            wander / n,
            fights as f64 / rounds as f64,
            dances as f64 / rounds as f64
        );
    }
}
