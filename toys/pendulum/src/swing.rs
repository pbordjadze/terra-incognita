//! Foucault's pendulum and the ring of pegs, as the game plays them (no drawing here).
//!
//! The bob swings in a plane that keeps its direction in space; the floor turns under it with the Earth
//! (`EARTH`), with the phone when it is turned, and with a finger dragged round the ring. Everything is kept
//! in the floor's own frame: the plane's angle `alpha` there turns back as the floor turns forward. A standing
//! peg the bob touches is knocked over in the way the bob was going. A ring knocked down is a round: if
//! someone was playing it, its time and its swings are kept as a mark (up to four, one colour each), and the
//! ring stands again a little later.
//!
//! The pegs stand just beyond the swing's reach, so the bob only touches one at the very end of a swing,
//! where it slows: a peg falls only if the plane is on it as the bob arrives. Each end the bob reaches is a
//! pass: a hit, or a miss (the bob goes between two pegs, or over a fallen one, and its stylus cuts the sand
//! there). Spinning the floor flat out misses again and again; the best round puts a standing peg under each
//! end of the swing in turn, and a round's score is its misses. A round no one turns for a while is let go:
//! the Earth alone clears a ring, but it leaves no mark.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The wire in the Panthéon (m) and the real period it gives, 2π√(L/g) (s).
pub const WIRE: f32 = 67.0;
pub const REAL_PERIOD: f32 = 16.4;
/// The toy's swing: a period five and a half times shorter than the real one, so a round fits in under a
/// minute.
pub const PERIOD: f64 = 2.6;
/// How far the bob swings from the middle (m): Foucault's was about 6 m.
pub const AMP: f32 = 6.0;
/// The ring of pegs: how many, and how far out they stand (m), just beyond the bob's middle at the end of
/// its swing, so the bob's edge reaches a peg only when the plane lies within about 4° of it.
pub const PEGS: usize = 20;
pub const RING: f32 = 6.3;
/// The bob's radius and a peg's (m): the bob knocks a peg when they touch.
pub const BOB: f32 = 0.45;
pub const PEG_R: f32 = 0.22;
pub const PEG_H: f32 = 0.8;
/// Paris's latitude, and the Earth's turn under a pendulum there: 15° an hour times sin(latitude), 11.3°.
pub const LATITUDE: f32 = 48.85;
pub const REAL_DEG_PER_HOUR: f32 = 11.3;
/// The toy's Earth: the floor turns 2° a second, so an hour of the Panthéon's passes in about six seconds.
pub const EARTH: f32 = 2.0 * PI / 180.0;
/// How long a cleared ring lies before it stands again (s), and how long the pegs take to rise.
pub const LIE: f64 = 2.6;
pub const RISE: f32 = 0.7;
/// How far each peg stands off its even place (degrees).
const JITTER: [f32; 7] = [0.0, 1.6, -1.1, 2.3, -2.0, 0.7, -1.7];
/// The most marks kept: one for each of four players.
pub const MARKS: usize = 4;
/// A round's tally is full at this many misses: the round is over, the pegs still standing go down with
/// it, and its plate is kept as it is.
pub const MOST_MISSES: usize = 20;
/// A player's round no one has turned the floor in for this long (s) is let go (no mark): what the Earth
/// clears alone is nobody's.
pub const IDLE: f64 = 8.0;
/// The most passes a round keeps (more than any round takes: the Earth alone takes about 64).
const MOST_PASSES: usize = 192;
/// How far in from the end of its swing the bob is out of every peg's reach (a share of `AMP`): past it on
/// the way back, a pass is a hit or a miss.
const CLEAR: f32 = (RING - BOB - PEG_R - 0.02) / AMP;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 2] = ["The Earth turns", "The swing keeps its plane"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peg {
    /// Where it stands on the floor (radians, the floor's frame).
    pub psi: f32,
    /// How far it has toppled (0 upright, π/2 lying) and how fast.
    pub fall: f32,
    pub spin: f32,
    /// Which way it falls (radians, the floor's frame).
    pub dir: f32,
    /// Knocked this round.
    pub hit: bool,
    /// Landed (the sound has had its thud).
    pub landed: bool,
    /// When it was knocked (swing time): the sand it throws up.
    pub at: f64,
    /// When the bob last went by it, missing (it shivers).
    pub shook: f64,
}

/// One end of a swing reached: the plane's angle there (the floor's frame), whether a peg fell, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pass {
    pub a: f32,
    pub hit: bool,
    pub at: f64,
}

