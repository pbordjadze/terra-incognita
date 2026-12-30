//! The round, passed between players: each player pours one glass (`pour.rs`), then it is lifted and
//! shown and laid at their place on the tray, and the pot moves over to the next player's empty glass.
//! Four glasses kept, or one left untouched (set out empty and dry), end the round: the glasses are
//! lined up side by side, then the tray is cleared for the next.
//! Left alone, the host pours his own glass and pours it back into the pot to mix, again and again
//! (the attract mode; nothing of his is kept).

use crate::pour::{capacity, flow, Glass, Pour, Rules, Stain, H_MAX, H_MIN};

/// The rules a reader can switch off (the info sheet's switches).
pub const RULES: [&str; 3] = [
    "A falling stream draws in air",
    "A thin stream breaks into beads",
    "The glass sings higher as it fills",
];
pub const PLAYERS: usize = 4;
/// How long a served glass is shown before it is laid at its place (s).
pub const SERVE: f32 = 3.6;
/// How long the player's glass takes to slide in under the spout (s).
pub const SWAP: f32 = 0.45;
/// How long a pour must have stopped before the glass is served (s), and how full it must be.
const DONE_AFTER: f32 = 1.1;
const DONE_FULL: f32 = 0.35;
/// How long an empty glass waits for its player before the host pours his own again (s).
const WAIT: f32 = 10.0;
/// How long a glass waits once others are kept: left untouched, it is set out empty and the round ends (s).
pub const ENDS_AFTER: f32 = 8.0;
/// The round's end: the glasses lined up side by side, then taken away (s).
pub const LINEUP: f32 = 5.0;
/// How soon in the line-up a touch or a tilt starts the next round (s).
const LINEUP_SKIP: f32 = 1.2;
/// Where the pot is held over a glass waiting for its player (cm above the rim).
const WAITING_HEIGHT: f32 = 14.0;
/// How fast the arm lifts and lowers the pot (cm/s), and how quickly the tip follows (s).
const ARM: f32 = 90.0;
const WRIST: f32 = 0.07;

/// What the reader's hand asks of the pot: tip 0..1, the spout's height (cm above the rim).
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub tip: f32,
    pub height: f32,
}

/// A served glass, kept at its player's place.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    pub tea: f32,
    pub foam: f32,
    pub spilled: f32,
    pub stains: Vec<Stain>,
}

impl Mark {
    /// How good a glass it is, for the sprig of mint on the best: the head (mm) on a glass filled at
    /// least two-thirds, less a mm for each 2 ml spilled.
    pub fn score(&self) -> f32 {
        let g = Glass {
            tea: self.tea,
            foam: self.foam,
            ..Default::default()
        };
        let full = (g.full() / 0.66).clamp(0.0, 1.0);
        g.head() * 10.0 * full - self.spilled * 0.5
    }
    pub fn glass(&self, player: usize) -> Glass {
        Glass {
            tea: self.tea,
            foam: self.foam,
            spilled: self.spilled,
            rising: 0.0,
            player: Some(player),
        }
    }
}

/// The host's own pour, step by step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Host {
    /// pouring from high
    Pour,
    /// a breath, the glass full
    Hold,
    /// the glass lifted and poured back into the pot (to mix)
    Back,
    /// the empty glass set down
    Rest,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// The host pours his own glass, `t` seconds into this step.
    Host(Host, f32),
    /// A player's glass sliding in under the spout (the host's lifted away).
    Swap(f32),
    /// A player pouring: seconds since the stream last ran.
    Pour { quiet: f32, poured: bool },
    /// The glass lifted and shown, `t` seconds in.
    Serve(f32),
    /// The next player's empty glass waits at their place, the pot held over it.
    Wait(f32),
    /// The round over: every glass lined up side by side, `t` seconds in, then the next round.
    Done(f32),
}

/// What happened this step, for the sound and the hand (`Ended`: the round over, the glasses lined up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happened {
    Claimed,
    Started,
    Served { score: f32 },
    Kept { player: usize },
    Back,
    Ended,
}

pub struct Tea {
    pub pour: Pour,
    pub glass: Glass,
    /// the host's glass going away as a player's comes in
    pub leaving: Option<Glass>,
    pub phase: Phase,
    pub marks: [Option<Mark>; PLAYERS],
    pub next: usize,
    pub on: [bool; 3],
    pub happened: Vec<Happened>,
    /// The glass being served: how good it is (`Mark::score`), and whether it is the best yet (it takes
    /// the sprig of mint).
    pub served: f32,
    pub crowned: bool,
    /// Rounds played (a counter the lib watches to take the phone's level afresh).
    pub round: u32,
    /// How far the pot has moved over to the glass waiting at its player's place (0 at the middle, 1
    /// over the place).
    pub over: f32,
    /// The player whose glass was left untouched and set out empty, at the round's end.
    pub untouched: Option<usize>,
    pub t: f32,
    seed: u32,
}

