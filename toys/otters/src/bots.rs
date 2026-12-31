//! Bots playing whole matches on the duel (`duel.rs`), no GPU: `cargo test -p otters --release bots --
//! --nocapture` prints the table. Each bot plays one half as a thumb would:
//!
//! - **idle**: its finger starts the match, then nothing.
//! - **mash**: a tap eight times a second.
//! - **sensible**: a knock every half second or so (the paws all the way up), quick bites, and a reach
//!   across when the other has just opened a shell and its own is far from open.
//! - **flail**: a beginner trying things: bursts of mashing, taps at random gaps, holds, swipes.
//! - **toy**: no finger at all (the toy's own side).
//!
//! It asserts what a fair, readable duel needs: the sensible player beats mash, idle and flail; idle never
//! beats flail; the bottom and top halves are even with the same bot in both; a flailing first-timer beats
//! the toy's side sometimes; rounds end with a winner, and before their cap.

use crate::duel::Duel;
use crate::game::{Doing, Mode};
use toy_kit::rounds::{Event, Outcome, Stage};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bot {
    Idle,
    Mash,
    Sensible,
    Flail,
    /// A knock every half second whatever it is at, never a reach: the demo's thumb.
    Steady,
    Toy,
}

/// One thumb's state.
struct Thumb {
    bot: Bot,
    next: f64,
    /// A flailer's current habit and until when.
    habit: u32,
    until: f64,
    rng: u32,
}

impl Thumb {
    fn new(bot: Bot, seed: u32) -> Thumb {
        Thumb {
            bot,
            next: 0.0,
            habit: 0,
            until: 0.0,
            rng: seed.wrapping_mul(2_654_435_761) | 1,
        }
    }
    fn rand(&mut self) -> f64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f64 / (1u32 << 24) as f64
    }
}

const DT: f64 = 1.0 / 60.0;

#[derive(Default, Debug)]
struct Tally {
    won: [u32; 2],
    draws: u32,
    rounds: u32,
    lengths: Vec<f64>,
}

/// What thumb `i` does at `t`: (taps, swipes).
fn act(d: &Duel, th: &mut Thumb, i: usize, t: f64) -> (bool, bool) {
    if t < th.next {
        return (false, false);
    }
    let me = &d.game.otters[i];
    let them = &d.game.otters[1 - i];
    match th.bot {
        Bot::Idle | Bot::Toy => (false, false),
        Bot::Mash => {
            th.next = t + 0.125;
            (true, false)
        }
        Bot::Steady => {
            th.next = t + 0.5;
            (true, false)
        }
        Bot::Sensible => {
            let theirs_open = matches!(them.doing, Doing::Eating { bites, .. } if bites < 2);
            if theirs_open && me.opened() < 0.4 && me.reach.is_none() && th.rand() < 0.5 {
                th.next = t + 0.9;
                return (false, true);
            }
            let eating = matches!(me.doing, Doing::Eating { .. });
            th.next = t + if eating {
                0.16 + 0.08 * th.rand()
            } else {
                0.5 + 0.12 * th.rand()
            };
            (true, false)
        }
        Bot::Flail => {
            if t >= th.until {
                th.habit = (th.rand() * 4.0) as u32;
                th.until = t + 1.0 + 3.0 * th.rand();
            }
            match th.habit {
                // mashing
                0 => {
                    th.next = t + 0.075 + 0.05 * th.rand();
                    (true, false)
                }
                // taps at random gaps
                1 => {
                    th.next = t + 0.3 + 0.5 * th.rand();
                    (true, false)
                }
                // a hold: one tap, then a long wait
                2 => {
                    th.next = t + 2.0 + 1.5 * th.rand();
                    (true, false)
                }
                // swipes, half of them toward the middle (each one a finger down first)
                _ => {
                    th.next = t + 0.6 + 0.6 * th.rand();
                    (true, th.rand() < 0.5)
                }
            }
        }
    }
}

/// A run of matches, `secs` long, the bots in the bottom and top halves.
fn bout(bots: [Bot; 2], seed: u32, secs: f64) -> Tally {
    let mut d = Duel::new(seed.wrapping_mul(7919) ^ 0x5eed);
    let mut th = [
        Thumb::new(bots[0], seed),
        Thumb::new(bots[1], seed ^ 0xabcd),
    ];
    let mut tally = Tally::default();
    let mut ev = Vec::new();
    let mut t = 0.0;
    let mut start = 0.4 + 0.3 * th[0].rand();
    while t < secs {
        // the match waiting: the first seat's finger starts it (the toy's side has none)
        let waiting = match d.m.stage() {
            Stage::Ready => true,
            Stage::Won { for_s, .. } => for_s > d.m.rules().won_pause,
            _ => false,
        };
        if waiting && t >= start {
            let s = if bots[0] == Bot::Toy { 1 } else { 0 };
            d.down(s, t, false);
            start = t + 1.5;
        }
        if d.mode() == Mode::Play {
            for i in 0..2 {
                let (tap, swipe) = act(&d, &mut th[i], i, t);
                if tap {
                    d.down(i, t, false);
                }
                if swipe {
                    d.swipe(i, t);
                }
            }
        }
        let round_t = d.m.round_time();
        d.step(t, DT, &mut ev);
        d.game.events.clear();
        for e in ev.drain(..) {
            if let Event::Point(o) = e {
                tally.rounds += 1;
                tally.lengths.push(round_t);
                match o {
                    Outcome::Seat(i) => tally.won[i] += 1,
                    _ => tally.draws += 1,
                }
            }
        }
        t += DT;
    }
    tally
}

