//! The colony's step: the birds walking, taking and defending, the computer's birds choosing, and the
//! melt rising at the end of a round.

use crate::colony::{
    dist, height, Colony, Doing, Event, Prize, Where, MELT, MOST, RISEN, ROUND, TUG,
};

/// A penguin's walk (pt a second, in stones' sizes) and its stride.
const PACE: f64 = 25.0;
const STRIDE: f64 = 1.5;
/// Nearer than this (stones' sizes) two birds are bumped apart at once.
const BUMP: f64 = 4.0;
/// The longest a level finish runs on, seconds.
const EXTRA: f64 = 12.0;
/// How far from a rival's nest's middle a thief stands to reach in (stones' sizes): its figure beside
/// the owner's, not over it.
const STANDOFF: f64 = 7.4;
/// How long a beaten thief tumbles back (s).
const BEATEN: f64 = 0.9;

impl Colony {
    /// One step of `dt` seconds. `playing`: a round is on (the birds take orders and the melt comes).
    pub fn step(&mut self, dt: f64, playing: bool) {
        let dt = dt.clamp(0.0, 0.1);
        if playing {
            self.clock += dt;
            self.melt();
        }
        for s in 0..self.birds.len() {
            if playing && !self.hands[s].human {
                self.think(s);
            }
            self.walk(s, dt);
        }
        self.part(dt);
        self.ease(dt);
    }

    /// A finger has sent seat `s`'s bird toward `p`: the loose stone or the rival's nest nearest it, or
    /// home if it is its own nest.
    pub fn send(&mut self, s: usize, p: [f64; 2]) {
        if s >= self.birds.len() || matches!(self.birds[s].doing, Doing::Wet | Doing::Display) {
            return;
        }
        let u = self.u;
        if dist(p, self.centre[s]) < 4.2 * u {
            self.go_home(s);
            return;
        }
        let rival = (0..self.nests.len())
            .filter(|&r| r != s)
            .map(|r| (r, dist(p, self.centre[r])))
            .filter(|&(_, d)| d < 5.0 * u)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((r, _)) = rival {
            self.birds[s].doing = Doing::Raiding(r);
            return;
        }
        if let Some(i) = self.nearest_loose(p, 16.0 * u) {
            self.birds[s].doing = Doing::Fetching(i);
        }
    }

    /// A finger held on seat `s`'s nest (or lifted): the bird watches, and comes home if it is out.
    pub fn guard(&mut self, s: usize, on: bool) {
        if s >= self.hands.len() {
            return;
        }
        self.hands[s].guard = on;
        if on {
            self.go_home(s);
        }
    }

    fn go_home(&mut self, s: usize) {
        let b = &mut self.birds[s];
        if matches!(b.doing, Doing::Fetching(_) | Doing::Raiding(_)) {
            b.doing = Doing::Home;
        }
    }

