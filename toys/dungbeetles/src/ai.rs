//! The veld's own player, for a half no finger has landed in (and both before anyone touches): it rolls
//! straight for home, goes for the rival's ball when the rival is ahead and near, and fetches a ball when
//! it has none. It looks again only a few times a second, as a person's eye does, and hammers a wrestle a
//! little slower than a quick thumb. In a match, a half no finger has played gets it gently (`Game::weak`):
//! it looks less often, never raids, and its dances as often as not take no bearing for home.

use crate::beetle::Doing;
use crate::game::{dist, Game, DANCE, HOME, STEAL};

/// Seconds between the veld's player's looks.
const LOOK_S: f64 = 0.3;
/// Gently (`Game::weak`): it looks less often, aims worse and never raids.
const LOOK_WEAK_S: f64 = 1.0;
const WOB: f64 = 30.0;
const WOB_WEAK: f64 = 160.0;
/// The chance, at each of its looks, that it stops to dance again when playing gently.
const REDANCE_WEAK: f64 = 0.45;

impl Game {
    pub fn think(&mut self, i: usize, dt: f64) {
        if self.beetles[i].human {
            return;
        }
        self.beetles[i].think -= dt;
        if self.beetles[i].think > 0.0 {
            return;
        }
        let look = if self.weak { LOOK_WEAK_S } else { LOOK_S };
        self.beetles[i].think = look * (0.7 + 0.6 * self.rand());
        // gently, it stops now and then to dance again on the way, as a beetle does
        if self.weak
            && self.on[DANCE]
            && self.beetles[i].doing == Doing::Rolling
            && self.rand() < REDANCE_WEAK
        {
            self.start_dance(i);
        }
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
        if self.beetles[i].astray {
            return None;
        }
        if self.on[STEAL] && self.opening <= 0.0 && !self.weak {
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
        let wob = (self.rand() - 0.5) * if self.weak { WOB_WEAK } else { WOB } * self.u;
        Some([h[0] + wob, h[1] + wob])
    }

    fn run_aim(&mut self, i: usize) -> [f64; 2] {
        let p = self.beetles[i].p;
        let fetch = self.fetch(i);
        if self.on[STEAL] && self.opening <= 0.0 && !self.weak && self.beetles[i].raids > 0 {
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
