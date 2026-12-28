//! The fight in the sky: two fighting kites (patang) on glass-coated lines (manja), each flown from a
//! rooftop, in one shared sky. All places are in the duel's own frame (`World`): x across, y from the first
//! player's edge toward the second's, in points.
//!
//! A fighter kite has no tail to steady it: under tension it flies where its nose points, and on a slack
//! line it rocks and turns. So a kite here turns its nose toward where its flier wants it and darts along
//! it, drifting with the wind.
//!
//! The cut is the real one: where two lines cross they rub, and the rubbing wears both. Wear lands on each
//! line at the place of it that is in the crossing now (`wear`, in bins along the line measured from its
//! kite). A line being let out or pulled in slides fresh line through the crossing, so its wear spreads
//! thin along its length; a line held still is rubbed at one spot until it parts. Lines that don't move
//! don't rub.

/// The duel's frame: `across` and `deep` points.
#[derive(Clone, Copy, Debug)]
pub struct World {
    pub across: f64,
    pub deep: f64,
}

impl World {
    /// A point of seat 1's own (x from its player's left, y from its edge) in the world: seat 1 faces
    /// seat 0, so its frame is the world's turned half a turn.
    pub fn of_seat(&self, seat: usize, q: [f64; 2]) -> [f64; 2] {
        if seat == 0 {
            q
        } else {
            [self.across - q[0], self.deep - q[1]]
        }
    }
    /// The flier's hand, where the line leaves the roof.
    pub fn hand(&self, seat: usize) -> [f64; 2] {
        self.of_seat(seat, [self.across * 0.53, self.deep * HAND])
    }
    /// Where a seat's kite is put up at the start of a round.
    pub fn home(&self, seat: usize) -> [f64; 2] {
        self.of_seat(seat, [self.across * 0.40, self.deep * 0.33])
    }
    /// The sky a kite may fly in (x0, y0, x1, y1).
    pub fn sky(&self) -> [f64; 4] {
        let m = self.across * 0.07;
        [m, self.deep * 0.2, self.across - m, self.deep * 0.8]
    }
}

/// How far up its edge's depth a flier's hand is held.
pub const HAND: f64 = 0.13;
/// Wear bins along a line, and how long each is (points of line).
const BINS: usize = 192;
const BIN: f64 = 5.0;
/// How fast a kite can dart (points a second), turn (radians a second).
const VMAX: f64 = 520.0;
const TURN: f64 = 9.0;
/// Wear a second for each point a second of rubbing, at one spot (a held line under a fast saw parts in
/// about a second).
const BITE: f64 = 1.0 / 160.0;
/// The longest round: past it, the round is nobody's.
pub const ROUND_MAX: f64 = 40.0;

/// The rules, as switches.
pub const RULES: [&str; 3] = ["Glass on the line", "Fresh line takes the wear", "The wind"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The lines came into contact.
    Cross,
    /// This seat's line parted at the crossing.
    Cut(usize),
}

/// A line: its points from the hand to the kite, and the wear along it.
#[derive(Clone)]
pub struct Line {
    pub pts: [[f64; 2]; SEG + 1],
    /// Cumulative length from the hand at each point.
    len: [f64; SEG + 1],
    pub wear: [f32; BINS],
    /// Where on the line (from the kite) the crossing was last frame.
    pub at: Option<f64>,
    /// How fast line is slipping through the crossing (points a second).
    pub slip: f64,
}

pub const SEG: usize = 14;