/// A round's result: how long the player took, its passes, and the player's colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub seconds: f32,
    pub passes: Vec<Pass>,
    pub colour: usize,
}

impl Mark {
    /// The round's score: the passes that missed (fewer is better).
    pub fn misses(&self) -> usize {
        misses(&self.passes)
    }
}

pub fn misses(passes: &[Pass]) -> usize {
    passes.iter().filter(|p| !p.hit).count()
}

/// What happened in a step, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A peg knocked (which, how hard 0..1).
    Knock(usize, f32),
    /// A peg landing on the floor.
    Land(usize, f32),
    /// The bob went between pegs (the plane's angle at that end, the floor's frame).
    Miss(f32),
    /// The ring is down (true: by a player, whose mark it leaves).
    Cleared(bool),
    /// The ring stands again.
    Stood,
    /// A player's round began.
    Began,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Playing,
    /// Cleared at this time; it stands again `LIE` later.
    Lying(f64),
}

pub struct Swing {
    /// The swing's time (s): the bob is at `AMP cos(ω t)` along the plane.
    pub t: f64,
    /// The plane's angle in the floor's frame (radians).
    pub alpha: f32,
    /// How far the finger has turned the floor (radians): the picture turns with it.
    pub touch: f32,
    pub pegs: Vec<Peg>,
    pub on: [bool; 2],
    pub phase: Phase,
    /// When the player's round began (None: the Earth alone is playing).
    pub started: Option<f64>,
    /// This round's passes (the stylus's trace).
    pub trace: Vec<Pass>,
    /// A peg fell in the pass now under way.
    hit_pass: bool,
    /// When the player last turned the floor (swing time).
    pub played: f64,
    pub marks: Vec<Mark>,
    /// The colour of the next player.
    pub colour: usize,
    /// A mark just made, still lifting from the floor (its index in `marks` and when).
    pub lifted: Option<(usize, f64)>,
    pub events: Vec<Event>,
    /// When the pegs began to rise.
    pub risen: f64,
    /// When the last peg went down (swing time), and when the round last heard of one (its start, or a peg).
    pub struck: f64,
    pub last_knock: f64,
}

pub fn omega() -> f64 {
    TAU as f64 / PERIOD
}

/// An angle brought into -π..π.
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

impl Swing {
    /// The opening: the bob just back from the end of its swing, the peg it struck already toppling.
    pub fn new() -> Swing {
        let alpha = 1.95;
        let mut s = Swing {
            t: 0.05 * PERIOD,
            alpha,
            touch: 0.0,
            pegs: Vec::with_capacity(PEGS),
            on: [true, true],
            phase: Phase::Playing,
            started: None,
            trace: Vec::with_capacity(MOST_PASSES),
            hit_pass: true,
            played: -100.0,
            marks: Vec::with_capacity(MARKS),
            colour: 0,
            lifted: None,
            events: Vec::with_capacity(32),
            risen: -10.0,
            struck: -10.0,
            last_knock: 0.0,
        };
        s.stand(alpha + 0.01);
        s.pegs[0].hit = true;
        s.pegs[0].fall = 0.32;
        s.pegs[0].spin = 2.4;
        s.pegs[0].dir = alpha;
        s.pegs[0].at = s.t - 0.2;
        s
    }

    /// The ring set up afresh, its first peg at `first` (the floor's frame).
    fn stand(&mut self, first: f32) {
        self.pegs.clear();
        for k in 0..PEGS {
            self.pegs.push(Peg {
                // set out by hand: a degree or two off even
                psi: wrap(
                    first + k as f32 * TAU / PEGS as f32 + JITTER[k % JITTER.len()].to_radians(),
                ),
                fall: 0.0,
                spin: 0.0,
                dir: 0.0,
                hit: false,
                landed: false,
                at: -10.0,
                shook: -10.0,
            });
        }
    }

