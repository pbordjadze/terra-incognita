//! The duel itself, with no pictures: two sea otters on their backs in Elkhorn Slough, each with a stone on
//! its chest and a shell in its paws.
//!
//! - A blow is a tap. The paws come up between blows, and a blow is as hard as they are high: they reach
//!   the top in half a second, so the hardest knocking is two blows a second, the rate sea otters are
//!   recorded pounding at (Wikipedia, *Tool use by sea otters*: "a rate of two pounds per second").
//!   Hammering faster only taps the shell from low down. A shell opens when its blows add up to its
//!   hardness: a mussel soonest, a gaper clam later, a Washington clam's thick valves last.
//! - Without the stone on the chest (the first switch) the paws and teeth alone do a third as much.
//! - An opened shell is eaten in a few bites (taps; slower by itself); then the otter rolls in the water to
//!   wash and dives for the next.
//! - A swipe toward the middle reaches across for the neighbour's shell (the second switch: sea otters
//!   steal from each other all the time). It takes a moment to get there: if the shell is still being
//!   eaten when the paw arrives it is taken, and the robbed otter dives for another; if not, the paw comes
//!   back empty and the thief has lost a moment of its own knocking.
//! - A round is a tide (the third switch): the current runs, slackens and turns, and whoever has eaten the
//!   most when it turns has the round. With the tide never turning, the first to three shells has it.
//!
//! The real numbers are squeezed to fit a game: a real mussel takes about 35 blows and a real dive about a
//! minute; here a few blows and a second. What a blow is worth against the paws' height, the hardnesses and
//! the reach's speed are invented (SOURCES.md).

use serde::{Deserialize, Serialize};

pub const RULES: [&str; 3] = ["A stone on the chest", "Neighbours steal", "The tide turns"];
pub const STONE: usize = 0;
pub const STEAL: usize = 1;
pub const TIDE: usize = 2;

/// Seconds for the paws to come all the way up again after a blow (two blows a second).
pub const RAISE_S: f64 = 0.5;
/// A tide's round, seconds from the go to the turn.
pub const ROUND_S: f64 = 20.0;
/// Shells to win a round when the tide never turns.
pub const FIRST_TO: u32 = 3;
/// The reaching paw's way across (and the same back), seconds.
pub const REACH_S: f64 = 0.42;
/// A wash's roll and a dive, seconds.
pub const ROLL_S: f64 = 0.6;
pub const DIVE_S: f64 = 0.5;
/// Bites to eat a shell, and how often the otter bites by itself.
pub const BITES: u32 = 4;
const SELF_BITE_S: f64 = 0.8;
/// The quickest bite after the last.
const BITE_S: f64 = 0.12;
/// What the paws and teeth do without the stone.
const BARE: f32 = 0.33;
/// The lost moment after a reach comes back empty.
const EMPTY_S: f64 = 0.7;
/// Slack water: with the shells level when the tide turns, the next shell eaten has the round; if none is
/// eaten in this long, the one further into its next.
pub const SLACK_S: f64 = 8.0;

/// What an otter brought up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Prey {
    /// The bay mussel, thin and dark.
    Mussel,
    /// A gaper (horse) clam, pale and thin-shelled for its size.
    Gaper,
    /// A Washington (butter) clam, thick, chalky and ridged.
    Butter,
}

impl Prey {
    /// Full blows to open it.
    pub fn hardness(self) -> f32 {
        match self {
            Prey::Mussel => 3.0,
            Prey::Gaper => 4.0,
            Prey::Butter => 5.5,
        }
    }
    fn of(r: f32) -> Prey {
        if r < 0.36 {
            Prey::Mussel
        } else if r < 0.7 {
            Prey::Gaper
        } else {
            Prey::Butter
        }
    }
}

/// What an otter is at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Doing {
    /// Knocking its shell on the stone.
    Pounding,
    /// Eating an opened shell (its own, or one it took), bites so far.
    Eating { bites: u32, stolen: bool },
    /// Rolling over to wash, seconds in.
    Rolling { for_s: f64 },
    /// Under, seconds in.
    Diving { for_s: f64 },
}

/// A paw reaching across for the other's shell.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    pub for_s: f64,
    /// What it took, once there.
    pub got: Option<Prey>,
}

impl Reach {
    /// How far across it is (0 at the shoulder, 1 at the other's chest).
    pub fn out(&self) -> f32 {
        let u = (self.for_s / REACH_S) as f32;
        if u <= 1.0 {
            u
        } else {
            (2.0 - u).max(0.0)
        }
    }
}

