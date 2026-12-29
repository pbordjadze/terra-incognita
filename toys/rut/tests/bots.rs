//! Bots play whole matches of The Rut, headless (no GPU): `cargo test -p rut --release --test bots -- --nocapture`
//! prints the table. The thumbs are the kit playtest's (`check_playtest_games.rs`): idle, mash (8 taps a
//! second in the middle), tapper, holder, swiper and flail (all of those at random, a beginner trying
//! things), with the same start tap in the bottom seat when a match waits; and a sensible player, who
//! roars a breath after each roar ends and heaves a beat after each heave, as a person listening does.
//! "toy" is a seat no thumb plays (the toy's own side).
//!
//! It asserts what the game must be: the sensible player beats mash, idle and flail; mash, holder and idle
//! don't carry it; an idle seat never beats a flailing one; a beginner flailing beats the toy's side
//! sometimes; the bottom and top seats are even; rounds end before their cap with a winner.

use rut::duel::Phase as DPhase;
use rut::game::Game;
use toy_kit::rounds::Stage;
use toy_kit::{Phase, PointerEvent};

const SIZE: [f64; 2] = [390.0, 844.0];
const DT: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Thumb {
    Toy,
    Idle,
    Mash,
    Tapper,
    Holder,
    Swiper,
    Flail,
    Sensible,
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
}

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

impl Player {
    fn place(&self, g: &Game, rng: &mut Rng, middle: bool) -> [f64; 2] {
        let s = g.seats.seat(self.seat);
        if middle {
            return s.middle();
        }
        let [x, y, w, h] = s.rect;
        [x + w * rng.range(0.12, 0.88), y + h * rng.range(0.12, 0.88)]
    }

