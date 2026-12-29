//! Bots play whole matches of the duel, headless (no GPU): an idle thumb (one touch, then nothing), a
//! masher (8 taps a second in the middle of its half), a flailer (random taps and drags in its half), a
//! sensible player (a finger held on its own edge straight across from its ball, a quick thumb in a
//! wrestle) and the toy's own side (never touches). Asserts that the sensible player beats every dumb
//! thumb and the toy's side, that the dumb thumbs don't carry it, that idle never beats flail, that bottom
//! and top are even, and that rounds end before their cap with a winner.
//!
//!     cd toys && cargo test --release -p dungbeetles --test bots -- --nocapture

use dungbeetles::duel::Duel;
use dungbeetles::game::ROUND_S;
use toy_kit::rounds::{Outcome, Stage};
use toy_kit::{Phase, PointerEvent};

const SIZE: [f64; 2] = [393.0, 852.0];
const DT: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bot {
    Toy,
    Idle,
    Mash,
    Flail,
    Sensible,
}

struct Thumb {
    bot: Bot,
    seat: usize,
    id: u64,
    down: bool,
    /// seconds to its next move
    next: f64,
    /// a flail's drag: from, to, how far along (0..1), its speed
    drag: Option<([f64; 2], [f64; 2], f64, f64)>,
    touched: bool,
    /// a sensible thumb's aim is a little off, and looks again a few times a second
    off: [f64; 2],
    look: f64,
    rng: u64,
}

impl Thumb {
    fn new(bot: Bot, seat: usize, seed: u64) -> Thumb {
        Thumb {
            bot,
            seat,
            id: seat as u64 * 1_000_000,
            down: false,
            next: 0.1 + seat as f64 * 0.05,
            drag: None,
            touched: false,
            off: [0.0, 0.0],
            look: 0.0,
            rng: (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((seat as u64 + 1) * 7919)) | 1,
        }
    }

    fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    fn ev(&mut self, d: &mut Duel, phase: Phase, p: [f64; 2], t: f64) {
        if phase == Phase::Down {
            self.id += 1;
            self.down = true;
            self.touched = true;
        }
        if matches!(phase, Phase::Up | Phase::Cancel) {
            self.down = false;
        }
        d.pointer(PointerEvent {
            id: self.id,
            phase,
            x: p[0],
            y: p[1],
            t,
        });
    }

    fn tap(&mut self, d: &mut Duel, p: [f64; 2], t: f64) {
        if self.down {
            self.ev(d, Phase::Up, p, t);
        }
        self.ev(d, Phase::Down, p, t);
        self.ev(d, Phase::Up, p, t);
    }

    /// A point in its own half: `x` across (0..1), `y` deep from its edge (0..1).
    fn at(&self, d: &Duel, x: f64, y: f64) -> [f64; 2] {
        let s = d.game.seats.seat(self.seat);
        let [w, h] = s.size();
        s.to_screen([w * x, h * y])
    }

    fn play(&mut self, d: &mut Duel, t: f64) {
        self.next -= DT;
        match self.bot {
            Bot::Toy => {}
            Bot::Idle => {
                if !self.touched && self.next <= 0.0 {
                    let p = self.at(d, 0.5, 0.5);
                    self.tap(d, p, t);
                }
            }
            Bot::Mash => {
                if self.next <= 0.0 {
                    self.next += 1.0 / 8.0;
                    let p = self.at(d, 0.5, 0.5);
                    self.tap(d, p, t);
                }
            }
            Bot::Flail => self.flail(d, t),
            Bot::Sensible => self.sensible(d, t),
        }
    }

    fn flail(&mut self, d: &mut Duel, t: f64) {
        if let Some((a, b, f, v)) = self.drag {
            let f = (f + v * DT).min(1.0);
            let p = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
            if f >= 1.0 {
                self.ev(d, Phase::Up, p, t);
                self.drag = None;
            } else {
                self.ev(d, Phase::Move, p, t);
                self.drag = Some((a, b, f, v));
            }
            return;
        }
        if self.next > 0.0 {
            return;
        }
        self.next = 0.15 + 0.7 * self.rand();
        let (x, y) = (self.rand(), self.rand());
        let p = self.at(d, x, y);
        if self.rand() < 0.5 {
            self.tap(d, p, t);
        } else {
            let (x, y) = (self.rand(), self.rand());
            let q = self.at(d, x, y);
            let v = 1.0 / (0.2 + 0.8 * self.rand());
            self.ev(d, Phase::Down, p, t);
            self.drag = Some((p, q, 0.0, v));
        }
    }