impl Tea {
    pub fn new(seed: u32) -> Tea {
        let mut tea = Tea {
            pour: Pour::new(seed),
            glass: Glass::new(None),
            leaving: None,
            phase: Phase::Host(Host::Pour, 0.0),
            marks: Default::default(),
            next: 0,
            on: [true; 3],
            happened: Vec::with_capacity(8),
            served: 0.0,
            crowned: false,
            round: 0,
            over: 0.0,
            untouched: None,
            t: 0.0,
            seed: seed | 1,
        };
        tea.pour.height = 30.0;
        tea
    }

    pub fn rules(&self) -> Rules {
        Rules {
            air: self.on[0],
            beads: self.on[1],
        }
    }

    /// Whether a player holds the pot now.
    pub fn playing(&self) -> bool {
        matches!(self.phase, Phase::Swap(_) | Phase::Pour { .. })
    }

    /// The reader's tilt or touch takes the pot (from the host, or for the glass waiting).
    pub fn claim(&mut self) {
        match self.phase {
            Phase::Host(..) => {
                let host = std::mem::replace(&mut self.glass, Glass::new(Some(self.next)));
                self.leaving = Some(host);
                self.pour.clear();
                // the host's stream stops as the pot changes hands (it runs again once the glass is in)
                self.pour.q = 0.0;
                self.phase = Phase::Swap(0.0);
                self.round = self.round.wrapping_add(1);
                self.happened.push(Happened::Claimed);
            }
            Phase::Wait(_) => {
                // the glass is brought in from its player's place, the pot coming back with it
                self.phase = Phase::Swap(0.0);
                self.round = self.round.wrapping_add(1);
                self.happened.push(Happened::Claimed);
            }
            Phase::Done(t) if t > LINEUP_SKIP => {
                self.restart();
                self.claim();
            }
            _ => {}
        }
    }

    /// The hand eases toward what is asked: the tip quickly, the height at an arm's pace.
    fn move_pot(&mut self, dt: f32, hand: Hand) {
        let k = 1.0 - (-dt / WRIST).exp();
        let tip = hand.tip.clamp(0.0, 1.0);
        self.pour.tip += (tip - self.pour.tip) * k;
        let h = hand.height.clamp(H_MIN, H_MAX);
        let d = (h - self.pour.height).clamp(-ARM * dt, ARM * dt);
        self.pour.height += d;
    }

    /// One step: the reader's hand (None: nobody's asking anything of the pot now).
    pub fn step(&mut self, dt: f32, hand: Option<Hand>) {
        if dt.is_nan() || dt <= 0.0 {
            return;
        }
        self.t += dt;
        let to = if matches!(self.phase, Phase::Wait(_)) {
            1.0
        } else {
            0.0
        };
        self.over += (to - self.over).clamp(-dt / SWAP, dt / SWAP);
        match self.phase {
            Phase::Host(step, t) => self.host(dt, step, t + dt),
            Phase::Swap(t) => {
                self.steer(dt, hand);
                self.phase = if t + dt >= SWAP {
                    self.leaving = None;
                    Phase::Pour {
                        quiet: 0.0,
                        poured: false,
                    }
                } else {
                    Phase::Swap(t + dt)
                };
            }
            Phase::Pour { quiet, poured } => self.pouring(dt, hand, quiet, poured),
            Phase::Serve(t) => {
                self.settle(dt);
                let t = t + dt;
                if t >= SERVE {
                    self.keep();
                } else {
                    self.phase = Phase::Serve(t);
                }
            }
            Phase::Wait(t) => {
                // with no hand on the phone the pot stays upright, lowered over the glass that waits
                let h = hand.unwrap_or(Hand {
                    tip: 0.0,
                    height: WAITING_HEIGHT,
                });
                self.move_pot(dt, h);
                let t = t + dt;
                let kept = self.marks.iter().any(|m| m.is_some());
                if kept && t > ENDS_AFTER {
                    // the player never came: their glass is set out empty and dry, and the round ends
                    let player = self.glass.player.unwrap_or(self.next) % PLAYERS;
                    self.marks[player] = Some(Mark::default());
                    self.untouched = Some(player);
                    self.end();
                } else if !kept && t > WAIT {
                    // nobody has played: the host pours his own again
                    self.glass = Glass::new(None);
                    self.pour.clear();
                    self.phase = Phase::Host(Host::Rest, 0.0);
                } else {
                    self.phase = Phase::Wait(t);
                }
            }
            Phase::Done(t) => {
                self.move_pot(
                    dt,
                    Hand {
                        tip: 0.0,
                        height: 30.0,
                    },
                );
                let t = t + dt;
                if t >= LINEUP {
                    self.restart();
                } else {
                    self.phase = Phase::Done(t);
                }
            }
        }
    }

