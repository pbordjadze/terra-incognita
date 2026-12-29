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

use crate::line::{bin, cross};
pub use crate::line::{Line, SEG};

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
        self.of_seat(seat, [self.across * 0.57, self.deep * HAND])
    }
    /// Where a seat's kite is put up at the start of a round.
    pub fn home(&self, seat: usize) -> [f64; 2] {
        self.of_seat(seat, [self.across * 0.40, self.deep * 0.33])
    }
    /// The sky a kite may fly in (x0, y0, x1, y1).
    pub fn sky(&self) -> [f64; 4] {
        let m = self.across * 0.07;
        [m, self.deep * 0.24, self.across - m, self.deep * 0.76]
    }
}

/// How far up its edge's depth a flier's hand is held.
pub const HAND: f64 = 0.13;
/// Wear bins along a line, and how long each is (points of line).
pub(crate) const BINS: usize = 192;
pub(crate) const BIN: f64 = 5.0;
/// How fast a kite can dart (points a second), turn (radians a second).
const VMAX: f64 = 520.0;
const TURN: f64 = 9.0;
/// Wear a second for each point a second of rubbing, at one spot (a held line under a fast saw parts in
/// about a second).
const BITE: f64 = 1.0 / 160.0;
/// Past this in a round the wind rises (s): it draws the kites together and the glass bites harder.
pub const SUDDEN: f64 = 15.0;
/// The longest round: at it, the more worn line parts (s).
pub const ROUND_MAX: f64 = 27.0;
/// The closest two kites come (points): two papers can't fly through each other.
const APART: f64 = 84.0;

