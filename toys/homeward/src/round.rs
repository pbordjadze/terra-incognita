//! One forager's round on the salt pan, with no pictures: the ant comes out of the nest, wanders out in
//! loops until it comes on a dead insect, waits while the reader points the way home, then runs its own home
//! vector straight back and, where that vector ends, searches in widening loops for the hole (`walk.rs`).
//! The reader's guess is drawn as a pencil line the length of the true way home; where it ends is the
//! reader's mark, kept beside the nest for up to four players.
//!
//! The world is in metres: x east (right on the screen), y south (down), the nest at the origin. Angles are
//! the screen's: 0 east, growing clockwise.

use crate::walk::{self, Rng, Spiral};

/// How fast the ant walks out, runs home and searches, metres a second of the toy's time (the real ant's
/// walk is slower: SOURCES.md).
pub const OUT_SPEED: f64 = 3.6;
pub const RUN_SPEED: f64 = 3.4;
pub const SEARCH_SPEED: f64 = 1.3;
/// The distance a stride covers, metres of the toy's world: each is a step the ant counts.
pub const STRIDE: f64 = 0.5;
/// How long the reader has to point before the ant goes anyway, seconds.
pub const AIM_MOST: f64 = 10.0;
/// The ghost hand, when no one points: this long into the aim it turns, this long it commits. Its guess is
/// a shrug, well off (an untouched round scores nothing), and never kept.
pub const GHOST_TURN: f64 = 0.9;
pub const GHOST_GO: f64 = 2.4;
/// A way pointed during the wander, the finger lifted: the ant takes it this long after the food.
pub const PRESET_GO: f64 = 0.7;
/// How long the round's end rests on the marks before the next ant comes out by itself.
pub const REST: f64 = 6.0;
/// Players told apart by their mark.
pub const PLAYERS: usize = 4;
/// Guesses kept round the nest, the oldest let go first.
pub const KEPT: usize = 12;
/// The rings scratched round the nest after each run, metres: a guess's ring is its score.
pub const RINGS: [f64; 5] = [1.0, 2.0, 4.0, 8.0, 16.0];
/// How long the ant takes down the hole, seconds.
const DOWN: f64 = 1.2;

/// The rules, as switches: the step count (off, the ant misjudges how far it walked, as on stilts or
/// stumps), the sun compass (off, it runs home the wrong way), the search in loops (off, an ant that
/// misses the nest wanders at random).
pub const RULES: [&str; 3] = [
    "Count the steps",
    "Keep the sun's bearing",
    "Search in loops",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Out of the hole.
    Emerge,
    /// Wandering out for food.
    Out,
    /// Biting the dead insect.
    Find,
    /// Waiting while the reader points.
    Aim,
    /// Running the home vector, the pencil drawing beside it.
    Run,
    /// Searching where the vector ran out.
    Search,
    /// Down the hole.
    Home,
    /// The marks shown.
    Rest,
}

/// What a frame did, for the sound and the haptics.
#[derive(Clone, Copy, Debug, Default)]
pub struct Happened {
    pub strides: u32,
    pub found: bool,
    pub committed: bool,
    pub home: bool,
    pub marked: bool,
    pub began: bool,
    /// The guess judged (once the ant is home or has given up): its ring, 0 within the first, and whether
    /// it was as good as the ant's own.
    pub verdict: Option<(usize, bool)>,
    /// The pencil turned this frame by so much (radians).
    pub turned: f64,
    /// The pencil is drawing its line.
    pub drawing: bool,
}

impl Happened {
    /// Two steps' happenings as one frame's.
    pub fn merge(&mut self, o: &Happened) {
        self.strides += o.strides;
        self.found |= o.found;
        self.committed |= o.committed;
        self.home |= o.home;
        self.marked |= o.marked;
        self.began |= o.began;
        self.verdict = self.verdict.or(o.verdict);
        self.turned += o.turned;
        self.drawing |= o.drawing;
    }
}

/// What the reader does to the round this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    /// A lean the ant's wandering follows (world direction, length 0..1).
    pub steer: [f64; 2],
    /// Where the reader points the pencil (an angle), when they do.
    pub aim: Option<f64>,
    /// The reader let go: the pencil's way is chosen.
    pub commit: bool,
    /// A touch, shake or turn at the end: the next ant now.
    pub next: bool,
}

pub struct Ant {
    pub p: [f64; 2],
    pub dir: f64,
    /// Strides walked (the legs' phase).
    pub stride: f64,
    pub carrying: bool,
    /// 0 down the hole .. 1 on the salt.
    pub up: f64,
}