    /// The bob's place on the floor's frame at swing time `t` (m).
    pub fn bob(&self, t: f64, alpha: f32) -> [f32; 2] {
        let x = AMP * (omega() * t).cos() as f32;
        [x * alpha.cos(), x * alpha.sin()]
    }

    /// The ring stands again (the rising pegs take `RISE`), its first peg just ahead of the swing.
    fn reset(&mut self, now: f64) {
        // the Earth turns the plane back across the floor: the next peg it meets is a little behind it
        let first = self.alpha - 0.07;
        let old: Vec<f32> = self.pegs.iter().map(|p| p.fall).collect();
        self.stand(first);
        for (p, f) in self.pegs.iter_mut().zip(old) {
            p.fall = -f.max(0.0001); // negative: rising, by the share left
        }
        self.risen = now;
        // the mark has long since lifted into its place
        self.lifted = None;
        self.phase = Phase::Playing;
        self.started = None;
        self.trace.clear();
        self.events.push(Event::Stood);
    }

    /// Someone moved the phone or touched: their round begins now (a ring the Earth has begun stands again).
    pub fn begin(&mut self, now: f64) {
        if self.phase != Phase::Playing || self.started.is_some() {
            return;
        }
        if self.pegs.iter().any(|p| p.hit) {
            self.reset(now);
        }
        self.started = Some(now);
        self.last_knock = now;
        self.played = now;
        self.trace.clear();
        self.events.push(Event::Began);
    }

    /// The player turned the floor just now: their round is still theirs.
    pub fn play(&mut self) {
        self.played = self.t;
    }

    /// The colour the bob's light has now: the player's while a round is theirs.
    pub fn playing(&self) -> Option<usize> {
        // (once the ring is down the colour has moved on to the next player, whose round it isn't yet)
        match self.phase {
            Phase::Playing => self.started.map(|_| self.colour),
            Phase::Lying(_) => self
                .lifted
                .and_then(|(i, _)| self.marks.get(i))
                .map(|m| m.colour),
        }
    }

    /// Steps the swing on by `dt` seconds while the floor turns by `turn` radians (phone and finger, beyond
    /// the Earth), the finger's share `by_touch` of it.
    pub fn step(&mut self, dt: f64, turn: f32, by_touch: f32) {
        let dt = dt.clamp(0.0, 0.1);
        let n = ((dt / 0.004).ceil() as usize).clamp(1, 32);
        let h = dt / n as f64;
        let earth = if self.on[0] { EARTH * h as f32 } else { 0.0 };
        let floor = turn / n as f32;
        self.touch = wrap(self.touch + by_touch);
        for _ in 0..n {
            let before = (omega() * self.t).cos();
            self.t += h;
            if self.on[1] {
                // the plane keeps its direction: across the floor it turns back as the floor turns on
                self.alpha = wrap(self.alpha - earth - floor);
            }
            let now = (omega() * self.t).cos();
            self.knock();
            if before.abs() as f32 >= CLEAR && (now.abs() as f32) < CLEAR {
                // back out of every peg's reach: that end was a hit or a miss
                let end = if before > 0.0 {
                    self.alpha
                } else {
                    wrap(self.alpha + PI)
                };
                self.pass(end);
            }
        }
        self.topple(dt as f32);
        self.round();
    }

    fn knock(&mut self) {
        let b = self.bob(self.t, self.alpha);
        let v = -(omega() * self.t).sin() as f32; // which way along the plane the bob goes
        let reach = BOB + PEG_R;
        for (i, p) in self.pegs.iter_mut().enumerate() {
            if p.hit || p.fall != 0.0 {
                continue;
            }
            let q = [RING * p.psi.cos(), RING * p.psi.sin()];
            let d = ((b[0] - q[0]).powi(2) + (b[1] - q[1]).powi(2)).sqrt();
            if d < reach {
                p.hit = true;
                p.dir = if v >= 0.0 {
                    self.alpha
                } else {
                    self.alpha + PI
                };
                let speed = v.abs().clamp(0.15, 1.0);
                p.spin = 1.2 + 2.2 * speed;
                p.fall = 0.001;
                p.at = self.t;
                self.last_knock = self.t;
                self.struck = self.t;
                self.hit_pass = true;
                self.events.push(Event::Knock(i, speed));
            }
        }
    }