    fn gesture(&mut self, g: &Game, rng: &mut Rng, t: f64) -> Option<Down> {
        let kind = match self.thumb {
            Thumb::Flail => [Thumb::Mash, Thumb::Tapper, Thumb::Holder, Thumb::Swiper]
                [(rng.unit() * 4.0) as usize % 4],
            k => k,
        };
        self.ids += 1;
        let id = 1000 * (self.seat as u64 + 1) + self.ids % 1000;
        let (from, to, len, gap) = match kind {
            Thumb::Toy | Thumb::Idle | Thumb::Flail => return None,
            Thumb::Mash => {
                let p = self.place(g, rng, true);
                (p, p, 0.05, 0.075)
            }
            Thumb::Tapper => {
                let p = self.place(g, rng, false);
                (p, p, 0.08, rng.range(0.3, 0.7))
            }
            Thumb::Holder => {
                let p = self.place(g, rng, true);
                (p, p, 3.0, 0.1)
            }
            Thumb::Swiper => {
                let (a, b) = (self.place(g, rng, false), self.place(g, rng, false));
                (a, b, 1.0, rng.range(0.05, 0.4))
            }
            Thumb::Sensible => {
                let p = self.place(g, rng, true);
                // a roar, then the next when its breath is back; a heave, then the next a beat later
                let beat = if g.duel.phase == DPhase::Lock {
                    rng.range(0.52, 0.68)
                } else {
                    rng.range(0.98, 1.12)
                };
                (p, p, 0.08, beat - 0.08)
            }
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

#[derive(Default, Debug)]
struct Tally {
    won: [usize; 2],
    draws: usize,
    rounds: usize,
    lengths: Vec<f64>,
}

/// One bout: `seconds` of play with these thumbs in the bottom and top seats.
fn bout(thumbs: [Thumb; 2], seed: u64, seconds: f64) -> Tally {
    let mut g = Game::new(SIZE, seed);
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut players: Vec<Player> = (0..2)
        .filter(|&i| thumbs[i] != Thumb::Toy)
        .map(|i| Player {
            thumb: thumbs[i],
            seat: i,
            down: None,
            next: 0.5 + 0.1 * i as f64,
            ids: 0,
        })
        .collect();
    let mut tally = Tally::default();
    let mut start_tap = 0.3;
    let mut t = 0.0;
    while t < seconds {
        t += DT;
        g.update(t, DT);
        g.cues.clear();
        for (w, len) in g.played.drain(..) {
            tally.rounds += 1;
            tally.lengths.push(len);
            match w {
                Some(i) => tally.won[i] += 1,
                None => tally.draws += 1,
            }
        }
        let waiting = matches!(g.m.stage(), Stage::Ready | Stage::Won { .. });
        if waiting && t >= start_tap && players.iter().all(|p| p.down.is_none()) {
            let p = g.seats.seat(0).middle();
            g.pointer(&ev(999, Phase::Down, p, t));
            g.pointer(&ev(999, Phase::Up, p, t + DT));
            start_tap = t + 1.5;
        }
        for p in players.iter_mut() {
            if let Some(d) = &p.down {
                let k = ((t - d.t0) / (d.t1 - d.t0).max(1e-3)).clamp(0.0, 1.0);
                let at = [
                    d.from[0] + (d.to[0] - d.from[0]) * k,
                    d.from[1] + (d.to[1] - d.from[1]) * k,
                ];
                if t >= d.t1 {
                    g.pointer(&ev(d.id, Phase::Up, at, t));
                    p.down = None;
                } else if d.from != d.to {
                    g.pointer(&ev(d.id, Phase::Move, at, t));
                }
            } else if t >= p.next {
                if let Some(d) = p.gesture(&g, &mut rng, t) {
                    g.pointer(&ev(d.id, Phase::Down, d.from, t));
                    p.down = Some(d);
                }
            }
        }
    }
    tally
}

/// Many seeds of one pairing, summed.
fn many(thumbs: [Thumb; 2], seeds: u64) -> Tally {
    let mut all = Tally::default();
    for seed in 1..=seeds {
        let b = bout(thumbs, seed, 120.0);
        all.won[0] += b.won[0];
        all.won[1] += b.won[1];
        all.draws += b.draws;
        all.rounds += b.rounds;
        all.lengths.extend(b.lengths);
    }
    let mut l = all.lengths.clone();
    l.sort_by(|a, b| a.total_cmp(b));
    let median = l.get(l.len() / 2).copied().unwrap_or(0.0);
    println!(
        "{:>9} v {:<9} rounds {:4} won {:4} - {:<4} draws {:3} median round {:5.1}s longest {:5.1}s",
        format!("{:?}", thumbs[0]),
        format!("{:?}", thumbs[1]),
        all.rounds,
        all.won[0],
        all.won[1],
        all.draws,
        median,
        l.last().copied().unwrap_or(0.0)
    );
    all
}

/// The share of rounds seat 0 won of those won.
fn share(t: &Tally) -> f64 {
    t.won[0] as f64 / (t.won[0] + t.won[1]).max(1) as f64
}

#[test]
fn the_bots_play_it() {
    use Thumb::*;
    // (RUT_SEEDS=40 for a closer look at the sides)
    let seeds_env = std::env::var("RUT_SEEDS").ok().and_then(|s| s.parse().ok());
    let seeds: u64 = seeds_env.unwrap_or(12);
    let mut table = Vec::new();
    for th in [Idle, Mash, Tapper, Holder, Swiper, Flail, Sensible] {
        table.push(((th, Toy), many([th, Toy], seeds)));
    }
    for th in [Mash, Idle, Flail] {
        table.push(((Sensible, th), many([Sensible, th], seeds)));
        table.push(((th, Sensible), many([th, Sensible], seeds)));
    }
    table.push(((Idle, Flail), many([Idle, Flail], seeds)));
    table.push(((Flail, Idle), many([Flail, Idle], seeds)));
    for th in [Mash, Tapper, Flail, Sensible] {
        table.push(((th, th), many([th, th], seeds)));
    }
    let get = |a: Thumb, b: Thumb| &table.iter().find(|(k, _)| *k == (a, b)).unwrap().1;

    // the sensible player beats mash, idle and flail, from either seat
    for th in [Mash, Idle, Flail] {
        let (a, b) = (get(Sensible, th), get(th, Sensible));
        assert!(share(a) >= 0.8, "sensible v {th:?}: {a:?}");
        assert!(share(b) <= 0.2, "{th:?} v sensible: {b:?}");
    }
    // a dumb thumb doesn't carry it against the toy's side; a beginner trying things wins some
    for th in [Mash, Holder] {
        let t = get(th, Toy);
        assert!(share(t) <= 0.35, "{th:?} v toy: {t:?}");
    }
    let flail = get(Flail, Toy);
    assert!(share(flail) >= 0.25, "flail v toy: {flail:?}");
    assert!(share(get(Sensible, Toy)) >= 0.85, "sensible v toy");
    // an idle seat never beats a flailing one
    let (a, b) = (get(Idle, Flail), get(Flail, Idle));
    assert!(a.won[0] < a.won[1], "idle v flail: {a:?}");
    assert!(b.won[1] < b.won[0], "flail v idle: {b:?}");
    // the two seats are even with the same thumb in each
    for th in [Mash, Tapper, Flail, Sensible] {
        let t = get(th, th);
        let s = share(t);
        let n = (t.won[0] + t.won[1]) as f64;
        // within three standard errors of a fair coin
        let tol = 3.0 * (0.25 / n.max(1.0)).sqrt();
        assert!((s - 0.5).abs() <= tol.max(0.08), "{th:?} v {th:?}: {t:?}");
    }
    // rounds end, with a winner, inside the contest's cap, and most well before it
    let cap = rut::duel::ROAR_MAX + rut::duel::WALK_LEN + rut::duel::LOCK_MAX + 1.5;
    let (mut early, mut all) = (0, 0);
    for (k, t) in &table {
        assert_eq!(t.draws, 0, "{k:?} drew");
        for &l in &t.lengths {
            assert!(l <= cap, "{k:?}: a round of {l} s");
        }
        assert!(t.rounds > 0, "{k:?}: no rounds");
        let before = t.lengths.iter().filter(|&&l| l < cap - 1.6).count();
        println!(
            "{k:?}: {before} of {} rounds ended before the lock's time ran out",
            t.rounds
        );
        early += before;
        all += t.rounds;
    }
    assert!(
        early * 10 >= all * 8,
        "{early} of {all} rounds ended before the time"
    );
}