    /// The round is over: every glass is lined up side by side.
    fn end(&mut self) {
        self.glass = Glass::new(None);
        self.pour.clear();
        self.happened.push(Happened::Ended);
        self.phase = Phase::Done(0.0);
    }

    /// The next round, at once: the tray cleared, the first player's empty glass waiting.
    fn restart(&mut self) {
        self.clear_marks();
        self.untouched = None;
        self.glass = Glass::new(Some(0));
        self.pour.clear();
        self.phase = Phase::Wait(0.0);
    }

    /// A player pouring: the glass is served once the stream has stopped a moment on a glass full
    /// enough, or after a long pause, a big spill, or at the brim.
    fn pouring(&mut self, dt: f32, hand: Option<Hand>, quiet: f32, poured: bool) {
        let rules = self.rules();
        let was = self.pour.q > 0.5;
        self.steer(dt, hand);
        self.pour.step(dt, &mut self.glass, rules);
        let running = self.pour.q > 0.5;
        if running && !was {
            self.happened.push(Happened::Started);
        }
        let poured = poured || running;
        let quiet = if running { 0.0 } else { quiet + dt };
        let full = self.glass.full();
        let done = (poured && quiet > DONE_AFTER && full >= DONE_FULL)
            || (poured && quiet > 8.0)
            || self.glass.spilled > 25.0 && !running
            || full >= 0.995;
        if done {
            self.serve();
        } else if !poured && quiet > WAIT * 1.2 {
            // claimed, then left alone: the host takes his pot back
            self.phase = Phase::Wait(WAIT);
        } else {
            self.phase = Phase::Pour { quiet, poured };
        }
    }

    /// A player's pot follows their hand; with none, it comes level and stays where it is.
    fn steer(&mut self, dt: f32, hand: Option<Hand>) {
        let h = hand.unwrap_or(Hand {
            tip: 0.0,
            height: self.pour.height,
        });
        self.move_pot(dt, h);
    }

    /// The pot comes level and the stream stops, the drops already thrown still falling.
    fn settle(&mut self, dt: f32) {
        let h = Hand {
            tip: 0.0,
            height: 24.0,
        };
        self.move_pot(dt, h);
        let mut nothing = Glass::default();
        let rules = self.rules();
        self.pour.tip = self.pour.tip.min(crate::pour::TIP_DRY);
        self.pour.step(dt, &mut nothing, rules);
    }

    fn serve(&mut self) {
        let m = self.mark();
        let score = m.score();
        let me = self.glass.player;
        self.served = score;
        self.crowned = score > 0.0
            && self
                .marks
                .iter()
                .enumerate()
                .all(|(i, k)| Some(i) == me || k.as_ref().is_none_or(|k| k.score() < score));
        self.happened.push(Happened::Served { score });
        self.phase = Phase::Serve(0.0);
    }

    fn mark(&self) -> Mark {
        Mark {
            tea: self.glass.tea,
            foam: self.glass.foam + self.glass.rising,
            spilled: self.glass.spilled,
            stains: self.pour.stains.clone(),
        }
    }

    /// The served glass laid at its player's place; the next player's waits at theirs, or the round ends.
    fn keep(&mut self) {
        let player = self.glass.player.unwrap_or(self.next) % PLAYERS;
        self.marks[player] = Some(self.mark());
        self.happened.push(Happened::Kept { player });
        self.next = (player + 1) % PLAYERS;
        if self.marks.iter().all(|m| m.is_some()) {
            // every place has its glass: the round is over
            self.end();
            return;
        }
        self.glass = Glass::new(Some(self.next));
        self.pour.clear();
        self.phase = Phase::Wait(0.0);
    }

