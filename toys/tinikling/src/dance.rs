//! The dance, as Leyte dances it: two bamboo poles held at their ends by two clappers, struck on the
//! ground twice, apart, and slid together and clapped on the third beat, the tempo rising as the dance goes
//! on. The dancer hops in between the poles on the first two beats and out on the third, before they close,
//! crossing to the other side each bar. A step is a tap (the left half of the screen is the left foot, the
//! right half the right); a step still between the poles when they close is a caught ankle, and the round
//! is over. A second tap on a beat, or one between beats, is a stumble that tangles her feet, so she can't
//! step out before the clap: a reader mashing the screen is caught on the first bar. Every bar danced cleanly hangs one paper flag on the fiesta's string (`flags`); the best round
//! is a lantern hung on it (`best`).
//!
//! Nothing here draws or sounds: it says what happened (`events`) and where everything is at a moment.

/// The rules a reader can switch off (the sheet's switches).
pub const RULES: [&str; 3] = [
    "The poles close on the last beat",
    "The tempo rises",
    "Three beats to a bar",
];
pub const CLOSES: usize = 0;
pub const RISES: usize = 1;
pub const TRIPLE: usize = 2;

/// A step this near its beat (s) is perfect; this near, good; nearer than half a beat, it is taken
/// for that beat's step, however rough.
pub const PERFECT: f64 = 0.055;
pub const GOOD: f64 = 0.115;
/// The tempo the poles open at, what each bar adds, and the most (beats a minute).
pub const START_BPM: f64 = 92.0;
pub const STEP_BPM: f64 = 5.0;
pub const MAX_BPM: f64 = 236.0;
/// The most flags the strings over the plaza can hold.
pub const FLAGS_MAX: usize = 40;
/// How long a caught ankle is nursed before the plaza rests (s), and how long it rests before the
/// dancer dances by herself again.
pub const NURSE: f64 = 2.9;
/// How long the poles stay shut on her ankle (s) before they let it go; a touch starts again after.
pub const HOLD: f64 = 1.1;
pub const REST: f64 = 5.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
    pub fn sign(self) -> f64 {
        match self {
            Side::Left => -1.0,
            Side::Right => 1.0,
        }
    }
}

/// Where the dancer stands: outside the poles on one side, or between them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Out(Side),
    In,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// nobody has touched: the dancer dances by herself, now and then caught
    Attract,
    /// a reader's round
    Play,
    /// an ankle caught: the poles hold still while she hops and rubs it
    Caught,
    /// the poles laid down, waiting for the next touch
    Rest,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Perfect,
    Good,
    Rough,
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// the poles strike: on the ground (apart), or each other (`clap`)
    Strike { clap: bool, idx: u8, bar: i64 },
    /// a step taken: which foot, how far off its beat (s), and the tune's note it plays
    Step {
        foot: Side,
        err: f64,
        quality: Quality,
        note: usize,
        beats: u8,
    },
    /// a second step on the same beat: a stumble (on the closing beat it puts a foot back in the gap)
    Stumble { foot: Side },
    /// the poles closed on her ankle (`tangled`: tripped by a stumble that bar, two steps on a beat)
    Caught { tangled: bool },
    /// a bar danced clean: one more flag (`perfect` if every step was)
    Clean { perfect: bool, flags: usize },
    /// the round passed the best one before it
    Best,
    /// a round began (a reader's, or the dancer's own)
    Start { reader: bool },
}

#[derive(Clone, Copy, Debug)]
struct Beat {
    t: f64,
    idx: u8,
    beats: u8,
    /// the count-in bar: struck, never judged
    count: bool,
    bar: i64,
    tapped: Option<f64>,
    fumbled: bool,
    struck: bool,
    done: bool,
    /// the dancer's own step, when nobody is playing: how far off the beat she'll be, or None to miss it
    bot: Option<f64>,
    bot_done: bool,
}

