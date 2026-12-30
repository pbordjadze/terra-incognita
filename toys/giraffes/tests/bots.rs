//! Whole matches played by thumbs, with no GPU: the playtest's bots (toy-kit `check_playtest_games.rs`:
//! idle, mash at 8 taps a second in the seat's middle, flail at random among mash, taps, holds and slow
//! swipes) and a sensible player who winds up, swings and leans away from a swing coming, against each other
//! and against the toy's own side, over many seeds. A person's finger starts each match in their own seat,
//! as the playtest's does.
//!
//! `cargo test --release -p giraffes --test bots -- --nocapture` prints the table. It holds that the
//! sensible player beats mash, idle, flail and the toy's side; that a flailing beginner beats the toy's side
//! sometimes, and an idle thumb never does better than a flailing one; that the bottom and top seats are
//! even; and that rounds end, before their cap, with a winner.

use giraffes::duel::Mind;
use giraffes::game::{Game, ROUND_CAP_S, ROUND_MOST_S};
use toy_kit::rounds::{Event, Outcome};
use toy_kit::{Phase, PointerEvent};

const SIZE: [f64; 2] = [393.0, 852.0];
const DT: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Thumb {
    Idle,
    Mash,
    Flail,
    /// a first-timer doing what the demo shows, over and over, not watching the other bull: a slide left,
    /// a quick swipe right, lift
    Beginner,
    /// the demo's gesture, watching the other bull: never swung into a fresh lean (it would ride it)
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

/// A finger a bot has down: from, to, down at, lifting at.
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
}

fn ev(id: u64, phase: Phase, at: [f64; 2], t: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        x: at[0],
        y: at[1],
        t,
    }
}

impl Player {
    fn new(thumb: Thumb, seat: usize) -> Player {
        Player {
            thumb,
            seat,
            down: None,
            next: 0.5 + 0.1 * seat as f64,
            ids: 0,
        }
    }

    fn place(&self, g: &Game, rng: &mut Rng, middle: bool) -> [f64; 2] {
        let s = g.seat(self.seat);
        if middle {
            return s.middle();
        }
        let [x, y, w, h] = s.rect;
        [x + w * rng.range(0.12, 0.88), y + h * rng.range(0.12, 0.88)]
    }

    /// One frame of this thumb at `t`.
    fn play(&mut self, g: &mut Game, rng: &mut Rng, t: f64) {
        if let Some(d) = &self.down {
            let k = ((t - d.t0) / (d.t1 - d.t0).max(1e-3)).clamp(0.0, 1.0);
            let at = [
                d.from[0] + (d.to[0] - d.from[0]) * k,
                d.from[1] + (d.to[1] - d.from[1]) * k,
            ];
            if t >= d.t1 {
                g.pointer(&ev(d.id, Phase::Up, at, t));
                self.down = None;
            } else if d.from != d.to {
                g.pointer(&ev(d.id, Phase::Move, at, t));
            }
            return;
        }
        if t < self.next {
            return;
        }
        // the playtest's gestures: mash, a tap, a hold, a slow swipe
        if matches!(self.thumb, Thumb::Beginner | Thumb::Sensible) {
            return self.beginner(g, rng, t);
        }
        let kind = match self.thumb {
            // a person who touched once, to say they're here, and then put the phone down
            Thumb::Idle if !g.claimed[self.seat] && g.played() => 1,
            Thumb::Idle => return,
            Thumb::Mash => 0,
            _ => (rng.next() * 4.0) as usize,
        };
        self.ids += 1;
        let id = 1000 * (self.seat as u64 + 1) + self.ids % 1000;
        let (from, to, len, gap) = match kind {
            0 => {
                let p = self.place(g, rng, true);
                (p, p, 0.05, 0.075)
            }
            1 => {
                let p = self.place(g, rng, false);
                (p, p, 0.08, rng.range(0.3, 0.7))
            }
            2 => {
                let p = self.place(g, rng, true);
                (p, p, 3.0, 0.1)
            }
            _ => {
                let (a, b) = (self.place(g, rng, false), self.place(g, rng, false));
                (a, b, 1.0, rng.range(0.05, 0.4))
            }
        };
        self.next = t + len + gap;
        g.pointer(&ev(id, Phase::Down, from, t));
        self.down = Some(Down {
            id,
            from,
            to,
            t0: t,
            t1: t + len,
        });
    }