/// A guess kept: where its line ended (the nest at the origin), whose it was, and where that round's ant
/// thought the nest was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub at: [f64; 2],
    pub who: usize,
    pub ant: [f64; 2],
    /// As near as the ant's own (ringed on the board).
    pub good: bool,
}

pub struct Round {
    pub stage: Stage,
    pub age: f64,
    pub ant: Ant,
    pub trace: Vec<[f64; 2]>,
    pub walked: f64,
    pub prey: Option<[f64; 2]>,
    pub pickup: [f64; 2],
    /// Where the ant thinks the nest is (its home vector's end).
    pub est: [f64; 2],
    pub aim: f64,
    /// Whether anyone has pointed this round: the pencil is on the table from then (or the ghost hand's).
    pub touched: bool,
    pub ghost: bool,
    /// How far the pencil's line has been drawn, and how long it will be.
    pub drawn: f64,
    pub home_len: f64,
    pub search: Spiral,
    pub search_path: Vec<[f64; 2]>,
    /// Whose round: 0..PLAYERS.
    pub player: usize,
    /// The guesses so far, the newest at `marked - 1` (a ring of `KEPT`).
    pub marks: [Option<Mark>; KEPT],
    pub marked: usize,
    /// Seconds since this round's guess was judged (the rings scratched, the thread laid), if it has been.
    pub judged: Option<f64>,
    /// This round's verdict: its ring and whether it was as good as the ant.
    pub verdict: (usize, bool),
    /// This round's guess is the nearest on the board: the flag is planted by it.
    pub took_flag: bool,
    /// And took it from another guess (the first on the board has it by default).
    pub beat_flag: bool,
    pub on: [bool; 3],
    pub rounds: u64,
    wander: walk::Wander,
    rng: Rng,
    next_step: f64,
}

impl Round {
    pub fn new(seed: u64) -> Round {
        let mut r = Round {
            stage: Stage::Emerge,
            age: 0.0,
            ant: Ant {
                p: [0.0, 0.0],
                dir: 0.0,
                stride: 0.0,
                carrying: false,
                up: 0.0,
            },
            trace: Vec::with_capacity(512),
            walked: 0.0,
            prey: None,
            pickup: [0.0, 0.0],
            est: [0.0, 0.0],
            aim: 0.0,
            touched: false,
            ghost: false,
            drawn: 0.0,
            home_len: 0.0,
            search: Spiral::default(),
            search_path: Vec::with_capacity(256),
            player: 0,
            marks: [None; KEPT],
            marked: 0,
            judged: None,
            verdict: (0, false),
            took_flag: false,
            beat_flag: false,
            on: [true; 3],
            rounds: 0,
            wander: walk::Wander::default(),
            rng: Rng::new(seed),
            next_step: STRIDE,
        };
        r.begin();
        // the first ant is already climbing out
        r.ant.up = 0.6;
        r
    }

    /// A new ant comes out of the hole.
    pub fn begin(&mut self) {
        self.stage = Stage::Emerge;
        self.age = 0.0;
        let dir = self.rng.range(-std::f64::consts::PI, std::f64::consts::PI);
        self.ant = Ant {
            p: [0.0, 0.0],
            dir,
            stride: 0.0,
            carrying: false,
            up: 0.0,
        };
        self.trace.clear();
        self.trace.push([0.0, 0.0]);
        self.search_path.clear();
        self.walked = 0.0;
        self.prey = None;
        self.touched = false;
        self.ghost = false;
        self.aim = dir;
        self.drawn = 0.0;
        self.home_len = 0.0;
        self.judged = None;
        self.took_flag = false;
        self.beat_flag = false;
        self.next_step = STRIDE;
        self.wander = walk::Wander::new(dir, &mut self.rng);
    }

    /// Runs the round `dt` seconds.
    pub fn step(&mut self, dt: f64, hands: &Hands) -> Happened {
        let mut h = Happened::default();
        let dt = dt.clamp(0.0, 0.1);
        self.age += dt;
        if let Some(j) = self.judged.as_mut() {
            *j += dt;
        }
        match self.stage {
            Stage::Emerge => {
                self.point(hands, &mut h);
                self.emerge(dt);
            }
            Stage::Out => {
                self.point(hands, &mut h);
                self.out(dt, hands, &mut h);
            }
            Stage::Find => {
                self.point(hands, &mut h);
                self.find(dt, &mut h);
            }
            Stage::Aim => self.aiming(hands, &mut h),
            Stage::Run => self.run(dt, &mut h),
            Stage::Search => self.searching(dt, &mut h),
            Stage::Home => self.home(dt, &mut h),
            Stage::Rest => {
                if hands.next || self.age > REST {
                    self.rounds += 1;
                    self.begin();
                    h.began = true;
                }
            }
        }
        h
    }

