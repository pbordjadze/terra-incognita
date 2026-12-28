//! The flight: one balloon in the Albuquerque box, seen from the side, looking east to the Sandias (north is
//! to the left, south to the right). On an October dawn the cold air in the valley drains south under an
//! inversion while the wind above it blows north (SOURCES.md), so a pilot steers by height alone: low to go
//! south, high to come back. A burner heats the envelope's air, which takes seconds to lift it; the vent
//! spills it. The round is one morning: the key on a pole in the field, the sun coming up over the crest,
//! and when it is up the sun's thermals break the box.
//!
//! Metres and seconds, x along the valley (south positive), h the basket's floor above the field. The box
//! is drawn smaller and faster than the real one (an inversion up to 150 m deep, a balloon answering in
//! tens of seconds) so that a round fits in a minute; its order and its lag are kept.

/// The pole, and the key on its top (m).
pub const POLE_X: f64 = 12.0;
pub const POLE_TOP: f64 = 14.0;
/// The top of the cold layer (the inversion), drawn.
pub const INVERSION: f64 = 36.0;
/// The drainage wind toward the south under it, and the wind toward the north above it (m/s, drawn).
pub const LOW_WIND: f64 = 2.8;
pub const HIGH_WIND: f64 = 3.0;
/// A round: the sun clears the crest at `SUNUP`, and by `ROUND` the box is gone.
pub const SUNUP: f64 = 46.0;
pub const ROUND: f64 = 56.0;
/// The basket's rim above its floor, and how far a hand reaches from it for the key.
pub const RIM: f64 = 1.1;
pub const REACH: f64 = 1.5;
/// Where each morning's flight starts: north of the pole, low, drifting south toward it.
pub const START: [f64; 2] = [-31.0, 16.0];
/// Past these the balloon has left the field (m).
pub const AWAY: f64 = 40.0;
/// The highest it goes (the picture's top).
pub const CEILING: f64 = 110.0;

/// The rules a switch turns off.
pub const RULES: [&str; 2] = [
    "Two winds, one above the other",
    "Hot air takes time to lift",
];

pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The wind at height `h` (m/s, south positive). With the box, the drainage wind below the inversion (calm
/// right at the ground, where the grass holds it) and the opposite wind above; without, the one wind
/// everywhere. `broken` (0..1): the sun's thermals mixing the layers into a light and fitful air.
pub fn wind(h: f64, two_winds: bool, broken: f64) -> f64 {
    let low = LOW_WIND * (0.3 + 0.7 * smoothstep(0.0, 7.0, h));
    let w = if two_winds {
        let k = smoothstep(INVERSION - 7.0, INVERSION + 7.0, h);
        low * (1.0 - k) - HIGH_WIND * k
    } else {
        low
    };
    w * (1.0 - 0.8 * broken.clamp(0.0, 1.0))
}

/// One balloon: where it is and the heat in its envelope.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Balloon {
    pub x: f64,
    pub h: f64,
    pub vx: f64,
    pub vh: f64,
    /// The envelope's air above what holds it level (0): what the burner adds and the vent spills.
    pub heat: f64,
    /// What of that heat has reached the crown and lifts (it lags the heat).
    pub lift: f64,
    /// The burner and the vent now (0..1).
    pub burn: f64,
    pub vent: f64,
}

impl Balloon {
    pub fn at(p: [f64; 2]) -> Balloon {
        Balloon {
            x: p[0],
            h: p[1],
            vx: LOW_WIND * 0.8,
            vh: 0.0,
            heat: 0.0,
            lift: 0.0,
            burn: 0.0,
            vent: 0.0,
        }
    }

