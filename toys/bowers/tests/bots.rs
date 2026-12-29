//! Bots play whole matches of the duel, headless (no GPU), over many seeds: `cargo test -p bowers --release
//! --test bots -- --nocapture` prints the table. The bots: idle (one touch to claim the seat, then nothing:
//! a player who lifts their thumb), mash (eight taps a second near the middle of its half), sensible (fetches
//! the nearest blue thing home, raids an unguarded court, goes home when raided), flail (a newcomer's random
//! drags and lifts), and the toy (no finger at all: the toy's own bird). It holds the duel to: the sensible
//! player beats mash, idle and flail; idle never beats flail; a newcomer's flailing sometimes beats the toy;
//! the bottom and top seats are even; every round ends by its cap, most with a winner.

use bowers::duel::{Duel, SUDDEN};
use bowers::game::{At, Rng, ROUND};
use toy_kit::rounds::{Event, Outcome, Stage};
use toy_kit::{Phase, PointerEvent};

const SIZE: [f64; 2] = [393.0, 852.0];
const DT: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Toy,
    Idle,
    Mash,
    Sensible,
    Flail,
}

struct Bot {
    kind: Kind,
    seat: usize,
    rng: Rng,
    down: bool,
    finger: [f64; 2],
    id: u64,
    next: f64,
    goal: [f64; 2],
    claimed: bool,
}

fn ev(id: u64, phase: Phase, p: [f64; 2], t: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        x: p[0],
        y: p[1],
        t,
    }
}

impl Bot {
    fn new(kind: Kind, seat: usize, seed: u64) -> Bot {
        Bot {
            kind,
            seat,
            rng: Rng::new(seed * 31 + seat as u64 * 7 + 3),
            down: false,
            finger: [0.0; 2],
            id: 100 * (seat as u64 + 1),
            next: 0.0,
            goal: [0.0; 2],
            claimed: false,
        }
    }

    fn press(&mut self, p: [f64; 2], t: f64, out: &mut Vec<PointerEvent>) {
        self.id += 1;
        self.down = true;
        self.finger = p;
        out.push(ev(self.id, Phase::Down, p, t));
    }

    fn lift(&mut self, t: f64, out: &mut Vec<PointerEvent>) {
        if self.down {
            self.down = false;
            out.push(ev(self.id, Phase::Up, self.finger, t));
        }
    }

    /// The finger slides toward `to` at a hand's speed.
    fn slide(&mut self, to: [f64; 2], speed: f64, t: f64, out: &mut Vec<PointerEvent>) {
        let d = [to[0] - self.finger[0], to[1] - self.finger[1]];
        let l = d[0].hypot(d[1]);
        let step = (speed * DT).min(l);
        if l > 0.5 {
            self.finger = [
                self.finger[0] + d[0] / l * step,
                self.finger[1] + d[1] / l * step,
            ];
            out.push(ev(self.id, Phase::Move, self.finger, t));
        }
    }

