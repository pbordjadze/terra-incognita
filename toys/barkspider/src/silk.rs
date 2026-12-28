//! The bridge line. The spider lets out tens of threads from her spinnerets into the wind, which carries
//! them off as one line; she pays out as fast as the wind pulls, and the line flies until it catches on
//! something (a branch, a twig, a reed standing out of the water) or comes down on the water, where it
//! sticks and the current takes it. Caught, she reels it in until it is tight; if the twig it caught on
//! bends and lets go, it falls. A chain of short pieces (`SEG` long) carried by the wind, sinking as silk
//! sinks through still air, and never longer than it is (position-based constraints).

use crate::go::{nearest, Go, Kind, Wind};

/// A piece of the line (m), and the most pieces: 64 of them, 32 m, longer than any river here.
pub const SEG: f64 = 0.5;
pub const MAX: usize = 64;
/// How fast loose silk sinks through still air (m/s); rain weighs it down.
pub const SINK: f64 = 0.6;
pub const SINK_RAIN: f64 = 1.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// paid out on the wind
    Flying,
    /// caught on `Kind`, being reeled in
    Reeling(Kind),
    /// reeled tight
    Taut(Kind),
    /// down on the water (or blown back into her own tree): cut loose and drifting, `t` seconds on
    Lost(f64),
}

/// Why a cast ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Caught(Kind),
    Water,
    /// blown back into the near tree
    Tangled,
    /// a leafy twig bent and let it go as she reeled
    Slipped,
    Tight,
}

#[derive(Clone, Debug)]
pub struct Line {
    /// from the spinnerets (0) to the free end
    pub p: Vec<[f64; 2]>,
    pub state: State,
    /// reeling: seconds since the last piece came in; and how far the reel has gone (0..1)
    reel: f64,
    pub reeled: f64,
    /// pieces when the line caught
    caught_len: usize,
    pub age: f64,
}

impl Line {
    pub fn new(from: [f64; 2]) -> Line {
        let mut p = Vec::with_capacity(MAX + 1);
        p.push(from);
        p.push([from[0] + 0.05, from[1] + 0.02]);
        Line {
            p,
            state: State::Flying,
            reel: 0.0,
            reeled: 0.0,
            caught_len: 0,
            age: 0.0,
        }
    }

    /// The line's free length (m).
    pub fn length(&self) -> f64 {
        self.p
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
            .sum()
    }

    /// Straight from end to end (m).
    pub fn span(&self) -> f64 {
        let (a, b) = (self.p[0], self.p[self.p.len() - 1]);
        (b[0] - a[0]).hypot(b[1] - a[1])
    }

    /// How tight it is: 1 straight, less the more it sags.
    pub fn tension(&self) -> f64 {
        (self.span() / self.length().max(1e-6)).clamp(0.0, 1.0)
    }

    pub fn end(&self) -> [f64; 2] {
        self.p[self.p.len() - 1]
    }

    /// One step: `from` the spinnerets now (none once cut), the wind, the go's snags, sinking at `sink`.
    #[allow(clippy::too_many_arguments)] // the line's world: each is a separate thing it answers to
    pub fn step(
        &mut self,
        from: Option<[f64; 2]>,
        wind: &Wind,
        gusts: bool,
        carried: bool,
        go: &Go,
        sink: f64,
        t: f64,
        dt: f64,
    ) -> Option<Event> {
        self.age += dt;
        match self.state {
            State::Lost(ref mut s) => {
                *s += dt;
                self.drift(wind, gusts, carried, t, dt, sink);
                None
            }
            State::Flying => {
                let from = from?;
                self.fly(from, wind, gusts, carried, t, dt, sink);
                self.hits(go)
            }
            State::Reeling(kind) => self.reel_in(from, kind, wind, gusts, carried, t, dt, sink),
            State::Taut(_) => {
                if let Some(f) = from {
                    self.p[0] = f;
                }
                None
            }
        }
    }

    /// The air carries every free piece; the line pays out where it is pulled; it never stretches.
    #[allow(clippy::too_many_arguments)] // the same world as `step`
    fn fly(
        &mut self,
        from: [f64; 2],
        wind: &Wind,
        gusts: bool,
        carried: bool,
        t: f64,
        dt: f64,
        sink: f64,
    ) {
        self.p[0] = from;
        let n = self.p.len();
        for (i, q) in self.p.iter_mut().enumerate().skip(1) {
            let w = if carried {
                wind.at(*q, t, gusts)
            } else {
                [0.0, 0.0]
            };
            // the fluffy free end catches the wind best; the line behind it lags a little
            let k = if i == n - 1 { 1.0 } else { 0.85 };
            q[0] += w[0] * k * dt;
            q[1] += (w[1] * k - sink) * dt;
        }
        self.constrain(false);
        if n < MAX {
            let d = (self.p[1][0] - from[0]).hypot(self.p[1][1] - from[1]);
            if d > SEG * 0.98 {
                self.p.insert(1, [from[0] + 0.02, from[1]]);
            }
        }
    }