impl Line {
    fn new() -> Line {
        Line {
            pts: [[0.0; 2]; SEG + 1],
            len: [0.0; SEG + 1],
            wear: [0.0; BINS],
            at: None,
            slip: 0.0,
        }
    }
    pub fn length(&self) -> f64 {
        self.len[SEG]
    }
    /// The worst wear on the line (0..1, parted at 1).
    pub fn worst(&self) -> f32 {
        self.wear.iter().copied().fold(0.0, f32::max)
    }
    /// The wear at the crossing now.
    pub fn here(&self) -> f32 {
        self.at.map_or(0.0, |s| self.wear[bin(s)])
    }
    /// Lays the line from `hand` to `kite`, bowed by `bow` points toward `side` (a unit vector).
    fn lay(&mut self, hand: [f64; 2], kite: [f64; 2], bow: f64, side: [f64; 2]) {
        let mid = [(hand[0] + kite[0]) * 0.5, (hand[1] + kite[1]) * 0.5];
        let c = [mid[0] + side[0] * bow * 2.0, mid[1] + side[1] * bow * 2.0];
        let mut acc = 0.0;
        for i in 0..=SEG {
            let u = i as f64 / SEG as f64;
            let (a, b, d) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u);
            let p = [
                a * hand[0] + b * c[0] + d * kite[0],
                a * hand[1] + b * c[1] + d * kite[1],
            ];
            if i > 0 {
                let q = self.pts[i - 1];
                acc += (p[0] - q[0]).hypot(p[1] - q[1]);
            }
            self.pts[i] = p;
            self.len[i] = acc;
        }
    }
}

fn bin(s: f64) -> usize {
    ((s / BIN).max(0.0) as usize).min(BINS - 1)
}

/// Where two segments cross: the share along each, if they do.
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<(f64, f64)> {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-9 {
        return None;
    }
    let q = [c[0] - a[0], c[1] - a[1]];
    let t = (q[0] * s[1] - q[1] * s[0]) / den;
    let u = (q[0] * r[1] - q[1] * r[0]) / den;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some((t, u))
}

/// One kite.
#[derive(Clone)]
pub struct Kite {
    pub p: [f64; 2],
    pub v: [f64; 2],
    /// Its nose's heading (radians; 0 is +y, toward the far edge).
    pub nose: f64,
    /// Where its flier wants it (None: the line slack, the kite left to the wind).
    pub want: Option<[f64; 2]>,
    /// Cut free, and how long ago.
    pub free: Option<f64>,
    /// The line's still-held stub after a cut fades from the hand.
    pub line: Line,
    /// How far its rise is at the start of a round (0 on the roof, 1 up).
    pub up: f64,
    pub spin: f64,
}

impl Kite {
    fn new(p: [f64; 2], nose: f64) -> Kite {
        Kite {
            p,
            v: [0.0; 2],
            nose,
            want: None,
            free: None,
            line: Line::new(),
            up: 1.0,
            spin: 0.0,
        }
    }
    /// The nose as a unit vector.
    pub fn dir(&self) -> [f64; 2] {
        [self.nose.sin(), self.nose.cos()]
    }
}

pub struct Sky {
    pub w: World,
    pub k: [Kite; 2],
    pub on: [bool; 3],
    pub events: Vec<Event>,
    /// The crossing now, in the world.
    pub crossing: Option<[f64; 2]>,
    /// The wind across (points a second, + toward the first player's right).
    pub wind: f64,
    t: f64,
    seed: u64,
}

impl Sky {
    pub fn new(w: World) -> Sky {
        let mut s = Sky {
            w,
            k: [
                Kite::new(w.home(0), 0.0),
                Kite::new(w.home(1), std::f64::consts::PI),
            ],
            on: [true; 3],
            events: Vec::new(),
            crossing: None,
            wind: 1.0,
            t: 0.0,
            seed: 7,
        };
        s.lay_lines();
        s
    }

    /// New kites on fresh lines, put up from the roofs (`rising`: from the roof itself).
    pub fn relaunch(&mut self, rising: bool) {
        for i in 0..2 {
            let nose = if i == 0 { 0.0 } else { std::f64::consts::PI };
            let mut k = Kite::new(self.w.home(i), nose);
            k.up = if rising { 0.0 } else { 1.0 };
            self.k[i] = k;
        }
        self.crossing = None;
        self.lay_lines();
    }

    /// One kite relaunched (after a cut, outside a match).
    pub fn relaunch_one(&mut self, i: usize) {
        let nose = if i == 0 { 0.0 } else { std::f64::consts::PI };
        let mut k = Kite::new(self.w.home(i), nose);
        k.up = 0.0;
        self.k[i] = k;
        for j in 0..2 {
            self.k[j].line.wear = [0.0; BINS];
        }
        self.lay_lines();
    }

