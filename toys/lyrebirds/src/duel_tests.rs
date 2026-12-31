//! Whole matches played by bots, headless (no GPU): `cargo test -p lyrebirds duel_tests -- --nocapture`
//! prints the table. The thumbs are the kit playtest's (`toy-kit check_playtest_games.rs`), on this toy's own
//! layout of an upright phone's half (393 x 426 points), plus a sensible player:
//! - **idle**: starts the match (a finger in his half) and then does nothing;
//! - **mash**: hammers one card eight times a second (harsher than the kit's mash, which taps the half's
//!   middle, where there is no card);
//! - **sensible**: reads the song, presses each call after a person's pause (0.35 to 0.8 s), misremembering a
//!   call of a song of n about once in 200 / n, and adds a call he may;
//! - **flail**: the kit's beginner, gestures of every kind at random places in his half;
//! - **novice**: a first-timer who has found the cards but not the song: a card at random, about one a second;
//! - **toy**: no finger at all: the toy's own side (a young bird in a match).

use crate::calls::{Mode, CALLS};
use crate::duel::{Call, Duel};
use crate::scene::Lay;
use crate::song::Rng;
use toy_kit::rounds::{Event, Outcome, Stage};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bot {
    Toy,
    Idle,
    Mash,
    Sensible,
    Flail,
    Novice,
}

const LAY: Lay = Lay {
    across: 393.0,
    deep: 426.0,
};
const DT: f64 = 1.0 / 60.0;

struct Thumb {
    bot: Bot,
    seat: usize,
    next: f64,
    /// The contest as he last saw it on his turn (turn, pos, len): a change starts his pause again.
    saw: Option<(usize, usize, usize)>,
}

fn range(rng: &mut Rng, a: f64, b: f64) -> f64 {
    a + (b - a) * rng.unit()
}

/// The card under a point in the half: its middle, or anywhere (the kit's 12 % to 88 % of the half).
fn card_at(rng: &mut Rng, middle: bool) -> Option<usize> {
    let q = if middle {
        [LAY.across * 0.5, LAY.deep * 0.5]
    } else {
        [
            LAY.across * range(rng, 0.12, 0.88) as f32,
            LAY.deep * range(rng, 0.12, 0.88) as f32,
        ]
    };
    LAY.button_at(q)
}

impl Thumb {
    /// What this thumb does at `t`: a finger down in his half, on a card or not.
    fn act(&mut self, d: &Duel, rng: &mut Rng, t: f64) -> Option<Option<usize>> {
        match self.bot {
            Bot::Toy => None,
            // a finger in his half once a match, then nothing
            Bot::Idle => (d.played[self.seat].is_none() && t >= self.next).then(|| {
                self.next = t + 1.0;
                None
            }),
            Bot::Novice => (d.game.playing() && t >= self.next).then(|| {
                self.next = t + range(rng, 0.6, 1.3);
                Some(rng.below(CALLS))
            }),
            Bot::Mash => (t >= self.next).then(|| {
                self.next = t + 0.125;
                Some(1)
            }),
            Bot::Flail => (t >= self.next).then(|| {
                // the kit's flail: mash, tapper, holder or swiper, one gesture at a time
                let (card, gap) = match rng.below(4) {
                    0 => (card_at(rng, true), 0.125),
                    1 => (card_at(rng, false), range(rng, 0.38, 0.78)),
                    2 => (card_at(rng, true), 3.1),
                    _ => (card_at(rng, false), range(rng, 1.05, 1.4)),
                };
                self.next = t + gap;
                card
            }),
            Bot::Sensible => self.sensible(d, rng, t),
        }
    }

    fn sensible(&mut self, d: &Duel, rng: &mut Rng, t: f64) -> Option<Option<usize>> {
        let c = &d.contest;
        if !d.game.playing() || c.end.is_some() || c.turn != self.seat {
            self.saw = None;
            return None;
        }
        let now = (c.turn, c.pos, c.len());
        if self.saw != Some(now) {
            self.saw = Some(now);
            self.next = t + range(rng, 0.35, 0.8);
        }
        if t < self.next {
            return None;
        }
        self.saw = None;
        let song = c.song();
        Some(Some(if c.pos < song.len() {
            let right = song[c.pos] as usize;
            if rng.unit() < 0.005 * song.len() as f64 {
                (right + 1 + rng.below(CALLS - 1)) % CALLS
            } else {
                right
            }
        } else {
            let mut k = rng.below(CALLS);
            if c.folded() == Some(k) {
                k = (k + 1) % CALLS;
            }
            k
        }))
    }
}

#[derive(Debug, Default)]
struct Bout {
    won: [usize; 2],
    rounds: usize,
    lengths: Vec<f64>,
}

impl Bout {
    fn median(&self) -> f64 {
        let mut l = self.lengths.clone();
        l.sort_by(f64::total_cmp);
        l.get(l.len() / 2).copied().unwrap_or(0.0)
    }
    fn longest(&self) -> f64 {
        self.lengths.iter().copied().fold(0.0, f64::max)
    }
    fn add(&mut self, o: Bout) {
        self.won[0] += o.won[0];
        self.won[1] += o.won[1];
        self.rounds += o.rounds;
        self.lengths.extend(o.lengths);
    }
}