    pub fn nearest_loose(&self, p: [f64; 2], within: f64) -> Option<usize> {
        self.stones
            .iter()
            .enumerate()
            .filter_map(|(i, st)| match st.at {
                Where::Loose(q) if q[0] > -1e3 => Some((i, dist(p, q))),
                _ => None,
            })
            .filter(|&(_, d)| d < within)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Where a bird walks to for what it is doing.
    fn goal(&self, s: usize) -> Option<[f64; 2]> {
        let b = &self.birds[s];
        match b.doing {
            Doing::Fetching(i) => match self.stones[i].at {
                Where::Loose(q) => Some(q),
                _ => None,
            },
            Doing::Raiding(r) => {
                // its body beside the rival's nest, on the side it comes from: its feet below that
                let c = self.centre[r];
                let m = self.body(s);
                let d = [m[0] - c[0], m[1] - c[1]];
                let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
                let off = [m[0] - b.p[0], m[1] - b.p[1]];
                Some([
                    c[0] + d[0] / l * STANDOFF * self.u - off[0],
                    c[1] + d[1] / l * STANDOFF * self.u - off[1],
                ])
            }
            Doing::Home | Doing::Beaten(_) => Some(self.centre[s]),
            _ => None,
        }
    }

    fn walk(&mut self, s: usize, dt: f64) {
        let u = self.u;
        let doing = self.birds[s].doing;
        if let Doing::Beaten(until) = doing {
            // shoved back under the blows, tumbling over, then off home
            if self.clock < until && self.clock > 0.0 {
                let b = &mut self.birds[s];
                b.p = [b.p[0] + b.knock[0] * dt, b.p[1] + b.knock[1] * dt];
                let k = (-4.5 * dt).exp();
                b.knock = [b.knock[0] * k, b.knock[1] * k];
                self.keep_on_table(s);
                return;
            }
            self.birds[s].doing = Doing::Home;
        }
        if let Doing::Tugging(r, until, wins) = doing {
            self.tugging(s, r, until, wins);
            return;
        }
        if let Doing::Taking(prize, until) = doing {
            if self.clock >= until || self.clock <= 0.0 {
                self.take(s, prize);
            }
            return;
        }
        let Some(goal) = self.goal(s) else {
            if matches!(doing, Doing::Fetching(_)) {
                // someone else had it: the next nearest, or home
                let p = self.birds[s].p;
                self.birds[s].doing = match self.nearest_loose(p, 12.0 * u) {
                    Some(i) => Doing::Fetching(i),
                    None => Doing::Home,
                };
            }
            if doing == Doing::Sitting {
                self.birds[s].p = self.centre[s];
            }
            return;
        };
        let b = &mut self.birds[s];
        let d = [goal[0] - b.p[0], goal[1] - b.p[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let pace = PACE * u * if b.carrying() > 1 { 0.7 } else { 1.0 };
        let go = (pace * dt).min(l);
        if l > 1e-6 {
            b.face = [d[0] / l, d[1] / l];
            b.p = [b.p[0] + b.face[0] * go, b.p[1] + b.face[1] * go];
        }
        let before = b.stride.floor();
        b.stride += go / (STRIDE * u);
        if b.stride.floor() != before {
            self.events.push(Event::Step { seat: s });
        }
        if l - go < 0.5 * u {
            self.arrive(s);
        }
    }

    fn arrive(&mut self, s: usize) {
        match self.birds[s].doing {
            Doing::Fetching(i) => {
                self.birds[s].doing = Doing::Taking(Prize::Loose(i), self.clock + 0.25);
            }
            Doing::Raiding(r) => self.raid(s, r),
            Doing::Home | Doing::Beaten(_) => {
                self.birds[s].p = self.centre[s];
                self.birds[s].doing = Doing::Sitting;
                self.lay(s);
            }
            _ => {}
        }
    }

    /// A thief at nest `r`: an unwatched nest gives a stone; a watched one fights.
    fn raid(&mut self, s: usize, r: usize) {
        if self.nests[r].is_empty() {
            self.birds[s].doing = Doing::Home;
            return;
        }
        let owner_home = self.birds[r].home();
        let odds = if !owner_home {
            1.0
        } else if self.watched(r) && self.on[0] {
            0.12
        } else if self.on[0] {
            0.8
        } else {
            1.0
        };
        let wins = self.rng.unit() < odds;
        // an owner on its nest that is watching, or wakes, takes hold of the same stone: the two tug
        if owner_home && self.on[0] && (self.watched(r) || !wins) {
            let c = self.centre[r];
            let m = self.body(s);
            let d = [c[0] - m[0], c[1] - m[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
            self.birds[s].face = [d[0] / l, d[1] / l];
            self.birds[r].alert = true;
            self.birds[r].face = [-d[0] / l, -d[1] / l];
            self.birds[s].doing = Doing::Tugging(r, self.clock + TUG, wins);
            self.events.push(Event::Struck { seat: r });
        } else {
            self.birds[s].doing = Doing::Taking(Prize::Nest(r), self.clock + 0.4);
        }
    }

    /// A tug's end: the owner let go (sent out) and the thief has it; or the tug is over, and the stone
    /// goes to whichever was to have it.
    fn tugging(&mut self, s: usize, r: usize, until: f64, wins: bool) {
        let left = !self.birds[r].home();
        if left || self.clock >= until || self.clock <= 0.0 {
            if (wins || left) && !self.nests[r].is_empty() {
                self.take(s, Prize::Nest(r));
            } else {
                self.beaten(s, r);
            }
        }
    }

    /// The owner has kept its stone: it rises at the thief with its bill and flippers, and the thief is
    /// shoved straight back from the nest, goes over, and goes home with nothing.
    fn beaten(&mut self, s: usize, r: usize) {
        self.birds[r].struck = self.clock;
        let c = self.centre[r];
        let m = self.body(s);
        let d = [m[0] - c[0], m[1] - c[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let shove = 14.0 * self.u;
        self.birds[s].knock = [d[0] / l * shove, d[1] / l * shove];
        self.birds[s].tumble = self.clock;
        self.birds[s].doing = Doing::Beaten(self.clock + BEATEN);
        self.events.push(Event::Struck { seat: r });
    }

    /// Birds out walking keep a body's width apart, so two never lie over each other as one shape.
    fn part(&mut self, dt: f64) {
        let u = self.u;
        let room = 7.0 * u;
        let n = self.birds.len();
        for a in 0..n {
            for b in (a + 1)..n {
                let (pa, pb) = (self.body(a), self.body(b));
                let d = [pb[0] - pa[0], pb[1] - pa[1]];
                let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                if l >= room {
                    continue;
                }
                let dir = if l > 1e-6 {
                    [d[0] / l, d[1] / l]
                } else {
                    [1.0, 0.0]
                };
                // two caught over each other are bumped apart at once, a jolt between two drawings, so
                // they never lie as one tangle; nearer than a body apart they ease off
                let push = if l < BUMP * u {
                    BUMP * u - l + (room - BUMP * u).min(12.0 * u * dt)
                } else {
                    (room - l).min(12.0 * u * dt)
                };
                // a bird on its nest holds its ground; one walking gives way
                let (ma, mb) = match (self.birds[a].home(), self.birds[b].home()) {
                    (true, true) => continue,
                    (true, false) => (0.0, 1.0),
                    (false, true) => (1.0, 0.0),
                    _ => (0.5, 0.5),
                };
                let ba = &mut self.birds[a].p;
                *ba = [ba[0] - dir[0] * push * ma, ba[1] - dir[1] * push * ma];
                let bb = &mut self.birds[b].p;
                *bb = [bb[0] + dir[0] * push * mb, bb[1] + dir[1] * push * mb];
            }
        }
        for s in 0..n {
            self.keep_on_table(s);
        }
    }

    fn keep_on_table(&mut self, s: usize) {
        let m = 2.0 * self.u;
        let [w, h] = self.size;
        let p = &mut self.birds[s].p;
        p[0] = p[0].clamp(m.min(w * 0.5), (w - m).max(w * 0.5));
        p[1] = p[1].clamp(m.min(h * 0.5), (h - m).max(h * 0.5));
    }

    /// The bill closes on the stone (or stones).
    fn take(&mut self, s: usize, prize: Prize) {
        let room = if self.on[2] { 1 } else { 3 };
        for k in 0..room {
            if self.birds[s].bill[k].is_some() {
                continue;
            }
            let got = match prize {
                Prize::Loose(i) => {
                    let near = if k == 0 {
                        matches!(self.stones[i].at, Where::Loose(_)).then_some(i)
                    } else {
                        self.nearest_loose(self.birds[s].p, 4.0 * self.u)
                    };
                    if near.is_some() {
                        self.events.push(Event::Picked { seat: s });
                        self.replenish();
                    }
                    near
                }
                Prize::Nest(r) => {
                    let top = self.nests[r].pop();
                    if top.is_some() {
                        self.robbed[r] = self.clock;
                        self.events.push(Event::Stolen { from: r, by: s });
                    }
                    top
                }
            };
            let Some(i) = got else { break };
            self.stones[i].at = Where::Bill(s);
            self.birds[s].bill[k] = Some(i);
        }
        self.birds[s].doing = Doing::Home;
    }

    /// Home with stones: each laid on the nest.
    fn lay(&mut self, s: usize) {
        for k in 0..3 {
            let Some(i) = self.birds[s].bill[k].take() else {
                continue;
            };
            if self.nests[s].len() < MOST {
                self.nests[s].push(i);
                self.stones[i].at = Where::Nest(s);
                let (_, tier) = crate::colony::slot(self.nests[s].len() - 1, self.u);
                self.events.push(Event::Laid { seat: s, tier });
            } else {
                let p = self.birds[s].p;
                self.stones[i].at = Where::Loose([p[0] + 3.0 * self.u, p[1]]);
            }
        }
    }

    /// The computer's bird on seat `s`: watches or dozes, and goes out for stones.
    fn think(&mut self, s: usize) {
        if !self.birds[s].home() || self.clock < self.birds[s].think {
            return;
        }
        let u = self.u;
        let c = self.centre[s];
        let threat = self
            .birds
            .iter()
            .enumerate()
            .any(|(j, b)| j != s && b.doing == Doing::Raiding(s) && dist(b.p, c) < 9.0 * u);
        let r = self.rng.unit();
        if threat {
            self.birds[s].alert = r < 0.65;
            self.birds[s].think = self.clock + 0.6;
            return;
        }
        self.birds[s].think = self.clock + 0.25 + 0.6 * self.rng.unit();
        self.birds[s].alert = r < 0.35;
        // with people playing, the colony's own birds go out less often: a seat filled in, not a rival
        // that never rests
        let rests = if self.hands.iter().any(|h| h.human) {
            0.75
        } else {
            0.15
        };
        if self.rng.unit() < rests {
            return;
        }
        let loose = self.nearest_loose(c, 1e9);
        if let (Some(i), true) = (loose, self.rng.unit() < 0.75) {
            self.birds[s].doing = Doing::Fetching(i);
            return;
        }
        if let Some(r) = self.best_raid(s) {
            self.birds[s].doing = Doing::Raiding(r);
        }
    }

    /// The nest a computer's bird would raid: the unwatched and the big first.
    fn best_raid(&mut self, s: usize) -> Option<usize> {
        let mut best = (None, 0.0);
        for r in 0..self.nests.len() {
            if r == s || self.nests[r].is_empty() {
                continue;
            }
            let b = &self.birds[r];
            let open = if !b.home() {
                3.0
            } else if self.watched(r) {
                0.25
            } else {
                1.2
            };
            let score = open * (0.5 + self.nests[r].len() as f64 / 12.0) * (0.6 + self.rng.unit());
            if score > best.1 {
                best = (Some(r), score);
            }
        }
        best.0
    }

    /// The melt: from `MELT` the water fills the hollows, then rises until only the highest nest is dry.
    fn melt(&mut self) {
        let u = self.u;
        let t = self.clock;
        let (_, top, next) = self.leaders();
        let line = if top > next {
            0.5 * (height(top as usize, u) + height(next.max(0.0) as usize, u))
        } else {
            height(top.max(0.0) as usize, u) - 0.2 * u
        };
        let ground = 0.3 * u;
        self.water = if t < MELT {
            -1.6 * u
        } else if t < MELT + 6.0 {
            -1.6 * u + (ground + 1.6 * u) * (t - MELT) / 6.0
        } else {
            let k = ((t - MELT - 6.0) / (RISEN - MELT - 6.0)).clamp(0.0, 1.0);
            ground + (line.max(ground) - ground) * k * k * (3.0 - 2.0 * k)
        };
        for s in 0..self.nests.len() {
            if !self.flooded[s] && self.water > height(self.nests[s].len(), u) {
                self.flooded[s] = true;
                self.events.push(Event::Flooded { seat: s });
                let b = &mut self.birds[s];
                if b.home() {
                    b.doing = Doing::Wet;
                }
            }
        }
    }

    /// The round is over: the driest bird displays, the rest stand in the water. Its seat, if one alone.
    pub fn finish(&mut self) -> Option<usize> {
        let (who, _, _) = self.leaders();
        for s in 0..self.birds.len() {
            let b = &mut self.birds[s];
            if Some(s) == who {
                b.p = self.centre[s];
                b.doing = Doing::Display;
            } else {
                b.doing = Doing::Wet;
            }
        }
        who
    }

    /// Whether the round's time is up: at `ROUND` with one nest highest, or, while two stand level, as
    /// soon as a stone parts them (the water still rising), and at `ROUND + EXTRA` whatever stands.
    pub fn over(&self) -> bool {
        self.clock >= ROUND + EXTRA || (self.clock >= ROUND && self.leaders().0.is_some())
    }

    /// The water draining away for the next round.
    pub fn drain(&mut self, dt: f64) {
        self.water = (self.water - 6.0 * self.u * dt).max(-1.6 * self.u);
    }

    /// The stones drawn where they are, a stone's travel at a time.
    fn ease(&mut self, dt: f64) {
        let k = 1.0 - (-dt * 7.0).exp();
        for i in 0..self.stones.len() {
            let to = self.target(i);
            let st = &mut self.stones[i];
            if matches!(st.at, Where::Bill(_)) {
                st.drawn = to;
                continue;
            }
            for (d, t) in st.drawn.iter_mut().zip(to) {
                *d += (t - *d) * k;
                if !d.is_finite() {
                    *d = t;
                }
            }
        }
    }
}
