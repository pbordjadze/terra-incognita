//! A party crossing the sands: a guide who goes where the finger leads (or, left alone, toward the Mount by
//! the firmest way it sees), and walkers in single file stepping in the guide's own footprints (`trail`).
//! A walker who steps on quicksand sinks and waits until a guide stands beside them to pull them out (two
//! guides pull twice as fast); the file behind waits too. Water past the knee slows them; past the waist, or
//! the sea round a stuck walker, and they turn back to Genêts. Those who reach the Mount's foot are across.

use crate::bay::{Bay, GENETS, MOUNT, MOUNT_R, SCALE};
use std::collections::VecDeque;

/// Walkers in a party, the gap between them along the trail (km), and a trail point every so far (km).
pub const WALKERS: usize = 6;
pub const GAP: f32 = 0.032;
/// How far each walker keeps to the side of the guide's line (km): a loose group, not a single file.
const SIDE: f32 = 0.04;
/// Each walker's place to the side of the guide's line, in `SIDE`s.
const SIDES: [f32; 6] = [0.0, 1.0, -1.0, 0.5, -0.6, 1.3];
const STEP: f32 = 0.012;
const TRAIL_MOST: usize = 1400;
/// A party's walking pace (km/h, slowed by children and the sand), and the guide's.
const PACE: f32 = 3.0;
/// Water that slows a walker, and the most they will stand in (m).
const WADE: f32 = 0.35;
const TOO_DEEP: f32 = 0.95;
/// Seconds of sinking before a walker is in to the knees, and the help a guide beside them gives a second.
const SINK_S: f32 = 5.0;
const PULL: f32 = 0.7;
/// A guide this near (km) pulls.
pub const BESIDE: f32 = 0.09;

pub fn pace() -> f32 {
    PACE / 3600.0 * SCALE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Walking,
    /// sunk this far (0 to 1), and how far pulled out (0 to 1)
    Stuck(f32, f32),
    Across,
    /// turned back, fading (0 to 1)
    Back(f32),
    Gone,
}

#[derive(Clone, Copy, Debug)]
pub struct Walker {
    pub s: f32,
    pub at: [f32; 2],
    pub state: State,
    /// their stride's phase, and seconds safe from the sand after being pulled out (counted only on firm sand)
    pub stride: f32,
    pub safe: f32,
    /// facing right (west)
    pub west: bool,
    /// where they were a moment ago (the smear behind them)
    pub was: [f32; 2],
}

/// What happened in a step, for the sound and the score.
#[derive(Default, Clone, Copy)]
pub struct Happened {
    pub across: u32,
    pub stuck: u32,
    pub freed: u32,
    /// where the last was pulled out
    pub freed_at: Option<[f32; 2]>,
    pub back: u32,
    /// steps taken (footfalls), and how many of them in water
    pub steps: u32,
    pub splashes: u32,
}

pub struct Party {
    pub guide: [f32; 2],
    pub target: Option<[f32; 2]>,
    /// seconds since a finger last led (the guide walks on alone after a while)
    pub idle: f32,
    pub trail: VecDeque<([f32; 2], f32)>,
    pub walkers: Vec<Walker>,
    pub stride: f32,
    pub moving: bool,
    /// on its way home and fading (a party leaving the bay), 0 to 1
    pub leaving: Option<f32>,
    pub west: bool,
    /// footprints left on the sand, oldest first
    pub prints: VecDeque<[f32; 2]>,
    /// where the guide was a moment ago
    pub guide_was: [f32; 2],
}

/// Footprints kept a party.
const PRINTS: usize = 260;

