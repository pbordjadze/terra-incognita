//! A go, played: the spider on her tree, the bridge line, the drop, the web, the evening's insects and
//! the light going. No pictures here: `lib.rs` draws it and hears it from the events this leaves.
//!
//! A go: she casts a line from a perch on the near tree (a finger drags her up or down the trunk and
//! lets go when the wind is right). Caught across the river, she reels it tight; then a finger drags her
//! along the bridge and lets go to drop a line to something standing out of the water, and the web is
//! spun there. It catches what flies through it. A go is won when the web has caught the evening's
//! number of insects (drawn as pencilled sketches across the top, inked in one by one as they're caught)
//! before the sun goes behind the far trees; it is lost at sunset, or when a dragonfly tears a slack web.
//! Each ending is its own beat (the web lit and played, or the dark coming down), then the page turns to
//! the next river. Left alone she does it all herself, less well: she casts from wherever she happens to
//! be, whatever the wind.

use crate::bugs::Bugs;
use crate::go::{Go, Kind, PERCH};
use crate::ink::Rng;
use crate::silk::{self, Event as LineEvent, Line, State};
use crate::web::{Sort, Web};

/// The rules a switch turns off.
pub const RULES: [&str; 3] = [
    "Wind carries the silk",
    "Wind comes in gusts",
    "She tightens the line",
];

/// Seconds of afternoon before dark if no web is up (the real ones are renewed between 4 and 6 pm).
pub const DAY_S: f64 = 95.0;
/// Seconds a finished web fishes at most before the sun is down.
pub const CATCH_S: f64 = 40.0;
/// The endings' beats: the web lit and played; the dark coming down; a torn web blowing.
pub const WON_S: f64 = 4.5;
pub const DARK_S: f64 = 4.0;
pub const TORN_S: f64 = 4.5;
/// The page turning, and when the new page is under it.
pub const TURN_S: f64 = 1.3;
/// The light when the sun goes behind the far trees (`light` runs 1 to 0).
pub const SUNSET: f64 = 0.06;
/// Seconds without a finger before she does the next thing herself.
pub const IDLE_S: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// on the near trunk (a line may be flying)
    Perch,
    /// a line caught across, being reeled
    Reel,
    /// out on the tight bridge, `u` of the way across
    Across,
    /// a line dropping from the bridge, this long (m)
    Drop(f64),
    Build,
    Catch,
    /// a dragonfly went through it: seconds since
    Torn(f64),
    /// the evening's catch made: seconds since
    Won(f64),
    /// the sun went down first: seconds since
    Dark(f64),
    /// the page turning: seconds since
    Turn(f64),
}

/// What happened, for the sound, the haptics and the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Cast,
    Water,
    Tangled,
    Slipped,
    Snagged(Kind),
    Tight(f64),
    Dropped,
    Anchored,
    /// a radius laid: its length (m)
    Radius(f64),
    /// something caught, on a radius this long
    Caught(Sort, f64),
    Tear,
    /// the last insect the evening wanted
    Won,
    Dusk,
    Turn,
    NewGo,
}

pub struct Play {
    pub go: Go,
    pub n: u32,
    pub seed: u64,
    pub t: f64,
    /// 1 at four in the afternoon, 0 at dark
    pub light: f64,
    pub phase: Phase,
    /// her height on the trunk (m), and where she's climbing to
    pub perch: f64,
    pub target: f64,
    pub held: bool,
    pub line: Option<Line>,
    pub lost: Vec<Line>,
    /// out on the bridge: how far across (0..1), and where she's walking to
    pub u: f64,
    pub u_target: f64,
    pub web: Option<Web>,
    pub bugs: Bugs,
    /// what the web has caught this go, and how many the evening wants
    pub got: Vec<Sort>,
    pub want: usize,
    /// where and when the silk last caught (or slipped) across the water, for its moment
    pub snag: Option<([f64; 2], f64, bool)>,
    pub on: [bool; 3],
    pub idle: f64,
    /// after a lost line, a breath before she can cast again
    pub rest: f64,
    pub catch_t: f64,
    pub events: Vec<Ev>,
    radii: usize,
    rng: Rng,
}

