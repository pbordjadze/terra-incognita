//! Bots play whole matches of the duel, headless (no GPU): `cargo test -p mudskippers --test bots --
//! --nocapture` prints the table. The thumbs are the kit playtest's (`check_playtest_games.rs`): idle (a
//! finger starts the match, then nothing), mash (8 taps a second in the seat's middle), tapper (a tap
//! somewhere in the seat twice a second), holder (one finger held 3 s in the middle, lifted and put back),
//! swiper (strokes across the seat, a second each), flail (any of those at random: a beginner trying
//! things); and sensible, a player who watches: answers his neighbour's coil with his own, lets go as the
//! other does, rests when he is dry and displays when the other is. `None` is the toy's own side.
//!
//! It holds the duel to: the sensible player beats every other thumb and the toy's side; idle never beats
//! flail; mash and holder lose to the toy's side, and a flailing beginner beats it sometimes; bottom and top
//! even; rounds end before the tide's last stand-off runs out, with a winner nearly always.

use mudskippers::duel::Duel;
use mudskippers::flat::{Act, COIL_FULL, SUDDEN_S, TIDE_S};
use mudskippers::sound::Hit;
use toy_kit::rounds::{Outcome, Stage};
use toy_kit::{Phase, PointerEvent};

const SIZE: [f64; 2] = [393.0, 852.0];
const DT: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Thumb {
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
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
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
    rng: Rng,
    /// sensible: when it means to act next (a person's reaction), and what it waits for
    wait: f64,
    lone: f64,
}

fn rect(d: &Duel, seat: usize) -> [f64; 4] {
    d.seats.seat(seat).rect
}

impl Player {
    fn place(&mut self, d: &Duel, middle: bool) -> [f64; 2] {
        let [x, y, w, h] = rect(d, self.seat);
        if middle {
            return [x + w * 0.5, y + h * 0.5];
        }
        [
            x + w * self.rng.range(0.12, 0.88),
            y + h * self.rng.range(0.12, 0.88),
        ]
    }

    fn id(&mut self) -> u64 {
        self.ids += 1;
        1000 * (self.seat as u64 + 1) + self.ids % 1000
    }

    /// A dumb thumb's next gesture (the kit's).
    fn gesture(&mut self, d: &Duel, t: f64) -> Option<Down> {
        let kind = match self.thumb {
            Thumb::Flail => [Thumb::Mash, Thumb::Tapper, Thumb::Holder, Thumb::Swiper]
                [(self.rng.f() * 4.0) as usize % 4],
            k => k,
        };
        let (from, to, len, gap) = match kind {
            Thumb::Idle | Thumb::Sensible => return None,
            Thumb::Mash => {
                let p = self.place(d, true);
                (p, p, 0.05, 0.075)
            }
            Thumb::Tapper => {
                let p = self.place(d, false);
                (p, p, 0.08, self.rng.range(0.3, 0.7))
            }
            Thumb::Holder => {
                let p = self.place(d, true);
                (p, p, 3.0, 0.1)
            }
            _ => {
                let (a, b) = (self.place(d, false), self.place(d, false));
                (a, b, 1.0, self.rng.range(0.05, 0.4))
            }
        };
        self.next = t + len + gap;
        Some(Down {
            id: self.id(),
            from,
            to,
            t0: t,
            t1: t + len,
        })
    }

    /// The sensible player: what it does now, watching the flat.
    fn sensible(&mut self, d: &Duel, t: f64) -> Option<(Phase, u64, [f64; 2])> {
        let me = d.flat.fish[self.seat];
        let them = d.flat.fish[1 - self.seat];
        let their_up = matches!(them.act, Act::Air { met: false, .. });
        if let Some(dn) = &self.down {
            let (id, p) = (dn.id, dn.from);
            let held = t - dn.t0;
            let coil = (held / COIL_FULL).min(1.0);
            // let go as he lets go (a person's reaction after), or at the full coil
            if their_up && coil > 0.45 {
                if self.wait.is_infinite() {
                    self.wait = t + self.rng.range(0.1, 0.22);
                }
            } else if coil >= 1.0 && self.wait.is_infinite() {
                self.wait = t + self.rng.range(0.0, 0.12);
            }
            if t >= self.wait || held > 1.25 {
                self.down = None;
                self.wait = f64::INFINITY;
                return Some((Phase::Up, id, p));
            }
            return None;
        }
        if !matches!(d.m.stage(), Stage::Playing { .. }) || me.act != Act::Sit {
            self.wait = f64::INFINITY;
            return None;
        }
        let coiling = matches!(them.act, Act::Coil { .. });
        let answer = coiling && me.breath > 0.35;
        let lone = !coiling && me.breath > 0.8 && (them.breath < 0.45 || t >= self.lone);
        if answer || lone {
            if self.wait.is_infinite() {
                self.wait = t + self.rng.range(0.15, 0.3);
            }
            if t >= self.wait {
                self.wait = f64::INFINITY;
                self.lone = t + self.rng.range(1.5, 3.5);
                let p = self.place(d, false);
                let id = self.id();
                self.down = Some(Down {
                    id,
                    from: p,
                    to: p,
                    t0: t,
                    t1: f64::INFINITY,
                });
                return Some((Phase::Down, id, p));
            }
        } else {
            self.wait = f64::INFINITY;
        }
        None
    }
}

