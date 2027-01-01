//! Rounds without pictures, to tune the canvas: many rounds of random fair throws, how long each lasted,
//! how many blows were struck and how they ended.
//! `cd toys && cargo run --release -p beigoma --example rounds -- [rounds] [players]`
use beigoma::game::{unit, Outcome, Round, Throw};
use beigoma::physics::{Event, Kind, Physics, State};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(40);
    let players: usize = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(2);
    // a third argument: one round's number, its events printed
    let only: Option<u64> = args.get(3).and_then(|a| a.parse().ok());
    let (mut long, mut blows, mut over, mut fell, mut missed, mut draws) = (0.0, 0, 0, 0, 0, 0);
    for k in 0..n {
        if only.is_some_and(|o| o != k) {
            continue;
        }
        let mut r = Round::new(players, k, Physics::default());
        for s in 0..players {
            let u = |j: u64| unit(k * 17 + s as u64, j);
            r.throw(Throw {
                seat: s,
                kind: Kind::all()[(u(0) * 3.0) as usize % 3],
                wind: (2.0 + 4.0 * u(1)) * if u(2) < 0.5 { 1.0 } else { -1.0 },
                aim: u(3) * 0.6 - 0.3,
                strength: 0.3 + 0.3 * u(4),
                at: 0.0,
            });
        }
        let mut evs = 0;
        while r.outcome.is_none() && r.t() < 60.0 {
            r.step();
            let events: Vec<Event> = std::mem::take(&mut r.canvas.events);
            for e in events {
                if only.is_some() {
                    let tops: Vec<String> = r
                        .canvas
                        .tops
                        .iter()
                        .map(|t| {
                            format!(
                                "({:+.3},{:+.3}) v{:.2} w{:.0} lean{:.2}",
                                t.pos[0],
                                t.pos[1],
                                t.vel[0].hypot(t.vel[1]),
                                t.spin,
                                t.tilt[0].hypot(t.tilt[1]) + t.nut
                            )
                        })
                        .collect();
                    println!("{:.2} {e:?} {tops:?}", r.t());
                }
                match e {
                    Event::Clash { blow, .. } if blow > 2e-4 => evs += 1,
                    Event::Over { .. } => over += 1,
                    Event::Fell { .. } => fell += 1,
                    Event::Missed { .. } => missed += 1,
                    _ => {}
                }
            }
        }
        blows += evs;
        long += r.t();
        if r.outcome == Some(Outcome::Drawn) {
            draws += 1;
        }
        let states: Vec<State> = r.canvas.tops.iter().map(|t| t.state).collect();
        println!(
            "round {k}: {:.1} s, {evs} blows, {:?}, {:?}",
            r.t(),
            r.outcome,
            states
        );
    }
    println!(
        "mean {:.1} s, {:.1} blows; over the rim {over}, fell {fell}, missed {missed}, drawn {draws}",
        long / n as f64,
        blows as f64 / n as f64
    );
}