    /// A finger on its own edge straight across from its ball (or on the nearest loose ball, or the pile,
    /// when it has none); quick taps in a wrestle.
    fn sensible(&mut self, d: &mut Duel, t: f64) {
        let i = self.seat;
        let g = &d.game;
        let playing = matches!(d.m.stage(), Stage::Playing { .. });
        if !playing {
            // a touch to start or go again; then a finger held ready on its edge
            if self.next <= 0.0 && !self.down {
                self.next = 0.4;
                let p = self.at(d, 0.5, 0.1);
                self.ev(d, Phase::Down, p, t);
            }
            return;
        }
        if g.wrestle.is_some() {
            if self.next <= 0.0 {
                self.next = 1.0 / 7.0;
                let p = self.at(d, 0.5, 0.3);
                self.tap(d, p, t);
            }
            return;
        }
        let aim = match g.beetles[i].ball.and_then(|k| g.balls.get(k)) {
            Some(b) => g.home_of(i, b.p),
            None => g.fetch(i),
        };
        self.look -= DT;
        if self.look <= 0.0 {
            self.look = 0.25 + 0.2 * self.rand();
            self.off = [(self.rand() - 0.5) * 60.0, (self.rand() - 0.5) * 30.0];
        }
        let aim = [aim[0] + self.off[0], aim[1] + self.off[1]];
        if self.down {
            self.ev(d, Phase::Move, aim, t);
        } else {
            self.ev(d, Phase::Down, aim, t);
        }
    }
}

#[derive(Default, Debug)]
struct Tally {
    rounds: [u32; 2],
    draws: u32,
    matches: [u32; 2],
    times: Vec<f64>,
    capped: u32,
}

/// `bots` play from a fresh toy for `seconds`.
fn play(bots: [Bot; 2], seed: u64, seconds: f64) -> Tally {
    let mut d = Duel::new(SIZE, seed);
    let mut thumbs = [Thumb::new(bots[0], 0, seed), Thumb::new(bots[1], 1, seed)];
    let mut tally = Tally::default();
    let mut t = 0.0;
    let mut last = Stage::Ready;
    let mut for_s = 0.0;
    while t < seconds {
        t += DT;
        // the restart after a match won: the first thumb that isn't the toy's side touches once
        if let Stage::Won { for_s, .. } = d.m.stage() {
            if for_s > 1.4 {
                if let Some(th) = thumbs.iter_mut().find(|th| th.bot != Bot::Toy) {
                    let p = th.at(&d, 0.5, 0.4);
                    th.tap(&mut d, p, t);
                }
            }
        }
        for th in thumbs.iter_mut() {
            th.play(&mut d, t);
        }
        d.update(t, DT);
        let now = d.m.stage();
        if let Stage::Playing { for_s: f } = now {
            for_s = f;
        }
        let ended = |s: Stage| match s {
            Stage::Point { outcome, .. } | Stage::Won { outcome, .. } => Some(outcome),
            _ => None,
        };
        if matches!(last, Stage::Playing { .. }) {
            if let Some(o) = ended(now) {
                tally.times.push(for_s);
                if for_s >= ROUND_S {
                    tally.capped += 1;
                }
                match o {
                    Outcome::Seat(i) => tally.rounds[i] += 1,
                    _ => tally.draws += 1,
                }
                if let (Stage::Won { .. }, Outcome::Seat(i)) = (now, o) {
                    tally.matches[i] += 1;
                }
            }
        }
        last = now;
    }
    tally
}

fn many(bots: [Bot; 2], seeds: u64) -> Tally {
    let mut all = Tally::default();
    for s in 1..=seeds {
        let one = play(bots, s * 7919 + 3, 240.0);
        for i in 0..2 {
            all.rounds[i] += one.rounds[i];
            all.matches[i] += one.matches[i];
        }
        all.draws += one.draws;
        all.capped += one.capped;
        all.times.extend(one.times);
    }
    let mut ts = all.times.clone();
    ts.sort_by(f64::total_cmp);
    let median = ts.get(ts.len() / 2).copied().unwrap_or(0.0);
    let long = ts.last().copied().unwrap_or(0.0);
    let short = ts.first().copied().unwrap_or(0.0);
    println!(
        "{:>9} v {:<9} rounds {:>4}-{:<4} draws {:>3} matches {:>3}-{:<3} capped {:>3} median {:>5.1}s shortest {:>4.1}s longest {:>5.1}s",
        format!("{:?}", bots[0]),
        format!("{:?}", bots[1]),
        all.rounds[0],
        all.rounds[1],
        all.draws,
        all.matches[0],
        all.matches[1],
        all.capped,
        median,
        short,
        long
    );
    all
}

