//! One side's turn: the single steps a die allows, the rule that both dice are used if they can be (and the
//! larger if only one can), long nardi's head and its wall of six, and every whole play a throw allows (for
//! the engine).

use super::{other, Position, Rules, Step, Variant, BAR, CHECKERS, HEAD, OFF};
use std::collections::HashSet;

/// The dice a throw gives to play: a double four times (or twice with that rule off), else the two.
pub fn dice_to_play(r: &Rules, dice: [u8; 2]) -> Vec<u8> {
    if dice[0] == dice[1] {
        vec![dice[0]; if r.doubles_four { 4 } else { 2 }]
    } else {
        vec![dice[0].max(dice[1]), dice[0].min(dice[1])]
    }
}

/// How many may leave long nardi's head this turn: one, or two on a side's first turn with 6-6, 4-4 or 3-3
/// (the only throws whose single checker would be stopped by the other head).
pub fn head_limit(r: &Rules, dice: [u8; 2], first: bool) -> u8 {
    match r.variant {
        Variant::Short => u8::MAX,
        Variant::Long if first && dice[0] == dice[1] && matches!(dice[0], 3 | 4 | 6) => 2,
        Variant::Long => 1,
    }
}

/// Whether `side` may land on its point `to`: empty, its own, or (where hitting is on) a lone enemy.
#[inline]
fn open(pos: &Position, r: &Rules, side: u8, to: u8) -> bool {
    let t = pos.theirs(r.variant, side, to);
    t == 0 || (t == 1 && r.hits())
}

/// Long nardi: whether the run of `side`'s points through `to` (after the step) is no wall of six, or one
/// with an enemy checker already past it.
fn wall_ok(pos: &Position, r: &Rules, side: u8, to: u8) -> bool {
    if r.variant != Variant::Long || !r.six_block {
        return true;
    }
    let v = r.variant;
    let held = |p: u8| pos.own(v, side, p) > 0;
    let (mut lo, mut hi) = (to, to);
    while lo > 1 && held(lo - 1) {
        lo -= 1;
    }
    while hi < 24 && held(hi + 1) {
        hi += 1;
    }
    if hi - lo + 1 < 6 {
        return true;
    }
    // the same points in the enemy's numbering (same way round, twelve on): a run across the enemy's
    // start and finish shuts no one in
    if lo <= 12 && hi >= 13 {
        return true;
    }
    let q = |p: u8| ((p as usize - 1 + 12) % 24) as u8 + 1;
    let qlo = q(lo);
    let them = other(side);
    (1..qlo).any(|p| pos.own(v, them, p) > 0)
}

/// Calls `f` with every step `side` can make with `die` from `pos`.
pub fn each_step(
    pos: &Position,
    r: &Rules,
    side: u8,
    die: u8,
    head_moved: u8,
    limit: u8,
    f: &mut impl FnMut(Step),
) {
    let v = r.variant;
    if pos.bar[side as usize] > 0 {
        let to = 25 - die;
        if open(pos, r, side, to) {
            let hit = pos.theirs(v, side, to) == 1;
            f(Step {
                from: BAR,
                to,
                die,
                hit,
            });
        }
        return;
    }
    let home = pos.all_home(v, side);
    let highest = if home {
        (1..=6u8).rev().find(|&p| pos.own(v, side, p) > 0)
    } else {
        None
    };
    for from in 1..=24u8 {
        if pos.own(v, side, from) == 0 {
            continue;
        }
        if v == Variant::Long && from == HEAD && head_moved >= limit {
            continue;
        }
        if from > die {
            let to = from - die;
            if !open(pos, r, side, to) {
                continue;
            }
            let s = Step {
                from,
                to,
                die,
                hit: pos.theirs(v, side, to) == 1,
            };
            if v == Variant::Long && r.six_block {
                let mut after = *pos;
                apply(&mut after, r, side, s);
                if !wall_ok(&after, r, side, to) {
                    continue;
                }
            }
            f(s);
        } else if home && (from == die || Some(from) == highest) {
            f(Step {
                from,
                to: OFF,
                die,
                hit: false,
            });
        }
    }
}

