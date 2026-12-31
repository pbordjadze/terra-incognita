//! The beach against ways of playing one seat, a low tide at a time, without the camera: the playtest's bots
//! (toy-kit `check_playtest_games.rs`) seen from inside, and a player who waits out the hush. Run with
//! `cargo test -p fiddlers --release --test strategies -- --nocapture` to see each one's visits against the
//! beach's best crab.

use fiddlers::beach::{Beach, Said, QUIET};
use fiddlers::game::{home, Seats, MARGIN, ROUND_S};

#[derive(Clone, Copy, Debug)]
enum Way {
    /// One tap to start, then nothing.
    Idle,
    /// Eight taps a second.
    Mash,
    /// A tap every 3.1 s: the playtest's holder, were its put-downs taps. In the toy they aren't (a claw
    /// waves on a tap's lift, and a finger held 3 s, or the swiper's stroke, is no tap: `lib.rs`), so this
    /// is the most a holder could do.
    Holder,
    /// A tap at random, 0.4 to 0.8 s apart.
    Tapper,
    /// A steady beat, 1.4 s a wave: a player who has found the beach's rhythm.
    Beat,
    /// Waits for the hush to be over (the ring closing on the crab), then taps, a reaction late.
    Timed,
}

fn rng(s: &mut u32) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    (*s >> 8) as f32 / (1u32 << 24) as f32
}

/// One low tide with `way` in seat 0 of four on a phone: seat 0's visits and the beach's best.
fn tide(way: Way, seed: u32) -> (u32, u32) {
    let size = [390.0, 844.0];
    let seats = Seats::facing(4, [size[0] as f64, size[1] as f64]);
    let homes: Vec<_> = seats.iter().map(|s| home(s, 0.0)).collect();
    let mut b = Beach::new(size, &homes, 4, seed);
    for _ in 0..180 {
        b.step(1.0 / 60.0);
    }
    b.said.clear();
    b.clear_visits();
    b.set_humans(&[true, false, false, false]);
    let me = b.seat_male(0).expect("seat 0's crab");
    let mut r = seed | 1;
    let (mut next, mut visits) = (0.0f32, 0u32);
    let mut reaction = 0.0f32;
    let dt = 1.0 / 60.0;
    let mut t = 0.0f32;
    while t < ROUND_S as f32 {
        let tap = match way {
            Way::Idle => t == 0.0,
            Way::Mash | Way::Holder | Way::Tapper | Way::Beat => t >= next,
            Way::Timed => {
                if b.hush() >= QUIET && reaction <= 0.0 {
                    reaction = 0.12 + 0.15 * rng(&mut r);
                }
                if reaction > 0.0 {
                    reaction -= dt;
                    reaction <= 0.0 && b.hush() >= QUIET
                } else {
                    false
                }
            }
        };
        if tap {
            next = t + match way {
                Way::Mash => 0.125,
                Way::Holder => 3.1,
                Way::Beat => 1.4 + 0.1 * (rng(&mut r) - 0.5),
                _ => 0.4 + 0.4 * rng(&mut r),
            };
            b.wave_seat(0);
        }
        b.step(dt);
        for s in b.said.drain(..) {
            match s {
                Said::Visit { male } if male == me => visits += 1,
                Said::OutOfStep { male } if male == me => visits = visits.saturating_sub(1),
                _ => {}
            }
        }
        t += dt;
    }
    (visits, b.beach_best().0)
}

fn wins(way: Way) -> (usize, usize) {
    let seeds = 1..=12u32;
    let n = seeds.clone().count();
    let won = seeds
        .map(|s| {
            let (mine, beach) = tide(way, s * 7919);
            println!("{way:?} seed {s}: {mine} visits, the beach's best {beach}");
            mine >= beach + MARGIN
        })
        .filter(|&w| w)
        .count();
    (won, n)
}

#[test]
fn dumb_ways_lose_and_waiting_wins() {
    for way in [Way::Idle, Way::Mash, Way::Holder, Way::Tapper] {
        let (w, n) = wins(way);
        assert!(w * 4 < n, "{way:?} won {w} of {n}");
    }
    let (w, n) = wins(Way::Beat);
    println!("a steady beat won {w} of {n}");
    let (w, n) = wins(Way::Timed);
    assert!(w * 3 >= n * 2, "waiting out the hush won only {w} of {n}");
}