impl Party {
    /// A party setting out from Genêts, `lane` km to the side.
    pub fn new(lane: f32) -> Party {
        let start = [GENETS[0] + lane, GENETS[1]];
        let mut trail = VecDeque::new();
        let n = ((WALKERS as f32 + 1.0) * GAP / STEP) as usize + 2;
        for k in 0..n {
            let f = k as f32 * STEP;
            trail.push_back(([start[0], start[1] - 0.3 + f.min(0.3)], f));
        }
        let s0 = trail.back().map(|t| t.1).unwrap_or(0.0);
        let guide = trail.back().map(|t| t.0).unwrap_or(start);
        let walkers = (0..WALKERS)
            .map(|i| Walker {
                s: s0 - (i as f32 + 1.0) * GAP,
                at: guide,
                state: State::Walking,
                stride: i as f32 * 1.7,
                safe: 0.0,
                west: false,
                was: guide,
            })
            .collect();
        let mut p = Party {
            guide,
            target: None,
            idle: 99.0,
            trail,
            walkers,
            stride: 0.0,
            moving: false,
            leaving: None,
            west: false,
            prints: VecDeque::new(),
            guide_was: guide,
        };
        p.place();
        p
    }

    /// A party taken on from where a friend's stood as they left (their guide, and each walker's place and
    /// state as sent, `wire::code`): the file laid back along the walkers' own places, so it walks on from
    /// exactly there, as it does on the phone it came from.
    pub fn adopt(guide: [f32; 2], walkers: &[([f32; 2], i32)]) -> Party {
        let mut p = Party::new(0.0);
        // the line the file stands on, from the back of it up to the guide
        let mut line: Vec<[f32; 2]> = walkers
            .iter()
            .enumerate()
            .filter(|(_, w)| w.1 <= 1)
            .map(|(k, w)| [w.0[0] - SIDE * SIDES[k % 6], w.0[1]])
            .rev()
            .collect();
        line.push(guide);
        // arc lengths along it, then the trail laid a `STEP` apart (the spacing `on_trail` reads it by)
        let mut at_s = Vec::with_capacity(line.len());
        let mut s = 0.0;
        for (i, q) in line.iter().enumerate() {
            if i > 0 {
                s += dist(line[i - 1], *q);
            }
            at_s.push(s);
        }
        let mut trail = VecDeque::new();
        let mut seg = 0;
        let steps = ((s / STEP).floor() as usize).min(TRAIL_MOST * 4);
        for j in 0..=steps {
            let want = j as f32 * STEP;
            while seg + 2 < line.len() && at_s[seg + 1] < want {
                seg += 1;
            }
            let (a, b) = (line[seg], line[(seg + 1).min(line.len() - 1)]);
            let span = (at_s[(seg + 1).min(line.len() - 1)] - at_s[seg]).max(1e-6);
            let f = ((want - at_s[seg]) / span).clamp(0.0, 1.0);
            trail.push_back(([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f], want));
        }
        if s - steps as f32 * STEP > 1e-4 {
            trail.push_back((guide, s));
        }
        while trail.len() > TRAIL_MOST {
            trail.pop_front();
        }
        p.trail = trail;
        p.guide = guide;
        p.guide_was = guide;
        // the walkers on the line, front first (the line runs back to front)
        let mut on = at_s.iter().rev().skip(1);
        for (k, w) in p.walkers.iter_mut().enumerate() {
            let Some((at, code)) = walkers.get(k).copied() else {
                w.state = State::Gone;
                continue;
            };
            w.at = at;
            w.was = at;
            w.state = match code {
                0 => State::Walking,
                1 => State::Stuck(0.6, 0.0),
                2 => State::Across,
                3 => State::Back(0.5),
                _ => State::Gone,
            };
            if code <= 1 {
                w.s = on.next().copied().unwrap_or(0.0);
            }
        }
        p.idle = 99.0;
        p
    }

    fn s_guide(&self) -> f32 {
        self.trail.back().map(|t| t.1).unwrap_or(0.0)
    }

