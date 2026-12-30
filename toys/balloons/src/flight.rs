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
pub const POLE_TOP: f64 = 24.0;
/// The key hangs on a cord from an arm off the pole's top, to the north (m; drawn large, so that it can
/// be seen from here): the arm's length, the cord's, the key's, and so where its middle is.
pub const ARM: f64 = 3.2;
pub const CORD: f64 = 1.2;
pub const KEY_LEN: f64 = 8.0;
pub const KEY_X: f64 = POLE_X - ARM;
pub const KEY_H: f64 = POLE_TOP - CORD - KEY_LEN * 0.5;
/// The top of the cold layer (the inversion), drawn.
pub const INVERSION: f64 = 36.0;
/// The drainage wind toward the south under it, and the wind toward the north above it (m/s, drawn).
pub const LOW_WIND: f64 = 3.5;
pub const HIGH_WIND: f64 = 3.8;
/// A round: the sun clears the crest at `SUNUP`, and by `ROUND` the box is gone.
pub const SUNUP: f64 = 46.0;
pub const ROUND: f64 = 56.0;
/// The basket's rim above its floor, and how far a hand reaches from it for the key.
pub const RIM: f64 = 1.1;
pub const REACH: f64 = 3.0;
/// Where each morning's flight starts: north of the pole, just off the field on its tether, the crew
/// holding it; let go, it drifts south toward the pole in the cold air, and left alone it cools and sets
/// down in the grass short of the pole.
pub const START: [f64; 2] = [-25.0, 5.0];
/// A pass farther than this from the key (m) came nowhere near it: it leaves no cross.
pub const NEAR: f64 = 16.0;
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
            vx: 0.0,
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
    /// Crossed the inversion into the other wind: up (true) or down.
    Layer(bool),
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
    /// Where in the trail that was.
    pub best_i: usize,
    pub end: Option<(f64, End)>,
    /// The round's own aim when it flies itself (m above the key: a little off, so it sometimes misses).
    pub aim: f64,
    trail_acc: f64,
    near: bool,
    round_again: bool,
    grounded: f64,
}

pub const TRAIL_EVERY: f64 = 0.2;
/// The forecast's points and their spacing (s): six seconds ahead.
pub const FORECAST: usize = 20;
pub const FORECAST_EVERY: f64 = 0.3;
pub const TRAIL_MAX: usize = 400;