#[derive(Default, Debug, Clone)]
struct Tally {
    won: [usize; 2],
    draws: usize,
    matches: [usize; 2],
    lengths: Vec<f64>,
    /// rounds each seat won while no finger had played it in the match (the toy's side was playing it)
    by_toy: [usize; 2],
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

/// A round's result, as the stage shows it on entering a result.
fn count(tally: &mut Tally, d: &Duel, stage: Stage, play_for: f64) {
    if let Stage::Point { outcome, .. } | Stage::Won { outcome, .. } = stage {
        tally.lengths.push(play_for);
        match outcome {
            Outcome::Seat(i) => {
                tally.won[i] += 1;
                if !d.human(i) {
                    tally.by_toy[i] += 1;
                }
            }
            _ => tally.draws += 1,
        }
        if let (Stage::Won { .. }, Outcome::Seat(i)) = (stage, outcome) {
            tally.matches[i] += 1;
        }
    }
}

/// One thumb's step.
fn play(p: &mut Player, d: &mut Duel, t: f64) {
    if p.thumb == Thumb::Sensible {
        if let Some((phase, id, at)) = p.sensible(d, t) {
            d.pointer(ev(id, phase, at, t));
        }
        return;
    }
    if let Some(dn) = &p.down {
        let k = ((t - dn.t0) / (dn.t1 - dn.t0).max(1e-3)).clamp(0.0, 1.0);
        let at = [
            dn.from[0] + (dn.to[0] - dn.from[0]) * k,
            dn.from[1] + (dn.to[1] - dn.from[1]) * k,
        ];
        if t >= dn.t1 {
            d.pointer(ev(dn.id, Phase::Up, at, t));
            p.down = None;
        } else if dn.from != dn.to {
            d.pointer(ev(dn.id, Phase::Move, at, t));
        }
    } else if t >= p.next {
        if let Some(dn) = p.gesture(d, t) {
            d.pointer(ev(dn.id, Phase::Down, dn.from, t));
            p.down = Some(dn);
        }
    }
}

/// One bout: a thumb (or the toy's side) in each seat, for `secs` seconds.
fn bout(thumbs: [Option<Thumb>; 2], seed: u64, secs: f64) -> Tally {
    let mut d = Duel::new(SIZE);
    let trace = std::env::var_os("MUD_TRACE").is_some();
    // (each thumb starts at its own moment, so two of the same kind aren't locked a fixed beat apart)
    let mut players: Vec<Player> = (0..2)
        .filter_map(|i| {
            thumbs[i].map(|thumb| {
                let mut rng = Rng(((seed * 7919 + i as u64 * 104_729 + 17)
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15))
                    | 1);
                let next = rng.range(0.4, 1.4);
                Player {
                    thumb,
                    seat: i,
                    down: None,
                    next,
                    ids: 0,
                    rng,
                    wait: f64::INFINITY,
                    lone: 0.0,
                }
            })
        })
        .collect();
    // the first seat a thumb plays starts each match, as a person's finger does
    let starter = if thumbs[0].is_some() { 0 } else { 1 };
    let mut tally = Tally::default();
    let mut t = 0.0;
    let mut start_tap = 0.3;
    let mut last = d.m.stage();
    let mut play_for = 0.0;
    while t < secs {
        t += DT;
        d.update(t, DT);
        if trace
            && d.hits
                .iter()
                .any(|h| matches!(h, Hit::Clap(_) | Hit::Leap(..)))
        {
            println!(
                "{t:.2} {:?} wall {:.3} sudden {:.1} {:?} | {:?} {:?}",
                d.m.stage(),
                d.flat.wall_to(),
                d.flat.sudden,
                d.hits,
                d.flat.fish[0].act,
                d.flat.fish[1].act
            );
        }
        d.hits.clear();
        d.haptics = 0;
        let stage = d.m.stage();
        if let Stage::Playing { for_s } = stage {
            play_for = for_s;
        }
        if std::mem::discriminant(&stage) != std::mem::discriminant(&last) {
            count(&mut tally, &d, stage, play_for);
        }
        last = stage;
        let waiting = match stage {
            Stage::Ready => true,
            Stage::Won { for_s, .. } => for_s > 1.3,
            _ => false,
        };
        if waiting && t >= start_tap && players.iter().all(|p| p.down.is_none()) {
            let p = d.seats.seat(starter).middle();
            d.pointer(ev(999, Phase::Down, p, t));
            d.pointer(ev(999, Phase::Up, p, t + DT));
            start_tap = t + 1.5;
        }
        for p in players.iter_mut() {
            play(p, &mut d, t);
        }
    }
    tally
}