impl Play {
    pub fn new(n: u32, seed: u64, got: Vec<Sort>, on: [bool; 3]) -> Play {
        let go = Go::new(n, seed);
        let mut rng = Rng::new(seed ^ 0xCA57 ^ n as u64);
        let perch = if n == 0 { 6.5 } else { 3.0 + 8.0 * rng.unit() };
        let bugs = Bugs::new(seed ^ n as u64, go.w, go.swarm, 1 + (n as usize).min(1));
        let mut p = Play {
            go,
            n,
            seed,
            t: 0.0,
            light: 1.0,
            phase: Phase::Perch,
            perch,
            target: perch,
            held: false,
            line: None,
            lost: Vec::with_capacity(4),
            u: 0.15,
            u_target: 0.15,
            web: None,
            bugs,
            got,
            want: Play::wanted(n),
            snag: None,
            on,
            idle: 0.0,
            rest: 0.0,
            catch_t: 0.0,
            events: Vec::with_capacity(16),
            radii: 0,
            rng,
        };
        // every go opens with her line already out on the wind: cast a moment before the page opens
        p.cast();
        p.t = -2.2;
        for _ in 0..66 {
            p.run(1.0 / 30.0);
        }
        p.t = 0.0;
        p.light = 1.0;
        p.idle = 0.0;
        p.snag = None;
        p.events.clear();
        p
    }

    /// How many insects the evening wants: five the first time, one more a go, up to nine.
    pub fn wanted(n: u32) -> usize {
        5 + (n as usize).min(4)
    }

    /// Whether the go is over and its ending playing.
    pub fn ending(&self) -> bool {
        matches!(
            self.phase,
            Phase::Torn(_) | Phase::Won(_) | Phase::Dark(_) | Phase::Turn(_)
        )
    }

    /// The next go's river.
    pub fn next(&self) -> Play {
        let mut seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed ^= seed >> 29;
        Play::new(self.n + 1, seed, Vec::new(), self.on)
    }

    pub fn sink(&self) -> f64 {
        if self.raining() {
            silk::SINK_RAIN
        } else {
            silk::SINK
        }
    }

    pub fn raining(&self) -> bool {
        self.go.rain && self.t > 8.0
    }

    /// The wind at `p` now.
    pub fn wind(&self, p: [f64; 2]) -> [f64; 2] {
        if !self.on[0] {
            return [0.0, 0.0];
        }
        self.go.wind.at(p, self.t, self.on[1])
    }

    pub fn spinneret(&self) -> [f64; 2] {
        Go::spinneret(self.perch)
    }

    /// The bridge, once tight: the line's points.
    pub fn bridge(&self) -> Option<&Line> {
        self.line
            .as_ref()
            .filter(|l| matches!(l.state, State::Taut(_)))
    }

    /// A point `u` of the way along the line (by length).
    pub fn along(line: &Line, u: f64) -> [f64; 2] {
        let total = line.length().max(1e-6);
        let mut want = u.clamp(0.0, 1.0) * total;
        for w in line.p.windows(2) {
            let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            if want <= l && l > 1e-9 {
                let k = want / l;
                return [
                    w[0][0] + (w[1][0] - w[0][0]) * k,
                    w[0][1] + (w[1][1] - w[0][1]) * k,
                ];
            }
            want -= l;
        }
        line.end()
    }

    /// Where she is (world m).
    pub fn spider(&self) -> [f64; 2] {
        match self.phase {
            Phase::Across => self.bridge().map(|l| Play::along(l, self.u)),
            Phase::Drop(len) => self.bridge().map(|l| {
                let top = Play::along(l, self.u);
                [top[0], top[1] - len]
            }),
            Phase::Build | Phase::Catch | Phase::Torn(_) | Phase::Won(_) | Phase::Dark(_) => {
                self.web.as_ref().map(|w| {
                    if self.phase == Phase::Build {
                        w.spinning_at()
                    } else {
                        w.hub
                    }
                })
            }
            _ => None,
        }
        .unwrap_or_else(|| {
            let c = Go::trunk(self.perch);
            [c[0] + 0.22, c[1]]
        })
    }