    /// The point on the trail at arc length `s`.
    fn on_trail(&self, s: f32) -> [f32; 2] {
        let first = self.trail.front().map(|t| t.1).unwrap_or(0.0);
        let k = ((s - first) / STEP).floor().max(0.0) as usize;
        let k = k.min(self.trail.len().saturating_sub(2));
        match (self.trail.get(k), self.trail.get(k + 1)) {
            (Some(a), Some(b)) => {
                let f = ((s - a.1) / (b.1 - a.1).max(1e-6)).clamp(0.0, 1.0);
                [
                    a.0[0] + (b.0[0] - a.0[0]) * f,
                    a.0[1] + (b.0[1] - a.0[1]) * f,
                ]
            }
            (Some(a), None) => a.0,
            _ => self.guide,
        }
    }

    fn place(&mut self) {
        for k in 0..self.walkers.len() {
            let w = self.walkers[k];
            if matches!(w.state, State::Walking | State::Stuck(..)) {
                let mut p = self.on_trail(w.s);
                p[0] += SIDE * SIDES[k % 6];
                self.walkers[k].west =
                    p[0] > w.at[0] + 1e-5 || (w.west && (p[0] - w.at[0]).abs() < 1e-5);
                self.walkers[k].at = p;
            }
        }
    }

    pub fn out(&self) -> usize {
        self.walkers
            .iter()
            .filter(|w| matches!(w.state, State::Walking | State::Stuck(..)))
            .count()
    }

    pub fn across(&self) -> usize {
        self.walkers
            .iter()
            .filter(|w| w.state == State::Across)
            .count()
    }

    /// Where the guide goes when no finger leads: toward the Mount, by whichever of a few headings has the
    /// least water and quicksand a little way ahead; home, when the sea has closed the way.
    pub fn autopilot(&mut self, bay: &Bay, late: bool) {
        // someone stuck: back to them, to pull
        if let Some(w) = self
            .walkers
            .iter()
            .find(|w| matches!(w.state, State::Stuck(..)))
        {
            self.target = Some(w.at);
            return;
        }
        let goal = if late && self.guide[1] < 2.0 {
            GENETS
        } else {
            MOUNT
        };
        let base = (goal[0] - self.guide[0]).atan2(goal[1] - self.guide[1]);
        let mut best = (f32::MAX, self.guide);
        for k in [0.0f32, -0.5, 0.5, -1.0, 1.0, -1.5, 1.5] {
            let a = base + k;
            let mut cost = k.abs() * 0.6;
            for r in [0.08f32, 0.16, 0.26] {
                let p = [self.guide[0] + r * a.sin(), self.guide[1] + r * a.cos()];
                let (d, q) = bay.at(p);
                cost += q * 4.0 + (d - 0.25).max(0.0) * 6.0;
            }
            if cost < best.0 {
                best = (
                    cost,
                    [self.guide[0] + 0.2 * a.sin(), self.guide[1] + 0.2 * a.cos()],
                );
            }
        }
        self.target = Some(best.1);
    }

