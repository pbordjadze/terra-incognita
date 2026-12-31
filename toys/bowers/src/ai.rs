//! A bird no finger is playing plays himself. Before anyone plays, both are keen (the toy's own round, so
//! its card is alive and the game obvious). In a match, a bird no one has played is a weaker one: slower,
//! slower to make up his mind, a raider less often, and now and then distracted by something that isn't
//! blue, so that one player alone can beat him with effort, and a first try at the gesture sometimes does.

use crate::game::{dist, At, Game};

/// How a bird playing himself goes about it.
#[derive(Clone, Copy, Debug)]
pub struct Mind {
    /// his top speed (points a second)
    pub pace: f64,
    /// the least time before he thinks again, and how much longer at most (seconds)
    pub think: (f64, f64),
    /// how likely he is to raid an unguarded court rather than fetch from the floor
    pub raid: f64,
    /// how likely he is to wander off to look at something else
    pub wander: f64,
    /// how likely he is to notice the other on his court and go home to guard it
    pub wary: f64,
}

/// Both birds, before anyone plays.
pub const KEEN: Mind = Mind {
    pace: 330.0,
    think: (0.35, 0.5),
    raid: 0.45,
    wander: 0.0,
    wary: 1.0,
};

/// A bird in a match that no one has played.
pub const WEAK: Mind = Mind {
    pace: 210.0,
    think: (0.7, 1.0),
    raid: 0.2,
    wander: 0.35,
    wary: 0.5,
};

impl Game {
    /// How the bird of seat `s` plays himself now.
    pub fn mind(&self) -> Mind {
        if self.alone {
            KEEN
        } else {
            WEAK
        }
    }

    /// A bird playing himself decides where to go.
    pub(crate) fn think(&mut self, s: usize) {
        if self.birds[s].played || self.t < self.birds[s].think || self.birds[s].stun > 0.0 {
            return;
        }
        let mind = self.mind();
        let o = 1 - s;
        let home = self.bowers[s].court_pt();
        let wobble = [16.0 * self.rng.signed(), 10.0 * self.rng.signed()];
        let raided = self.on[crate::game::GUARD] && self.bowers[s].inside(self.birds[o].p) < 1.6;
        let to = if self.birds[s].carrying.is_some() {
            [home[0] + wobble[0], home[1] + wobble[1]]
        } else if raided && self.rng.unit() < mind.wary {
            // the other is on his court: home to guard it
            home
        } else if self.rng.unit() < mind.wander {
            // something else catches his eye
            let seat = self.bowers[s].seat;
            let [w, h] = seat.size();
            seat.to_screen([
                w * (0.15 + 0.7 * self.rng.unit()),
                h * (0.3 + 0.6 * self.rng.unit()),
            ])
        } else if !self.home(o) && self.count(o) > 0 && self.rng.unit() < mind.raid {
            self.nearest(s, |a| a == At::Court(o)).unwrap_or(home)
        } else {
            self.nearest(s, |a| a == At::Loose).unwrap_or(home)
        };
        let b = &mut self.birds[s];
        b.to = to;
        b.think = self.t + mind.think.0 + mind.think.1 * self.rng.unit();
    }

    /// The nearest wanted thing to a bird that is `at` somewhere.
    pub(crate) fn nearest(&self, s: usize, at: impl Fn(At) -> bool) -> Option<[f64; 2]> {
        let p = self.birds[s].p;
        self.items
            .iter()
            .filter(|i| at(i.at) && self.wanted(i.kind))
            .min_by(|a, b| dist(a.p, p).total_cmp(&dist(b.p, p)))
            .map(|i| i.p)
    }
}
