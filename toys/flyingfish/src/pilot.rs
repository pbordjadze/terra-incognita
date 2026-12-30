//! The fish playing by itself before anyone touches it (the card on Terra's globe is alive): a fair player,
//! not a perfect one. It taxis to a speed it fancies, drops its tail in as it comes down (sometimes a
//! moment late, and goes in), and ducks a stooping frigatebird more often than not.

use crate::game::{Game, Rng, State, Wing};

pub struct Pilot {
    rng: Rng,
    /// the taxi speed it means to reach this time (m/s)
    aim: f64,
    /// how high over the water it means to drop its tail in (m): too low and it is late
    dip: f64,
    /// seconds to wait in the water before the next taxi
    wait: f64,
    /// will it duck this stoop, and has it made up its mind for this one
    duck: bool,
    decided: bool,
    held: bool,
}

impl Pilot {
    pub fn new(seed: u64) -> Pilot {
        let mut p = Pilot {
            rng: Rng::new(seed ^ 0xF15),
            aim: 17.0,
            dip: 0.6,
            wait: 0.6,
            duck: true,
            decided: false,
            held: false,
        };
        p.fresh();
        p
    }

    fn fresh(&mut self) {
        self.aim = self.rng.range(15.0, 20.5);
        // mostly in time, now and then too late
        self.dip = if self.rng.unit() < 0.16 {
            -0.2
        } else {
            self.rng.range(0.25, 0.9)
        };
        self.wait = self.rng.range(0.15, 0.6);
    }

    /// Whether its finger is down now.
    pub fn held(&mut self, g: &Game, dt: f64) -> bool {
        let f = &g.fish;
        let above = g.above();
        // it sees the bird fold its wings and makes up its mind once for the stoop, whatever the frame
        // rate (it ducks most times); once the bird soars again, the next is a new one
        match g.bird.wing {
            Wing::Fold { .. } if !self.decided => {
                self.duck = self.rng.unit() < 0.8;
                self.decided = true;
            }
            Wing::Soar => self.decided = false,
            _ => {}
        }
        self.held = match f.state {
            State::Swim => {
                self.wait -= dt;
                self.wait <= 0.0
            }
            State::Taxi { t, most } => {
                // it stays down on the water while the bird stoops, if it means to duck
                let low = self.duck && matches!(g.bird.wing, Wing::Stoop { .. });
                let go = (f.vx >= self.aim && !low) || t > most * 0.85;
                if go {
                    self.fresh();
                }
                !go
            }
            State::Glide => {
                // if it means to duck, it dives for the water as soon as the bird folds
                let stooping = matches!(g.bird.wing, Wing::Fold { .. } | Wing::Stoop { .. });
                let duck = stooping && self.duck;
                let coming = f.vy < 0.0 && above < self.dip;
                duck || coming
            }
            State::Caught(_) => false,
        };
        self.held
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::MAHI;

    /// It makes up its mind once for each stoop, at 30 frames a second as at 60, and ducks most of them,
    /// not all.
    #[test]
    fn it_decides_each_stoop_at_any_frame_rate() {
        for fps in [30.0, 60.0] {
            let dt = 1.0 / fps;
            let (mut stoops, mut ducked) = (0, 0);
            for seed in 1..9 {
                let mut g = Game::new(seed);
                g.on[MAHI] = false;
                let mut p = Pilot::new(seed);
                let mut folding = false;
                for _ in 0..(fps * 60.0) as usize {
                    if g.over.is_some_and(|o| o > 1.0) {
                        g.reset();
                    }
                    let held = p.held(&g, dt);
                    let fold = matches!(g.bird.wing, Wing::Fold { .. });
                    if fold && !folding {
                        assert!(p.decided, "{fps} fps, seed {seed}");
                        stoops += 1;
                        ducked += usize::from(p.duck);
                    }
                    folding = fold;
                    g.step(dt, held);
                    g.events.clear();
                }
            }
            let share = ducked as f64 / stoops as f64;
            assert!(
                stoops > 20 && share > 0.6 && share < 0.97,
                "{fps} fps: {ducked} of {stoops}"
            );
        }
    }
}