/// A hop: when it left the ground, from where to where, on which foot.
#[derive(Clone, Copy, Debug)]
pub struct Hop {
    pub at: f64,
    pub from: Place,
    pub to: Place,
    pub foot: Side,
    /// how long it is in the air (s)
    pub air: f64,
}

/// A bar's timing.
#[derive(Clone, Copy, Debug)]
struct Bar {
    n: i64,
    start: f64,
    beat: f64,
    beats: u8,
}

pub struct Dance {
    pub on: [bool; 3],
    pub mode: Mode,
    /// when the mode began (s)
    pub since: f64,
    pub t: f64,
    bar: Bar,
    beats: Vec<Beat>,
    pub place: Place,
    entered: Side,
    pub hop: Hop,
    /// the flags hung this round (true: every step of that bar perfect)
    pub flags: Vec<bool>,
    pub best: usize,
    /// the best when this round began: where the lantern hangs
    pub mark: usize,
    passed: bool,
    pub streak: u32,
    /// this bar so far: steps, all good, all perfect
    bar_steps: u32,
    bar_good: bool,
    bar_perfect: bool,
    /// a stumble this bar (a second step on a beat, or one between beats): her feet are tangled, and
    /// she can't get out before the poles close
    pub tangled: bool,
    idle: u32,
    pub events: Vec<Event>,
    rng: u64,
    /// the foot the dancer's own steps take next
    bot_foot: Side,
    /// when the last clean bar was hung (for the crowd's cheer)
    pub cheered: f64,
    pub caught_at: f64,
    /// whether the round that ended was a reader's
    caught_reader: bool,
    /// the round is the demo's ghost finger's (`Toy::demo`): danced and scored, never the best
    pub demo: bool,
}

impl Default for Dance {
    fn default() -> Self {
        Dance::new()
    }
}

impl Dance {
    pub fn new() -> Dance {
        let mut d = Dance {
            on: [true; 3],
            mode: Mode::Attract,
            since: 0.0,
            t: 0.0,
            bar: Bar {
                n: -1,
                start: 0.0,
                beat: 60.0 / START_BPM,
                beats: 3,
            },
            beats: Vec::with_capacity(16),
            place: Place::Out(Side::Left),
            entered: Side::Left,
            hop: Hop {
                at: -10.0,
                from: Place::Out(Side::Left),
                to: Place::Out(Side::Left),
                foot: Side::Left,
                air: 0.2,
            },
            flags: Vec::with_capacity(FLAGS_MAX),
            best: 0,
            mark: 0,
            passed: false,
            streak: 0,
            bar_steps: 0,
            bar_good: true,
            bar_perfect: true,
            tangled: false,
            idle: 0,
            events: Vec::with_capacity(32),
            rng: 0x7111_C11E,
            bot_foot: Side::Right,
            cheered: -10.0,
            caught_at: -10.0,
            caught_reader: false,
            demo: false,
        };
        d.begin(0.0, false);
        d
    }