    fn to(&mut self, s: Stage) {
        self.stage = s;
        self.age = 0.0;
    }

    fn emerge(&mut self, dt: f64) {
        self.ant.up = (self.ant.up + dt / 0.5).min(1.0);
        if self.age > 0.6 {
            self.to(Stage::Out);
        }
    }

    /// Moves the ant `d` metres along its heading, counting strides.
    fn walk(&mut self, d: f64, h: &mut Happened) {
        let (s, c) = self.ant.dir.sin_cos();
        self.ant.p = [self.ant.p[0] + c * d, self.ant.p[1] + s * d];
        self.ant.stride += d / STRIDE;
        self.walked += d;
        while self.walked >= self.next_step {
            self.next_step += STRIDE;
            h.strides += 1;
        }
    }

    fn out(&mut self, dt: f64, hands: &Hands, h: &mut Happened) {
        let far = len(self.ant.p);
        self.ant.dir = self
            .wander
            .turn(self.ant.dir, self.ant.p, hands.steer, dt, &mut self.rng);
        if self.age > 2.0 && far < 5.2 && far > 0.01 && self.prey.is_none() {
            // looped back near home too long: it heads out again, as a forager does
            let away = self.ant.p[1].atan2(self.ant.p[0]);
            self.ant.dir = wrap(self.ant.dir + wrap(away - self.ant.dir) * (dt * 3.0).min(1.0));
        }
        self.walk(OUT_SPEED * dt, h);
        if dist(*self.trace.last().unwrap_or(&[0.0, 0.0]), self.ant.p) > 0.2
            && self.trace.len() < 600
        {
            self.trace.push(self.ant.p);
        }
        // the dead insect lies ahead once it has come far enough (and always, given long enough)
        let ready =
            (self.age > 1.6 && far > 5.0) || (self.age > 2.4 && far > 4.8) || self.age > 4.2;
        if ready && self.prey.is_none() {
            let (s, c) = self.ant.dir.sin_cos();
            self.prey = Some([self.ant.p[0] + c * 0.9, self.ant.p[1] + s * 0.9]);
        }
        if let Some(q) = self.prey {
            // it walks to it
            let want = (q[1] - self.ant.p[1]).atan2(q[0] - self.ant.p[0]);
            // (near it, straight at it: it can't circle round it)
            let k = if dist(q, self.ant.p) < 0.6 {
                1.0
            } else {
                (dt * 6.0).min(1.0)
            };
            self.ant.dir += wrap(want - self.ant.dir) * k;
            if dist(q, self.ant.p) < 0.2 {
                self.pickup = self.ant.p;
                self.ant.carrying = true;
                h.found = true;
                self.to(Stage::Find);
            }
        }
    }

    fn find(&mut self, _dt: f64, h: &mut Happened) {
        let _ = h;
        if self.age > 0.6 {
            if !self.touched {
                self.aim = self.ant.dir;
            }
            self.prey = None;
            self.to(Stage::Aim);
        }
    }

    /// The reader points the pencil, from the moment the ant is out: it is set down on the table then.
    fn point(&mut self, hands: &Hands, h: &mut Happened) {
        if let Some(a) = hands.aim {
            if !self.touched {
                // set down where it is pointed, not swung there
                self.aim = a;
            }
            self.touched = true;
            self.ghost = false;
            let d = wrap(a - self.aim);
            h.turned += d;
            self.aim = wrap(self.aim + d);
        }
    }

    fn aiming(&mut self, hands: &Hands, h: &mut Happened) {
        let want = if hands.aim.is_some() {
            self.point(hands, h);
            None
        } else if !self.touched && self.age > GHOST_TURN {
            // no one is pointing: the ghost hand shrugs, well off the way (it scores nothing)
            self.ghost = true;
            let home = (-self.pickup[1]).atan2(-self.pickup[0]);
            let s = if self.rounds.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let guess = home + s * (0.7 + 0.25 * (self.rounds as f64 * 2.4).sin());
            let k = ((self.age - GHOST_TURN) / 1.6).min(1.0);
            Some(self.aim + wrap(guess - self.aim) * k * 0.25)
        } else {
            None
        };
        if let Some(a) = want {
            let d = wrap(a - self.aim);
            h.turned = d;
            self.aim = wrap(self.aim + d);
        }
        let go = (hands.commit && self.touched)
            || (self.touched && hands.aim.is_none() && self.age > PRESET_GO)
            || (self.ghost && self.age > GHOST_GO)
            || self.age > AIM_MOST;
        if go {
            self.commit(h);
        }
    }

