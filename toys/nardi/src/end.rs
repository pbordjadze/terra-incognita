//! The end of a game: the winner's points, the checkers gathered to their piles, the box slammed shut, and
//! opened again on a new game (at once when the toy plays itself, at a touch when people are playing).

use crate::game::{index, Game, Phase, OFF};
use crate::men::{side_of, Men};
use crate::sound::Hit;
use crate::{Flight, Nardi, Show};
use toy_kit::rounds::Outcome;
use toy_kit::Ctx;

/// A game won: how long its count shows before the checkers are gathered, and before the box is shut (s).
const SWEEP: f64 = 3.0;
const SLAM: f64 = 3.8;

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Nardi {
    pub(crate) fn won(&mut self, ctx: &mut Ctx, t: f64, winner: u8, points: u8) {
        self.points[winner as usize] += points as u32;
        if self.matched.playing() {
            self.matched.point(Outcome::Seat(winner as usize));
        }
        self.sound.hit(Hit::Cadence);
        self.sound.hit(Hit::Doli {
            low: true,
            vel: 1.0,
        });
        if points >= 2 {
            // a mars: the doli struck again, at the rim
            self.sound.hit(Hit::Doli {
                low: false,
                vel: 0.9,
            });
        }
        ctx.feel(toy_kit::chrome::Haptic::Thud);
        self.show = Show::End { at: t, shut: false };
    }

    /// Begins again at once (a person sat down, or the variant changed): the box shut and opened anew.
    pub(crate) fn afresh(&mut self, t: f64) {
        self.think = None;
        self.plan.clear();
        self.held = None;
        self.chosen = None;
        self.throwing = None;
        // straight to the gathering, past the pause a finished game gets
        self.show = Show::End {
            at: t - 0.75,
            shut: false,
        };
        self.dirty = true;
    }

    pub(crate) fn ending(&mut self, ctx: &mut Ctx, t: f64, at: f64, shut: bool) {
        let u = t - at;
        self.dirty = true;
        // the count chalked and seen (`art::paint_count`), then the checkers gathered and the box slammed
        let (sweep, slam) = if matches!(self.game.phase, Phase::Over { .. }) {
            (SWEEP, SLAM)
        } else {
            (0.8, 1.6)
        };
        if !shut && self.fold == 0.0 && u >= sweep && !self.swept() && self.flights.is_empty() {
            self.sweep(t);
        }
        if !shut {
            if u >= slam {
                let before = self.fold;
                self.fold = ease(((u - slam) / 0.45).min(1.0)).powf(1.6);
                if self.fold >= 1.0 && before < 1.0 {
                    self.sound.hit(Hit::Slam);
                    ctx.feel(toy_kit::chrome::Haptic::Thud);
                    self.flights.clear();
                    self.show = Show::End { at, shut: true };
                }
            }
            return;
        }
        // shut: a table of people waits for a touch (the match's won pause); the toy alone opens it again
        let people = self.humans.iter().any(|&h| h);
        let waiting = people && matches!(self.matched.stage(), toy_kit::rounds::Stage::Won { .. });
        if !waiting && u >= 2.8 {
            if self.fold >= 1.0 {
                self.new_game();
            }
            self.fold = 1.0 - ease((u - 2.8) / 0.5);
            if self.fold <= 0.0 {
                self.fold = 0.0;
                self.show = Show::Opening {
                    at: t + 0.3,
                    thrown: false,
                };
                if people && !self.matched.playing() {
                    self.matched.touch(t);
                }
            }
        }
    }

    fn swept(&self) -> bool {
        self.men.pts.iter().all(|p| p.is_empty()) && self.men.bar.iter().all(|b| b.is_empty())
    }

    /// Every checker still out goes to its side's pile.
    fn sweep(&mut self, t: f64) {
        let v = self.game.rules.variant;
        let mut k = 0;
        for i in 0..24usize {
            while let Some(&id) = self.men.pts[i].last() {
                let s = side_of(id);
                let p = (1..=24u8).find(|&p| index(v, s, p) == i).unwrap_or(1);
                let at = self.top(s, p);
                self.men.pts[i].pop();
                self.flights.push(Flight {
                    id,
                    from: at,
                    side: s,
                    to: OFF,
                    t0: t + k as f64 * 0.025,
                    dur: 0.4,
                    hop: true,
                });
                k += 1;
            }
        }
        for s in 0..2u8 {
            while let Some(id) = self.men.bar[s as usize].pop() {
                let at = self.table.on_bar(s, self.men.bar[s as usize].len());
                self.flights.push(Flight {
                    id,
                    from: at,
                    side: s,
                    to: OFF,
                    t0: t + k as f64 * 0.025,
                    dur: 0.4,
                    hop: true,
                });
                k += 1;
            }
        }
    }

    pub(crate) fn new_game(&mut self) {
        self.game = Game::new(self.rules);
        self.men = Men::from_position(&self.game.pos);
        self.flights.clear();
        self.think = None;
        self.plan.clear();
        self.boxed_dirty = true;
        self.dirty = true;
    }
}