    /// The player whose glass is best (for the sprig of mint), if any glass is kept.
    pub fn best(&self) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, m) in self.marks.iter().enumerate() {
            if let Some(m) = m {
                let s = m.score();
                if s > 0.0 && best.is_none_or(|b| s > b.1) {
                    best = Some((i, s));
                }
            }
        }
        best.map(|b| b.0)
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The host's own glass: poured from high, held a breath, poured back into the pot, set down.
    fn host(&mut self, dt: f32, step: Host, t: f32) {
        let rules = self.rules();
        let next = match step {
            Host::Pour => {
                // he lifts as he pours, steady, and stops near the top
                let lift = (t / 1.2).min(1.0);
                let h = Hand {
                    tip: if self.glass.full() < 0.78 { 0.74 } else { 0.0 },
                    height: 12.0 + 30.0 * lift,
                };
                self.move_pot(dt, h);
                self.pour.step(dt, &mut self.glass, rules);
                (self.glass.full() >= 0.78 && self.pour.q < 0.5 || t > 14.0).then_some(Host::Hold)
            }
            Host::Hold => {
                self.settle(dt);
                (t > 1.0).then_some(Host::Back)
            }
            Host::Back => {
                self.settle(dt);
                // the glass is emptied back into the pot over the step's middle
                let k = ((t - 0.6) / 1.0).clamp(0.0, 1.0);
                let left = 1.0 - k;
                self.glass.tea = self.glass.tea.min(capacity() * 0.78 * left);
                self.glass.foam *= left.max(0.0).powf(0.2).min(1.0);
                if (t - dt) < 0.6 && t >= 0.6 {
                    self.happened.push(Happened::Back);
                }
                (t > 2.2).then_some(Host::Rest)
            }
            Host::Rest => {
                self.settle(dt);
                self.glass = Glass::new(None);
                (t > 0.5 + 0.4 * self.rand()).then_some(Host::Pour)
            }
        };
        self.phase = match next {
            Some(s) => {
                if s == Host::Pour {
                    self.pour.clear();
                }
                Phase::Host(s, 0.0)
            }
            None => Phase::Host(step, t),
        };
    }

    /// Clears every kept glass (the toy put away).
    pub fn clear_marks(&mut self) {
        self.marks = Default::default();
        self.next = 0;
    }

    /// The flow the hand's tip pours now (ml/s), for the sound.
    pub fn flowing(&self) -> f32 {
        flow(self.pour.tip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(t: &mut Tea, secs: f32, hand: Option<Hand>) {
        for _ in 0..(secs * 60.0) as usize {
            t.step(1.0 / 60.0, hand);
        }
    }

    #[test]
    fn the_host_pours_and_pours_back_alone() {
        let mut t = Tea::new(3);
        run(&mut t, 30.0, None);
        assert!(t.marks.iter().all(|m| m.is_none()));
        assert!(t.happened.contains(&Happened::Back));
    }

    #[test]
    fn a_played_glass_is_kept_and_an_untouched_one_scores_nothing() {
        let mut t = Tea::new(3);
        run(&mut t, 1.0, None);
        t.claim();
        let hand = Hand {
            tip: 1.0,
            height: 34.0,
        };
        run(&mut t, 3.4, Some(hand));
        while !matches!(t.phase, Phase::Wait(_)) {
            t.step(1.0 / 60.0, None);
        }
        let m = t.marks[0].clone().expect("kept");
        assert!(m.score() > 8.0, "{}", m.score());
        assert_eq!(t.next, 1);
        // the next player's glass waits under a pot held upright; left untouched, it is set out empty
        run(&mut t, ENDS_AFTER - 1.0, None);
        assert!(matches!(t.phase, Phase::Wait(_)));
        assert!(t.pour.tip < 0.01 && t.glass.tea == 0.0);
        run(&mut t, 1.5, None);
        assert!(matches!(t.phase, Phase::Done(_)));
        assert!(t.happened.contains(&Happened::Ended));
        let empty = t.marks[1].as_ref().expect("set out");
        assert!(empty.score() < 0.01 && empty.tea == 0.0);
        assert!(empty.score() < m.score());
        // then the next round, at once: the tray cleared, the first player's glass waiting
        run(&mut t, LINEUP, None);
        assert!(t.marks.iter().all(|m| m.is_none()));
        assert!(matches!(t.phase, Phase::Wait(_)));
        assert_eq!(t.glass.player, Some(0));
    }

    #[test]
    fn four_glasses_end_the_round() {
        let mut t = Tea::new(7);
        let hand = Hand {
            tip: 1.0,
            height: 30.0,
        };
        for p in 0..PLAYERS {
            t.claim();
            run(&mut t, 3.0, Some(hand));
            run(&mut t, 8.0, None);
            assert!(t.marks[p].is_some(), "{p}");
        }
        assert!(matches!(t.phase, Phase::Done(_)));
        assert!(t.untouched.is_none());
    }

    #[test]
    fn low_pours_wear_less_than_high() {
        let score = |h: f32| {
            let mut t = Tea::new(5);
            t.claim();
            run(
                &mut t,
                3.4,
                Some(Hand {
                    tip: 1.0,
                    height: h,
                }),
            );
            run(&mut t, 8.0, None);
            t.marks[0].as_ref().map(|m| m.score()).unwrap_or(0.0)
        };
        assert!(score(36.0) > score(6.0) + 5.0);
    }
}