    /// The pencil's way is chosen: the ant reckons its own way home, and both set off.
    fn commit(&mut self, h: &mut Happened) {
        h.committed = true;
        let home = [-self.pickup[0], -self.pickup[1]];
        self.home_len = len(home);
        let true_dir = home[1].atan2(home[0]);
        // the ant's own small errors (SOURCES.md), and what a rule switched off does to them
        let mut a = true_dir + self.rng.gauss() * 0.045;
        let mut l = self.home_len * (1.0 + self.rng.gauss() * 0.04);
        if !self.on[0] {
            let k = if self.rng.unit() < 0.5 { 0.55 } else { 1.5 };
            l = self.home_len * k;
        }
        if !self.on[1] {
            a = true_dir
                + self.rng.range(1.2, 2.6) * if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
        }
        let (s, c) = a.sin_cos();
        self.est = [self.pickup[0] + c * l, self.pickup[1] + s * l];
        self.ant.dir = a;
        self.to(Stage::Run);
    }

    fn run(&mut self, dt: f64, h: &mut Happened) {
        let d = RUN_SPEED * dt;
        if self.drawn < self.home_len {
            self.drawn = (self.drawn + d).min(self.home_len);
            h.drawing = true;
        }
        let left = dist(self.ant.p, self.est);
        self.walk(d.min(left), h);
        if left <= d && self.drawn >= self.home_len {
            self.search = Spiral::new(self.est, self.ant.dir, &mut self.rng);
            self.search_path.push(self.ant.p);
            if !self.ghost {
                self.marks[self.marked % KEPT] = Some(Mark {
                    at: self.line_end(),
                    who: self.player,
                    ant: self.est,
                    good: false,
                });
                self.marked += 1;
            }
            h.marked = true;
            self.to(Stage::Search);
        }
    }

    fn searching(&mut self, dt: f64, h: &mut Happened) {
        let nest_near = len(self.ant.p) < 0.25;
        if nest_near {
            h.home = true;
            self.judge(h);
            self.to(Stage::Home);
            return;
        }
        let looping = self.on[2];
        self.ant.dir = self.search.turn(
            self.ant.p,
            self.ant.dir,
            looping,
            self.age,
            dt,
            &mut self.rng,
        );
        self.walk(SEARCH_SPEED * dt, h);
        if dist(*self.search_path.last().unwrap_or(&self.est), self.ant.p) > 0.15
            && self.search_path.len() < 600
        {
            self.search_path.push(self.ant.p);
        }
        // without its loops the ant may never find it, and far off it takes long: the round ends with it
        // still looking
        if (!looping && self.age > 9.0) || self.age > 12.0 {
            self.judge(h);
            self.end_round();
        }
    }

    fn home(&mut self, dt: f64, h: &mut Happened) {
        let _ = h;
        self.ant.up = (self.ant.up - dt / DOWN).max(0.0);
        self.ant.p = [self.ant.p[0] * 0.9, self.ant.p[1] * 0.9];
        if self.age > DOWN + 0.2 {
            self.end_round();
        }
    }

    /// The guess is judged against the nest and against the ant's own: its ring, and whether it came as
    /// near as the ant's vector did (or within the first ring).
    fn judge(&mut self, h: &mut Happened) {
        let err = len(self.line_end());
        let ring = RINGS.iter().position(|r| err <= *r).unwrap_or(RINGS.len());
        let good = !self.ghost && err <= len(self.est).max(RINGS[0]);
        self.verdict = (ring, good);
        self.judged = Some(0.0);
        if !self.ghost && self.marked > 0 {
            if let Some(m) = self.marks[(self.marked - 1) % KEPT].as_mut() {
                m.good = good;
            }
            // the flag goes to the nearest guess on the board; a new one takes it only by beating it
            self.took_flag = self.best(false) == Some(0);
            self.beat_flag = self.took_flag && self.kept().count() > 1;
        }
        h.verdict = Some(self.verdict);
    }

