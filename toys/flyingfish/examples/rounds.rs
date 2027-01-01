//! The chase without pictures: the pilot plays rounds and each one's length, time, relaunches and end are
//! printed, to tune the game's numbers.
//! `cd toys && cargo run --release -p flyingfish --example rounds -- [rounds] [seed]`, or `-- script 0:0.9,2.1:0.6`
//! for one round played by those holds (start:seconds), its events timed.
use flyingfish::game::{Event, Game, State};
use flyingfish::pilot::Pilot;

/// `script 0:0.9,2.1:0.6,...`: one round played by holds (start:seconds from the round's start), its
/// events printed with their times, to time a plan's touches.
fn script(holds: &str) {
    let holds: Vec<(f64, f64)> = holds
        .split(',')
        .filter_map(|h| {
            let (a, b) = h.split_once(':')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .collect();
    let mut g = Game::new(7);
    g.reset();
    let dt = 1.0 / 60.0;
    let t0 = g.t;
    while g.t - t0 < 30.0 && g.over.is_none_or(|o| o < 0.1) {
        let t = g.t - t0;
        let held = holds.iter().any(|&(a, d)| t >= a && t < a + d);
        g.step(dt, held);
        for e in g.events.drain(..) {
            println!(
                "{:6.2} s  {e:?}  (h {:.2} m, v {:.1} m/s, gap {:.1} m)",
                g.t - t0,
                g.fish.y - g.sea.height(g.fish.x, g.t),
                g.fish.vx,
                g.fish.x - g.mahi.x
            );
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("script") {
        script(a.get(2).map(String::as_str).unwrap_or(""));
        return;
    }
    let rounds: usize = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
    let seed: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut g = Game::new(seed);
    g.counts = true;
    let mut p = Pilot::new(seed);
    let dt = 1.0 / 60.0;
    let (mut sum_d, mut sum_t) = (0.0, 0.0);
    for r in 0..rounds {
        g.reset();
        let t0 = g.t;
        let (mut agains, mut crests, mut splashes, mut folds, mut top) = (0, 0, 0, 0, 0.0f64);
        while g.over.is_none() && g.t - t0 < 300.0 {
            let held = p.held(&g, dt);
            g.step(dt, held);
            if g.fish.state == State::Glide {
                top = top.max(g.above());
            }
            for e in g.events.drain(..) {
                match e {
                    Event::Again { crest, .. } => {
                        agains += 1;
                        crests += crest as u32;
                    }
                    Event::Splash { .. } | Event::Tired => splashes += 1,
                    Event::Fold => folds += 1,
                    _ => {}
                }
            }
        }
        let d = g.distance();
        let t = g.t - t0;
        sum_d += d;
        sum_t += t;
        println!(
            "round {r:2}: {d:6.0} m in {t:5.1} s, {agains} again ({crests} on crests), {splashes} in, {folds} stoops, top {top:.1} m, {:?}",
            g.fish.state
        );
    }
    println!(
        "mean {:.0} m, {:.1} s; best {:.0}",
        sum_d / rounds as f64,
        sum_t / rounds as f64,
        g.best
    );
}
