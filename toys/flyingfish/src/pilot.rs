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
    /// will it duck this stoop
    duck: bool,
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
                // it sees the bird fold its wings, and most times dives for the water at once
                let fold = matches!(g.bird.wing, Wing::Fold { t } if t < 0.02);
                if fold {
                    self.duck = self.rng.unit() < 0.8;
                }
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