    fn act(&mut self, d: &Duel, t: f64) -> Vec<PointerEvent> {
        let mut out = vec![];
        let g = &d.game;
        let s = self.seat;
        let court = g.bowers[s].court_pt();
        let seat = g.bowers[s].seat;
        if self.kind == Kind::Toy {
            return out;
        }
        // every bot but the toy claims its seat with a touch as the match starts
        if !self.claimed {
            if t >= self.next {
                if !self.down {
                    self.press(court, t, &mut out);
                    self.next = t + 0.08;
                } else {
                    self.lift(t, &mut out);
                    self.claimed = true;
                    self.next = t + 0.3;
                }
            }
            return out;
        }
        let playing = d.m.playing();
        match self.kind {
            Kind::Toy | Kind::Idle => {}
            Kind::Mash => {
                if t >= self.next {
                    if self.down {
                        self.lift(t, &mut out);
                        self.next = t + 0.075;
                    } else {
                        let [w, h] = seat.size();
                        self.press(seat.to_screen([w * 0.5, h * 0.93]), t, &mut out);
                        self.next = t + 0.05;
                    }
                }
            }
            Kind::Flail => {
                if t >= self.next {
                    let r = self.rng.unit();
                    if self.down && r < 0.35 {
                        self.lift(t, &mut out);
                        self.next = t + 0.2 + 0.8 * self.rng.unit();
                    } else {
                        if !self.down {
                            let [w, h] = seat.size();
                            let at = seat.to_screen([
                                w * self.rng.unit(),
                                h * (0.1 + 0.85 * self.rng.unit()),
                            ]);
                            self.press(at, t, &mut out);
                        }
                        // anywhere on the screen
                        self.goal = [SIZE[0] * self.rng.unit(), SIZE[1] * self.rng.unit()];
                        self.next = t + 0.3 + 0.9 * self.rng.unit();
                    }
                }
                if self.down {
                    let goal = self.goal;
                    self.slide(goal, 900.0, t, &mut out);
                }
            }
            Kind::Sensible => {
                if !playing {
                    self.lift(t, &mut out);
                    return out;
                }
                if t >= self.next {
                    self.goal = sensible_goal(d, s);
                    self.next = t + 0.15;
                }
                if !self.down {
                    self.press(court, t, &mut out);
                }
                let goal = self.goal;
                self.slide(goal, 1400.0, t, &mut out);
            }
        }
        out
    }
}

/// Where a sensible player drags their bird: what they carry home; home when raided; an unguarded court's
/// blue to steal; else the nearest blue thing lying loose.
fn sensible_goal(d: &Duel, s: usize) -> [f64; 2] {
    let g = &d.game;
    let o = 1 - s;
    let court = g.bowers[s].court_pt();
    let me = g.birds[s];
    if me.carrying.is_some() {
        return court;
    }
    if g.bowers[s].inside(g.birds[o].p) < 1.8 {
        return court;
    }
    let dist = |a: [f64; 2]| (a[0] - me.p[0]).hypot(a[1] - me.p[1]);
    let wanted = |at: At| at == At::Loose || (at == At::Court(o) && !g.home(o));
    g.items
        .iter()
        .filter(|i| wanted(i.at) && g.wanted(i.kind))
        .min_by(|a, b| dist(a.p).total_cmp(&dist(b.p)))
        .map_or(court, |i| i.p)
}

#[derive(Default, Debug)]
struct Tally {
    matches: [u32; 2],
    open_matches: u32,
    rounds: [u32; 2],
    draws: u32,
    longest: f64,
    lengths: Vec<f64>,
}

/// One whole match of `a` (bottom) against `b` (top) on floor `seed`.
fn play(a: Kind, b: Kind, seed: u64, tally: &mut Tally) {
    let mut d = Duel::new(SIZE, seed);
    let mut bots = [Bot::new(a, 0, seed), Bot::new(b, 1, seed)];
    let mut t = d.t;
    // a touch from outside both bots' plans starts it if neither bot touches (the toy against the toy)
    let start = t + 0.5;
    for bot in &mut bots {
        bot.next = start;
    }
    let mut go_at = t;
    let cap = t + 400.0;
    while t < cap {
        t += DT;
        if bots.iter().all(|b| b.kind == Kind::Toy) && d.m.stage() == Stage::Ready && t > start {
            d.m.touch(t);
        }
        for k in 0..2 {
            let evs = bots[k].act(&d, t);
            for e in evs {
                d.pointer(&e);
            }
        }
        for e in d.update(t, DT) {
            match e {
                Event::Go => go_at = t,
                Event::Point(o) => {
                    let len = t - go_at;
                    tally.longest = tally.longest.max(len);
                    tally.lengths.push(len);
                    match o {
                        Outcome::Seat(s) => tally.rounds[s] += 1,
                        _ => tally.draws += 1,
                    }
                }
                Event::Won(Outcome::Seat(s)) => {
                    tally.matches[s] += 1;
                    return;
                }
                _ => {}
            }
        }
        d.game.take_events();
    }
    tally.open_matches += 1;
}

