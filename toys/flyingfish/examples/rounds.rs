//! The chase without pictures: the pilot plays rounds and each one's length, time, relaunches and end are
//! printed, to tune the game's numbers.
//! `cd toys && cargo run --release -p flyingfish --example rounds -- [rounds] [seed]`
use flyingfish::game::{Event, Game, State};
use flyingfish::pilot::Pilot;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rounds: usize = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
    let seed: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut g = Game::new(seed);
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
