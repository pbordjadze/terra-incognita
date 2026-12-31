//! A flier of its own, for a half no one is holding: it puts its kite across the other's line and saws,
//! letting out and pulling in, and now and then it holds still, as people do, which is when a line goes.
//! A little slower and less sure than a hand, so a person who keeps their line moving beats it.

use crate::pen::Rng;
use crate::sky::Sky;

#[derive(Clone, Copy)]
pub struct Pilot {
    rng: Rng,
    /// let out (+1) or pull in (-1)
    dir: f64,
    /// held still until then (s)
    hold_until: f64,
    /// the next time it may choose to hold
    next_choice: f64,
    /// its aim's error, chosen now and then
    err: [f64; 2],
    next_err: f64,
    /// how fast it saws (points ahead of its kite)
    pub pace: f64,
    /// how often it holds still when it may (0..1), and for how long at most (s)
    holds: f64,
    hold_for: f64,
    /// how far off its aim wanders (points)
    wobble: f64,
}

impl Pilot {
    pub fn new(seed: u64) -> Pilot {
        Pilot {
            rng: Rng::new(seed),
            dir: 1.0,
            hold_until: 0.0,
            next_choice: 1.0,
            err: [0.0; 2],
            next_err: 0.0,
            pace: 34.0,
            holds: 0.35,
            hold_for: 0.9,
            wobble: 18.0,
        }
    }

    /// The toy's side in a match, against a person: slower to saw, quicker to hold still, and its aim
    /// looser, so a thumb that keeps its line moving takes it.
    pub fn weak(seed: u64) -> Pilot {
        Pilot {
            pace: 24.0,
            holds: 0.55,
            hold_for: 1.6,
            wobble: 30.0,
            ..Pilot::new(seed)
        }
    }

    /// Where seat `i`'s flier wants its kite at `t`.
    pub fn aim(&mut self, sky: &Sky, i: usize, t: f64) -> Option<[f64; 2]> {
        let me = &sky.k[i];
        let them = &sky.k[1 - i];
        if me.free.is_some() || me.up < 1.0 {
            return None;
        }
        if t > self.next_err {
            self.next_err = t + 0.35 + self.rng.uniform() * 0.4;
            self.err = [
                self.rng.signed() * self.wobble,
                self.rng.signed() * self.wobble,
            ];
        }
        let hand = sky.w.hand(i);
        if sky.crossed() {
            if t < self.hold_until {
                return Some(me.p);
            }
            if t > self.next_choice {
                self.next_choice = t + 0.6 + self.rng.uniform() * 1.0;
                if self.rng.uniform() < self.holds {
                    // a hold, then a good spell of sawing before it may hold again
                    self.hold_until = t + 0.6 + self.rng.uniform() * self.hold_for;
                    self.next_choice = self.hold_until + 1.2;
                }
            }
            // let out: the kite away from the hook; pull in: back toward it, never through it
            let hook = sky.crossing.unwrap_or(hand);
            let d = [me.p[0] - hook[0], me.p[1] - hook[1]];
            let r = d[0].hypot(d[1]).max(1.0);
            let speed = me.v[0].hypot(me.v[1]);
            let blocked = speed < 20.0 && self.dir > 0.0 && t > self.hold_until + 0.4;
            if r > sky.w.deep * 0.24 || blocked {
                self.dir = -1.0;
            } else if r < 45.0 {
                self.dir = 1.0;
            }
            let k = self.pace * self.dir / r;
            return Some([me.p[0] + d[0] * k + self.err[0] * 0.2, me.p[1] + d[1] * k]);
        }
        if them.free.is_some() {
            return Some(sky.w.home(i));
        }
        // sweep the kite across their line, between their kite and their roof: the lines catch there.
        // Aim past their line from whichever side our kite is on now.
        let line = &them.line.pts;
        let q = line[line.len() * 6 / 10];
        let a = line[line.len() / 3];
        let b = line[line.len() * 9 / 10];
        let dir = [b[0] - a[0], b[1] - a[1]];
        let l = dir[0].hypot(dir[1]).max(1.0);
        let mut n = [-dir[1] / l, dir[0] / l];
        let side = dir[0] * (me.p[1] - a[1]) - dir[1] * (me.p[0] - a[0]);
        // (n is on the side where that cross product is positive: go to the other)
        if side > 0.0 {
            n = [-n[0], -n[1]];
        }
        let _ = hand;
        Some([
            q[0] + n[0] * 50.0 + self.err[0],
            q[1] + n[1] * 50.0 + self.err[1],
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky::World;

    /// A kite held still in the middle: the pilot gets its line across it and saws it through.
    #[test]
    fn it_crosses_a_held_line() {
        let w = World {
            across: 393.0,
            deep: 852.0,
        };
        let mut s = Sky::new(w);
        let mut p = Pilot::new(2);
        let hold = [w.across * 0.5, w.deep * 0.45];
        let mut cut = None;
        for n in 0..1500 {
            let t = n as f64 / 60.0;
            s.k[0].want = Some(hold);
            s.k[1].want = p.aim(&s, 1, t);
            s.run(1.0 / 60.0, true);
            if s.events
                .iter()
                .any(|e| matches!(e, crate::sky::Event::Cut(_)))
            {
                cut = Some(t);
                break;
            }
        }
        assert!(cut.is_some_and(|t| t < 12.0), "{cut:?}");
    }
}