    /// Never longer than its pieces: walk the chain from the pinned spinneret (and the caught end).
    fn constrain(&mut self, pinned_end: bool) {
        let n = self.p.len();
        for _ in 0..6 {
            for i in 0..n - 1 {
                let (a, b) = (self.p[i], self.p[i + 1]);
                let d = [b[0] - a[0], b[1] - a[1]];
                let l = d[0].hypot(d[1]);
                if l <= SEG || l < 1e-9 {
                    continue;
                }
                let over = (l - SEG) / l;
                let fa = if i == 0 { 0.0 } else { 0.5 };
                let fb = if pinned_end && i + 1 == n - 1 {
                    0.0
                } else {
                    0.5
                };
                let (fa, fb) = match (fa > 0.0, fb > 0.0) {
                    (true, true) => (0.5, 0.5),
                    (false, true) => (0.0, 1.0),
                    (true, false) => (1.0, 0.0),
                    _ => (0.0, 0.0),
                };
                self.p[i] = [a[0] + d[0] * over * fa, a[1] + d[1] * over * fa];
                self.p[i + 1] = [b[0] - d[0] * over * fb, b[1] - d[1] * over * fb];
            }
        }
    }

    /// What the flying line touched.
    fn hits(&mut self, go: &Go) -> Option<Event> {
        let n = self.p.len();
        for i in 2..n {
            let q = self.p[i];
            if q[1] < 0.03 {
                self.state = State::Lost(0.0);
                return Some(Event::Water);
            }
            let trunk = Go::trunk(q[1]);
            if i > 4 && q[0] < trunk[0] + 0.15 && q[1] < crate::go::NEAR_TALL {
                self.state = State::Lost(0.0);
                return Some(Event::Tangled);
            }
            if q[0] < 1.0 {
                continue;
            }
            for s in &go.snags {
                let (at, d) = nearest(q, s.a, s.b);
                if d < 0.2 {
                    self.p.truncate(i + 1);
                    self.p[i] = at;
                    self.caught_len = self.p.len();
                    self.state = State::Reeling(s.kind);
                    self.reel = 0.0;
                    self.reeled = 0.0;
                    return Some(Event::Caught(s.kind));
                }
            }
        }
        if self.end()[0] > go.w + 9.0 || self.end()[1] > 40.0 {
            self.state = State::Lost(0.0);
            return Some(Event::Water);
        }
        None
    }

    /// Reeling: a piece comes in every few hundredths of a second until the line is tight.
    #[allow(clippy::too_many_arguments)] // the same world as `step`
    fn reel_in(
        &mut self,
        from: Option<[f64; 2]>,
        kind: Kind,
        wind: &Wind,
        gusts: bool,
        carried: bool,
        t: f64,
        dt: f64,
        sink: f64,
    ) -> Option<Event> {
        let from = from?;
        self.p[0] = from;
        let n = self.p.len();
        for q in self.p.iter_mut().take(n - 1).skip(1) {
            let w = if carried {
                wind.at(*q, t, gusts)
            } else {
                [0.0, 0.0]
            };
            q[0] += w[0] * 0.5 * dt;
            q[1] += (w[1] * 0.5 - sink) * dt;
        }
        self.reel += dt;
        while self.reel > 0.06 {
            self.reel -= 0.06;
            if self.p.len() > 2 && self.length() > self.span() * 1.004 + 0.05 {
                self.p.remove(1);
            }
        }
        self.constrain(true);
        let total = (self.caught_len as f64 - self.span() / SEG).max(1.0);
        self.reeled = ((self.caught_len - self.p.len()) as f64 / total).clamp(0.0, 1.0);
        if kind == Kind::Leafy && self.reeled > 0.55 {
            // the twig bends to the pull and the line slips off its tip
            self.state = State::Flying;
            let e = self.end();
            let last = self.p.len() - 1;
            self.p[last] = [e[0] - 0.2, e[1] - 0.25];
            return Some(Event::Slipped);
        }
        if self.length() <= self.span() * 1.006 + 0.06 || self.p.len() <= 2 {
            self.state = State::Taut(kind);
            return Some(Event::Tight);
        }
        // anything reeled down onto the water is lost
        if self.p.iter().skip(1).any(|q| q[1] < 0.02) {
            self.state = State::Lost(0.0);
            return Some(Event::Water);
        }
        None
    }

    /// Cut loose: what's in the air settles on the water, and what's on the water goes off on the
    /// current (downstream is toward the reader: `drift` in page terms, done by the drawing).
    fn drift(&mut self, wind: &Wind, gusts: bool, carried: bool, t: f64, dt: f64, sink: f64) {
        for q in self.p.iter_mut() {
            if q[1] > 0.0 {
                let w = if carried {
                    wind.at(*q, t, gusts)
                } else {
                    [0.0, 0.0]
                };
                q[0] += w[0] * 0.5 * dt;
                q[1] = (q[1] - (sink * 2.5 + 0.4) * dt).max(0.0);
            }
        }
    }

    /// Whether a lost line has gone (drifted off the page).
    pub fn gone(&self) -> bool {
        matches!(self.state, State::Lost(s) if s > 9.0)
    }
}