    /// She lets her silk go on the wind from where she is.
    pub fn cast(&mut self) {
        if self.phase != Phase::Perch {
            return;
        }
        self.cut();
        self.line = Some(Line::new(self.spinneret()));
        self.events.push(Ev::Cast);
    }

    /// A flying line cut loose (a finger took her, or she gave up on it).
    fn cut(&mut self) {
        if let Some(mut l) = self.line.take() {
            l.state = State::Lost(0.0);
            self.keep_lost(l);
        }
    }

    fn keep_lost(&mut self, l: Line) {
        if self.lost.len() >= 4 {
            self.lost.remove(0);
        }
        self.lost.push(l);
    }

    /// A finger takes her: on the tree she climbs to it; on the bridge she walks to it.
    pub fn grab(&mut self) -> bool {
        self.idle = 0.0;
        match self.phase {
            Phase::Perch => {
                if self.line.as_ref().is_some_and(|l| l.state == State::Flying) {
                    self.cut();
                }
                self.held = true;
                true
            }
            Phase::Across => {
                self.held = true;
                true
            }
            _ => false,
        }
    }

    /// The finger at world `w` while it holds her.
    pub fn hold_at(&mut self, w: [f64; 2]) {
        self.idle = 0.0;
        if !self.held {
            return;
        }
        match self.phase {
            Phase::Perch => self.target = w[1].clamp(PERCH[0], PERCH[1]),
            Phase::Across => {
                if let Some(l) = self.bridge() {
                    let (a, b) = (l.p[0], l.end());
                    let u = (w[0] - a[0]) / (b[0] - a[0]).abs().max(0.5);
                    self.u_target = u.clamp(0.04, 0.96);
                }
            }
            _ => {}
        }
    }

    /// The finger lets her go: from the tree she casts; on the bridge she drops.
    pub fn release(&mut self) {
        self.idle = 0.0;
        if !self.held {
            return;
        }
        self.held = false;
        match self.phase {
            Phase::Perch => {
                self.perch = self.target;
                self.cast();
            }
            Phase::Across if self.rest <= 0.0 => {
                self.u = self.u_target;
                self.phase = Phase::Drop(0.0);
                self.events.push(Ev::Dropped);
            }
            _ => {}
        }
    }