/// Makes the step (unchecked: it came from `each_step`).
pub fn apply(pos: &mut Position, r: &Rules, side: u8, s: Step) {
    let v = r.variant;
    if s.from == BAR {
        pos.bar[side as usize] -= 1;
    } else {
        pos.put(v, side, s.from, -1);
    }
    if s.to == OFF {
        pos.off[side as usize] += 1;
        return;
    }
    if s.hit {
        pos.pts[super::index(v, side, s.to)] = 0;
        pos.bar[other(side) as usize] += 1;
    }
    pos.put(v, side, s.to, 1);
}

/// The dice left after playing one of value `die`.
fn without(left: &[u8], die: u8) -> Vec<u8> {
    let mut rest = left.to_vec();
    if let Some(i) = rest.iter().position(|&d| d == die) {
        rest.remove(i);
    }
    rest
}

/// The distinct values among the dice left.
fn distinct(left: &[u8]) -> impl Iterator<Item = u8> + '_ {
    left.iter()
        .enumerate()
        .filter(|(i, d)| !left[..*i].contains(d))
        .map(|(_, &d)| d)
}

/// The most of `left` that can be played from `pos` (stops looking once all of them can).
pub fn most(pos: &Position, r: &Rules, side: u8, left: &[u8], head_moved: u8, limit: u8) -> u8 {
    if left.is_empty() || pos.off[side as usize] == CHECKERS {
        return 0;
    }
    let mut best = 0u8;
    for die in distinct(left) {
        let rest = without(left, die);
        let mut found = false;
        each_step(pos, r, side, die, head_moved, limit, &mut |s| {
            if best as usize == left.len() {
                return;
            }
            found = true;
            let mut after = *pos;
            apply(&mut after, r, side, s);
            let hm = head_moved + u8::from(s.from == HEAD && r.variant == Variant::Long);
            best = best.max(1 + most(&after, r, side, &rest, hm, limit));
        });
        if found && best as usize == left.len() {
            break;
        }
    }
    best
}

/// A side's turn in play: the throw, what is left of it, and what has been played.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub side: u8,
    pub dice: [u8; 2],
    pub left: Vec<u8>,
    pub steps: Vec<Step>,
    pub head_moved: u8,
    pub limit: u8,
    /// Steps a whole play takes (the most the throw allows).
    pub target: u8,
    /// Only one die can be played and either could: it must be the larger.
    pub larger_only: bool,
}

impl Turn {
    /// `side` threw `dice` at `pos`; `first` is its first turn of the game.
    pub fn new(pos: &Position, r: &Rules, side: u8, dice: [u8; 2], first: bool) -> Turn {
        let left = dice_to_play(r, dice);
        let limit = head_limit(r, dice, first);
        let target = most(pos, r, side, &left, 0, limit);
        let mut larger_only = false;
        if target == 1 && dice[0] != dice[1] {
            let big = dice[0].max(dice[1]);
            let mut can = false;
            each_step(pos, r, side, big, 0, limit, &mut |_| can = true);
            larger_only = can;
        }
        Turn {
            side,
            dice,
            left,
            steps: Vec::new(),
            head_moved: 0,
            limit,
            target,
            larger_only,
        }
    }

    /// The steps that may be made now.
    pub fn legal(&self, pos: &Position, r: &Rules) -> Vec<Step> {
        let mut out = Vec::new();
        if pos.off[self.side as usize] == CHECKERS {
            return out;
        }
        let still = self.target.saturating_sub(self.steps.len() as u8);
        for die in distinct(&self.left) {
            if r.forced && self.larger_only && die != self.dice[0].max(self.dice[1]) {
                continue;
            }
            let rest = without(&self.left, die);
            each_step(
                pos,
                r,
                self.side,
                die,
                self.head_moved,
                self.limit,
                &mut |s| {
                    if r.forced {
                        let mut after = *pos;
                        apply(&mut after, r, self.side, s);
                        let hm = self.head_moved
                            + u8::from(s.from == HEAD && r.variant == Variant::Long);
                        if 1 + most(&after, r, self.side, &rest, hm, self.limit) < still {
                            return;
                        }
                    }
                    if !out.contains(&s) {
                        out.push(s);
                    }
                },
            );
        }
        out
    }