/// What happened, for the sound, the haptics and the pictures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// A blow on the stone, how hard (0..1), and whether the shell gave.
    Blow {
        who: usize,
        hard: f32,
    },
    Crack {
        who: usize,
        prey: Prey,
    },
    Bite {
        who: usize,
    },
    Ate {
        who: usize,
    },
    Reach {
        who: usize,
    },
    Stole {
        who: usize,
    },
    Empty {
        who: usize,
    },
    Dive {
        who: usize,
    },
    Surface {
        who: usize,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Otter {
    pub doing: Doing,
    pub prey: Prey,
    /// The blows' sum on this shell so far.
    pub crack: f32,
    /// Seconds since the last blow (the paws' height).
    pub since: f64,
    /// Seconds since the last bite.
    pub chew: f64,
    /// Seconds still lost (a reach come back empty).
    pub lost: f64,
    pub reach: Option<Reach>,
    /// Shells eaten this round.
    pub eaten: u32,
    /// The last blow's strength, fading (for the stone's jolt and the knock's marks).
    pub hit: f32,
    /// Seconds since this otter was last robbed (for its face).
    pub robbed: f64,
    /// Seconds since it last finished a shell (the empty halves dropped, sinking).
    pub dropped: f64,
    /// Played by itself.
    pub alone: bool,
    next: f64,
}

impl Otter {
    fn new(prey: Prey) -> Otter {
        Otter {
            doing: Doing::Pounding,
            prey,
            crack: 0.0,
            since: RAISE_S,
            chew: 1.0,
            lost: 0.0,
            reach: None,
            eaten: 0,
            hit: 0.0,
            robbed: 9.0,
            dropped: 9.0,
            alone: true,
            next: 0.3,
        }
    }

    /// How high the paws are (0 on the stone, 1 at the top).
    pub fn lift(&self) -> f32 {
        if self.doing != Doing::Pounding || self.lost > 0.0 {
            return 0.25;
        }
        (self.since / RAISE_S).min(1.0) as f32
    }

    /// How far the shell is opened (0..1).
    pub fn opened(&self) -> f32 {
        (self.crack / self.prey.hardness()).clamp(0.0, 1.0)
    }

    /// How far into its next shell it is (0 nothing, 1 opened, up to 2 nearly eaten).
    pub fn progress(&self) -> f32 {
        match self.doing {
            Doing::Pounding => self.opened().min(0.99),
            Doing::Eating { bites, .. } => 1.0 + bites as f32 / BITES as f32,
            _ => 0.0,
        }
    }

    /// Whether it has a shell in its paws that can be taken.
    pub fn takeable(&self) -> bool {
        matches!(self.doing, Doing::Eating { .. })
    }
}

/// Where the match is, as the duel sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Before a match (and in Terra's card): both otters at it by themselves, round after round.
    Show,
    /// A round on.
    Play,
    /// A count-in or a result standing: paws still, the water moving.
    Hold,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub otters: [Otter; 2],
    pub on: [bool; 3],
    /// Seconds into this round's tide.
    pub tide: f64,
    /// The tide's way this round (+1 or -1: toward the second seat or the first).
    pub flow_dir: f32,
    pub mode: Mode,
    pub events: Vec<Ev>,
    /// The otter playing itself in a match shows the steal once, plainly, the first chance it gets (set at a
    /// match's first round).
    pub teach: bool,
    rng: u32,
}

impl Game {
    pub fn new(seed: u32) -> Game {
        let mut g = Game {
            otters: [Otter::new(Prey::Gaper), Otter::new(Prey::Mussel)],
            on: [true; 3],
            tide: 0.0,
            flow_dir: 1.0,
            mode: Mode::Show,
            events: Vec::with_capacity(32),
            teach: false,
            rng: seed | 1,
        };
        g.otters[1].next = 0.55;
        // the far one a shell ahead, so the two are never at the same thing at once
        g.otters[1].crack = 2.0;
        g
    }