/// The same pairing over many seeds, summed.
fn many(bots: [Bot; 2], seeds: u32) -> Tally {
    let mut all = Tally::default();
    for s in 1..=seeds {
        let b = bout(bots, s, 240.0);
        all.won[0] += b.won[0];
        all.won[1] += b.won[1];
        all.draws += b.draws;
        all.rounds += b.rounds;
        all.lengths.extend(b.lengths);
    }
    let longest = all.lengths.iter().cloned().fold(0.0, f64::max);
    let mut l = all.lengths.clone();
    l.sort_by(f64::total_cmp);
    let median = l.get(l.len() / 2).copied().unwrap_or(0.0);
    println!(
        "{:>9?} v {:<9?} rounds {:4} won {:4} - {:<4} draws {:3}  median round {median:4.1}s longest {longest:4.1}s",
        bots[0], bots[1], all.rounds, all.won[0], all.won[1], all.draws
    );
    all
}

fn share(t: &Tally, i: usize) -> f64 {
    t.won[i] as f64 / t.rounds.max(1) as f64
}

const SEEDS: u32 = 24;

#[test]
fn bots_sensible_beats_the_dumb_thumbs() {
    for dumb in [Bot::Mash, Bot::Idle, Bot::Flail] {
        for flip in [false, true] {
            let bots = if flip {
                [dumb, Bot::Sensible]
            } else {
                [Bot::Sensible, dumb]
            };
            let t = many(bots, SEEDS);
            let s = share(&t, usize::from(flip));
            assert!(s > 0.85, "sensible v {dumb:?} (flip {flip}): {s:.2}");
        }
    }
}

#[test]
fn bots_the_toys_side_is_beatable_and_doesnt_play_itself() {
    let sensible = many([Bot::Sensible, Bot::Toy], SEEDS);
    assert!(
        share(&sensible, 0) > 0.9,
        "sensible v toy {:?}",
        sensible.won
    );
    let flail = many([Bot::Flail, Bot::Toy], SEEDS);
    let f = share(&flail, 0);
    assert!(f > 0.1, "a first-timer never beats the toy's side: {f:.2}");
    let idle = many([Bot::Idle, Bot::Toy], SEEDS);
    assert!(share(&idle, 0) < 0.05, "idle v toy {:?}", idle.won);
    let mash = many([Bot::Mash, Bot::Toy], SEEDS);
    assert!(share(&mash, 0) < 0.2, "mash v toy {:?}", mash.won);
    // and the top half the same as the bottom
    let top = many([Bot::Toy, Bot::Sensible], SEEDS);
    assert!(share(&top, 1) > 0.9, "toy v sensible {:?}", top.won);
}

#[test]
fn bots_idle_never_beats_flail() {
    let t = many([Bot::Idle, Bot::Flail], SEEDS);
    assert!(t.won[0] == 0, "idle v flail {:?}", t.won);
}

#[test]
fn bots_bottom_and_top_are_even() {
    for b in [Bot::Mash, Bot::Sensible, Bot::Flail] {
        let t = many([b, b], SEEDS * 2);
        let n = (t.won[0] + t.won[1]).max(1) as f64;
        let a = t.won[0] as f64 / n;
        // within three standard errors of a half
        let noise = 3.0 * (0.25 / n).sqrt();
        assert!(
            (a - 0.5).abs() < noise.max(0.06),
            "{b:?} v {b:?}: {:?}",
            t.won
        );
    }
}

#[test]
fn bots_rounds_end_with_a_winner() {
    for bots in [
        [Bot::Sensible, Bot::Sensible],
        [Bot::Flail, Bot::Flail],
        [Bot::Mash, Bot::Mash],
        [Bot::Sensible, Bot::Toy],
    ] {
        let t = many(bots, SEEDS);
        let cap = crate::game::ROUND_S + crate::game::SLACK_S + 0.5;
        let longest = t.lengths.iter().cloned().fold(0.0, f64::max);
        assert!(longest < cap, "{bots:?}: a round of {longest:.1}s");
        assert!(
            t.draws * 10 < t.rounds,
            "{bots:?}: {} draws of {}",
            t.draws,
            t.rounds
        );
    }
}

#[test]
#[ignore]
fn bots_bias_probe() {
    many([Bot::Steady, Bot::Toy], 60);
    many([Bot::Sensible, Bot::Sensible], 300);
    many([Bot::Flail, Bot::Flail], 300);
}

/// When win.json's match ends (its near half knocking twice a second from 6 s, the tide off).
#[test]
#[ignore]
fn bots_win_plan_probe() {
    let mut d = Duel::new(crate::SEED);
    for _ in 0..150 {
        d.game.step(DT);
    }
    d.game.set(crate::game::TIDE, false);
    d.game.set(crate::game::STEAL, false);
    let mut ev = Vec::new();
    let mut t = 0.0;
    let mut next = 6.0;
    let mut started = false;
    while t < 130.0 {
        if !started && t >= 2.4 {
            d.down(0, t, false);
            started = true;
        }
        if t >= next {
            d.down(0, t, false);
            next += 0.5;
        }
        d.step(t, DT, &mut ev);
        d.game.events.clear();
        for e in ev.drain(..) {
            if matches!(e, Event::Point(_) | Event::Won(_)) {
                println!("{t:6.2} {e:?}");
            }
        }
        t += DT;
    }
}