    /// The screen changed: the same fight, laid on the new world.
    pub fn resize(&mut self, w: World) {
        let (sx, sy) = (w.across / self.w.across, w.deep / self.w.deep);
        for k in &mut self.k {
            k.p = [k.p[0] * sx, k.p[1] * sy];
            k.want = k.want.map(|q| [q[0] * sx, q[1] * sy]);
        }
        self.w = w;
        self.lay_lines();
    }

    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The wind now (points a second across): the Uttarayan wind, gusting.
    fn wind_now(&self) -> f64 {
        if !self.on[2] {
            return 0.0;
        }
        let g = (self.t * 0.37).sin() * 0.5 + (self.t * 0.91 + 1.3).sin() * 0.3;
        26.0 * (1.0 + 0.5 * g)
    }

    /// Time moves on `dt`; `fight`: the lines may cut (false while a round counts in).
    pub fn run(&mut self, dt: f64, fight: bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.wind = self.wind_now();
        for i in 0..2 {
            self.fly(i, dt);
        }
        self.lay_lines();
        if fight {
            self.rub(dt);
        } else {
            self.crossing = None;
            for k in &mut self.k {
                k.line.at = None;
            }
        }
    }

    fn fly(&mut self, i: usize, dt: f64) {
        let wind = self.wind;
        let bob = self.rand() - 0.5;
        let sky = self.w.sky();
        let hand = self.w.hand(i);
        let deep = self.w.deep;
        let k = &mut self.k[i];
        if let Some(age) = k.free.as_mut() {
            // cut free: it tumbles away downwind and sinks, turning
            *age += dt;
            k.spin = 2.4;
            k.nose += k.spin * dt;
            k.v[0] += (wind * 3.0 + 40.0 - k.v[0]) * dt * 0.8;
            k.v[1] += ((-18.0 + bob * 30.0) - k.v[1]) * dt;
            k.p[0] += k.v[0] * dt;
            k.p[1] += k.v[1] * dt;
            return;
        }
        if k.up < 1.0 {
            // put up from the roof: a few tugs and it climbs to its place
            k.up = (k.up + dt / 1.6).min(1.0);
            let e = 1.0 - (1.0 - k.up) * (1.0 - k.up);
            let home = self.w.home(i);
            k.p = [
                hand[0] + (home[0] - hand[0]) * e,
                hand[1] + (home[1] - hand[1]) * e,
            ];
            k.nose = (home[0] - hand[0]).atan2(home[1] - hand[1]) + (k.up * 20.0).sin() * 0.3;
            k.v = [0.0; 2];
            return;
        }
        let away = (k.p[0] - hand[0]).atan2(k.p[1] - hand[1]);
        let mut hover = false;
        let (target_v, turn_to) = match k.want {
            Some(t) => {
                let d = [t[0] - k.p[0], t[1] - k.p[1]];
                let dist = d[0].hypot(d[1]);
                if dist > 6.0 {
                    let want = d[0].atan2(d[1]);
                    let off = wrap(want - k.nose);
                    let face = off.cos().max(0.0);
                    (VMAX.min(dist * 7.0) * face.sqrt(), want)
                } else {
                    hover = true;
                    (0.0, away)
                }
            }
            // slack: the kite rocks and turns, losing height
            None => (0.0, k.nose + 1.2 + bob),
        };
        let off = wrap(turn_to - k.nose);
        let rate = if k.want.is_some() { TURN } else { 2.2 };
        k.nose += off.clamp(-rate * dt, rate * dt) + bob * 0.04;
        let dir = [k.nose.sin(), k.nose.cos()];
        let ease = (dt * 9.0).min(1.0);
        k.v[0] += (dir[0] * target_v - k.v[0]) * ease;
        k.v[1] += (dir[1] * target_v - k.v[1]) * ease;
        // the wind carries it across; no wind and it sinks toward its roof
        let sink = if wind == 0.0 { 34.0 } else { 0.0 };
        let toward = if i == 0 { -1.0 } else { 1.0 };
        // a kite held on a taut line hangs nearly still in the wind; a slack one is carried off
        let (slack, wobble) = match (k.want.is_some(), hover) {
            (false, _) => (0.35, 8.0),
            (true, false) => (0.12, 8.0),
            (true, true) => (0.0, 1.5),
        };
        k.p[0] += (k.v[0] + wind * slack) * dt;
        k.p[1] += (k.v[1] + toward * sink + bob * wobble) * dt;
        k.p[0] = k.p[0].clamp(sky[0], sky[2]);
        k.p[1] = k.p[1].clamp(sky[1], sky[3]);
        // the line is only so long, and never shorter than the roof's edge
        let d = [k.p[0] - hand[0], k.p[1] - hand[1]];
        let r = d[0].hypot(d[1]).max(1e-6);
        let (lo, hi) = (deep * 0.12, deep * 0.82);
        if r > hi || r < lo {
            let c = r.clamp(lo, hi) / r;
            k.p = [hand[0] + d[0] * c, hand[1] + d[1] * c];
        }
    }