    /// One end of a swing is behind the bob: kept in the round's trace, and a miss heard and seen.
    fn pass(&mut self, end: f32) {
        let hit = std::mem::take(&mut self.hit_pass);
        if self.phase != Phase::Playing || !self.pegs.iter().any(|p| !p.hit) {
            return;
        }
        if self.trace.len() < MOST_PASSES {
            self.trace.push(Pass {
                a: end,
                hit,
                at: self.t,
            });
        }
        if !hit {
            // the two standing pegs it went between shiver in its wind
            for p in self.pegs.iter_mut() {
                if !p.hit && wrap(p.psi - end).abs() < 0.36 {
                    p.shook = self.t;
                }
            }
            self.events.push(Event::Miss(end));
        }
    }

    fn topple(&mut self, dt: f32) {
        for (i, p) in self.pegs.iter_mut().enumerate() {
            if p.fall < 0.0 {
                // rising again: the whole way in `RISE`
                p.fall = (p.fall + dt / RISE * FRAC_PI_2).min(0.0);
                continue;
            }
            if !p.hit {
                continue;
            }
            // a peg tipped past upright falls on its own weight, faster as it goes
            p.spin += 14.0 * p.fall.sin().max(0.05) * dt;
            p.fall += p.spin * dt;
            if p.fall >= FRAC_PI_2 {
                p.fall = FRAC_PI_2;
                if p.spin > 0.8 {
                    if !p.landed {
                        self.events.push(Event::Land(i, (p.spin / 6.0).min(1.0)));
                    }
                    p.landed = true;
                    p.spin *= -0.22; // a small bounce
                } else {
                    p.spin = 0.0;
                }
            }
        }
    }

    fn round(&mut self) {
        match self.phase {
            Phase::Playing => {
                if self.started.is_some_and(|_| self.t - self.played > IDLE) {
                    // no one turning for a while: the round is let go, the Earth plays on alone
                    self.started = None;
                }
                if self.started.is_some() && misses(&self.trace) >= MOST_MISSES {
                    // the tally is full: the round is over, and the pegs still standing fall outward
                    for p in self.pegs.iter_mut().filter(|p| !p.hit) {
                        p.hit = true;
                        p.dir = p.psi;
                        p.spin = 1.2;
                        p.fall = 0.001;
                        p.at = self.t;
                    }
                }
                if self.pegs.iter().all(|p| p.hit) {
                    self.phase = Phase::Lying(self.t);
                    self.events.push(Event::Cleared(self.started.is_some()));
                    if let Some(s) = self.started {
                        // each colour keeps one plate: a player's new round takes the place of their last
                        let mark = Mark {
                            seconds: (self.t - s) as f32,
                            passes: self.trace.clone(),
                            colour: self.colour,
                        };
                        let at = match self.marks.iter().position(|m| m.colour == self.colour) {
                            Some(i) => {
                                self.marks[i] = mark;
                                i
                            }
                            None => {
                                self.marks.push(mark);
                                self.marks.len() - 1
                            }
                        };
                        self.lifted = Some((at, self.t));
                        self.colour = (self.colour + 1) % MARKS;
                    }
                }
            }
            Phase::Lying(at) => {
                if self.t - at > LIE {
                    self.reset(self.t);
                }
            }
        }
    }

    /// The marks and the next colour, as text (`Toy::save`).
    pub fn save(&self) -> String {
        let mut s = format!("{}", self.colour);
        for m in &self.marks {
            s.push_str(&format!(";{} {:.2}", m.colour, m.seconds));
            for p in &m.passes {
                let k = if p.hit { 'h' } else { 'm' };
                s.push_str(&format!(" {k}{:.3}", p.a));
            }
        }
        s
    }

