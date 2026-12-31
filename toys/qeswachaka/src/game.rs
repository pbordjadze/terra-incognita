//! The game without its pictures: the bridge, the carrier, the go and its end, run on by the clock and the
//! fingers' haul and hold. Kept apart from the drawing so a go can be played headless (the tests below,
//! and `examples/goes.rs`).

use crate::bridge::{Bridge, SLACK_MAX, SLACK_MIN, SPAN};
use crate::go::Go;
use crate::walker::{Fall, State, Walker};

/// The haul a new bridge is made with (floor, handrails): metres of rope beyond the span, unstretched
/// (hauled taut, so a little less than the span: about 1.7 m of sag under its own weight).
pub const BUILT: [f64; 2] = [-0.3, -0.1];

/// What happened in a step, for the sound and the haptics.
#[derive(Clone, Copy, Debug, Default)]
pub struct Happened {
    pub snapped: bool,
    /// the cable that parted, if one did
    pub parted: Option<usize>,
    pub dropped: bool,
    pub splash: bool,
    pub made: bool,
    pub lost: bool,
    pub step: f64,
    pub new_go: bool,
}

pub struct Game {
    pub bridge: Bridge,
    pub walker: Walker,
    pub go: Go,
    pub fall: Option<Fall>,
    /// bundles carried across and piled on the near bank
    pub pile: u32,
    /// sixtieths of a second the opening bridge still has to settle under him (done in the toy's warming,
    /// a slice at a time, or at the first step)
    settling: u32,
}

/// How long the opening bridge settles under the carrier before the go runs (sixtieths of a second).
const SETTLE: u32 = 180;

impl Game {
    /// A game opening with the carrier already a third of the way over, the bridge settled under him.
    pub fn new() -> Game {
        let go = Go::new(0, 0);
        let mut bridge = Bridge::new(BUILT, go.sound());
        let mut walker = Walker::new(go.load_kg);
        walker.x = SPAN * 0.66;
        walker.state = State::Crossing;
        bridge.load = walker.load(0.0);
        Game {
            bridge,
            walker,
            go,
            fall: None,
            // two bundles already brought over this morning, piled where the carrier is coming
            pile: 2,
            settling: SETTLE,
        }
    }

    /// Settles the opening bridge under the carrier for up to `n` sixtieths of a second; true once settled.
    pub fn settle(&mut self, n: u32) -> bool {
        let k = n.min(self.settling);
        for _ in 0..k {
            self.bridge.load = self.walker.load(0.0);
            self.bridge.run(1.0 / 60.0);
        }
        self.settling -= k;
        self.settling == 0
    }

    /// Go number `n` begins: a month on (or a new bridge in June), the next carrier stepping on.
    pub fn start_go(&mut self, n: u32) {
        let wins = self.go.wins;
        let mut go = Go::new(n, wins);
        if go.renewed() {
            self.bridge.slack = BUILT;
            self.bridge.hang();
        } else {
            // grass rope settles and stretches over a month (drawn: 6 cm)
            self.bridge.slack[0] = (self.bridge.slack[0] + 0.06).min(SLACK_MAX);
            self.bridge.slack[1] = (self.bridge.slack[1] + 0.04).min(SLACK_MAX);
        }
        go.wins = wins;
        self.bridge.sound = go.sound();
        self.walker = Walker::new(go.load_kg);
        self.walker.x = SPAN + 1.0;
        self.fall = None;
        self.go = go;
    }

    /// Hauls a group (0 floor, 1 handrails) to this slack.
    pub fn haul(&mut self, group: usize, slack: f64) {
        if let Some(s) = self.bridge.slack.get_mut(group) {
            *s = slack.clamp(SLACK_MIN, SLACK_MAX);
        }
    }

    /// Runs the game on by `dt` seconds.
    pub fn step(&mut self, dt: f64) -> Happened {
        self.settle(SETTLE);
        let mut out = Happened::default();
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.go.t += dt;
        let wind = if self.bridge.rules.wind {
            self.go.wind(self.go.t, 0.0)
        } else {
            0.0
        };
        self.bridge.wind = wind;
        let mut left = dt;
        while left > 1e-9 {
            let h = left.min(1.0 / 30.0);
            self.bridge.load = self.walker.load(wind);
            self.bridge.run(h);
            self.walker.run(&self.bridge, h);
            out.step = out.step.max(self.walker.stepped);
            left -= h;
        }
        if !self.bridge.sane() {
            self.bridge.hang();
        }
        out.parted = self.bridge.parted.take();
        out.snapped = out.parted.is_some();
        if let Some(f) = self.fall.as_mut() {
            out.splash = f.run(dt, wind);
        }
        self.judge(&mut out);
        out
    }