    /// One step of `dt` seconds. `helpers` are other guides on the sand (a friend's, the bay's own).
    pub fn step(&mut self, bay: &Bay, dt: f32, helpers: &[[f32; 2]]) -> Happened {
        let mut h = Happened::default();
        self.idle += dt;
        if let Some(f) = self.leaving.as_mut() {
            *f = (*f + dt / 4.0).min(1.0);
            self.target = Some([GENETS[0], GENETS[1] - 0.4]);
        }
        self.walk_guide(bay, dt);
        let lead = self.s_guide();
        let mut ahead = lead;
        let mut guides: Vec<[f32; 2]> = helpers.to_vec();
        guides.push(self.guide);
        let v = pace();
        // at the Mount the guide stands aside and the file walks on up to the foot
        let arrived = dist(self.guide, MOUNT) < MOUNT_R;
        for k in 0..self.walkers.len() {
            let mut w = self.walkers[k];
            let (depth, quick) = bay.at(w.at);
            // one pulled out is safe until they are off the soft patch and a few seconds on firm sand
            if quick < 0.3 {
                w.safe = (w.safe - dt).max(0.0);
            }
            match w.state {
                State::Walking => {
                    let want = if arrived {
                        lead
                    } else {
                        (lead - (k as f32 + 1.0) * GAP).min(ahead - GAP)
                    };
                    self.walking(&mut w, want, (depth, quick), dt, &mut h);
                }
                State::Stuck(sunk, pulled) => {
                    let near = guides.iter().filter(|g| dist(**g, w.at) < BESIDE).count();
                    let pulled = pulled + near as f32 * PULL * dt;
                    let sunk = (sunk + dt / SINK_S).min(1.0);
                    if depth > 0.5 {
                        w.state = State::Back(0.0);
                        h.back += 1;
                    } else if pulled >= 1.0 {
                        w.state = State::Walking;
                        w.safe = 4.0;
                        h.freed += 1;
                        h.freed_at = Some(w.at);
                    } else {
                        w.state = State::Stuck(sunk, pulled);
                    }
                }
                State::Back(f) => {
                    let home = [w.at[0], GENETS[1] - 0.3];
                    let d = dist(home, w.at).max(1e-4);
                    let go = (v * 0.8 * dt).min(d);
                    w.at = [
                        w.at[0] + (home[0] - w.at[0]) / d * go,
                        w.at[1] + (home[1] - w.at[1]) / d * go,
                    ];
                    w.stride += go / 0.0016;
                    w.state = if f >= 1.0 {
                        State::Gone
                    } else {
                        State::Back(f + dt / 4.0)
                    };
                }
                State::Across | State::Gone => {}
            }
            if matches!(w.state, State::Walking | State::Stuck(..)) {
                ahead = w.s;
            }
            self.walkers[k] = w;
        }
        self.place();
        self.trim();
        crate::wire::trail(&mut self.guide_was, self.guide, dt);
        for w in &mut self.walkers {
            crate::wire::trail(&mut w.was, w.at, dt);
        }
        h
    }

    /// A walker on the trail: on toward `want`, slowed in water; into quicksand, too deep, or across.
    fn walking(
        &mut self,
        w: &mut Walker,
        want: f32,
        (depth, quick): (f32, f32),
        dt: f32,
        h: &mut Happened,
    ) {
        let v = pace();
        let slow = if depth > WADE { 0.45 } else { 1.0 };
        let go = (want - w.s).clamp(0.0, v * slow * dt);
        w.s += go;
        if go > 0.0 {
            let before = w.stride;
            w.stride += go / 0.0016;
            if (w.stride / std::f32::consts::PI).floor() != (before / std::f32::consts::PI).floor()
            {
                h.steps += 1;
                if (w.stride / std::f32::consts::PI) as i64 % 3 == 0 {
                    if self.prints.len() >= PRINTS {
                        self.prints.pop_front();
                    }
                    self.prints.push_back(w.at);
                }
                if depth > 0.05 {
                    h.splashes += 1;
                }
            }
        }
        if depth > TOO_DEEP {
            w.state = State::Back(0.0);
            h.back += 1;
        } else if quick > 0.3 && w.safe <= 0.0 && go > 0.0 {
            w.state = State::Stuck(0.0, 0.0);
            h.stuck += 1;
        } else if dist(w.at, MOUNT) < MOUNT_R {
            w.state = State::Across;
            h.across += 1;
        }
    }