fn many(thumbs: [Option<Thumb>; 2], seeds: u64, secs: f64) -> Tally {
    let mut all = Tally::default();
    for seed in 1..=seeds {
        let b = bout(thumbs, seed, secs);
        for i in 0..2 {
            all.won[i] += b.won[i];
            all.matches[i] += b.matches[i];
            all.by_toy[i] += b.by_toy[i];
        }
        all.draws += b.draws;
        all.lengths.extend(b.lengths);
    }
    all
}

fn name(t: Option<Thumb>) -> String {
    t.map_or("toy".into(), |t| format!("{t:?}").to_lowercase())
}

fn show(thumbs: [Option<Thumb>; 2], t: &Tally) {
    let mut l = t.lengths.clone();
    l.sort_by(f64::total_cmp);
    let med = l.get(l.len() / 2).copied().unwrap_or(0.0);
    let max = l.last().copied().unwrap_or(0.0);
    println!(
        "{:>8} v {:<8} rounds {:>3}-{:<3} draws {:>2}  matches {:>2}-{:<2} median round {:>4.1}s longest {:>4.1}s",
        name(thumbs[0]),
        name(thumbs[1]),
        t.won[0],
        t.won[1],
        t.draws,
        t.matches[0],
        t.matches[1],
        med,
        max
    );
}

const SEEDS: u64 = 40;
const SECS: f64 = 240.0;

fn run(a: Option<Thumb>, b: Option<Thumb>) -> Tally {
    let t = many([a, b], SEEDS, SECS);
    show([a, b], &t);
    t
}

use Thumb::*;

#[test]
fn the_sensible_player_beats_every_thumb_and_the_toy() {
    for other in [
        None,
        Some(Idle),
        Some(Mash),
        Some(Tapper),
        Some(Holder),
        Some(Swiper),
        Some(Flail),
    ] {
        let a = run(Some(Sensible), other);
        let b = run(other, Some(Sensible));
        let me = a.won[0] + b.won[1];
        let them = a.won[1] + b.won[0];
        assert!(
            me > 2 * them && me > 0,
            "sensible {me} rounds against {} {them}",
            name(other)
        );
    }
}

#[test]
fn dumb_thumbs_lose_to_the_toy_and_a_beginner_beats_it_sometimes() {
    for dumb in [Mash, Holder] {
        let t = run(Some(dumb), None);
        assert!(
            t.won[1] > 2 * t.won[0],
            "{dumb:?} took {} rounds to the toy's {}",
            t.won[0],
            t.won[1]
        );
    }
    let idle = run(Some(Idle), None);
    assert_eq!(idle.won[0] - idle.by_toy[0], 0, "an idle thumb won rounds");
    let flail = run(Some(Flail), None);
    let share = flail.won[0] as f64 / (flail.won[0] + flail.won[1]).max(1) as f64;
    assert!(
        (0.1..0.7).contains(&share),
        "a beginner took {share:.2} of rounds from the toy"
    );
}

#[test]
fn idle_never_beats_flail() {
    // (when flail's finger starts a match, the idle seat is no one's and the toy plays it: those rounds
    // are the toy's, not idle's)
    let t = run(Some(Idle), Some(Flail));
    let idle = t.won[0] - t.by_toy[0];
    println!(
        "  idle's own rounds {idle}, the toy's in idle's seat {}",
        t.by_toy[0]
    );
    assert_eq!(idle, 0, "an idle seat won rounds against flail");
    assert!(
        t.won[0] * 10 < t.won[1],
        "idle's seat {} v flail {}",
        t.won[0],
        t.won[1]
    );
}