    /// Back from `save`'s text; anything that doesn't read is left out.
    pub fn restore(&mut self, saved: &str) {
        let mut parts = saved.split(';');
        let Some(c) = parts.next().and_then(|c| c.trim().parse::<usize>().ok()) else {
            return;
        };
        let mut marks = Vec::new();
        let num = |x: &str| x.parse::<f32>().ok().filter(|x| x.is_finite());
        for p in parts.take(MARKS) {
            let mut w = p.split_whitespace();
            let (Some(c), Some(secs)) = (w.next().and_then(num), w.next().and_then(num)) else {
                continue;
            };
            if !(0.0..MARKS as f32).contains(&c)
                || marks.iter().any(|m: &Mark| m.colour == c as usize)
            {
                continue;
            }
            // each pass: h (a hit) or m (a miss) and its angle; anything else is left out
            let passes = w
                .filter_map(|x| {
                    let hit = x.starts_with('h');
                    let a = num(x.strip_prefix(['h', 'm'])?)?;
                    Some(Pass {
                        a: wrap(a),
                        hit,
                        at: 0.0,
                    })
                })
                .take(MOST_PASSES)
                .collect();
            marks.push(Mark {
                colour: c as usize,
                seconds: secs.clamp(0.0, 3600.0),
                passes,
            });
        }
        self.marks = marks;
        self.colour = c % MARKS;
        self.lifted = None;
    }
}

impl Default for Swing {
    fn default() -> Swing {
        Swing::new()
    }
}