    /// The nearest guess on the board (how many rounds old it is): the flag stands by it. Ties go to the
    /// older, which got there first. `skip_newest` leaves out this round's, not yet judged.
    pub fn best(&self, skip_newest: bool) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (age, m) in self.kept().skip(skip_newest as usize) {
            let d = len(m.at);
            if best.is_none_or(|(_, b)| d <= b) {
                best = Some((age, d));
            }
        }
        best.map(|(a, _)| a)
    }

    /// Whose guess this round's was (the newest kept; the turn passes on once the round ends).
    pub fn player_of_round(&self) -> usize {
        self.kept().next().map_or(self.player, |(_, m)| m.who)
    }

    /// The marks newest first, with how many rounds old each is.
    pub fn kept(&self) -> impl Iterator<Item = (usize, &Mark)> {
        (0..KEPT.min(self.marked)).filter_map(move |k| {
            let i = (self.marked - 1 - k) % KEPT;
            self.marks[i].as_ref().map(|m| (k, m))
        })
    }

    fn end_round(&mut self) {
        if !self.ghost {
            self.player = (self.player + 1) % PLAYERS;
        }
        self.to(Stage::Rest);
    }

    /// Where the pencil's line ends now (or will, once drawn).
    pub fn line_end(&self) -> [f64; 2] {
        let (s, c) = self.aim.sin_cos();
        [
            self.pickup[0] + c * self.drawn,
            self.pickup[1] + s * self.drawn,
        ]
    }

    /// Every number finite and in reach (a restore of garbage, a long hitch).
    pub fn sane(&self) -> bool {
        let ok = |p: [f64; 2]| {
            p[0].is_finite() && p[1].is_finite() && p[0].abs() < 1e4 && p[1].abs() < 1e4
        };
        ok(self.ant.p) && self.aim.is_finite() && self.ant.dir.is_finite()
    }

    /// The marks and whose turn it is, as text to keep (the rest begins afresh).
    pub fn save(&self) -> String {
        let mut s = format!("homeward 2 {} {} {}", self.player, self.rounds, self.marked);
        for m in &self.marks {
            match m {
                Some(m) => s.push_str(&format!(
                    " {} {:.3} {:.3} {:.3} {:.3} {}",
                    m.who, m.at[0], m.at[1], m.ant[0], m.ant[1], m.good as u8
                )),
                None => s.push_str(" - - - - - -"),
            }
        }
        s
    }

    pub fn restore(&mut self, saved: &str) {
        let w: Vec<&str> = saved.split_whitespace().collect();
        if w.len() != 5 + 6 * KEPT || w[0] != "homeward" || w[1] != "2" {
            return;
        }
        let (Ok(player), Ok(rounds), Ok(marked)) = (
            w[2].parse::<usize>(),
            w[3].parse::<u64>(),
            w[4].parse::<usize>(),
        ) else {
            return;
        };
        let near = |x: &str| {
            x.parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && x.abs() < 500.0)
        };
        let mut got = [None; KEPT];
        for (i, g) in got.iter_mut().enumerate() {
            let f = &w[5 + 6 * i..11 + 6 * i];
            let Ok(who) = f[0].parse::<usize>() else {
                continue;
            };
            if let (Some(x), Some(y), Some(ax), Some(ay)) =
                (near(f[1]), near(f[2]), near(f[3]), near(f[4]))
            {
                *g = Some(Mark {
                    at: [x, y],
                    who: who % PLAYERS,
                    ant: [ax, ay],
                    good: f[5] == "1",
                });
            }
        }
        self.player = player % PLAYERS;
        self.rounds = rounds % 1_000_000;
        self.marked = marked % (KEPT * 1000);
        self.marks = got;
    }
}

pub fn len(v: [f64; 2]) -> f64 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    len([a[0] - b[0], a[1] - b[1]])
}

