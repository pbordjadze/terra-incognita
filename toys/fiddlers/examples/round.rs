//! Fiddlers' beach without pictures: rounds of one low tide played by tapping bots in some seats (each a
//! steady tapper at its own period, or one that listens for the quiet and goes just after it), the beach's own
//! crabs in the rest; prints each seat's visits, the beach's own males' visits, and how much of the waving
//! came in bursts. To tune the game's rules and the bots' chances against the beach.
//!
//!     cd toys && cargo run --release -p fiddlers --example round -- [rounds] [tablet|phone] [nobots|listeners] [off0 off1 off2]
//!
//! `off<i>` turns rule i off; `nobots` leaves every seat to the beach, `listeners` puts three listeners in
//! seats 0, 2 and 4.
use fiddlers::beach::{Beach, Said, QUIET};
use fiddlers::game::Seats;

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
    let seats = Seats::facing(n, size);
    let homes: Vec<_> = (0..n)
        .map(|i| (seats.seats[i].home, seats.inward(i)))
        .collect();
    // seat: (period, listens for the quiet)
    let bots: Vec<(usize, f32, bool)> = if args.iter().any(|a| a == "nobots") {
        vec![]
    } else if args.iter().any(|a| a == "listeners") {
        // three who each listen for the quiet
        vec![(0, 0.0, true), (2, 0.0, true), (4, 0.0, true)]
    } else {
        vec![(0, 0.9, false), (1, 0.0, true), (2, 1.7, false)]
    };
    let mut total = vec![0u32; n];
    let mut beach_total = 0;
    for r in 0..rounds {
        let mut b = Beach::new(size, &homes, if phone { 2 } else { 3 }, 11 + r as u32 * 7);
        for i in 0..3 {
            if args.iter().any(|a| a == &format!("off{i}")) {
                b.set(i, false);
            }
        }
        let mut human = vec![false; n];
        for &(s, _, _) in &bots {
            human[s] = true;
        }
        b.set_humans(&human);
        let dt = 1.0 / 60.0;
        let mut next = [0.5f32; 6];
        let mut last_onset = -10.0f32;
        let mut onsets = Vec::new();
        let mut visits = vec![0u32; n];
        let mut beach_visits = 0;
        for _ in 0..(60.0 / dt) as usize {
            b.step(dt);
            for &(s, period, listens) in &bots {
                let go = if listens {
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
                    Said::Wave { .. } => {
                        last_onset = b.t;
                        onsets.push(b.t);
                    }
                    Said::Visit { male } => match b.males[male].seat {
                        Some(s) => visits[s] += 1,
                        None => beach_visits += 1,
                    },
                    Said::Sealed { .. } => {}
                }
            }
        }
        let close = onsets.windows(2).filter(|w| w[1] - w[0] < 0.35).count();
        println!(
            "round {r}: seats {visits:?} (bots in 0, 1 listens, 2), beach {beach_visits}; {} waves, {:.0}% in bursts",
            onsets.len(),
            100.0 * close as f32 / onsets.len().max(1) as f32
        );
        for s in 0..n {
            total[s] += visits[s];
        }
        beach_total += beach_visits;
    }
    println!("all: seats {total:?}, beach {beach_total}");
}