    fn walk_guide(&mut self, bay: &Bay, dt: f32) {
        self.moving = false;
        let Some(t) = self.target else { return };
        let d = dist(t, self.guide);
        // the guide waits for the file when it has fallen behind (someone is stuck)
        let hind = self
            .walkers
            .iter()
            .filter(|w| matches!(w.state, State::Walking | State::Stuck(..)))
            .min_by(|a, b| a.s.total_cmp(&b.s));
        let n = self.out() as f32;
        // (but not when the finger, or the guide's own sense, leads back toward them, or to one stuck)
        let to_stuck = self
            .walkers
            .iter()
            .any(|w| matches!(w.state, State::Stuck(..)) && dist(t, w.at) < BESIDE);
        let waiting = !to_stuck
            && hind.is_some_and(|w| {
                self.s_guide() - w.s > (n + 3.0) * GAP && dist(t, w.at) >= dist(self.guide, w.at)
            });
        if d < 0.004 || waiting {
            return;
        }
        let go = (pace() * 1.05 * dt).min(d);
        let next = [
            self.guide[0] + (t[0] - self.guide[0]) / d * go,
            self.guide[1] + (t[1] - self.guide[1]) / d * go,
        ];
        let (depth, _) = bay.at(next);
        let (here, _) = bay.at(self.guide);
        if depth > TOO_DEEP && depth > here && self.leaving.is_none() {
            return;
        }
        if dist(next, MOUNT) < MOUNT_R * 0.75 {
            return;
        }
        self.west = next[0] > self.guide[0];
        self.guide = next;
        self.moving = true;
        self.stride += go / 0.0016;
        let s = self.s_guide();
        let from = self.trail.back().map(|t| t.0).unwrap_or(next);
        let far = dist(from, next);
        if far >= STEP {
            self.trail.push_back((next, s + far));
        }
    }

    /// The trail behind the last walker still on it is forgotten (and it never grows past its most).
    fn trim(&mut self) {
        let last = self
            .walkers
            .iter()
            .filter(|w| matches!(w.state, State::Walking | State::Stuck(..)))
            .map(|w| w.s)
            .fold(f32::MAX, f32::min);
        while self.trail.len() > 2
            && (self.trail.len() > TRAIL_MOST
                || self.trail.get(1).is_some_and(|t| t.1 < last - STEP))
        {
            self.trail.pop_front();
        }
    }

    /// The party is done for this tide: everyone across or home.
    pub fn done(&self) -> bool {
        self.out() == 0
    }
}

pub fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bay::Channels;

    #[test]
    fn a_party_led_straight_gets_across_at_low_water() {
        let mut bay = Bay::new();
        let ch = Channels::at(0.0);
        bay.lay(&ch, &ch, 0.0, 1);
        bay.flood(-5.0, 0.1);
        let mut p = Party::new(0.0);
        p.target = Some(MOUNT);
        let mut t = 0.0;
        while !p.done() && t < 120.0 {
            p.step(&bay, 1.0 / 30.0, &[]);
            t += 1.0 / 30.0;
        }
        assert_eq!(p.across(), WALKERS, "after {t} s");
        assert!(t < 50.0, "{t}");
    }

    /// A party taken on from a friend who left stands where theirs stood, and walks on to the Mount.
    #[test]
    fn a_party_taken_on_walks_on_from_where_it_was() {
        let mut bay = Bay::new();
        let ch = Channels::at(0.0);
        bay.lay(&ch, &ch, 0.0, 1);
        bay.flood(-5.0, 0.1);
        let mut theirs = Party::new(0.16);
        theirs.target = Some(MOUNT);
        for _ in 0..(10 * 30) {
            theirs.step(&bay, 1.0 / 30.0, &[]);
        }
        let sent: Vec<([f32; 2], i32)> = theirs
            .walkers
            .iter()
            .map(|w| (w.at, crate::wire::code(w.state)))
            .collect();
        let mut p = Party::adopt(theirs.guide, &sent);
        p.step(&bay, 1.0 / 30.0, &[]);
        for (a, b) in p.walkers.iter().zip(&theirs.walkers) {
            assert!(dist(a.at, b.at) < 0.01, "{:?} {:?}", a.at, b.at);
        }
        let mut t = 0.0;
        while !p.done() && t < 120.0 {
            p.autopilot(&bay, false);
            p.step(&bay, 1.0 / 30.0, &[]);
            t += 1.0 / 30.0;
        }
        assert_eq!(p.across(), WALKERS, "after {t} s");
    }
}