    /// The go's end, and what follows: the next go after a pause to see it.
    fn judge(&mut self, out: &mut Happened) {
        let t = self.go.t;
        if self.go.over.is_none() {
            match self.walker.state {
                State::Arrived => {
                    self.go.over = Some(t);
                    self.go.wins += 1;
                    self.pile += 1;
                    self.walker.laden = false;
                    out.made = true;
                }
                State::Clinging | State::Bereft => {
                    self.go.over = Some(t);
                    out.lost = true;
                    if self.walker.state == State::Bereft {
                        let f = self.walker.feet(&self.bridge);
                        let p = [f[0] + 0.3, f[1] + 1.1, f[2]];
                        let side = self.go.wind(t, 0.0).signum() * 1.2;
                        self.fall = Some(Fall::new(p, [0.4, 1.2, side]));
                        out.dropped = true;
                    }
                }
                _ => {}
            }
        }
        if let Some(o) = self.go.over {
            let won = self.walker.state == State::Arrived;
            // long enough to see how it ended and hear the quena, no longer
            let pause = if won { 4.0 } else { 5.5 };
            if t - o > pause {
                // a parted bridge is made new before anyone crosses again
                let n = if self.bridge.broken() {
                    (self.go.n / 12 + 1) * 12
                } else {
                    self.go.n + 1
                };
                self.start_go(n);
                out.new_go = true;
            }
        }
    }

    /// What's kept when the app goes away: the go, the crossings, the hauls, where he is.
    pub fn save(&self) -> String {
        let w = &self.walker;
        let crossing = w.state == State::Crossing;
        // only a carrier on the span is kept where he is; otherwise the go starts again from the far bank
        let x = if crossing { w.x } else { SPAN + 1.0 };
        format!(
            "{} {} {} {} {} {} {}",
            self.go.n,
            self.go.wins,
            self.pile,
            self.bridge.slack[0],
            self.bridge.slack[1],
            x,
            u8::from(crossing),
        )
    }

    /// Takes back what `save` kept; anything else is ignored.
    pub fn restore(&mut self, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() != 7 {
            return;
        }
        // the opening's settling is left behind: the saved go is hung afresh
        self.settling = 0;
        let n = v[0].clamp(0.0, 1e6) as u32;
        self.go.wins = v[1].clamp(0.0, 1e6) as u32;
        self.pile = v[2].clamp(0.0, 1e6) as u32;
        self.start_go(n);
        self.bridge.slack = [
            v[3].clamp(SLACK_MIN, SLACK_MAX),
            v[4].clamp(SLACK_MIN, SLACK_MAX),
        ];
        self.bridge.hang();
        if v[6] > 0.5 {
            self.walker.x = v[5].clamp(-1.0, SPAN + 3.0);
            self.walker.state = State::Crossing;
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is saved comes back the same, at any moment of a go (on the span, before, after).
    #[test]
    fn a_save_given_back_saves_the_same() {
        let mut g = Game::new();
        for k in 0..900 {
            g.step(1.0 / 10.0);
            if k % 37 == 0 {
                let s = g.save();
                let mut h = Game::new();
                h.restore(&s);
                assert_eq!(h.save(), s);
            }
        }
    }

    /// Plays goes with no finger at all: each still ends, and the next begins.
    #[test]
    fn a_go_left_alone_ends_and_the_next_begins() {
        let mut g = Game::new();
        let mut goes = 0;
        for _ in 0..(60 * 400) {
            if g.step(1.0 / 60.0).new_go {
                goes += 1;
            }
        }
        assert!(goes >= 3, "goes {goes}");
    }

    #[test]
    fn the_first_go_is_won_left_alone() {
        let mut g = Game::new();
        for _ in 0..(60 * 120) {
            let h = g.step(1.0 / 60.0);
            if h.made {
                return;
            }
            assert!(!h.lost, "lost the first go: {:?}", g.walker.state);
        }
        panic!("never arrived: {:?} at {}", g.walker.state, g.walker.x);
    }

    /// The first go may be kind, but the ones after it need a finger: left alone, they are lost.
    #[test]
    fn later_goes_left_alone_are_lost() {
        let mut g = Game::new();
        let (mut made, mut lost) = (0, 0);
        for _ in 0..(60 * 600) {
            let h = g.step(1.0 / 60.0);
            made += u32::from(h.made);
            lost += u32::from(h.lost);
        }
        // the first, and hardly one in ten after it
        assert!(made <= 1 + (made + lost) / 10, "made {made} lost {lost}");
        assert!(lost >= 5, "made {made} lost {lost}");
    }

    #[test]
    fn restore_of_garbage_changes_nothing() {
        let mut g = Game::new();
        let before = g.save();
        g.restore("nan 1 2 x");
        g.restore("");
        assert_eq!(before, g.save());
        g.restore("5 3 3 -9 9 14 1");
        assert!(g.bridge.slack[0] >= SLACK_MIN && g.bridge.slack[1] <= SLACK_MAX);
    }
}