    fn beginner(&mut self, g: &mut Game, rng: &mut Rng, t: f64) {
        if self.thumb == Thumb::Sensible {
            // the demo's gesture, timed: not into a fresh lean (it would ride it), and a bull winding up
            // is waited out unless it has held its lean long enough to be open
            let o = &g.duel.bulls[1 - self.seat];
            let riding = o.aim < -0.1 && o.leant < 0.45;
            if riding && o.over <= 0.0 {
                self.next = t + 0.05;
                return;
            }
        }
        let geom = g.duel.geom;
        let s = g.seat(self.seat);
        let y = geom.deep * rng.range(0.15, 0.5);
        let from = s.to_screen([geom.across * rng.range(0.1, 0.3), y]);
        let to = s.to_screen([geom.across * rng.range(0.7, 0.95), y]);
        self.ids += 1;
        let id = 3000 + 100 * self.seat as u64 + self.ids % 100;
        let len = rng.range(0.2, 0.45);
        g.pointer(&ev(id, Phase::Down, from, t));
        self.next = t + 0.35 + len + rng.range(0.2, 0.9);
        self.down = Some(Down {
            id,
            from,
            to,
            t0: t + 0.35,
            t1: t + 0.35 + len,
        });
    }
}

#[derive(Default, Debug)]
struct Tally {
    won: [u32; 2],
    draws: u32,
    lengths: Vec<f64>,
    matches: [u32; 2],
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        for k in 0..2 {
            self.won[k] += o.won[k];
            self.matches[k] += o.matches[k];
        }
        self.draws += o.draws;
        self.lengths.extend_from_slice(&o.lengths);
    }
    fn rounds(&self) -> u32 {
        self.won[0] + self.won[1] + self.draws
    }
    fn share(&self, k: usize) -> f64 {
        self.won[k] as f64 / self.rounds().max(1) as f64
    }
    fn median(&self) -> f64 {
        let mut l = self.lengths.clone();
        l.sort_by(f64::total_cmp);
        l.get(l.len() / 2).copied().unwrap_or(0.0)
    }
    fn longest(&self) -> f64 {
        self.lengths.iter().copied().fold(0.0, f64::max)
    }
}

/// `seconds` of play: a thumb (or the toy's side, None) in each seat, a person's finger starting each match
/// in the first seat a thumb plays.
fn bout(thumbs: [Option<Thumb>; 2], seed: u64, seconds: f64) -> Tally {
    let mut g = Game::new(SIZE, seed);
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut players: Vec<Player> = thumbs
        .iter()
        .enumerate()
        .filter_map(|(i, t)| t.map(|t| Player::new(t, i)))
        .collect();
    let starter = players.first().map_or(0, |p| p.seat);
    let mut tally = Tally::default();
    let mut t = 0.0;
    let mut start_tap = 0.3;
    let mut began = 0.0;
    while t < seconds {
        t += DT;
        g.update(t, DT);
        for e in std::mem::take(&mut g.log) {
            match e {
                Event::Go => began = t,
                Event::Point(o) => {
                    tally.lengths.push(t - began);
                    match o {
                        Outcome::Seat(k) => tally.won[k.min(1)] += 1,
                        _ => tally.draws += 1,
                    }
                }
                Event::Won(Outcome::Seat(k)) => tally.matches[k.min(1)] += 1,
                _ => {}
            }
        }
        let waiting = matches!(
            g.m.stage(),
            toy_kit::rounds::Stage::Ready | toy_kit::rounds::Stage::Won { .. }
        );
        if waiting && t >= start_tap && players.iter().all(|p| p.down.is_none()) {
            let p = g.seat(starter).middle();
            g.pointer(&ev(999, Phase::Down, p, t));
            g.pointer(&ev(999, Phase::Up, p, t + DT));
            start_tap = t + 1.5;
        }
        for p in players.iter_mut() {
            p.play(&mut g, &mut rng, t);
        }
        g.cues.clear();
        g.feels.clear();
        for b in &g.duel.bulls {
            assert!(b.th.is_finite() && b.om.is_finite() && b.sway.is_finite());
        }
    }
    tally
}

const SEEDS: u64 = 12;
const SECONDS: f64 = 150.0;

