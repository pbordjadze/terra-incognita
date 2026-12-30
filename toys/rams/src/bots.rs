//! Thumbs that play the duel headless, as the kit's playtest plays it (`<toy>-check playtest`), to keep
//! the game honest: idle (starts the match, then nothing), mash (taps in the half's middle eight times a
//! second), tapper (a tap somewhere every half second or so), holder (held three seconds at a time),
//! swiper (strokes of a second), flail (any of those at random, a newcomer trying things), and sensible (a
//! person who has read the rules: rears, waits up for an opening, meets a charge when up, and gets its
//! breath back when blown). A seat with no thumb is the ram's own mind. The tests (`cargo test -p rams`)
//! hold the numbers; `cargo run --release -p rams --example bots` prints the table.

use crate::duel::{Duel, LONGEST};
use crate::ledge::{Act, Ram};
use toy_kit::rounds::{Outcome, Stage};
use toy_kit::{Phase, PointerEvent};

/// A screen of an upright phone (points).
pub const SCREEN: [f64; 2] = [393.0, 852.0];
const DT: f64 = 1.0 / 120.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thumb {
    Idle,
    Mash,
    Tapper,
    Holder,
    Swiper,
    Flail,
    Sensible,
}

/// A small dice (xorshift).
struct Dice(u64);

impl Dice {
    fn unit(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
}

/// One thumb on one seat.
struct Player {
    thumb: Thumb,
    seat: usize,
    /// down now: its id, where, and when it lifts
    down: Option<(u64, [f64; 2], f64)>,
    next: f64,
    ids: u64,
    /// the sensible one's plan: up until, rest until, the time it saw an opening or a charge
    rest: f64,
    seen: Option<f64>,
    patience: f64,
    /// this hold is a quick go at an opening
    quick: bool,
}

impl Player {
    fn new(thumb: Thumb, seat: usize) -> Player {
        Player {
            thumb,
            seat,
            down: None,
            next: 0.6 + 0.1 * seat as f64,
            ids: 0,
            rest: 0.0,
            seen: None,
            patience: 1.0,
            quick: false,
        }
    }

    fn place(&self, d: &Duel, dice: &mut Dice, middle: bool) -> [f64; 2] {
        let s = d.seats.seat(self.seat);
        if middle {
            return s.middle();
        }
        let [x, y, w, h] = s.rect;
        [
            x + w * dice.range(0.12, 0.88),
            y + h * dice.range(0.12, 0.88),
        ]
    }

    fn event(&self, id: u64, phase: Phase, at: [f64; 2], t: f64) -> PointerEvent {
        PointerEvent {
            id,
            phase,
            x: at[0],
            y: at[1],
            t,
        }
    }

    /// The thumb's events at `t`.
    fn play(&mut self, d: &mut Duel, dice: &mut Dice, t: f64) {
        if self.thumb == Thumb::Sensible {
            return self.sensible(d, dice, t);
        }
        if let Some((id, at, lift)) = self.down {
            if t >= lift {
                d.pointer(&self.event(id, Phase::Up, at, t));
                self.down = None;
            }
            return;
        }
        if t < self.next || self.thumb == Thumb::Idle {
            return;
        }
        let kind = match self.thumb {
            Thumb::Flail => [Thumb::Mash, Thumb::Tapper, Thumb::Holder, Thumb::Swiper]
                [(dice.unit() * 4.0) as usize % 4],
            k => k,
        };
        let (at, len, gap) = match kind {
            Thumb::Mash => (self.place(d, dice, true), 0.05, 0.075),
            Thumb::Tapper => (self.place(d, dice, false), 0.08, dice.range(0.3, 0.7)),
            Thumb::Holder => (self.place(d, dice, true), 3.0, 0.1),
            _ => (self.place(d, dice, false), 1.0, dice.range(0.05, 0.4)),
        };
        self.ids += 1;
        let id = 1000 * (self.seat as u64 + 1) + self.ids;
        d.pointer(&self.event(id, Phase::Down, at, t));
        self.down = Some((id, at, t + len));
        self.next = t + len + gap;
    }

    /// A person who has read the rules, with a person's eyes (a fifth of a second to see a thing).
    fn sensible(&mut self, d: &mut Duel, dice: &mut Dice, t: f64) {
        let me = d.ledge.rams[self.seat];
        let other = d.ledge.rams[1 - self.seat];
        let playing = matches!(d.m.stage(), Stage::Playing { .. });
        let want = playing && self.wants(&me, &other, dice, t);
        match (self.down, want) {
            (None, true) => {
                self.ids += 1;
                let id = 1000 * (self.seat as u64 + 1) + self.ids;
                let at = self.place(d, dice, true);
                d.pointer(&self.event(id, Phase::Down, at, t));
                self.down = Some((id, at, f64::INFINITY));
                // a quick go at an opening, a longer run of its own
                self.patience = if self.quick {
                    0.36
                } else {
                    dice.range(0.6, 1.0)
                };
            }
            (Some((id, at, _)), false) => {
                d.pointer(&self.event(id, Phase::Up, at, t));
                self.down = None;
            }
            _ => {}
        }
    }

