//! The veld's own player, for a half no finger has landed in (and both before anyone touches): it rolls
//! straight for home, goes for the rival's ball when the rival is ahead and near, and fetches a ball when
//! it has none. It looks again only a few times a second, as a person's eye does, and hammers a wrestle a
//! little slower than a quick thumb.

use crate::beetle::Doing;
use crate::game::{dist, Game, HOME, STEAL};

/// Seconds between the veld's player's looks.
const LOOK_S: f64 = 0.3;

impl Game {
    pub fn think(&mut self, i: usize, dt: f64) {
        if self.beetles[i].human {
            return;
        }
        self.beetles[i].think -= dt;
        if self.beetles[i].think > 0.0 {
            return;
        }
        self.beetles[i].think = LOOK_S * (0.7 + 0.6 * self.rand());
        let aim = match self.beetles[i].doing {
            Doing::Rolling | Doing::Dancing { .. } if self.beetles[i].ball.is_some() => {
                self.roll_aim(i)
            }
            Doing::Running | Doing::Stunned { .. } => Some(self.run_aim(i)),
            _ => self.beetles[i].aim,
        };
        self.beetles[i].aim = aim;
    }

    /// How far a seat's ball still has to go (points; infinite with none).
    pub fn to_go(&self, i: usize) -> f64 {
        match self.beetles[i].ball.and_then(|k| self.balls.get(k)) {
            Some(b) => self.depth(i, b.p) - HOME * self.u,
            None => f64::INFINITY,
        }
    }

    fn rival_ball(&self, i: usize) -> Option<[f64; 2]> {
        let r = 1 - i;
        if !matches!(
            self.beetles[r].doing,
            Doing::Rolling | Doing::Dancing { .. }
        ) {
            return None;
        }
        self.beetles[r]
            .ball
            .and_then(|k| self.balls.get(k))
            .map(|b| b.p)
    }

    fn roll_aim(&mut self, i: usize) -> Option<[f64; 2]> {
        let k = self.beetles[i].ball?;
        let p = self.balls.get(k)?.p;
        if self.on[STEAL] && self.cooldown <= 0.0 {
            if let Some(rb) = self.rival_ball(i) {
                let behind = self.to_go(i) - self.to_go(1 - i);
                let near = dist(p, rb) < 160.0 * self.u;
                let keen =
                    (self.beetles[i].raider && behind > -20.0 * self.u) || behind > 40.0 * self.u;
                if near && keen && self.beetles[i].raids > 0 && self.rand() < 0.35 {
                    self.beetles[i].raids -= 1;
                    self.beetles[i].raid = true;
                    return Some(rb);
                }
            }
        }
        let h = self.home_of(i, p);
        // a little of its own aim, as a person's
        let wob = (self.rand() - 0.5) * 30.0 * self.u;
        Some([h[0] + wob, h[1] + wob])
    }

    fn run_aim(&mut self, i: usize) -> [f64; 2] {
        let p = self.beetles[i].p;
        let fetch = self.fetch(i);
        if self.on[STEAL] && self.cooldown <= 0.0 && self.beetles[i].raids > 0 {
            if let Some(rb) = self.rival_ball(i) {
                if dist(p, rb) < dist(p, fetch) * 0.6 {
                    self.beetles[i].raids -= 1;
                    self.beetles[i].raid = true;
                    return rb;
                }
            }
        }
        fetch
    }
}