fn share(t: &Tally, i: usize) -> f64 {
    let n = (t.rounds[0] + t.rounds[1] + t.draws).max(1) as f64;
    t.rounds[i] as f64 / n
}

/// An assertion kept until every pairing has played and printed.
macro_rules! check {
    ($failed:ident, $cond:expr) => {
        let ok: bool = $cond;
        if !ok {
            $failed.push(stringify!($cond).to_string());
        }
    };
    ($failed:ident, $cond:expr, $($fmt:tt)+) => {
        let ok: bool = $cond;
        if !ok {
            $failed.push(format!($($fmt)+));
        }
    };
}

#[test]
fn bots_play_whole_matches() {
    use Bot::*;
    const SEEDS: u64 = 24;
    let mut failed: Vec<String> = Vec::new();
    let dumb = [Idle, Mash, Flail];
    // the sensible player beats every dumb thumb and the toy's side, from either seat
    for &b in dumb.iter().chain([Toy].iter()) {
        let a = many([Sensible, b], SEEDS);
        let z = many([b, Sensible], SEEDS);
        check!(
            failed,
            share(&a, 0) > 0.7,
            "sensible below v {b:?}: {:?}",
            a.rounds
        );
        check!(
            failed,
            share(&z, 1) > 0.7,
            "sensible above v {b:?}: {:?}",
            z.rounds
        );
    }
    // no dumb thumb carries it against the toy's side, but a flailing newcomer beats it sometimes
    for &b in &dumb {
        let a = many([b, Toy], SEEDS);
        let z = many([Toy, b], SEEDS);
        let won = share(&a, 0).max(share(&z, 1));
        check!(
            failed,
            won < 0.5,
            "{b:?} carries it against the toy: {:?} {:?}",
            a.rounds,
            z.rounds
        );
        if b == Flail {
            check!(
                failed,
                share(&a, 0) > 0.05 && share(&z, 1) > 0.05,
                "a flailer never beats the toy: {:?} {:?}",
                a.rounds,
                z.rounds
            );
        }
        if b == Idle {
            check!(
                failed,
                share(&a, 0) < 0.25 && share(&z, 1) < 0.25,
                "idle wins: {:?} {:?}",
                a.rounds,
                z.rounds
            );
        }
    }
    // idle never beats flail
    let a = many([Idle, Flail], SEEDS);
    let z = many([Flail, Idle], SEEDS);
    check!(
        failed,
        share(&a, 0) < share(&a, 1) && share(&z, 1) < share(&z, 0)
    );
    check!(
        failed,
        a.matches[0] + z.matches[1] <= (a.matches[1] + z.matches[0]) / 4
    );
    // the same thumb in both seats: bottom and top even within noise, rounds ending with a winner
    for b in [Sensible, Flail, Mash] {
        let s = many([b, b], SEEDS);
        let n = (s.rounds[0] + s.rounds[1]) as f64;
        let diff = (s.rounds[0] as f64 - s.rounds[1] as f64).abs();
        check!(
            failed,
            diff <= 3.0 * n.sqrt().max(1.0),
            "{b:?} uneven: {:?}",
            s.rounds
        );
        let all = n + s.draws as f64;
        check!(
            failed,
            s.draws as f64 <= 0.1 * all,
            "{b:?} draws: {}",
            s.draws
        );
        if b != Flail && b != Mash {
            check!(
                failed,
                s.capped as f64 <= 0.1 * all,
                "{b:?} runs to the cap: {}",
                s.capped
            );
        }
    }
    // two who never play again: the match is left, and the veld plays itself
    let s = many([Idle, Idle], 4);
    check!(
        failed,
        s.draws <= 4,
        "idle v idle keeps drawing: {}",
        s.draws
    );
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Before anyone touches, the veld plays itself at its best: bottom and top even there too.
#[test]
fn the_veld_alone_is_even() {
    let mut won = [0u32; 2];
    for seed in 1..=24u64 {
        let mut d = Duel::new(SIZE, seed * 104_729 + 1);
        let mut t = 0.0;
        let mut last: Option<f64> = None;
        while t < 240.0 {
            t += DT;
            d.update(t, DT);
            // a round of the veld's own won: its cheer is fresh
            if let Some(c) = d.cheer {
                if c.age < DT * 1.5 && last.is_none_or(|l| t - l > 1.0) {
                    won[c.seat] += 1;
                    last = Some(t);
                }
            }
        }
    }
    let n = (won[0] + won[1]) as f64;
    println!("the veld alone: rounds {}-{}", won[0], won[1]);
    assert!(n > 100.0);
    assert!(
        (won[0] as f64 - won[1] as f64).abs() <= 3.0 * n.sqrt(),
        "{won:?}"
    );
}
