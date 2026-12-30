//! What falls: shaken fruit to the earth, spat stones and the seedlings some of them become, and the
//! leaves a shake brings down (`herd.rs`).

use crate::herd::{Ev, Herd, Seedling, MAX_SEEDLINGS, SEEN};
use crate::plan::MARKS;

const G: f64 = 9.8;

impl Herd {
    pub(crate) fn fall(&mut self, dt: f64) {
        let t = self.t;
        let fruit = self.drops.iter_mut().map(|d| (true, d));
        for (thud, d) in fruit.chain(self.nuts.iter_mut().map(|d| (false, d))) {
            if d.landed.is_none() {
                d.v[1] -= G * dt;
                d.p[0] += d.v[0] * dt;
                d.p[1] += d.v[1] * dt;
                if d.p[1] <= d.floor {
                    d.p[1] = d.floor;
                    d.landed = Some(t);
                    if thud && self.events.len() < 64 {
                        self.events.push(Ev::Thud { x: d.p[0] });
                    }
                }
            }
        }
        // fallen fruit no goat comes for withers away after a while
        self.drops
            .retain(|d| d.claimed || d.landed.is_none_or(|l| t - l < 40.0));
    }

    /// The shaken leaves: down slowly, rocking side to side as a leaf does, and lying a while where they land.
    pub(crate) fn flutter(&mut self, dt: f64) {
        let t = self.t;
        for l in &mut self.leaves {
            if l.landed.is_some() {
                continue;
            }
            l.ph += dt * 4.5;
            l.p[0] += (l.vx + 0.7 * l.ph.sin()) * dt;
            l.p[1] -= (0.75 + 0.35 * l.ph.cos().abs()) * dt;
            if l.p[1] <= l.floor {
                l.p[1] = l.floor;
                l.landed = Some(t);
            }
        }
        self.leaves.retain(|l| l.landed.is_none_or(|w| t - w < 8.0));
    }

    pub(crate) fn sprout(&mut self) {
        // a stone that has lain a while may come up (Delibes et al.: most spat stones were still viable)
        let t = self.t;
        let mut i = 0;
        while i < self.nuts.len() {
            let n = self.nuts[i];
            if n.landed.is_some_and(|l| t - l > 5.0) {
                self.nuts.remove(i);
                // not where a seedling already stands: two would grow into one
                let room = self
                    .seedlings
                    .iter()
                    .all(|sd| (sd.x - n.p[0]).abs() > 0.5 || (sd.y - n.p[1]).abs() > 0.5);
                // nor where a goat stands to graze: it would graze through it
                let clear = MARKS.iter().all(|m| {
                    let dy = n.p[1] - m[1];
                    (n.p[0] - m[0]).abs() > 0.85 || !(-0.6..0.9).contains(&dy)
                });
                if room
                    && clear
                    && self.rng.unit() < 0.6
                    && n.p[0].abs() > 0.7
                    && n.p[0].abs() < SEEN
                {
                    if self.seedlings.len() >= MAX_SEEDLINGS {
                        self.seedlings.remove(0);
                    }
                    self.seedlings.push(Seedling {
                        x: n.p[0],
                        y: n.p[1],
                        born: t,
                    });
                    self.events.push(Ev::Sprout { x: n.p[0] });
                }
            } else {
                i += 1;
            }
        }
    }
}