    fn rand(&mut self) -> f32 {
        // xorshift
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn push(&mut self, e: Ev) {
        if self.events.len() < 64 {
            self.events.push(e);
        }
    }

    pub fn set(&mut self, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        if i == STEAL && !on {
            for o in &mut self.otters {
                o.reach = None;
            }
        }
    }

    /// The go: the otters playing themselves wait a moment after it, so the go is seen before anyone moves.
    pub fn go(&mut self) {
        for i in 0..2 {
            let wait = 0.45 + 0.2 * self.rand() as f64;
            let o = &mut self.otters[i];
            o.next = o.next.max(wait);
        }
    }

    /// A fresh tide: every otter up with a new shell, nothing eaten, the current the other way. Both start
    /// level (the same kind of shell, none of it cracked): only the otters playing themselves before a match
    /// are put a little out of step, so the two aren't seen doing the same thing at once.
    pub fn new_round(&mut self) {
        self.tide = 0.0;
        self.flow_dir = -self.flow_dir;
        let p = Prey::of(self.rand());
        let show = self.mode == Mode::Show;
        for i in 0..2 {
            let o = &mut self.otters[i];
            let alone = o.alone;
            *o = Otter::new(p);
            o.alone = alone;
            o.next = 0.3 + if show { 0.25 * i as f64 } else { 0.0 };
            if show {
                o.crack = 0.8 * i as f32;
            }
        }
    }

    /// How hard the current runs now (0 slack, 1 full), signed by its way.
    pub fn flow(&self) -> f32 {
        if !self.on[TIDE] {
            return 0.8 * self.flow_dir;
        }
        let u = (self.tide / ROUND_S).clamp(0.0, 1.0) as f32;
        // strongest early, slackening to the turn
        // (held at 0: at the turn the cosine dips a hair below, and a power of that is NaN)
        let f = (std::f32::consts::FRAC_PI_2 * u).cos().max(0.0);
        f.powf(0.7) * self.flow_dir
    }

    /// How far through its round the tide is (0..1; 0 with the tide switched off).
    pub fn ebb(&self) -> f32 {
        if self.on[TIDE] {
            (self.tide / ROUND_S).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }

    fn acts(&self) -> bool {
        self.mode != Mode::Hold
    }

    /// Otter `i` knocks (a tap): a blow while pounding, a bite while eating.
    pub fn tap(&mut self, i: usize) {
        if i > 1 || !self.acts() {
            return;
        }
        let stone = self.on[STONE];
        let o = &mut self.otters[i];
        if o.lost > 0.0 || o.reach.is_some() {
            return;
        }
        match o.doing {
            Doing::Pounding => {
                let h = (o.since / RAISE_S).min(1.0) as f32;
                // from low down a blow hardly counts; from the top, a full one
                let mut worth = ((h - 0.2) / 0.8).max(0.0).powf(1.4);
                if !stone {
                    worth *= BARE;
                }
                o.since = 0.0;
                o.hit = h;
                o.crack += worth;
                let prey = o.prey;
                let opened = o.crack >= prey.hardness();
                if opened {
                    o.doing = Doing::Eating {
                        bites: 0,
                        stolen: false,
                    };
                    o.chew = 0.0;
                }
                self.push(Ev::Blow { who: i, hard: h });
                if opened {
                    self.push(Ev::Crack { who: i, prey });
                }
            }
            Doing::Eating { .. } => self.bite(i),
            _ => {}
        }
    }

    fn bite(&mut self, i: usize) {
        let o = &mut self.otters[i];
        let Doing::Eating { bites, stolen } = o.doing else {
            return;
        };
        if o.chew < BITE_S {
            return;
        }
        o.chew = 0.0;
        let bites = bites + 1;
        if bites < BITES {
            o.doing = Doing::Eating { bites, stolen };
            self.push(Ev::Bite { who: i });
            return;
        }
        o.eaten += 1;
        o.dropped = 0.0;
        if stolen {
            // back to its own shell, which it kept hold of
            o.doing = Doing::Pounding;
            o.since = 0.0;
        } else {
            o.doing = Doing::Rolling { for_s: 0.0 };
        }
        self.push(Ev::Ate { who: i });
    }

    /// Otter `i` reaches across for the other's shell (a swipe toward the middle).
    pub fn swipe(&mut self, i: usize) {
        if i > 1 || !self.acts() || !self.on[STEAL] {
            return;
        }
        let o = &mut self.otters[i];
        let free = matches!(o.doing, Doing::Pounding | Doing::Eating { .. });
        if o.reach.is_some() || o.lost > 0.0 || !free {
            return;
        }
        o.reach = Some(Reach {
            for_s: 0.0,
            got: None,
        });
        self.push(Ev::Reach { who: i });
    }

    pub fn step(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        if self.mode != Mode::Hold {
            self.tide += dt;
        }
        if self.mode == Mode::Show && self.tide > ROUND_S + 1.5 {
            self.new_round();
        }
        // which steps first is a coin each frame, so neither seat always dives first or reaches first
        let first = usize::from(self.rand() < 0.5);
        for i in [first, 1 - first] {
            self.step_otter(i, dt);
        }
        if self.acts() {
            for i in 0..2 {
                if self.otters[i].alone {
                    self.play_itself(i, dt);
                }
            }
        }
    }

    fn step_otter(&mut self, i: usize, dt: f64) {
        // never both under at once: a washing otter keeps rolling until the other is up
        let other_under = matches!(self.otters[1 - i.min(1)].doing, Doing::Diving { .. });
        let o = &mut self.otters[i];
        o.since += dt;
        o.chew += dt;
        o.robbed += dt;
        o.dropped += dt;
        o.lost = (o.lost - dt).max(0.0);
        o.hit = (o.hit - dt as f32 * 4.0).max(0.0);
        match o.doing {
            Doing::Rolling { for_s } if for_s + dt >= ROLL_S && !other_under => {
                o.doing = Doing::Diving { for_s: 0.0 };
                self.push(Ev::Dive { who: i });
            }
            Doing::Rolling { for_s } => o.doing = Doing::Rolling { for_s: for_s + dt },
            Doing::Diving { for_s } if for_s + dt >= DIVE_S => {
                let p = Prey::of(self.rand());
                let o = &mut self.otters[i];
                o.doing = Doing::Pounding;
                o.prey = p;
                o.crack = 0.0;
                o.since = 0.0;
                self.push(Ev::Surface { who: i });
            }
            Doing::Diving { for_s } => o.doing = Doing::Diving { for_s: for_s + dt },
            Doing::Eating { .. } if self.mode != Mode::Hold && o.chew >= SELF_BITE_S => {
                self.bite(i)
            }
            _ => {}
        }
        self.step_reach(i, dt);
    }

    fn step_reach(&mut self, i: usize, dt: f64) {
        let Some(mut r) = self.otters[i].reach else {
            return;
        };
        let before = r.for_s;
        r.for_s += dt;
        if before < REACH_S && r.for_s >= REACH_S {
            // there: the other's shell, if it still has one open
            let j = 1 - i;
            if self.otters[j].takeable() && self.mode != Mode::Hold {
                let other = &mut self.otters[j];
                let got = if let Doing::Eating { stolen: true, .. } = other.doing {
                    // a shell it had itself taken: back to its own one
                    other.doing = Doing::Pounding;
                    Prey::Gaper
                } else {
                    other.doing = Doing::Diving { for_s: 0.0 };
                    other.prey
                };
                other.robbed = 0.0;
                r.got = Some(got);
                self.push(Ev::Stole { who: i });
            } else {
                self.push(Ev::Empty { who: i });
            }
        }
        if r.for_s >= 2.0 * REACH_S {
            let o = &mut self.otters[i];
            o.reach = None;
            if r.got.is_some() {
                o.doing = Doing::Eating {
                    bites: 0,
                    stolen: true,
                };
                o.chew = 0.0;
            } else {
                o.lost = EMPTY_S;
                o.since = 0.0;
            }
        } else {
            self.otters[i].reach = Some(r);
        }
    }

    /// The otter nobody is playing. Before a match (the show, and Terra's card) it knocks near the right
    /// rhythm, bites, and now and then reaches across. In a match, against a person, it is the toy's side
    /// and an easy one, so one person alone can beat it by knocking in time: it knocks slower than it
    /// should, eats slowly and seldom reaches. In a match's first round it reaches once, plainly, the first
    /// time the other has a shell open, to show that it can be done.
    fn play_itself(&mut self, i: usize, dt: f64) {
        let wobble = self.rand() as f64;
        let chance = self.rand();
        let show = self.mode == Mode::Show;
        let o = &mut self.otters[i];
        o.next -= dt;
        let ready = o.next <= 0.0;
        let doing = o.doing;
        let far = o.opened() < 0.6;
        let theirs = self.otters[1 - i].doing;
        let tempting = matches!(theirs, Doing::Eating { bites, .. } if bites + 1 < BITES);
        let rate = if show { 0.55 } else { 0.05 };
        let teach = self.teach && !show && matches!(theirs, Doing::Eating { bites: 0, .. });
        if tempting && self.on[STEAL] && (teach || (far && chance < (dt * rate) as f32)) {
            self.teach = false;
            self.swipe(i);
            return;
        }
        if !ready {
            return;
        }
        let o = &mut self.otters[i];
        o.next = match (doing, show) {
            // a little off the beat: sometimes early, sometimes late
            (Doing::Pounding, true) => RAISE_S * (0.82 + 0.5 * wobble),
            // the toy's side in a match: a blow every second or so, the paws idling at the top
            (Doing::Pounding, false) => 0.78 + 0.4 * wobble,
            (_, true) => 0.28 + 0.25 * wobble,
            (_, false) => 0.4 + 0.3 * wobble,
        };
        self.tap(i);
    }

    /// How the round came out, once it is over: the tide has turned (most eaten has it; level, the next
    /// shell eaten at slack water, and after `SLACK_S` of that the one further into its next), or with no
    /// tide, the first to `FIRST_TO`.
    pub fn result(&self) -> Option<Option<usize>> {
        let [a, b] = [self.otters[0].eaten, self.otters[1].eaten];
        if self.on[TIDE] {
            if self.tide < ROUND_S {
                return None;
            }
            if a != b {
                return Some(Some(if a > b { 0 } else { 1 }));
            }
            if self.tide < ROUND_S + SLACK_S {
                return None;
            }
            let (pa, pb) = (self.otters[0].progress(), self.otters[1].progress());
            return Some(match pa.total_cmp(&pb) {
                std::cmp::Ordering::Greater => Some(0),
                std::cmp::Ordering::Less => Some(1),
                std::cmp::Ordering::Equal => None,
            });
        }
        if a >= FIRST_TO || b >= FIRST_TO {
            return Some(if a >= b { Some(0) } else { Some(1) });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solo(g: &mut Game) {
        for o in &mut g.otters {
            o.alone = false;
        }
        g.mode = Mode::Play;
    }

    /// Taps every `gap` seconds for `s` seconds; how many shells otter 0 opened.
    fn knock(gap: f64, s: f64, stone: bool) -> u32 {
        let mut g = Game::new(7);
        solo(&mut g);
        g.set(STONE, stone);
        let mut t = 0.0;
        let mut next = 0.0;
        let mut opened = 0;
        while t < s {
            if t >= next {
                g.tap(0);
                next += gap;
            }
            g.step(1.0 / 60.0);
            opened += g
                .events
                .drain(..)
                .filter(|e| matches!(e, Ev::Crack { who: 0, .. }))
                .count() as u32;
            t += 1.0 / 60.0;
        }
        opened
    }

    #[test]
    fn two_blows_a_second_beats_hammering() {
        let steady = knock(0.5, 20.0, true);
        let mash = knock(0.08, 20.0, true);
        let slow = knock(1.2, 20.0, true);
        assert!(steady > mash, "steady {steady} mash {mash}");
        assert!(steady > slow, "steady {steady} slow {slow}");
    }

    #[test]
    fn the_stone_opens_shells_faster() {
        let (with, without) = (knock(0.5, 30.0, true), knock(0.5, 30.0, false));
        assert!(with * 10 > without * 14, "with {with} without {without}");
    }

    #[test]
    fn a_reach_takes_a_shell_being_eaten() {
        let mut g = Game::new(3);
        solo(&mut g);
        g.otters[1].doing = Doing::Eating {
            bites: 0,
            stolen: false,
        };
        g.otters[1].chew = 0.0;
        g.swipe(0);
        for _ in 0..60 {
            g.step(1.0 / 60.0);
        }
        assert!(matches!(
            g.otters[0].doing,
            Doing::Eating { stolen: true, .. }
        ));
        // robbed: gone under for another (and perhaps up again with it by now)
        assert!(g.otters[1].robbed < 1.0 && !g.otters[1].takeable());
    }

    #[test]
    fn never_both_under_at_once() {
        let mut g = Game::new(11);
        g.mode = Mode::Play;
        for k in 0..60 * 120 {
            g.step(1.0 / 60.0);
            let under = g
                .otters
                .iter()
                .filter(|o| matches!(o.doing, Doing::Diving { .. }))
                .count();
            assert!(under < 2, "both under at frame {k}");
        }
    }

    #[test]
    fn no_stealing_when_switched_off() {
        let mut g = Game::new(3);
        solo(&mut g);
        g.set(STEAL, false);
        g.swipe(0);
        assert!(g.otters[0].reach.is_none());
    }

    #[test]
    fn the_current_is_a_number_through_the_turn() {
        let mut g = Game::new(9);
        g.mode = Mode::Play;
        for k in 0..=2000 {
            g.tide = ROUND_S * 1.2 * k as f64 / 2000.0;
            assert!(g.flow().is_finite(), "at {}", g.tide);
        }
    }

    #[test]
    fn the_tide_decides_the_round() {
        let mut g = Game::new(5);
        g.mode = Mode::Play;
        let mut out = None;
        for _ in 0..((ROUND_S + SLACK_S) as usize + 1) * 60 {
            g.step(1.0 / 60.0);
            if let Some(r) = g.result() {
                out = Some(r);
                break;
            }
        }
        assert!(out.is_some());
        assert!(g.otters.iter().map(|o| o.eaten).sum::<u32>() > 0);
    }
}