/// Bots `bots` (bottom, top) play for `seconds` from a fresh duel: the rounds each seat won.
fn bout(bots: [Bot; 2], seed: u64, seconds: f64) -> Bout {
    let mut d = Duel::seeded(seed);
    let mut rng = Rng::new(seed ^ 0xA5A5);
    let mut thumbs: Vec<Thumb> = (0..2)
        .map(|s| Thumb {
            bot: bots[s],
            seat: s,
            next: 0.5 + 0.1 * s as f64,
            saw: None,
        })
        .collect();
    // the match is started by a finger in a half someone plays (the bottom, unless it is the toy's)
    let starter = if bots[0] == Bot::Toy { 1 } else { 0 };
    let mut out: Vec<Call> = Vec::new();
    let mut b = Bout::default();
    let (mut t, mut start_tap, mut go) = (0.0, 0.3, 0.0);
    while t < seconds {
        d.game.update(t);
        let mut evs = d.events();
        out.clear();
        let _ = d.play(t, DT, Mode::Recital, &mut out);
        evs.extend(d.events());
        for ev in evs {
            match ev {
                Event::Go => go = t,
                Event::Point(Outcome::Seat(w)) => {
                    b.won[w] += 1;
                    b.rounds += 1;
                    b.lengths.push(t - go);
                }
                Event::Point(_) => {
                    b.rounds += 1;
                    b.lengths.push(t - go);
                }
                _ => {}
            }
        }
        let waiting = matches!(d.game.stage(), Stage::Ready | Stage::Won { .. });
        if waiting && t >= start_tap {
            let _ = d.touch(starter, t, None);
            start_tap = t + 1.5;
        }
        for th in thumbs.iter_mut() {
            if let Some(card) = th.act(&d, &mut rng, t) {
                let _ = d.touch(th.seat, t, card);
            }
        }
        t += DT;
    }
    b
}

/// Many seeds of one pairing, summed.
fn many(bots: [Bot; 2], seeds: u64) -> Bout {
    let mut all = Bout::default();
    for seed in 1..=seeds {
        all.add(bout(bots, seed, 240.0));
    }
    println!(
        "{:>9} v {:<9} rounds {:4} won {:4} - {:<4} median round {:5.1} s, longest {:5.1} s",
        format!("{:?}", bots[0]).to_lowercase(),
        format!("{:?}", bots[1]).to_lowercase(),
        all.rounds,
        all.won[0],
        all.won[1],
        all.median(),
        all.longest()
    );
    all
}

fn share(b: &Bout, s: usize) -> f64 {
    b.won[s] as f64 / b.rounds.max(1) as f64
}

/// Both orders of a pairing: the rounds the first bot won, of all.
fn both(a: Bot, z: Bot, seeds: u64) -> (usize, usize) {
    let x = many([a, z], seeds);
    let y = many([z, a], seeds);
    (x.won[0] + y.won[1], x.rounds + y.rounds)
}

/// Every round ends, with a winner, long before a minute.
fn ends(b: &Bout) {
    assert!(b.rounds > 0);
    assert_eq!(b.won[0] + b.won[1], b.rounds, "a round with no winner");
    assert!(b.longest() < 60.0, "a round of {:.0} s", b.longest());
}

#[test]
fn bots_play_whole_matches() {
    use Bot::*;
    let seeds = 24;
    // the sensible player beats every dumb thumb, from either half
    for dumb in [Idle, Mash, Flail, Novice] {
        let (w, n) = both(Sensible, dumb, seeds);
        let s = w as f64 / n as f64;
        println!("  sensible beats {dumb:?}: {w} of {n} ({:.0} %)", 100.0 * s);
        assert!(s > 0.85, "sensible v {dumb:?} {s:.2}");
    }
    // against the toy's side: a careful player wins most rounds, a first-timer some, a dumb thumb almost none
    let sv = both(Sensible, Toy, seeds);
    let fv = both(Flail, Toy, seeds);
    let nv = both(Novice, Toy, seeds);
    let mv = both(Mash, Toy, seeds);
    let iv = both(Idle, Toy, seeds);
    for (name, (w, n)) in [
        ("sensible", sv),
        ("flail", fv),
        ("novice", nv),
        ("mash", mv),
        ("idle", iv),
    ] {
        println!(
            "  {name} v toy: {w} of {n} ({:.0} %)",
            100.0 * w as f64 / n as f64
        );
    }
    let r = |(w, n): (usize, usize)| w as f64 / n as f64;
    assert!(r(sv) > 0.6, "sensible v toy {:.2}", r(sv));
    assert!(
        r(nv) > 0.1,
        "a first-timer never beats the toy: {:.2}",
        r(nv)
    );
    assert!(
        r(fv) > 0.02,
        "a flailing thumb never beats the toy: {:.2}",
        r(fv)
    );
    assert!(r(mv) < r(nv), "mash beats the toy more than a first-timer");
    assert!(r(iv) < 0.02, "an idle thumb wins: {:.2}", r(iv));
    // an idle thumb never beats a flailing one
    let (iw, n) = both(Idle, Flail, seeds);
    println!("  idle beats flail: {iw} of {n}");
    assert!(iw * 2 < n, "idle {iw} of {n} v flail");
    // bottom and top even: the same thumb in both halves
    for bot in [Sensible, Flail, Novice, Mash, Idle] {
        let b = many([bot, bot], seeds);
        ends(&b);
        let n = b.rounds as f64;
        let off = (b.won[0] as f64 - n / 2.0).abs();
        assert!(
            off <= 3.0 * (n / 4.0).sqrt() + 1.0,
            "{bot:?} in both halves: {:?}",
            b.won
        );
        let _ = share(&b, 0);
    }
    // every pairing's rounds end with a winner, before a minute
    for pair in [
        [Sensible, Toy],
        [Flail, Toy],
        [Sensible, Flail],
        [Idle, Flail],
    ] {
        ends(&many(pair, 4));
    }
}