    fn lay_lines(&mut self) {
        let wind = self.wind;
        for i in 0..2 {
            let hand = self.w.hand(i);
            let k = &mut self.k[i];
            if k.free.is_some() {
                continue;
            }
            let d = [k.p[0] - hand[0], k.p[1] - hand[1]];
            let len = d[0].hypot(d[1]).max(1.0);
            // the line bows downwind, less the harder the kite pulls
            let n = [d[1] / len, -d[0] / len];
            let s = if n[0] * wind.signum().max(0.0) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            // (the same bow at any speed: a line let out along itself stays where it lay, so the crossing
            // stays put on the other line while fresh line slides through it)
            let bow = len * 0.05 * (0.6 + wind / 60.0);
            k.line.lay(hand, k.p, bow, [n[0] * s, n[1] * s]);
        }
    }

    /// Where the two lines cross now: the point and each line's distance from its own kite there.
    fn find_crossing(&self) -> Option<([f64; 2], f64, f64)> {
        let (a, b) = (&self.k[0].line, &self.k[1].line);
        for i in 0..SEG {
            for j in 0..SEG {
                if let Some((t, u)) = cross(a.pts[i], a.pts[i + 1], b.pts[j], b.pts[j + 1]) {
                    let p = [
                        a.pts[i][0] + (a.pts[i + 1][0] - a.pts[i][0]) * t,
                        a.pts[i][1] + (a.pts[i + 1][1] - a.pts[i][1]) * t,
                    ];
                    let sa = a.length() - (a.len[i] + (a.len[i + 1] - a.len[i]) * t);
                    let sb = b.length() - (b.len[j] + (b.len[j + 1] - b.len[j]) * u);
                    return Some((p, sa, sb));
                }
            }
        }
        None
    }

    /// The lines rub where they cross, and the worn one parts.
    fn rub(&mut self, dt: f64) {
        if self.k.iter().any(|k| k.free.is_some()) {
            self.crossing = None;
            return;
        }
        let Some((p, sa, sb)) = self.find_crossing() else {
            self.crossing = None;
            for k in &mut self.k {
                k.line.at = None;
                k.line.slip = 0.0;
            }
            return;
        };
        if self.crossing.is_none() {
            self.events.push(Event::Cross);
        }
        self.crossing = Some(p);
        let s = [sa, sb];
        let mut slip = [0.0; 2];
        for i in 0..2 {
            let l = &mut self.k[i].line;
            slip[i] = l.at.map_or(0.0, |was| {
                ((s[i] - was) / dt.max(1e-4)).clamp(-2000.0, 2000.0)
            });
            l.slip += (slip[i].abs() - l.slip) * (dt * 10.0).min(1.0);
            l.at = Some(s[i]);
        }
        // the kites' own small motions in the wind keep a crossing rubbing a little
        let rub = slip[0].abs() + slip[1].abs();
        let bite = if self.on[0] { BITE } else { BITE * 0.02 };
        let mut parted = [false; 2];
        for i in 0..2 {
            // with "fresh line takes the wear" off, the wear lands where it landed first, moving or not
            let at = if self.on[1] { s[i] } else { 0.0 };
            let l = &mut self.k[i].line;
            let b = bin(at);
            l.wear[b] = (l.wear[b] + (bite * rub * dt) as f32).min(1.0);
            parted[i] = l.wear[b] >= 1.0;
        }
        for i in 0..2 {
            if parted[i] {
                self.cut(i, p);
            }
        }
    }

