//! Fiddlers' beach without pictures: rounds of one low tide played by tapping bots in some seats (each a
//! steady tapper at its own period, or one that listens for the quiet and goes just after it), the beach's own
//! crabs in the rest; prints each seat's visits, the beach's own males' visits, how many waves the females
//! answered and how much of the waving came in bursts. To tune the game's rules and the bots' chances against
//! the beach.
//!
//!     cd toys && cargo run --release -p fiddlers --example round -- [rounds] [tablet|phone] [nobots|listeners] [off0 off1 off2]
//!
//! `off<i>` turns rule i off; `nobots` leaves every seat to the beach, `listeners` puts three listeners in
//! seats 0, 2 and 4, `party` the party plan's four (tools/toys/fiddlers/party_plan.py: 1.4, 1.6, 2.1 and
//! 1.45 s). The default: a finger hammering in seat 0, a listener in 1, a steady tapper in 2.
use fiddlers::beach::{Beach, Said, QUIET};
use fiddlers::game::{home, Seats};

/// A bot: its seat, its period (seconds; 0 for one that listens for the quiet instead).
type Bot = (usize, f32);

#[derive(Default)]
struct Count {
    visits: Vec<u32>,
    beach: u32,
    onsets: Vec<f32>,
    leads: u32,
    seat_leads: u32,
    /// The most visits one of the beach's own crabs had.
    best: u32,
}

fn bots(args: &[String]) -> Vec<Bot> {
    if args.iter().any(|a| a == "nobots") {
        vec![]
    } else if args.iter().any(|a| a == "party") {
        vec![(0, 1.4), (2, 1.6), (4, 2.1), (3, 1.45)]
    } else if args.iter().any(|a| a == "listeners") {
        vec![(0, 0.0), (2, 0.0), (4, 0.0)]
    } else {
        vec![(0, 0.9), (1, 0.0), (2, 1.7)]
    }
}

/// One low tide, the bots tapping.
fn round(mut b: Beach, bots: &[Bot], n: usize) -> Count {
    let mut human = vec![false; n];
    for &(s, _) in bots {
        human[s] = true;
    }
    b.set_humans(&human);
    let dt = 1.0 / 60.0;
    let mut next = [0.5f32; 6];
    let mut last_onset = -10.0f32;
    let mut c = Count {
        visits: vec![0; n],
        ..Count::default()
    };
    b.clear_visits();
    for _ in 0..(fiddlers::game::ROUND_S / dt as f64) as usize {
        b.step(dt);
        for &(s, period) in bots {
            let go = if period == 0.0 {
                b.t - last_onset >= QUIET + 0.12
            } else {
                b.t >= next[s]
            };
            if go && b.wave_seat(s) {
                next[s] = b.t + period;
            }
        }
        for said in b.said.drain(..) {
            match said {
                Said::Wave { lead, male, fidget } => {
                    if lead {
                        c.leads += 1;
                        c.seat_leads += u32::from(b.males[male].seat.is_some());
                    }
                    if !fidget {
                        last_onset = b.t;
                        c.onsets.push(b.t);
                    }
                }
                Said::Visit { male } => match b.males[male].seat {
                    Some(s) => c.visits[s] += 1,
                    None => c.beach += 1,
                },
                Said::Sealed { .. } | Said::OutOfStep { .. } => {}
            }
        }
    }
    c.best = b.beach_best().0;
    c
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rounds: usize = args.first().and_then(|a| a.parse().ok()).unwrap_or(5);
    let phone = args.iter().any(|a| a == "phone");
    let size = if phone {
        [390.0, 844.0]
    } else {
        [1032.0, 1376.0]
    };
    let n = if phone { 4 } else { 6 };
    let seats = Seats::facing(n, [size[0] as f64, size[1] as f64]);
    let homes: Vec<_> = seats.iter().map(|s| home(s, 0.0)).collect();
    let bots = bots(&args);
    let mut total = vec![0u32; n];
    let mut beach_total = 0;
    for r in 0..rounds {
        let mut b = Beach::new(size, &homes, if phone { 4 } else { 5 }, 11 + r as u32 * 7);
        for i in 0..3 {
            if args.iter().any(|a| a == &format!("off{i}")) {
                b.set(i, false);
            }
        }
        let c = round(b, &bots, n);
        let close = c.onsets.windows(2).filter(|w| w[1] - w[0] < 0.35).count();
        println!(
            "round {r}: seats {:?}, beach {} (best crab {}); {} waves heeded, {} answered ({} seats'), {:.0}% in bursts",
            c.visits,
            c.beach,
            c.best,
            c.onsets.len(),
            c.leads,
            c.seat_leads,
            100.0 * close as f32 / c.onsets.len().max(1) as f32
        );
        for s in 0..n {
            total[s] += c.visits[s];
        }
        beach_total += c.beach;
    }
    println!("all: seats {total:?}, beach {beach_total} (bots {bots:?})");
}