impl Round {
    pub fn new(aim: f64) -> Round {
        Round {
            t: 0.0,
            b: Balloon::at(START),
            owner: None,
            trail: Vec::with_capacity(TRAIL_MAX),
            best: f64::INFINITY,
            best_at: [KEY_X, KEY_H],
            best_i: 0,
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
            // after the end the balloon drifts on, cooling, while the next morning waits; with the key
            // the pilot gives the crowd three long blasts of the burner and climbs away
            let w = wind(self.b.h, on[0], 1.0);
            let was = self.b.h;
            let since = self.end.map_or(0.0, |e| self.t - e.0);
            let won = self.end.is_some_and(|e| e.1 == End::Grabbed);
            let blast = won && since < 3.0 && (since / 1.0).fract() < 0.6;
            self.b
                .step(dt, if blast { 1.0 } else { 0.0 }, 0.0, w, on[1]);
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

    /// The pole: a hand over the rim takes the key; a pass is measured from the rim to the key's middle;
    /// a basket under the pole's top as it goes by brushes it.
    fn judge(&mut self, was: &Balloon, out: &mut Vec<Event>) {
        let b = &self.b;
        let gap = b.h + RIM - KEY_H;
        let near = (b.x - KEY_X).abs() < 1.0;
        let crossed = (was.x - KEY_X) * (b.x - KEY_X) <= 0.0;
        if near || crossed {
            if gap.abs() < REACH {
                self.best = 0.0;
                self.best_at = [KEY_X, KEY_H];
                self.best_i = self.trail.len();
                self.end = Some((self.t, End::Grabbed));
                out.push(Event::Grab);
                return;
            }
            if gap.abs() < self.best {
                self.best = gap.abs();
                self.best_at = [KEY_X, b.h + RIM];
                self.best_i = self.trail.len();
            }
            if !self.near {
                out.push(Event::Pass(gap.abs()));
            }
        }
        self.near = near || crossed;
        let at_pole = (was.x - POLE_X) * (b.x - POLE_X) <= 0.0;
        if at_pole && b.h + RIM < POLE_TOP {
            out.push(Event::Brush);
        }
        if (was.h - INVERSION) * (b.h - INVERSION) < 0.0 {
            out.push(Event::Layer(b.h > was.h));
        }
    }

    /// Where the balloon will be over the next seconds if the burner and the vent stay as they are now,
    /// as a pilot reads it: a point every `FORECAST_EVERY` seconds into `out` (x, h).
    pub fn forecast(&self, burn: f64, vent: f64, on: &[bool; 2], out: &mut [[f32; 2]; FORECAST]) {
        let mut b = self.b;
        let broken = self.broken();
        let sub = 3;
        for q in out.iter_mut() {
            for _ in 0..sub {
                b.step(
                    FORECAST_EVERY / sub as f64,
                    burn,
                    vent,
                    wind(b.h, on[0], broken),
                    on[1],
                );
            }
            *q = [b.x as f32, b.h as f32];
        }
    }

    /// The toy flying itself: as a pilot would, it reads where it will be in a few seconds, not where it
    /// is. Coming south toward the pole it tries a short burn, letting it ride and a short vent, each flown
    /// ahead to the pole, and takes the one that brings the rim nearest the key (a little off by its own
    /// `aim`, so it sometimes misses); once past, up into the north wind and round again.
    pub fn autopilot(&mut self, on: &[bool; 2]) -> (f64, f64) {
        let b = self.b;
        if b.x > KEY_X + 1.5 {
            self.round_again = true;
        } else if b.x < KEY_X - 24.0 && b.h > INVERSION {
            self.round_again = false;
        }
        if !self.round_again {
            let want = KEY_H - RIM + self.aim;
            let tries = [
                (1.0, 0.0, 1),
                (1.0, 0.0, 2),
                (1.0, 0.0, 3),
                (1.0, 0.0, 5),
                (1.0, 0.0, 8),
                (0.0, 0.0, 0),
                (0.0, 0.8, 1),
                (0.0, 0.8, 3),
            ];
            let best = tries
                .iter()
                .filter_map(|&c| arrive(b, c, on).map(|h| (c, (h - want).abs())))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((c, _)) = best {
                return (c.0, c.1);
            }
        }
        let target = if self.round_again {
            INVERSION + 16.0
        } else {
            KEY_H - RIM + self.aim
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

/// Where a balloon flown with `c` (burner, vent) for `c.2` half seconds and then left to ride will be
/// when it reaches the key going south (its height), if it does within fifteen seconds.
fn arrive(mut b: Balloon, c: (f64, f64, usize), on: &[bool; 2]) -> Option<f64> {
    if b.x >= KEY_X {
        return None;
    }
    let hold = c.2 * 5 / 2;
    for i in 0..75 {
        let (burn, vent) = if i < hold { (c.0, c.1) } else { (0.0, 0.0) };
        let x = b.x;
        b.step(0.2, burn, vent, wind(b.h, on[0], 0.0), on[1]);
        if x < KEY_X && b.x >= KEY_X {
            return Some(b.h);
        }
        if b.h <= 0.0 && i >= hold {
            return Some(0.0);
        }
    }
    None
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
    fn a_flight_left_alone_sets_down_short_of_the_pole_and_scores_nothing() {
        let mut r = Round::new(0.0);
        let mut ev = Vec::new();
        while r.flying() {
            r.step(1.0 / 30.0, 0.0, 0.0, &[true, true], &mut ev);
        }
        assert_eq!(r.end.map(|e| e.1), Some(End::Landed), "{:?}", r.b);
        assert!(r.b.x < KEY_X && !r.best.is_finite(), "{:?} {}", r.b, r.best);
        assert!(r.t < 20.0, "an untouched morning drags on: {}", r.t);
    }

    #[test]
    fn a_pilot_who_reads_ahead_takes_the_key_early() {
        let mut r = Round::new(0.0);
        let mut ev = Vec::new();
        while r.flying() {
            let (b, v) = r.autopilot(&[true, true]);
            r.step(1.0 / 30.0, b, v, &[true, true], &mut ev);
        }
        let end = r.end.unwrap();
        assert_eq!(end.1, End::Grabbed, "{:?} best {}", r.b, r.best);
        assert!(end.0 < 25.0, "{}", end.0);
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

/// A search for a film's rounds (`cargo test --release -p balloons plan_ -- --ignored --nocapture`): the
/// burns and vents (start, length, +1 burn or -1 vent: seconds from the morning's start) whose flight takes
/// the key, printed as a plan's times: one that loops (climbs into the north wind, comes back down into the
/// south one and takes it) and one that takes it on the first pass.
#[cfg(test)]
mod search {
    use super::*;

    /// The morning flown by the schedule `s`; `opening`: as the toy opens, its burner already alight.
    fn fly(s: &[(f64, f64, f64)], opening: bool) -> (Option<f64>, f64, f64) {
        let mut r = Round::new(3.0);
        if opening {
            r.b.heat = 0.05;
            r.b.burn = 1.0;
        }
        let mut ev = Vec::new();
        let (mut top, mut west) = (0.0f64, f64::INFINITY);
        let dt = 1.0 / 24.0;
        while r.flying() && r.t < ROUND {
            let t = r.t;
            // (as the toy opens it flies itself until the first touch)
            let mut c = if opening && t < s[0].0 {
                r.autopilot(&[true, true])
            } else {
                (0.0, 0.0)
            };
            for &(a, d, k) in s {
                if t >= a && t < a + d {
                    c = if k > 0.0 { (1.0, 0.0) } else { (0.0, 1.0) };
                }
            }
            r.step(dt, c.0, c.1, &[true, true], &mut ev);
            top = top.max(r.b.h);
            if top > INVERSION + 8.0 {
                west = west.min(r.b.x);
            }
        }
        let grab = r.end.filter(|e| e.1 == End::Grabbed).map(|e| e.0);
        (grab, top, west)
    }

    #[test]
    #[ignore]
    fn plan_a_loop() {
        let mut n = 0;
        for da in [4.0, 5.0, 6.0, 7.0, 8.0] {
            for b in [8.0, 10.0, 12.0, 14.0, 16.0, 18.0] {
                for db in [1.0, 2.0, 3.0] {
                    for c in [16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 30.0] {
                        for dc in [1.0, 2.0, 3.0] {
                            let s = [(0.5, da, 1.0), (b, db, -1.0), (c, dc, 1.0)];
                            let (g, top, west) = fly(&s, true);
                            if let Some(g) = g {
                                if top > 50.0 && west < -8.0 && n < 60 {
                                    n += 1;
                                    println!("loop {s:?} grab {g:.1} top {top:.0} west {west:.0}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn plan_a_first_pass() {
        type Burns = [(f64, f64, f64); 2];
        let mut best: Vec<(f64, Burns)> = Vec::new();
        for da in [1.0, 2.0, 3.0, 4.0, 5.0] {
            for b in [4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0] {
                for db in [0.5, 1.0, 1.5, 2.0, 3.0] {
                    let s = [(0.0, da, 1.0), (b, db, 1.0)];
                    if let (Some(g), _, _) = fly(&s, false) {
                        best.push((g, s));
                    }
                }
            }
        }
        for a in [0.0, 2.0, 4.0, 6.0] {
            let row: String = (1..=20)
                .map(|k| {
                    let s = [(a, k as f64 * 0.25, 1.0)];
                    if fly(&s, false).0.is_some() {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect();
            println!("one burn from {a}: {row}");
        }
        let mut r = Round::new(0.0);
        let mut ev = Vec::new();
        while r.flying() {
            r.step(1.0 / 24.0, 0.0, 0.0, &[true, true], &mut ev);
        }
        println!("untouched: {:?} at x {:.1}", r.end, r.b.x);
        best.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (g, s) in best.iter().take(20) {
            println!("pass {s:?} grab {g:.1}");
        }
    }
}