    /// `dt` seconds of flight with the burner at `burn` and the vent at `vent` (0..1) in a wind of `wind`.
    /// `lag`: hot air takes its time to reach the crown and the balloon its time to answer.
    pub fn step(&mut self, dt: f64, burn: f64, vent: f64, wind: f64, lag: bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.burn = burn.clamp(0.0, 1.0);
        self.vent = vent.clamp(0.0, 1.0);
        // the burner heats, the vent spills, the envelope cools by itself: left alone it slowly sinks
        let dq = 0.5 * self.burn - 0.9 * self.vent - 0.045 - 0.12 * self.heat;
        self.heat = (self.heat + dq * dt).clamp(-1.3, 1.4);
        let (tl, tv) = if lag { (2.0, 1.4) } else { (0.12, 0.12) };
        self.lift += (self.heat - self.lift) * (1.0 - (-dt / tl).exp());
        let want = 4.6 * self.lift;
        self.vh += (want - self.vh) * (1.0 - (-dt / tv).exp());
        self.h += self.vh * dt;
        if self.h <= 0.0 {
            self.h = 0.0;
            self.vh = self.vh.max(0.0);
        }
        if self.h >= CEILING {
            self.h = CEILING;
            self.vh = self.vh.min(0.0);
        }
        // on the ground the basket sits in the grass; in the air it goes with the wind
        let w = if self.h < 0.3 { 0.0 } else { wind };
        self.vx += (w - self.vx) * (1.0 - (-dt / 1.2).exp());
        self.x += self.vx * dt;
    }
}

/// What a round's step did, for the sound and the hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The key taken.
    Grab,
    /// The basket brushed past the pole below its top.
    Brush,
    /// Passed the pole: how far the rim was from the key (m).
    Pass(f64),
    /// The basket set down on the field.
    Down,
}

/// How a round ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Grabbed,
    Sunup,
    Away,
    Landed,
}

/// A morning's flight.
#[derive(Clone, Debug)]
pub struct Round {
    pub t: f64,
    pub b: Balloon,
    /// Whose flight this is (a colour), or none while the toy flies it by itself.
    pub owner: Option<usize>,
    /// The flight's track, a point every fifth of a second (x, h).
    pub trail: Vec<[f32; 2]>,
    /// The nearest the rim came to the key on a pass (m), and where.
    pub best: f64,
    pub best_at: [f64; 2],
    pub end: Option<(f64, End)>,
    /// The round's own aim when it flies itself (m above the key: a little off, so it sometimes misses).
    pub aim: f64,
    trail_acc: f64,
    near: bool,
    round_again: bool,
    grounded: f64,
}

pub const TRAIL_EVERY: f64 = 0.2;
pub const TRAIL_MAX: usize = 400;

impl Round {
    pub fn new(aim: f64) -> Round {
        Round {
            t: 0.0,
            b: Balloon::at(START),
            owner: None,
            trail: Vec::with_capacity(TRAIL_MAX),
            best: f64::INFINITY,
            best_at: [POLE_X, POLE_TOP],
            end: None,
            aim,
            trail_acc: TRAIL_EVERY,
            near: false,
            round_again: false,
            grounded: 0.0,
        }
    }

    /// How far the sun is up (0 the round's start, 1 over the crest) and how broken the box (0..1).
    pub fn sun(&self) -> f64 {
        (self.t / SUNUP).clamp(0.0, 1.0)
    }
    pub fn broken(&self) -> f64 {
        smoothstep(SUNUP, ROUND, self.t)
    }

    pub fn flying(&self) -> bool {
        self.end.is_none()
    }