/// A player who aims: each half-swing the floor is turned to bring the nearest standing peg under the end
/// the bob is going to, no faster than `most` radians a second (for the tests and the tuning table).
pub fn aim(s: &Swing, dt: f32, most: f32) -> f32 {
    let going_out = -(omega() * s.t).sin() >= 0.0;
    let end = if going_out { s.alpha } else { s.alpha + PI };
    let Some(e) = s
        .pegs
        .iter()
        .filter(|p| !p.hit)
        .map(|p| wrap(end - p.psi))
        .min_by(|a, b| a.abs().total_cmp(&b.abs()))
    else {
        return 0.0;
    };
    let earth = if s.on[0] { EARTH * dt } else { 0.0 };
    (e - earth).clamp(-most * dt, most * dt)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Swing, secs: f64, turn_per_s: f32) {
        let dt = 1.0 / 60.0;
        for _ in 0..(secs / dt) as usize {
            s.step(dt, turn_per_s * dt as f32, 0.0);
        }
    }

    fn clear(s: &mut Swing, most: f64, mut turn: impl FnMut(&Swing, f32) -> f32) -> f64 {
        let dt = 1.0 / 60.0;
        let mut secs = 0.0;
        while s.marks.is_empty() && secs < most {
            let t = turn(s, dt as f32);
            // a player at it all the while
            s.play();
            s.step(dt, t, 0.0);
            secs += dt;
        }
        secs
    }

    #[test]
    fn a_round_begun_and_left_alone_is_let_go_unmarked() {
        let mut s = Swing::new();
        s.begin(s.t);
        run(&mut s, 120.0, 0.0);
        assert!(s.risen > 0.0, "the Earth cleared it and it stood again");
        assert!(s.marks.is_empty(), "nobody's round: no mark");
    }

    #[test]
    fn a_full_tally_ends_the_round_with_its_mark() {
        let mut s = Swing::new();
        s.begin(s.t);
        // turned against the Earth, the plane stays over the same two places: miss after miss
        let secs = clear(&mut s, 120.0, |_, dt| -EARTH * dt);
        assert_eq!(s.marks.len(), 1, "{secs}");
        assert_eq!(s.marks[0].misses(), MOST_MISSES);
        assert!(secs < 60.0, "{secs}");
    }

    #[test]
    fn every_pass_is_a_hit_or_a_miss() {
        let mut s = Swing::new();
        s.begin(s.t);
        clear(&mut s, 120.0, |s, dt| aim(s, dt, 2.0));
        let m = &s.marks[0];
        assert_eq!(
            m.passes.iter().filter(|p| p.hit).count() + m.misses(),
            m.passes.len()
        );
        assert!(m.passes.iter().filter(|p| p.hit).count() <= PEGS);
    }

    #[test]
    fn the_earth_alone_clears_the_ring_in_a_minute_and_a_half() {
        let mut s = Swing::new();
        run(&mut s, 110.0, 0.0);
        assert!(s.risen > 0.0, "the ring stood again");
        assert!(s.marks.is_empty(), "the Earth alone leaves no mark");
    }

    #[test]
    fn aiming_beats_spinning_and_leaves_a_mark() {
        let mut s = Swing::new();
        s.begin(s.t);
        let aimed = clear(&mut s, 120.0, |s, dt| aim(s, dt, 2.0));
        assert_eq!(s.marks.len(), 1);
        assert_eq!(s.colour, 1);
        assert!(aimed < 40.0, "{aimed}");
        let mut u = Swing::new();
        u.begin(u.t);
        let spun = clear(&mut u, 120.0, |_, dt| 90f32.to_radians() * dt);
        assert!(spun > aimed * 1.3, "spun {spun} aimed {aimed}");
        let (a, b) = (s.marks[0].misses(), u.marks[0].misses());
        assert!(b > a + 8, "misses: spun {b} aimed {a}");
    }

    #[test]
    fn a_held_plane_knocks_nothing_and_the_round_lets_go() {
        let mut s = Swing::new();
        s.on[1] = false;
        s.begin(s.t);
        run(&mut s, 30.0, 0.0);
        assert!(s.pegs.iter().filter(|p| p.hit).count() <= 3);
        assert!(s.started.is_none(), "the round was let go");
    }

    #[test]
    fn restore_survives_garbage() {
        let mut s = Swing::new();
        s.restore("x;;;");
        s.restore("2;9 1 h2;1 nan inf;3 12.5 h0.1 m0.2 x0.3 hnan");
        assert_eq!(s.marks.len(), 1);
        assert_eq!(s.marks[0].passes.len(), 2);
        assert_eq!(s.marks[0].misses(), 1);
        assert_eq!(s.colour, 2);
        let t = s.save();
        let mut u = Swing::new();
        u.restore(&t);
        assert_eq!(u.marks.len(), 1);
    }
}

#[cfg(test)]
mod tune {
    use super::*;

    /// How long a steady turn (with the Earth) takes to clear the ring, by its speed, and an aiming player:
    /// prints the table. `cargo test --release -p pendulum --lib tune -- --nocapture`
    #[test]
    fn clear_times_by_turn() {
        let dt = 1.0 / 60.0;
        let mut worst: f32 = 0.0;
        for k in 0..=80 {
            let deg = -20.0 + k as f32 * 0.75;
            let mut s = Swing::new();
            s.begin(s.t);
            let mut secs = 0.0;
            while s.marks.is_empty() && s.started.is_some() && secs < 200.0 {
                s.play();
                s.step(dt, deg.to_radians() * dt as f32, 0.0);
                secs += dt;
            }
            let left = s.pegs.iter().filter(|p| !p.hit).count();
            worst = worst.max(secs as f32);
            println!(
                "{deg:>6.2}°/s: {secs:6.1} s (left {left}, passes {}, misses {})",
                s.trace.len(),
                misses(&s.trace)
            );
        }
        for most in [0.5f32, 1.0, 2.0, 4.0] {
            let mut s = Swing::new();
            s.begin(s.t);
            let mut secs = 0.0;
            while s.marks.is_empty() && secs < 200.0 {
                let t = aim(&s, dt as f32, most);
                s.play();
                s.step(dt, t, 0.0);
                secs += dt;
            }
            let m = s.marks.first().map_or(0, |m| m.misses());
            println!("aimed ≤{most} rad/s: {secs:6.1} s, {m} misses");
        }
        println!("worst steady: {worst:.1} s");
    }
}