/// An angle into -π..π.
pub fn wrap(a: f64) -> f64 {
    if !a.is_finite() {
        return 0.0;
    }
    let t = std::f64::consts::TAU;
    (a + std::f64::consts::PI).rem_euclid(t) - std::f64::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(r: &mut Round, secs: f64, hands: &Hands) -> Vec<Happened> {
        let mut out = Vec::new();
        let mut t = 0.0;
        while t < secs {
            out.push(r.step(1.0 / 60.0, hands));
            t += 1.0 / 60.0;
        }
        out
    }

    #[test]
    fn left_alone_a_round_runs_out_and_home_and_begins_again() {
        for seed in 1..12 {
            let mut r = Round::new(seed);
            let h = play(&mut r, 80.0, &Hands::default());
            assert!(h.iter().any(|h| h.found), "seed {seed} never found food");
            assert!(h.iter().any(|h| h.home), "seed {seed} never got home");
            assert!(h.iter().any(|h| h.began), "seed {seed} never began again");
            assert!(r.sane());
        }
    }

    #[test]
    fn the_food_is_out_of_sight_of_the_nest() {
        for seed in 1..20 {
            let mut r = Round::new(seed);
            play(&mut r, 30.0, &Hands::default());
            assert!(len(r.pickup) > 5.0, "seed {seed}: {:?}", r.pickup);
        }
    }

    #[test]
    fn the_wander_is_short_and_a_finger_can_point_during_it() {
        for seed in 1..20 {
            let mut r = Round::new(seed);
            let mut t = 0.0;
            let hands = Hands {
                aim: Some(1.0),
                ..Default::default()
            };
            while r.stage != Stage::Aim {
                let none = Hands::default();
                r.step(1.0 / 60.0, if t > 2.0 { &hands } else { &none });
                t += 1.0 / 60.0;
            }
            assert!(t < 5.5, "seed {seed}: {t:.1} s to the food");
            assert!(
                r.touched && (r.aim - 1.0).abs() < 1e-9,
                "seed {seed}: the pencil kept"
            );
        }
    }

    #[test]
    fn left_alone_the_watching_before_the_run_is_about_five_seconds() {
        let mut all = 0.0;
        for seed in 1..80 {
            let mut r = Round::new(seed);
            let mut t = 0.0;
            while r.stage != Stage::Run {
                r.step(1.0 / 60.0, &Hands::default());
                t += 1.0 / 60.0;
            }
            assert!(t < 8.0, "seed {seed}: {t:.1} s before the run");
            all += t;
        }
        let mean = all / 79.0;
        assert!(mean < 6.0, "{mean:.1} s on average before the run");
    }

    #[test]
    fn a_way_pointed_during_the_wander_is_taken_soon_after_the_food() {
        let mut r = Round::new(4);
        while r.stage != Stage::Find {
            r.step(
                1.0 / 60.0,
                &Hands {
                    aim: Some(0.5),
                    ..Default::default()
                },
            );
        }
        let mut t = 0.0;
        while r.stage != Stage::Run {
            r.step(1.0 / 60.0, &Hands::default());
            t += 1.0 / 60.0;
        }
        assert!(t < 1.6, "{t:.1} s waiting with the way already pointed");
    }

    #[test]
    fn an_untouched_round_keeps_no_mark_and_scores_nothing() {
        let mut r = Round::new(7);
        let h = play(&mut r, 60.0, &Hands::default());
        assert_eq!(r.marked, 0);
        assert!(h.iter().filter_map(|h| h.verdict).all(|(_, good)| !good));
    }

    #[test]
    fn a_reader_pointing_home_marks_close_to_the_nest() {
        let mut r = Round::new(3);
        while r.stage != Stage::Aim {
            r.step(1.0 / 60.0, &Hands::default());
        }
        let home = (-r.pickup[1]).atan2(-r.pickup[0]);
        let hands = Hands {
            aim: Some(home),
            commit: true,
            ..Default::default()
        };
        r.step(1.0 / 60.0, &hands);
        r.step(1.0 / 60.0, &hands);
        play(&mut r, 9.0, &Hands::default());
        let m = r.marks[0].expect("a mark");
        assert!(len(m.at) < 0.1, "{m:?}");
        assert_eq!(r.player, 1);
        assert_eq!(r.verdict, (0, true));
    }

    #[test]
    fn restore_takes_its_own_and_refuses_garbage() {
        let mut r = Round::new(5);
        let m = Mark {
            at: [1.5, -2.0],
            who: 2,
            ant: [0.25, 0.5],
            good: true,
        };
        r.marks[2] = Some(m);
        r.marked = 3;
        r.player = 3;
        let s = r.save();
        let mut q = Round::new(9);
        q.restore(&s);
        assert_eq!(q.player, 3);
        assert_eq!(q.marks[2], Some(m));
        assert_eq!(q.kept().next(), Some((0, &m)));
        for junk in [
            "",
            "homeward",
            "homeward 1 x y",
            "nan nan nan",
            &"9 ".repeat(40),
        ] {
            let mut q = Round::new(9);
            q.restore(junk);
            assert!(q.sane());
        }
    }
}
