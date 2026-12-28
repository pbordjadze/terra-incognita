//! The playtest's bots (check_playtest.rs): a game's seats played by thumbs of a few kinds, the match watched
//! through `rounds::watch`, so a toy needs nothing but its [`crate::rounds::Match`] to be tested.
//!
//! The thumbs, each in its own seat ([`crate::seats::Seats::facing`], as the toy lays them out on an upright
//! phone): **idle** (a finger starts the match and then does nothing), **mash** (taps in the seat's middle
//! eight times a second), **tapper** (a tap somewhere in the seat twice a second), **holder** (one finger held
//! in the middle, lifted and put back every three seconds), **swiper** (strokes across the seat, a second
//! each), **flail** (all of those at random: the nearest a bot comes to a beginner trying things). A seat no
//! thumb plays is the toy's own (the side that plays itself until a finger lands in it).
//!
//! What it asks:
//! - **Does input matter?** Each thumb against the toy's own side: an idle seat that wins rounds, or every thumb
//!   winning about as often, says the game barely listens to its players.
//! - **Does a dumb thumb win?** Mash or holder winning most rounds, and more than flail, is a game a hammering
//!   thumb beats.
//! - **Is one side ahead?** The same thumb in both seats, over several seeds: a seat winning far from half.
//! - **How long are rounds, and do they end?** A round of a second is over before it's read; one past a minute
//!   or a match with no round in two minutes is stuck.
//! - **Does it climb?** Together (the table against the game): how many rounds a thumb holds in a row, and
//!   whether later rounds are shorter (harder) or the same.
//!
//! What it can't: skill. These thumbs don't aim; a game whose skill is aiming shows here as "every thumb loses
//! to the toy's side" (fine) and only a person can say whether aiming feels good.

use super::*;
use crate::rounds::watch::{self, Kind, Seen};
use crate::rounds::{Outcome, Play};
use crate::seats::Seats;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Thumb {
    Idle,
    Mash,
    Tapper,
    Holder,
    Swiper,
    Flail,
}

const THUMBS: [Thumb; 6] = [
    Thumb::Idle,
    Thumb::Mash,
    Thumb::Tapper,
    Thumb::Holder,
    Thumb::Swiper,
    Thumb::Flail,
];

/// One finger a thumb has down: from, to, down at, lifting at.
struct Down {
    id: u64,
    from: [f64; 2],
    to: [f64; 2],
    t0: f64,
    t1: f64,
}

/// A thumb playing one seat.
struct Player {
    thumb: Thumb,
    seat: usize,
    down: Option<Down>,
    next: f64,
    ids: u64,
}

impl Player {
    fn place(&self, seats: &Seats, rng: &mut monkey::Rng, middle: bool) -> [f64; 2] {
        let s = seats.seat(self.seat);
        if middle {
            return s.middle();
        }
        let [x, y, w, h] = s.rect;
        [x + w * rng.range(0.12, 0.88), y + h * rng.range(0.12, 0.88)]
    }