/// The rules, as switches.
pub const RULES: [&str; 3] = ["Glass on the line", "Fresh line takes the wear", "The wind"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The lines came into contact.
    Cross,
    /// This seat's line parted at the crossing.
    Cut(usize),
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
    /// Seconds of this round its line has hung slack (no thumb on it).
    pub slack: f64,
    /// After a cut: the line below the cut, falling slack from the flier's hand, and how long it has fallen.
    pub dropped: Option<([[f64; 2]; SEG + 1], f64)>,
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
            slack: 0.0,
            dropped: None,
        }
    }
    /// Cut free (seat `i`'s): nothing holds its nose to the wind, so it spins, sideslips and falls,
    /// faster and faster, back down over its own roof.
    fn fall(&mut self, i: usize, wind: f64, dt: f64) {
        let Some(age) = self.free.as_mut() else {
            return;
        };
        *age += dt;
        let age = *age;
        let toward = if i == 0 { -1.0 } else { 1.0 };
        self.spin = 7.0 + 3.0 * (age * 5.0).sin();
        self.nose += self.spin * dt;
        self.v[0] += (wind * 2.0 + 70.0 * (age * 4.0).sin() - self.v[0]) * dt * 2.0;
        self.v[1] += toward * 210.0 * dt;
        self.p[0] += self.v[0] * dt;
        self.p[1] += self.v[1] * dt;
    }

    /// The sky's edge stops it (and what pushed it there); its line is only so long, and never shorter
    /// than the roof's edge.
    fn keep_in(&mut self, sky: [f64; 4], hand: [f64; 2], deep: f64) {
        let held = [
            self.p[0].clamp(sky[0], sky[2]),
            self.p[1].clamp(sky[1], sky[3]),
        ];
        for a in 0..2 {
            if held[a] != self.p[a] {
                self.v[a] = 0.0;
            }
        }
        self.p = held;
        let d = [self.p[0] - hand[0], self.p[1] - hand[1]];
        let r = d[0].hypot(d[1]).max(1e-6);
        let (lo, hi) = (deep * 0.12, deep * 0.82);
        if r > hi || r < lo {
            let c = r.clamp(lo, hi) / r;
            self.p = [hand[0] + d[0] * c, hand[1] + d[1] * c];
        }
    }

    /// Put up from the roof at `hand`: a few tugs and it climbs to its place at `home`.
    fn rise(&mut self, hand: [f64; 2], home: [f64; 2], dt: f64) {
        self.up = (self.up + dt / 1.6).min(1.0);
        let e = 1.0 - (1.0 - self.up) * (1.0 - self.up);
        self.p = [
            hand[0] + (home[0] - hand[0]) * e,
            hand[1] + (home[1] - hand[1]) * e,
        ];
        self.nose = (home[0] - hand[0]).atan2(home[1] - hand[1]) + (self.up * 20.0).sin() * 0.3;
        self.v = [0.0; 2];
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
    /// Where the last line parted.
    pub last_cut: Option<[f64; 2]>,
    /// The round's last stretch (0 calm .. 1 at the cap): the wind rising.
    pub storm: f64,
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
            last_cut: None,
            storm: 0.0,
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
        26.0 * (1.0 + 0.5 * g) * (1.0 + 1.4 * self.storm)
    }

    /// Time moves on `dt`; `fight`: the lines may cut (false while a round counts in).
    pub fn run(&mut self, dt: f64, fight: bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.wind = self.wind_now();
        for i in 0..2 {
            self.fly(i, dt);
        }
        self.keep_apart();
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

    /// Where the rising wind at a round's end throws seat `i`'s kite: out past the middle, its line across
    /// the middle of the sky, so the two lines must meet there.
    fn thrown(&self, i: usize) -> [f64; 2] {
        let hand = self.w.hand(i);
        let mid = [self.w.across * 0.5, self.w.deep * 0.5];
        [
            hand[0] + (mid[0] - hand[0]) * 1.35,
            hand[1] + (mid[1] - hand[1]) * 1.35,
        ]
    }

    fn fly(&mut self, i: usize, dt: f64) {
        // each player's wind blows from their left to their right: the sky is folded at the middle, as a
        // miniature folds its views, so neither half has the wind behind it
        let wind = self.wind * if i == 0 { 1.0 } else { -1.0 };
        let bob = self.rand() - 0.5;
        let sky = self.w.sky();
        let hand = self.w.hand(i);
        let deep = self.w.deep;
        let home = self.w.home(i);
        let thrown = self.thrown(i);
        let storm = self.storm;
        let k = &mut self.k[i];
        if k.free.is_some() {
            k.fall(i, wind, dt);
            return;
        }
        if k.up < 1.0 {
            k.rise(hand, home, dt);
            return;
        }
        if k.want.is_none() {
            k.slack += dt;
        }
        let away = (k.p[0] - hand[0]).atan2(k.p[1] - hand[1]);
        let mut hover = false;
        // the rising wind bends the kite where the flier sends it, and carries a slack one
        let want = match k.want {
            Some(t) if storm > 0.0 => Some([
                t[0] + (thrown[0] - t[0]) * storm * 0.8,
                t[1] + (thrown[1] - t[1]) * storm * 0.8,
            ]),
            w => w,
        };
        let (target_v, turn_to) = match want {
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
        // the wind carries it across; with none a fighter kite can't hold its height, and sinks toward
        // its roof unless pulled
        let calm = wind == 0.0;
        let target_v = if calm { target_v * 0.6 } else { target_v };
        let ease = (dt * 9.0).min(1.0);
        k.v[0] += (dir[0] * target_v - k.v[0]) * ease;
        k.v[1] += (dir[1] * target_v - k.v[1]) * ease;
        let toward = if i == 0 { -1.0 } else { 1.0 };
        // (and can't climb away from its roof at all: only across, or down)
        if calm && k.v[1] * toward < 0.0 {
            k.v[1] = 0.0;
        }
        let sink = if calm { 60.0 } else { 0.0 };
        // a kite held on a taut line hangs nearly still in the wind; a slack one is carried off
        let (slack, wobble) = match (k.want.is_some(), hover) {
            (false, _) => (0.35, 8.0),
            (true, false) => (0.12, 8.0),
            (true, true) => (0.0, 1.5),
        };
        k.p[0] += (k.v[0] + wind * slack) * dt;
        k.p[1] += (k.v[1] + toward * sink + bob * wobble) * dt;
        if k.want.is_none() && storm > 0.0 {
            let pull = (storm * 2.2 * dt).min(1.0);
            k.p[0] += (thrown[0] - k.p[0]) * pull;
            k.p[1] += (thrown[1] - k.p[1]) * pull;
        }
        k.keep_in(sky, hand, deep);
    }

    /// Two kites can't share the air: closer than `APART`, each is pushed off the other.
    fn keep_apart(&mut self) {
        if self.k.iter().any(|k| k.free.is_some() || k.up < 1.0) {
            return;
        }
        let (a, b) = (self.k[0].p, self.k[1].p);
        let d = [b[0] - a[0], b[1] - a[1]];
        let r = d[0].hypot(d[1]);
        if r >= APART {
            return;
        }
        // (one on top of the other: apart along the depth, each toward its own roof)
        let u = if r < 1e-3 {
            [0.0, 1.0]
        } else {
            [d[0] / r, d[1] / r]
        };
        let push = (APART - r) * 0.5;
        self.k[0].p = [a[0] - u[0] * push, a[1] - u[1] * push];
        self.k[1].p = [b[0] + u[0] * push, b[1] + u[1] * push];
    }

    /// The round's cap: the gale takes the weaker line, the more worn one, or between two worn alike the
    /// one that has hung slack longer, or, past the cap, the first to hang slack while the other is held
    /// (two held alike, or slack alike, hold).
    pub fn settle(&mut self) {
        if self.k.iter().any(|k| k.free.is_some()) {
            return;
        }
        let (a, b) = (self.k[0].line.worst(), self.k[1].line.worst());
        let (sa, sb) = (self.k[0].slack, self.k[1].slack);
        let i = if (a - b).abs() > 0.02 {
            usize::from(b > a)
        } else if (sa - sb).abs() > 0.05 {
            usize::from(sb > sa)
        } else {
            match (self.k[0].want.is_some(), self.k[1].want.is_some()) {
                (false, true) => 0,
                (true, false) => 1,
                _ => return,
            }
        };
        let at = self.crossing.unwrap_or(self.k[i].line.pts[SEG * 2 / 3]);
        self.cut(i, at);
    }

    fn lay_lines(&mut self) {
        let wind = self.wind;
        let hook = self.crossing;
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
            let downwind = if i == 0 { 1.0 } else { -1.0 };
            let s = if n[0] * downwind >= 0.0 { 1.0 } else { -1.0 };
            // (the same bow at any speed: a line let out along itself stays where it lay, so the crossing
            // stays put on the other line while fresh line slides through it)
            // (a gale pulls a line nearly straight)
            let bow = if wind == 0.0 {
                len * 0.11
            } else {
                len * 0.05 * (0.6 + wind / 60.0) * (1.0 - 0.9 * self.storm)
            };
            match hook {
                Some(h) => k
                    .line
                    .lay_via(hand, h, k.p, bow * 0.5, [n[0] * s, n[1] * s]),
                None => k.line.lay(hand, k.p, bow, [n[0] * s, n[1] * s]),
            }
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
        // lines that cross hook on each other there (a pech), and stay hooked until one parts or a kite
        // comes back through the hook and the lines slip apart
        let p = match self.crossing {
            Some(h)
                if self
                    .k
                    .iter()
                    .all(|k| (k.p[0] - h[0]).hypot(k.p[1] - h[1]) > 16.0) =>
            {
                h
            }
            _ => {
                let was = self.crossing.take();
                for k in &mut self.k {
                    k.line.at = None;
                    k.line.slip = 0.0;
                }
                if was.is_some() {
                    self.lay_lines();
                    return;
                }
                let Some((p, _, _)) = self.find_crossing() else {
                    return;
                };
                self.events.push(Event::Cross);
                self.crossing = Some(p);
                self.lay_lines();
                p
            }
        };
        // what slides through the hook on each line is line let out or pulled in: the place on each line in
        // the hook, counted from its kite, is its length past the hook
        let mut slip = [0.0; 2];
        for i in 0..2 {
            let l = &mut self.k[i].line;
            let m = (l.length() - l.len[SEG / 2]).max(0.0);
            slip[i] =
                l.at.map_or(0.0, |was| ((m - was) / dt.max(1e-4)).clamp(-2000.0, 2000.0));
            l.slip += (slip[i].abs() - l.slip) * (dt * 10.0).min(1.0);
            l.at = Some(m);
        }
        // only a taut line saws: a slack one has nothing behind it. The kites' own small motions in the
        // wind keep a crossing rubbing a little, and the rising wind at a round's end saws both.
        let taut = [self.k[0].want.is_some(), self.k[1].want.is_some()];
        let mut rub = 0.0;
        for i in 0..2 {
            if taut[i] {
                rub += slip[i].abs();
            }
        }
        rub += 160.0 * self.storm;
        let bite = if self.on[0] { BITE } else { BITE * 0.02 };
        let bite = bite * (1.0 + 2.0 * self.storm);
        let mut parted = [false; 2];
        for i in 0..2 {
            // with "fresh line takes the wear" off, the wear lands where it landed first, moving or not;
            // on a slack line it lands where the slack began: no fresh line comes through it
            let l = &mut self.k[i].line;
            let here = l.at.unwrap_or(0.0);
            let at = if !self.on[1] {
                0.0
            } else if taut[i] {
                l.pin = None;
                here
            } else {
                *l.pin.get_or_insert(here)
            };
            let slack = if taut[i] { 1.0 } else { 1.6 };
            let b = bin(at);
            l.wear[b] = (l.wear[b] + (bite * slack * rub * dt) as f32).min(1.0);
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
        // what hangs from the kite: the line above the cut; what's left in the hand falls slack
        let keep = k.line.pts;
        let hand = keep[0];
        let mut low = [[0.0; 2]; SEG + 1];
        for (j, q) in low.iter_mut().enumerate() {
            let u = j as f64 / SEG as f64;
            *q = [
                hand[0] + (at[0] - hand[0]) * u,
                hand[1] + (at[1] - hand[1]) * u,
            ];
        }
        k.dropped = Some((low, 0.0));
        for (j, q) in k.line.pts.iter_mut().enumerate() {
            let u = j as f64 / SEG as f64;
            *q = [
                at[0] + (keep[SEG][0] - at[0]) * u,
                at[1] + (keep[SEG][1] - at[1]) * u,
            ];
        }
        self.crossing = None;
        self.last_cut = Some(at);
        self.events.push(Event::Cut(i));
    }

    /// A free kite's trailing line follows it; the line left in the flier's hand falls and is gathered in.
    pub fn trail(&mut self, dt: f64) {
        for (i, k) in self.k.iter_mut().enumerate() {
            if let Some((pts, age)) = k.dropped.as_mut() {
                *age += dt;
                let toward = if i == 0 { -1.0 } else { 1.0 };
                for (j, q) in pts.iter_mut().enumerate().skip(1) {
                    let u = j as f64 / SEG as f64;
                    // the far end falls fastest, the line sagging from the hand as it comes down
                    q[1] += toward * dt * (40.0 + 260.0 * u * u) * (*age).min(1.0);
                    q[0] += dt * 12.0 * u;
                }
            }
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

    /// One kite held still, the other flown across its line and sawing (by the pilot): which parts.
    fn saw(moving: usize, steps: usize, at: [f64; 2]) -> Option<usize> {
        let w = world();
        let mut s = Sky::new(w);
        let held = 1 - moving;
        let hold = w.of_seat(held, [w.across * at[0], w.deep * at[1]]);
        let mut p = crate::pilot::Pilot::new(9);
        for n in 0..steps {
            s.k[held].want = Some(hold);
            s.k[moving].want = p.aim(&s, moving, n as f64 * 0.01);
            s.run(0.01, true);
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
            for at in [
                [0.5, 0.45],
                [0.3, 0.4],
                [0.7, 0.5],
                [0.6, 0.45],
                [0.45, 0.6],
            ] {
                assert_eq!(
                    saw(moving, 3000, at),
                    Some(1 - moving),
                    "mover {moving}, held at {at:?}"
                );
            }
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