fn series(a: Kind, b: Kind, seeds: u64) -> Tally {
    let mut tally = Tally::default();
    for seed in 1..=seeds {
        play(a, b, seed, &mut tally);
    }
    let n = tally.lengths.len().max(1);
    let mut l = tally.lengths.clone();
    l.sort_by(f64::total_cmp);
    eprintln!(
        "{:>9} v {:<9} matches {:>3}-{:<3} open {:>2}  rounds {:>3}-{:<3} draws {:>3}  median round {:>4.1}s  longest {:>4.1}s",
        format!("{a:?}"),
        format!("{b:?}"),
        tally.matches[0],
        tally.matches[1],
        tally.open_matches,
        tally.rounds[0],
        tally.rounds[1],
        tally.draws,
        l.get(n / 2).copied().unwrap_or(0.0),
        tally.longest
    );
    tally
}

/// Both seat orders together: (a's wins, b's wins) in matches, and in rounds.
fn both_ways(a: Kind, b: Kind, seeds: u64) -> ([u32; 2], [u32; 2], Tally, Tally) {
    let x = series(a, b, seeds);
    let y = series(b, a, seeds);
    (
        [x.matches[0] + y.matches[1], x.matches[1] + y.matches[0]],
        [x.rounds[0] + y.rounds[1], x.rounds[1] + y.rounds[0]],
        x,
        y,
    )
}

#[test]
fn the_duel_rewards_playing_it() {
    let seeds = 40;
    let cap = ROUND + SUDDEN + 0.1;
    let mut all = vec![];

    for other in [Kind::Mash, Kind::Idle, Kind::Flail, Kind::Toy] {
        let (m, r, x, y) = both_ways(Kind::Sensible, other, seeds);
        eprintln!("  sensible v {other:?}: matches {m:?}, rounds {r:?}");
        assert!(
            m[0] >= seeds as u32 * 2 * 9 / 10,
            "sensible should beat {other:?}: {m:?}"
        );
        all.push(x);
        all.push(y);
    }

    let (m, _, x, y) = both_ways(Kind::Idle, Kind::Flail, seeds);
    assert_eq!(m[0], 0, "idle must never beat flail: {m:?}");
    all.push(x);
    all.push(y);

    let (m, r, x, y) = both_ways(Kind::Flail, Kind::Toy, seeds);
    eprintln!("  flail v toy: matches {m:?}, rounds {r:?}");
    assert!(
        r[0] * 10 >= r[1],
        "a newcomer should beat the toy's bird sometimes: {r:?}"
    );
    assert!(m[0] > 0, "a newcomer should win a match sometimes: {m:?}");
    all.push(x);
    all.push(y);

    let (_, r, x, y) = both_ways(Kind::Mash, Kind::Toy, seeds);
    eprintln!("  mash v toy: rounds {r:?}");
    all.push(x);
    all.push(y);

    // the same player in both seats: neither seat ahead beyond noise
    for k in [Kind::Sensible, Kind::Flail, Kind::Toy, Kind::Mash] {
        let x = series(k, k, seeds * 2);
        let n = (x.rounds[0] + x.rounds[1]) as f64;
        let gap = (x.rounds[0] as f64 - x.rounds[1] as f64).abs();
        assert!(
            gap <= 2.5 * n.sqrt().max(2.0),
            "{k:?} v itself favours a seat: {:?}",
            x.rounds
        );
        all.push(x);
    }

    // every round ends by its cap; most have a winner; no match is left open
    let (mut won, mut drawn) = (0, 0);
    for x in &all {
        assert!(x.longest <= cap, "a round ran {:.1}s", x.longest);
        assert_eq!(x.open_matches, 0, "a match never ended");
        won += x.rounds[0] + x.rounds[1];
        drawn += x.draws;
    }
    eprintln!("  all rounds: {won} won, {drawn} drawn");
    assert!(
        drawn * 4 <= won,
        "too many drawn rounds: {drawn} of {}",
        won + drawn
    );
}