    /// Plays `s` if it is legal now.
    pub fn play(&mut self, pos: &mut Position, r: &Rules, s: Step) -> bool {
        if !self.legal(pos, r).contains(&s) {
            return false;
        }
        apply(pos, r, self.side, s);
        if s.from == HEAD && r.variant == Variant::Long {
            self.head_moved += 1;
        }
        self.left = without(&self.left, s.die);
        self.steps.push(s);
        true
    }

    /// Whether nothing more can be played (all used, none left that can be, or the last checker off).
    pub fn done(&self, pos: &Position, r: &Rules) -> bool {
        self.left.is_empty() || self.legal(pos, r).is_empty()
    }

    /// Whether the side may end the turn now: done, or (both dice no longer forced) any step made.
    pub fn may_end(&self, pos: &Position, r: &Rules) -> bool {
        self.done(pos, r) || (!r.forced && !self.steps.is_empty())
    }
}

/// One whole play a throw allows, and where it leaves the board.
#[derive(Clone, Debug, PartialEq)]
pub struct Play {
    pub steps: Vec<Step>,
    pub end: Position,
}

/// Every distinct whole play `side` can make with `dice` from `pos` (one for each position it can leave),
/// by the rules: the most dice it can, the larger if only one; with the forcing off, any part of a play.
pub fn plays(pos: &Position, r: &Rules, side: u8, dice: [u8; 2], first: bool) -> Vec<Play> {
    let t = Turn::new(pos, r, side, dice, first);
    let mut out = Vec::new();
    let mut ends = HashSet::new();
    let mut seen = HashSet::new();
    let mut steps = Vec::new();
    walk(
        &t,
        pos,
        r,
        &t.left.clone(),
        0,
        &mut steps,
        &mut seen,
        &mut ends,
        &mut out,
    );
    if out.is_empty() {
        out.push(Play {
            steps: Vec::new(),
            end: *pos,
        });
    }
    out
}

#[allow(clippy::too_many_arguments)] // the walk's state, threaded through its recursion
fn walk(
    t: &Turn,
    pos: &Position,
    r: &Rules,
    left: &[u8],
    head_moved: u8,
    steps: &mut Vec<Step>,
    seen: &mut HashSet<(Position, usize, u8)>,
    ends: &mut HashSet<Position>,
    out: &mut Vec<Play>,
) {
    let made = steps.len() as u8;
    let full = made == t.target || pos.off[t.side as usize] == CHECKERS;
    if (full || (!r.forced && made > 0)) && ends.insert(*pos) {
        out.push(Play {
            steps: steps.clone(),
            end: *pos,
        });
    }
    if full || !seen.insert((*pos, left.len(), head_moved)) {
        return;
    }
    for die in distinct(left) {
        if r.forced && t.larger_only && die != t.dice[0].max(t.dice[1]) {
            continue;
        }
        let rest = without(left, die);
        let mut next = Vec::new();
        each_step(pos, r, t.side, die, head_moved, t.limit, &mut |s| {
            next.push(s)
        });
        for s in next {
            let mut after = *pos;
            apply(&mut after, r, t.side, s);
            let hm = head_moved + u8::from(s.from == HEAD && r.variant == Variant::Long);
            // (forced: only a step that still lets the whole play be made)
            if r.forced && made + 1 + most(&after, r, t.side, &rest, hm, t.limit) < t.target {
                continue;
            }
            steps.push(s);
            walk(t, &after, r, &rest, hm, steps, seen, ends, out);
            steps.pop();
        }
    }
}