#[test]
fn bottom_and_top_are_even() {
    let mut zero = 0;
    let mut decided = 0;
    for th in [Sensible, Flail, Mash, Swiper, Tapper] {
        let t = run(Some(th), Some(th));
        zero += t.won[0];
        decided += t.won[0] + t.won[1];
        let share = t.won[0] as f64 / (t.won[0] + t.won[1]).max(1) as f64;
        assert!(
            (0.3..=0.7).contains(&share),
            "{th:?} v itself: bottom took {share:.2}"
        );
    }
    let share = zero as f64 / decided.max(1) as f64;
    assert!(
        (0.42..=0.58).contains(&share),
        "bottom took {share:.2} of all"
    );
    // the toy's side is the same in either seat
    let a = run(Some(Sensible), None);
    let b = run(None, Some(Sensible));
    let (sa, sb) = (
        a.won[0] as f64 / (a.won[0] + a.won[1]).max(1) as f64,
        b.won[1] as f64 / (b.won[0] + b.won[1]).max(1) as f64,
    );
    assert!(
        (sa - sb).abs() < 0.15,
        "sensible took {sa:.2} below, {sb:.2} above"
    );
}

#[test]
fn rounds_end_with_a_winner() {
    let cap = TIDE_S + SUDDEN_S + 0.5;
    let mut rounds = 0;
    let mut draws = 0;
    for th in [
        [Some(Sensible), Some(Sensible)],
        [Some(Mash), Some(Mash)],
        [Some(Tapper), Some(Tapper)],
        [Some(Flail), Some(Flail)],
        [Some(Swiper), Some(Swiper)],
        [Some(Sensible), None],
    ] {
        let t = run(th[0], th[1]);
        rounds += t.lengths.len();
        draws += t.draws;
        for &l in &t.lengths {
            assert!(l <= cap, "a round ran {l:.1} s");
        }
    }
    assert!(rounds > 0);
    assert!(
        (draws as f64) < 0.08 * rounds as f64,
        "{draws} draws of {rounds} rounds"
    );
}

#[test]
#[ignore]
fn wide() {
    // more seeds for one pairing: `cargo test --release -p mudskippers --test bots wide -- --ignored --nocapture`
    for th in [Mash, Sensible, Flail, Swiper] {
        let mut all = Tally::default();
        for seed in 100..300 {
            let b = bout([Some(th), Some(th)], seed, SECS);
            for i in 0..2 {
                all.won[i] += b.won[i];
                all.matches[i] += b.matches[i];
            }
            all.draws += b.draws;
            all.lengths.extend(b.lengths);
        }
        show([Some(th), Some(th)], &all);
    }
}

#[test]
#[ignore]
fn trace() {
    // `MUD_TRACE=1 cargo test --release -p mudskippers --test bots trace -- --ignored --nocapture`
    let t = bout([Some(Mash), Some(Mash)], 1, 60.0);
    show([Some(Mash), Some(Mash)], &t);
}

