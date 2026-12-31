//! Whole matches played by bots, as the playtest's thumbs play them, over many seeds: an idle thumb (it starts
//! the match and does nothing), a masher (eight taps a second in the middle of its half), a flailer (taps,
//! holds, swipes and mashing at random, a beginner trying things) and a handler (a finger held on the dog,
//! moved as a trial dog is worked, a beat late and a little off). A seat with no bot is the toy's own.
//!
//! `cargo test -p sheepdogs --lib duel -- --nocapture` prints the table; `duel_table` (ignored) prints more.
use crate::flock::{Rng, LAST};
use crate::game::Game;
use toy_kit::rounds::{Event, Outcome, Stage};
use toy_kit::{Phase, PointerEvent};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bot {
    Idle,
    Mash,
    Flail,
    Handler,
    /// a first-timer trying the gesture: puts a finger on the dog and drags it out round the flock, slowly,
    /// often wrong, and lets go now and then
    Novice,
}

const PHONE: [f64; 2] = [393.0, 852.0];
const DT: f64 = 1.0 / 30.0;

/// A finger down: its id, from, to, down at, up at.
type Down = (u64, [f64; 2], [f64; 2], f64, f64);

struct Thumb {
    bot: Bot,
    seat: usize,
    down: Option<Down>,
    next: f64,
    ids: u64,
    rng: Rng,
    aim: [f64; 2],
    look: f64,
}

impl Thumb {
    fn new(bot: Bot, seat: usize, seed: u64) -> Thumb {
        Thumb {
            bot,
            seat,
            down: None,
            next: 0.6,
            ids: 0,
            rng: Rng::new(seed * 31 + seat as u64 * 7 + 3),
            aim: [0.0, 0.0],
            look: 0.0,
        }
    }

    fn spot(&mut self, g: &Game, middle: bool) -> [f64; 2] {
        let [x, y, w, h] = g.seats.seat(self.seat).rect;
        if middle {
            return [x + w * 0.5, y + h * 0.5];
        }
        let (a, b) = (0.12 + 0.76 * self.rng.unit(), 0.12 + 0.76 * self.rng.unit());
        [x + w * a, y + h * b]
    }

    fn ev(&self, phase: Phase, id: u64, p: [f64; 2], t: f64) -> PointerEvent {
        PointerEvent {
            id,
            phase,
            x: p[0],
            y: p[1],
            t,
        }
    }

