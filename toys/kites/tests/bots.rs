//! Bots play whole matches on the game headless (no GPU), over many seeds, and the duel must hold up:
//! a sensible thumb (down the whole time, keeping its line moving across the other) beats a mashing one,
//! an idle one, a flailing one and the toy's own side; an idle thumb never beats a flailing one; the top
//! seat and the bottom do as well as each other; and rounds end with a winner, before their cap.
//!
//! `cd toys && cargo test --release -p kites --test bots -- --nocapture` prints the table.
//!
//! The thumbs are the kit's playtest's (toy-kit `check_playtest_games.rs`): idle (a finger starts the
//! match, in its own half, and then does nothing), mash (taps in the half's middle eight times a second),
//! flail (taps, holds and strokes at random), and the toy's side (a half nobody touches).

use kites::game::Game;
use kites::sky::ROUND_MAX;
use toy_kit::rounds::{Event, Outcome, Stage};
use toy_kit::{Phase, PointerEvent};

const SCREEN: [f64; 2] = [393.0, 852.0];
const DT: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Thumb {
    Idle,
    Mash,
    Flail,
    Sensible,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

/// A finger down: from, to (seat-local), down at, lifting at.
struct Down {
    id: u64,
    from: [f64; 2],
    to: [f64; 2],
    t0: f64,
    t1: f64,
}

struct Player {
    thumb: Thumb,
    seat: usize,
    down: Option<Down>,
    next: f64,
    ids: u64,
    /// the sensible thumb's own rhythm: its sweep's period, its saw's period, its phase
    rhythm: [f64; 3],
}

impl Player {
    fn place(&self, g: &Game, rng: &mut Rng, middle: bool) -> [f64; 2] {
        let [a, d] = g.seats.seat(self.seat).size();
        if middle {
            [a * 0.5, d * 0.5]
        } else {
            [a * rng.range(0.12, 0.88), d * rng.range(0.12, 0.88)]
        }
    }

    fn gesture(&mut self, g: &Game, rng: &mut Rng, t: f64) -> Option<Down> {
        let kind = match self.thumb {
            Thumb::Flail => [0, 1, 2, 3][(rng.next() * 4.0) as usize % 4],
            Thumb::Mash => 0,
            Thumb::Idle => return None,
            Thumb::Sensible => 4,
        };
        self.ids += 1;
        let id = 1000 * (self.seat as u64 + 1) + self.ids % 1000;
        let (from, to, len, gap) = match kind {
            // mash
            0 => {
                let p = self.place(g, rng, true);
                (p, p, 0.05, 0.075)
            }
            // tapper
            1 => {
                let p = self.place(g, rng, false);
                (p, p, 0.08, rng.range(0.3, 0.7))
            }
            // holder
            2 => {
                let p = self.place(g, rng, true);
                (p, p, 3.0, 0.1)
            }
            // swiper
            3 => {
                let (a, b) = (self.place(g, rng, false), self.place(g, rng, false));
                (a, b, 1.0, rng.range(0.05, 0.4))
            }
            // sensible: down for good
            _ => ([0.0; 2], [0.0; 2], 1e9, 0.0),
        };
        self.next = t + len + gap;
        Some(Down {
            id,
            from,
            to,
            t0: t,
            t1: t + len,
        })
    }

    /// Where this thumb's finger is (seat-local) at `t`.
    fn at(&self, g: &Game, d: &Down, t: f64) -> [f64; 2] {
        if self.thumb == Thumb::Sensible {
            // its kite out over the middle, across and back over the other's line, sawing in and out along
            // the depth the whole time
            let [a, deep] = g.seats.seat(self.seat).size();
            let [sweep, saw, ph] = self.rhythm;
            let s = (((t - d.t0) / sweep + ph) % 2.0 - 1.0).abs();
            let x = a * (0.15 + 0.7 * s);
            let y = deep * (0.78 + 0.16 * ((t - d.t0) * std::f64::consts::TAU / saw).sin());
            return [x, y];
        }
        let k = ((t - d.t0) / (d.t1 - d.t0).max(1e-3)).clamp(0.0, 1.0);
        [
            d.from[0] + (d.to[0] - d.from[0]) * k,
            d.from[1] + (d.to[1] - d.from[1]) * k,
        ]
    }
}

#[derive(Default, Debug)]
struct Bout {
    won: [usize; 2],
    draws: usize,
    matches: [usize; 2],
    lengths: Vec<f64>,
}

fn finger(g: &mut Game, seat: usize, id: u64, phase: Phase, local: [f64; 2], t: f64) {
    let p = g.seats.seat(seat).to_screen(local);
    g.pointer(PointerEvent {
        id,
        phase,
        x: p[0],
        y: p[1],
        t,
    });
}

/// One bout: a thumb in each seat (None: the toy's side), `seconds` long. The match is started by a tap in
/// `starter`'s half, as a person's is.
fn bout(thumbs: [Option<Thumb>; 2], starter: usize, seed: u64, seconds: f64) -> Bout {
    let mut g = Game::new(SCREEN);
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut players: Vec<Player> = (0..2)
        .filter_map(|i| {
            thumbs[i].map(|thumb| Player {
                thumb,
                seat: i,
                down: None,
                next: 0.5 + 0.1 * i as f64,
                ids: 0,
                rhythm: [
                    3.0 + rng.next() * 2.5,
                    0.7 + rng.next() * 0.5,
                    rng.next() * 2.0,
                ],
            })
        })
        .collect();
    let mut b = Bout::default();
    let (mut t, mut start_tap, mut go) = (0.0, 0.3, 0.0);
    while t < seconds {
        t += DT;
        g.update(t, DT);
        for h in std::mem::take(&mut g.happened) {
            if std::env::var_os("KITES_DEBUG").is_some() {
                if let kites::game::Happened::Cut(i) = h {
                    let k = &g.sky.k;
                    eprintln!(
                        "{t:6.1} cut {i} after {:4.1}s  want {:?} {:?}  worst {:.2} {:.2}  p {:?} {:?}",
                        t - go,
                        k[0].want.is_some(),
                        k[1].want.is_some(),
                        k[0].line.worst(),
                        k[1].line.worst(),
                        players.iter().map(|p| p.down.is_some()).collect::<Vec<_>>(),
                        g.played
                    );
                }
            }
            if let kites::game::Happened::Match(e) = h {
                match e {
                    Event::Go => go = t,
                    Event::Point(o) => {
                        b.lengths.push(t - go);
                        match o {
                            Outcome::Seat(i) => b.won[i] += 1,
                            _ => b.draws += 1,
                        }
                    }
                    Event::Won(Outcome::Seat(i)) => b.matches[i] += 1,
                    _ => {}
                }
            }
        }
        let waiting = matches!(g.m.stage(), Stage::Ready | Stage::Won { .. });
        if waiting && t >= start_tap {
            let [a, d] = g.seats.seat(starter).size();
            finger(&mut g, starter, 999, Phase::Down, [a * 0.5, d * 0.5], t);
            finger(&mut g, starter, 999, Phase::Up, [a * 0.5, d * 0.5], t + DT);
            start_tap = t + 1.5;
        }
        for p in players.iter_mut() {
            if let Some(d) = &p.down {
                let at = p.at(&g, d, t);
                if t >= d.t1 {
                    finger(&mut g, p.seat, d.id, Phase::Up, at, t);
                    p.down = None;
                } else if d.from != d.to || p.thumb == Thumb::Sensible {
                    finger(&mut g, p.seat, d.id, Phase::Move, at, t);
                }
            } else if t >= p.next {
                if let Some(d) = p.gesture(&g, &mut rng, t) {
                    let at = p.at(&g, &d, t);
                    finger(&mut g, p.seat, d.id, Phase::Down, at, t);
                    p.down = Some(d);
                }
            }
        }
    }
    b
}

/// Many seeds of one pairing, summed.
fn many(thumbs: [Option<Thumb>; 2], starter: usize, seeds: u64) -> Bout {
    let mut all = Bout::default();
    for seed in 1..=seeds {
        let b = bout(thumbs, starter, seed, 150.0);
        for i in 0..2 {
            all.won[i] += b.won[i];
            all.matches[i] += b.matches[i];
        }
        all.draws += b.draws;
        all.lengths.extend(b.lengths);
    }
    let name = |t: Option<Thumb>| t.map_or("toy".to_string(), |t| format!("{t:?}").to_lowercase());
    let mut l = all.lengths.clone();
    l.sort_by(f64::total_cmp);
    let median = l.get(l.len() / 2).copied().unwrap_or(0.0);
    let longest = l.last().copied().unwrap_or(0.0);
    println!(
        "{:>9} v {:<9} rounds {:3} won {:3}-{:<3} draws {:2} matches {:2}-{:<2} median {:4.1}s longest {:4.1}s",
        name(thumbs[0]),
        name(thumbs[1]),
        all.lengths.len(),
        all.won[0],
        all.won[1],
        all.draws,
        all.matches[0],
        all.matches[1],
        median,
        longest
    );
    all
}

fn share(won: usize, of: &Bout) -> f64 {
    won as f64 / (of.won[0] + of.won[1] + of.draws).max(1) as f64
}

#[test]
#[ignore = "a look at one pairing's cuts: KITES_DEBUG=1 cargo test --release -p kites --test bots one -- --ignored --nocapture"]
fn one() {
    use Thumb::*;
    let b = bout([Some(Idle), Some(Flail)], 0, 1, 150.0);
    println!("{b:?}");
}

#[test]
fn the_duel_holds_up() {
    use Thumb::*;
    let seeds = 10;
    let mut every = Vec::new();
    // the sensible thumb against each of the others, in each seat
    for other in [None, Some(Idle), Some(Mash), Some(Flail)] {
        // (an idle thumb starts the match in its own half, so its half is played; the toy's side never starts
        // one: the person does, in their own half)
        let b = many(
            [Some(Sensible), other],
            usize::from(other == Some(Idle)),
            seeds,
        );
        assert!(
            share(b.won[0], &b) > 0.7,
            "sensible (bottom) v {other:?}: {b:?}"
        );
        let starter = if other.is_none() || other == Some(Idle) {
            1
        } else {
            0
        };
        let b2 = many([other, Some(Sensible)], starter, seeds);
        assert!(
            share(b2.won[1], &b2) > 0.7,
            "sensible (top) v {other:?}: {b2:?}"
        );
        // the two seats as good as each other
        let (a, c) = (share(b.won[0], &b), share(b2.won[1], &b2));
        assert!((a - c).abs() < 0.15, "sensible bottom {a:.2}, top {c:.2}");
        every.push(b);
        every.push(b2);
    }
    // an idle thumb never beats a flailing one (either seat, the idle one starting the match)
    for (thumbs, starter, idle) in [
        ([Some(Idle), Some(Flail)], 0, 0),
        ([Some(Flail), Some(Idle)], 1, 1),
    ] {
        let b = many(thumbs, starter, seeds);
        assert!(b.won[idle] < b.won[1 - idle], "idle v flail: {b:?}");
        every.push(b);
    }
    // the toy's side beats an idle thumb and a mashing one, and a flailing first-timer takes rounds off it
    let idle = many([Some(Idle), None], 0, seeds);
    assert!(idle.won[0] < idle.won[1], "{idle:?}");
    let mash = many([Some(Mash), None], 0, seeds);
    assert!(mash.won[0] < mash.won[1], "{mash:?}");
    let flail = many([Some(Flail), None], 0, seeds);
    assert!(
        share(flail.won[0], &flail) > 0.1,
        "flail never beats the toy: {flail:?}"
    );
    let flail_top = many([None, Some(Flail)], 1, seeds);
    let mash_top = many([None, Some(Mash)], 1, seeds);
    assert!(mash_top.won[1] < mash_top.won[0], "{mash_top:?}");
    assert!(share(flail_top.won[1], &flail_top) > 0.1, "{flail_top:?}");
    every.extend([idle, mash, flail, flail_top, mash_top]);
    // the same thumb in both seats: even within noise
    for t in [Sensible, Flail, Mash] {
        let b = many([Some(t), Some(t)], 0, seeds * 2);
        // (the difference of two even seats' wins over n rounds has a spread of about the root of n)
        let n = (b.won[0] + b.won[1]) as f64;
        let lead = (b.won[0] as f64 - b.won[1] as f64).abs();
        assert!(lead <= 2.5 * n.sqrt() + 2.0, "{t:?} in both seats: {b:?}");
        every.push(b);
    }
    // rounds end, before the cap, with a winner most of the time
    let (mut rounds, mut draws) = (0, 0);
    for b in &every {
        rounds += b.lengths.len();
        draws += b.draws;
        for &l in &b.lengths {
            assert!(l <= ROUND_MAX + 3.5, "a round of {l:.1}s");
        }
    }
    println!("all: {rounds} rounds, {draws} drawn");
    assert!(
        (draws as f64) < rounds as f64 * 0.05,
        "{draws} of {rounds} drawn"
    );
}