    fn unit(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The tempo of bar `n` of a round (beats a minute).
    fn bpm(&self, n: i64) -> f64 {
        if !self.on[RISES] || n <= 0 {
            return START_BPM;
        }
        (START_BPM + STEP_BPM * n as f64).min(MAX_BPM)
    }

    fn beats_per_bar(&self) -> u8 {
        if self.on[TRIPLE] {
            3
        } else {
            2
        }
    }

    /// A round begins at `t`: a bar of count-in, then the dance.
    fn begin(&mut self, t: f64, reader: bool) {
        self.mode = if reader { Mode::Play } else { Mode::Attract };
        self.since = t;
        self.beats.clear();
        let beats = self.beats_per_bar();
        self.bar = Bar {
            n: -1,
            start: t + 0.25,
            beat: 60.0 / START_BPM,
            beats,
        };
        self.lay(self.bar);
        let next = self.after(self.bar);
        self.lay(next);
        let stand = Place::Out(Side::Left);
        self.place = stand;
        self.entered = Side::Left;
        self.hop = Hop {
            at: t,
            from: self.place,
            to: stand,
            foot: Side::Left,
            air: 0.2,
        };
        if reader {
            self.flags.clear();
            self.mark = self.best;
            self.passed = false;
        }
        self.demo = false;
        self.streak = 0;
        self.idle = 0;
        self.reset_bar();
        self.events.push(Event::Start { reader });
    }

    fn reset_bar(&mut self) {
        self.bar_steps = 0;
        self.bar_good = true;
        self.bar_perfect = true;
        self.tangled = false;
    }

    /// The bar after `b`.
    fn after(&self, b: Bar) -> Bar {
        let n = b.n + 1;
        Bar {
            n,
            start: b.start + b.beat * b.beats as f64,
            beat: 60.0 / self.bpm(n),
            beats: self.beats_per_bar(),
        }
    }

    /// Lays out a bar's beats (and, with nobody playing, the dancer's own steps for them).
    fn lay(&mut self, b: Bar) {
        for i in 0..b.beats {
            let bot = if self.mode == Mode::Attract && b.n >= 0 {
                self.bot_step(i + 1 == b.beats, 60.0 / b.beat)
            } else {
                None
            };
            if self.beats.len() < self.beats.capacity() {
                self.beats.push(Beat {
                    t: b.start + b.beat * i as f64,
                    idx: i,
                    beats: b.beats,
                    count: b.n < 0,
                    bar: b.n,
                    tapped: None,
                    fumbled: false,
                    struck: false,
                    done: false,
                    bot,
                    bot_done: false,
                });
            }
        }
    }

    /// The dancer's own step for a beat: a little off it, more so the faster the poles, and now and then
    /// a lapse (late on the closing beat: caught).
    fn bot_step(&mut self, closing: bool, bpm: f64) -> Option<f64> {
        let hurry = ((bpm - START_BPM) / (MAX_BPM - START_BPM)).clamp(0.0, 1.0);
        let lapse = if closing { 0.025 + 0.09 * hurry } else { 0.0 };
        if self.unit() < lapse {
            return Some(0.16 + 0.05 * self.unit());
        }
        // a sum of three uniforms: near enough a bell curve
        let g = (self.unit() + self.unit() + self.unit() - 1.5) * 2.0;
        Some(g * (0.018 + 0.03 * hurry))
    }

    /// Where the poles are at `t`: how open (1 apart, 0 together) and how high off the ground (0 on it,
    /// 1 at the top of their lift), and how far through its bar the dance is.
    pub fn poles(&self, t: f64) -> (f64, f64) {
        match self.mode {
            Mode::Caught => {
                // held shut on the ankle, then laid open on the ground
                let k = ((t - self.since - HOLD) / 0.5).clamp(0.0, 1.0);
                (0.1 + 0.9 * k * k * (3.0 - 2.0 * k), 0.0)
            }
            Mode::Rest => (1.0, 0.0),
            Mode::Play | Mode::Attract => {
                let b = self.bar;
                let p = ((t - b.start) / b.beat).max(0.0);
                let beats = b.beats as f64;
                let p = p.min(beats);
                let lift = {
                    let f = p.fract();
                    // lifted between strikes, a little more before the clap
                    (std::f64::consts::PI * f).sin().max(0.0) * 0.6
                };
                if !self.on[CLOSES] {
                    return (1.0, lift);
                }
                let last = beats - 1.0;
                // they slide together over the beat before the clap and meet just after it (a frame at
                // sixteen a second), so a step out on the beat is seen clearing them
                let (from, to) = (last - 0.32, last + 0.12);
                let open = if p < from {
                    1.0
                } else if p < to {
                    let k = (p - from) / (to - from);
                    1.0 - k * k * (3.0 - 2.0 * k)
                } else if p < to + 0.12 {
                    0.0
                } else {
                    let k = ((p - to - 0.12) / 0.5).min(1.0);
                    k * k * (3.0 - 2.0 * k)
                };
                // closing, they slide along the ground rather than lifting
                let lift = if p > from && p < to + 0.2 {
                    lift * 0.25
                } else {
                    lift
                };
                (open, lift)
            }
        }
    }

    /// Seconds a beat now.
    pub fn beat(&self) -> f64 {
        self.bar.beat
    }

    /// The tempo now (beats a minute).
    pub fn tempo(&self) -> f64 {
        60.0 / self.bar.beat
    }

    /// How far into the round's dance (bars), for the music's phrase.
    pub fn bar_n(&self) -> i64 {
        self.bar.n
    }

    /// Whether a reader is in the middle of a round (not the dancer dancing by herself).
    pub fn reading(&self) -> bool {
        self.mode == Mode::Play
    }

    /// A touch (`side`: which half of the screen) at `t`; `ghost`, the demo's finger, whose round is
    /// danced and scored but never kept as the best.
    pub fn touch(&mut self, t: f64, side: Side, ghost: bool) {
        self.rebase(t);
        match self.mode {
            Mode::Attract | Mode::Rest => self.begin(t, true),
            Mode::Caught if t - self.since > HOLD => self.begin(t, true),
            Mode::Caught => return,
            Mode::Play => {
                if self.demo && !ghost {
                    // the reader takes the demo's round over: from here it is theirs, its tally from none
                    self.demo = false;
                    self.flags.clear();
                    self.mark = self.best;
                    self.passed = false;
                }
                self.step(t, side);
                return;
            }
        }
        self.demo = ghost;
    }

    /// A step at `t` on `foot`: taken for the nearest beat still open.
    fn step(&mut self, t: f64, foot: Side) {
        let reach = (self.bar.beat * 0.5).max(GOOD * 1.2);
        let mut best: Option<usize> = None;
        for (i, b) in self.beats.iter().enumerate() {
            // (a beat whose window has passed untouched still takes a late step: a rough one)
            if b.count || (b.done && b.tapped.is_some()) {
                continue;
            }
            let d = (b.t - t).abs();
            if d < reach && best.is_none_or(|j| d < (self.beats[j].t - t).abs()) {
                best = Some(i);
            }
        }
        let Some(i) = best else {
            // between beats, far from any: she stumbles, and once the dance is on, her feet tangle
            self.events.push(Event::Stumble { foot });
            self.shift(t, foot);
            if self.bar.n >= 0 {
                self.tangled = true;
            }
            return;
        };
        if self.beats[i].tapped.is_some() {
            self.beats[i].fumbled = true;
            self.tangled = true;
            self.events.push(Event::Stumble { foot });
            let b = self.beats[i];
            if b.idx + 1 == b.beats && self.on[CLOSES] {
                // a second step on the closing beat: the foot goes back into the gap as they close
                self.hop = Hop {
                    at: t,
                    from: self.place,
                    to: Place::In,
                    foot,
                    air: 0.1,
                };
                self.place = Place::In;
            } else {
                self.shift(t, foot);
            }
            return;
        }
        let b = self.beats[i];
        let err = t - b.t;
        self.beats[i].tapped = Some(err);
        self.take(t, foot, b, err);
    }

    /// The step itself: in between the poles, out over them, or a hop where she is.
    fn take(&mut self, t: f64, foot: Side, b: Beat, err: f64) {
        let closing = b.idx + 1 == b.beats;
        let to = match (self.place, closing) {
            // tangled by a stumble, she can't get out
            (Place::In, true) if !(self.tangled && self.on[CLOSES]) => {
                Place::Out(self.entered.other())
            }
            (Place::Out(s), false) => {
                self.entered = s;
                Place::In
            }
            (p, _) => p,
        };
        let air = (self.bar.beat * 0.55).min(0.24);
        self.hop = Hop {
            at: t,
            from: self.place,
            to,
            foot,
            air,
        };
        self.place = to;
        let a = err.abs();
        let quality = if a <= PERFECT {
            Quality::Perfect
        } else if a <= GOOD {
            Quality::Good
        } else {
            Quality::Rough
        };
        self.bar_steps += 1;
        self.events.push(Event::Step {
            foot,
            err,
            quality,
            note: (b.bar.max(0) * b.beats as i64 + b.idx as i64) as usize,
            beats: b.beats,
        });
    }

    /// A shuffle where she stands.
    fn shift(&mut self, t: f64, foot: Side) {
        if t - self.hop.at > self.hop.air {
            self.hop = Hop {
                at: t,
                from: self.place,
                to: self.place,
                foot,
                air: 0.12,
            };
        }
    }

    /// The clock jumped (the first frame, on the host's clock, or back from the background) by more than
    /// a bar: the dance takes up where it was instead of playing the missed bars all at once.
    fn rebase(&mut self, t: f64) {
        let gap = t - self.t;
        if gap.abs() <= self.bar.beat * self.bar.beats as f64 {
            return;
        }
        self.t = t;
        self.since += gap;
        self.bar.start += gap;
        for b in &mut self.beats {
            b.t += gap;
        }
        self.hop.at += gap;
        self.cheered += gap;
        self.caught_at += gap;
    }

    /// Runs the dance to `t`.
    pub fn run(&mut self, t: f64) {
        self.rebase(t);
        self.t = t;
        match self.mode {
            Mode::Caught if t - self.since > NURSE => {
                if self.caught_reader() {
                    self.mode = Mode::Rest;
                    self.since = t;
                } else {
                    self.begin(t, false);
                }
            }
            Mode::Rest if t - self.since > REST => self.begin(t, false),
            _ => {}
        }
        if !matches!(self.mode, Mode::Play | Mode::Attract) {
            return;
        }
        // the bars as they come, one laid ahead
        let mut guard = 0;
        while t >= self.bar.start + self.bar.beat * self.bar.beats as f64 && guard < 8 {
            guard += 1;
            self.bar = self.after(self.bar);
            let next = self.after(self.bar);
            self.beats.retain(|b| b.t > t - 2.0 || !b.done);
            self.lay(next);
        }
        self.bots(t);
        for i in 0..self.beats.len() {
            let b = self.beats[i];
            if !b.struck && t >= b.t {
                self.beats[i].struck = true;
                let clap = b.idx + 1 == b.beats && self.on[CLOSES];
                self.events.push(Event::Strike {
                    clap,
                    idx: b.idx,
                    bar: b.bar,
                });
            }
            if !b.done && t >= b.t + GOOD {
                self.beats[i].done = true;
                if !b.count {
                    self.judge(b);
                }
                if !matches!(self.mode, Mode::Play | Mode::Attract) {
                    return;
                }
            }
        }
    }

    /// Whether what the dance does now is a reader's, to be felt in the hand: their round, or the catch
    /// that ended it (the dancer's own catch, with nobody playing, is heard and seen but never felt).
    pub fn felt(&self) -> bool {
        self.reading() || (self.mode == Mode::Caught && self.caught_reader)
    }

    /// Whether the round that ended was a reader's.
    fn caught_reader(&self) -> bool {
        self.caught_reader
    }

    /// The dancer's own steps, when nobody is playing.
    fn bots(&mut self, t: f64) {
        if self.mode != Mode::Attract {
            return;
        }
        for i in 0..self.beats.len() {
            let b = self.beats[i];
            if let (Some(e), false) = (b.bot, b.bot_done) {
                if t >= b.t + e {
                    self.beats[i].bot_done = true;
                    self.beats[i].tapped = Some(e);
                    let foot = self.bot_foot;
                    self.bot_foot = foot.other();
                    self.take(b.t + e, foot, b, e);
                }
            }
        }
    }

    /// A beat's window has passed: what it meant.
    fn judge(&mut self, b: Beat) {
        let closing = b.idx + 1 == b.beats;
        let ok = matches!(b.tapped, Some(e) if e.abs() <= GOOD) && !b.fumbled;
        let fine = matches!(b.tapped, Some(e) if e.abs() <= PERFECT) && !b.fumbled;
        self.bar_good &= ok;
        self.bar_perfect &= fine;
        if closing && self.on[CLOSES] && self.place == Place::In {
            self.catch(self.tangled);
            return;
        }
        if closing {
            self.end_bar(b.beats);
        }
    }

    /// The bar is over: a flag if it was clean.
    fn end_bar(&mut self, beats: u8) {
        let reader = self.mode == Mode::Play;
        if self.bar_steps == 0 {
            self.idle += 1;
        } else {
            self.idle = 0;
        }
        let clean = self.bar_good && self.bar_steps >= beats as u32;
        if clean {
            self.streak += 1;
            self.cheered = self.t;
            if reader {
                if self.flags.len() < FLAGS_MAX {
                    self.flags.push(self.bar_perfect);
                }
                let n = self.flags.len();
                self.events.push(Event::Clean {
                    perfect: self.bar_perfect,
                    flags: n,
                });
                if n > self.best && !self.demo {
                    self.best = n;
                }
                if !self.demo && !self.passed && self.mark > 0 && n > self.mark {
                    self.passed = true;
                    self.events.push(Event::Best);
                }
            }
        } else {
            self.streak = 0;
        }
        self.reset_bar();
        if reader && self.idle >= 2 {
            // nobody is dancing: the poles are laid down
            self.caught_reader = true;
            self.mode = Mode::Rest;
            self.since = self.t;
        }
    }

    fn catch(&mut self, tangled: bool) {
        self.caught_reader = self.mode == Mode::Play;
        self.mode = Mode::Caught;
        self.since = self.t;
        self.caught_at = self.t;
        self.streak = 0;
        self.events.push(Event::Caught { tangled });
        self.beats.clear();
    }

    /// The dancer's place at `t`: x across the poles (−1 out left, 0 between, 1 out right), how high
    /// her hop has her (0..1), which foot is down, and which way she's travelling (−1..1).
    pub fn dancer(&self, t: f64) -> (f64, f64, Side, f64) {
        let x = |p: Place| match p {
            Place::In => 0.0,
            Place::Out(s) => s.sign(),
        };
        let h = self.hop;
        let u = ((t - h.at) / h.air).clamp(0.0, 1.0);
        // away at once, settling as she lands: over the poles before they meet
        let e = 1.0 - (1.0 - u) * (1.0 - u);
        let xs = x(h.from) + (x(h.to) - x(h.from)) * e;
        let up = (std::f64::consts::PI * u).sin();
        let travel = (x(h.to) - x(h.from)).clamp(-1.0, 1.0) * up;
        (xs, up, h.foot, travel)
    }

    /// For the plans and the demo: when the next beat of the dance falls (s), and its place in the bar.
    pub fn next_beat(&self, t: f64) -> Option<(f64, u8, u8)> {
        self.beats
            .iter()
            .filter(|b| !b.count && b.t >= t)
            .map(|b| (b.t, b.idx, b.beats))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Where the next step should land (across the poles, −1..1) and how near its beat is (0 a beat
    /// off, 1 on it), while the poles are dancing.
    pub fn next_step(&self, t: f64) -> Option<(f64, f64)> {
        if !matches!(self.mode, Mode::Play | Mode::Attract) {
            return None;
        }
        let b = self
            .beats
            .iter()
            .filter(|b| !b.count && !b.done && b.tapped.is_none() && b.t + GOOD >= t)
            .min_by(|a, b| a.t.total_cmp(&b.t))?;
        let closing = b.idx + 1 == b.beats;
        let to = match (self.place, closing) {
            (Place::In, true) if !(self.tangled && self.on[CLOSES]) => {
                Place::Out(self.entered.other())
            }
            (Place::Out(_), false) => Place::In,
            (p, _) => p,
        };
        let a = match to {
            Place::In => 0.0,
            Place::Out(s) => s.sign(),
        };
        let k = (1.0 - (b.t - t).abs() / self.bar.beat).clamp(0.0, 1.0);
        Some((a, k))
    }

    /// Restores the best from what was kept.
    pub fn keep_best(&mut self, best: usize) {
        self.best = best.min(FLAGS_MAX);
        self.mark = self.best;
    }
}

#[cfg(test)]
#[path = "dance_tests.rs"]
mod tests;
