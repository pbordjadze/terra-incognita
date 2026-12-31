//! The playtest's bots (Dec 29) found mashing paid best. A leap now spends the fish (a miss sends it back
//! to its lie for its wind, and frightens the swallows near the flop), so an aimed thumb must beat a
//! mashing one and random taps by far.
use super::*;

#[derive(Clone, Copy)]
enum Thumb {
    /// eight taps a second, in the middle of the lake's sky
    Mash,
    /// a tap now and then anywhere over the water
    Random,
    /// waits for a swallow it can meet, and taps a little off where it will be, as a finger does
    Aimed,
}

/// One round's score, as the toy counts it (a streak of three or more scores double).
fn round(seed: u64, thumb: Thumb) -> u32 {
    let mut h = Hunt::new(seed);
    h.reset();
    let mut r = Rng::new(seed ^ 77);
    let dt = 1.0 / 60.0;
    let mut score = 0;
    let mut tap = 0.0;
    let steps = (ROUND / dt) as usize;
    for i in 0..steps {
        h.hard = i as f64 / steps as f64;
        tap -= dt;
        if tap <= 0.0 {
            match thumb {
                Thumb::Mash => {
                    h.leap([0.1 * r.signed(), 0.5], true);
                    tap = 0.125;
                }
                Thumb::Random => {
                    h.leap([r.signed() * h.half, 0.2 + 0.8 * r.unit()], true);
                    tap = 0.3 + 0.6 * r.unit();
                }
                Thumb::Aimed => {
                    if let Some(q) = h.intercept().filter(|_| h.ready()) {
                        h.leap([q[0] + 0.2 * r.signed(), q[1] + 0.15 * r.signed()], true);
                        tap = 0.25;
                    }
                }
            }
        }
        h.run(dt);
        for e in &h.events {
            if let Event::Catch { streak, .. } = e {
                score += 1 + u32::from(*streak >= 3);
            }
        }
        h.events.clear();
    }
    score
}

fn median(thumb: Thumb) -> u32 {
    let mut v: Vec<u32> = (1..=9).map(|s| round(s, thumb)).collect();
    v.sort_unstable();
    v[4]
}

#[test]
fn aimed_play_beats_mashing() {
    let (aimed, mash, random) = (
        median(Thumb::Aimed),
        median(Thumb::Mash),
        median(Thumb::Random),
    );
    eprintln!("median round: aimed {aimed}, mash {mash}, random {random}");
    assert!(aimed >= 2 * mash, "aimed {aimed} against mashing {mash}");
    assert!(
        aimed > 2 * random,
        "aimed {aimed} against random taps {random}"
    );
}