    /// This thumb's touches at `t`.
    fn play(&mut self, g: &mut Game, t: f64) {
        if matches!(self.bot, Bot::Handler | Bot::Novice) {
            return self.handle(g, t);
        }
        if let Some((id, a, b, t0, t1)) = self.down {
            if t >= t1 {
                g.pointer(&self.ev(Phase::Up, id, b, t));
                self.down = None;
            } else {
                let u = ((t - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
                let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
                g.pointer(&self.ev(Phase::Move, id, p, t));
            }
            return;
        }
        if t < self.next || self.bot == Bot::Idle {
            return;
        }
        let kind = match self.bot {
            Bot::Flail => [Bot::Mash, Bot::Idle, Bot::Handler, Bot::Flail]
                [(self.rng.unit() * 4.0) as usize % 4],
            b => b,
        };
        // (for a flailer: a mash, a tap, a hold or a swipe)
        let (a, b, len, gap) = match kind {
            Bot::Mash => {
                let p = self.spot(g, true);
                (p, p, 0.05, 0.075)
            }
            Bot::Idle => {
                let p = self.spot(g, false);
                (p, p, 0.08, 0.3 + 0.4 * self.rng.unit())
            }
            Bot::Handler | Bot::Novice => {
                let p = self.spot(g, true);
                (p, p, 3.0, 0.1)
            }
            Bot::Flail => {
                let (a, b) = (self.spot(g, false), self.spot(g, false));
                (a, b, 1.0, 0.05 + 0.35 * self.rng.unit())
            }
        };
        self.ids += 1;
        let id = 1000 * (self.seat as u64 + 1) + self.ids;
        g.pointer(&self.ev(Phase::Down, id, a, t));
        self.down = Some((id, a, b, t, t + len));
        self.next = t + len + gap;
    }

    /// A handler: the finger held on the dog through each round, moved where a trial dog would go (as the
    /// paper's shepherd), looking again every quarter second and a metre or so off; lifted between rounds.
    fn handle(&mut self, g: &mut Game, t: f64) {
        let playing = g.m.playing() || matches!(g.m.stage(), Stage::Countdown { .. });
        let id = 1000 * (self.seat as u64 + 1) + self.ids;
        match self.down {
            Some(_) if playing && self.bot == Bot::Novice && self.rng.unit() < DT / 3.0 => {
                // a first-timer lifts to look, now and then
                g.pointer(&self.ev(Phase::Up, id, self.aim, t));
                self.down = None;
                self.next = t + 0.5 + self.rng.unit();
            }
            None if playing && t >= self.next => {
                self.ids += 1;
                let id = 1000 * (self.seat as u64 + 1) + self.ids;
                let p = g.place.pt(g.flock.dogs[self.seat].p);
                g.pointer(&self.ev(Phase::Down, id, p, t));
                self.down = Some((id, p, p, t, f64::INFINITY));
                self.look = t;
            }
            Some(_) if !playing => {
                g.pointer(&self.ev(Phase::Up, id, self.aim, t));
                self.down = None;
                self.next = t + 0.3;
            }
            Some(_) => {
                if t >= self.look {
                    let (every, off) = if self.bot == Bot::Novice {
                        (0.9, 4.0)
                    } else {
                        (0.25, 1.0)
                    };
                    self.look = t + every;
                    let a = g.flock.plan(self.seat);
                    let (hw, hl) = (g.flock.field.hw - 0.8, g.flock.field.hl - 0.8);
                    let a = [
                        (a[0] + off * self.rng.signed()).clamp(-hw, hw),
                        (a[1] + off * self.rng.signed()).clamp(-hl, hl),
                    ];
                    self.aim = g.place.pt(a);
                }
                g.pointer(&self.ev(Phase::Move, id, self.aim, t));
            }
            None => {}
        }
    }
}

#[derive(Debug, Default, Clone)]
struct Tally {
    won: [usize; 2],
    draws: usize,
    rounds: usize,
    /// rounds decided only at the last whistle, by the judge
    judged: usize,
    longest: f64,
}

/// `seconds` of matches between `bots` (None: the toy's side) from `seed`; the first seat with a bot starts
/// each match, as a person's finger does.
fn bout(bots: [Option<Bot>; 2], seed: u64, seconds: f64) -> Tally {
    let mut g = Game::seeded(PHONE, seed);
    let mut thumbs: Vec<Thumb> = (0..2)
        .filter_map(|k| bots[k].map(|b| Thumb::new(b, k, seed)))
        .collect();
    let starter = (0..2).find(|&k| bots[k].is_some()).unwrap_or(0);
    let mut tally = Tally::default();
    let mut t = 0.0;
    let mut taps = 0;
    let mut for_s = 0.0;
    while t < seconds {
        t += DT;
        let waiting = match g.m.stage() {
            Stage::Ready => true,
            Stage::Won { for_s, .. } => for_s > 1.5,
            _ => false,
        };
        if waiting {
            // the starting tap, in the starter's half; and an idle thumb's one touch, in its own
            let idle = (0..2).filter(|&k| bots[k] == Some(Bot::Idle) && k != starter);
            for k in std::iter::once(starter).chain(idle) {
                let [x, y, w, h] = g.seats.seat(k).rect;
                let p = [x + w * 0.5, y + h * 0.5];
                taps += 1;
                let id = 90_000 + taps;
                for phase in [Phase::Down, Phase::Up] {
                    g.pointer(&PointerEvent {
                        id,
                        phase,
                        x: p[0],
                        y: p[1],
                        t,
                    });
                }
            }
        }
        for th in &mut thumbs {
            th.play(&mut g, t);
        }
        if g.m.playing() {
            for_s = g.m.round_time();
        }
        g.update(t, DT);
        for c in g.cues.drain(..) {
            if let crate::game::Cue::Match(Event::Point(o)) = c {
                tally.rounds += 1;
                tally.longest = tally.longest.max(for_s);
                if for_s >= LAST - 0.1 {
                    tally.judged += 1;
                }
                match o {
                    Outcome::Seat(k) => tally.won[k] += 1,
                    _ => tally.draws += 1,
                }
            }
        }
    }
    tally
}

fn many(bots: [Option<Bot>; 2], seeds: u64, seconds: f64) -> Tally {
    let mut all = Tally::default();
    for s in 1..=seeds {
        let b = bout(bots, s, seconds);
        all.won[0] += b.won[0];
        all.won[1] += b.won[1];
        all.draws += b.draws;
        all.rounds += b.rounds;
        all.judged += b.judged;
        all.longest = all.longest.max(b.longest);
    }
    all
}

fn show(name: &str, t: &Tally) {
    eprintln!(
        "{name:20} rounds {:4} won {:4} {:4} draws {:3} judged {:3} longest {:.0} s",
        t.rounds, t.won[0], t.won[1], t.draws, t.judged, t.longest
    );
}

const SEEDS: u64 = 12;
const SECONDS: f64 = 150.0;

#[test]
fn duel_the_handler_beats_every_dumb_thumb_and_the_toy() {
    use Bot::*;
    for dumb in [Idle, Mash, Flail] {
        for (a, b) in [(0, 1), (1, 0)] {
            let mut bots = [None; 2];
            bots[a] = Some(Handler);
            bots[b] = Some(dumb);
            let r = many(bots, SEEDS, SECONDS);
            show(&format!("handler{a} v {dumb:?}"), &r);
            assert!(
                r.won[a] > 3 * r.won[b],
                "a handler in seat {a} v {dumb:?}: {r:?}"
            );
        }
    }
    for a in 0..2 {
        let mut bots = [None; 2];
        bots[a] = Some(Handler);
        let r = many(bots, SEEDS, SECONDS);
        show(&format!("handler{a} v toy"), &r);
        assert!(
            r.won[a] > 2 * r.won[1 - a],
            "a handler in seat {a} v the toy: {r:?}"
        );
    }
}

#[test]
fn duel_doing_nothing_loses() {
    use Bot::*;
    // idle in the first seat (it starts the match), flail in the other, and the other way round
    for (a, b) in [(0, 1), (1, 0)] {
        let mut bots = [None; 2];
        bots[a] = Some(Idle);
        bots[b] = Some(Flail);
        let r = many(bots, SEEDS, SECONDS);
        show(&format!("idle{a} v flail"), &r);
        assert!(r.won[a] <= r.won[b] / 4, "idle in seat {a} v flail: {r:?}");
        let mut bots = [None; 2];
        bots[a] = Some(Idle);
        let r = many(bots, SEEDS, SECONDS);
        show(&format!("idle{a} v toy"), &r);
        assert!(
            r.won[a] * 10 <= r.rounds,
            "idle in seat {a} v the toy: {r:?}"
        );
    }
}

#[test]
fn duel_a_first_timer_beats_the_toy_sometimes_and_mash_does_not_carry_it() {
    use Bot::*;
    for a in 0..2 {
        let mut bots = [None; 2];
        bots[a] = Some(Novice);
        let r = many(bots, SEEDS, SECONDS);
        show(&format!("novice{a} v toy"), &r);
        assert!(
            r.won[a] * 8 >= r.rounds && r.won[a] * 8 <= 7 * r.rounds,
            "a first-timer in seat {a} v the toy: {r:?}"
        );
        let mut bots = [None; 2];
        bots[a] = Some(Flail);
        let r = many(bots, SEEDS, SECONDS);
        show(&format!("flail{a} v toy"), &r);
        let mut bots = [None; 2];
        bots[a] = Some(Mash);
        let m = many(bots, SEEDS, SECONDS);
        show(&format!("mash{a} v toy"), &m);
        assert!(m.won[a] * 2 < m.rounds, "mash in seat {a} v the toy: {m:?}");
    }
}

#[test]
fn duel_both_ends_even_and_rounds_end_with_a_winner() {
    use Bot::*;
    for bot in [Handler, Mash, Flail] {
        let r = many([Some(bot), Some(bot)], 2 * SEEDS, SECONDS);
        show(&format!("{bot:?} v {bot:?}"), &r);
        let (a, b) = (r.won[0] as f64, r.won[1] as f64);
        // even within noise: two standard deviations of a fair coin
        let n = a + b;
        assert!(
            (a - b).abs() <= 2.0 * n.sqrt() + 2.0,
            "{bot:?} in both seats: {r:?}"
        );
        assert!(
            r.draws * 20 <= r.rounds,
            "{bot:?} in both seats draws: {r:?}"
        );
        assert!(r.longest <= LAST + 0.5, "{r:?}");
        if bot == Handler {
            assert!(
                r.judged * 4 <= r.rounds,
                "handlers' rounds mostly penned, not judged: {r:?}"
            );
        }
    }
}

#[test]
fn duel_mirrored_rounds_end_well_before_forty_seconds() {
    use Bot::*;
    // two players playing the same way: a level round still has its end in sight, the whistle at 20 s
    // and the judge's at 26 s, never the old 40 s
    for bot in [Handler, Mash, Flail, Novice] {
        let r = many([Some(bot), Some(bot)], SEEDS, SECONDS);
        show(&format!("mirrored {bot:?}"), &r);
        assert!(r.rounds > 0, "{bot:?}: {r:?}");
        assert!(r.longest <= 27.0, "{bot:?} mirrored: {r:?}");
        assert!(r.draws == 0, "{bot:?} mirrored draws: {r:?}");
    }
}