    /// `dt` of the morning: the balloon flown, its passes at the pole judged. Events go into `out`.
    pub fn step(&mut self, dt: f64, burn: f64, vent: f64, on: &[bool; 2], out: &mut Vec<Event>) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        if self.end.is_some() {
            // after the end the balloon drifts on, cooling, while the next morning waits
            let w = wind(self.b.h, on[0], 1.0);
            let was = self.b.h;
            self.b.step(dt, 0.0, 0.0, w, on[1]);
            if was > 0.0 && self.b.h == 0.0 {
                out.push(Event::Down);
            }
            return;
        }
        let was = self.b;
        let w = wind(self.b.h, on[0], self.broken());
        self.b.step(dt, burn, vent, w, on[1]);
        if was.h > 0.0 && self.b.h == 0.0 && was.vh < -0.4 {
            out.push(Event::Down);
        }
        self.judge(&was, out);
        self.grounded = if self.b.h <= 0.0 {
            self.grounded + dt
        } else {
            0.0
        };
        self.trail_acc += dt;
        if self.trail_acc >= TRAIL_EVERY && self.trail.len() < TRAIL_MAX {
            self.trail_acc = 0.0;
            self.trail.push([self.b.x as f32, self.b.h as f32]);
        }
        if self.end.is_none() {
            if self.t >= ROUND {
                self.end = Some((self.t, End::Sunup));
            } else if self.b.x.abs() > AWAY {
                self.end = Some((self.t, End::Away));
            } else if self.grounded > 2.5 {
                self.end = Some((self.t, End::Landed));
            }
        }
    }

    /// The pole: a hand over the rim takes the key; a pass is measured from the rim to the key.
    fn judge(&mut self, was: &Balloon, out: &mut Vec<Event>) {
        let b = &self.b;
        let gap = b.h + RIM - POLE_TOP;
        let near = (b.x - POLE_X).abs() < 1.0;
        let crossed = (was.x - POLE_X) * (b.x - POLE_X) <= 0.0;
        if near || crossed {
            if gap.abs() < REACH {
                self.best = 0.0;
                self.best_at = [POLE_X, POLE_TOP];
                self.end = Some((self.t, End::Grabbed));
                out.push(Event::Grab);
                return;
            }
            if gap.abs() < self.best {
                self.best = gap.abs();
                self.best_at = [POLE_X, b.h + RIM];
            }
            if !self.near {
                out.push(if gap < 0.0 && b.h < POLE_TOP {
                    Event::Brush
                } else {
                    Event::Pass(gap.abs())
                });
            }
        }
        self.near = near || crossed;
    }

    /// The toy flying itself: as a pilot would, it reads where it will be in a few seconds, not where it
    /// is (its own balloon flown ahead with the burner off); low to the pole, and once past it up into the
    /// north wind and round again.
    pub fn autopilot(&mut self, on: &[bool; 2]) -> (f64, f64) {
        let b = self.b;
        if b.x > POLE_X + 1.5 {
            self.round_again = true;
        } else if b.x < POLE_X - 24.0 && b.h > INVERSION {
            self.round_again = false;
        }
        let target = if self.round_again {
            INVERSION + 16.0
        } else {
            POLE_TOP - RIM + self.aim
        };
        let mut ahead = b;
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..40 {
            ahead.step(0.2, 0.0, 0.0, wind(ahead.h, on[0], 0.0), on[1]);
            if i >= 5 {
                low = low.min(ahead.h);
                high = high.max(ahead.h);
            }
        }
        if low < target - 0.3 {
            (1.0, 0.0)
        } else if high > target + 8.0 && low > target + 3.0 {
            (0.0, 0.8)
        } else {
            (0.0, 0.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_turns_with_height() {
        assert!(wind(20.0, true, 0.0) > 2.0);
        assert!(wind(120.0, true, 0.0) < -2.0);
        assert!(wind(120.0, false, 0.0) > 2.0);
    }

    #[test]
    fn a_burn_lifts_only_after_a_while() {
        let mut b = Balloon::at([0.0, 20.0]);
        b.heat = 0.0;
        b.lift = 0.0;
        b.vh = 0.0;
        for _ in 0..30 {
            b.step(0.033, 1.0, 0.0, 0.0, true);
        }
        let early = b.vh;
        for _ in 0..120 {
            b.step(0.033, 1.0, 0.0, 0.0, true);
        }
        assert!(early < 0.6, "it climbs at once: {early}");
        assert!(b.vh > 2.0, "it never climbs: {}", b.vh);
    }

    #[test]
    fn left_alone_it_flies_a_morning_and_ends() {
        let mut r = Round::new(0.5);
        let mut ev = Vec::new();
        for _ in 0..(70.0 / 0.033) as usize {
            let (b, v) = r.autopilot(&[true, true]);
            r.step(0.033, b, v, &[true, true], &mut ev);
        }
        assert!(r.end.is_some());
        assert!(r.best.is_finite(), "it never reached the pole");
        assert!(r.trail.iter().all(|p| p[0].is_finite() && p[1].is_finite()));
    }
}