    fn wants(&mut self, me: &Ram, other: &Ram, dice: &mut Dice, t: f64) -> bool {
        let held = self.down.is_some();
        if other.act == Act::Run {
            // charged: lift (up, it meets the charge; down, it stands braced to take it)
            self.seen = None;
            return false;
        }
        let open = match other.act {
            Act::Back | Act::Reel => true,
            Act::Stand => !other.braced(),
            _ => false,
        };
        if held {
            if me.spent || !me.free() {
                return false;
            }
            if !me.loaded() {
                return true;
            }
            // up: go at an opening seen, or when its time's up
            if open {
                let seen = *self.seen.get_or_insert(t);
                if t - seen > 0.2 {
                    return false;
                }
            } else {
                self.seen = None;
            }
            return me.since < self.patience;
        }
        if me.act != Act::Stand || me.spent || me.wind < 0.35 {
            self.seen = None;
            return false;
        }
        if open || me.teetering() {
            // seen a fifth of a second later (or on its own lip): a quick rear and away
            let seen = *self.seen.get_or_insert(t);
            if t - seen > 0.2 {
                self.seen = None;
                self.quick = true;
                self.rest = t + dice.range(1.5, 3.0);
                return true;
            }
            return false;
        }
        self.seen = None;
        // nothing opens: now and then a long run of its own
        if t > self.rest {
            self.rest = t + dice.range(2.0, 3.5);
            self.quick = false;
            return true;
        }
        false
    }
}

/// What a match came to.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    /// rounds each seat won, and drawn
    pub won: [usize; 2],
    pub draws: usize,
    pub matches: [usize; 2],
    /// each round's length (s)
    pub lengths: Vec<f64>,
}

impl Tally {
    pub fn add(&mut self, o: &Tally) {
        for i in 0..2 {
            self.won[i] += o.won[i];
            self.matches[i] += o.matches[i];
        }
        self.draws += o.draws;
        self.lengths.extend_from_slice(&o.lengths);
    }

    pub fn rounds(&self) -> usize {
        self.won[0] + self.won[1] + self.draws
    }

    /// The share of decided rounds seat `i` won.
    pub fn share(&self, i: usize) -> f64 {
        let n = self.won[0] + self.won[1];
        if n == 0 {
            0.5
        } else {
            self.won[i] as f64 / n as f64
        }
    }

    pub fn median(&self) -> f64 {
        let mut l = self.lengths.clone();
        l.sort_by(f64::total_cmp);
        l.get(l.len() / 2).copied().unwrap_or(0.0)
    }

    pub fn longest(&self) -> f64 {
        self.lengths.iter().copied().fold(0.0, f64::max)
    }
}

/// One match (first to three) with these thumbs in seats 0 (bottom) and 1 (top), None the ram's own mind.
pub fn match_of(thumbs: [Option<Thumb>; 2], seed: u64) -> Tally {
    let mut d = Duel::seeded(SCREEN, seed.wrapping_add(11));
    let mut dice = Dice(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) | 1);
    let mut players: Vec<Player> = (0..2)
        .filter_map(|i| thumbs[i].map(|t| Player::new(t, i)))
        .collect();
    let mut tally = Tally::default();
    let mut t = 0.0;
    let mut started = false;
    let mut round_from = 0.0;
    let limit = 12.0 * LONGEST;
    let trace = std::env::var("TRACE").is_ok();
    while t < limit {
        t += DT;
        // every thumb's seat touches at the start (the first one starts the match, as a person's finger
        // does; an idle thumb has played its seat)
        if !started && t > 0.3 {
            for p in &players {
                let at = d.seats.seat(p.seat).middle();
                let e = |phase| PointerEvent {
                    id: 99 + p.seat as u64,
                    phase,
                    x: at[0],
                    y: at[1],
                    t,
                };
                d.pointer(&e(Phase::Down));
                d.pointer(&e(Phase::Up));
            }
            if players.is_empty() {
                d.m.touch(t);
            }
            started = true;
        }
        for p in players.iter_mut() {
            p.play(&mut d, &mut dice, t);
        }
        let before = d.m.stage();
        let r0 = d.ledge.rams;
        let told = d.step(t, DT);
        if trace {
            for e in &told.ledge {
                if let crate::ledge::Ev::Clash { slide, .. } = e {
                    eprintln!(
                        "{t:6.2} clash slide {slide:+.2} | 0: {:?} v {:.2} d {:.2} w {:.2} | 1: {:?} v {:.2} d {:.2} w {:.2}",
                        r0[0].act, r0[0].v, r0[0].d, r0[0].wind, r0[1].act, r0[1].v, r0[1].d, r0[1].wind
                    );
                }
                if let crate::ledge::Ev::Fell { ram } = e {
                    eprintln!("{t:6.2} fell {ram}");
                }
                if let crate::ledge::Ev::Quit { ram } = e {
                    eprintln!("{t:6.2} quit {ram}");
                }
            }
        }
        let after = d.m.stage();
        if let (Stage::Playing { .. }, false) = (before, matches!(after, Stage::Playing { .. })) {
            tally.lengths.push(t - round_from);
            match after {
                Stage::Point { outcome, .. } | Stage::Won { outcome, .. } => match outcome {
                    Outcome::Seat(i) if i < 2 => tally.won[i] += 1,
                    _ => tally.draws += 1,
                },
                _ => {}
            }
            if let Stage::Won {
                outcome: Outcome::Seat(i),
                ..
            } = after
            {
                tally.matches[i.min(1)] += 1;
                break;
            }
        }
        if !matches!(before, Stage::Playing { .. }) && matches!(after, Stage::Playing { .. }) {
            round_from = t;
        }
    }
    tally
}

/// Matches over seeds `1..=n`, and the same with the seats swapped (so a seat's bias can't favour a
/// thumb), the result in the order `thumbs` was given.
pub fn matches(thumbs: [Option<Thumb>; 2], n: u64) -> Tally {
    let mut all = Tally::default();
    for seed in 1..=n {
        all.add(&match_of(thumbs, seed));
        let mut swapped = match_of([thumbs[1], thumbs[0]], seed + 1000);
        swapped.won.swap(0, 1);
        swapped.matches.swap(0, 1);
        all.add(&swapped);
    }
    all
}