    /// The finger lifted without meaning it (a cancel): she stays where she is.
    pub fn let_go(&mut self) {
        self.held = false;
    }

    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.idle += dt;
        self.rest = (self.rest - dt).max(0.0);
        self.run_line(dt);
        self.run_lost(dt);
        match self.phase {
            Phase::Perch => self.on_tree(dt),
            Phase::Reel => {}
            Phase::Across => self.on_bridge(dt),
            Phase::Drop(len) => self.dropping(len, dt),
            Phase::Build => self.building(dt),
            Phase::Catch => self.catching(dt),
            Phase::Torn(_) | Phase::Won(_) | Phase::Dark(_) | Phase::Turn(_) => {}
        }
        self.run_bugs(dt);
        if let Some(w) = &mut self.web {
            w.age(dt);
        }
        self.run_light(dt);
    }

    fn run_light(&mut self, dt: f64) {
        let over = |s: f64, len: f64| s + dt >= len;
        match self.phase {
            Phase::Turn(s) => {
                self.phase = Phase::Turn(s + dt);
                return;
            }
            Phase::Won(s) => {
                self.phase = Phase::Won(s + dt);
                if over(s, WON_S) {
                    self.turn();
                }
                return;
            }
            Phase::Dark(s) => {
                // the sun is down: the last of the light goes in a few seconds
                self.light = (self.light - dt / 2.5).max(0.0);
                self.phase = Phase::Dark(s + dt);
                if over(s, DARK_S) {
                    self.turn();
                }
                return;
            }
            Phase::Torn(s) => {
                self.light = (self.light - dt / 12.0).max(0.0);
                self.phase = Phase::Torn(s + dt);
                if over(s, TORN_S) {
                    self.turn();
                }
                return;
            }
            Phase::Catch => {
                self.light = (self.light
                    - dt * self.light.max(0.2) / (CATCH_S - self.catch_t).max(1.0))
                .max(0.0);
            }
            _ => self.light = (self.light - dt / DAY_S).max(0.0),
        }
        if self.light <= SUNSET {
            // the sun touches the far trees: too late
            self.events.push(Ev::Dusk);
            self.held = false;
            self.phase = Phase::Dark(0.0);
        }
    }

    fn turn(&mut self) {
        self.events.push(Ev::Turn);
        self.phase = Phase::Turn(0.0);
    }

    fn run_line(&mut self, dt: f64) {
        let Some(mut line) = self.line.take() else {
            return;
        };
        let from = match self.phase {
            Phase::Perch | Phase::Reel => Some(self.spinneret()),
            _ => None,
        };
        let sink = self.sink();
        let ev = line.step(
            from,
            &self.go.wind,
            self.on[1],
            self.on[0],
            &self.go,
            sink,
            self.t,
            dt,
        );
        self.line = Some(line);
        match ev {
            Some(LineEvent::Water) | Some(LineEvent::Tangled) => {
                self.events.push(if ev == Some(LineEvent::Water) {
                    Ev::Water
                } else {
                    Ev::Tangled
                });
                self.cut();
                self.phase = Phase::Perch;
                self.rest = 1.2;
                self.idle = self.idle.min(IDLE_S - 2.5);
            }
            Some(LineEvent::Caught(k)) => {
                self.events.push(Ev::Snagged(k));
                let e = self.line.as_ref().map_or([0.0; 2], Line::end);
                self.snag = Some((e, self.t, true));
                if self.on[2] {
                    self.phase = Phase::Reel;
                } else if let Some(l) = &mut self.line {
                    // she doesn't reel: the bridge hangs as it caught
                    l.state = State::Taut(k);
                    self.onto_bridge();
                }
            }
            Some(LineEvent::Slipped) => {
                self.events.push(Ev::Slipped);
                if let Some(s) = &mut self.snag {
                    s.1 = self.t;
                    s.2 = false;
                }
                self.phase = Phase::Perch;
            }
            Some(LineEvent::Tight) => {
                let t = self.line.as_ref().map_or(1.0, Line::tension);
                self.events.push(Ev::Tight(t));
                self.onto_bridge();
            }
            None => {}
        }
    }

    fn onto_bridge(&mut self) {
        self.phase = Phase::Across;
        self.u = 0.06;
        self.lay_straight();
        self.u_target = self.wander();
        self.idle = 0.0;
        self.held = false;
    }

    /// Where she walks to when left alone: often to something standing out of the water below (she
    /// drops, and climbs back if nothing is there), sometimes anywhere.
    fn wander(&mut self) -> f64 {
        let Some(l) = self.bridge() else {
            return 0.5;
        };
        let (a, b) = (l.p[0][0], l.end()[0]);
        // on the first river she often finds one by herself; after it, left alone, she keeps to her own
        // side of the water (where the mayflies seldom dance), so the evening's catch needs a finger to
        // take her out to them
        let x = if self.n == 0 {
            if self.rng.unit() < 0.55 && !self.go.posts.is_empty() {
                let k = (self.rng.unit() * self.go.posts.len() as f64) as usize;
                self.go.posts[k.min(self.go.posts.len() - 1)].x
            } else {
                a + (b - a) * (0.15 + 0.7 * self.rng.unit())
            }
        } else {
            a + (b - a) * (0.08 + 0.32 * self.rng.unit())
        };
        ((x - a) / (b - a).abs().max(0.5)).clamp(0.04, 0.96)
    }

    /// A tight bridge hangs as a shallow curve: a stout branch holds it nearly straight; tied to a reed
    /// or a twig, or never reeled, it sags.
    fn lay_straight(&mut self) {
        let reeled = self.on[2];
        let Some(l) = &mut self.line else { return };
        let sag = match (l.state, reeled) {
            (_, false) => 0.07,
            (State::Taut(Kind::Branch), _) => 0.008,
            _ => 0.035,
        };
        let (a, b) = (l.p[0], l.end());
        let n = l.p.len().clamp(8, 24);
        let span = (b[0] - a[0]).hypot(b[1] - a[1]);
        l.p.clear();
        for i in 0..=n {
            let u = i as f64 / n as f64;
            l.p.push([
                a[0] + (b[0] - a[0]) * u,
                a[1] + (b[1] - a[1]) * u - 4.0 * sag * span * u * (1.0 - u),
            ]);
        }
    }

    fn run_lost(&mut self, dt: f64) {
        let sink = self.sink();
        for l in &mut self.lost {
            l.step(
                None,
                &self.go.wind,
                self.on[1],
                self.on[0],
                &self.go,
                sink,
                self.t,
                dt,
            );
        }
        self.lost.retain(|l| !l.gone());
    }

    fn on_tree(&mut self, dt: f64) {
        let flying = self.line.is_some();
        // she climbs to the finger, or (left alone) to somewhere of her own choosing
        let step = 6.0 * dt;
        self.perch += (self.target - self.perch).clamp(-step, step);
        if self.held || flying || self.rest > 0.0 {
            return;
        }
        if self.idle > IDLE_S {
            if (self.target - self.perch).abs() < 0.05 && self.idle > IDLE_S + 1.0 {
                self.cast();
                self.idle = 0.0;
            } else if self.idle < IDLE_S + dt * 1.5 {
                self.target = 3.0 + 9.0 * self.rng.unit();
            }
        }
    }

    fn on_bridge(&mut self, dt: f64) {
        let step = 0.12 * dt;
        if self.rest > 0.0 {
            // climbing back up her line
            return;
        }
        if !self.held && self.idle > IDLE_S * 0.6 && (self.u_target - self.u).abs() < 0.01 {
            // left alone she walks out and drops where she happens to stop
            self.phase = Phase::Drop(0.0);
            self.events.push(Ev::Dropped);
            return;
        }
        self.u += (self.u_target - self.u).clamp(-step * 3.0, step * 3.0);
    }

    fn dropping(&mut self, len: f64, dt: f64) {
        let Some(top) = self.bridge().map(|l| Play::along(l, self.u)) else {
            self.phase = Phase::Perch;
            return;
        };
        let len = len + 2.6 * dt;
        let bottom = top[1] - len;
        let below = self.go.below(top[0]);
        // she ties the line where it meets the stem, or lower down it, so the orb has room under the bridge
        let tie = |h: f64| h.min(top[1] - 1.9).max(0.1);
        if let Some((h, kind)) = below.filter(|b| bottom <= tie(b.0) && top[1] - tie(b.0) > 0.9) {
            let slack = self.slack(kind);
            self.web = Some(Web::new(
                top,
                [top[0], tie(h)],
                slack,
                self.seed ^ self.n as u64,
            ));
            self.radii = 0;
            self.phase = Phase::Build;
            self.events.push(Ev::Anchored);
        } else if bottom <= 0.02 || below.is_some_and(|b| top[1] - tie(b.0) <= 0.9) {
            // nothing to tie to: the line goes on the water and she climbs back up it
            let mut l = Line::new(top);
            l.p.clear();
            l.p.push(top);
            l.p.push([top[0], 0.4]);
            l.p.push([top[0] + 0.1, 0.0]);
            l.state = State::Lost(0.0);
            self.keep_lost(l);
            self.events.push(Ev::Water);
            self.idle = 0.0;
            let high = self
                .bridge()
                .map_or(0.0, |l| l.p.iter().map(|q| q[1]).fold(0.0, f64::max));
            if high < 2.2 {
                // a bridge this low has no room for a web under it: she lets it go and starts again
                self.cut();
                self.phase = Phase::Perch;
                self.rest = 1.5;
            } else {
                self.phase = Phase::Across;
                self.u_target = self.wander();
                self.rest = 1.2;
            }
        } else {
            self.phase = Phase::Drop(len);
        }
    }

    /// How much a web gives, hung from a bridge tied to `below`.
    fn slack(&self, below: Kind) -> f64 {
        let bridge = match self.bridge().map(|l| l.state) {
            Some(State::Taut(k)) => k,
            _ => Kind::Reed,
        };
        let mut s: f64 = match bridge {
            Kind::Branch => 0.12,
            _ => 0.75,
        };
        if below == Kind::Reed {
            s += 0.12;
        }
        if !self.on[2] {
            s = s.max(0.9);
        }
        s.min(1.0)
    }

    fn building(&mut self, dt: f64) {
        let Some(w) = &mut self.web else {
            self.phase = Phase::Perch;
            return;
        };
        let done = w.build(dt);
        // each radius laid sounds as a string
        let n = w.spokes.len();
        let laid = ((w.built - 1.0).clamp(0.0, 1.0) * n as f64) as usize;
        while self.radii < laid.min(n) {
            let l = w.spokes[self.radii].1;
            self.events.push(Ev::Radius(l));
            self.radii += 1;
        }
        if done {
            self.catch_t = 0.0;
            if self.got.len() >= self.want {
                self.events.push(Ev::Won);
                self.phase = Phase::Won(0.0);
            } else {
                self.phase = Phase::Catch;
            }
        }
    }

    fn catching(&mut self, dt: f64) {
        self.catch_t += dt;
    }

    fn run_bugs(&mut self, dt: f64) {
        let wind = self.wind([self.go.swarm, 2.0]);
        let perch = self
            .bridge()
            .filter(|_| self.web.as_ref().is_some_and(|w| w.slack < 0.5))
            .map(|l| Play::along(l, 0.8));
        self.bugs.tidy();
        let before: Vec<f64> = self.bugs.b.iter().map(|b| b.z).collect();
        let swarm = self.go.swarm;
        let w = self.go.w;
        self.bugs
            .run(dt, self.t, wind, swarm, 1.0 - self.light, w, perch);
        if !matches!(self.phase, Phase::Build | Phase::Catch) {
            return;
        }
        let Some(web) = &mut self.web else { return };
        for (i, b) in self.bugs.b.iter_mut().enumerate() {
            let z0 = before.get(i).copied().unwrap_or(b.z);
            if b.gone || b.perched > 0.0 || z0.signum() == b.z.signum() || !web.holds(b.p) {
                continue;
            }
            let roll = self.rng.unit();
            match b.sort {
                Sort::Dragonfly if web.slack > 0.5 => {
                    web.torn = Some(0.0);
                    self.events.push(Ev::Tear);
                    self.held = false;
                    self.phase = Phase::Torn(0.0);
                    b.v = [b.v[0] * 1.5, b.v[1] + 1.0, b.v[2]];
                    return;
                }
                Sort::Dragonfly if roll > 0.5 => b.v[2] = -b.v[2],
                s => {
                    let keep = match s {
                        Sort::Mayfly => 0.85,
                        Sort::Damselfly => 0.7,
                        Sort::Dragonfly => 1.0,
                    };
                    if roll < keep {
                        b.gone = true;
                        web.catch(b.p, s);
                        let len = web.spoke_len([b.p[0] - web.hub[0], b.p[1] - web.hub[1]]);
                        self.events.push(Ev::Caught(s, len));
                        if self.got.len() < self.want {
                            self.got.push(s);
                        }
                        if self.got.len() >= self.want && self.phase == Phase::Catch {
                            self.events.push(Ev::Won);
                            self.phase = Phase::Won(0.0);
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Whether the page has turned far enough that the next go should be under it.
    pub fn turned(&self) -> bool {
        matches!(self.phase, Phase::Turn(s) if s >= TURN_S)
    }
}