/// Writes `plans/duel.json`: a match that goes back and forth (bottom, top, bottom, top, bottom), each
/// exchange both players holding at once, the stronger coiling longer and letting go first. It plays the
/// script on the duel at the film's own frame rate, so the plan's rounds come out as the film will show.
/// `cargo test --release -p mudskippers --test bots duel_plan -- --ignored --nocapture`
#[test]
#[ignore]
fn duel_plan() {
    let fps = 24.0;
    let dt = 1.0 / fps;
    let frame = |t: f64| ((t - 1e-9) * fps).ceil() / fps;
    let mut d = Duel::new(SIZE);
    let seat = |d: &Duel, i: usize| d.seats.seat(i).middle();
    // the round's winner, and the exchanges' stronger side in turn (the loser takes the first, after round 1)
    let script = [0usize, 1, 0, 1, 0];
    let mut events: Vec<String> = vec![r#"{"t": 1.0, "tap": "seat0"}"#.into()];
    let mut holds: Vec<(f64, usize, f64)> = Vec::new();
    let mut shots: Vec<f64> = vec![0.5, 2.6];
    let mut t = 0.0;
    let mut id = 10;
    let mut round = 0;
    let mut next_ex = f64::INFINITY;
    let mut ex = 0;
    let mut fingers: Vec<(u64, usize, f64)> = Vec::new();
    let mut last = d.m.stage();
    let mut first_clash = false;
    let mut end = 0.0;
    while t < 120.0 {
        t += dt;
        if (t - 1.0).abs() < dt * 0.5 {
            let p = seat(&d, 0);
            d.pointer(ev(1, Phase::Down, p, t));
            d.pointer(ev(1, Phase::Up, p, t));
        }
        // exchanges: due holds go down and come up
        if t + 1e-9 >= next_ex && round < script.len() {
            let w = script[round];
            let strong = if ex == 0 && round > 0 { 1 - w } else { w };
            let a = frame(t);
            for (who, start, len) in [(strong, a, 0.85), (1 - strong, a + 0.45, 0.3)] {
                holds.push((start, who, len));
                events.push(format!(
                    r#"{{"t": {start:.3}, "hold": "seat{who}", "for": {len}}}"#
                ));
            }
            ex += 1;
            next_ex = a + 2.8;
        }
        for &(start, who, len) in &holds {
            if (frame(start) - t).abs() < dt * 0.5 {
                id += 1;
                d.pointer(ev(id, Phase::Down, seat(&d, who), t));
                fingers.push((id, who, start + len));
            }
        }
        fingers.retain(|&(fid, who, up)| {
            if (frame(up) - t).abs() < dt * 0.5 {
                d.pointer(ev(fid, Phase::Up, seat(&d, who), t));
                false
            } else {
                true
            }
        });
        d.update(t, dt);
        if d.hits.iter().any(|h| matches!(h, Hit::Pop(_))) && first_clash {
            shots.push(t + 0.08);
            first_clash = false;
        }
        d.hits.clear();
        let stage = d.m.stage();
        if std::mem::discriminant(&stage) != std::mem::discriminant(&last) {
            match stage {
                Stage::Playing { .. } => {
                    next_ex = t + 0.6;
                    ex = 0;
                    first_clash = true;
                }
                Stage::Point { outcome, .. } => {
                    println!("{t:.2} round {} -> {outcome:?}", round + 1);
                    assert_eq!(outcome, Outcome::Seat(script[round]), "round {}", round + 1);
                    shots.push(t + 0.8);
                    round += 1;
                    next_ex = f64::INFINITY;
                }
                Stage::Won { outcome, .. } => {
                    println!("{t:.2} match -> {outcome:?}");
                    assert_eq!(outcome, Outcome::Seat(0));
                    shots.push(t + 1.5);
                    shots.push(t + 2.8);
                    end = t + 6.0;
                    break;
                }
                _ => {}
            }
        }
        last = stage;
    }
    assert!(end > 0.0, "the match didn't end");
    write_plan(&events, &shots, end);
}

/// The duel plan's file, from its events and shots.
fn write_plan(events: &[String], shots: &[f64], end: f64) {
    let shots: Vec<String> = shots.iter().map(|s| format!("{s:.2}")).collect();
    let json = format!(
        concat!(
            r#"{{"_": "Two of you, a match that goes back and forth: a tap starts it and the pohon beringin is drawn back on the count; in each exchange both halves hold at once, the stronger coils longer and lets go first, the other a moment late and lower. Bottom, top, bottom, top: the loser of each round takes its first stand-off. The bottom one wins 3-2 and is held up to the lamp, pressed sharp. Written by tests/bots.rs duel_plan.", "#,
            r#""size": [1179, 2556], "ppp": 3, "seconds": {secs:.0}, "fps": 24, "events": [{ev}], "#,
            r#""film": {{"from": 0.0, "to": {secs:.0}, "every": 0.041666667, "fingers": true}}, "shots": [{shots}], "audio": true}}"#,
            "\n"
        ),
        secs = end.ceil(),
        ev = events.join(", "),
        shots = shots.join(", ")
    );
    std::fs::write(
        concat!(env!("CARGO_MANIFEST_DIR"), "/plans/duel.json"),
        json,
    )
    .unwrap();
}

/// Untouched (Ready, and Terra's card) the two sides keep at it: leaps in every few seconds, a minute long.
#[test]
fn untouched_it_keeps_moving() {
    let mut d = Duel::new(SIZE);
    let mut t = 0.0;
    let mut leaps = [0usize; 12];
    while t < 60.0 {
        t += DT;
        d.update(t, DT);
        let n = d.hits.iter().filter(|h| matches!(h, Hit::Leap(..))).count();
        leaps[((t / 5.0) as usize).min(11)] += n;
        d.hits.clear();
    }
    println!("leaps each 5 s, untouched: {leaps:?}");
    assert!(leaps.iter().all(|&n| n >= 1), "{leaps:?}");
}