fn many(thumbs: [Option<Thumb>; 2]) -> Tally {
    // the same thumb in both seats plays more seeds, to see a side ahead through the noise
    let more: u64 = std::env::var("BOT_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let seeds = more
        * if thumbs[0] == thumbs[1] {
            3 * SEEDS
        } else {
            SEEDS
        };
    let mut all = Tally::default();
    for seed in 1..=seeds {
        all.add(&bout(thumbs, seed, SECONDS));
    }
    let name = |t: Option<Thumb>| t.map_or("toy".to_string(), |t| format!("{t:?}").to_lowercase());
    println!(
        "{:>9} v {:<9} rounds {:3} won {:3}-{:<3} draws {:2} matches {:2}-{:<2} median {:4.1}s longest {:4.1}s",
        name(thumbs[0]),
        name(thumbs[1]),
        all.rounds(),
        all.won[0],
        all.won[1],
        all.draws,
        all.matches[0],
        all.matches[1],
        all.median(),
        all.longest()
    );
    all
}

use Thumb::*;

#[test]
fn bots() {
    let s_toy = many([Some(Sensible), None]);
    let toy_s = many([None, Some(Sensible)]);
    let s_mash = many([Some(Sensible), Some(Mash)]);
    let s_idle = many([Some(Sensible), Some(Idle)]);
    let s_flail = many([Some(Sensible), Some(Flail)]);
    let s_beg = many([Some(Sensible), Some(Beginner)]);
    let beg_toy = many([Some(Beginner), None]);
    let toy_beg = many([None, Some(Beginner)]);
    let flail_toy = many([Some(Flail), None]);
    let toy_flail = many([None, Some(Flail)]);
    let mash_toy = many([Some(Mash), None]);
    let idle_toy = many([Some(Idle), None]);
    let idle_flail = many([Some(Idle), Some(Flail)]);
    let flail_idle = many([Some(Flail), Some(Idle)]);
    let s_s = many([Some(Sensible), Some(Sensible)]);
    let f_f = many([Some(Flail), Some(Flail)]);
    let m_m = many([Some(Mash), Some(Mash)]);

    // the sensible player beats every dumb thumb and the toy's side, from either seat
    for (name, t, k) in [
        ("sensible v toy", &s_toy, 0),
        ("toy v sensible", &toy_s, 1),
        ("sensible v mash", &s_mash, 0),
        ("sensible v idle", &s_idle, 0),
        ("sensible v flail", &s_flail, 0),
    ] {
        assert!(t.share(k) >= 0.7, "{name}: {:?}", t.won);
    }
    // a beginner flailing beats the toy's side sometimes, and mashing or doing nothing doesn't beat it
    for (name, t) in [("flail v toy", &flail_toy), ("toy v flail", &toy_flail)] {
        let k = if name.starts_with("flail") { 0 } else { 1 };
        assert!(t.share(k) >= 0.1, "{name}: {:?}", t.won);
    }
    // watching the other bull is worth something over swiping blind
    assert!(
        s_beg.share(0) >= 0.45,
        "sensible v beginner {:?}",
        s_beg.won
    );
    // a first-timer doing what the demo shows wins a fair share of rounds against it
    assert!(beg_toy.share(0) >= 0.2, "beginner v toy {:?}", beg_toy.won);
    assert!(toy_beg.share(1) >= 0.2, "toy v beginner {:?}", toy_beg.won);
    assert!(
        mash_toy.share(0) < flail_toy.share(0),
        "mash v toy {:?}",
        mash_toy.won
    );
    assert!(idle_toy.won[0] == 0, "idle v toy {:?}", idle_toy.won);
    // an idle thumb never beats a flailing one
    assert!(
        idle_flail.won[0] * 4 <= idle_flail.won[1],
        "{:?}",
        idle_flail.won
    );
    assert!(
        flail_idle.won[1] * 4 <= flail_idle.won[0],
        "{:?}",
        flail_idle.won
    );
    // the bottom and the top are even, the same thumb in both
    for (name, t) in [("sensible", &s_s), ("flail", &f_f)] {
        let a = t.share(0) / (t.share(0) + t.share(1)).max(1e-9);
        assert!((0.38..=0.62).contains(&a), "{name} v {name}: {:?}", t.won);
    }
    // rounds end before the cap, nearly all with a winner (two mashers who never swing may draw at it)
    for t in [
        &s_toy,
        &s_mash,
        &s_flail,
        &flail_toy,
        &idle_flail,
        &s_s,
        &f_f,
        &beg_toy,
    ] {
        assert!(t.longest() <= ROUND_CAP_S + 0.5, "{t:?}");
        assert!(t.draws * 10 <= t.rounds(), "{t:?}");
    }
    // two necks held still (or mashed in place) are parted at the timer, never left to drag on
    assert!(m_m.longest() <= ROUND_MOST_S + 1.0, "{m_m:?}");
}

/// The toy's own sides against each other, in the duel alone over many seeds: neither seat strikes more.
#[test]
fn even_sides() {
    use giraffes::duel::{Duel, Heard, ENOUGH};
    use toy_kit::seats::Seats;
    for mind in [Mind::Strong, Mind::Weak] {
        let mut by = [0.0f64; 2];
        for seed in 1..=40u64 {
            let seats = Seats::facing(2, SIZE);
            let mut d = Duel::seeded(seats.seat(0).size(), seed);
            let mut t = 0.0;
            while t < 120.0 {
                d.step([seats.seat(0), seats.seat(1)], DT, [mind; 2]);
                for h in d.heard.drain(..) {
                    if let Heard::Blow { by: k, power } = h {
                        by[k.min(1)] += power;
                    }
                }
                if let Some(l) = d.beaten() {
                    d.give_up(l);
                }
                if d.bulls.iter().any(|b| b.walk < -2.9) {
                    d.new_round();
                }
                assert!(d.bulls.iter().all(|b| b.hurt <= ENOUGH + 2.0));
                t += DT;
            }
        }
        println!(
            "{mind:?} v {mind:?}: blows' power struck by the bottom {:.0}, the top {:.0}",
            by[0], by[1]
        );
        let a = by[0] / (by[0] + by[1]).max(1e-9);
        assert!((0.45..=0.55).contains(&a), "{mind:?}: {by:?}");
    }
}