    /// Seat `i`'s line parts at `at`: its kite is free.
    fn cut(&mut self, i: usize, at: [f64; 2]) {
        let k = &mut self.k[i];
        k.free = Some(0.0);
        k.want = None;
        // what hangs from the kite: the line above the cut
        let keep = k.line.pts;
        for (j, q) in k.line.pts.iter_mut().enumerate() {
            let u = j as f64 / SEG as f64;
            *q = [
                at[0] + (keep[SEG][0] - at[0]) * u,
                at[1] + (keep[SEG][1] - at[1]) * u,
            ];
        }
        self.crossing = None;
        self.events.push(Event::Cut(i));
    }

    /// A free kite's trailing line follows it.
    pub fn trail(&mut self, dt: f64) {
        for k in &mut self.k {
            if k.free.is_some() {
                let n = SEG;
                k.line.pts[n] = k.p;
                for j in (0..n).rev() {
                    let a = k.line.pts[j + 1];
                    let b = &mut k.line.pts[j];
                    let d = [b[0] - a[0], b[1] - a[1]];
                    let r = d[0].hypot(d[1]).max(1e-6);
                    let seg = 9.0;
                    b[0] = a[0] + d[0] / r * seg;
                    b[1] = a[1] + d[1] / r * seg - dt * 20.0;
                }
            }
        }
    }

    /// Whether a kite has gone (cut, and out of the sky).
    pub fn gone(&self, i: usize) -> bool {
        self.k[i].free.is_some_and(|a| a > 3.0)
    }

    pub fn crossed(&self) -> bool {
        self.crossing.is_some()
    }
}

/// An angle in -π..π.
pub fn wrap(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    let a = if a.is_finite() { a } else { 0.0 };
    a - t * ((a + std::f64::consts::PI) / t).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        World {
            across: 390.0,
            deep: 844.0,
        }
    }

    /// Crosses the lines and saws with one, letting out and pulling in along its line, while the other
    /// is held: which parts.
    fn saw(moving: usize, steps: usize) -> Option<usize> {
        let w = world();
        let mut s = Sky::new(w);
        s.on[2] = false;
        let held = 1 - moving;
        let hold = w.of_seat(held, [w.across * 0.7, w.deep * 0.6]);
        let hand = w.hand(moving);
        let far = w.of_seat(moving, [w.across * 0.15, w.deep * 0.6]);
        let d = [far[0] - hand[0], far[1] - hand[1]];
        let r = d[0].hypot(d[1]);
        let dir = [d[0] / r, d[1] / r];
        for n in 0..steps {
            let u = 0.5 + 0.5 * (n as f64 * 0.01 * 2.5).sin();
            let l = w.deep * (0.42 + 0.18 * u);
            s.k[held].want = Some(hold);
            s.k[moving].want = Some([hand[0] + dir[0] * l, hand[1] + dir[1] * l]);
            s.run(0.01, n > 100);
            for e in s.events.drain(..) {
                if let Event::Cut(i) = e {
                    return Some(i);
                }
            }
        }
        None
    }

    #[test]
    fn the_held_line_parts() {
        for moving in 0..2 {
            assert_eq!(saw(moving, 3000), Some(1 - moving), "mover {moving}");
        }
    }

    #[test]
    fn plain_cotton_never_parts_quickly() {
        let w = world();
        let mut s = Sky::new(w);
        s.on[0] = false;
        for n in 0..2000 {
            let x = w.across * (0.3 + 0.4 * ((n as f64) * 0.02).sin().abs());
            s.k[0].want = Some([x, w.deep * 0.7]);
            s.k[1].want = Some(w.of_seat(1, [x, w.deep * 0.7]));
            s.run(0.01, true);
        }
        assert!(s.k.iter().all(|k| k.free.is_none()));
    }

    #[test]
    fn wrap_stays_in_range() {
        for a in [-20.0, -3.2, 0.0, 3.2, 40.0, f64::NAN] {
            let w = wrap(a);
            assert!((-std::f64::consts::PI..=std::f64::consts::PI).contains(&w));
        }
    }
}
