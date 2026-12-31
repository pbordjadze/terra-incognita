//! The party plan's players, played against the toy's own beach (`fiddlers::beach_for`, stepped as the headless
//! check steps it: 24 drawings a second, the taps of a drawing before its update), so their taps can answer what
//! the beach does: each player taps when they see the hush end (the ring closing on their crab), a reaction late,
//! and some now and then too soon. Prints the taps as the plan's events (JSON) and, on stderr, each seat's
//! visits as the toy will count them. Run by tools/toys/fiddlers/party_plan.py; by hand:
//!
//!     cd toys && cargo run --release -p fiddlers --example party -- [W H] [until] [seed]

use fiddlers::beach::{Said, QUIET};
use fiddlers::game::{self, Seats};

/// A player: their seat, when they sit down, their reaction (least, spread; seconds), how often they tap too
/// soon (at a hush this long), and how often they miss a hush altogether.
struct Player {
    seat: usize,
    from: f32,
    react: (f32, f32),
    early: (f32, f32),
    miss: f32,
    /// This hush's plan: tap at this hush length, or none.
    at: Option<f32>,
    burst: f32,
}

fn rng(s: &mut u32) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    (*s >> 8) as f32 / (1u32 << 24) as f32
}

fn main() {
    let args: Vec<f32> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let size = [
        *args.first().unwrap_or(&1032.0),
        *args.get(1).unwrap_or(&1376.0),
    ];
    let until = *args.get(2).unwrap_or(&41.0);
    let n = game::seat_count(size);
    let seats = Seats::facing(n, [size[0] as f64, size[1] as f64]);
    let mut b = fiddlers::beach_for(size, &seats, [true; 3]);
    let p = |seat, from, react, early, miss| Player {
        seat,
        from,
        react,
        early,
        miss,
        at: None,
        burst: -1.0,
    };
    // keen and quick; steady but often too soon; slow and dreamy; a fourth sitting down halfway
    let mut players = [
        p(0, 1.0, (0.18, 0.12), (0.06, 0.6), 0.05),
        p(2, 1.6, (0.2, 0.2), (0.3, 0.55), 0.15),
        p(4, 2.3, (0.4, 0.25), (0.15, 0.7), 0.35),
        p(3, 20.0, (0.12, 0.15), (0.1, 0.6), 0.1),
    ];
    let mut human = vec![false; n];
    let mut r = args.get(3).map_or(7, |&s| s as u32 | 1);
    let mut events = Vec::new();
    let mut visits = vec![0i32; n];
    let mut started = false;
    let fps = 24.0f32;
    for f in 0..(until * fps) as usize {
        let t = f as f32 / fps;
        // (a phone has four seats: a player whose seat it hasn't sits out)
        for pl in players.iter_mut().filter(|pl| t >= pl.from && pl.seat < n) {
            // a new burst: decide when this player will go after it
            if b.last_wave != pl.burst {
                pl.burst = b.last_wave;
                pl.at = if rng(&mut r) < pl.miss {
                    None
                } else if rng(&mut r) < pl.early.0 {
                    Some(pl.early.1 + 0.3 * rng(&mut r))
                } else {
                    Some(QUIET + pl.react.0 + pl.react.1 * rng(&mut r))
                };
            }
            let go = !started && pl.seat == 0 || pl.at.is_some_and(|a| b.hush() >= a);
            if !go {
                continue;
            }
            pl.at = None;
            if !started {
                // the first touch starts the low tide: the count begins, no seat played yet
                started = true;
                b.clear_visits();
                human.iter_mut().for_each(|h| *h = false);
                b.set_humans(&human);
            }
            human[pl.seat] = true;
            b.set_humans(&human);
            b.wave_seat(pl.seat);
            // the claw waves as the finger lifts, a tap's 0.08 s after it came down: down that much sooner
            events.push(format!(
                "{{\"t\": {:.4}, \"tap\": \"seat {}\", \"inert\": true}}",
                t - 0.084,
                pl.seat
            ));
        }
        b.step(1.0 / fps);
        for s in b.said.drain(..) {
            match s {
                Said::Visit { male } if started => {
                    if let Some(seat) = b.males[male].seat {
                        visits[seat] += 1;
                    }
                }
                Said::OutOfStep { male } if started => {
                    if let Some(seat) = b.males[male].seat {
                        visits[seat] = (visits[seat] - 1).max(0);
                    }
                }
                _ => {}
            }
        }
    }
    eprintln!(
        "seats' visits {visits:?}, the beach's best {}",
        b.beach_best().0
    );
    println!("[{}]", events.join(", "));
}