    /// The next gesture this thumb makes, at `t`.
    fn gesture(&mut self, seats: &Seats, rng: &mut monkey::Rng, t: f64) -> Option<Down> {
        let kind = match self.thumb {
            Thumb::Flail => {
                [Thumb::Mash, Thumb::Tapper, Thumb::Holder, Thumb::Swiper][rng.below(4)]
            }
            k => k,
        };
        self.ids += 1;
        let id = 1000 * (self.seat as u64 + 1) + self.ids % 1000;
        let (from, to, len, gap) = match kind {
            Thumb::Idle => return None,
            Thumb::Mash => {
                let p = self.place(seats, rng, true);
                (p, p, 0.05, 0.075)
            }
            Thumb::Tapper => {
                let p = self.place(seats, rng, false);
                (p, p, 0.08, rng.range(0.3, 0.7))
            }
            Thumb::Holder => {
                let p = self.place(seats, rng, true);
                (p, p, 3.0, 0.1)
            }
            _ => {
                let (a, b) = (self.place(seats, rng, false), self.place(seats, rng, false));
                (a, b, 1.0, rng.range(0.05, 0.4))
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

/// One game of thumbs: a thumb for each seat (None: the toy's own side).
#[derive(Clone, Debug, Default, Serialize)]
pub struct Bout {
    pub thumbs: Vec<Option<Thumb>>,
    pub seed: u64,
    pub rounds: usize,
    /// Rounds each seat won, and drawn.
    pub won: Vec<usize>,
    pub draws: usize,
    pub matches: usize,
    /// Each round's length (seconds of play), in order.
    pub lengths: Vec<f64>,
    /// Together: held and lost, and the most held in a row.
    pub held: usize,
    pub lost: usize,
    pub best_run: u32,
    /// The longest stretch of play with no round's result (seconds).
    pub longest_open: f64,
    /// A game's own notes (`watch::note`): each word's count, and its runs (start to hit or end).
    pub notes: Vec<(String, usize)>,
    pub runs: Vec<Ran>,
}

/// One run of a game that notes its runs: how long, and how many of each other note came in it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Ran {
    pub seconds: f64,
    /// The ending note's value (a distance, a score).
    pub value: f64,
    pub nears: usize,
    /// A go that was won or lost (`"won"`, `"lost"`), None for a run that just ended.
    pub won: Option<bool>,
}

/// What the bots found of a game.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Played {
    pub players: usize,
    pub play: String,
    pub first_to: u32,
    pub bouts: Vec<Bout>,
    pub flags: Vec<String>,
}

fn bout<T: Toy>(
    gpu: &Gpu,
    name: &str,
    s: ([u32; 2], f64),
    (thumbs, runs): (&[Option<Thumb>], bool),
    seed: u64,
    seconds: f64,
) -> anyhow::Result<Bout> {
    SEED.store(seed, std::sync::atomic::Ordering::Relaxed);
    watch::start();
    let mut r = Rig::<T>::open(gpu, name, s, false)?;
    let seats = Seats::facing(thumbs.len(), r.size);
    let mut rng = monkey::Rng(seed ^ 0x9E37_79B9_7F4A_7C15);
    let mut players: Vec<Player> = thumbs
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            t.map(|thumb| Player {
                thumb,
                seat: i,
                down: None,
                next: 0.5 + 0.1 * i as f64,
                ids: 0,
            })
        })
        .collect();
    let mut seen: Vec<Seen> = Vec::new();
    let mut notes: Vec<(f64, &'static str, f64)> = Vec::new();
    let mut start_tap = 0.3;
    let mut next_draw = 0.0;
    while r.t < seconds {
        r.step();
        seen.extend(watch::take());
        let fresh = crate::watch::take_notes();
        let ended = fresh
            .iter()
            .any(|n| matches!(n.0, "hit" | "end" | "won" | "lost"));
        notes.extend(fresh.into_iter().map(|(w, v)| (r.t, w, v)));
        // the match waiting (Ready, or a winner standing): the first seat's finger starts it, as a person's
        // does; a game of runs, once at the start and after each run ends (the toy's own pilot otherwise)
        let waiting = if runs {
            if ended {
                start_tap = r.t + 0.6;
            }
            start_tap.is_finite()
        } else {
            seen.last()
                .is_none_or(|x| matches!(x.stage, Kind::Ready | Kind::Won(_)))
        };
        if waiting && r.t >= start_tap && players.iter().all(|p| p.down.is_none()) {
            let p = seats.seat(0).middle();
            r.finger(999, Phase::Down, p);
            r.step();
            r.step();
            r.finger(999, Phase::Up, p);
            start_tap = if runs { f64::INFINITY } else { r.t + 1.5 };
        }
        for p in players.iter_mut() {
            if let Some(d) = &p.down {
                let k = ((r.t - d.t0) / (d.t1 - d.t0).max(1e-3)).clamp(0.0, 1.0);
                let at = [
                    d.from[0] + (d.to[0] - d.from[0]) * k,
                    d.from[1] + (d.to[1] - d.from[1]) * k,
                ];
                if r.t >= d.t1 {
                    r.finger(d.id, Phase::Up, at);
                    p.down = None;
                } else if d.from != d.to {
                    r.finger(d.id, Phase::Move, at);
                }
            } else if r.t >= p.next {
                if let Some(d) = p.gesture(&seats, &mut rng, r.t) {
                    r.finger(d.id, Phase::Down, d.from);
                    p.down = Some(d);
                }
            }
        }
        if r.t >= next_draw {
            // (a frame now and then: a toy that does some of its work as it draws still does it)
            next_draw += 0.5;
            let _ = r.frame();
        }
    }
    seen.extend(watch::stop());
    notes.extend(
        crate::watch::take_notes()
            .into_iter()
            .map(|(w, v)| (r.t, w, v)),
    );
    if std::env::var_os("PLAYTEST_SEEN").is_some() {
        for w in &seen {
            eprintln!("{:8.2} {:?} {:?} round {}", w.t, w.stage, w.scores, w.round);
        }
    }
    let mut b = tally(thumbs, seed, &seen, r.t);
    count_notes(&mut b, &notes);
    Ok(b)
}

fn count_notes(b: &mut Bout, notes: &[(f64, &'static str, f64)]) {
    let mut words: Vec<(String, usize)> = Vec::new();
    let mut began = 0.0;
    let mut nears = 0;
    for &(t, w, v) in notes {
        match words.iter_mut().find(|x| x.0 == w) {
            Some(x) => x.1 += 1,
            None => words.push((w.to_string(), 1)),
        }
        match w {
            "start" => {
                began = t;
                nears = 0;
            }
            "near" => nears += 1,
            "hit" | "end" | "won" | "lost" => {
                b.runs.push(Ran {
                    seconds: t - began,
                    value: v,
                    nears,
                    won: match w {
                        "won" => Some(true),
                        "lost" => Some(false),
                        _ => None,
                    },
                });
                began = t;
                nears = 0;
            }
            _ => {}
        }
    }
    b.notes = words;
}

fn tally(thumbs: &[Option<Thumb>], seed: u64, seen: &[Seen], end: f64) -> Bout {
    let n = thumbs.len();
    let mut b = Bout {
        thumbs: thumbs.to_vec(),
        seed,
        won: vec![0; n],
        ..Bout::default()
    };
    let mut playing_since: Option<f64> = None;
    for w in seen {
        match w.stage {
            Kind::Playing => {
                playing_since.get_or_insert(w.t);
            }
            Kind::Point(o) | Kind::Won(o) => {
                if let Some(t0) = playing_since.take() {
                    b.rounds += 1;
                    b.lengths.push(w.t - t0);
                    match o {
                        Outcome::Seat(i) if i < n => b.won[i] += 1,
                        Outcome::Draw => b.draws += 1,
                        Outcome::Table { held: true } => b.held += 1,
                        Outcome::Table { held: false } => b.lost += 1,
                        _ => {}
                    }
                }
                if matches!(w.stage, Kind::Won(_)) {
                    b.matches += 1;
                }
            }
            _ => {}
        }
        b.best_run = b.best_run.max(w.held.1);
    }
    if let Some(t0) = playing_since {
        b.longest_open = end - t0;
    }
    let longest = b.lengths.iter().cloned().fold(0.0, f64::max);
    b.longest_open = b.longest_open.max(longest);
    b
}

/// The bouts a game of this shape gets.
fn plan(players: usize, play: Play) -> Vec<Vec<Option<Thumb>>> {
    let mut v = Vec::new();
    if play == Play::Together {
        for t in THUMBS {
            v.push(vec![Some(t); players]);
        }
        return v;
    }
    // each thumb in the first seat against the toy's own sides
    for t in THUMBS {
        let mut s = vec![None; players];
        s[0] = Some(t);
        v.push(s);
    }
    // and in the last seat, the first the toy's (its finger only starting the match)
    if players >= 2 {
        let mut s = vec![Some(Thumb::Idle); 1];
        s.extend(vec![None; players - 2]);
        s.push(Some(Thumb::Flail));
        v.push(s);
    }
    // the same thumb in every seat
    for t in [Thumb::Mash, Thumb::Tapper, Thumb::Flail] {
        v.push(vec![Some(t); players]);
    }
    v
}

pub(super) fn play<T: Toy>(
    gpu: &Gpu,
    name: &str,
    s: ([u32; 2], f64),
    seeds: &[u64],
    seconds: f64,
    force_runs: bool,
) -> anyhow::Result<Option<Played>> {
    // is it a game? a match seen within a few seconds and a touch
    watch::start();
    let mut r = Rig::<T>::open(gpu, name, s, false)?;
    let mid = [r.size[0] * 0.5, r.size[1] * 0.75];
    for i in 0..180 {
        r.step();
        if i == 30 {
            r.finger(7, Phase::Down, mid);
        } else if i == 34 {
            r.finger(7, Phase::Up, mid);
        }
    }
    drop(r);
    let noted = !crate::watch::take_notes().is_empty();
    let first = watch::stop().into_iter().next();
    if first.is_none() && !noted && !force_runs {
        return Ok(None);
    }
    let runs = first.is_none();
    let (players, play) = first
        .as_ref()
        .map(|f| (f.players, f.play))
        .unwrap_or((1, Play::Together));
    let mut p = Played {
        players,
        play: if runs {
            "runs (notes)".into()
        } else {
            format!("{play:?}")
        },
        first_to: first.map(|f| f.first_to).unwrap_or(0),
        ..Played::default()
    };
    for thumbs in plan(players, play) {
        for &seed in seeds {
            p.bouts
                .push(bout::<T>(gpu, name, s, (&thumbs, runs), seed, seconds)?);
        }
    }
    p.flags = if runs {
        judge_runs(&p)
    } else {
        judge(&p, play)
    };
    Ok(Some(p))
}

/// A game of runs: how long a run lasts by thumb, and whether steering matters.
fn judge_runs(p: &Played) -> Vec<String> {
    let mut f = Vec::new();
    let mean = |t: Thumb| -> Option<(f64, usize)> {
        let r: Vec<f64> = p
            .bouts
            .iter()
            .filter(|b| b.thumbs[0] == Some(t))
            .flat_map(|b| b.runs.iter().map(|r| r.seconds))
            .collect();
        (!r.is_empty()).then(|| (r.iter().sum::<f64>() / r.len() as f64, r.len()))
    };
    let all: Vec<String> = THUMBS
        .iter()
        .map(|&t| match mean(t) {
            Some((m, n)) => format!("{t:?} {m:.0} s ({n} runs)"),
            None => format!("{t:?} never ended a run"),
        })
        .collect();
    f.push(format!("run length by thumb: {}", all.join(", ")));
    let wins = |t: Thumb| -> Option<(f64, usize)> {
        let w: Vec<bool> = p
            .bouts
            .iter()
            .filter(|b| b.thumbs[0] == Some(t))
            .flat_map(|b| b.runs.iter().filter_map(|r| r.won))
            .collect();
        (!w.is_empty()).then(|| {
            (
                w.iter().filter(|x| **x).count() as f64 / w.len() as f64,
                w.len(),
            )
        })
    };
    let shares: Vec<(Thumb, f64, usize)> = THUMBS
        .iter()
        .filter_map(|&t| wins(t).map(|(s, n)| (t, s, n)))
        .collect();
    if !shares.is_empty() {
        let l: Vec<String> = shares
            .iter()
            .map(|(t, s, n)| format!("{t:?} {:.0}% of {n}", s * 100.0))
            .collect();
        f.push(format!("goes won by thumb: {}", l.join(", ")));
        for (t, s, _) in &shares {
            if *t == Thumb::Idle && *s >= 0.25 {
                f.push(format!(
                    "an idle thumb wins {:.0}% of its goes: it solves itself",
                    s * 100.0
                ));
            } else if *t != Thumb::Idle && *s >= 0.6 {
                f.push(format!(
                    "random {t:?} wins {:.0}% of its goes: too easy, or no thought needed",
                    s * 100.0
                ));
            }
        }
    }
    let lens: Vec<f64> = THUMBS[1..]
        .iter()
        .filter_map(|&t| mean(t).map(|m| m.0))
        .collect();
    if let Some(lo) = lens.iter().cloned().reduce(f64::min) {
        if lo < 3.0 {
            f.push(format!(
                "some thumb's runs end in {lo:.1} s on average: over before it's read"
            ));
        }
    }
    if mean(Thumb::Idle).is_none() && lens.is_empty() {
        f.push("no run ended in any bout: nothing here can lose".into());
    }
    f
}

fn label(t: &[Option<Thumb>]) -> String {
    t.iter()
        .map(|x| {
            x.map(|t| format!("{t:?}").to_lowercase())
                .unwrap_or("toy".into())
        })
        .collect::<Vec<_>>()
        .join(" v ")
}

/// A thumb's share of the rounds it played in the first seat against the toy's sides (None: no rounds).
fn share_vs_toy(p: &Played, t: Thumb) -> Option<(f64, usize)> {
    let (mut won, mut all) = (0, 0);
    for b in &p.bouts {
        if b.thumbs[0] == Some(t) && b.thumbs[1..].iter().all(|x| x.is_none()) {
            won += b.won[0];
            all += b.rounds;
        }
    }
    (all > 0).then(|| (won as f64 / all as f64, all))
}

fn median(v: &mut [f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(v[v.len() / 2])
}

fn judge(p: &Played, play: Play) -> Vec<String> {
    let mut f = Vec::new();
    let rounds: usize = p.bouts.iter().map(|b| b.rounds).sum();
    if rounds == 0 {
        f.push(
            "no round came out in any bout: the match never got going under these thumbs".into(),
        );
        return f;
    }
    judge_lengths(p, &mut f);
    if play == Play::Together {
        judge_together(p, &mut f);
    } else {
        judge_vs_toy(p, &mut f);
        judge_sides(p, &mut f);
    }
    f
}

/// Rounds over too fast, dragging, or stuck open.
fn judge_lengths(p: &Played, f: &mut Vec<String>) {
    let mut lengths: Vec<f64> = p.bouts.iter().flat_map(|b| b.lengths.clone()).collect();
    if let Some(m) = median(&mut lengths) {
        if m < 2.0 {
            f.push(format!("rounds are over fast: median {m:.1} s"));
        } else if m > 45.0 {
            f.push(format!("rounds drag: median {m:.0} s"));
        }
    }
    for b in p.bouts.iter().filter(|b| b.longest_open > 90.0) {
        f.push(format!(
            "{} (seed {}): a round open {:.0} s",
            label(&b.thumbs),
            b.seed,
            b.longest_open
        ));
    }
}

/// The table against the game: how long it holds, and whether it ever loses.
fn judge_together(p: &Played, f: &mut Vec<String>) {
    let runs: Vec<String> = p
        .bouts
        .iter()
        .map(|b| format!("{} best {}", label(&b.thumbs[..1]), b.best_run))
        .collect();
    f.push(format!(
        "together, the most held in a row: {}",
        runs.join(", ")
    ));
    if p.bouts.iter().all(|b| b.lost == 0 && b.held > 0) {
        f.push("no thumb ever lost a round, idle included: it doesn't get hard".into());
    }
    if let Some(b) = p.bouts.iter().find(|b| b.thumbs[0] == Some(Thumb::Idle)) {
        if b.held > 0 {
            f.push(format!(
                "an idle table held {} rounds: holding needs no one",
                b.held
            ));
        }
    }
}

/// Each thumb against the toy's own sides: idle winning, a dumb thumb carrying it, every thumb alike.
fn judge_vs_toy(p: &Played, f: &mut Vec<String>) {
    if let Some((s, n)) = share_vs_toy(p, Thumb::Idle) {
        if s >= 0.25 {
            f.push(format!(
                "an idle thumb wins {:.0}% of {n} rounds against the toy's side",
                s * 100.0
            ));
        }
    }
    let shares: Vec<(Thumb, f64)> = THUMBS[1..]
        .iter()
        .filter_map(|&t| share_vs_toy(p, t).map(|(s, _)| (t, s)))
        .collect();
    let flail = shares
        .iter()
        .find(|x| x.0 == Thumb::Flail)
        .map(|x| x.1)
        .unwrap_or(0.0);
    for &(t, s) in &shares {
        if matches!(t, Thumb::Mash | Thumb::Holder) && s >= 0.75 && s >= flail {
            f.push(format!(
                "{t:?} wins {:.0}% against the toy's side: a dumb thumb carries it",
                s * 100.0
            ));
        }
    }
    if shares.len() < 3 {
        return;
    }
    let (lo, hi) = shares
        .iter()
        .fold((1.0f64, 0.0f64), |(l, h), x| (l.min(x.1), h.max(x.1)));
    if hi == 0.0 {
        f.push("no bot thumb ever beat the toy's side: winning needs aim (fine for a game of skill; a person should check the first win comes soon enough)".into());
    } else if hi - lo < 0.15 {
        f.push(format!(
            "every thumb wins about as often ({:.0}-{:.0}%): what you do barely changes who wins",
            lo * 100.0,
            hi * 100.0
        ));
    }
}

/// A seat ahead with the same thumb in every seat, and an idle seat beating a flailing one.
fn judge_sides(p: &Played, f: &mut Vec<String>) {
    let (mut w0, mut all) = (0usize, 0usize);
    let mirrored =
        |b: &&Bout| b.thumbs.len() > 1 && b.thumbs.iter().all(|t| t.is_some() && *t == b.thumbs[0]);
    for b in p.bouts.iter().filter(mirrored) {
        w0 += b.won[0];
        all += b.won.iter().sum::<usize>();
    }
    let fair = 1.0 / p.players.max(1) as f64;
    if all >= 10 {
        let s = w0 as f64 / all as f64;
        if (s - fair).abs() > 0.2 {
            f.push(format!(
                "the first seat wins {:.0}% of {all} rounds with the same thumb in every seat (fair is {:.0}%)",
                s * 100.0,
                fair * 100.0
            ));
        }
    }
    let (mut idle, mut flail) = (0usize, 0usize);
    for b in p.bouts.iter().filter(|b| {
        b.thumbs.first() == Some(&Some(Thumb::Idle)) && b.thumbs.last() == Some(&Some(Thumb::Flail))
    }) {
        idle += b.won[0];
        flail += b.won.last().copied().unwrap_or(0);
    }
    if idle + flail >= 6 && idle > flail * 2 {
        f.push(format!(
            "an idle seat beats a flailing one {idle}-{flail}: a newcomer trying things loses to one who stops"
        ));
    }
}

pub(super) fn say(p: &Played) {
    println!(
        "  game: {} seats, {}, first to {}",
        p.players, p.play, p.first_to
    );
    for b in &p.bouts {
        let mut l = b.lengths.clone();
        println!(
            "    {:28} seed {} rounds {:3} won {:?} draws {} matches {} median round {} best run {}",
            label(&b.thumbs),
            b.seed,
            b.rounds,
            b.won,
            b.draws,
            b.matches,
            median(&mut l).map(|m| format!("{m:.1}s")).unwrap_or("-".into()),
            b.best_run
        );
        if !b.notes.is_empty() {
            let r: Vec<String> = b
                .runs
                .iter()
                .take(8)
                .map(|r| format!("{:.0}s/{}", r.seconds, r.nears))
                .collect();
            println!("      notes {:?} runs (s/nears) {}", b.notes, r.join(" "));
        }
    }
}
